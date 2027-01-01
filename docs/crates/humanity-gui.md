# humanity-gui

## What it is for

Everything a person sees and touches in the desktop app's pages: every page and widget (`gui/`,
with `GuiState`, the state every page reads, in `gui/mod.rs`, one part per area in `gui/areas/`),
the settings that save them
(`config`, which also holds the identity vault), notifications, and the pages' backends: the Games
and Apps readers (`games`, `software`), the media player (`media`), the readable web (`web_reader`)
and the updater that Settings > Updates drives, with `release_update`, the binary's release-signing
commands and the launcher's check of a local exe against its signature file (the pure signature
check the updater verifies every download by moved down to the protocol's `release_signature` on
2026-11-02, so the server can check a signed release too: docs/design/front-door.md, 3.1). It also owns the chat-safety code that sits in
`engine/` but works on the GUI's state (protected mode, warnings, DMs, blocking, reports, reach,
key cards, group reports, file transfer, friend codes, the friend choices, the passes' answers,
household permits, low impact). The native app is the source of truth; the website mirrors it.

## At a glance (generated)

<!-- generated: crate-cards.js; `just code-map` and `just brief` rewrite this block from scripts/crate-layers.json and the code, so never edit it by hand -->
- **Owns** (from `scripts/crate-layers.json`; paths under `src/`), by the gate each compiles under:
  - `feature = "native"`: `gui/`, `config.rs` + `config/`, `notifications/`, `links/`, `log_files.rs`, `crash.rs`, `games/`, `software/`, `this_computer/`, `media/`, `web_reader/`, `instrument_packs/`, `model_packs/`, `map_packs/`, `ai/`, `updater.rs` + `updater/`, `release_update.rs`, `engine/protected.rs`, `engine/warnings.rs`, `engine/dm.rs`, `engine/block.rs`, `engine/report.rs`, `engine/held.rs`, `engine/owner.rs`, `engine/reach.rs`, `engine/key_cards.rs`, `engine/group_report.rs`, `engine/file_transfer.rs`, `engine/friend_code.rs`, `engine/choice.rs`, `engine/put_answer.rs`, `engine/household.rs`, `engine/low_impact.rs`, `engine/quiet_allow.rs`, `engine/mine_tasks.rs`, `engine/calendar_notes.rs`, `engine/synced_folders.rs`, `engine/org_mail.rs`, `engine/org_door.rs`, `engine/org_chat.rs`, `engine/notify.rs`, `engine/bg_connections.rs`, `engine/mailbox.rs`, `engine/call_relay.rs`, `engine/call_again.rs`, `engine/voice_roster.rs`, `engine/member_rows.rs`, `engine/frame_ws_poll.rs`
  - `all(feature = "native", not(target_os = "android"))`: `start_folder.rs` + `start_folder/`
- **Size:** 407,266 lines in 1,106 files, 106,595 of them in 334 test files.
- **Line budgets** (`tests/file_size_ratchet.rs`, in `just lints`; lines now of the budget, closest first): `gui/pages/chat/left_panel.rs` 1,899 of 1,900, `gui/pages/maps/overlays.rs` 469 of 470, `gui/pages/maps/sky_events.rs` 464 of 465, `gui/loaders.rs` 1,646 of 1,650, `gui/pages/maps/ship_view.rs` 408 of 410, `gui/pages/maps/planet_view.rs` 430 of 435, `gui/pages/maps/mod.rs` 350 of 355, `gui/pages/maps/search.rs` 236 of 240, `gui/pages/maps/scene.rs` 142 of 145, `gui/pages/maps/bodies.rs` 347 of 355, `gui/pages/maps/time_bar.rs` 244 of 250, `gui/pages/chat/composer.rs` 663 of 680, `gui/pages/maps/galaxy_view.rs` 370 of 380, `gui/pages/maps/body_list.rs` 355 of 365, `gui/pages/maps/you_layer.rs` 267 of 275, `gui/pages/chat/rows.rs` 1,116 of 1,150, `gui/widgets/level_picker.rs` 155 of 160, `gui/pages/chat/p2p_groups.rs` 545 of 565, `gui/pages/maps/labels.rs` 154 of 160, `gui/pages/chat/p2p_group_load.rs` 288 of 300, `gui/pages/maps/orbits.rs` 278 of 290, `gui/state_types.rs` 1,767 of 1,850, `gui/pages/construction.rs` 4,059 of 4,250, `gui/pages/chat.rs` 2,702 of 2,830, `gui/pages/maps/diagram.rs` 114 of 120, `gui/pages/maps/night_sky.rs` 247 of 265, `gui/pages/maps/world_layer.rs` 134 of 145, `gui/mod.rs` 995 of 1,079, `gui/pages/maps/camera.rs` 495 of 540, `gui/pages/maps/stations.rs` 109 of 125, `gui/pages/maps/directions.rs` 168 of 195, `engine/frame_ws_poll.rs` 1,540 of 1,800, `gui/pages/maps/system_view.rs` 653 of 790, `gui/pages/maps/belts.rs` 318 of 385, `gui/pages/chat/modals.rs` 1,154 of 1,550, `gui/pages/maps/controls.rs` 93 of 125, `gui/pages/chat/right_panel.rs` 351 of 600.
- **Size:** 406,775 lines in 1,105 files, 106,566 of them in 334 test files.
- **Line budgets** (`tests/file_size_ratchet.rs`, in `just lints`; lines now of the budget, closest first): `gui/pages/chat/left_panel.rs` 1,899 of 1,900, `gui/pages/maps/overlays.rs` 469 of 470, `gui/pages/maps/sky_events.rs` 464 of 465, `gui/loaders.rs` 1,646 of 1,650, `gui/pages/maps/ship_view.rs` 408 of 410, `gui/pages/maps/planet_view.rs` 430 of 435, `gui/pages/maps/mod.rs` 350 of 355, `gui/pages/maps/search.rs` 236 of 240, `gui/pages/maps/scene.rs` 142 of 145, `gui/pages/maps/bodies.rs` 347 of 355, `gui/pages/maps/time_bar.rs` 244 of 250, `gui/pages/chat/composer.rs` 663 of 680, `gui/pages/maps/galaxy_view.rs` 370 of 380, `gui/pages/maps/body_list.rs` 355 of 365, `gui/pages/maps/you_layer.rs` 267 of 275, `gui/pages/chat/rows.rs` 1,116 of 1,150, `gui/widgets/level_picker.rs` 155 of 160, `gui/pages/chat/p2p_groups.rs` 545 of 565, `gui/pages/maps/labels.rs` 154 of 160, `gui/pages/chat/p2p_group_load.rs` 288 of 300, `gui/pages/maps/orbits.rs` 278 of 290, `gui/pages/construction.rs` 4,059 of 4,250, `gui/pages/chat.rs` 2,702 of 2,830, `gui/state_types.rs` 1,765 of 1,850, `gui/pages/maps/diagram.rs` 114 of 120, `gui/pages/maps/night_sky.rs` 247 of 265, `gui/pages/maps/world_layer.rs` 134 of 145, `gui/mod.rs` 995 of 1,079, `gui/pages/maps/camera.rs` 495 of 540, `gui/pages/maps/stations.rs` 109 of 125, `gui/pages/maps/directions.rs` 168 of 195, `engine/frame_ws_poll.rs` 1,540 of 1,800, `gui/pages/maps/system_view.rs` 653 of 790, `gui/pages/maps/belts.rs` 318 of 385, `gui/pages/chat/modals.rs` 1,154 of 1,550, `gui/pages/maps/controls.rs` 93 of 125, `gui/pages/chat/right_panel.rs` 351 of 600.
- **Size:** 406,725 lines in 1,105 files, 106,537 of them in 334 test files.
- **Line budgets** (`tests/file_size_ratchet.rs`, in `just lints`; lines now of the budget, closest first): `gui/pages/chat/left_panel.rs` 1,899 of 1,900, `gui/pages/maps/overlays.rs` 469 of 470, `gui/pages/maps/sky_events.rs` 464 of 465, `gui/loaders.rs` 1,646 of 1,650, `gui/pages/maps/ship_view.rs` 408 of 410, `gui/pages/maps/planet_view.rs` 430 of 435, `gui/pages/maps/mod.rs` 350 of 355, `gui/pages/maps/search.rs` 236 of 240, `gui/pages/maps/scene.rs` 142 of 145, `gui/pages/maps/bodies.rs` 347 of 355, `gui/pages/maps/time_bar.rs` 244 of 250, `gui/pages/chat/composer.rs` 663 of 680, `gui/pages/maps/galaxy_view.rs` 370 of 380, `gui/pages/maps/body_list.rs` 355 of 365, `gui/pages/maps/you_layer.rs` 267 of 275, `gui/pages/chat/rows.rs` 1,116 of 1,150, `gui/widgets/level_picker.rs` 155 of 160, `gui/pages/chat/p2p_groups.rs` 545 of 565, `gui/pages/maps/labels.rs` 154 of 160, `gui/pages/chat/p2p_group_load.rs` 288 of 300, `gui/pages/maps/orbits.rs` 278 of 290, `gui/pages/chat.rs` 2,703 of 2,830, `gui/pages/construction.rs` 4,059 of 4,250, `gui/state_types.rs` 1,765 of 1,850, `gui/pages/maps/diagram.rs` 114 of 120, `gui/pages/maps/night_sky.rs` 247 of 265, `gui/pages/maps/world_layer.rs` 134 of 145, `gui/mod.rs` 995 of 1,079, `gui/pages/maps/camera.rs` 495 of 540, `gui/pages/maps/stations.rs` 109 of 125, `gui/pages/maps/directions.rs` 168 of 195, `engine/frame_ws_poll.rs` 1,546 of 1,800, `gui/pages/maps/system_view.rs` 653 of 790, `gui/pages/maps/belts.rs` 318 of 385, `gui/pages/chat/modals.rs` 1,154 of 1,550, `gui/pages/maps/controls.rs` 93 of 125, `gui/pages/chat/right_panel.rs` 351 of 600.
- **Gates inside its files** (`#[cfg]` attributes in non-test code, by the feature they name): `native` 305.
- **May use** (the plan): core, first, protocol, ship, terrain, systems, relay, net, renderer, music, ai-protocol; through those, also art. **Uses today** (references in non-test code): core 2,120, net 714, systems 287, ship 283, protocol 281, renderer 175, relay 128, music 108, terrain 36, ai-protocol 17, first 15.
- **May be used by** (the plan): engine, base, app, big-part. **Used today by:** engine 854, base 88.
- **Wrong-way references:** 0 in code; 0 in test code. `node scripts/check-crate-layers.js` fails on any that appears.
- **Its lib tests:** 3,630 tests, and this runs exactly them, checked against every test's name (a libtest filter matches anywhere in a test's name, so each `--skip` drops another crate's module whose name holds a filter):

```
just test-lib --crate humanity-engine gui:: config:: notifications:: links:: log_files:: crash:: start_folder:: games:: software:: this_computer:: media:: web_reader:: instrument_packs:: model_packs:: map_packs:: ai:: updater:: release_update:: engine::protected:: engine::warnings:: engine::dm:: engine::block:: engine::report:: engine::held:: engine::owner:: engine::reach:: engine::key_cards:: engine::group_report:: engine::file_transfer:: engine::friend_code:: engine::choice:: engine::put_answer:: engine::household:: engine::low_impact:: engine::quiet_allow:: engine::mine_tasks:: engine::calendar_notes:: engine::synced_folders:: engine::org_mail:: engine::org_door:: engine::org_chat:: engine::notify:: engine::bg_connections:: engine::mailbox:: engine::call_relay:: engine::call_again:: engine::voice_roster:: engine::member_rows:: engine::frame_ws_poll:: --skip base::links:: --skip relay::api_v2_ai::
```

**Interface: the items other crates reference, most first** (non-test code; a `use a::{x, y}` group counts once, as `a`; an item is a path up to its first capitalised name):

| Item | References | From |
|---|---:|---|
| `gui::GuiState` | 77 | engine 74, base 3 |
| `config::AppConfig` | 25 | engine 15, base 10 |
| `gui::ToastKind` | 24 | engine 24 |
| `gui::GuiPage` | 23 | engine 22, base 1 |
| `gui` | 22 | engine 21, base 1 |
| `gui::theme::Theme` | 13 | engine 13 |
| `gui::garment_textures::GarmentArt` | 11 | engine 11 |
| `config::Capability` | 8 | engine 8 |
| `gui::load_tower_configs` | 8 | engine 8 |
| `gui::pages::chat::norm_server_url` | 8 | engine 8 |
| `gui::pages::where_you_live::starts` | 8 | engine 8 |
| `engine::block::hides_player` | 7 | engine 7 |
| `gui::How` | 7 | engine 6, base 1 |
| `engine::block::is_blocked_person` | 6 | engine 6 |
| `gui::layers::Layer` | 6 | engine 6 |

And 509 more items, 689 references (`node scripts/crate-cards.js --interface humanity-gui` lists them all).
<!-- end generated -->

## Rules

- **No AI model or model runtime, ever** (`ai/`, 2026-11-09). The AI client starts the separate AI
  engine (`crates/humanity-ai-engine/`, never a dependency) and speaks `humanity-ai-protocol` to it;
  `tests/no_ai_in_app_lint.rs` fails on a runtime in the app's manifests or Cargo.lock, or a model file
  in data/ or assets/. Source: the operator, 2026-11-09, "AI needs to be optional, not required"
  (CLAUDE.md, Dual modes); [embeddable-ai.md](../design/embeddable-ai.md), sections 5.1 and 7.
- **Native first; the website mirrors it.** A new UI pattern is built in egui first, then mirrored
  in `web/`; a web feature that adds a pattern asks whether native needs it and either ports it or
  says why not in the design doc. Source: [CLAUDE.md](../../CLAUDE.md), "Rust-first canonical UI",
  "Dual-UI parity" and "Web MIRRORS native"; [ui-system.md](../design/ui-system.md), "Page parity".
- **Colours are theme tokens** from `data/gui/theme.ron`, never `Color32::from_rgb` under
  `src/gui/`; a new colour is a token plus an accessor in `theme.rs` (never a `LEGACY_OFFENDERS`
  entry), and every token is editable in Settings. Source: [CLAUDE.md](../../CLAUDE.md), "One theme
  source", and [ui-system.md](../design/ui-system.md), "Tokens".
- **Every word comes from `data/i18n/en.json` by key** (`t("page.key")`), added with
  `node scripts/i18n-add.js`; every control carries a plain-language hint by key; a jargon word is
  marked `[[term]]` for its glossary card. Source: [CLAUDE.md](../../CLAUDE.md), "One word source",
  and [ui-system.md](../design/ui-system.md), "Words", "Hints" and "The glossary on every page".
- **New widgets go in `src/gui/widgets/`** with a matching CSS class or shared JS component on the
  web, both reading theme tokens. Source: [CLAUDE.md](../../CLAUDE.md), "Universal widgets", and
  [ui-system.md](../design/ui-system.md), "How to add a new widget".
- **Anything a person can configure is reachable in the app,** built in the same increment as the
  feature, or the shell-only debt is logged in [in-app-ops.md](../design/in-app-ops.md). Source:
  [CLAUDE.md](../../CLAUDE.md), "GUI-first configurability".
- **One concept, one word:** "recovery phrase", never "seed phrase"; "no sign-up", never "no
  account"; "Restore from recovery phrase". Source: [CLAUDE.md](../../CLAUDE.md), "Account words",
  held by `tests/terminology_lint.rs`.
- **Say what we will not build, and why, on the screen where the person meets it,** naming whether
  it is a law, a patent or a platform holder's rule. Source: [CLAUDE.md](../../CLAUDE.md), "Saying
  what we will not build, and why".
- **Never trim dev or debug tooling** (the Testing, Bugs, Files and Dev pages, the F2/F3/F4
  overlays) as cleanup. Source: [CLAUDE.md](../../CLAUDE.md), "Forever development".
- **The vault is cryptography:** `config.rs` seals the identity (its row in
  [cryptography.md](../reference/cryptography.md)); read the table before changing it or naming an
  algorithm. The chat-safety files follow [blocking-and-safe-mode.md](../design/blocking-and-safe-mode.md).
- **A page that renders is not yet a page that works:** check a change by interacting with it, not
  only by its snapshot. Source: [ui-system.md](../design/ui-system.md), "Verifying the native UI".

## How to test it

- **Its lib tests:** the `just test-lib` line in At a glance, the headless interaction tests of
  `gui/ui_snapshots.rs` among them (synthetic clicks, no GPU).
- **Snapshots:** `just snapshot <name>` for one page, `just snapshots` for all, `just snapshot-check`
  for "did I break a page I did not touch?". They NEED A GPU: without one each page is skipped and
  the run still exits 0, so read the output and open the PNGs.
- **`just lints`:** `theme_token_lint`, `theme_editor_coverage`, `icon_glyph_lint`,
  `page_registry_lint` (every page in [PAGES.md](../PAGES.md)), `page_parity_lint`,
  `settings_persistence_lint` (a setting survives a restart), `settings_used_lint` (a setting the
  Settings page binds is read by something other than its control, save and load), `i18n_lint`, `terminology_lint`,
  `emdash_lint`, `snapshot_recipe_lint`.
- **The website's twins, in `just rig-tests`:** [i18n-web.test.js](../../scripts/tests/i18n-web.test.js),
  [hints-web.test.js](../../scripts/tests/hints-web.test.js),
  [glossary-terms.test.js](../../scripts/tests/glossary-terms.test.js),
  [a11y-web.test.js](../../scripts/tests/a11y-web.test.js),
  [contrast.test.js](../../scripts/tests/contrast.test.js), and each page's `-web` test.
- **In the running game:** `just verify-screens` (pages on the wall screens, clicked with nobody at
  the keyboard), `just verify-household` (the Household card), `just verify-starts` (choosing a
  start).

## Open work

**Checked against the code 2026-12-11:** removed four items done since the card was written:
BUG-217 (a desktop task never saved: FIXED 2026-11-02, [BUGS.md](../BUGS.md) BUG-217, my tasks
kept on the device in `gui/mine_tasks.rs`), the Garden views and per-tile keys (DONE 2026-10-31,
[PRIORITIES.md](../PRIORITIES.md), "NOW (2026-10-24)"), the WCAG 2.1 AA audit (written,
[wcag-audit-2026-10-23.md](../design/wcag-audit-2026-10-23.md)), and the stale TIER 3 note about
the glossary widget (PRIORITIES TIER 3 item 5 now names `gui/widgets/glossary_text.rs`). Pointers
name PRIORITIES sections, not item numbers, which move.

- **Accessibility:** no desktop screen reader yet (AccessKit must exist before the window is shown);
  191 desktop Tab stops still have no name (Laws 189, Bug report 2: the ratchet `UNNAMED_TODAY` in
  `gui/a11y_tests.rs`, down from 233); what the audit found is left to fix; a hint on every
  control (the ratchet in `tests/i18n_lint.rs`, [words-i18n.md](../design/words-i18n.md)). Source:
  [PRIORITIES.md](../PRIORITIES.md), "NOW (2026-10-24)" item 8, and "TIER 3: UX accessibility (the
  ELI5 mandate)" items 1 and 4.
- **The other limited fields** (a Files item's title and description, a category's name, a note on
  a takedown: `pages/files/add.rs`, `edit.rs`, `admin.rs`, `takedown.rs`) still stop typing at
  their limit (`char_limit`); each can take the over-limit widget when its form gets a save that
  can say why. Source: PRIORITIES.md, "NOW (2026-10-24)" item 8b.
- **Rung 4 cuts gui,** leaving the engine on top. The engine-folder files it owns move into its crate
  then, and their `crate::engine::` paths change; its test code's wrong-way references (At a glance)
  move first. Pages stay one crate because every page uses `GuiState`. Source:
  [crate-split.md](../design/crate-split.md).

## Requests from other crates

This crate's mailbox. A session working in another crate that needs something here (an item made
`pub`, a function moved down, a behaviour changed) adds one line; the session that does the work
deletes it in the same commit, so the commit keeps the record. One line per request, in this form
(`node scripts/crate-cards.js --check` holds it):

`- 2026-11-02, from humanity-engine (the sim runner session): what is needed. Why: the reason.`

None yet.

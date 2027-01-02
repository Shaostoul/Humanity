# The developer pages: the tools for building, debugging and inspecting HumanityOS from inside it

**Status (2026-12-11):** built, and permanent. The Dev page (`dev_tab.rs`, 2026-10-20) replaced
the Platform tab; its parts became the top menu's Dev row on 2026-11-03 (navigation rung 2). Its
pieces carry their own dates: the F2, F3 and F4 overlays v0.482, the developer's tools v0.777,
Travel v0.791, the weather panel F11 v0.1050, the Planet Tuner v0.1120, the F10 cloud panel
v0.1254.4, Claude 2026-10-22, Journal 2026-10-24, AI 2026-11-09, the Music card 2026-11-06, the
Simulation card 2026-11-15. Performance is at its increment 1 (measure); its budget editor and
governor are planned.
**Code:** `src/gui/pages/dev_tab.rs`, `dev.rs`, `dev_music.rs`, `dev_sim.rs`, `dev_ai.rs`,
`dev_journal.rs`, `dev_agents/` (4 files), `performance.rs`, `planet_tuner.rs`, `cloud_dev.rs`,
`weather_panel.rs`, `diagnostics.rs`, `testing.rs`, `bugs.rs`; the website's `web/pages/dev.html`,
`dev-app.js`, `dev-claude.js`, `bugs.html`, `widgets.html`, `ops.html`.
**Data:** `data/gui/navigation.json` (the Dev row), `data/gui/dev_tests.json` (F10's test
requests), `data/testing/qa_tasks.json`, `data/bugs/taxonomy.json`, `data/dev/journal_kinds.json`,
`data/planets/<id>.ron` (what the Planet Tuner edits), `data/keybinds.toml` (the developer keys).
**Related:** [docs/ai/mcp.md](../ai/mcp.md) (the dev MCP server and the game's dev IPC),
[docs/ai/game-boots.md](../ai/game-boots.md), [artificial-planet.md](artificial-planet.md),
[resource-budgets.md](resource-budgets.md), [play-journal.md](play-journal.md),
[embeddable-ai.md](embeddable-ai.md), [headless-sim-runner.md](headless-sim-runner.md),
[in-app-ops.md](in-app-ops.md).

## 1. What it is for, and the rule that protects it

These pages exist so the operator and the AI agents can build, debug and inspect the game without
a terminal: CLAUDE.md's GUI-first rule applied to development itself. The F10 panel's origin says
it well: the operator, "Since we want GUI buttons for everything."

**They are permanent.** CLAUDE.md, "Forever development" (operator, 2026-07-05): "There is no
knowable finished state. Debugging tools, diagnostics (F2/F3/F4 overlays, the screenshot command),
the Testing/Bugs/Files/Dev pages, dev hubs and any inspection or instrumentation are PERMANENT,
load-bearing infrastructure." So none of what this document lists is ever trimmed as cleanup; when
unsure whether something is fluff or dev tooling, keep it and ask. A dev overlay that gets in the
way is made click-through, not removed (`diagnostics.rs`, 2026-11-15).

## 2. How it works

### 2.1 The Dev row and the Dev page

The top menu's Dev category (`data/gui/navigation.json`, id `dev`) lists: Bugs, Testing,
Performance, Planet Tuner, Claude, Journal, AI, and on the website only Ops and Widgets. Bugs and
Testing are pages of their own (`GuiPage::BugReport`, `GuiPage::Testing`); the other five are
parts of the one Dev page, opened by setting `GuiState.shell.active_dev_section` to an id of
`dev_tab::SECTIONS` (`dev`, `performance`, `planet_tuner`, `claude`, `journal`, `ai`;
`gui/navigation.rs` refuses a part not listed there). The Dev button itself opens `FIRST_SECTION`,
the developer's tools.

They are listed while `theme.nav_dev_visible` is on (Settings > Look and language, "Developer mode";
default on during development; `src/gui/theme.rs` says it "will flip to OFF at v1.0 unless the user
opts in"), in every menu: the rows, the corners, the Menu page and the title screen. Off, the entries the
file marks `developer` are left out of them all and open by their address as before; Bugs stays, because
people report problems there ([navigation-redesign.md](navigation-redesign.md) 13.31). Checked against the
code 2026-12-25 (`src/gui/navigation/developer.rs`).

| Part | Code | What it shows and does |
|---|---|---|
| The developer's tools | `dev.rs` | The Music card (`dev_music.rs`: the danger knob and what the music is doing), the Simulation card (`dev_sim.rs`: runs `HumanityOS --sim soak --days 7` as its own below-normal process, the in-app twin of `just sim-soak`), the Characters card (Show skeletons, Feet on the world) and the Image card (what temporal anti-aliasing sees). Travel, fly mode, the creature spawner and the walk-up creature editor (G) moved to the Cheats page on 2026-12-11 ([cheats.md](cheats.md)) |
| Performance | `performance.rs` | Four live pies (GPU, CPU, VRAM, RAM) over one registry of systems, from `humanity_core::frame_costs`: "where does my machine go?" answered in the app. Read-only (increment 1 of resource-budgets.md) |
| Planet Tuner | `planet_tuner.rs` | A readout of where you stand (gravity at your altitude, temperature, air pressure, magnetic field, breathability) and editors over the current planet's `PlanetDef`; Save writes only the changed fields into `data/planets/<id>.ron` through `assets::ron_edit`, keeping its comments, and hot reload rebuilds the planet within a frame ([artificial-planet.md](artificial-planet.md), "In-game tuning") |
| Claude | `dev_agents/mod.rs`, `read.rs`, `delivery.rs` | What the AI agents are doing, read only from this computer's files: worktrees with branch, last commit and uncommitted files, handoff notes (`.claude/handoff/*.md`), the newest journal decisions, the top of PRIORITIES TIER 0, the version against the newest GitHub release, whether the taskbar exe holds this tree's code (the Rust twin of `scripts/check-delivery.js`), the share guard, disk guard, rigs' boot lock and build slot |
| Journal | `dev_journal.rs` | The play journal: each kind's count and latest event, the F8 marks with their pictures, Mark this moment, Open the folder, Clear the journal (asking first) |
| AI | `dev_ai.rs` | The AI engine: which one (installed or the developer's fake), its state, process, job object, priority and memory; Start, Stop, Stop as a crash, Try again, a test question, status; the reuse switch's effect live; "pretend this PC has {n} GB free" so Settings > AI shows every memory notice |

The developer's tools need the Dev play mode ("Switch the play mode to Dev in Settings >
Gameplay"); since the cheats moved to their own page (2026-12-11, [cheats.md](cheats.md)) they no
longer ask for the cheats switch, which is the Cheats page's: they look inside the game and change
nothing it allows.

### 2.2 Bugs and Testing

- **Bugs** (`bugs.rs`, `GuiPage::BugReport`, for everyone, both apps): file a bug against the
  connected server and read what others filed, through `POST /api/bugs` and `GET /api/bugs` (the
  relay's `bug_reports` table). Severity and category from `data/bugs/taxonomy.json`. Until v0.851
  it saved nothing; its header records that fix.
- **Testing** (`testing.rs`, desktop only): a checklist from `data/testing/qa_tasks.json` of what
  the developer wants the operator to check; Mark Passed and Report Issue post a `[QA]` message to
  the active chat channel for the next session to read.

### 2.3 The developer keys and their panels

The keys are data, in the `[developer]` table of `data/keybinds.toml` (and rebindable like any
other key: [settings-page.md](settings-page.md)); F1 (`keymap_overlay`) lists them.

| Key | Action | What it opens | Code |
|---|---|---|---|
| F2, F3, F4 | `perf_overlay`, `network_overlay`, `system_overlay` | Painted readouts in the top-right corner: performance (FPS, frame time, a sparkline, entity count), network (connection, server, members online, messages), system (process memory, uptime, build) | `diagnostics.rs` |
| F6 | `save_bookmark` | A save bookmark | the engine |
| F7 | `debug_console` | The latest log lines over everything (F12 until 2026-12-24, when that became the screenshot key) | `humanity_core::debug::draw_debug_console` |
| F8 | `play_mark` | A mark in the play journal | `humanity_core::play_journal` |
| F9 | `fly_mode` | Fly mode, a cheat (no gravity, through walls; the Cheats page's switch, [cheats.md](cheats.md)) | the engine (`MoveMode::from_dev_flight`) |
| F10 | `cloud_dev_panel` | The cloud dev panel: the cloud bisect toggles as checkboxes, driving the same renderer flags the showcase pins set, so the two can never disagree; a red TEST tag marks rows `data/gui/dev_tests.json` asks the operator to try | `cloud_dev.rs` |
| F11 | `weather_panel` | The live weather panel: presets from glassy calm to hurricane, conditions, wind and intensity (wind also drives the sea state) | `weather_panel.rs` |

The overlays are painted with `widgets::painted_card` on the tooltip layer and take no click
(`tests/layer_lint.rs` refuses an Area there), so they never steal a click from the page beneath.

### 2.4 The same knobs for an AI

Many dev knobs an operator can press are also reachable by an AI agent through the running game's
dev IPC and the dev MCP server (`src/engine/ipc.rs`, `src/engine/mcp/`; [docs/ai/mcp.md](../ai/mcp.md)),
and the reverse is the rule: "every dev knob an AI or operator can reach over IPC must also be a
button" (`cloud_dev.rs`, the reason the F10 panel was built). The Music card's knob is the `music_intensity` and `music_breach` showcase verbs;
Show skeletons is `skeletons`.

### 2.5 The website's mirror

`web/pages/dev.html` (Dev) holds the website's own tools in the app's look since 2026-12-21
(web-native-parity.md rung 4), a tab each with its own address: every icon and its thickness
(`#icons`), every file the server lists (`#files`, `GET /api/asset-manifest`), the gaps, corners and
letter sizes (`#pieces`), every colour and size of theme.css and whether Settings changes it
(`#colours`), and Claude (`#claude`). Its lists are read, never typed in `dev-app.js`. The Dev strip
(navigation-redesign.md 13.23) lists the other parts; a bar without one gets a row of links. The Claude
tab (`dev-claude.js`) shows what a website can reach (this server's releases, main as of the last
deploy, the journal the site serves) and says plainly what it cannot; the same words keys
(`dev_claude.*`) serve both apps. The website also has `widgets.html` (a widget sandbox and
reference; on the desktop the test bench is Theme > Buttons and sizes), `ops.html` (what the server and this browser are, the admin map of the app's Server settings, and
the developers' commands, `data/admin/dev_commands.json`; navigation.json names its desktop twin as
the planned Servers page's part for servers you run, today the Relay Control page) and
`bugs.html`. Testing, Performance, Planet Tuner, Journal and AI are desktop only (navigation.json
marks them `desktop_only`).

## 3. Data and modding

| File | Format | What it holds | Reload |
|---|---|---|---|
| `data/gui/navigation.json` | JSON | The Dev row's items, each with its page or Dev `section` | Read at start and built into the exe |
| `data/gui/dev_tests.json` | JSON | F10's "please test this" requests: `label` (the start of the row's English name, the one its `test_mark` call passes, whatever language the row is shown in), `note` (what to do and expect) | Re-read when the file changes (an AI edits it during a session); a missing or broken file means nothing to test |
| `data/testing/qa_tasks.json` | JSON | The Testing page's checklist | Read by `testing.rs` |
| `data/admin/dev_commands.json` | JSON | The commands the website's Ops page lists, each a recipe of the justfile (`scripts/tests/ops-look-web.test.js` holds them to it) | Read when the page opens |
| `data/bugs/taxonomy.json` | JSON | Bug severities and categories | Read by `bugs.rs` |
| `data/dev/journal_kinds.json` | JSON | The journal's kinds; their words are `dev_journal.kind_<id>` in `data/i18n/en.json` | A new kind is a data row, a words key and a `record()` call |
| `data/planets/<id>.ron` | RON | A planet's physics; the Planet Tuner writes single fields | Hot reload within a frame |
| `data/keybinds.toml` `[developer]` | TOML | The developer keys | Read again when saved |

## 4. Interfaces

- **Requests to the engine**: `GuiState.acting.pending_cheat_spawn`, `pending_cheat_teleport`, `dev_fly_*`,
  the renderer's cloud flags (F10), the weather state (F11).
- **Readouts from the engine**: `PlanetTunerReadout` (`engine::frame_lock::publish_planet_tuner_readout`),
  `MusicDev::readout` (`engine/music.rs`), `humanity_core::frame_costs` (Performance), the diagnostics
  fields sampled each frame.
- **Processes started**: the soak (`dev_sim.rs`, this exe with `--sim soak`), git and one GitHub
  request (Claude), the AI engine (`dev_ai.rs`).
- **Routes**: `/api/bugs` (Bugs); Testing posts a chat message.

## 5. Rules that must stay true

- **Never trimmed** (CLAUDE.md, "Forever development").
- **Nothing on the frame but drawing**: Claude's readers run on short-lived threads at fixed rates
  (small files every 3 s, git every 10 s, the delivery check every minute, GitHub every ten
  minutes) only while the panel is on screen; the Journal reads at most every two seconds.
- **Claude is read-only**: it writes no file, takes no lock, and runs git with optional locks off,
  so it never holds an agent's index.
- **Dev tools obey Play mode** (the cheats, on their own page, obey the cheats switch too).
- **Overlays take no click** (`tests/layer_lint.rs`).
- **Reuse obeys the switch**: F10's test requests are kept only while the file's time matches
  (`reuse::keeps`), and with reuse off the file is read every time.
- **Every IPC knob has a button**, and the button drives the same flag.

Tests: `src/gui/pages/dev_tab_tests.rs`, `dev_journal_tests.rs`, `performance_layout_tests.rs`,
`dev_agents/tests.rs`, the F10 panel's own click test in `cloud_dev.rs`, the website's
`scripts/tests/dev-claude-web.test.js`. Snapshots: `tests/snapshots/dev_tab.png`, `dev_claude.png`,
`dev_ai.png`, `performance.png` (and `_narrow`, `_wide`), `planet_tuner.png`, `cloud_dev.png`,
`cloud_dev_collapsed.png`.

## 6. Limits and known gaps

- **Performance only measures**: the budget editor (increment 2) and the governor that enforces it
  (increment 3) are not built ([resource-budgets.md](resource-budgets.md)); the page says the
  ceilings arrive later.
- **Many dev strings are written in English in the code** (the Dev page's gate messages, the F10
  panel's checkbox labels), held by the `tests/i18n_lint.rs` budget rather than keyed.
- **The F10 panel holds cloud toggles only**; other renderer bisects still go through the showcase
  pins over IPC.

## 7. What is next

Written plans: Performance increments 2 and 3 ([resource-budgets.md](resource-budgets.md)); the
walk-up editing of an existing creature ("a later increment", `dev.rs` header); a world inspector
and time and weather control are named as future instrumentation in the same header. The v1.0 flip
of Developer mode to off by default (theme.rs, PAGES.md).

## 8. Where to look

- `src/gui/pages/dev_tab.rs`: the Dev page and its `SECTIONS`.
- `src/gui/pages/dev.rs`, `dev_music.rs`, `dev_sim.rs`: the developer's tools.
- `src/gui/pages/performance.rs`, `planet_tuner.rs`, `dev_journal.rs`, `dev_ai.rs`: the other parts.
- `src/gui/pages/dev_agents/`: Dev > Claude.
- `src/gui/pages/cloud_dev.rs`, `weather_panel.rs`, `diagnostics.rs`: the F10, F11 and F2 to F4
  panels.
- `src/gui/pages/bugs.rs`, `testing.rs`: Bugs and Testing.
- `src/engine/frame_keys.rs`: where the developer keys toggle their panels.
- `web/pages/dev.html`, `dev-app.js`, `dev-claude.js`, `widgets.html`, `ops.html`: the website.

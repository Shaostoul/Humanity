# 02-ARCHITECTURE

**Checked against the code 2026-12-11:** rewritten as the current overview. Corrected: the
workspace has nine member crates besides the root, not five (and `crates/` is live, not the dead
path the old history note called it); the relay build still compiles wgpu (the renderer module is
not gated yet); nothing builds the `wasm` feature; the relay has no `core/` folder; the systems,
the frame and physics are described as they run (24 systems registered, rapier dormant); and the
data hot reload is the core's watcher plus the engine's gates, not `src/assets/` alone.

This is the one-page map of how HumanityOS is put together. Each section links the document that
goes deeper. The rules every agent must follow are in [CLAUDE.md](https://github.com/Shaostoul/Humanity/blob/main/CLAUDE.md); where code
lives, file by file, is [code-map.md](https://github.com/Shaostoul/Humanity/blob/main/docs/ai/code-map.md); one crate's rules and interface are its
card in [docs/crates/](https://github.com/Shaostoul/Humanity/blob/main/docs/crates/README.md).

## 1. One workspace, one program

HumanityOS is a **Cargo workspace** that compiles into one program, `HumanityOS.exe`. Its members
(the root `Cargo.toml`, `[workspace] members`, on 2026-12-11):

| Crate | Folder | What it is |
|---|---|---|
| `humanity-engine` | `src/` | The root package: the app, the frame, the relay, the GUI, the renderer, the network, and the binary |
| `humanity-core` | `crates/humanity-core/` | The bottom layer: the ECS, the data store and hot reload, audio, storage paths, the dormant physics wrapper, frame costs, the reuse switch |
| `humanity-protocol` | `crates/humanity-protocol/` | What the app and the server agree on byte for byte: canonical encoding, signed objects, signed requests, key cards |
| `humanity-ship` | `crates/humanity-ship/` | The home and the ship as places: layouts, walls and collision segments, doors, machines, the station |
| `humanity-terrain` | `crates/humanity-terrain/` | Planets as shapes and numbers: the planet definitions, heightmaps and patches, oceans, grass and trees as data, map packs |
| `humanity-systems` | `crates/humanity-systems/` | The simulation: farming, food and the body, crafting, creatures, weather, the save's shape, the surface walk |
| `humanity-music` | `crates/humanity-music/` | The game's own music, composed live, and the ship's hum |
| `humanity-animation` | `crates/humanity-animation/` | Character animation as plain Rust |
| `humanity-art` | `crates/humanity-art/` | Pictures worked out from recipes, begun with chalk drawings |
| `humanity-ai-protocol` | `crates/humanity-ai-protocol/` | The messages the app and its separate AI engine speak |
| `humanity-dm` | `crates/humanity-dm/` | Direct-message sessions with forward secrecy |

`crates/humanity-ai-engine/` (the separate `humanity-ai.exe`) is excluded from the workspace on
purpose and built only by `just ai-engine`, so no build of the app can pull in a model runtime
(`tests/no_ai_in_app_lint.rs`; AI is optional, never required).

**The crate split** ([crate-split.md](https://github.com/Shaostoul/Humanity/blob/main/docs/design/crate-split.md)) is cutting `src/` into crates by
layer, a rung at a time: rungs 0 to 2 are done (2026-10-31 to 2026-11-02: core, protocol, ship,
terrain, systems), rung 3 (relay, net, renderer) is next, then rung 4 (the GUI). The planned layers
are `scripts/crate-layers.json`; every planned crate already has a card in `docs/crates/`, so the
relay, net, renderer, GUI and engine cards describe folders of `src/` today. Each crate may use only
the crates below it (the cards' "May use" column).

## 2. Feature flags: one source, three builds

| Build | Command | What it holds |
|---|---|---|
| `native` (default) | `cargo build --features native` | The desktop app: window, renderer, GUI, game, network client, audio, and the relay too (`native` includes `relay`), so a desktop can host its own server |
| `relay` | `cargo build --features relay --no-default-features` | The headless server the VPS runs as `HumanityOS --headless`: no window, GPU or GUI. CI builds and deploys it, which is why every Rust change is checked with this feature set too |
| `mesh` | adds to `relay` | LoRa radio support through a serial port; nothing constructs it yet |
| `wasm` | (none) | The browser build. Nothing builds it today: no CI job, no recipe ([kiss-pass.md](https://github.com/Shaostoul/Humanity/blob/main/docs/design/kiss-pass.md)) |

Two honest notes. The `relay` build still **compiles** wgpu, because `pub mod renderer;` in
`src/lib.rs` is not gated and `wgpu` is a plain dependency; it never opens a GPU, and rung 3 of the
crate split moves the renderer out. And a new module that touches the GUI, the renderer, saves or
the game's state gets `#[cfg(feature = "native")]`, or the relay build (and the deploy) breaks.

The website (`web/`) is plain HTML, JavaScript and CSS served by nginx; it mirrors the native app,
which is the source of truth for every UI pattern.

## 3. How the program starts and runs

`src/program.rs` reads the command line: `--headless` runs the relay, `--sim <mode>` runs a headless
simulation (soak, ladder, walk, verbs), a few one-shot commands sign releases or check a relay's
database, and everything else starts the desktop app through `humanity_engine::run()`.

The desktop app is a **winit event loop**: `src/lib.rs` makes the tray and the window, and on
`resumed` opens the GPU and builds `EngineState` (`src/engine/engine_boot.rs`), the one struct that
holds everything. The app opens on its pages; the 3D world is built when the person goes into a world
(Start, Continue or Play on the Game page).

**Each frame** is one `RedrawRequested`: 40 stages, each its own `src/engine/frame_<stage>.rs`.
The first thirteen are the **step** (the simulation: movement, collision, the systems' tick, the
game rules), run by `frame_step::run` with no GPU needed; the rest are input, the view (drawing)
and the frame's tail. The stage table, in order, and the rule that keeps it in step with
`tests/frame_split_lint.rs`: **[frame-loop.md](https://github.com/Shaostoul/Humanity/blob/main/docs/design/frame-loop.md)**. New frame work goes in
its stage's file, never back into `lib.rs` (about 1,300 lines).

The step is the same code a headless run steps (`--sim walk`, `--sim verbs`, and the soak through
`frame_sim`), which is how the simulation is tested for game days without a window
([headless-sim-runner.md](https://github.com/Shaostoul/Humanity/blob/main/docs/design/headless-sim-runner.md)).

## 4. The simulation

- **The ECS** is `hecs` behind a thin wrapper in `humanity-core` (`GameWorld`, the `System` trait,
  `SystemRunner`); the systems live in `humanity-systems`. **24 systems** are registered in tick
  order in `src/engine/sim_boot.rs`, 15 more are written and deferred with a reason each, and they
  talk to the pages through a type-erased `DataStore` of locked slots. The farm runs on its own
  clock. All of it: **[ecs-and-systems.md](https://github.com/Shaostoul/Humanity/blob/main/docs/design/ecs-and-systems.md)**.
- **Movement and collision** are geometric: walls, doors, steps and guards are swept 2D segments
  with heights, floors are found by height, gravity and falls are integrated by the walk. rapier3d is
  linked but never stepped: **[physics-and-collision.md](https://github.com/Shaostoul/Humanity/blob/main/docs/design/physics-and-collision.md)**.
- **Planets** are f64 all the way to the terrain sampler; the solar system's bodies are
  `humanity_core::cosmos`.
- **Determinism:** a seeded run decides the same way every time (per-system random streams,
  `tests/sim_random_lint.rs`).

## 5. What a person sees

- **The GUI** is egui, immediate mode (`src/gui/`): every page, the widgets, the theme from
  `data/gui/theme.ron`, every word from `data/i18n/en.json`. Pages: [PAGES.md](https://github.com/Shaostoul/Humanity/blob/main/docs/PAGES.md);
  conventions: [ui-system.md](/library#ui-system).
- **The renderer** is wgpu (`src/renderer/`): physically based materials, the planet's patches,
  sky and clouds, shadows, plants, characters. Rules for changing it, and why every change boots
  the game into the world before it counts: [renderer.md](https://github.com/Shaostoul/Humanity/blob/main/docs/ai/renderer.md).
- **Sound** is one kira mixer for everything but voice calls:
  **[audio-engine.md](https://github.com/Shaostoul/Humanity/blob/main/docs/design/audio-engine.md)**.

## 6. The network and the server

- **The relay** (`src/relay/`) is an axum server: the WebSocket relay, the REST routes, SQLite
  storage (`src/relay/storage/`, one module per domain), federation between servers, uploads,
  calls' forwarding and the admin routes. Folders: `handlers/`, `storage/`, `transport/`, `admin/`,
  `backup_stream/`. Its card: [humanity-relay.md](https://github.com/Shaostoul/Humanity/blob/main/docs/crates/humanity-relay.md).
- **The client side** (`src/net/`) is the WebSocket client, the shared world's sync
  (`NetSyncSystem`, ticked by the copresence stage), sealed direct messages, calls and voice, and
  device-to-device files. Its card: [humanity-net.md](https://github.com/Shaostoul/Humanity/blob/main/docs/crates/humanity-net.md).
- **Identity:** no sign-up and no passwords stored on any server. A person's key lives on their own
  device, backed up by a 24-word recovery phrase; their signed profile replicates across federated
  servers. Which algorithms do what is only ever quoted from
  [cryptography.md](https://github.com/Shaostoul/Humanity/blob/main/docs/reference/cryptography.md). Storage, signed objects and federation:
  [storage-architecture.md](https://github.com/Shaostoul/Humanity/blob/main/docs/design/storage-architecture.md).

## 7. Data, assets and the dev tooling

- **`data/`** is the hot-reloadable game and platform data (CSV, TOML, RON, JSON), shipped beside
  the exe; mods are edits there. Anything that can exist more than once is a data file
  ([infinite-of-x.md](/library#infinite-of-x)). A file watcher (`humanity_core::hot_reload`)
  reports changed files and the engine's gates (`src/engine/hot_reload_gates.rs`) rebuild what each
  needs; the simulation's registries are read again at world entry, not live.
- **`assets/`** is the shared media (icons, shaders, models, textures, audio); `schemas/` defines
  the data files' shapes; `src/assets/` (`AssetManager`) loads and keeps data files and models,
its kept copies dropped by the hot-reload gates when their file changes.
- **The dev tooling is permanent** (CLAUDE.md, "Forever development"): the F2, F3 and F4 overlays,
  the Dev pages, the rigs under `scripts/`, and the dev IPC and dev MCP endpoint that drive a running
  game ([dev-ipc.md](https://github.com/Shaostoul/Humanity/blob/main/docs/design/dev-ipc.md), [mcp.md](https://github.com/Shaostoul/Humanity/blob/main/docs/ai/mcp.md)).

## 8. Rules you must follow

They are in CLAUDE.md and enforced by tests; in brief:

1. **GUI-first.** Anything a person can configure is reachable inside the app, not only from a
   terminal.
2. **Rust-first UI, web mirrors.** New UI patterns are built in native egui first.
3. **One theme source, one word source.** Colours from `theme.ron`, words from `en.json`, never
   literals in code.
4. **Infinite-of-X.** No hardcoded lists of domain objects.
5. **Dual-UI parity.** A new web pattern is ported to native, or the reason it is not is written
   down.
6. **The relay build must compile** (`node scripts/warnings-ratchet.js relay`, which also builds the crates' tests with the relay
   feature set).

## 9. Where to go next

- [frame-loop.md](https://github.com/Shaostoul/Humanity/blob/main/docs/design/frame-loop.md): start-up and the frame's stages, in order.
- [ecs-and-systems.md](https://github.com/Shaostoul/Humanity/blob/main/docs/design/ecs-and-systems.md): the ECS and the 24 systems.
- [physics-and-collision.md](https://github.com/Shaostoul/Humanity/blob/main/docs/design/physics-and-collision.md), [dev-ipc.md](https://github.com/Shaostoul/Humanity/blob/main/docs/design/dev-ipc.md),
  [audio-engine.md](https://github.com/Shaostoul/Humanity/blob/main/docs/design/audio-engine.md).
- [docs/crates/README.md](https://github.com/Shaostoul/Humanity/blob/main/docs/crates/README.md): the crate cards.
- [code-map.md](https://github.com/Shaostoul/Humanity/blob/main/docs/ai/code-map.md): every source file, one line each.
- [03-MODULE-MAP.md](/library#03-module-map): what each domain is for, in plain language.
- [06-SOURCE-OF-TRUTH-MAP.md](/library#06-source-of-truth-map): which file wins when docs disagree.
- [engine-architecture.md](https://github.com/Shaostoul/Humanity/blob/main/docs/design/engine-architecture.md): the v1.0 engine target (a design,
  not the code as built).

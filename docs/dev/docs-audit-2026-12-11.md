# Documentation audit: 2026-12-11

The operator asked to "audit and update and create any missing developmental design documents for
HumanityOS ... the markdown files describing all of the systems in detail", and to "work on the
tutorial content for anyone wanting to mod/develop the game". This file records what was checked,
what changed, what was found in the code along the way, and what is left. It is a dated record: do
not rewrite it; the next audit writes its own (the one before this is
[docs-audit-2026-07-23.md](docs-audit-2026-07-23.md)).

## 1. How it was done

1. **Seven read-only auditors**, one per area (engine and platform, GUI, network and relay, renderer,
   simulation systems, world, tutorials), read every design document in their area against the code
   at main `12610f0de` and gave each a verdict: CURRENT, STALE (with the doc line and the code fact),
   SUPERSEDED, SNAPSHOT (a dated record, never rewritten) or PLANNED-BUT-BUILT. They gave about 340
   verdicts: 145 current, 121 stale, 40 superseded, 26 snapshots, 11 planned but built. Each also
   listed the systems with code and no document.
2. **About thirty writers**, each owning a named set of files, fixed the stale documents, added a
   "Superseded" banner pointing at the successor where a document had been overtaken, and wrote the
   missing ones. Every system document follows the same eight parts: what it is for, how it works,
   data and modding, interfaces, rules that must stay true, limits and known gaps, what is next, and
   where to look.
3. **Every claim was checked in the code before it was written**, and the writers were told that the
   audit reports were leads, not facts. About one lead in twenty turned out wrong.
4. **Three fact-checkers** then re-read nine of the new documents (the engine frame, the systems, the
   world load, hot reload, key bindings, mods, the relay, its request checks and direct messages)
   claim by claim. They checked about 340 claims and found about 35 wrong or misleading; the
   corrections were applied, each re-checked in the code first.

## 2. What the audit found, in patterns

- **Status lines lag the code.** The most common STALE verdict was a header saying "planned" or "next
  rung" over a body describing something built months ago, or the reverse.
- **Reload promises.** About a dozen documents, schema headers and data-file headers promised that an
  edited data file is picked up by leaving and re-entering the world, or "hot-reloadable via
  FileWatcher". The truth, checked 2026-12-11: the data registries are read at startup
  (`src/engine/engine_boot.rs:157`) and once more the first time the 3D world opens
  (`src/engine/world_load.rs:466`). `world_loaded` is set at `world_load.rs:582` and never set back,
  so re-entering re-reads nothing, and an edit made after the world has opened needs a restart. What
  does reload live is listed in [hot-reload.md](../design/hot-reload.md). Every such claim found was
  corrected, including the source comment at `world_load.rs:463-465` that started it.
- **Registered is not working.** Several systems are registered and tick but do nothing a player can
  reach (the 24 registered and 15 deferred systems are listed in
  [ecs-and-systems.md](../design/ecs-and-systems.md)).
- **Built and never wired.** The mods framework (`crates/humanity-core/src/mods/`, `ModLoader`) has
  no caller; the documents now say so ([mods.md](../design/mods.md)), and `data/mods/README.md` no
  longer promises that it loads.
- **Data nothing reads.** 14 of the 24 rows in `data/game.csv`, `data/biomes.ron`,
  `data/identity/trust_weights.ron`, `data/economy.ron`, `data/components.csv`, and 36 of the 73
  WGSL files under `assets/shaders/`. The files' headers now say so where the audit touched them.
- **Pointers to retired documents.** Many links still sent readers to decision briefs and plans that
  had been settled elsewhere (the one game clock, the readable web, the gameplay loops); they now
  point at the documents that hold the answer.

## 3. What changed

**New system documents (57, under `docs/design/`).** The engine: `frame-loop`, `ecs-and-systems`,
`physics-and-collision`, `dev-ipc`, `audio-engine`, `input-and-key-bindings`, `hot-reload`,
`config-and-data-folders`, `mods`, `updater`, `downloadable-packs`. The renderer: `render-frame`,
`materials-and-pipelines`, `lighting`, `atmosphere-and-sky`, `clouds`, `water-rendering`,
`ground-materials`, `procedural-trees`. The world: `home-and-ship-structure`,
`world-frames-and-coordinates`, `world-load-sequence`, `planet-terrain`, `planet-vegetation`,
`build-editor`, `world-interactions`, `movement-aboard`, `home-machines`. The simulation:
`farming-crop-model`, `body-and-health`, `farm-animals`, `creatures-and-combat`, `crafting`,
`game-economy`, `world-save-format`, `game-clock`, `vehicles-and-flight`, `building-in-the-world`. The
app: `gui-architecture`, `web-shell`, `words-i18n`, `markdown-reader`, `files-page`, `settings-page`,
`server-settings-page`, `apps-page`, `dev-pages`, `unlock-and-recovery-phrase-ui`. The server and
network: `relay-architecture`, `relay-request-checks`, `direct-messages`, `accounts-on-a-server`,
`server-owner`, `calls-and-voice-rooms`, `desktop-network-client`, `files-server`,
`credentials-and-trust`.

**The design index.** [docs/design/README.md](../design/README.md) now lists all 300 documents by
subsystem, with the superseded ones and the dated records in their own sections.

**The modding track (`docs/user/creating/`, for people with a text editor and no programming).**
New: [modding-basics.md](../user/creating/modding-basics.md) (start here), `key-bindings`,
`tuning-numbers`, `themes`, `sharing-a-mod`, `ship-and-home` (replacing `spaceship.md`, deleted),
`items`, `creatures`, `skills`, `status-effects`, `characters`, `weather-and-climate`,
`translations`, `top-menu`, `how-to-procedure`. The ten existing guides (quest, plant, planet, room
structure, recipe, vehicle, furniture, audio file, 3D model, music genre) were corrected against the
loaders, each with a dated check line. Every example row was compared field by field with the Rust
struct that reads it; none was run through the game itself (no game was booted for this audit).

**The developer on-ramp (`docs/contributor/`, `docs/dev/`).** New: `setup-windows`, `setup-linux`,
`first-build-and-run`, `dev-loop`, `checks-and-lints`, `words-and-docs`, `first-pull-request`, and
the walkthroughs `docs/dev/adding-a-system`, `adding-a-relay-route`, `adding-a-lint`,
`adding-a-setting`. `development_loop.md` and `validate_data.md` carry Superseded banners;
`CONTRIBUTING.md`, the contributor index, `00-START-HERE.md`, and the six existing `docs/dev/adding-*`
guides were brought up to date.

**Two in-app How-to procedures** in `data/how_to/humanityos/` (change a number in your data folder;
check which data edits were kept), under a new "Your data folder" category.

**The Library.** The in-app Library's "For Contributors" shelf now carries the seven on-ramp guides in
place of the two superseded ones, and "Change Your Home and the Ship" replaces the spaceship guide.

**Trusted files** that every session reads: `CLAUDE.md` (the nine crates, `lib.rs` at about 1,300
lines, the frame order in `frame-loop.md`, a Router line for the design index and the two guide
tracks), `docs/README.md` (a section for modders, the setup path), `docs/STATUS.md`,
`docs/PRIORITIES.md` (items shipped long ago marked so), `docs/FEATURES.md` (removed features marked
removed), `docs/ai/storage.md`, `docs/ai/builds.md`, `docs/ai/renderer.md`, the crate cards, and the
two agent prompts that still said `lib.rs` was 17,500 lines.

**Data and schema headers and code comments** that made false promises were corrected (comments
only, no behaviour change): the reload claims in `schemas/` and `data/`, the weather events said to
be "not yet consumed" (WeatherSystem has rolled them since v0.1035), the build channel said to have
no caller, quest XP said to land in the same frame, and the frame-split lint's stage descriptions.

## 4. Bugs found along the way

- **BUG-518 (open):** four signed routes carry a 10 KB key and signature in the address, which the
  live site's nginx refuses with 414: restoring the vault from the server, downloading the system
  profile, deleting a review and cancelling a sell order cannot work from the website. Confirmed with
  one read-only request to the live site. Recorded in [BUGS.md](../BUGS.md).
- Not yet entered in BUGS.md, each confirmed by reading the code:
  - Re-entering the world re-reads no data (above). Whether to add a reload or keep "restart" is a
    design choice.
  - `src/gui/theme.rs` (about lines 722 and 954) loads and saves `theme.ron` beside the working folder
    and the exe, never the resolved data folder, so an installed player's theme file edits do nothing.
  - Settings > Credits is listed in the sections but missing from the drawn order
    (`src/gui/pages/settings.rs`, about 323-341), so it is never drawn.
  - `scripts/install-git-hooks.js` (about line 46) refuses every commit touching `crates/` and tells
    the person to run `just clean-worktrees`; `crates/` was a dead path until the crate split revived
    it.
  - The desktop wallet's Send (`src/gui/pages/wallet.rs`, about 200-213) only adds a "Sent" line and
    lowers the shown balance; no transaction is built.
  - The Crafting page's queue is a wall-clock bar of its own and ignores time speed and power holds
    (`src/gui/pages/crafting.rs`).
  - A Planet Tuner save leaks an arena slot on every planet reload (`src/engine/net_route.rs`, about
    881-889).
  - Two system queues are drained before they are filled each frame (AISystem's bites, QuestSystem's
    XP rewards), so each lands one frame late (`src/engine/sim_boot.rs`).
  - `scripts/check-delivery.js` (about 66-89) judges an exe current after a PBR shader edit, but the
    game boots the shader source compiled into the exe.
  - The sound catalogue (`EngineState::sound_catalog`) is kept for the run and ignores the reuse
    switch, which CLAUDE.md's no-caches rule counts as a bug.

## 5. Other follow-ups

- **Security, to check:** `web/shared/markdown.js` writes links with no scheme allowlist; the file IPC
  readers (`debug/ui_request.json` and the like) have no gate in desktop builds; `coturn` is still on
  the service allowlist (`src/relay/services.rs`, the sudoers file) despite its removal.
- **Moddability gaps** (the 2026-12-08 text-editor rule): five palettes, `light_types.ron` and
  `structure_types.ron` are compiled into the exe; the weather fog table is written in code.
- **Graphics and hardware words:** the ground texture array (about 246 MB of video memory) has no
  setting and is not in the memory meters; an FXC run turns the clouds off with only a log line.
- **KISS candidates:** the 36 unused WGSL files (shipped in every release), `ShaderLoader`'s unused
  watch methods, the never-applied bloom pass, `InteractionSystem`, `ecs/cosmos.rs`, the inert
  `key_rotations` table and `key_rotation.rs`, the unread `data/game.csv` rows, the mods framework
  (wire it or remove it).
- **Stale comments not yet fixed:** the light count ("up to 8"), "Gerstner" and "four" wave trains
  (six cosine trains), files citing the deleted `pbr_simple.wgsl`, `src/config.rs:3`,
  `crates/humanity-core/src/physics/mod.rs:4` (`config/physics.toml` does not exist), the ship
  quarantine log's "the shipped default loads instead".
- **Decisions for the operator,** surfaced by writers and not taken: whether the trust score should
  set governance vote weight (with no credentials every vote weighs under 0.25); how the owner role
  moves if the owner's key is lost; the "base suit layer" named in the character roadmap and no design
  document; whether game-time weather events should be rescaled for fast time speeds.

## 6. Lint ideas

Each failure class above that a check could hold: a doc lint that every `path:line` citation names a
file that exists and a line inside it; a check that every WGSL file is loaded by some code; a check
that every `data/game.csv` row has a reader; a test listing (filler, drainer) queue pairs and their
registration order; a lint refusing a signed request read from `Query<...>`; parsing each creator
guide's example blocks through the real loader.

## 7. Checks run

- `node scripts/check-doc-links.js`: see the commit; it must read Broken: 0 before anything lands.
- `node scripts/check-encoding.js`, `just lints`, `node scripts/crate-cards.js --check`,
  `node scripts/build-how-to.js --check`, the how-to, help and navigation node tests,
  `node scripts/build-library.js` then `node scripts/check-library-fresh.js`, and `just validate-data`
  for the data headers that changed.
- Not done: no game boot and no rig (documentation and comments only), and no example in the
  creator guides was loaded by the running game.

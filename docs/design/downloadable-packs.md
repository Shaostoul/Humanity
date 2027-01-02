# Downloadable packs: optional content the person chooses to fetch

**Status (2026-12-11):** built, as six separate systems that grew one at a time: instrument packs
(2026-11-06), AI engine and models (2026-11-09), 3D model packs (2026-11-09), garment texture packs
(2026-11-10), the star catalogue tiers and the ultra galaxy glow (2026-11-10, the oldest code), and
map packs (2026-12-09). Three share one installer; the others each have their own download code. No
pack ships inside the app's first download except the map packs on the desktop.
**Code:** `src/instrument_packs/`, `src/model_packs/`, `src/gui/garment_textures/packs.rs`,
`src/map_packs/`, `src/ai/install.rs` and `src/ai/catalog.rs`, `src/renderer/stars.rs` with the
downloads in `src/engine/frame_tail.rs`. **Data:** `data/music/packs.ron`, `data/models/packs.ron`,
`data/characters/garment_packs.ron`, `data/maps/packs.json`, `data/ai/catalog.ron`. **Related:**
[updater.md](updater.md) (the program's own downloads, whose resumable fetch the map packs reuse),
[staged_download_and_trusted_seeding.md](staged_download_and_trusted_seeding.md) (the staged-install
plan and peer seeding), [embeddable-ai.md](embeddable-ai.md), [music.md](music.md),
[simready-props.md](simready-props.md), [character-animation.md](character-animation.md) section 16,
[platforms.md](platforms.md) (S8, the map packs), [crate-split.md](crate-split.md) ("humanity-packs"),
[graphics-settings.md](graphics-settings.md).

## 1. What it is for

Some content is large and wanted by only some people: real recorded instruments, extra furniture
models, sharper garment textures, millions of real stars, a local AI. Shipping all of it would make
every download several gigabytes. So each comes as an optional download the person chooses in
Settings, with its size and what it changes in words, and the app works without it (CLAUDE.md:
"Every graphics setting says what it actually changes", "AI is optional, never required", "Say
plainly when a person's hardware cannot run something").

None of these is a cache (CLAUDE.md's no-caches rule): an installed pack is data the person chose, never
worked out again from anything, and removing it changes what the app does.

## 2. How it works, pack by pack

### Instrument packs (`src/instrument_packs/`)

- **What:** real recorded instruments from public-domain (CC0) sample libraries, one archive per
  family (12 listed on 2026-12-11: keys, strings, winds and brass, mallets, guitars, percussion, band,
  kits, folk, synth waves, electric pianos, choir). A small core set ships inside the app.
- **Catalogue:** `data/music/packs.ron`, read from the data folder (`PackCatalog::load`,
  `catalog.rs:113`), written by `just instrument-packs` (`scripts/instrument-packs.js`): each pack's
  file, size and SHA-256, and the release `assets-instruments-1` with its `base_url`.
- **Source:** GitHub release assets under the non-`v*` tag `assets-instruments-1`;
  `HUMANITY_INSTRUMENT_PACKS_URL` points it at another address (a developer's aid, `ui.rs:26`).
- **Verification:** `install::download_and_install` (`install.rs:186`): a server whose file size is not
  the catalogue's is refused before any byte is kept; the SHA-256 is checked before anything is
  unpacked; the archive (plain ustar) is read refusing any entry that would write outside its folder
  (`tar.rs`).
- **Download:** resumable: the bytes go to `<id>.download` and a later try asks only for the rest
  (an HTTP `Range` request), hashing on from where it stopped.
- **Storage:** unpacked into `<id>.installing/`, then renamed to `<data>/music/packs/<id>/`, so a pack is
  never half-installed where the music reads it.
- **Choosing:** Settings > Audio > Instruments: each family with its size, Download, Remove, progress.
- **Without it:** each part of the score plays the best instrument installed, else its synthesised
  voice from `data/music/parts.ron`.

### 3D model packs (`src/model_packs/`)

- **What:** converted NVIDIA SimReady furniture models beyond the home set that ships
  (`assets/models/simready/`); one pack today, `simready-medical` (the Medical Bay, 14,668,800 bytes).
- **Catalogue:** `data/models/packs.ron`, read from the data folder (`catalog.rs:87`), written by
  `just simready` in the same run as the archive. Each pack names its licence key.
- **Source:** release `assets-simready-1`.
- **Verification, download, storage:** the instrument packs' own installer
  (`instrument_packs::install`), into `<data>/models/packs/<id>/`.
- **Choosing:** Settings > Graphics > Furniture models, with the size, the licence in plain words,
  Download and Remove. Installing or removing a pack rebuilds the home's furniture.
- **Without it:** each model draws as its plain box, the fallback every machine model has.

### Garment texture packs (`src/gui/garment_textures/packs.rs`)

- **What:** garment textures above the shipped 1K (2K today), one pack per size.
- **Catalogue:** `data/characters/garment_packs.ron`, **compiled into the app** (`include_str!`,
  `BUILT_IN`): editing the data folder's copy changes nothing, so "a mod editing the data folder cannot
  point the app at other files" (the module comment). `HUMANITY_GARMENT_PACKS_URL` overrides only the
  address, for a developer.
- **Source:** release `assets-garments-1`.
- **Verification, download, storage:** the shared installer, into `<data>/characters/packs/<id>/`.
- **Choosing:** Settings > Graphics > Garment textures: picking a level that needs a pack downloads it.
  A garment is in a pack only at a size its own colour map reaches (the converter refuses to upscale).
- **Without it:** the level falls back to the largest whose files are on this computer.

### Map packs (`src/map_packs/`)

- **What:** the whole-Earth maps around home (`data/maps/packs/*.hmpack`, two packs, 42,422,485 and
  40,232,113 bytes). The desktop's download carries them (its 3D world draws the ground from them);
  the phone app leaves them out of its first download and fetches them when the Maps page's Planet
  view first needs them.
- **Catalogue:** `data/maps/packs.json`, read from the data folder (`catalog.rs:44`), written by
  `scripts/gen-map-pack-catalog.js`: each pack's size and SHA-256, and `sources`: the release's own
  asset (`.../releases/download/{tag}/{file}`), then GitHub's raw file host at the tag.
- **How the catalogue itself is vouched for:** it is a data file, so it reaches a device inside the
  first download and then through each update, checked against the release's data manifest, which
  the signed release manifest vouches for ([updater.md](updater.md)). The signed release manifest also
  lists each pack directly.
- **Verification:** a fetched pack is kept only when its SHA-256 is the catalogue's (`fetch.rs`), and
  checked again every time the Maps page loads it (`src/gui/pages/maps/planet_view/places.rs`).
- **Download:** the updater's own resumable fetch (`updater::fetch::to_part_from`) into a `.part`
  beside the pack. Nothing downloads until the person taps Download, whose line gives the size and
  whether the connection is mobile data; "Download them by themselves on Wi-Fi" (Settings > Data, off
  by default) lets the Maps page start it on Wi-Fi.
- **Storage:** `<data>/maps/packs/`. Removing them writes a mark (`data_sync::REMOVED_MARK`) so a
  desktop's update does not fetch them again (BUG-482).
- **Choosing:** the Maps page's Planet view, and Settings > Data > Map packs.

### AI engine and models (`src/ai/`)

- **What:** the AI engine (a llama.cpp build, `humanity-ai-engine-v1.1.0-windows-x64.zip`) and the
  models a person may choose (two on 2026-12-11, both character "brains": Granite 4.0 1B and Ministral
  3 3B). No model ships in the app, and the engine is a separate download too (CLAUDE.md: AI is
  optional).
- **Catalogue:** `data/ai/catalog.ron`, **compiled into the app** (`src/ai/catalog.rs:18`,
  `include_str!`), generated by `scripts/ai-catalog.js` from its recipe and refused in `just preflight`
  when hand-edited. Each file's size and SHA-256; a model taken unchanged from its publisher also
  carries the publisher's own hash (`upstream_sha256`), so anyone can compare. `HUMANITY_AI_CATALOG`
  reads a local catalogue, for development only.
- **Source:** release `assets-ai-1`. A file over 2,000,000,000 bytes is published in parts, each with
  its own hash, and checked whole again after joining.
- **Verification:** size, then SHA-256, as soon as each file is whole; a mismatch is deleted and said
  in words.
- **Download:** resumable, into `downloads/<file>.part`.
- **Storage:** under the person's own `ai` folder (`src/ai/paths.rs` `ai_root`: beside the exe when
  portable, else the OS folder's `ai/`; never inside `data/`): `engine/<version>/` and
  `models/<id>/` (with the licence and a credit README), each unpacked into a side folder and renamed
  into place. The engine comes with the first model and goes with the last.
- **Choosing:** Settings > AI, which checks this computer's hardware (`src/ai/hardware.rs`) and says
  what a model needs.
- **Without it:** every feature that could use a model also works without one (written dialogue
  lines, typed text).

### Star catalogue tiers and the ultra galaxy glow (`src/renderer/stars.rs`)

- **What:** the Extended tier (2.5 million stars, ATHYG, `stars-athyg.bin`, 37,412,217 bytes) and the
  Ultra tier (`stars-gaia25m.bin`, 252,662,356 bytes) above the catalogue that ships; and
  `galaxy_glow_ultra.png` (16384 by 8192, 103,902,016 bytes) above the standard sky glow.
- **Catalogue:** none. The addresses and sizes are constants in Rust (`StarCatalogTier::url`,
  `download_bytes`; `GALAXY_GLOW_ULTRA_URL`, `GALAXY_GLOW_ULTRA_BYTES`, `GALAXY_GLOW_ULTRA_DIMS`).
- **Source:** releases `assets-stars-1` and `assets-glow-1`.
- **Verification:** **no hash.** A star file is accepted when its first eight bytes are the format's
  magic `HOSSTAR1`; the glow when its pixel size is exactly the published one
  (`src/engine/frame_tail.rs`). Each is streamed to a `.tmp` file and renamed into place only when
  that check passes.
- **Download:** not resumable: a dropped connection starts over.
- **Storage:** the data folder's root (`stars-*.bin`, `galaxy_glow_ultra.png`).
- **Choosing:** Settings > Graphics (the star catalogue card, and "Glow texture"). The loader falls back
  to the standard glow when the ultra file is missing, damaged or larger than this GPU's biggest
  texture.

## 3. Data and modding: the differences side by side

| Pack | Catalogue | Editable in the data folder | Check | Resumes | Installed into |
|---|---|---|---|---|---|
| Instruments | `data/music/packs.ron` | yes | size, SHA-256, safe unpack | yes | `<data>/music/packs/<id>/` |
| 3D models | `data/models/packs.ron` | yes | same installer | yes | `<data>/models/packs/<id>/` |
| Garment textures | `data/characters/garment_packs.ron` | no, compiled in | same installer | yes | `<data>/characters/packs/<id>/` |
| Map packs | `data/maps/packs.json` | yes (also synced by updates) | SHA-256, again at every load | yes | `<data>/maps/packs/` |
| AI | `data/ai/catalog.ron` | no, compiled in | size, SHA-256, parts joined and checked | yes | `<person>/ai/` |
| Stars, glow | constants in Rust | no | magic bytes or pixel size only | no | the data folder's root |

So a modder can repoint or add instrument, model and map packs by editing their catalogue in the
data folder; the AI and garment catalogues are compiled in on purpose; the star tiers are not data at
all. Every catalogue but the stars' is written by a script in the same run as the archives, so its
sizes and hashes match the uploaded files; the generated files say "Do not edit by hand".

## 4. Interfaces

- `instrument_packs::install::download_and_install(url, entry, packs_dir, progress)`,
  `installed_packs`, `remove_pack`, `partial_bytes`; `instrument_packs::catalog::packs_dir`.
- `model_packs::ui::ModelPacksUi::reload`; `gui::garment_textures::packs` (`BUILT_IN`).
- `map_packs::fetch::fetch_pack`, `fetch_all`, `remove_all`, `is_listed_pack`;
  `map_packs::catalog::MapPackCatalog::load`, `on_disk`, `packs_dir`.
- `ai::install::install_model`, `remove_model`, `remove_all`; `ai::paths::ai_root`;
  `ai::hardware`.
- `renderer::stars::StarCatalogTier`, `GALAXY_GLOW_ULTRA_*`; the download threads in
  `src/engine/frame_tail.rs`.
- Environment (developer aids): `HUMANITY_INSTRUMENT_PACKS_URL`, `HUMANITY_GARMENT_PACKS_URL`,
  `HUMANITY_AI_CATALOG`.
- Uploading an asset release is the top-level session's step (`docs/ai/release.md`); asset releases
  are published with `--latest=false`.

## 5. Rules that must stay true

- **Nothing a pack holds is used before its hash is checked** (all but the star tiers and the glow,
  section 6). Tests: `src/instrument_packs/install_tests.rs`, `src/model_packs/tests.rs`,
  `src/gui/garment_textures/tests.rs`, `src/map_packs/tests.rs`, `src/ai/install_tests.rs`.
- **A pack is never half-installed where it is read**: a side folder renamed into place, or a `.part`
  renamed only when checked.
- **An archive cannot write outside its folder** (`instrument_packs/tar.rs`).
- **The app works without every pack**, with a named fallback (synthesised voice, plain box, the
  largest level present, the shipped catalogue, written lines).
- **The AI and garment catalogues stay compiled in.**
- **Every choice says its size and what it changes** (CLAUDE.md's graphics-settings rule; the star
  tiers' sizes are the release assets' own, read 2026-11-10).

## 6. Limits and known gaps

- **The star tiers and the ultra glow have no hash check and do not resume** (section 2); they are the
  only packs fetched without one. The star download lives in the frame code
  (`src/engine/frame_tail.rs`) rather than with its renderer.
- **Three catalogues are editable and two are not.** Editing `data/music/packs.ron`,
  `data/models/packs.ron` or `data/maps/packs.json` can point the app at other files with matching
  hashes; the AI and garment catalogues were compiled in precisely so a data-folder edit cannot. Which
  rule should hold for all packs is not written down.
- **Several download codes.** The shared installer (instruments, models, garments), the updater's fetch
  (map packs), the AI installer, and the star and glow threads each implement download, resume and
  check separately.
- **The AI engine is published for Windows x64 only** in the catalogue (`platform: "windows-x64"`).

## 7. What is next

Written plans:

- **A small first download, and the game's world after it by itself** (the operator, 2027-01-01: "Why is
  it so big?" and "Can we separate what is absolutely necessary from what can be loaded after?"). The
  plan, one page; [base-service.md](base-service.md)'s rung 3 ("Yes, tools first", 2026-12-14) is its
  rung 1, with one change: the world comes from the first start on, not from the first press of Play.

  **Rung 1 is built (2027-01-01)** and comes with the next release: `scripts/lib/release-files.js`
  (`--copy-first`), `.github/workflows/build-desktop.yml` (two zips), `src/updater/world_files.rs` (reads
  the missing files out of the whole zip, a stretch of 8 MB at a time), `src/gui/bottom_strip/world_files.rs`
  (the line) and `src/engine/world_prep.rs` (Play waits). **Rung 2 is built too** (the same
  day): `scripts/lib/release-files.js` leaves 62 plant files out, and `readLeftOut` there proves on every push
  and in every build that no data file, no code and no guide names one. Rungs 3 and 4 are still to do.

  **Measured** in the Windows zip of v0.1601.0 (every file's packed size, read from the zip's own list;
  1 MB = 1,000,000 bytes):

  | Part | MB | Who reads it |
  |---|---|---|
  | The program and what lies beside it | 59 | everything |
  | The pages, Chat and the tools: words, letters, icons, music, Library, emoji | 81 | the pages |
  | The world: plants 116, people 92, ground 84, rooms and machines 84, planets and sky 128, water and clouds 21 | 525 | the 3D world |
  | The map packs | 82 | the ground round home, the Maps page |
  | **Together**, with the zip's own list of 9,084 files | **750** | |

  **How it works.** One list says which part a file is in (`scripts/lib/release-files.js`, which the phone
  already follows; the release's signed list of files carries the same mark). A release has two zips a
  computer: `HumanityOS-windows-x64.zip` becomes the small one, so every link and guide that names it is
  right at once, and `HumanityOS-windows-x64-whole.zip` is the whole package for a stick or a computer
  without a good line. The small one carries the note an update already leaves when files were never there
  (`updates/data-left-out.json`), so the app's own way of fetching them does the work
  (`src/updater/desktop.rs`, `data_sync.rs`): no second downloader. Two things are added to it: it reads
  each file out of the whole zip on the release, packed as it is (607 MB with the map packs; the host it uses today sends
  the same files unpacked, about 960 MB), and a file that was never there takes its place as soon as it is
  checked, without a restart. Whoever has the whole package has no such note and loads nothing.

  **Tried on the real thing, 2027-01-01** (GitHub runs 53213525867, 53209972554, 53212771777): the app's own
  code brought the whole world of v0.1601.0 from GitHub, 875 files, 588 MB packed and 954 MB in place, in
  24 seconds on GitHub's line, every checksum right; at the pace it keeps while somebody plays, a file of
  1 MB took 4.4 seconds. The updater of v0.1601.0, which people have now, keeps every file of the world when
  `HumanityOS-windows-x64.zip` holds the small package, and never asks for a zip. Not tried: a v0.1601.0
  program bringing itself up to the next release, which does not exist yet.

  | Rung | What a person gets | First download | Before Play opens |
  |---|---|---|---|
  | today | | 750 MB, 10 min at 10 Mbit/s | the same |
  | 1. Two parts | Chat and the tools from the small download. The world comes by itself from the first start: a quiet line with what is left and how long, Pause, and a question first on a metered line. Play pressed early says the same and opens by itself when all is there | planned 141 MB, 2 min; built on GitHub 2027-01-01: Windows 146, Mac (Apple chip) 154, Linux 164 | planned 750 MB, behind the pages; built: Windows 766, Mac 774, Linux 784 |
  | 2. Only what is used | Files nothing reads leave the download and stay in the repository (the list below): 90 MB of plants' files | the same | about 530 MB instead of 620 |
  | 3. In the order of a newcomer's way | The title screen and one's look, then Town 1, then the rest while playing. The order is a data file; each step opens only when a game run has shown that it reads nothing missing. `scripts/read-order.js` says what a run read and when, from the "last read" time the computer keeps for each file: `mark` the folder before the run, `list` it after, with the steps' times | 141 MB | measured in this rung; about half is the aim |
  | 4. Letters right after | **Built 2027-01-01.** Chinese, Japanese and Korean (15.6 MB packed) and three rare scripts (sign writing, Tangut, Duployan shorthand: 3.8 MB) come by themselves as the first of all files (`first_to_come` in data/updater/large_download.json). Until then the computer's own letters are used, and the app's own take over without a restart. Simpler than the plan, which fetched them only once such a text was on the screen: on a line of 10 Mbit/s they take a quarter of a minute. On a Linux computer without such letters a small file draws them for that long (1.2 MB, [typography.md](typography.md)). The phone app carries them | 19 MB less: about 127 MB for Windows (worked out, not yet built) | |

  **Files that could be smaller without looking worse** (measured 2027-01-01; MB in the package):

  | What | MB | Changes the picture? |
  |---|---|---|
  | The fir's, the pine's and the grass tuft's source, merged copies and the pictures no single tree names | 61 | no: **done, rung 2** |
  | `shrub_01`, `potted_plant_01`, `fern_02`: no data file places them | 30 | no: **done, rung 2** |
  | 20 of the 40 scanned workshop and kitchen things: no catalogue names them | 17 | no, but **they stay**: the operator wanted them in the app ("let's make sure it's all easy to access", 2026-11-08) |
  | The Earth's heights and the colours of Earth, the Moon, Mars and Pluto, each number told from its neighbours and then packed (`scripts/planet-grid.js`, undone by `packed_grid.rs`) | 97 to 57 | no: not one number changes. **Done 2027-01-01** |
  | The Milky Way's picture, the twelve clouds and the mist of the floor map, written again with a filter for each row (`scripts/shrink-png.js`) | 34 to 26 | no: every dot the same. **Done 2027-01-01** |
  | The ground's eight pictures as the JPGs they were made from (`assets/textures/ground/manifest.json`), or written again like the Milky Way | 84 to 64, or to 73.5 | no; the JPGs are a download of 137 MB from ambientCG, to be asked first. Written again they need nobody's yes; that waits for the answer, so that they are not stored twice |
  | `data/stars.csv`: the program reads it only when `stars.bin` is missing. **It stays for now** (checked 2027-01-01): two guides (`the_sky_as_an_instrument.md`, `knowing_which_way_is_north.md`) and three lessons of the curriculum send people to this file, and the credits name it | 12 | no |
  | The same eight pictures as the graphics card's own format, like the clothes | 84 to 44 | a little: the grass looks flatter. Shown side by side at full size, for the operator to judge |
  | The Milky Way's picture, the planets' colours, packed with loss | | not wanted while the ways above lose nothing |
  | Stronger packing of the rest | 7 in 100 less | no, and it costs Windows' own unpacking: not worth it |

  **Must stay true:** a file is used only when its checksum is the one in the list that came with the
  program (or, for a version an update brought, in the release's signed list); the download
  goes on where it stopped; the world is never built from half its files; on a full disk the line says
  how much is missing; the tools never wait for the world.
- **humanity-packs** ([crate-split.md](crate-split.md), "More crates beyond the ten", proposed
  2026-11-14): "the three near-identical downloadable asset-pack systems (src/instrument_packs 2,590
  lines, src/model_packs 391, src/gui/garment_textures 440) merged into one crate for download,
  verification, install and catalogs, which also removes the duplication." Not built.
- **Peer seeding** of packs ([staged_download_and_trusted_seeding.md](staged_download_and_trusted_seeding.md)):
  not built.

Suggestions (not decided):

- Fold the map packs, the AI files and the star and glow downloads into the same one pack system, so
  every pack gets the same resume, hash check, side-folder install and Settings row; give the star
  tiers and the glow a catalogue entry with a SHA-256.
- Decide once whether pack catalogues are compiled in (as AI and garments) or editable (as the rest),
  and say so in this document.

## 8. Where to look

- `src/instrument_packs/install.rs` (the shared installer), `catalog.rs`, `tar.rs`, `ui.rs`.
- `src/model_packs/`; `src/gui/garment_textures/packs.rs`.
- `src/map_packs/` (`fetch.rs`, `catalog.rs`, `ui.rs`); `src/gui/pages/maps/planet_view/places.rs`.
- `src/ai/install.rs`, `catalog.rs`, `paths.rs`, `hardware.rs`; `src/gui/pages/settings/ai.rs`.
- `src/renderer/stars.rs` (`StarCatalogTier`, the glow constants); `src/engine/frame_tail.rs` (the star and
  glow downloads); `src/gui/pages/settings/graphics.rs`.
- The generators: `scripts/instrument-packs.js`, `scripts/simready/pack.js`,
  `scripts/gen-makehuman-look.js --pack`, `scripts/gen-map-pack-catalog.js`, `scripts/ai-catalog.js`,
  `scripts/build-athyg-bin.js`, `scripts/build-gaia-bin.js`.

# Asset Rules

**Checked against the code 2026-12-11:** the canonical tree (`assets/ui/` (never made), `assets/art/` (never made),
`assets/docs_media/` (never made)), the `website/assets/` folder and the ".opus" audio preference described
folders and a format the repo never had; they are replaced below by the tree as it is, and the
naming rule is marked as the rule for new files only.

## Purpose

This document defines invariant rules for organizing, naming, storing, and referencing assets.

Assets are dependencies. Disorder creates silent breakage, duplication, and loss of trust.

---

## Authority

Assets are authoritative only when:
- stored under the repo `assets/` directory (shared media: icons, models, textures, shaders, audio),
  `data/fonts/` (the native app's fonts, shipped with the exe beside the rest of `data/`), or `web/`
  (website-only files such as `web/shared/fonts/`); there is no `website/` folder
- referenced by stable relative paths
- not duplicated across domains

No system may fork asset copies into other directories to “make it convenient.”

---

## Asset Structure (repo, as it is on 2026-12-11)

assets/
  audio/       sfx/ (game sounds), ui/ (interface sounds), LICENSE.md
  brand/       logo-proposals/
  concepts/    concept sketches (.png)
  emoji/       openmoji/ (.svg), index.json, sets.json
  icons/       .png and .svg; brands/ for other services' marks
  models/      characters/, furniture/, plants/, simready/, plus the packs' licence files
  shaders/     WGSL; pbr/ holds the PBR shader split into numbered parts
  textures/    ground/
  icon.ico, icon.png, splash.png

Downloadable packs (instruments, models, maps) are not in `assets/`: each arrives through its own
download code (`src/instrument_packs/`, `src/model_packs/`, `src/map_packs/`).

Rules:
- Add subfolders only when scale forces it.
- Prefer “category first” over “project first.”
- Do not create parallel folder trees for the same asset type.

---

## Website Assets

Website-only files live under `web/` (for example `web/shared/fonts/`, the web app's `.woff2`
fonts). They must not become canonical sources for the repository: the native app is the source of
truth, and the website mirrors it.

---

## Naming

For new files you author:

- lowercase only
- hyphen-separated
- no spaces
- no version numbers in filenames

Versioning belongs in metadata or git history, not paths.

Files that arrive from an upstream pack keep the upstream's names so updates and licence records
still match: OpenMoji's emoji are named by Unicode code point in capitals, and several model packs
use underscores (`assets/models/plants/fern_02/`), as do the game sounds
(`assets/audio/sfx/door_open.ogg`).

---

## Formats in use

- Models: glTF, as `.gltf` with `.bin` buffers (most of `assets/models/`) or binary `.glb`
  (`assets/models/simready/`); a few `.blend` source files sit beside them
- Textures: `.png` and `.jpg`; `.dds` for the character garments
- Audio: `.ogg` (Ogg Vorbis). The game's sound loader (kira and symphonia, root `Cargo.toml`) is
  built for MP3, Ogg Vorbis, FLAC and WAV only, so an `.opus` file would not play; Opus is used
  for voice calls, not for sound files
- Diagrams and icons: `.svg` where the source is vector, `.png` otherwise

Other formats require justification.

---

## Referencing

- Use relative paths.
- Never reference absolute local filesystem paths.
- Do not embed large binary blobs into markdown.
- Do not duplicate assets to satisfy different consumers. Fix the consumer.

---

## Prohibited Practices

- Duplicate copies of the same asset in multiple directories
- Silent replacement of an asset without noting the change
- Renaming without updating all references
- Storing shared repo assets outside `assets/` (fonts in `data/fonts/` and web-only files in
  `web/` are the exceptions above)
- Treating a file under `web/` as the canonical source of a shared asset

---

## Enforcement

Any change that violates these rules is invalid and must be corrected before integration.

# Adding Sounds and Music

**Checked against the code 2026-12-11:** the 2026-07-20 "the game plays no sound" half described
the state before sounds were wired (v0.960) and is replaced by "Add a sound effect today"; its dead
paths (`audio/spatial.rs`, `src/assets/watcher.rs` (gone), `assets/audio/ui/click.ogg` (gone)) are gone; the
music half gained the `FmOps` instrument kind and the newer music folders.

How audio works in HumanityOS today, and how to add a sound or music. Written for contributors, the
operator and AI agents alike. How every sound reaches the speakers (the one mixer, the buses, the
loudness rule, what is not built) is [docs/design/audio-engine.md](../design/audio-engine.md); the
generated music is [docs/design/music.md](../design/music.md). This doc is the how-to.

## Music (2026-11-06): composed live, added as data

The game's music is not tracks: `crates/humanity-music` composes it live (docs/design/music.md;
the crate card docs/crates/humanity-music.md). To add music you add DATA, no code:

- **An instrument**: a file in `data/music/instruments/` of one of the kinds (`Synth`, `Choir`,
  `Modal`, `Membrane`, `Fm`, `FmOps`, `Plucked`, `Noise`, `Sampler`, `DrumMachine`: `InstrumentKind` in
  `crates/humanity-music/src/instrument.rs`). A recorded instrument (a CC0 sample pack) is a
  `Sampler` with a synthesised `fallback`, so music plays without the pack. A recorded instrument
  comes from a recipe in `scripts/instrument-recipes.json` (`just instrument-packs`; the libraries
  and their licences in `docs/reference/instrument-sources.md`), and plays a part of
  `data/music/parts.ron`. A core recipe thins (`keep`: layers, round robins, every n-th key) and
  cuts short (`max_seconds`); a full-pack recipe (2026-11-13) has no `keep` and keeps up to 30 s,
  and names the core instrument it is the whole recording of (`full_of`, which a data test holds to
  more layers, round robins or seconds). A recipe's `pattern` may be a list when a library names one
  way of playing two ways. The catalog (`data/music/packs.ron`) records each instrument's layers,
  round robins, samples and seconds from what was built.
- **Single-cycle waves** for the synthesiser (2026-11-13, AKWF): a `wavesets` recipe in the same
  file keeps the library's PCM WAVs byte for byte in `data/music/waves/<id>/` (or a pack's `waves/`);
  a wavetable instrument plays them (`wavetable_growl` and `wavetable_pad` do today).
- **A mood** (where and what): `data/music/moods/`: keys, chords and the moves between them, phrase
  and chord lengths, tempo, which instrument plays each role, motifs.
- **A genre** (how it sounds): `data/music/genres/`: tempo, groove, drum patterns as text, harmony
  rules, a palette, a sound-design recipe. A community genre is a file too
  ([../user/creating/music-genre.md](../user/creating/music-genre.md)).
- **Where a mood plays**: `data/music/places.ron`; **danger bands**: `data/music/intensity.ron`; **the
  ship's hum sources**: `data/audio/hum_sources.ron`.
- `data/music/` holds more than this list (`arcs/`, `styles/`, `scores/`, `pieces.ron`,
  `tones.ron`, `streaming.ron`): music.md and the crate card say what each is for.
- Then `just validate-data` (the music data must resolve), `just music-render <mood> <genre> 60` to
  hear it and see its loudness, and re-level the mood or genre (`level_db`) if it moved off -18 LUFS.

`AudioManager::play_music` (looping a file) still exists for a recorded track, and the `[music.*]`
entries in `data/sounds.toml` still name files that do not exist; the live score does not use them.

## Add a sound effect today

Sound effects have played since v0.960. The pieces:

| Piece | Where |
|-------|-------|
| The mixer (`AudioManager`, kira 0.12) | `crates/humanity-core/src/audio/mod.rs`; owned by `EngineState::audio` (an `Option`: none when no device opened) |
| The catalog (`SoundCatalog`) | `crates/humanity-core/src/audio/sounds.rs`, loaded from `data/sounds.toml` at boot (`src/engine/engine_boot.rs:291`, `EngineState::sound_catalog`) |
| What plays each frame | `src/engine/sfx.rs` (four queues: `EngineState::pending_sfx`, `pending_notice_sfx`, `pending_hit_sfx`, which has a distance, and the systems' `"sfx_events"` channel) and `src/engine/frame_audio.rs` (footsteps, button clicks) |
| The files | `assets/audio/sfx/` and `assets/audio/ui/` (50 files, CC0: 25 from Kenney.nl, 25 made here by `scripts/make-hit-sounds.js`; `assets/audio/LICENSE.md`) |
| The person's controls | Settings > Audio: six volume sliders, "Even out loudness", and Sound levels (every shipped sound with a Play button and its own -24 to +12 dB trim, `src/gui/pages/settings/sound_levels.rs`) |

Voice calls are a separate path (`src/net/voice.rs`, cpal and libopus) and do not go through the
mixer or its sliders.

### The steps

1. **The file.** Put it in `assets/audio/sfx/` (game sounds) or `assets/audio/ui/` (interface
   sounds) as OGG Vorbis, snake_case, named for the event (`door_open.ogg`, `craft_complete.ogg`).
   Record its source and licence (licensing rules below).
2. **The catalog entry.** Add it to `data/sounds.toml`, copying a neighbour:

   ```toml
   [sfx.craft_complete]
   path = "audio/sfx/craft_complete.ogg"
   volume = 0.5
   loop = false
   spatial = false
   bus = "sfx"
   tags = ["crafting"]
   ```

   `path` is relative to the `assets/` folder (`asset_path` joins the two), whatever the file's
   header line says. `bus` is the Settings > Audio slider it follows: `ui`, `notifications`,
   `ambient`, `music`, and `sfx` or `voice` for the sound-effects slider. `category` (optional)
   picks the loudness kind, else the bus decides. `spatial`, `falloff_min` and `falloff_max` are
   read by nothing yet: game sounds play unplaced (audio-engine.md, "Limits").
3. **Its name in plain words.** Add `sound_names.<id>` to `data/i18n/en.json` with
   `node scripts/i18n-add.js` (for the entry above, the key `sfx.craft_complete` under
   `sound_names`). Settings > Audio > Sound levels shows it by that name, and
   `the_list_shows_only_shipped_files` (`src/gui/pages/settings/sound_levels_tests.rs`) fails
   without it.
4. **Its loudness.** Run `just loudness`, which measures the shipped files into
   `data/audio/measured_loudness.toml`; `the_measured_loudness_data_matches_the_shipped_sounds`
   (`crates/humanity-core/src/audio/levels_tests.rs`) fails while that file is stale. Tune the
   entry's `volume` (how far under its kind's level it sits), never the file itself.
5. **Play it.**
   - From engine code that holds `EngineState`: push the catalog id and a fallback path,
     `state.pending_sfx.push(("sfx.craft_complete", "audio/sfx/craft_complete.ogg"))`
     (a real one: the door at `src/engine/built_uses.rs:456`).
   - From an ECS system, which has no engine state:
     `humanity_systems::push_sfx_event(data, "sfx.craft_complete", "audio/sfx/craft_complete.ogg")`
     (`crates/humanity-systems/src/lib.rs`). On a headless relay nothing registers the channel and
     the call does nothing, so it is safe in shared code.
   - `src/engine/sfx.rs` drains both once a frame and plays each sound on its catalog bus.
6. **Check it.** `just validate-data` runs both tests named above (their names contain
   `shipped`). In the app, Settings > Audio > Sound levels lists the sound with a Play button. An
   instance started by a script opens no audio device until a person clicks into its window
   (BUG-097), so a rig never makes a sound: what a rig or a test can prove is the amplitude, through
   `AudioManager::without_device()`; hearing it in the game is a person's check. Also
   `node scripts/warnings-ratchet.js relay` (audio is gated `native`).

**Reload.** The engine's catalog is read at boot, so a new or changed entry needs a restart. With
the Dev page's "Turn off all reuse" on, the mixer reads the catalog, the levels and each file again
at every play, so an edited file is heard on its next play (audio-engine.md, section 3). The
`data/sounds.toml` header's "Hot-reloadable via FileWatcher" is not true today.

**78 of the 103 catalog entries name files that do not exist** (the ambient, music, creature,
weather and vehicle entries) and play as silence: recording or sourcing them is open work.

## Asset conventions

- **Location:** `assets/audio/<folder>/<name>.ogg`, today `sfx/` and `ui/`; the catalog entry
  carries `audio/<folder>/<name>.ogg`.
- **Buses:** `ambient`, `music`, `sfx`, `voice`, `ui`, `notifications` (the catalog's vocabulary,
  documented in the header of `data/sounds.toml`).
- **Format:** OGG Vorbis preferred. Kira 0.12, with the features the workspace enables, decodes ogg,
  wav, mp3 and flac. Use ogg for everything shipped (small, patent-free); wav is fine for tiny UI
  blips if quality demands it.
- **Loudness:** "Even out loudness" levels each sound to its kind's target
  (`data/audio/loudness.toml`, [loudness.md](../design/loudness.md)); per-sound trim lives in the
  TOML's `volume`, not in re-exported files.
- **Naming:** snake_case, describing the event, not the file's source.
- Large audio packs are NOT committed to git. Small essential sounds can be; a full music or
  ambience pack ships as a download, the way the instrument packs do.

## Licensing rules

- **CC0 strongly preferred** (the project's own data and media are CC0, LICENSING.md; CC0 sounds
  keep them clean). Good sources: freesound.org (filter licence = CC0), kenney.nl (CC0; every
  shipped sound effect today comes from its packs), Sonniss GDC packs (check each pack's terms).
- CC-BY is acceptable if CC0 truly is not available, but then attribution is MANDATORY.
- Record every imported sound's source, URL and licence: the shipped sound effects are recorded in
  `assets/audio/LICENSE.md`, and `CREDITS.md` has a "Sound and music sources" section (today it
  lists the instrument libraries).
- Never import anything ripped from a commercial game, film, or a "free" YouTube rip. Provenance
  must be a real licence.

## Related docs

- [docs/design/audio-engine.md](../design/audio-engine.md): the mixer, the buses, what plays from
  where, the limits.
- [docs/design/loudness.md](../design/loudness.md): the loudness targets and the person's levels.
- [docs/design/music.md](../design/music.md): the generated music.
- [adding-game-data.md](adding-game-data.md): the data-driven content system `sounds.toml` belongs
  to.
- [docs/design/infinite-of-x.md](../design/infinite-of-x.md): why sound ids live in a TOML, not in
  code ("Audio clips, music tracks, sound effects" is on its must-be-data list).
- `schemas/sound.toml`: the schema for catalog entries.

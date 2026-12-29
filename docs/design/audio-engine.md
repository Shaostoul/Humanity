# The audio engine: how every sound the app makes reaches the speakers

**Status (2026-12-11):** built. One `AudioManager` over **kira 0.12**
(`crates/humanity-core/src/audio/`) plays the interface and game sounds, the generated music, the
media player's and in-world screens' sound and voice messages. Sounds are named in a data catalog
(`data/sounds.toml`, **103 entries, 25 with a file shipped**), levelled to the loudness of their
kind ("Even out loudness", loudness rung 1, 2026-11-06), and turned by six volume sliders. Live
voice calls do not go through it: they use cpal directly (`src/net/voice.rs`). **True 3D audio is
not built:** `play_spatial` exists but only its own test calls it; the in-world screens place their
sound with a law of their own. The old kira-plus-Steam-Audio proposal is archived at
[docs/history/audio-engine.md](../history/audio-engine.md).
**Code:** `crates/humanity-core/src/audio/` (`mod.rs`, `sounds.rs`, `loudness.rs`, `levels.rs`,
`sound_levels.rs`, `start_volume.rs`), `src/engine/sfx.rs`, `frame_audio.rs`, `music.rs`,
`launch_focus.rs`, `src/media/audio.rs`, `src/engine/screens/video.rs`, `crates/humanity-music/`.
**Data:** `data/sounds.toml`, `data/audio/loudness.toml`, `data/audio/measured_loudness.toml`,
`data/audio/hum_sources.ron`, the sound files in `assets/audio/` (CC0, Kenney.nl,
`assets/audio/LICENSE.md`), `data/music/`. **Related:** [loudness.md](loudness.md),
[music.md](music.md), [media-player.md](media-player.md), [in-world-screens.md](in-world-screens.md),
[frame-loop.md](frame-loop.md).

## 1. What it is for

Every sound the app plays, from a button click to a symphony the game composes as you walk, goes
through one mixer so that one set of volume sliders, one loudness rule and one "turn off all reuse"
switch govern all of it, and so a script-launched instance can stay silent.

## 2. How it works

### The manager

`AudioManager<B = kira::DefaultBackend>` (`audio/mod.rs`) owns one `kira::AudioManager`. The app
keeps one, in `EngineState::audio` (an `Option`: none when the device would not open, or for a
background launch).

- **Opening it:** `engine::launch_focus::launch_audio` at boot. An instance a script launched in the
  background opens **no audio device** until a person clicks into its window
  (`open_audio_on_click`), so a rig never makes a sound (BUG-097). The headless runners and the relay
  open none.
- **Tests:** `AudioManager::without_device()` uses kira's mock backend, which takes every sound and
  plays none, so a test checks what a sound would play at through the functions the app calls.
- **Non-native builds** get a stub manager with no kira at all (kira is optional in the core and
  enabled by `native`).

### The ways to play

| Call | Used for | Volume |
|---|---|---|
| `play_sound_bus(path, vol, bus)` | catalogued one-shots: clicks, notices, footsteps, the systems' sounds | master x bus x `vol` x the kind's level x the person's level |
| `preview(path, vol, bus)` | Settings > Audio > Sound levels' Play (stops the previous preview) | as above |
| `play_music(path, vol)` | a looping file (kept for callers; the game's music is generated, below) | master x music x `vol` |
| `play_data(data)` | any kira `SoundData`: the generated score and bed (`humanity_music`) | the caller's |
| `play_stream(data, amplitude, pan)` | the media player's Opus track (`src/media/mod.rs`), the Files page's sound view (`gui/widgets/sound_view.rs`) | **absolute**: the caller composes master x bus x placement and re-sends it each frame |
| `play_spatial(path, source, listener)` | nothing: only its own ignored device test calls it | master x sfx x a linear falloff to 50 m, panned by the X offset |

`one_shot` is the shared core of the first two: it loads the file (kept decoded by path while reuse
is on; with the switch off every play decodes it again), reads the levels on first use, and returns
the sound with its volume set.

### Buses are sliders, not mixer tracks

A "bus" is the name of the volume slider a sound follows (`bus_volume`): `ui`, `notifications`,
`music`, `ambient`, and everything else (`sfx`, `voice`) on the sound-effects slider; master
multiplies all of them. They are numbers multiplied in when a sound starts, not kira sub-tracks, so
moving a slider reaches the next one-shot; the long-lived sounds (the score, the bed, a screen's
video) read the sliders each frame and re-send their volume (`sfx::sync_volumes`,
`EngineState::audio_volumes_applied`). Defaults: master and sound effects 1.0, music 0.7, ambience
0.6, interface and notifications 1.0.

### The catalog

`audio::sounds::SoundCatalog` reads `data/sounds.toml`: each entry an id (`sfx.footstep_grass`)
with its file path under `assets/`, a volume, a bus, a loudness `category`, and spatial fields
(`spatial`, `falloff_min`, `falloff_max`) that nothing reads yet. The engine loads it once at boot
(`EngineState::sound_catalog`); the AudioManager reads it again with the levels (once, or at every
play with reuse off). A sound whose file is missing plays as silence: on 2026-12-11, 25 of the 103
entries have a file (15 sound effects, 10 interface sounds); the ambient, music, creature, weather
and vehicle entries are names waiting for recordings.

### What plays, and from where

- **Interface and game sounds:** `engine/sfx.rs` plays a notice's chime on the notifications bus,
  the ECS systems' `sfx_events` (a craft or a build finishing), the queued sounds, and the hits
  (`pending_hit_sfx`, 2026-12-23), each quieter the further off it is but not placed to a side; the frame's
  audio stage (`frame_audio`, stage 35 in [frame-loop.md](frame-loop.md)) adds a footstep every
  1.5 m walked (grass on a planet, a soft shoe on paving aboard since 2026-12-29, its four takes in turn) and the click of a button
  egui reports as clicked.
- **Music and the ship's hum:** `engine/music.rs` hands `humanity_music`'s two kira sounds, the
  score (`ScoreSoundData`) and the bed (`BedSoundData`: the hum from `data/audio/hum_sources.ron`
  and its tones), their context each frame through kira's latest-value channels. The score is built
  on a worker thread (BUG-270), a new one takes over at a phrase, and it ducks under a playing
  video. Everything about it: [music.md](music.md).
- **Video and recorded sound:** the media player decodes its Opus track and kira pulls it on its
  own decode thread (`src/media/audio.rs`); the video clock follows the sound card
  ([media-player.md](media-player.md)). The chat's videos, the Media page and voice messages
  (`gui/pages/chat/voice_note.rs`) are kept in step by `frame_audio`.
- **Sound placed in the world:** an in-world screen's video plays through `play_stream`, its volume
  and pan set each frame by `engine::screens::video::audio_placement`: a linear fade to
  `AUDIO_MAX_DISTANCE_M` (50 m) and a pan from the screen's bearing relative to the listener's right
  (`PAN_STRENGTH` 0.7). This is the only positioned sound that plays.
- **Voice calls:** `src/net/voice.rs` captures and plays through cpal (WASAPI on Windows) with
  libopus, outside kira and outside these sliders.

### Loudness

With "Even out loudness" on (Settings > Audio, on by default), each sound is first levelled to the
loudness of its kind (speech, video, music, sound effects, ambience, interface, notifications),
measured with the ITU-R BS.1770 meter (`audio/loudness.rs`); the catalog's `volume` then says how far
under that it sits. The targets are `data/audio/loudness.toml`, the shipped files' measurements
`data/audio/measured_loudness.toml` (`just loudness` regenerates it; a lib test catches a stale one);
a sound not measured there is measured as it loads. On top, each person can raise or lower any
shipped sound by -24 to +12 dB (Settings > Audio > Sound levels, `audio/sound_levels.rs`), and
chooses the volume a new video starts at (`audio/start_volume.rs`). The rules and the later rungs:
[loudness.md](loudness.md).

## 3. Data and modding

- **Add or replace a sound:** put the file under `assets/audio/`, add or edit its entry in
  `data/sounds.toml`, name it in plain words (`sound_names.<id>` in `data/i18n/en.json`; a lib test
  fails without it), run `just loudness`.
- **Change how loud a kind of sound plays:** `data/audio/loudness.toml`.
- **The hum:** `data/audio/hum_sources.ron`. **The music:** `data/music/` ([music.md](music.md)).
- **Reloading:** the engine's catalog is read at boot. `data/sounds.toml`'s header says "Hot-reloadable
  via FileWatcher", but no hot-reload gate reloads it (checked 2026-12-11); with the reuse switch off,
  the AudioManager re-reads the catalog, the levels and every sound file at each play, so an edited
  file is heard on its next play.

## 4. Interfaces

- **Owned by:** `EngineState::audio` (`Option<AudioManager>`); the GUI reaches it through the engine
  (the Settings page's sliders write `GuiState`, applied by `sfx::sync_volumes`).
- **Callers:** `engine/sfx.rs`, `frame_audio.rs`, `music.rs`, `src/media/`, `engine/screens/video.rs`,
  `gui/widgets/sound_view.rs`, `gui/pages/chat/voice_note.rs`, Settings > Audio.
- **Measurement for tools:** `audio::measure_file`, `measure_shipped` (what `just loudness` runs).
- **Nothing here is networked** (CLAUDE.md's compute and bandwidth budget: cosmetic sound runs on
  each client).

## 5. Rules that must stay true

- **A script-launched instance is silent** until a person clicks into it (`launch_focus.rs`,
  BUG-097; CLAUDE.md promises the operator that a script-launched game opens silent).
- **One mixer, one set of sliders:** every sound but a voice call goes through the AudioManager, so
  master and the buses govern it.
- **`play_stream`'s amplitude is absolute,** at attach and at every update, or the first frames play
  at the wrong level (the comment on `play_stream` has the 33-times-too-loud history).
- **Every kept copy obeys the reuse switch** (decoded sounds, measurements, the levels; the music's
  bank).
- **Every shipped sound is measured and named** (lib tests in `audio/` and the i18n checks).
- **Audio is gated `native`;** the relay builds none of it.

## 6. Limits and known gaps

- **No 3D audio for game sounds.** `play_spatial` has no caller outside its test, and the catalog's
  `spatial` is read by nothing. An effect's sound and a door's grow softer with distance by their rows'
  `falloff_min` and `falloff_max` (`sfx::play_from`), placed to no side; footsteps and machines play
  unplaced. The audio module's header still promises "spatial audio".
- **76 of the 107 catalog entries have no file** and play as silence.
- **The sliders are multipliers, not kira tracks:** no per-bus effects (reverb, low-pass) and no
  bus-level ducking; the music's ducking under video is done inside `humanity_music`.
- **Voice calls ignore the sliders** and "Even out loudness" (a separate path; call audio's own plan
  is in [docs/reference/research/2026-12-02-call-audio-quality/](../reference/research/2026-12-02-call-audio-quality/)).
- **The catalog is not hot-reloaded** with reuse on (section 3).

## 7. What is next

Written plans: [loudness.md](loudness.md) (the later rungs: video and speech levelled as they play,
the hum and the music measured); [music.md](music.md) (its remaining rungs);
[in-world-screens.md](in-world-screens.md) for a screen's sound.

*Suggestions (not written plans):* either give game sounds a position by wiring the catalog's
`spatial` fields through one placement law (the screens' `audio_placement` is the one in use) or
remove `play_spatial` and the unread fields under the KISS rule; correct `sounds.toml`'s
hot-reload line and the module header.

## 8. Where to look

- `crates/humanity-core/src/audio/mod.rs`: `AudioManager`, the play calls, the buses, the stub.
- `crates/humanity-core/src/audio/sounds.rs`: `SoundCatalog`, `SoundEntry`.
- `crates/humanity-core/src/audio/loudness.rs`, `levels.rs`, `sound_levels.rs`, `start_volume.rs`:
  loudness and the person's levels.
- `src/engine/sfx.rs`, `frame_audio.rs`: what plays each frame and the volume sync.
- `src/engine/music.rs`, `crates/humanity-music/`: the generated music and the hum.
- `src/engine/launch_focus.rs`: when the device is opened.
- `src/media/audio.rs`, `src/engine/screens/video.rs`: video sound and its placement.
- `src/net/voice.rs`: voice calls.
- Tests: `crates/humanity-core/src/audio/*_tests.rs` and the tests in `mod.rs` and `sounds.rs`,
  `src/engine/music_tests.rs`, `crates/humanity-music/src/tests_audio.rs`.

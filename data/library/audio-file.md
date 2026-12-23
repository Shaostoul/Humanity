# Adding a Sound to HumanityOS

**Checked against the code 2026-12-11:** the catalog is read at startup by
`src/engine/engine_boot.rs` (not `src/lib.rs`); the game plays a sound only where something asks
for its id, so the guide now starts with giving an existing sound your own file; today playback
uses only `path`, `volume` and `bus` (`variations`, `loop`, `spatial` and the falloff fields are
read but not used yet); the `notifications` bus added; Settings > Audio > Sound levels shows a new
entry within seconds; where the folders are; `just validate-data` is for source checkouts only.

This guide shows you how to put your own sound into the game, step by step. You do not need any programming experience. If you can open a folder and edit a text file, you can do this.

## What is a sound in HumanityOS?

A sound in HumanityOS is two things working together: an audio file (the actual noise, saved in a format called `.ogg`) and one small entry in a text file that tells the game about it. The text file gives the sound a name (its id), says which file to play, how loud it should be, and which volume slider controls it. The game reads that text file when it starts up and learns every sound it can play.

## What you need

1. **A text editor.** This is a program for editing plain text files. Windows comes with one called Notepad. Any text editor works.
2. **Two folders of the game.** To find them, open HumanityOS, go to **Settings**, then **Data**, and press **Open** on the line "Game data (modding)". That opens your data folder. (If you unpacked the game's download, it is the `data` folder next to `HumanityOS.exe`.) The folder that holds it also holds an `assets` folder, and the game looks for sound files there:
   - `assets/audio/` : where the actual audio files live, sorted into subfolders `ui/` (interface clicks) and `sfx/` (sound effects). For example, `assets/audio/ui/button_click.ogg` is the click you hear on buttons.
   - `data/sounds.toml` : the text file that lists every sound. TOML is just a simple, human-readable text format. You edit it like any other text file.
3. **An audio file in `.ogg` format.** OGG (also called Vorbis) is a free, open audio format, like MP3 but with no licensing strings attached. Many free tools (for example, the free program Audacity) can save or convert audio to `.ogg`. A `.wav` file works as well, and is bigger; the game's own hit sounds are `.wav`. If you use someone else's sound, check that you are allowed to. The file `assets/audio/LICENSE.md` shows how the game's own sounds are credited.

## How the game uses a sound

The game plays a sound when something in the game asks for its id: opening a door asks for `sfx.door_open`, a button click for `sfx.button_click`, and so on. Those requests are part of the program. So there are two things you can do with a text editor:

- **Give a sound the game already plays your own file** (Part 1). This is the change you will hear in play.
- **Add a brand-new sound entry** (Part 2). It joins the catalog, and you can hear it on the Sound levels page, but nothing in the game asks for a new id yet, so it does not play by itself during play.

## Step by step

### Part 1: give an existing sound your own file

1. **Put your audio file in place.** Copy your `.ogg` file into `assets/audio/sfx/` (for a sound effect) or `assets/audio/ui/` (for an interface sound). Give it a simple lowercase name with underscores, like `my_door.ogg`. (The catalog also mentions `ambient/`, `music/` and `voice/` folders. Those do not exist on disk yet, so stick with `ui/` or `sfx/`.)
2. **Open the catalog.** In your text editor, open `data/sounds.toml`. Make a safety copy of it first, somewhere outside the data folder.
3. **Find the sound you want to change.** Each sound is a block that starts with its id in square brackets. Here is the door's, exactly as it is in the file:

   ```toml
   [sfx.door_open]
   path = "audio/sfx/door_open.ogg"
   volume = 0.5
   loop = false
   spatial = true
   falloff_min = 1.0
   falloff_max = 15.0
   bus = "sfx"
   tags = ["building", "interaction", "door"]
   ```

4. **Point it at your file.** Change the `path` line to your file, for example `path = "audio/sfx/my_door.ogg"`. The path always starts from inside the `assets/` folder, so you write `audio/sfx/...`, not `assets/audio/sfx/...`.
5. **Adjust the volume if you like.** `volume` goes from 0.0 (silent) to 1.0 (full).
6. **Save the file**, and restart the game (see below).

### Part 2: add a new sound entry

1. Put your `.ogg` file in place, as in Part 1.
2. In `data/sounds.toml`, copy a whole block (such as the `[sfx.door_open]` block above) and paste it at the bottom of the file, leaving one blank line above it.
3. **Rename it.** Change the first line, the part in square brackets. `[sfx.door_open]` becomes `[sfx.my_sound]` (keep `sfx.` at the front for a sound effect, or use `ui.` for an interface sound). This name is the sound's id.
4. **Point it at your file** with the `path` line, as in Part 1, and set its `volume` and `bus` (the field reference explains each).
5. **Save the file.**

## Seeing it in the game

The game reads the sound catalog **once, when it starts**. In technical terms: `src/engine/engine_boot.rs` calls `SoundCatalog::load` with your data folder at engine startup, which parses `data/sounds.toml` into a lookup table of dotted ids (the code for this lives in `crates/humanity-core/src/audio/sounds.rs`). So after you add or change an entry, **fully close and restart the game** to hear the change. (The comment at the top of `data/sounds.toml` says "Hot-reloadable via FileWatcher"; nothing reloads the playing catalog yet, so a restart is required.)

There is one quick check that needs no restart: open **Settings > Audio > Sound levels**. That list reads `sounds.toml` again every few seconds while it is open, and shows every entry whose sound file it can find. A new entry of yours appears there within a few seconds of saving, named after the last part of its id (`sfx.my_sound` shows as "my sound"). If it does not appear, the entry has a mistake or its `path` does not match where you put the file. Its **Play** button plays it once you have restarted.

## If something goes wrong

- **No sounds at all after your edit.** A mistake that breaks the whole file (a missing quote mark or bracket) makes the game read no sounds, so everything goes quiet. The game does not note this in its log today. Compare your entry against a working one, or put your safety copy back.
- **Only your sound is missing.** An entry with a wrong kind of value (words where a number belongs, say) is skipped and the rest still play. The usual causes are a typo in the file name, a `path` that does not match where you put the file, or a missing quote mark.
- **Compare against a working entry.** Put your entry side by side with `[sfx.door_open]` and look for differences in punctuation. TOML cares about quotes, brackets, and the equals signs.
- **Developers only.** If you work from a copy of the source code (with Rust and Node installed), `just validate-data` checks the data files in that copy, not your game's data folder. Its first run takes minutes because it builds the program.

## Field reference

Every field you can put in a sound entry, in plain words. The first three are the ones that change what you hear today:

- `path` : where the audio file is, starting from inside `assets/`. Example: `"audio/sfx/my_sound.ogg"`. Required.
- `volume` : how loud, from 0.0 (silent) to 1.0 (full). If you leave it out, the game uses 0.5.
- `bus` : which volume slider in Settings > Audio controls this sound. `"ui"` is the interface volume, `"notifications"` the notifications volume, `"music"` the music volume, `"ambient"` the ambience volume, and `"sfx"` and `"voice"` both follow the sound-effects volume. If you leave it out, the game uses `"sfx"`.
- `category` (optional) : the kind of sound it is for "Even out loudness" in Settings > Audio, such as `"interface"`, when its bus does not already say it. The kinds are listed in `data/audio/loudness.toml`.
- `loop` : `true` means the sound should repeat until stopped; `false` means it plays once. Written down for each sound, but the game plays every catalogued sound once today.
- `spatial` : `true` means the sound should come from a spot in the 3D world and get quieter with distance. Not used yet: sounds play at the same level wherever you are.
- `falloff_min` and `falloff_max` : for spatial sounds, the distances in meters where the sound starts to fade and where it is silent (`falloff_max` is 20.0 if left out). Not used yet, like `spatial`.
- `variations` : an optional list of alternate audio files, meant to be picked at random so repeated sounds (like footsteps) do not sound robotic. Not used yet: the game always plays `path`.
- `tags` : optional list of descriptive words. They help organize and find sounds; they do not change how the sound plays.

One note for the curious: there is a file called `schemas/sound.toml` in the source code, but it is out of date. It describes an older CSV-based sound format with fields (like `pitch` and `priority`) and folder paths that no longer exist. The real, authoritative list of fields is the `SoundEntry` structure in `crates/humanity-core/src/audio/sounds.rs`, which is exactly what this guide documents.

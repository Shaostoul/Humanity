# Input and key bindings: which key does what, and where that is written

**Status (2026-12-11):** built. Settings > Controls has rebound keys since 2026-08-12; since
2026-12-08 every default key lives in a text file, `data/keybinds.toml`, and a person's own changes in
a second text file, `keybinds.toml` beside their settings. Both files are read again while the app
runs. Not built yet: mouse buttons are not rebindable, and the page-local keys of several app pages
(the Music page alone binds 17) are still written in Rust (section 6). The website has its own,
separate page shortcuts.
**Code:** `crates/humanity-core/src/input/` (the actions, the chord grammar, the file reader),
`src/config/keybinds_file.rs` (where the files are, when they are read and written),
`src/engine/frame_keys.rs` (the key handler), `src/engine/keybind_capture.rs` (rebinding by pressing a
key), `src/gui/pages/settings_controls.rs` (the Controls page). **Data:** `data/keybinds.toml`, the
person's `keybinds.toml`, `data/keymaps.ron` (the F1 key list), `data/i18n/en.json` (`controls.*`,
`keys.*`), `data/keybindings/web.json` (the website's own shortcuts). **Related:**
[hot-reload.md](hot-reload.md), [config-and-data-folders.md](config-and-data-folders.md),
[navigation.md](navigation.md) (Back, Forward and the mouse's side buttons),
[in-app-ops.md](in-app-ops.md), [ui-system.md](ui-system.md).
**Checked against the code 2026-12-11 (fact-checked):** the Music page's 17 keys written in Rust;
five Controls-page settings in `config.json`, not three; `data/keymaps.ron` is read once at start;
build mode's place step also reads the map.

## 1. What it is for

Every key the 3D game and the app around it read should be changeable by the person, in the app
and in a text editor, without rebuilding anything. The operator's rule, 2026-12-08 (CLAUDE.md,
"Moddable with a text editor"): "Can we not make all bindings rebindable in a human readable format
editable with a text editor like notepad++? The notepad fallback always ensure people can edit
variables we want editable without requiring rebuilding the exe."

So the split is: **code holds what an action does**, and **data holds which key drives it**. An
*action* is one thing a key can do (jump, open the inventory, undo). A *binding* is the list of keys
that drive one action. A *chord* is a key pressed with modifiers held (Ctrl, Shift, Alt).

## 2. How it works

### The actions

`GameAction` (`crates/humanity-core/src/input/bindings.rs:62`) lists every action a key can drive:
58 today, declared by the `game_actions!` macro, one line each with its stable id, the name the files
use (`Jump => "jump"`). An action exists only if code somewhere does it. Its keys, its group on the
Controls page and its words are data: the keys in `data/keybinds.toml`, the words in
`data/i18n/en.json` under `controls.action.<id>` and `controls.action.<id>_hint`.

The 58 sit in 8 groups, the `[group]` lines of `data/keybinds.toml`: movement, interaction, camera,
world, hotbar, construction, everywhere (Back, the F1 list, Back and Forward through pages, the text
size, the chat footer, paste a picture, save a picture of the screen, push to talk), developer (F2 to F11).

### Key names and chords

Key names are the W3C "UI Events KeyboardEvent code" values, which are exactly winit 0.30's
`KeyCode` names (`key_names.rs:19`, `KEY_CODES`). A code names where a key **sits** on a US layout,
not the letter printed on it, so `KeyW` is the key above `KeyS` on every keyboard and walking keeps
its shape on AZERTY. In the files letters and digits are written bare (`"W"`, `"1"`) and every other
key by its code (`"Space"`, `"ShiftLeft"`, `"F1"`); `key_names::canonical` reads both, in any case.

A chord is stored as `Ctrl+Shift+Alt+<code>`, in that order (`bindings::chord_text`). The matching
rule (`Keybinds::matches`, `actions_for`):

- a key bound **alone** works whatever modifiers are held, so sprinting and walking mix;
- a chord **with** modifiers needs exactly those held, so Ctrl+Z undoes and Ctrl+Shift+Z redoes;
- on a press, a chord held exactly wins over the same key bound alone (Ctrl+D duplicates without
  also stepping right on D);
- on a release, the key alone is matched, so a held action lets go even if a modifier was let go
  first.

Ctrl means Control, or Command on a Mac (the key handler tracks both as one).

### Keys the operating system keeps

`key_names::OS_RESERVED` (`key_names.rs:87`) lists the keys Windows, macOS or Linux act on before the
game sees them: the Windows key (Command on a Mac) alone or with anything, Print Screen, Alt+Tab,
Alt+F4, Alt+Space, Alt+Escape, Ctrl+Escape, Ctrl+Shift+Escape, Ctrl+Alt+Delete. A file that binds one
is refused, and the capture on the Controls page refuses it with the reason in words.

### The two files and the live map

1. **The defaults**, `data/keybinds.toml`. Every action must have a line, under a `[group]`
   (`keymap_file::parse_defaults`). The same file is compiled into the exe
   (`embedded_data::KEYBINDS_TOML`, `crates/humanity-core/src/embedded_data.rs:98`) for a copy shipped
   without a data folder. Editing it changes the keys for everyone who plays from that game folder:
   that is a mod.
2. **The person's own file**, `keybinds.toml` beside `config.json` (`keybinds_file::person_path`,
   `src/config/keybinds_file.rs:45`; on Windows normally `%APPDATA%\HumanityOS\keybinds.toml`, beside
   the exe in portable mode: see [config-and-data-folders.md](config-and-data-folders.md)). It holds
   only the actions the person changed; any action may sit under any group
   (`keymap_file::parse_person`). `config.json` holds no key at all.

The live map, `Keybinds` (`bindings.rs:398`), is the defaults with the person's changes laid over
them (`Keybinds::with_changes`): a key the person gives to an action is taken from whichever action
the defaults gave it to. Its one invariant: a stored chord belongs to at most one action.

### When the files are read

- **At start**, `keybinds_file::load_at_boot` (`keybinds_file.rs:125`) reads both. A refused defaults
  file falls back to the copy built into the exe; a refused person's file runs on every line of it
  that did read, with the default for each line to fix (BUG-479). The problems are shown on Settings >
  Controls until fixed.
- **While running**, the data folder's watcher reports a save of either file (the person's file is
  outside `data/`, so it is watched on its own: `HotReloadCoordinator::watch_file`, registered at
  `src/engine/engine_boot.rs:68`). `engine/hot_reload_gates.rs` calls `keybinds_file::apply_changes`,
  which reads both again (`reload`, `keybinds_file.rs:154`). If both read, the new keys work from the
  next key press and a toast says so; if either is refused, the keys stay as they were and a toast and
  Settings > Controls say which line is wrong and why. The app's own save coming back through the
  watcher changes nothing and says nothing.
- **When the storage choice moves the file** (the first-boot chooser's Portable puts `config.json`, and
  the key file beside it, next to the exe), `keybinds_file::follow_storage_choice` points the watch at
  the new place the same frame.

### What a refused file means

A file that does not read is refused **whole**, with one `Problem` per wrong line
(`keymap_file.rs:29`): broken TOML, a key name or action name the game does not know, a key given to
two actions, an action written twice, a list written without square brackets, a reserved key. The
words come from `data/i18n/en.json` (`controls.problem.*`).

### The key handler

`src/engine/frame_keys.rs::run` receives each window key event, names the key by its `KeyCode` debug
name, and asks the live map `actions_for(key, mods, pressed)`. The only `KeyCode`s it compares by name
are the eight modifier trackers (what is HELD, not what a key does); the test
`no_key_is_compared_by_name_in_the_key_handler` (`src/engine/frame_keys_tests.rs:29`) holds it to
that. Held movement actions feed the controller (`engine/input.rs::apply_game_action`) and the
`InputState` in the DataStore (`frame_keys.rs:799`), which the driving and movement stages read.

The app's page shortcuts that egui sees but the window's raw keys do not reach (the text size, Back
and Forward, the chat box's Alt+C) ask `Keybinds::egui_pressed` (`bindings.rs:618`): used in
`gui/font_size.rs`, `gui/history.rs` and `gui/chat_box.rs` (`chat_box`, which replaced the chat
footer's `chat_footer_fold` on 2026-12-18, the same key).

### Rebinding in the app: Settings > Controls

`src/gui/pages/settings_controls.rs::draw_keys` lists every action by group, with its words and hint,
a primary and a second key cell, a reset per action and Reset all. Clicking a cell arms a capture
(`GuiState.prefs.keybind_capture`); the next key press becomes that binding
(`engine/keybind_capture.rs::handle_keybind_capture`):

- the Back key (the `menu_back` action, Escape as shipped) cancels;
- Delete clears the slot (`CLEAR_KEY`, a control of the capture itself);
- Ctrl, Shift and Alt held with a key make a chord; one pressed on its own binds itself (Left Shift
  can sprint);
- a key the operating system keeps is refused with the reason;
- a key another action holds asks before moving it (`keybind_conflict`), never a silent double bind;
- anything else binds and marks the key file dirty; the frame's tail writes the person's file
  (`keybinds_file::save_if_changed`).

The page also has a card that says the same keys are in a text file and offers **Open my key file**
(written first if it does not exist, every default listed as a `#` note), **Show the folder** and
**Open the defaults** (`open_person_file`, `open_defaults_file`): Notepad on Windows, the default
text editor on a Mac, `xdg-open` on Linux. On a phone the card offers no text editor and says so.
Settings > Audio's push-to-talk key is the same `push_to_talk` binding.

Next to the keys, the same page holds five settings that live in `config.json` (`AppConfig`), not
the key files: Mouse Sensitivity (`mouse_sensitivity`), Invert Y-Axis (`invert_y`), Screen aim
assist for the in-world screens (`screen_aim_assist`), its aim cone in degrees
(`screen_aim_cone_deg`, the slider's range from `data/gui/screens.json`) and Crouch held or toggled
(`crouch_toggle`) (`src/config.rs:327`, `:330`, `:335`, `:338`, `:1018`; drawn at
`src/gui/pages/settings.rs:3450-3475`).

### The F1 key list

Holding F1 (`keymap_overlay`) shows the keys for the current screen (`src/gui/pages/keymap.rs`).
`data/keymaps.ron` describes each screen's list and binds nothing: where a key goes, a row writes the
action's id in braces, `{interact}`, and `keymap::live_keys` puts in that action's live keys, so the
list names the key that works for this person. Mouse buttons and the wheel are written as words
there, because they are not in the keymap yet.

## 3. Data and modding

| File | Format | Who writes it | Reloads live |
|---|---|---|---|
| `data/keybinds.toml` | TOML: `[group]` then `action_id = ["Key", "Ctrl+Key"]` | the game ships it; a modder may edit it | yes (`hot_reload_gates.rs`) |
| person's `keybinds.toml` | the same format; only changed actions | Settings > Controls, or the person in Notepad | yes |
| `keybinds.kept-<n>.toml` | the same format | the Controls page, before it writes over a file that did not read (BUG-479) | not read |
| `data/keymaps.ron` | RON list of `(context, binds: [(action, keys)])` | the game ships it | no: read once at start (`engine_boot.rs:118`); restart after editing. The F1 re-read when the list is empty (`frame_keys.rs:208`) never fires in the running app, because `load_keymaps` always returns at least a one-entry fallback (`src/gui/pages/keymap.rs:62-76`) |
| `data/i18n/en.json` `controls.*`, `keys.*` | JSON | `node scripts/i18n-add.js` | no: the word catalogue is read once a run |
| `data/keybindings/web.json` | JSON groups of `{id, label, default, href}` | the website's Settings > Keybindings | website only |

A line, as the header of `data/keybinds.toml` explains to anyone who opens it:

```toml
[movement]
jump = ["Space"]                        # one key
sprint = ["ShiftLeft", "ShiftRight"]    # any of them works
[construction]
redo = ["Ctrl+Shift+Z", "Ctrl+Y"]       # chords
creature_editor = []                    # no key at all
```

**What a modder can safely change:** any key in either file. Write the person's file for your own
keys; edit `data/keybinds.toml` only to change the defaults for a whole game folder.

**What to watch:** a defaults file must name **every** action. When an update adds an action, an
edited `data/keybinds.toml` is kept by the data folder's refresh (edits are never overwritten:
[config-and-data-folders.md](config-and-data-folders.md)), but it now lacks the new action, so it is
refused whole and the game runs on the copy built into the exe until the line is added. The Controls
page names the missing action (`controls.problem.missing`). The person's own file has no such
problem: it holds only changes.

**The website** does not run the 3D game, so it has no copy of this keymap. Its page shortcuts are
`data/keybindings/web.json`, rebound per browser in its Settings > Keybindings and kept in
`localStorage` (`hos_keybinds_v1`), dispatched by `web/shared/shell.js`.

## 4. Interfaces

- **Reads the map:** `engine/frame_keys.rs` (`actions_for`), `engine/build_place.rs` (`actions_for`,
  `:1024`), `gui/font_size.rs`, `gui/history.rs`,
  `gui/chat_box.rs` (`egui_pressed`), `gui/pages/keymap.rs` (`all_key_words`), and any
  hint that names a key (`Keybinds::key_words`: "Press E to use" follows a rebind).
- **Writes the map:** `engine/keybind_capture.rs` (capture), `settings_controls.rs` (reset, Reset
  all), `keybinds_file::reload` (a file saved on disk).
- **State on `GuiState`:** `keybinds`, `keybind_capture`, `keybind_conflict`, `keybinds_dirty`,
  `keybind_file_problems`, `keybind_file_kept`.
- **Watcher name:** a change to the person's file is reported as `<settings folder>/keybinds.toml`
  (`keybinds_file::PERSON_TAG`), a name no file in `data/` can have.
- **Storage:** `storage::PERSON_FILES` lists `keybinds.toml` and `PERSON_FILE_PREFIXES` lists
  `keybinds.kept-`, so a storage switch carries them (BUG-480).

### Adding a new action

1. Add one line to the `game_actions!` block in `bindings.rs`: `MyAction => "my_action",`.
2. Add its default under a `[group]` in `data/keybinds.toml`, or `my_action = []` for no default key.
   The test `every_action_the_code_handles_has_a_default_in_the_data_file` fails without it, and the
   copy built into the exe panics at start if it does not read (`Keymap::shipped`).
3. Add its words with `node scripts/i18n-add.js`: `controls.action.my_action` and
   `controls.action.my_action_hint` (and `controls.group.<group>` for a new group).
4. Do the action where keys are handled: `does(GA::MyAction)` in `engine/frame_keys.rs`, or
   `keybinds.egui_pressed(GameAction::MyAction, event)` in a page.
5. If the F1 list should show it, write `{my_action}` in the right context of `data/keymaps.ron`.
6. Never write a key name into Rust as a default: `no_key_is_written_into_rust_as_a_default` scans
   `bindings.rs` for one.

## 5. Rules that must stay true

- **No key is written into the keymap's Rust as a default.** Pinned by
  `bindings_tests.rs::no_key_is_written_into_rust_as_a_default` and its own self-check
  `the_key_literal_scan_finds_a_default_written_in_code`.
- **Every action has a default line, and every line names a real action.**
  `every_action_the_code_handles_has_a_default_in_the_data_file`,
  `every_action_named_in_the_file_exists`; the exe's copy equals the repo's file (same test).
- **The key handler compares no key by name** except the modifier trackers.
  `frame_keys_tests.rs::no_key_is_compared_by_name_in_the_key_handler`.
- **One key, one action.** A file giving a key to two actions is refused
  (`keymap_file_tests.rs::a_bad_key_name_or_a_doubled_key_is_refused_with_words`); a capture of a taken
  key asks first.
- **A refused file never loses the person's work.** The Controls page never writes over a person's
  file that does not read without keeping it whole first as `keybinds.kept-<n>.toml`
  (`keybinds_file_tests.rs::a_file_refused_while_running_is_kept_before_the_page_writes`,
  `a_file_refused_at_start_is_kept_and_its_good_lines_survive_the_next_save`).
- **A save in Notepad works while running.**
  `keybinds_file_tests.rs::editing_the_persons_file_while_running_changes_what_a_key_does` (a real
  watcher on a scratch folder) and `a_broken_edit_is_refused_with_words_and_the_last_good_map_stays`.
- **config.json holds no key.** `the_controls_page_writes_the_persons_file_and_not_config_json`.
- **The watch follows the file** when the storage choice moves it:
  `the_watch_follows_the_key_file_when_the_storage_choice_moves_it`.
- **Tests never touch the real file.** `person_path` answers the test stand-in folder in a test build
  (BUG-443/445).

## 6. Limits and known gaps

How far the code is from "every binding rebindable in a file Notepad can edit, reloaded while
running" (checked 2026-12-11):

- **Met for the keyboard in the 3D game and the app-wide shortcuts:** all 59 actions, both files,
  live reload, refusal with line numbers, the Controls page.
- **Mouse buttons are not in the keymap.** `src/engine/frame_mouse.rs:11-12` reads the left and right
  buttons directly; the wheel and the side buttons are not bindable. Mouse sensitivity, invert and
  crouch mode are settings in `config.json` (a JSON file Notepad can open, but read only at start).
- **Page-local keys are still written in Rust**, outside any text box (where keys keep their
  usual meaning, as the file's header says). The Music page binds 17 (`src/gui/pages/music/keys.rs:34-82`,
  `handle`): Space plays and pauses, N or Right and P or Left step through the list, S shuffles,
  R cycles repeat, U shows or hides Up next, L likes, 1 to 4 pick a tab, `[` and `]` show fewer or
  more bars in the piano roll, F turns following the music on or off, `/` searches Written music.
  Elsewhere: Escape closes the server list
  (`src/gui/pages/server_strip.rs:385`); Home recentres the Maps canvas
  (`src/gui/pages/maps/controls.rs:48`); Left and Right page through a game's screenshots
  (`src/gui/pages/apps/game_detail.rs:384`); Ctrl+Enter cuts to program in Studio
  (`src/gui/pages/studio.rs:764`); `/` and Escape search the Library (`src/gui/pages/library.rs:332`);
  Enter, Backspace, Escape and Delete, and the characters of a sum, drive the Calculator
  (`src/gui/pages/calculator.rs`, the top of `draw`); the
  arrows step a focused slider (`src/gui/widgets/mod.rs:983`, `widgets/video_view.rs:550`,
  `pages/music/transport.rs:197`). The capture's own Delete is fixed by design.
- **An edited defaults file is refused after an update adds an action** (section 3), and the whole
  file is then ignored rather than merged.
- **The F1 list and the key words do not reload live**: `data/keymaps.ron` and `en.json` need a
  restart.
- **`InputManager`** (`crates/humanity-core/src/input/mod.rs:37`) is an empty stub with a TODO and no
  caller; the real map is `Keybinds`.
- **No gamepad.** Nothing reads a controller.

## 7. What is next

Written plans:

- **The mouse's side buttons as game buttons, unbound by default, bindable in Settings > Controls**:
  `data/keybinds.toml` gains mouse button names beside its key names ([navigation.md](navigation.md),
  section 11). **F6 and Shift+F6** to jump between regions go into the keymap too (section 12).

Suggestions (not decided):

- Move the page-local keys listed in section 6 into `data/keybinds.toml` as actions, so the header's
  "Every other key the game reads is in this file" holds for the pages too.
- Read `data/keymaps.ron` again on save, through the same gate as the key files.
- Delete the `InputManager` stub (KISS).

## 8. Where to look

- `crates/humanity-core/src/input/bindings.rs`: `GameAction`, `Keybinds`, `Keymap`, chords, matching.
- `crates/humanity-core/src/input/keymap_file.rs`: reading and writing the TOML files, `Problem`.
- `crates/humanity-core/src/input/key_names.rs`: `KEY_CODES`, `OS_RESERVED`, `canonical`.
- `crates/humanity-core/src/input/mod.rs`: `InputState` (held movement for the systems).
- `src/config/keybinds_file.rs`: paths, `load_at_boot`, `reload`, `save_if_changed`, kept copies,
  opening the files.
- `src/engine/frame_keys.rs`: the key handler. `src/engine/keybind_capture.rs`: the capture.
- `src/engine/hot_reload_gates.rs`: where a saved key file is noticed.
- `src/gui/pages/settings_controls.rs` (and `settings.rs::draw_controls_content`): the page.
- `src/gui/pages/keymap.rs`: the F1 list.
- `data/keybinds.toml`, `data/keymaps.ron`, `data/keybindings/web.json`.
- Tests: `crates/humanity-core/src/input/bindings_tests.rs`, `keymap_file_tests.rs`,
  `key_names.rs` (its own tests), `src/config/keybinds_file_tests.rs`, `src/config/person_files_tests.rs`,
  `src/engine/frame_keys_tests.rs`, `src/gui/pages/settings_controls_tests.rs`,
  `crates/humanity-core/src/hot_reload/watcher.rs` (`a_watched_file_outside_the_data_folder_is_reported_by_its_name`).

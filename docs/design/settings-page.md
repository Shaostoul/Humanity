# The Settings page: every personal choice, behind a few pictures, saved and reloaded

**Status (2027-01-01):** built on both apps, each with "Find a setting" (2.1b). Since 2027-01-01 it opens on
nine pictures, a setting is one line with its words behind a small ?, and Graphics opens on four pictures
(2.1, and section 7 for what is still to come). The desktop page has 16 sections (`SECTIONS`,
src/gui/pages/settings.rs); the website's has 16, named differently (section 2.7). Built pieces carry their own dates in the code (Graphics with its costs 2026-11-10,
Notifications 2026-10-30, AI 2026-11-09, Credits 2026-08-26, Updates moved here 2026-11-27, the
narrow-screen picker 2026-11-27, Synced folders 2026-12-10). Dark Mode, which changed nothing, was removed 2026-12-17 (BUG-234).
**Code:** `src/gui/pages/settings.rs` and `src/gui/pages/settings/` (27 files), the sections in
other files (`settings_controls.rs`, `settings_gameplay.rs`, `settings_garden.rs`,
`settings_music.rs`, `settings_time.rs`, `privacy.rs`, `safety.rs`, `files/in_messages.rs`),
`src/gui/settings_state.rs`, `src/config.rs` and `src/config/`; the website's
`web/pages/settings.html`, `settings-app.js`, `settings-privacy.js`.
**Data:** `config.json`, `identity.json`, `keybinds.toml` (per person); `data/gui/theme.ron`,
`data/keybinds.toml`, `data/gui/graphics_settings.ron`, `data/credits.ron` (shipped).
**Related:** [graphics-settings.md](graphics-settings.md), [notifications.md](notifications.md),
[ui-system.md](ui-system.md) (tokens, words, hints), [unlock-and-recovery-phrase-ui.md](unlock-and-recovery-phrase-ui.md),
[navigation.md](navigation.md), [server-settings-page.md](server-settings-page.md) (a different
page: a server's settings, not yours).

## 1. What it is for

Everything a person chooses for themselves on this device: their account and its key, how the app
looks and moves, sound, graphics, gameplay tuning, keys, privacy and safety, where their data
lives, updates, and the credits the app owes. CLAUDE.md's GUI-first rule ("Anything an operator,
admin or user can configure or do MUST be reachable from inside the app") makes this page the
place most of those controls land.

## 2. How it works

### 2.1 The layout (2027-01-01)

Checked against the code 2027-01-01. `settings::draw` (src/gui/pages/settings.rs) draws one of three things under the
page's head (Back to all settings, the name, the Find box):

- **The front** (`settings/front.rs`; the website's `web/pages/settings-front.js`): a picture for each group of
  sections, drawn from how things are set (the volume, your colours, the version), with a line that says so in words.
  Which section stands under which picture is `data/gui/settings_groups.json`, one file for both apps
  (`settings/groups.rs`); a section in no group goes to the last one, so none is ever lost.
- **A part**: the app shows a group's sections one after another in one scroll; the website shows one section at a time
  with the group's sections in a row over it. A press calls `state.go_to(Place::settings(cat), How::Beside)`, so
  opening a part is a step of Back and Forward (`src/gui/history.rs`; the browser's own on the website, where
  `/settings#sound` opens a part and `/settings#audiovideo` a section).
- **What Find found** (2.1b).

**A setting is one line** with a small ? at its end; its words open under it on a press
(`src/gui/widgets/setting_more.rs`; `.s-more` in `web/shared/shell.js`). Settings > Look and language > Explanations
chooses When I ask, Always or Never ([ui-system.md](ui-system.md), the hint modes). Settings that belong together and
are seldom touched stand in a fold, a line that opens (`src/gui/widgets/fold.rs`); Find opens the fold of what it found.

**Graphics** opens on four pictures: Smooth, Balanced, Beautiful and My own (`settings/choice.rs`,
`src/gui/graphics_presets.rs`; [graphics-settings.md](graphics-settings.md)), then the everyday settings beside a picture
(`settings/everyday.rs`), then every setting in ten folds.

### 2.1b Find a setting (2026-12-24)

Checked against the code 2026-12-25. A box over the sections (`settings/find.rs`; the website's
`web/pages/settings-find.js`). The operator, 2026-12-24: "Where's the GUI scale slider? I want to see if
the menu feels better if I increase my scale." It was there, called "Font Size", which hid that it
sizes everything. So the setting is **Size of everything** now, on both apps, and a word typed in the
box lists what it means in place of the sections, each setting with its section under it.

- **What there is to find is read off the page**: every row drawn with `settings_row`, `toggle` or
  `labeled_slider`, and every heading over a setting of more than one row (`named_rows::heading`: Window
  mode, Anti-aliasing, When I sign in to this computer), says its name and place while Settings listens
  (`widgets/named_rows.rs`). There is no list of settings to keep in step, and a setting that is not
  showing is not offered.
- **What else people call it is data**: `data/gui/settings_find.json` gives a setting or a section the
  key of its other words in `data/i18n` ("scale, GUI scale, UI scale, zoom, font, text size"), so each
  language adds its own. Words for how the app looks lead to the Theme page.
- **A press goes there**: the section's own jump (a step of Back and Forward), stopping at the
  setting's row, which stays ringed for five seconds. Enter goes to the first one found.

### 2.2 The sections

`SECTIONS` (settings.rs:186) is the sidebar's list and also what a How-to's step may open, by
the name in lower case (`pages/how_to.rs`). The scroll draws each section with the function below.

| Section | Drawn by | What it holds |
|---|---|---|
| Account | `draw_account_content` (settings.rs:683) | Your data, Identity (the key, the recovery phrase behind its gate, Restore from recovery phrase), Security (passphrase, how it unlocks), addresses for tips; `settings/recovery.rs` (Recovery through trusted people), `own_fingerprint.rs`, `start_at_sign_in.rs` |
| Basics | `draw_basics_content` | Size of everything, Reduce motion, Soften flashes (2026-12-25), how hints are shown, language, the tour, timestamps, Developer mode. How the app looks (the colours, sizes, corners and movement that were Appearance, Animations and Widgets) is the Theme page since 2026-12-23 ([theme-page.md](theme-page.md)); a button at the top of Settings opens it |
| Notifications | `settings/notifications.rs` | This device's choices, synced switches, quiet hours, the muted list |
| Audio | `draw_audio_content` (2931) | Volumes, voice, videos; `settings/sound_levels.rs` (each shipped sound's level), `settings/instruments.rs` (instrument packs) |
| Music | `settings_music::draw` | The Music page's choices |
| Graphics | `settings/graphics.rs` | Every graphics control with what you will see and what it costs on this computer ([graphics-settings.md](graphics-settings.md)), with `furniture.rs`, `garments.rs`, `mirrors.rs` |
| Gameplay | `draw_gameplay_content` (3265) | Survival tuning and which home design loads (born from "disable the wolves... extend the dehydration time") |
| Controls | `draw_controls_content` (3444) | The key bindings, the key file and the reserved keys (`settings_controls.rs`) |
| Privacy | `draw_privacy_content` (3498), mostly `pages/privacy.rs` | Privacy levels, presence, Files in messages (`files/in_messages.rs`), Calls and voice rooms (`settings/calls.rs`) |
| Safety | `pages/safety.rs` `draw_safety_content` | Warnings on messages, visitors in the shared world, the protected setup |
| Media | `draw_media_content` (3551) | The ffmpeg path (auto-detected unless set), for videos the app converts |
| AI | `settings/ai.rs` | "No AI is installed", what this computer can run, what each AI choice will need |
| Data | `draw_data_content` (3904) | Storage (portable or per-user, `storage_switch.rs`), Synced folders, the data folder after an update (`data_folder.rs`), map packs, save snapshots, Kept files, Send my log |
| Updates | `settings/updates.rs` | Look for updates, the version picker; `release_hold.rs` on the computer holding the release key |
| Credits | `draw_credits_content` (4002), `own_licence.rs`, `third_party.rs` | HumanityOS's licences, the attributions from `data/credits.ron`, every linked package's notice |

### 2.3 Where a setting lives while the app runs

Every value the page edits is a field of `SettingsState` (src/gui/settings_state.rs, moved out of
gui/mod.rs on 2026-12-08), kept as `GuiState.prefs.settings`, next to `SettingsCategory`. A control
binds `&mut state.prefs.settings.<field>` and, when the change must be applied or saved, sets
`state.prefs.settings_dirty = true`.

### 2.4 How a setting is saved and loaded

A setting is real only if it survives a restart, which takes four legs:

1. bound to a control on the page;
2. a field on `AppConfig` (src/config.rs);
3. written by `AppConfig::from_gui_state` (config.rs:1683), the save leg;
4. read by `AppConfig::apply_to_gui_state` (config.rs:1907), the load leg (the lint's header calls
   it `apply_to_state`).

The frame's tail (`src/engine/frame_tail.rs:478`) sees `settings_dirty`, applies what needs the
engine (field of view, mouse sensitivity and invert, crouch, walking pace, VSync, window mode,
render distance), then calls `AppConfig::from_gui_state(...).save_soon()`, which writes on the save
writer's thread so the frame never waits for the disk; the exit waits for it. Each save writes the
whole file through a temporary file and a rename (`save_at`, `atomic_write`), so a crash leaves the
old file, not a torn one.

**Where the files are** (`AppConfig::config_path`, config.rs:1455): `HUMANITY_DATA_DIR` when set;
a test build's stand-in folder (BUG-443); beside the exe in portable mode; otherwise
`%APPDATA%\HumanityOS\config.json` on Windows and `~/.config/HumanityOS/config.json` elsewhere;
beside the exe only as the last fallback. (The header of config.rs still says "next to the
executable"; that is now only the fallback.)

**Three things are not in config.json:**

- **The identity** is in `identity.json` beside it (src/config/identity_file.rs, 2026-12-01, after
  BUG-443/BUG-445): only an identity action writes it, and config.json's identity fields are
  `skip_serializing`, so no settings save can empty an identity. See
  [unlock-and-recovery-phrase-ui.md](unlock-and-recovery-phrase-ui.md).
- **The key bindings** are `keybinds.toml` beside it, holding only the keys the person changed,
  over the defaults in `data/keybinds.toml` (src/config/keybinds_file.rs, 2026-12-08). Both are
  plain text Notepad edits, and the running game reads them again when saved; a file that does not
  read is refused and Settings > Controls says which line is wrong.
- **The protected setup** is in its own file beside config.json, read at boot whether or not
  config.json reads, so a fresh or damaged config cannot turn it off
  (`AppConfig::load_protected_setup`).

Some settings are changed on other pages but kept the same way, such as the Files page's folders
and view (`files_folders`, `files_layout`) and the Apps page's added programs (`apps_added`).

### 2.5 The theme editor

It is a page of its own since 2026-12-23, the Theme page (`src/gui/pages/theme_page/`,
[theme-page.md](theme-page.md)); `theme_link` draws the button to it at the top of Settings. Developer mode
is one of the theme file's values, so its switch in Basics asks for that file to be saved
(`prefs.pending_theme_save`).

### 2.6 Restore from recovery phrase

`settings::restore_from_phrase` (settings.rs:480) is the one path that puts an account back on
this device from its 24 words: it checks the words (`net::identity::seed_from_phrase`), sets the
key, reconnects as that person, and asks for a passphrase to lock it here
(`PassphraseMode::SetNew`). Recovery through trusted people (`settings/recovery.rs`) ends in the
same function once the pieces rebuild the phrase.

### 2.7 The website's mirror

`web/pages/settings.html` has 16 sections, shown one at a time (`showSection`, settings-front.js): Basics (Appearance until
2026-12-23, when how the website looks moved to its Theme page, `web/pages/theme.html`),
Notifications, Privacy, Chat, App, Account, Advanced, Shortcuts, Accessibility, Audio & Video,
Security, Storage, AI, Vault, Server Info. Preferences are kept in the browser's
`localStorage` under `humanity_settings` (`settings-app.js` `loadPrefs`, `shared/settings.js`), each only
while it differs from what the website comes with; the Vault encrypts in the
page and syncs through `/api/vault/sync`. Settings > Privacy on the website (`settings-privacy.js`,
BUG-237, 2026-11-03) uses the same words by key as the desktop's.

The two pages do not have the same sections, though they have the same pictures (2.1): the desktop has Graphics, Gameplay, Controls, Music,
Media, Data, Updates and Credits a website has no use for or cannot do, and the website has Vault
and Server Info. CLAUDE.md's dual-UI parity rule asks that each difference be either ported or
written down with its reason; this table is the written list, and a section-by-section reason
for each is not yet written (section 7).

## 3. Data and modding

| File | Where | Format | What a person or modder can change |
|---|---|---|---|
| `config.json` | the person's folder (2.4) | JSON | Every saved setting; edit with the app closed, since the app's next save writes over it |
| `identity.json` | beside config.json | JSON | Never by hand: the encrypted key |
| `keybinds.toml` | beside config.json | TOML | Any key; read again when saved |
| `data/keybinds.toml` | data folder | TOML | The default keys for everyone (a mod); also built into the exe |
| `data/gui/theme.ron` | data folder | RON | Every colour and size token; the theme editor writes it |
| `data/gui/graphics_settings.ron` | data folder | RON | The Graphics section's controls, their words and costs |
| `data/credits.ron` | data folder | RON | The attributions the Credits section lists |
| `data/gui/settings_find.json` | data folder | JSON | Which other words find a setting or a section; the words themselves are in `data/i18n` |

The section list itself (`SECTIONS`) and each section's controls are code.

## 4. Interfaces

- **Reached from** the navigation entry `settings` (`data/gui/navigation.json`), `GuiPage::Settings`,
  any `Place::settings(cat)` (a How-to step, a notice, another page's "set it in Settings" link,
  which sets `state.prefs.settings.scroll_to_section`).
- **Applied by** `src/engine/frame_tail.rs` (the settings_dirty block) and by readers across the app
  (the renderer, the audio, the chat, the net client).
- **Calls other pages' sections**: `pages::privacy`, `pages::safety`, `pages::safety_protected`,
  `pages::files::in_messages`, `pages::send_log::draw_block`, `pages::settings_music`,
  `pages::menu::bar_choices`.

## 5. Rules that must stay true

- **Every saved setting makes the full round trip.** `tests/settings_persistence_lint.rs` scans the
  page's files (`SETTINGS_FILES`) and fails when a bound setting is missing its `AppConfig` field, its
  save leg or its load leg. Scratch state is listed in `INTENTIONALLY_TRANSIENT` (which section is
  open, the scroll request, and the typed recovery phrase, which must never be saved).
- **Every control changes something.** `tests/settings_used_lint.rs` (BUG-235) fails when a bound,
  saved setting is read by nothing but its own control, save and load. `KNOWN_OFFENDERS` is empty
  since its last entry, `dark_mode` (BUG-234), went with its switch on 2026-12-17; it stays empty.
- **Every theme token is editable in-app.** `tests/theme_editor_coverage.rs`
  (`every_theme_color_token_has_editor_row`, `every_theme_size_token_has_editor_row`) fails when a
  token in theme.rs has no row on the Theme page.
- **No settings save can touch the identity** (identity_file.rs; `skip_serializing`).
- **Every ? belongs to a setting with a name** (`settings/one_line_tests.rs`), so a sentence never stands alone under a control and a
  screen reader never says "about this setting" about nothing. Draw the words with `widgets::setting_hint` right after the named
  row, or put them on the card (`widgets::card_titled`).
- **Words by key** (`t("settings.…")`), and a control has a hint (CLAUDE.md, "One word source").
  Many older rows in settings.rs still write English in the code (the section names in `SECTIONS`,
  "Theme colors"), held by the `tests/i18n_lint.rs` budget.

Snapshots: `tests/snapshots/settings_*.png` (`settings_front`, `settings_parts`, `settings_find`, `settings_basics_100/150/200`,
`settings_privacy`, `settings_recovery`, `settings_ai*`, `settings_music`, and others), rendered by
`just snapshot`.

## 6. Limits and known gaps

- **The Credits section was listed and never drawn** from 2026-08-26 to 2026-12-24 (BUG-792): the scroll
  had a second list of its own. It draws `SECTIONS` now, and
  `every_section_listed_is_on_the_page` holds it.
- **Find a setting knows the rows, not every button**: a button or a line of words that is no
  setting row (Look for updates, the recovery phrase) is found by its section's other words.
- **The website's sections differ** from the desktop's (2.7), with no written reason per section.

## 7. The new look (the plan of 2027-01-01; the operator, seeing the drawing: "Build it")

**Built so far, app and website:** steps 1, 2 and 6, and steps 3 and 4 in the app (the website has no graphics). **Still to come:** the
pictures of the rows when no world is open (step 5).

**One line a setting, in every part (2027-01-01, app and website).** Every part now reads the same way: cards with a title, in a card
one line a setting (its name, the control, a ? that opens its words), and what few people need (replace your identity, files on the
computer, map packs, the reserved keys, each group of keys, each AI feature) behind a line that opens, with a few words on what is in
it. A choice out of a few stands side by side, or in a list where it has no room; each choice's words stand behind the ?. No sentence
stands alone: it is a setting's or a card's words, or it says how something stands now. Code: `widgets/setting_more.rs`,
`widgets/fold.rs`, `widgets/mod.rs` (`card_titled`), `pages/settings/levels.rs`; the website: `web/shared/shell.js` (the ?),
`details.hos-fold` in `web/shared/theme.css`, `.view-toggle` in `web/shared/list-views.css`. The test
`settings/one_line_tests.rs` draws every part on a computer and on a phone with everything open, and fails for a ? that belongs to no
setting and for two things with one id. The privacy level is one line too: pressing one sets both switches at once (until then three
cards and a button on the website), and the lit one is always what the switches say now.

**How the measuring works (step 4, 2027-01-01):** "Measure here" really sets each of the three, one after the other, with the
frame limit off, because a choice changes some sixty settings and some (how finely the ground is built, which textures are
loaded) show only once they are done. Each has 4 seconds to be there and is then counted for 2 (`data/gui/setting_previews.ron`).
The person's own settings come back at the end, on Stop, and on leaving the page; a save meanwhile writes their own, so a game
closed in the middle has changed nothing. The cards then show the person's own world each way, and the frames a second. The
numbers last until the program ends; the pictures go with the page. While it runs, the rest of the page is away: the settings
change by themselves then. Code: `src/gui/choice_measure.rs`, `src/engine/choice_measure.rs`, `settings/choice.rs`.

**A picture in each graphics row (step 5, 2027-01-01):** in the world, the opened row of a setting that can be seen (26 of them,
`setting_preview::KEYS`) shows the place you stand in, as it is now and the other way: the least of its levels, off for on, or
what it is in Smooth. Several can be open; the engine draws them one after the other, each a third time to know what the place
does by itself (docs/design/ui-system.md, "Lively controls"). The everyday five have theirs beside them.
With "Always" the rows have no pictures: that is for reading. **The four bars** after the ? say what the setting takes now
(under 0.05 ms none; from 0.05, 0.5, 1.5 and 4 ms one to four; or the card's memory). Only what the engine measures of that
setting alone counts: one that shares its pass with others has no bars, for they would say of one what belongs to ten. Code:
`src/gui/pages/settings/row_picture.rs`, `src/gui/widgets/setting_more.rs`, `src/engine/setting_preview.rs`.

The operator: "It's a wall of text. It is very overwhelming, especially the graphics section. For some stuff is there
any way to show a live preview [...]? Also, we can use a larger variety of widgets [...] We like simple and clean but,
not bland."

**Settings opens on nine pictures** instead of 16 sections in one scroll. Each says in one line how it stands now,
and its picture is made of the setting itself (the volume, your colours, your last notification):

| Picture | Sections of today inside it |
|---|---|
| Graphics | Graphics |
| Sound | Audio, Music, Media |
| Look and language | Basics, and the door to the Theme page |
| Controls | Controls |
| The game | Gameplay |
| Notifications | Notifications |
| Privacy and safety | Privacy, Safety |
| Account | Account (its Wallet section went with the crypto wallet) |
| This computer | Data, Updates, AI, Credits |

The website has the same page without Graphics and The game, with Chat in their place; Accessibility goes to Look and
language, Security and Vault to Account (Security stood under Privacy and safety until 2027-01-02; the app has it in Account, and there one looks for the 24 words), and "This browser" holds Storage, App, AI, Advanced and
Server Info. Which section stands under which picture is data (`data/gui/settings_groups.json`). Links and How-to steps that open
a section (`Place::settings`) still land on it, and "Find a setting" still finds every row, also those not showing.

**Graphics** has one choice at the top: Smooth, Balanced (what the app comes with), Beautiful ("Everything at its
best", which stays chosen) and My own, which lights up by itself when one setting is changed. Under each stand the frames a
second it gives on this computer. They are measured, a few seconds each, when somebody presses "Measure here" in
the world; until then it says "not measured yet", never a guess. Below are the six settings people ask for (brightness, shadows,
plants, water, how far you see, smooth edges) beside a picture with a line to drag: as it is now on the left, the other
choice on the right. "All graphics settings" holds every one, in ten groups; the test presets Ultra and
Extreme move there.

**One line a setting:** its name, the control that fits it, and four small bars for what it costs here. A press on the row
opens what it changes, its cost in frames, memory and download, and its picture. So the rule that every
graphics setting says what it changes and costs stays, without a paragraph under each row.

**To see or hear at once:** graphics (the real world drawn twice, or pictures taken in the game when no world is open), size of
everything and language (a sample line), sounds (press to hear, a level that moves), notifications (a real one appears),
mouse speed (a field to try it in), what the screen shows while you play (a small screen). Colours are on the Theme page.

**What the screen shows while you play (built 2027-01-01, app; the website has no game):** Gameplay shows the survival bars as three
small screens to choose from (always, when low, off), each drawn by the game's own bars at their true size, for somebody who is
thirsty and otherwise well. Code: `src/gui/pages/settings/play_screen.rs`.

**Nothing was lost (checked 2027-01-01 against main):** every field a control of Settings wrote before, it still writes; every
control of the website's page is still there but its Save button, since it saves by itself.

**Who builds what:** the controls and the graphics preview are new widgets by Effects and street art
(`src/gui/widgets/`: picture cards, before and after, slider with marks, dial, swatches, sound level); the pages are Menus
and settings.

**In steps, each on the app and the website together:** 1. the nine pictures, the groups, Find and the links; 2. rows of one
line that open; 3. Graphics with its choice, its six and its ten groups; 4. the measuring; 5. the live pictures;
6. sound, size, notifications, mouse.

**What must hold:** nothing that can be set today is lost (a test compares the rows before and after); every control works with the
keyboard, says its name and value to a screen reader, and fits a phone and 200 percent size; with Reduce motion on nothing
moves, and nothing ever flashes.

Older suggestion, now part of step 1: a reason for each difference between the desktop's sections and the website's.

## 8. Where to look

- `src/gui/pages/settings.rs`: the page, `SECTIONS`, the scroll of a part, most sections, the
  theme editor, `restore_from_phrase`.
- `src/gui/pages/settings/`: sections in their own files (account pieces, graphics, notifications,
  audio packs, data and storage, updates, credits).
- `src/gui/pages/settings/front.rs`, `groups.rs`, `data/gui/settings_groups.json`: the pictures and what is under each.
- `src/gui/pages/settings/choice.rs`, `everyday.rs`, `levels.rs`: Graphics' choice, its everyday settings, a row of levels.
- `src/gui/pages/settings/sound.rs`, `sound_levels.rs`, `notifications.rs`; `crates/humanity-core/src/audio/output_meter.rs`: Sound and
  Notifications, and how loud the app is right now (docs/design/loudness.md, section 4).
- `src/gui/widgets/setting_more.rs`, `fold.rs`: the ? of a row, and a group of settings that opens.
- `src/gui/pages/settings/find.rs`, `src/gui/widgets/named_rows.rs`: Find a setting.
- `src/gui/settings_state.rs`: `SettingsState`, `SettingsCategory`.
- `src/config.rs`: `AppConfig`, `config_path`, `from_gui_state`, `apply_to_gui_state`, `save_soon`.
- `src/config/identity_file.rs`, `keybinds_file.rs`: the identity and the keys, in their own files.
- `src/engine/frame_tail.rs`: where a changed setting is applied and saved.
- `src/gui/theme.rs`: the tokens and `Theme::save`.
- `tests/settings_persistence_lint.rs`, `tests/settings_used_lint.rs`,
  `tests/theme_editor_coverage.rs`: the three rules.
- `web/pages/settings.html`, `web/pages/settings-front.js`, `settings-find.js`, `settings-app.js`, `settings-privacy.js`: the
  website's page.

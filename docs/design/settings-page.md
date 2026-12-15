# The Settings page: every personal choice, in one scrolling page, saved and reloaded

**Status (2026-12-11):** built on both apps. The desktop page has 18 sections in its sidebar
(`SECTIONS`, src/gui/pages/settings.rs:186-205); the website's has 16, named differently (section
2.7). Built pieces carry their own dates in the code (Graphics with its costs 2026-11-10,
Notifications 2026-10-30, AI 2026-11-09, Credits 2026-08-26, Updates moved here 2026-11-27, the
narrow-screen picker 2026-11-27, Synced folders 2026-12-10). Known gaps: the Credits section is in
the sidebar but not drawn (section 6), Dark Mode does nothing (BUG-234, open).
**Code:** `src/gui/pages/settings.rs` and `src/gui/pages/settings/` (27 files), the sections in
other files (`settings_controls.rs`, `settings_gameplay.rs`, `settings_garden.rs`,
`settings_music.rs`, `settings_time.rs`, `privacy.rs`, `safety.rs`, `files/in_messages.rs`),
`src/gui/settings_state.rs`, `src/config.rs` and `src/config/`; the website's
`web/pages/settings.html`, `settings-app.js`, `settings-privacy.js`, `settings-icons.js`.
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

### 2.1 The layout

`settings::draw` (src/gui/pages/settings.rs:241) draws two panels:

- **The sidebar**, a table of contents: one button per entry of `SECTIONS`, each in its section's
  colour (`section_accent`, settings.rs:570, from theme tokens), the current one with the same
  animated border as the main menu. A press calls `state.go_to(Place::settings(cat), How::Beside)`,
  so choosing a section is a step of Back and Forward (`src/gui/history.rs`); scrolling to one is
  not.
- **The content**, one long scroll holding the sections one after another, each in a faint band of
  its colour with its title. `jump_to_section` holds the chosen section at the top for 30 frames
  while the page settles (BUG-450, fixed 2026-12-01), letting go at the person's first touch or
  wheel. The section whose heading has passed the top becomes `state.prefs.settings.category`, which
  lights its sidebar entry.

On a window narrower than `widgets::window_fit::SMALL` (a phone held upright) the sidebar becomes a
drop-down across the top (`draw_sections_narrow`, 2026-11-27), so each section gets the whole
width. The scroll keeps going after a finger's flick unless Reduce motion is on
(`widgets/fling.rs`).

### 2.2 The sections

`SECTIONS` (settings.rs:186) is the sidebar's list and also what a How-to's step may open, by
the name in lower case (`pages/how_to.rs`). The scroll draws each section with the function below.

| Section | Drawn by | What it holds |
|---|---|---|
| Account | `draw_account_content` (settings.rs:683) | Your data, Identity (the key, the recovery phrase behind its gate, Restore from recovery phrase), Security (passphrase, how it unlocks), donation addresses; `settings/recovery.rs` (Recovery through trusted people), `own_fingerprint.rs`, `start_at_sign_in.rs` |
| Appearance | `draw_appearance_content` (1487) | Basics (Dark Mode, Font Size, how hints are shown, language, the menu bar choices, timestamps), the theme editor (every colour token) |
| Animations | `draw_animations_content` (2022) | The animated border's style (RGB cycle, solid, pulse, off) and speeds |
| Widgets | `draw_widgets_content` (2302) | Every sizing token of the theme (radii, padding, slider sizes) |
| Notifications | `settings/notifications.rs` | This device's choices, synced switches, quiet hours, the muted list |
| Wallet | `draw_wallet_content` (2840) | The Solana address derived from the key |
| Audio | `draw_audio_content` (2931) | Volumes, voice, videos; `settings/sound_levels.rs` (each shipped sound's level), `settings/instruments.rs` (instrument packs) |
| Music | `settings_music::draw` | The Music page's choices |
| Graphics | `settings/graphics.rs` | Every graphics control with what you will see and what it costs on this computer ([graphics-settings.md](graphics-settings.md)), with `furniture.rs`, `garments.rs`, `mirrors.rs` |
| Gameplay | `draw_gameplay_content` (3265) | Survival tuning and which home design loads (born from "disable the wolves... extend the dehydration time") |
| Controls | `draw_controls_content` (3444) | The key bindings, the key file and the reserved keys (`settings_controls.rs`) |
| Privacy | `draw_privacy_content` (3498), mostly `pages/privacy.rs` | Privacy levels, presence, Files in messages (`files/in_messages.rs`), Calls and voice rooms (`settings/calls.rs`) |
| Safety | `pages/safety.rs` `draw_safety_content` | Warnings on messages, the protected setup |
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

Appearance holds "Theme colors": a swatch for every colour token of `src/gui/theme.rs`, edited
live (every page changes at once), and Save writes `data/gui/theme.ron` (`Theme::save`,
theme.rs:721: the working folder's `data/gui/theme.ron` first, else the one beside the exe). Widgets
does the same for the sizing tokens. Because `data/gui/theme.ron` is the one theme source
(CLAUDE.md, "One theme source"), the website's `theme.css` is regenerated from it by
`node scripts/gen-theme-css.js`, never edited by hand.

### 2.6 Restore from recovery phrase

`settings::restore_from_phrase` (settings.rs:480) is the one path that puts an account back on
this device from its 24 words: it checks the words (`net::identity::seed_from_phrase`), sets the
key, reconnects as that person, and asks for a passphrase to lock it here
(`PassphraseMode::SetNew`). Recovery through trusted people (`settings/recovery.rs`) ends in the
same function once the pieces rebuild the phrase.

### 2.7 The website's mirror

`web/pages/settings.html` has 16 sections, shown one at a time (`showSection`): Appearance,
Notifications, Privacy, Chat, App, Account, Advanced, Shortcuts, Accessibility, Audio & Video,
Security, Storage, AI, Wallet, Vault, Server Info. Preferences are kept in the browser's
`localStorage` under `humanity_settings` (`settings-app.js` `loadPrefs`); the Vault encrypts in the
page and syncs through `/api/vault/sync`. Settings > Privacy on the website (`settings-privacy.js`,
BUG-237, 2026-11-03) uses the same words by key as the desktop's.

The two pages do not have the same sections: the desktop has Graphics, Gameplay, Controls, Music,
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
  saved setting is read by nothing but its own control, save and load. `KNOWN_OFFENDERS` holds one
  entry, `dark_mode` (BUG-234), and is meant to shrink.
- **Every theme token is editable in-app.** `tests/theme_editor_coverage.rs`
  (`every_theme_color_token_has_editor_row`, `every_theme_size_token_has_editor_row`) fails when a
  token in theme.rs has no row in settings.rs.
- **No settings save can touch the identity** (identity_file.rs; `skip_serializing`).
- **Words by key** (`t("settings.…")`), and a control has a hint (CLAUDE.md, "One word source").
  Many older rows in settings.rs still write English in the code (the section names in `SECTIONS`,
  "Theme colors"), held by the `tests/i18n_lint.rs` budget.

Snapshots: `tests/snapshots/settings_*.png` (`settings_full`, `settings_appearance_100/150/200`,
`settings_privacy`, `settings_recovery`, `settings_ai*`, `settings_music`, and others), rendered by
`just snapshot`.

## 6. Limits and known gaps

- **The Credits section is never drawn in the scroll** (found while writing this, by reading the
  code, not by running it). `SECTIONS` lists Credits, so the sidebar shows it, and the `match`
  handles it, but the scroll's own list `categories_order` (settings.rs:323-341) has 17 entries
  and stops at Updates. A press on Credits finds no heading to jump to. Credits was added to the
  sidebar and the match on 2026-08-26 (commit 9e382ffe7) without being added to that list. Its
  content is still rendered by the snapshot rig (`ui_snapshots.rs` calls `draw_credits_content`).
  Suggestion: one list, so the sidebar and the scroll cannot disagree.
- **Dark Mode changes nothing** (BUG-234, open): the theme has one palette.
- **The header comment of settings.rs** lists 10 categories; there are 18.
- **The website's sections differ** from the desktop's (2.7), with no written reason per section.

## 7. What is next

Written plans: BUG-234's decision (a light palette in `theme.ron`, or the toggle out). No other
written plan names the Settings page as a whole; its sections follow their systems' own design docs
(graphics-settings.md, notifications.md, embeddable-ai.md, synced-folders.md).

Suggestions (not written plans): build the scroll from `SECTIONS` so Credits and any future section
appear in both; write the desktop-to-website section map with a reason for each difference.

## 8. Where to look

- `src/gui/pages/settings.rs`: the page, `SECTIONS`, the sidebar, the scroll, most sections, the
  theme editor, `restore_from_phrase`.
- `src/gui/pages/settings/`: sections in their own files (account pieces, graphics, notifications,
  audio packs, data and storage, updates, credits).
- `src/gui/settings_state.rs`: `SettingsState`, `SettingsCategory`.
- `src/config.rs`: `AppConfig`, `config_path`, `from_gui_state`, `apply_to_gui_state`, `save_soon`.
- `src/config/identity_file.rs`, `keybinds_file.rs`: the identity and the keys, in their own files.
- `src/engine/frame_tail.rs`: where a changed setting is applied and saved.
- `src/gui/theme.rs`: the tokens and `Theme::save`.
- `tests/settings_persistence_lint.rs`, `tests/settings_used_lint.rs`,
  `tests/theme_editor_coverage.rs`: the three rules.
- `web/pages/settings.html`, `web/pages/settings-app.js`, `settings-privacy.js`: the website's page.

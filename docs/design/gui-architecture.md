# The GUI frame and page model: how the desktop app's pages are held, chosen and drawn

**Status (2026-12-11):** built. The one dispatch table since in-world screens rung 1
(`src/gui/dispatch.rs`), the top menu as data since navigation rung 1 (2026-11-03), the one layer
order and Back and Forward since rungs 3 and 4 (2026-11-04), the Menu page since 2026-11-30. The
frame's GUI pass moved out of `src/lib.rs` into `src/engine/frame_ui_run.rs` in the file-size split
(2026-11-14). Planned work is in [navigation.md](navigation.md) (rungs 5 to 7) and
[navigation-redesign.md](navigation-redesign.md) (rungs 4 to 7).
**Code:** `src/gui/mod.rs` (`GuiState`, `GuiPage`), `src/gui/dispatch.rs`, `src/gui/history.rs`,
`src/gui/layers.rs`, `src/gui/navigation.rs`, `src/gui/loaders.rs`, `src/gui/state_types.rs` and
`src/gui/state_types/`, `src/gui/pages/`, `src/gui/widgets/`, `src/engine/frame_ui_run.rs`,
`src/engine/engine_boot.rs`. **Data:** `data/gui/navigation.json`, `data/gui/theme.ron`,
`data/i18n/en.json`, `data/help/topics.json`, plus every file a loader reads (section 3).
**Related:** [ui-system.md](ui-system.md) (widgets, tokens, words, hints, layers as rules),
[navigation.md](navigation.md) (the double menu, layers, history as design),
[words-i18n.md](words-i18n.md), [web-shell.md](web-shell.md) (the website's side),
[in-world-screens.md](in-world-screens.md) (pages on wall screens),
[the crate card](../crates/humanity-gui.md), [PAGES.md](../PAGES.md) (the page registry).

## 1. What it is for

The desktop app is one egui program (egui is the immediate-mode GUI library: every frame the code
describes the whole screen again, and egui keeps only small bits of memory such as scroll
positions). This document explains the skeleton every page hangs on: where the state lives, how
the app decides which page is on screen, how a page gets drawn, what is drawn over what, and how a
new page is added. It is the map a newcomer needs before opening the 245 KB `src/gui/mod.rs`.

## 2. How it works

### 2.1 One state struct: `GuiState`

`GuiState` (`src/gui/mod.rs`) holds everything every page reads or writes, in 18 areas, each a
struct of its own in `src/gui/areas/` and each the base service's, the game's or shared
(base-service.md, prep B, which has the table): the page on screen and the history
(`state.shell.active_page`, `state.shell.history`), the chat's servers and messages (`state.chat`),
the inventory mirror (`state.world`), the Settings values (`state.prefs.settings`, a `SettingsState`
in `src/gui/settings_state.rs`), each page's own sub-state (for example `state.tools.music_page`,
`state.chat.orgs_page`, `state.world_dev.planet_tuner`), and the data the loaders read at start. A
new field goes in the area its page belongs to. Its `Default` starts on `GuiPage::Title`.
**Checked against the code 2026-12-15** (prep B's carve). The engine owns one `GuiState` inside
`EngineState` and hands `&mut` to every draw call; nothing else holds GUI state between frames
except egui's own memory.

The value types a page shows (a chat message, a task, a listing, a crop) are not in `GuiState`'s
file: they are in `src/gui/state_types.rs` and the folder `src/gui/state_types/` (`admin_console`,
`app_voice`, `garden`, `maps`), glob re-exported so code keeps writing `crate::gui::ChatMessage`.
`GuiPage` stays in `mod.rs` on purpose: `tests/page_registry_lint.rs` reads the enum out of that
file by hand (the reason is written at the top of `state_types.rs`).

### 2.2 One enum of pages: `GuiPage`

`GuiPage` (`src/gui/mod.rs:347`) names every full-screen place: `None` (the 3D world with its HUD),
`Title` (the title screen), and 38 tool pages (Settings, Chat, Files, Apps, Menu and the rest).
[PAGES.md](../PAGES.md) counts them in its native heading ("39 `GuiPage` variants ... plus the
`None`"), and `tests/page_registry_lint.rs` fails when that count or any variant's mention is
missing. The enum's comments record each removed or renamed variant and why (Cosmos merged into
Maps in v0.1145, Trade into Market on 2026-11-27, Real renamed Profile the same day).

Two id tables sit beside it, deliberately separate:

- `dispatch::page_id` / `page_from_id` (`src/gui/dispatch.rs:106` and `:156`): one short
  lower-case word per page (`files`, `server_settings`, `how_to`). These are the ids
  `data/gui/navigation.json`, a wall screen's `ScreenDef.page` in `data/machines/home.ron` and the
  dev IPC use. An unknown id is `None`, an error the caller reports, never a silent fallback.
- `page_to_config_str` / `config_str_to_page` (`src/gui/mod.rs:499`): only the seven pages the
  boot-page setting offers (`BOOT_PAGE_OPTIONS`); an unknown string falls back to Humanity.

### 2.3 One dispatch table

`dispatch::draw_tool_page(ctx, page, theme, state)` (`src/gui/dispatch.rs:37`) is the one place a
page's draw function is called. Every page has the shape `pages::<name>::draw(ctx, theme, state)`.
The `match` has no wildcard arm, so a new `GuiPage` variant that is not given an arm is a compile
error. It returns `false` for the two engine-bound pages (`None`, `Title`), whose drawing needs the
camera and the world, and `true` for every tool page. Before the match it sets the person's hint
mode for the frame (`widgets::hint::set_mode`) and draws the server strip on the pages
`pages::server_strip::shown_on` names; after it, `widgets::hint::panel_edges`.

The same function draws a page onto an in-world screen (`src/gui/screen_surface.rs`, which runs it
under a second `egui::Context` of its own against the same `GuiState`), so a wall screen can show
exactly what the main window can. Test code drives pages through it too (the a11y tests, the chat's
phone layout tests, the Menu's tests).

### 2.4 The frame, step by step

Each frame the engine calls `engine::frame_ui_run::run` (`src/engine/frame_ui_run.rs:8`). In order:

1. The debug log is drained into `GuiState.shell.debug_log` (capped at 500 lines); the Garden data is
   built only on a frame that draws Inventory; the home view only for Your home or Play.
2. Before the pass: the Font Size setting is applied as egui's zoom (`gui::font_size::before_frame`,
   which also handles Ctrl and + / - / 0), the visible area is set (on a phone, the window less
   the system bars and keyboard: `gui::visible_area`), and a phone keyboard's text is fed in
   (`gui::text_input`).
3. Inside `egui_ctx.run_pass`:
   - dropped files are taken (`gui::drop_files::begin_frame`), Back and Forward are read
     (`gui::history::frame`: the mouse's side buttons and Alt+arrows), and the emoji pictures warm
     a few at a time;
   - the top menu (`pages::escape_menu::draw_nav_bar`) on every page except `None`, `Title` and a
     phone's Chat while its keyboard fills a short screen;
   - the bottom strip (`gui::bottom_strip::draw`: the unfinished-software warning and the chat
     footer), drawn before the page so the page's own bottom panels stack above it;
   - the page: `pages::title::draw` for `Title`, nothing for `None`, otherwise
     `dispatch::draw_tool_page`;
   - then everything that floats over any page: the help modal, the image viewer, the chat's
     model and video windows and video dock, the Files item and upload windows, the HUD and its
     overlays (only on `None`), the call cards, the first-connect privacy prompt, the vendor
     window, the death screen, the construction editor, the in-world chat panel, the passphrase
     window, links arriving from outside the app (`crate::links::pump`), the scanner, the
     crosshair, the help toggle and keys panel, the F2/F3/F4 diagnostics, the F11 weather and F10
     cloud panels, the map credit, toasts (`widgets::draw_toasts`), the first-minutes tour, the
     sign-in puzzle card and the F12 debug console;
   - last, `gui::layers::arrange(ctx)` puts every floating layer in the one order (2.6), and
     `GuiState.shell.decision_open` records whether a popup asking for a decision is up.
4. After the pass, a quit asked for during it (`quit_requested`) saves and exits, outside the
   closure because the save needs the whole state.

A new piece of frame-wide GUI goes into this file in its place in that order, never back into
`src/lib.rs` (CLAUDE.md, Architecture).

### 2.5 Navigation and history

**The top menu is data.** `data/gui/navigation.json` holds the categories (Humanity, Play, Chat,
the own-life category labelled Life, Stuff, Apps, Library, Dev, Settings), each with its own page
and its `items`, plus `outside` (pages reachable but not in a row, each with its reason),
`timings`, `breadcrumb`, `menu` and `today_row`. `src/gui/navigation.rs` reads it once when the
menu is first drawn and again when the file is saved (`navigation::reload`, called from
`src/engine/hot_reload_gates.rs:77`). A file it cannot read is refused whole, naming the entry; at
start the copy built into the exe is used instead, and on a live save the menu keeps what it had.
The desktop's two rows (`pages/escape_menu.rs`) and the Menu page (`pages/menu/`) both draw from
`navigation::menu()`; the website's menu is generated from the same file
([web-shell.md](web-shell.md), 2.3).

**Every page change goes through the history.** `GuiState::go(page, How)` and
`GuiState::go_to(Place, How)` in `src/gui/history.rs` are the only writers of `active_page` (with
`enter_world`, `leave_world` and `show_title`); `tests/page_change_lint.rs` refuses an assignment
anywhere else. `How::Beside` is a menu click or a link, `How::From` a page opened from inside
another (Escape backs out of it to that page), `How::Replace` a place the app opens by itself. A
step (`Place { page, at }`) may carry where on the page it is: `At::Settings`, `At::Section` (a Dev
or Profile part), `At::Chat` (a channel; in memory only, never saved), `At::Files`,
`At::Library`, `At::HowTo`, `At::Maps`. At most `MAX_STEPS` (100) steps are kept, in memory only.
A step made inside a page (a channel clicked) is noticed by `GuiState::note_place` once a frame
rather than told. The world and the title screen are never steps. Escape's order is in
`GuiState::escape` (the nearest open thing closes first, then a page opened From another, then
into the world). The design and its reasons: [navigation.md](navigation.md), section 10.

### 2.6 Layers and popups

`src/gui/layers.rs` holds the one order for the whole app, nearest the viewer first: tooltips (1),
urgent cards such as an incoming call (2), a full-screen popup's controls, window and shade (3 to
5), the primary row's drop-downs (9), the primary menu (10), the secondary row's More and row (19,
20), the warning (21), the footer chat (30), the page's floating windows (40) and the page (41 and
up). Every floating surface is built through `layers::area`, `layers::window` or
`layers::painter`; a full-screen popup through `widgets::dialog` or `layers::shade` plus
`layers::seat`, saying how it may close (`Close::Any`, `Close::Keys`, `Close::Decide`). Back and
Escape close the nearest popup through one path (`history::close_popup`,
`layers::close_nearest`). `tests/layer_lint.rs` refuses `egui::Area::new`, `egui::Window::new` or
an `egui::Order` outside layers.rs, and anything clickable on the tooltip layer. The rule as
written for widget authors: [ui-system.md](ui-system.md), "The layer rule".

### 2.7 Start-up: theme, fonts, words, loaders

`src/engine/engine_boot.rs` builds the GUI before the first frame: it loads the theme
(`gui::theme::load_theme`, line 86) and applies it to egui (line 87), installs the font chains
(`gui::install_fonts`), loads the glossary (`gui::glossary::install`), makes `GuiState::default()`,
reads the key bindings (`config::keybinds_file::load_at_boot`), and then fills `GuiState` from the
loaders (lines 111 to 176): the external catalog, the help registry, the keymaps, the library and
curriculum, recipes, market categories, studio presets, donation lists, QA tasks, the websites
database and more. Then the saved `config.json` is applied over the defaults.

**The loaders** (`src/gui/loaders.rs`) each take the data folder, parse one file, and return an
empty or default value on any failure, "because a missing data file must never stop the app
booting" (the file's own header). Several of them read files the website reads too, which is what
`tests/page_parity_lint.rs` checks. Some pages load lazily instead: the Tasks page reads
`data/tasks/default_projects.json` on first use.

### 2.8 How a theme token reaches a widget

`data/gui/theme.ron` deserialises into `gui::theme::Theme` (`src/gui/theme.rs:10`): colours as
float tuples, sizes, spacings, radii, font sizes. `load_theme` (`theme.rs:954`) reads
`data/gui/theme.ron` from the working folder, then beside the exe, and falls back to the built-in
`default_theme()` with a log line. `Theme::apply_to_egui` (`theme.rs:839`) sets egui's own visuals
(panel fill, strong text colour, widget strokes) from it. Every draw function then receives
`&Theme` and reads a token through an accessor (`theme.accent()`, `theme.text_muted()`) or a field
(`theme.spacing_sm`, `theme.font_size_small`). `draw_tool_page` takes `&mut Theme` only because
Settings > Appearance edits the live theme in place and saves it back to `theme.ron`. The watcher
does not reload `theme.ron` (it is not a gate in `hot_reload_gates.rs`): an edit made in Notepad
shows at the next start. The website reads the same file through `web/shared/theme.css`, written
by `node scripts/gen-theme-css.js`.

### 2.9 How a word reaches a widget

A page never writes the words a person reads. It asks for a key: `use humanity_core::i18n::t;`
then `ui.label(t("calculator.title"))`, `tf` for `{{name}}` placeholders, `tn` for counts,
`t_marked` when the words keep their `[[term]]` glossary marks for `widgets::glossary_words`. A
control's hint is a key too: `.hint("notes.new_hint")` on a `Response` (`src/gui/widgets/hint.rs`).
The words come from `data/i18n/en.json`, loaded once. The whole system: [words-i18n.md](words-i18n.md).

## 3. Data and modding

| File | Format | Read by | Reload |
|---|---|---|---|
| `data/gui/navigation.json` | JSON; its `_comment` explains every field | `gui/navigation.rs`; `scripts/gen-navigation.js` for the website | live on save (desktop); the website needs `node scripts/gen-navigation.js` |
| `data/gui/theme.ron` | RON, one field per token | `gui/theme.rs` | next start; Settings > Appearance edits live |
| `data/i18n/<code>.json` | nested JSON, keys `<page>.<thing>` | `humanity_core::i18n` | next start |
| `data/help/topics.json` | JSON: `topics`, `pages` (web route to topic ids), `native_pages` (GuiPage name to route) | `widgets/help_modal.rs`, `web/shared/shell.js` | next start |
| `data/keybinds.toml` and the person's own key file | TOML | `config/keybinds_file.rs` | live on save |
| the loaders' files (`data/external/catalog.json`, `data/library/`, `data/recipes.csv`, `data/web/sites.json`, ...) | various | `gui/loaders.rs` and page modules | next start, unless the page reads lazily |

What a modder can change safely without rebuilding: the order, words, icons and colours of the
menu (navigation.json, checked whole when read, so a mistake is refused rather than half-applied),
every token in theme.ron, every word in en.json, the help topics and which page shows them. A
page itself (what it draws, what a click does) is Rust.

## 4. Interfaces

- **Into the GUI:** the engine calls `frame_ui_run::run` each frame and writes mirrors into
  `GuiState` (the crew's name labels, the compass, the Garden data). The crate card lists the items
  the engine references most: `gui::GuiState` (66 references), `gui::GuiPage` (20),
  `gui::ToastKind`, `gui::theme::Theme`.
- **Out of the GUI:** pages leave requests in `GuiState` fields for the engine to act on next
  frame (for example `pending_cheat_spawn`, `quit_requested`, `time_hour_request`). The active relay
  connection (park, unpark, Disconnect) is `gui/connections.rs`.
- **Dev IPC:** reports and sets the page by its `dispatch::page_id`.
- **Settings keys:** the boot page (`page_to_config_str`), the hint mode (`settings.hint_display`),
  the menu's preview (`settings.nav_preview`), the Font Size, the language.

## 5. Rules that must stay true

- Every page is drawn through `dispatch::draw_tool_page`; the match has no wildcard.
  Tests: `every_page_has_a_unique_id_that_round_trips` and
  `dispatch_table_covers_every_page_except_the_engine_bound_ones` (`src/gui/dispatch.rs`), the
  second drawing every page twice on a default `GuiState` with no GPU.
- `active_page` is written only in `src/gui/history.rs`: `tests/page_change_lint.rs`.
- Every floating surface takes its layer from `src/gui/layers.rs`: `tests/layer_lint.rs`.
- Every `GuiPage` variant and every website page is in [PAGES.md](../PAGES.md), with the counts in
  its headings right: `tests/page_registry_lint.rs`, which also holds every website address in
  navigation.json to exactly one place. The desktop half of the menu file's rules is
  `src/gui/navigation_tests.rs`.
- Both sides of a paired page read the same data file: `tests/page_parity_lint.rs`.
- No colour literal under `src/gui/`: `tests/theme_token_lint.rs`; every token editable in
  Settings: `tests/theme_editor_coverage.rs`.
- No words written into UI calls beyond each file's budget, and no key the code asks for missing
  from en.json: `tests/i18n_lint.rs`.
- `gui/mod.rs` stays under its line budget (4,800 lines; `tests/file_size_ratchet.rs`).

## 6. Limits and known gaps

- `GuiState` is one very large struct (the `Default` alone runs about a thousand lines), and
  `gui/mod.rs` is within 14 lines of its budget. A page's sub-state is moved into its own type
  as pages are touched (`music_page`, `orgs_page`, `state_types/maps.rs`), not all at once.
- The theme and the words are read once; only the menu, the key bindings and a few other files
  reload live.
- `help_button` (the "?" beside a control) is called only by the Studio page
  (`pages/studio.rs`, four places); other pages' help shows through the keys panel and the Menu
  page's Help chapter, which read the `pages` map in `data/help/topics.json`.
- The world's own pages (`None`, `Title`) cannot be shown on a wall screen, by design.

## 7. What is next

Written plans: [navigation.md](navigation.md) rungs 5 to 7 (the website's history, a widget
layout, new pages such as Roadmap, People and Servers) and [navigation-redesign.md](navigation-redesign.md)
rungs 4 to 7 (the Notifications page, deep links into a chat message). The crate split's rung 4
cuts the GUI into its own crate ([crate-split.md](crate-split.md); the crate card's Open work).

### Adding a page, step by step

1. Check it does not exist: grep [FEATURES.md](../FEATURES.md) and [PAGES.md](../PAGES.md), and
   prefer a section of an existing page (ui-system.md, "Every page must earn its existence").
2. Write `src/gui/pages/<name>.rs` with `pub fn draw(ctx: &egui::Context, theme: &Theme, state:
   &mut GuiState)` and declare it in `src/gui/pages/mod.rs`.
3. Add the variant to `GuiPage` in `src/gui/mod.rs`, with a comment saying what it is.
4. In `src/gui/dispatch.rs`: its arm in `draw_tool_page`, its id in `page_id`, and its entry in
   `ALL_PAGES` (the compiler forces the first two; the round-trip test catches the third).
5. Put its state in `GuiState` (or better, one sub-state type of its own) and its default in
   `Default`.
6. Put it in the menu: an item in its category in `data/gui/navigation.json` with its `page` id,
   `label` and `hint` keys (added with `node scripts/i18n-add.js`), `icon` (a name in
   `web/shared/icons.js`, drawn natively by `widgets/icons.rs` `named`) and `web` address, then run
   `node scripts/gen-navigation.js` so the website's menu matches.
7. If the page has places of its own that Back should walk, add them to `history::At`.
8. Help: write its topic in `data/help/topics.json` and add its route to the `pages` map (or a
   `native_pages` alias when its variant name is not its web route); `scripts/tests/help-topics.test.js`
   fails while a page in the menu has none (2026-12-16). Then `node scripts/gen-every-page.js` and
   `node scripts/build-library.js` add it to the user's page list.
9. Register it in [PAGES.md](../PAGES.md) (its row, the heading's count and the Count note), add
   a snapshot test in `src/gui/ui_snapshots.rs`, and build the website's page
   ([web-shell.md](web-shell.md), 2.7).

## 8. Where to look

- `src/gui/mod.rs`: `GuiPage` (line 347), `GuiState` (line 532), its `Default` (line 3263).
- `src/gui/dispatch.rs`: `draw_tool_page`, `page_id`, `ALL_PAGES`, and the two dispatch tests.
- `src/engine/frame_ui_run.rs`: the frame's GUI pass, in draw order.
- `src/engine/engine_boot.rs`: theme, fonts, glossary, `GuiState::default()` and the loaders.
- `src/gui/history.rs` (`history_tests.rs`): `go`, `go_to`, Back, Forward, Escape.
- `src/gui/layers.rs` (`layers_tests.rs`): the layer order and the one close path.
- `src/gui/navigation.rs` (`navigation_tests.rs`): the menu file's reader and its rules.
- `src/gui/pages/escape_menu.rs`: the two top rows; `src/gui/pages/menu/`: the Menu page.
- `src/gui/loaders.rs`: every data file the GUI reads at start.
- `src/gui/theme.rs`: `Theme`, `load_theme`, `apply_to_egui`.
- `src/gui/widgets/`: the shared widgets ([ui-system.md](ui-system.md), "Component registry").
- `src/gui/screen_surface.rs`: a page on an in-world screen.
- `src/gui/ui_snapshots.rs` and `src/gui/headless.rs`: snapshots (`render_page_png`, NEEDS A GPU:
  `just snapshot <name>`, `just snapshots`, `just snapshot-check`) and the headless interaction
  tests (synthetic clicks, no GPU, run with the lib tests: `just test-lib`).
- Lints: `tests/page_registry_lint.rs`, `page_change_lint.rs`, `layer_lint.rs`,
  `page_parity_lint.rs`, `theme_token_lint.rs`, `theme_editor_coverage.rs`, `i18n_lint.rs`,
  `snapshot_recipe_lint.rs` (all in `just lints`).

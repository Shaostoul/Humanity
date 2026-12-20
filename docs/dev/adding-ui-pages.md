# Adding UI Pages and Widgets

**Checked against the code 2026-12-11:** page dispatch lives in `src/gui/dispatch.rs`, not
`src/lib.rs` (`GuiPage::Cosmos` was deleted in v0.1145); the lint table now lists the checks a page
meets today instead of "six"; added the word and hint rule; `app/web/` is a generated bundle nobody
serves; `just new-page` is not to be used; Settings is `settings.rs` plus a `settings/` folder.
**2026-12-20:** the Web mirror section names the shared widget classes and `.hos-page`.

Native egui first, the website mirrors it. The canonical design rules live in
[docs/design/ui-system.md](../design/ui-system.md); read it before touching any widget, page or
visual code. How the desktop app holds, chooses and draws its pages is
[docs/design/gui-architecture.md](../design/gui-architecture.md); how a website page loads and
shares one frame is [docs/design/web-shell.md](../design/web-shell.md). This doc is the mechanical
how-to: the steps in order, and the checks that will catch you.

## The order of operations

1. **Check [docs/PAGES.md](../PAGES.md) and [docs/FEATURES.md](../FEATURES.md) first** (grep
   FEATURES.md, it is huge). If the page or feature exists, enhance it. The operator's rule since
   2026-12-10 is no duplicate pages: a new feature folds into the page that already does that job,
   and several past "new pages" were deleted as duplicates.
2. **Design it so egui can draw it.** Web-only capabilities (CSS effects egui cannot express) are
   the divergence trap.
3. **Build native, then mirror to the web** (the dual-UI parity rule: native is the product, the
   website reflects it). If the page needs no web twin, say why in its PAGES.md row.
4. **Register it everywhere the checks look** (below), and update PAGES.md in the SAME commit.

## Native: adding an egui page

1. **Module.** Create `src/gui/pages/your_page.rs` with
   `pub fn draw(ctx: &egui::Context, theme: &Theme, state: &mut GuiState)` (the shape every page
   uses; only Settings takes `&mut Theme`, because it edits the live theme). Declare it in
   `src/gui/pages/mod.rs`.
2. **Enum variant.** Add it to `pub enum GuiPage` in `src/gui/mod.rs` (line ~347), with a comment
   saying what it is. The enum has to stay in that file: `tests/page_registry_lint.rs` reads it
   there. If it should be selectable as the boot page, also add it to `BOOT_PAGE_OPTIONS`,
   `page_to_config_str` and `config_str_to_page` beside it.
3. **Dispatch.** In `src/gui/dispatch.rs`, the one page dispatch table: its arm in
   `draw_tool_page` (`GuiPage::YourPage => your_page::draw(ctx, theme, state)`), its id in
   `page_id` (the id data files use, such as `"your_page"`), and its entry in `ALL_PAGES`. The two
   matches have no wildcard arm, so a missing arm is a compile error; the tests at the bottom of the
   file catch a variant left out of `ALL_PAGES`. The frame calls `draw_tool_page` from
   `src/engine/frame_ui_run.rs`, and an in-world screen calls the same function, so a page the
   main UI can show, a wall screen can show.
4. **Navigation.** The top menu is DATA, `data/gui/navigation.json`, for both apps
   ([docs/design/navigation.md](../design/navigation.md)). On the desktop it is two rows: eight
   categories, and under each its pages. A new page goes in as an item of its category: its `id`,
   `label` and `hint` (keys in `data/i18n/en.json`), `icon` (a name in `web/shared/icons.js`),
   `page` (the `page_id` from step 3) and `web` (its website address, or null). Never in code:
   `src/gui/navigation_tests.rs` (`every_desktop_page_is_in_the_menu_file_once`) fails until every
   `GuiPage` has exactly one place in the file. A page the design adds and has not built yet is
   `new` with no `page`. Adding a CATEGORY is the operator's taste decision. Saving the file
   reloads the desktop's menu live (`src/engine/hot_reload_gates.rs`).
5. **The website's menu.** Run `node scripts/gen-navigation.js`. It writes the website's part of
   the menu into `web/shared/shell.js`, between the `BEGIN GENERATED NAVIGATION` and
   `END GENERATED NAVIGATION` lines. Never hand-edit that block: the next run overwrites it, and
   `scripts/tests/navigation-web.test.js` and `just validate-data` (which runs
   `gen-navigation.js --check`) fail while it is out of date.
6. **Page state.** Fields go on `GuiState` (`src/gui/mod.rs`), ideally one sub-state type of the
   page's own, never statics. `src/gui/mod.rs` has a line budget in `tests/file_size_ratchet.rs`,
   so a big state type belongs in the page's own file or `src/gui/state_types/`.
7. **Page changes go through history.** Never assign `active_page` yourself: call
   `GuiState::go` (`src/gui/history.rs`); `tests/page_change_lint.rs` allows the assignment only
   there. If the page has places of its own that Back should walk, add them to `history::At`.
8. **Help.** Write the page's topic in `data/help/topics.json` and add its route to the `pages` map
   (or the `native_pages` alias map when the variant's name is not its web route). Since 2026-12-16
   `scripts/tests/help-topics.test.js` (preflight and CI) fails while a page in the menu has none;
   then run `node scripts/gen-every-page.js` and `node scripts/build-library.js` so the user's page
   list ([docs/user/every-page.md](../user/every-page.md)) names it.

The same list, with the frame it hangs on: gui-architecture.md, "Adding a page, step by step".

## Words and hints: every word by key

Every word a person reads comes from `data/i18n/en.json` by key (the ELI5 mandate, 2026-10-22),
never written into a UI call. Native: `t("your_page.title")`, `tf` for `{{name}}` placeholders,
`tn` for counts. Web: `i18n.t('your_page.title')` in script, `data-i18n="your_page.title"` in
HTML. Add words with `node scripts/i18n-add.js --json '{"your_page":{"title":"Your page"}}'`,
which merges them under a lock and regenerates `web/shared/i18n-en.js`.

Every control also carries a plain-language hint by key (`your_page.<thing>_hint`): native
`.hint("your_page.new_hint")` on a `Response`, web `data-i18n-tip`. A jargon word is marked
`[[term]]` for its glossary card. The full rules and tables: ui-system.md, "Words", "Hints" and
"The glossary on every page".

**A new file under `src/gui/` starts with a budget of zero written-in words**
(`tests/i18n_literal_budget.txt`; a file not listed has budget zero), so `tests/i18n_lint.rs`
fails on the first `ui.label("Save")` in a new page.

## Widgets and theme tokens

- Reusable widgets go in `src/gui/widgets/` AND get a matching CSS class or shared JS component on
  the web side. Both consume THEME TOKENS, never literals.
- Tokens live in `data/gui/theme.ron`, native accessors in `src/gui/theme.rs`; the web's
  `web/shared/theme.css` is GENERATED from the RON by `node scripts/gen-theme-css.js` (never
  hand-edit colour values in the CSS).
- Adding a token means: the RON value, an accessor in `theme.rs`, and an editable row in Settings
  (`src/gui/pages/settings.rs`: `draw_appearance_content` for colours, `draw_widgets_content` for
  numbers). `tests/theme_editor_coverage.rs` fails if you skip the Settings row.
- Use the app's own widgets where a lint asks for them: `widgets::touch::small_button`, not egui's
  small button (`tests/touch_widgets_lint.rs`), and `widgets::fling::vertical` for a page's long
  vertical list (`tests/fling_lint.rs`).

## The checks that will catch you

`just lints` runs every `tests/*.rs` lint (45 today: 46 files less `federation_two_relays`, excluded
in `scripts/test-discovery.json`) plus a few node checks (`Justfile:841-872`). Each lint is a
std-only file scanner compiled standalone, which dodges the Windows LNK1318 limit. What each gate
covers in full: [checks-and-lints.md](../contributor/checks-and-lints.md).

**Fifteen of those lints read page code** and can fail on a new page:

| Lint | What it enforces |
|------|------------------|
| `tests/i18n_lint.rs` | Words by key, under each file's budget; every key the code asks for exists in English; hint coverage only grows (`tests/hint_budget.txt`). |
| `tests/theme_token_lint.rs` | No new hardcoded `Color32::from_rgb(...)` under `src/gui/` and `src/renderer/`. Fix by adding a token, NOT by adding to `LEGACY_OFFENDERS`. A genuinely computed colour escapes with `// theme-exempt: <reason>` on its line. |
| `tests/theme_editor_coverage.rs` | Every theme token is editable in Settings (or listed as `intentionally_omitted` with a reason). |
| `tests/icon_glyph_lint.rs` | No glyph the egui font draws as an empty box. Escape: `// glyph-exempt: <reason>`. The safe glyphs: [code-patterns.md](../ai/code-patterns.md). |
| `tests/emdash_lint.rs` | No em dash (U+2014) in a string literal under `src/gui/`. Quoted text that must keep one: `// emdash-exempt: <reason>`. |
| `tests/terminology_lint.rs` | The account words: "recovery phrase", never "seed phrase"; "no sign-up", never "no account". |
| `tests/page_registry_lint.rs` | Every `GuiPage` variant and every `web/pages/*.html` is in docs/PAGES.md, the headings' counts match, and every website address in `navigation.json` is a page. This is why PAGES.md changes in the same commit. |
| `tests/page_parity_lint.rs` | For each page pair it lists, the native and web sides read the same data file. |
| `tests/page_change_lint.rs` | `active_page` is assigned only in `src/gui/history.rs`. |
| `tests/touch_widgets_lint.rs` | egui's small button is refused outside the touch module. |
| `tests/fling_lint.rs` | A page's long vertical list scrolls with a finger's flick. |
| `tests/text_cut_lint.rs` | No text cut by bytes where a character may straddle the cut. |
| `tests/settings_persistence_lint.rs` | A Settings control is saved and loaded (only if you add a setting). |
| `tests/settings_used_lint.rs` | A Settings control is read by something (only if you add a setting). |
| `tests/file_size_ratchet.rs` | Listed big files (`src/gui/mod.rs` among them) stay under their line budgets. |

Outside `just lints`: the library tests (`just test-lib`) hold the dispatch table
(`src/gui/dispatch.rs` tests), the menu file (`src/gui/navigation_tests.rs`) and keyboard and
screen-reader checks (`src/gui/a11y_tests.rs`); `just rig-tests` runs the website's page checks
(`scripts/tests/i18n-web.test.js`, `hints-web.test.js`, `a11y-web.test.js`,
`navigation-web.test.js`, `page-meta-web.test.js`, `glossary-terms.test.js`). `just verify` runs
all of these.

## Web mirror

- A standalone page is `web/pages/<name>.html`, with its code in `web/pages/<name>-app.js`. It
  loads the shared scripts in a fixed order (`theme.css` and `safe-markup.js` in the head, then
  `events.js`, the i18n scripts, `icons.js` and `shell.js` with `data-active="<name>"`): copy the
  order from web-shell.md, 2.1. Never a `<script>` block and never `onclick`: controls use
  `data-on-click` (ui-system.md, "The web's markup: no inline script").
- **Use the shared widgets, never your own styling** (web-native-parity.md, rung 3, 2026-12-20). The
  page's frame is `.hos-page`: the whole width with the app's 16-point margin, not a narrow centred
  column. Its parts are the classes in `web/shared/theme.css` that draw the app's own widgets:
  `.hos-card`, `.hos-badge`, `.hos-tabs`, `.hos-check`, `.hos-toggle` (a check box row: the app has
  no sliding switch), `.hos-radio`, `.hos-slider`, `.hos-text`, `.hos-rows` and `.hos-button`, with
  `web/shared/widgets.js` for sliders and tabs. The Widget Playground (`/widgets`) shows each one.
- Its share-preview lines come from `data/site/page_meta.json` (`page-meta-web.test.js` fails on a
  page missing from it); the full list is web-shell.md, 2.7.
- **Edit `web/`, never `app/web/`.** `app/web/` is a copy written by `scripts/bundle-web.js`
  (`just bundle-web`, run inside `just ship`) for an offline bundle that nothing consumes yet; it is
  not served to anyone, and an edit there is overwritten (`app/web/README.md`). The live site is
  laid out from `web/` by `scripts/sync-web-root.sh`.
- **Do not use `just new-page`.** The recipe (`Justfile:1649-1683`) writes a web-only
  `<name>.html` into the repo root, outside `web/pages/`, with hardcoded English ("Coming soon."),
  an inline `<style>` block with a literal colour, an em dash in the title, and a note to "add it to
  shell.js nav", which the generated menu forbids. It predates every rule above. Start from an
  existing page in `web/pages/` instead.
- Dual-UI parity rule: when a web feature adds a UI pattern, ask whether native needs it; if yes,
  port it BEFORE shipping; if no, document why. Web mirrors native, never the reverse.

## Verifying without booting: headless snapshots

- `just snapshots` renders the snapshot-covered native pages to `tests/snapshots/*.png`; `just
  snapshot <name>` renders one (names are the `snapshot_` test suffixes in
  `src/gui/ui_snapshots.rs` and `src/engine/crossing_tests/ui_snapshots.rs`, e.g.
  `just snapshot construction`).
- **It needs a GPU.** Without one each page is skipped with a note and the run still exits 0, so a
  green line is not evidence of a render: open the PNG.
- Give a new page a snapshot test in `ui_snapshots.rs` (copy an existing `snapshot_*` fn) so
  reviewers and AI agents can SEE it without a GUI session.
- Snapshots prove rendering, not interactivity. A panel can render and still not take clicks (a
  real past bug class): interactive flows need a headless click test or a boot-and-click check
  (ui-system.md, "Interaction tests"; the daily loop: [dev-loop.md](../contributor/dev-loop.md)).

## Checklist

1. PAGES.md row added (native table, and web table if mirrored), counts updated, same commit.
2. Every word and hint by key in `data/i18n/en.json`.
3. `navigation.json` entry added and `node scripts/gen-navigation.js` run.
4. `just lints` green, and `just test-lib` for the dispatch and menu tests (or `just verify` for
   everything).
5. Snapshot test added; `just snapshot <name>` output looks right.
6. Theme tokens only; new tokens wired into Settings.
7. Web mirror shipped or its absence documented.
8. `node scripts/warnings-ratchet.js relay` still green (GUI modules are
   native-gated; an ungated import once broke deploys for 25 releases).

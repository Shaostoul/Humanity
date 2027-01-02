# HumanityOS UI System

Canonical design system spec. Read this before adding a widget, page, or visual element to either the native desktop app or the web frontend. The rules here protect dual-UI parity and prevent the "CSS magic that can't port" trap.

First written v0.113.0 (2026-04-25); sections since are dated each.

**Checked against the code 2026-12-11:** the page recipe (the menu comes from
`data/gui/navigation.json` through `scripts/gen-navigation.js`, never a hand edit of shell.js), the
help paragraph (14 topics, the per-page `pages` map, `help_button` on the Studio page only), the
widget table's web classes (six named classes exist nowhere in `web/`; there is no shared `.btn`),
the toast and chat-footer rows (both built), the test command (`just test-lib`), and what the
website serves from `data/`. The frame and page model is in [gui-architecture.md](https://github.com/Shaostoul/Humanity/blob/main/docs/design/gui-architecture.md),
the website's shell in [web-shell.md](https://github.com/Shaostoul/Humanity/blob/main/docs/design/web-shell.md), the word system in [words-i18n.md](https://github.com/Shaostoul/Humanity/blob/main/docs/design/words-i18n.md).

## Principles

1. **Rust-first canonical.** The native egui client is the source of truth for visual language. Any new UI pattern must be egui-implementable first; the web mirrors it. The reverse direction leads to divergence because web has capabilities egui does not.

2. **One token source, two consumers.** All design tokens (colors, spacing, radius, fonts, widget sizes) live in `data/gui/theme.ron`. Native reads it directly. Web receives a generated `web/shared/theme.css` that is written from the same file by `scripts/gen-theme-css.js`. Editing `theme.ron` restyles both UIs.

3. **Every UI element maps to a token.** No literal colors, no magic numbers. If a new pattern needs a value, add a named token first, then use the token name.

4. **Component parity.** A widget that exists in native has a matching CSS class in web with the same visual signature. A widget that exists only in web is a bug unless explicitly marked web-only in this doc.

5. **Infinite-of-X.** Anything that can exist more than once is a data file, not code. See [`infinite-of-x.md`](/library#infinite-of-x).

6. **Settings-page theming.** Because every widget reads from theme tokens, the Settings page only needs to override `:root` CSS variables (web) or mutate `Theme` fields (native) to restyle the entire app. New widgets must follow this rule or they break the settings contract.

7. **Lists are alphabetical (operator, 2026-12-12).** "Non-alphabetical lists throw people off." Every list a person reads (the pages inside a menu category, settings sections, choices, the groups of a map and the items inside them) is sorted A to Z, unless it has a natural order of its own: steps in sequence, time (newest first), size or level (Low to High), or an order the operator set himself (the top menu's categories; the four corners, Life, System, Game, Chat). Sort in the language being shown, not by key.

### Web MIRRORS native, and dual-UI parity (operator, 2026-07-05)

(Moved here from CLAUDE.md on 2026-12-18, word for word, when it was trimmed again; operator: "Maybe it'll save tokens and reading time?" CLAUDE.md keeps the rule's name and a short form, with its full force.)

**Web MIRRORS native; native is the product (operator, 2026-07-05).** The native egui app is the
source of truth for every UI pattern ("just the GUI of the app is meant to inspire the website"):
design native-first, then mirror; never build web-only pages that diverge into a second thing to
maintain (the "two partial gardening games" anti-pattern). In-game monitors read the web with OUR
OWN reader (`src/web_reader`), not Chromium, **except for WATCHING video platforms (amended
2026-09-18)**: "watching YouTube, Twitch and Rumble on the in-world monitors is what we want." So an
embedded Chromium is the agreed route FOR THAT CASE ONLY, as a separate opt-in process whose
runtime is never bundled, the platforms' own
players and advertising intact (`docs/design/embedded-browser.md`).

**Rust-first canonical UI, and dual-UI parity.** Every UI pattern is built in native egui first and
web mirrors it (`docs/design/ui-system.md`). When web adds a pattern, port it to native before
shipping or document in the design doc why not: the two never drift silently.

## Tokens: colour, spacing, typography, radii

**The tokens are not listed here, deliberately.** `data/gui/theme.ron` is the
canonical source, native reads it directly, and `scripts/gen-theme-css.js`
regenerates `web/shared/theme.css` from it. Earlier revisions of this document
transcribed every value into three tables and they drifted, which is the
predictable outcome: the RON stores colours as float tuples while the tables
showed hex, so the two could never be compared by eye, and the file is
live-edited from the Settings theme editor, so any snapshot is stale as soon as
somebody moves a slider.

To read the current values, open `data/gui/theme.ron`, or open Settings and
look at the theme editor, which renders every token by definition:
`cargo test --test theme_editor_coverage` fails if a token exists without an
editable row.

The rules that do belong here, because they are rules rather than values:

- Never hardcode a colour. `cargo test --test theme_token_lint` fails the build
  on a new `Color32::from_rgb(...)` under `src/gui/` or `src/renderer/`.
- Add a token to `theme.ron` AND an accessor in `src/gui/theme.rs`. Adding one
  without wiring it into the Settings editor breaks the coverage test.
- Do not hand-edit `web/shared/theme.css`. Edit the RON and run `just theme`.
- **Under the pointer, the hover tokens, never a background** (2026-12-17, the operator: "the way
  the buttons highlight as I mouse over them is almost imperceptible. We need to make it more
  drastic so people with poor vision see it clearly."). Anything drawn by hand under the pointer
  takes `theme.hover_over(its own colour)` and an outline in `theme.hover_stroke()`, or on a coloured
  ground `theme.hover_stroke_on(that colour)`, which turns black or white where the outline would not
  stand out at 3 to 1 (the tokens
  `hover_fill`, `hover_outline`, `hover_outline_width`), the outline painted after layout so it
  takes no room. egui's own widgets take the fill and the outline's colour from `apply_to_egui` at
  their resting stroke's width, never wider: egui takes a state's stroke width out of a button's
  margin, so a wider hovered stroke made every button that sets its own stroke shrink under the
  pointer (`button.rs` `a_button_keeps_its_size_under_the_pointer`). The universal button and
  `compact_button` take them in `Button::show` and `compact_button`. A glow round what is pointed at
  (`hover_glow`, `hover_glow_color`) and the shade of a press (`pressed_fill`) no widget draws itself: `gui/theme/pointed.rs`
  adds both to every control after the frame is drawn, and `off_solid` is how solid one that is off is, everywhere
  (2026-12-23; never write an opacity of your own for "disabled", on the website `var(--off-solid)`). The website takes them from `--bg-hover`,
  `--hover-outline`, `--hover-outline-width` and theme.css's hover rule. Until then the hover was
  `bg_tertiary`, which a dark theme makes as dark as the button (#010101 on #040404: darker under
  the pointer). `corners_tests.rs` `the_hover_is_plain_in_the_shipped_theme_and_the_defaults`
  holds the shipped theme to it.
- **Other sites' logo colours are NOT tokens, deliberately** (2026-11-29). The real logos beside a
  person's profile links (`widgets::logo_tile`, web `.logo-tile`) are drawn in the one colour each
  brand's rules name, and every brand forbids recolouring its logo, so those colours are data beside
  each logo in `data/social/sites.json`, out of the Settings theme editor's reach. The tile under a
  neutral icon is the theme's (`bg_tertiary`, `border`, `text_secondary`). `theme_token_lint` passes
  because no colour literal is written: each comes from the file. The finding:
  `docs/reference/findings/2026-11-29-brand-logos-for-profile-links.md`.

### One scale: the size of everything is the app's zoom (2026-11-03, BUG-225)

Settings > Look and language > Size of everything (100% to 200%; the top bar's size button changes the same setting, and
the website's is the same percent of the browser's text size, navigation-redesign.md 13.32) is egui's zoom factor on the main window, set
before every pass by `gui::font_size::before_frame`, so every size in the theme and in the code
grows together. The rules that follow from it:

- **Measure in points, never in pixels.** A size, a gap, a row height or a menu's width is a
  token or a number in points; the zoom turns points into pixels. Never scale a text size by
  the setting by hand (the setting would then count twice).
- **Turn points into pixels only through `ctx.pixels_per_point()`**, read live: a render target
  sized for a rect (the Maps world layer, the model viewer), a picture decoded at the size it is
  shown, a dev IPC coordinate. Code that assumes one pixel per point is wrong at 150% even on the
  operator's 100% Windows scaling.
- **Place a marker over the world by projecting into `ctx.screen_rect()`** (points), as the HUD
  does, never into the window's pixel size.
- **The in-world screens keep their own scale**: each has its own context at one pixel per
  point (`screen_surface.rs`), and its built-in keyboard zoom is off.
- **Snapshots draw at 100%** unless one asks for a size (`render_page_png_at`); a page whose
  layout depends on the width should also be seen at 200% on 1280 by 720 (640 by 360 points).
- **A translation is longer** (Spanish by about a quarter). `src/gui/translation_fit_tests.rs` (2026-12-25) draws the first start
  and 38 pages in Spanish and in English at 200% on 2560 x 1440 and 1920 x 1080, and names each page where Spanish has more words
  cut off, out of reach, broken or written over others. `scripts/tests/translation-fit-web.test.js` does it for the website's pages, at
  200% and on a phone (on GitHub; `HOS_FIT=1` here). No page was worse in Spanish on that day but Settings > Media, mended.

### Every writing system on the web (decided 2026-12-07)

The native app draws every writing system from bundled Noto files and the computer's own fonts,
lays out right-to-left text with the bidi patch, wraps Thai, Lao, Khmer and Burmese at word ends,
and draws Chinese and Japanese in each language's style (`docs/design/typography.md`, "Every
writing system"). The decision for the mirror:

- **Shaping, right to left, word ends and language styles: nothing to mirror.** Browsers have done
  all of it for years (HarfBuzz, the bidirectional algorithm, ICU's word lists, `lang` on the
  page), and the website already writes `lang` and `dir` from the interface language.
- **Fonts: the browser's fallback, with Noto Sans first.** `web/shared/theme.css` self-hosts Noto
  Sans in subsets with `unicode-range` (Latin, Latin Extended, Cyrillic, Greek, Vietnamese,
  Devanagari), so the browser fetches a subset only when a page shows its letters, and falls back to
  the device's own fonts for every other script, as every website does. A desktop or a phone
  bought in the last several years has fonts for every living script; the native app needed the
  bundle because before egui 0.38 it had no fallback to the computer's fonts at all.
- **The next rung, built when a device without a script is reported:** serve the same
  `data/fonts/noto/` files to browsers as WOFF2 with `@font-face` rules generated from
  `data/fonts/scripts.json` (one rule per row, its `unicode-range` from the file's character map),
  the pattern Noto Sans already uses, so a browser downloads a file only when a page shows that
  script. Not built now: the website serves only `data/`'s tracked JSON files and a few named CSVs
  (`scripts/sync-web-root.sh`), not `data/fonts/`, and 27.7 MB of TrueType would want converting to
  WOFF2 first.
- **The line that says a script cannot be shown: native only, and why.** A browser gives a page
  no reliable way to know a character fell back to a box (the Font Loading API answers for the
  page's own fonts, not the device's), so the web cannot say it honestly; a guess from measuring
  drawn widths would be wrong in both directions. The native app knows, because it resolves every
  face itself.

## Words: every string by key from `data/i18n/` (2026-10-22)

Operator, 2026-10-22: "let's only focus on English for now but, make sure we prep for all
the other languages." So a page never writes the words a person reads into its code. It asks
`data/i18n/en.json` by KEY, both apps read the same file, and a translation is a new
`data/i18n/<code>.json` with no code change. Any key a language has not translated shows in
English; a key English lacks fails the build.

| | Native | Web |
|---|---|---|
| Module | `crates/humanity-core/src/i18n.rs` | `web/shared/i18n.js` (+ `i18n-en.js`, generated) |
| Words | `t("page.key")` | `i18n.t('page.key')`; in HTML `data-i18n="page.key"` |
| Placeholders | `tf("k", &[("name", &v)])` fills `{{name}}` | `i18n.t('k', { name: v })` |
| Counts | `tn("k", n, &[])` reads `k.one` / `k.other` | `i18n.tn('k', n)` |
| Attributes | n/a | `data-i18n-title`, `-placeholder`, `-aria-label`, `-alt`, `-tip`, `-tip-title` |
| Language | Settings > Look and language > Language (`config.json` `language`) | Settings > App > Language |

**Keys** are `<page>.<thing>`, lower case with underscores (`calculator.clear_hint`). Shared
words (`common.save`, `common.cancel`) live under `common`; reuse them rather than adding a
second "Save".

**Adding words:** `node scripts/i18n-add.js --json '{"notes":{"title":"Notes"}}'` (or a
fragment file). It merges under a lock (several sessions share this checkout), refuses to
change an existing key's words unless told `--replace`, and regenerates
`web/shared/i18n-en.js`. On the website, a static page keeps its English in the markup so it
reads without script; `just i18n` (or `node scripts/i18n-web.js --html-write`) rewrites every
`data-i18n` element from `en.json`, and the test fails while the two differ.

**Glossary marks:** a word a newcomer may not know is marked in the string itself,
`[[relay]]` or `[[relays|relay]]` (shown word, glossary entry). `t()` returns the words alone;
`t_marked()` / `i18n.tMarked()` keep the marks for a widget that shows the definition, and
`data-i18n` on the website builds each mark as a `[data-term]` span for the glossary overlay.

**The ratchets** (both fail on MORE words in a file than its budget, and on FEWER, asking for
the click that locks the win in):

- Native: `tests/i18n_lint.rs` (in `just lints`), budgets in `tests/i18n_literal_budget.txt`.
  It also fails on a key the code asks for that `en.json` lacks, and on a translation holding a
  key English no longer has. `I18N_DUMP=src/gui/pages/notes.rs` lists a file's remaining words.
  It reads a call by its NAME, so a local helper named like a UI call (a closure `text("...")`)
  has its string arguments counted as words on screen: give such a helper another name (`field`).
- Web: `scripts/tests/i18n-web.test.js` (in `just rig-tests`), budgets in
  `scripts/tests/fixtures/i18n-web-budget.txt`. `node scripts/i18n-web.js --list <file>` lists
  a file's remaining words.
- Escape hatches, for words that are the same in every language (a brand name, a unit, a code
  sample): `// i18n-exempt: <reason>` on a Rust or script line; `translate="no"` on an HTML
  element (the HTML standard's own "do not translate").
- **What the native ratchet cannot see** (learned keying Chat and Settings, 2026-12-14): it
  counts only strings passed straight to the calls it knows, so English kept in a `const`, a
  variable, a `widgets::dialog` title, `state.ws_status`, a pending notice or a returned
  placeholder reaches the screen uncounted; a file at 0 can still hold words, so also scan it
  for string literals with spaced words. Its every-key-exists check reads only literal `t("..")`
  keys: a key held in a `const` or passed to `t_dyn` is unchecked, so check those with a script.
  `i18n-add.js` refuses a key under one that already holds words (`chat.report` is "Report", so
  the report dialog's words went under `chat.report_dialog.*`): pick another stem.

### Account words: one concept, one word (operator, 2026-09-29)

For people new to tech, the words about their account never mean two things. **"Recovery phrase",
never "seed phrase"**: "seed" is reserved for plant seeds and world seeds (and no seedling emoji
beside the recovery phrase; a key). **"No sign-up", never "no account"**: people do have an
account, theirs, a key on their own device; what they skip is signing up (no email, phone number
or password held by a company), and "no account" hides that only the recovery phrase gets them
back in. Where "no passwords" sat beside it, say "no passwords stored on any server": the desktop
app does ask for a passphrase to unlock the key. Verb: "Restore from recovery phrase".
`tests/terminology_lint.rs` (in `just lints`) fails on the retired words in anything people read;
records (history, posted posts, sent applications, CHANGELOG, the announcements archive) stay as
written, and code names and saved-file fields (`seed_phrase_visible`) were not renamed.

(Moved here from CLAUDE.md on 2026-12-12, word for word, when the operator had it trimmed: "Yes, trim it". CLAUDE.md keeps the rule's name and a short form.)

## The glossary on every page (2026-10-23)

A marked word is underlined in the accent colour on both apps, and resting the pointer on it
shows its card from `data/glossary.json`: the word, its category, the plain definition and where
to read more. Mark the first time a page uses the word in its body text (an intro, a note, an
explanation), not every button that repeats it: a hint is already the explanation of its control.

| | Native | Web |
|---|---|---|
| Body text by key | `widgets::glossary_words(ui, theme, t_marked("notes.intro"), size, color)` (`widgets/glossary_text.rs`) | `<p data-i18n="notes.intro">` (`just i18n` writes the spans into the markup) |
| Made in script | n/a | `i18n.fill(el, key)`, or `i18n.html(key)` inside a string of markup |
| The card | a hover card | hover shows it, a click or Enter pins it, Escape closes it; Tab reaches the word, which reads as a button with its definition |

`scripts/tests/glossary-terms.test.js` (in `just rig-tests`) fails on a mark whose term the
glossary lacks, a half-written mark, a `data-term` or `definition_text` term the glossary lacks,
and a marked key read without its marks (`t("key")` on the desktop, `i18n.t('key')` or a hint
attribute on the website), because the link would be lost without anyone noticing; a hint that
needs the same words takes a key of its own. `GLOSSARY_REPORT=1` prints the marks per page. To mark
a word: add its entry to `data/glossary.json` if it has none, put the mark in `en.json`, and run
`just i18n`.

## Hints: a plain-language hint on every control (2026-10-22)

Every button, box, list, slider, link and clickable row says what it does, in one or two short
sentences a person new to computers understands ("Starts a new, empty note."), shown when the
pointer rests on it and, on the website, when the keyboard reaches it. Never from a press: on the
website a press closes the hint, the focus a click or tap gives opens none, and a finger rests
nowhere, so a tap opens none either (GitHub issue 57, in docs/BUGS.md: a click on a `/chat/read` channel tab
left its hint open over the posts; checked against `web/shared/shell.js` 2026-12-20, held by
`scripts/tests/hints-web.test.js`). The words are keys in
`data/i18n/` like any other (`<page>.<thing>_hint`), so a translation translates them too.

| | Native (`src/gui/widgets/hint.rs`) | Web (`web/shared/shell.js`) |
|---|---|---|
| On a control | `.hint("notes.new_hint")` on any `Response`; `Button::primary(..).hint(key)` | `data-i18n-tip="notes.new_hint"` + `data-tip-desc="<English>"` (`just i18n` fills it) |
| A helper returning bool | `with_hint(ui, key, \|ui\| widgets::toggle(..))` | n/a |
| Made in script | n/a | `i18n.hint(el, 'notes.open_hint')` |
| Shows no words (an icon, "+", "?") | `.called(t("nav.back"))` just before `.hint(..)`; `Button::..called(..)` too | `data-i18n-aria-label="nav.back"` + `aria-label="<English>"` |
| Explains itself, no hint | `// hint-exempt: <reason>` on the line | `data-no-tip` on it or around it |

**An icon's hint opens with its name, in bold** (operator, 2026-12-22): "When a user mouses over an
icon and it shows the description of the button, it should also show the name of the button first in
bold letters that way they know the name. Right now when I mouse over the icons it just shows the
popup description with no name." So a control that shows a symbol or an icon says its name first,
then what it does; with hints Off the name still shows, alone, since nothing else says what the
picture is. A name is a name ("Back", "Lock panel width"), and the hint under it does not say it
again. In the desktop app a control whose name is written on it keeps its hint alone; the website's
card repeats the name there too. The app's fonts have no bold face, so `hint::paint_bold` paints the
line twice, a hair apart, which works for every script the fonts hold. Checked against the code
2026-12-22: `src/gui/widgets/hint_tests.rs` draws every page, and the top menu each way it can look,
and fails on a hinted control with no words on it and no name; `scripts/tests/hints-web.test.js`
does the same for the website's own markup, and `node scripts/phone-web.js` for what its scripts draw.

**The four corners say it on one line** (operator, 2026-12-22: "mouse over shows horizontal text then
description continue right. Easier on the eyes."): an icon in a corner's column opens its hint at once,
in its own row, the name in bold and then the description after it, as if the row went on into the
page. In a column on the right side it runs leftwards, the name still next to the icon. What stands in
the corners' bars opens the same line past its bar, between the columns. A line longer than the room
wraps under itself, never past the window. In the app that is `.hint_at(spot, pivot, key)`
(`src/gui/widgets/hint.rs`), on the website `cornerLine` (`web/shared/shell.js`); a new control in the
corners uses it, and anything on a page keeps the ordinary hint. navigation-redesign.md 13.25 has the
rest. **Every name at once** (13.33): the question mark at the end of System's column shows them all; a
control that shows no words takes part by saying its name (`.called(name)` before its hint in the app, an
`aria-label` or `data-tip` on the website), and one in a bar its picture too (`.pictured(icon)`).

**The hint modes** are the person's (Settings > Look and language > Explanations, the same three in the
desktop app and on the website; 2027-01-01): **When I ask**, which the app comes with, keeps each setting on one
line with a small ? at its end that opens its words under it (`src/gui/widgets/setting_more.rs`; `.s-more` in
`web/shared/shell.js`); **Always** shows the words under every setting; both show every control's hint on
hover. **Never** hides both, for someone who knows the app, and keeps an icon's name. What says how something
stands now ("muted until 18:00") is no description and never hides. A Settings row's description is
also its control's hover hint.

**The ratchets:** `native_hint_coverage_only_grows` in `tests/i18n_lint.rs`
(`tests/hint_budget.txt`, per page; `HINT_REPORT=1` prints the table, `HINT_DUMP=<file>` the lines)
and `scripts/tests/hints-web.test.js` (`scripts/tests/fixtures/hint-web-budget.txt`). Both count a
control without a hint and fail when a page has more than its budget, or fewer (lock the win in with
`I18N_RATCHET_WRITE=1`). The native scanner reads a statement's `.hint(..)` / `with_hint(..)` /
`.tooltip(..)` / `on_hover_text(..)`, a later `r.hint(..)` or `r.response.hint(..)` on the
control's binding (a tuple binding too), a `with_hint` closure around it, and the Settings
description line right after it (`setting_hint`, or on Settings > Graphics `graphics_hint`, which
adds the control's cost on this computer: `docs/design/graphics-settings.md`, 2026-11-10); the web scanner reads the attributes as written, so write
`data-i18n-tip` / `data-tip-desc` out in markup rather than through a helper that returns them.
A text box from `text_box::show(..)` is hinted on `.response.response` (egui 0.37's
`.response` there is a `WidgetAtomResponse`, which `.hint()` cannot take: E0507).

## The layer rule: every surface takes its place in one order (2026-11-04)

What is drawn over what is one order for the whole app, the operator's (docs/design/navigation.md
section 6), nearest the viewer first: 1 tooltips, hints and toasts; 2 urgent (an incoming call, an
emergency alert, the attack alert's glow); 3, 4 and 5 a full-screen popup's controls, its window and its shade, which dims and
blocks everything farther away, both menus and the warning included; 9 the primary row's drop-downs
(the notices and help panels); 10 the primary menu; 19 and 20 the secondary row's More and the row;
21 the unfinished-software warning; 30 the footer chat; 40 the page's drop-downs and windows that are
not full-screen popups (in the world, the HUD and its panels); 41 and up the page.

- **Native:** every floating surface picks its layer from `src/gui/layers.rs`:
  `layers::area(ctx, id, Layer::...)`, `layers::window(ctx, id, title, Layer::...)`,
  `layers::painter(ctx, id, Layer::...)`. A full-screen popup is `widgets::dialog` (the default), or,
  when its window needs a frame of its own, `layers::shade(ctx, id, Close::..., dim)` drawn before
  its window on `Layer::PopupWindow`, then `layers::seat(ctx, &shade, window_layer)`. The shade says
  how it may be closed (`Close::Any`: a click on it, Back and Escape; `Close::Keys`: Back and Escape
  only; `Close::Decide`: its own buttons only, and Back and Escape leave the page under it where it
  is), and Back and Escape reach every popup through the one close path (`history::close_popup`,
  `layers::close_nearest`). `tests/layer_lint.rs` (in `just lints`) refuses `egui::Area::new`,
  `egui::Window::new` or an `egui::Order` outside layers.rs. `engine/frame_ui_run.rs` calls
  `layers::arrange` last in the frame.
- **Nothing on layer 1 takes a click (2026-11-15, BUG-316 and its follow-up).** egui gives every
  Area a widget rect the size of what it holds, `interactable(false)` included, and its hit test
  stops at the topmost layer with a widget over the pointer, so an Area on the tooltip layer takes
  the click of whatever is under it. Everything there is PAINTED: `layers::painter(ctx, id,
  Layer::Tooltip)`, or a framed card of words, `widgets::painted_card::PaintedCard` (lines, pairs,
  a separator, painted blocks; egui's own `Frame` for its look; `painted_card::rect` says where it
  stood). Something that must be clicked is not a tooltip and goes on the layer the order gives
  clickable things. `tests/layer_lint.rs` `nothing_on_the_tooltip_layer_takes_a_click` refuses a
  `layers::area` or `layers::window` on `Layer::Tooltip` (an allow-list, each entry with its
  reason, empty) and a layer passed in a variable; `gui/tooltip_click_tests.rs` presses a button
  through each such surface. Painters on separate layer ids have no order between them inside one
  egui order, so a card drawn over a painted shade of its own (the drop overlay) is painted on the
  shade's layer. The website's twins take no pointer the same way (`pointer-events: none` on
  `.pill-ts-expand`, `.hos-drop-overlay`).
- **Web:** every `z-index` is a step of the theme's `--z-*` scale (`data/gui/theme.ron`'s `z_*`
  tokens, written into theme.css by `node scripts/gen-theme-css.js`): `var(--z-shade)` for a popup's
  shade, `var(--z-page-float)` for a page's drop-down, `calc(var(--z-page) + N)` for a part raised
  over its neighbours inside the page. A popup's shade covers the whole window (`inset: 0`), never
  stopping at the warning. `scripts/tests/z-index-scale-web.test.js` refuses a number.

## The attack alert: the screen's edges and every line, on every page (BUG-569, 2026-12-20)

**Checked against the code 2026-12-20 (BUG-569):** `src/gui/attack_alert.rs`, its tests in
`src/gui/attack_alert_tests.rs`; raised in `engine/frame_settles.rs` and by Theme > Movement's
test button (`pages/settings.rs` `draw_animations_content`), drawn from `engine/frame_ui_run.rs`.

When you are hit while a page is open, the screen says so without sound. The operator, that day:
"Can we have it flash the vignette red and the lines/edges/borders of the ui elements?" For 3 real
seconds after the last hit, on every page (never over the world, whose HUD has its own signs):

- **A glow at the screen's edges** in the alert's colour, on the urgent layer (2 above: over every
  page and popup, painted, so it takes no click), fading to nothing a share of the window's shorter
  side in. Its strength at the edge and its depth are theme tokens, `attack_glow_alpha` and
  `attack_glow_depth` in `data/gui/theme.ron`, with sliders on Theme > Movement ("Edge glow",
  "Edge glow depth") under the style.
- **Every line, edge and border in the same colour.** `Theme::border` answers the alert's colour
  while it is up (the theme's `alert_edges`, set before each frame's pass and never saved), so
  every outline our own widgets draw takes it; egui's own strokes (separators, panel lines, the
  outlines of checkboxes, radios and egui's buttons, windows' edges) take it at the start of the
  frame and are given back when it ends (`attack_alert::begin`). The menu's separator line and its
  lit word take it through `escape_menu::channeling_color`.

The colour is the person's style (`attack_indicator_style`): Pulse red pulses the theme's `danger`
token between bright and dark, Pulse yellow its `warning` token, Flash white blinks between
`text_strong` and `danger`, Solid (no motion) holds `danger` still, and so does every style with
the Animations master switch Off; None (sound only) shows nothing. Speed is
`attack_indicator_speed`, and no speed takes a style past 2.5 flashes a second
(`MOST_FLASHES_A_SECOND`): more than three in any one second can cause seizures, and Flash white had
blinked 5.7 times a second until BUG-686. "Test attack pulse for 3s" raises the same alert a hit does.

**One clock.** The alert runs on real time (`attack_alert::clock`, seconds since the app started),
read by every writer and by the one place that ends it (`attack_alert::settle`, once a frame).
Until BUG-569 the test button stamped egui's clock while the frame ended the alert against the
world's game clock, so the test ended on the next frame and nothing showed; a real hit lasted 3
GAME seconds, a fraction of a second at a faster time speed.

**The website** shows no attack indicator in its Settings (it has no world to be hit in), so there
is no twin to mirror (BUG-569's choice: gate both or neither, and neither shows it).

## Component registry

Each widget below must exist in both native (`src/gui/widgets/`) and web (CSS class or shared JS component), with the same visual signature and the same theme tokens consumed. **That is the rule, not yet the state (checked 2026-12-11):** a "Web class" cell marked *none* names no class anywhere in `web/` (the native widget has no web twin yet), and *page-local* means the class is styled inside one or a few pages rather than in `web/shared/`. The shared button class is `.hos-button` (2026-12-19, `web/shared/theme.css`: `primary`, `secondary`, `ghost`, `danger`, `success`, and `active` for the current one), first used by the chat page; the other shared widgets (`.hos-card`, `.hos-badge`, `.hos-tabs`, `.hos-check`, `.hos-radio`, `.hos-toggle`, `.hos-slider`, `.hos-text`, `.hos-rows`, `.hos-section-header`) came the same day, shown together on the website's Widget Playground (`/widgets`); `.btn` and its variants are still styled per page until their pages move onto it (rung 4 of "The website looks like the app", [web-native-parity.md](https://github.com/Shaostoul/Humanity/blob/main/docs/design/web-native-parity.md)).

### Native widgets in `src/gui/widgets/`

| Widget | Native fn | Web class | Tokens consumed |
|--------|-----------|-----------|-----------------|
| **Universal button** (preferred) | `widgets::Button::new(...)` builder | `.hos-button` with `.primary`, `.secondary`, `.ghost`, `.danger`, `.success`, `.active` (`web/shared/theme.css`, 2026-12-19; the chat page, `/widgets`); page-local still: none in the pages; `.btn-clickable` in the Market and Ops pages | `accent`, `text_on_accent`, `text_primary`, `text_secondary`, `border`, `border_radius`, `button_height`, `font_size_*`, `danger`, `success` |
| Primary button (legacy fn) | `primary_button` → wraps `Button::primary` | page-local `.btn-primary` (as above) | tokens above |
| Secondary button (legacy fn) | `secondary_button` → wraps `Button::secondary` | `.hos-button.secondary` | tokens above |
| Danger button (legacy fn) | `danger_button` → wraps `Button::danger` | `.hos-button.danger` (Settings since 2026-12-20); page-local `.btn-danger` still in the Files pages (`web/shared/files.css`) | tokens above |
| Card | `card`, `card_clickable` | `.hos-card`, `.hos-card.clickable` (`web/shared/theme.css`, 2026-12-19; shown on `/widgets`); page-local `.card` still in several pages | `bg_card`, `border`, `border_radius`, `card_padding`, `accent` |
| Card with header | `card_with_header` | `.hos-card` with `.hos-card-title` (`web/shared/theme.css`, 2026-12-19; shown on `/widgets`) | as above + `font_size_heading` |
| Collapsible section | `collapsible_section` | `<details>` styled via `.details` | `text_primary`, `section_gap` |
| Settings row | `settings_row` (`labelled_row`) | `.setting-row` (`settings.html`'s own style, the one page with Settings rows, 2026-12-20): a `.setting-label` whose box is not drawn, holding the words (a `<strong>`, or a switch's `<label>`) and the description `<span>`, then the controls; the controls go under the words below 460 px | `settings_label_width`, `text_secondary`, `text_muted`, `font_size_small` |
| Custom slider | `custom_slider`, Settings' `styled_slider` | `.hos-slider` on an `<input type="range">` (`web/shared/theme.css`, 2026-12-19; shown on `/widgets`), its accent part kept by `web/shared/widgets.js` | `slider_track`, `slider_track_height`, `slider_thumb_radius`, `accent`, `accent_hover` |
| Labeled slider | `labeled_slider` | wraps slider + label | tokens above + `text_muted`, `font_size_small` |
| Custom checkbox | `custom_checkbox` | `.hos-check` on an `<input type="checkbox">` (`web/shared/theme.css`, 2026-12-19; shown on `/widgets`) | `checkbox_size`, `accent`, `text_on_accent`, `bg_tertiary`, `text_muted` |
| Radio button | egui's `radio_value` as the theme colours it | `.hos-radio`, a row of one and its words `.hos-radio-row` (`web/shared/theme.css`, 2026-12-19; shown on `/widgets`) | `bg_card`, `text_muted`, `text_secondary`, `text_primary`; egui's icon width (14) |
| Text box | egui's `TextEdit` with the app's margin (`text_box_style.rs`); one that comes filled with something long also calls `text_box::select_all_on_entry`, so that a paste replaces it (2026-12-23) | `.hos-text` (`web/shared/theme.css`, 2026-12-19; shown on `/widgets`) | `bg_tertiary`, `text_muted`, `text_primary`, `font_size_body`; egui's control corner (`--widget-radius`) |
| List row | `shelf::list_row` | `.hos-rows > .hos-row` (`.selected`) (`web/shared/theme.css`, 2026-12-19; shown on `/widgets`) | `row_stripe`, `accent`, `border_radius`, `item_padding` |
| Toggle row | `toggle` (its words flip it, as a `<label>` flips its box: 2026-12-18) | `.hos-toggle` (a `<label>`: words, then a `.hos-check`) (`web/shared/theme.css`, 2026-12-19; shown on `/widgets`) | settings_row tokens + checkbox |
| Progress bar | `progress_bar` | `<progress>` styled | `accent` |
| Tab bar | `tab_bar` | `.hos-tabs` of `.hos-button.ghost` tabs, the current one `aria-selected="true"`, kept by `web/shared/widgets.js` (`web/shared/theme.css`, 2026-12-19; shown on `/widgets`); page-local `.tab-bar` still in `dev.html` | `accent`, `text_on_accent`, `border_radius`, `font_size_body`, `spacing_sm` |
| Role badge | `role_badge::of`, then `draw` | `.role-badge.role-owner\|role-admin\|role-mod\|role-verified\|role-donor` (`web/chat/sidebar.css`, built by `web/chat/chat-ui.js`) | `badge_owner|admin|mod|verified|donor`, `badge_radius`, `small_size` |
| Badge | `badge` | `.hos-badge` (the accent; `.success`, `.danger`, `.warning`, `.info`) (`web/shared/theme.css`, 2026-12-19; shown on `/widgets`); page-local `.badge` still in four pages | passed color + `badge_padding`, `badge_radius`, `small_size`, the ink on it |
| Badge small | `badge_sm` | `.hos-badge.sm` (`web/shared/theme.css`, 2026-12-19; shown on `/widgets`) | tighter padding |
| Notice | `alert` (`src/gui/widgets/alert.rs`) | `.hos-alert` (the accent; `.success`, `.warning`, `.danger`) (`web/shared/theme.css`, 2026-12-21; shown on `/widgets`) | the kind's colour, `card_padding`, `border_radius`, `heading_size`, `small_size` |
| Row that opens | `expandable_row` | `details.hos-fold` (`web/shared/theme.css`, 2026-12-21; shown on `/widgets`) | `text_muted`, `border`, `border_radius` |
| Detail row | `detail_row` | page-local `.detail-row` (`dev.html`) | `text_secondary`, `text_primary`, `small_size` |
| Detail row bold | `detail_row_bold` | page-local `.detail-row` (`dev.html`) | above + `.strong` |
| Search bar | `search_bar` | *none* as a shared class (the chat's message search is the element `#search-bar`, `web/chat/modals.css`) | `text_secondary`, `body_size` |
| Words with glossary terms | `glossary_words` / `glossary_text` / `glossary_note` (`glossary_text.rs`) | `[data-term]` + `.glossary-tooltip` (`web/shared/glossary.js`) | `accent`, `text_primary`, `text_muted`, `font_size_body`, `font_size_small`, `spacing_xs` |
| Sidebar nav | `sidebar_nav` | `.hos-side-nav` of `.hos-button.ghost` buttons, the one open `aria-current="true"` (`web/shared/theme.css`, 2026-12-22; the Market's categories); one sliding row on a phone | `accent`, `text_secondary`, `body_size` |
| Category filter | `category_filter` (no caller today) | *none* | `accent`, `bg_card`, `text_on_accent`, `badge_radius`, `small_size` |
| Stat card | `stat_card` | page-local `.stat-card` (`settings.html`) | card tokens + `success`, `danger`, `small_size`, `heading_size` |
| Page frame | `page_frame` (the card padding); most pages' own `CentralPanel` frame with a 16-point margin (Notes, Tasks, Calendar) | `.hos-page` (16 px, `--page-margin`) and `.hos-page.dense` (the card padding) (`web/shared/theme.css`, 2026-12-20; the Widget Playground); page-local `.container` still in several pages. It paints no ground: the website keeps its own | `bg_panel` (app only), `card_padding` |
| Single-column page (2026-12-23) | `widgets::single_column::scroll` | `.hos-page.column` (`web/shared/theme.css`) | `column_width`. A page that is one column of reading or settings: the whole page, title and badge with it, in the middle of what the corner menus leave, never wider than `column_width`, filling a narrow window. No page sets a width or a margin of its own for this. Which pages, and why the others are not: `docs/PAGES.md`, "Single-column pages" (measured by `single_column_tests.rs` and `single-column-web.test.js`) |
| Sidebar frame | `sidebar_frame` | `.sidebar` | `bg_sidebar`, `panel_margin` |
| Subsection header | `subsection_header` | `.settings-group-title`, an `h2` above its `.hos-card` with a 4 px tick in the section's colour (`settings.html`, 2026-12-20) | `font_size_heading`, the section's colour, `spacing_lg`, `spacing_sm` |
| Section header | `section_header` | `.hos-section-header` (`web/shared/theme.css`, 2026-12-19; shown on `/widgets`) (a page's `h2` looks the same since 2026-12-19); page-local `.section-heading` still in `donate.html` | `heading_size`, `text_primary`, `section_gap`, `row_gap` |
| Themed separator | `themed_separator` | `<hr>` | `section_gap` |
| Modal | `widgets::dialog::dialog` / `dialog_anchored` | `.hos-help-backdrop` + `.hos-help-modal` | `bg_modal`, `bg_card`, `border`, `border_radius_lg`, `card_padding`, `modal_width` |
| Popup (2026-12-19) | `egui::Frame::popup` on a `layers::area` (the chat's DMs cog menu, `left_panel.rs`) | `.hos-popup`, `.hos-popup-title`, an `<hr>` in it (`web/shared/theme.css`; placed by its caller) | `bg_secondary`, `border`, `font_size_body`, `text_primary`, egui's own menu margin, corner and popup shadow (`--popup-*`) |
| Pop-up notice (2026-12-23) | `widgets::draw_toasts` (`src/gui/widgets/toasts.rs`), fed by `GuiState::toast` (2.6 s; an error 12 s) and `GuiState::notice` (12 s, one to read): from under the bell with the four corners, else from the bottom middle; long ones wrapped under the bar; takes no click (navigation-redesign.md 13.27) | `hosNotice(words, kind)` in `web/shared/notices.js`, the same places, times and look. Never the browser's own `alert()` (a test holds it at none) | `success`, `accent` or `danger` for the edge and the icon, mixed into `bg_primary` for the piece in the bar, `bg_card` for a box; `text_strong` and `text_primary`; `font_size_body`, `border_radius` |
| Press-and-hold button (2026-12-19; one press runs it when Settings says "Press once instead of holding", `widgets::held_on`) | `chat.rs` `hold_to_confirm_button` (the icon-sized pinwheel: `widgets::hold_to_confirm`) | `.hos-hold` with `.hold-ring`, `.hold-idle`, `.hold-held` (`web/shared/theme.css`), driven by `holdToConfirm` (`web/shared/hold-confirm.js`) | `bg_card`, `border`, `danger`, `text_primary`, `font_size_small`, `border_radius` |
| Help button (`?`) | `widgets::help_modal::help_button` (see below) | `.hos-help-btn` | `border`, `text_muted`, `accent` |
| Help modal | `widgets::help_modal::draw`, drawn over every page each frame | the help modal in `web/shared/shell.js` (`window.hosHelp`) | same as modal |
| Quest card and chain window (2026-10-30) | `pages/quests.rs` (`active_card`, `step_meter`, `now_block`) and `pages/quests/chain_window.rs` on `widgets::dialog::dialog_scrolling` | none: the website has no quests | `bg_card`, `border`, `accent` (and its faint tint), `success`, `slider_track`, `text_muted` for what is not reached, `border_radius(_lg)`, spacing. The learn-by-doing chains are the Tasks page's suggested cards on both apps, a pattern of their own, each with its `purpose` line and, on a step with a written how-to, Open the how-to (`tasks.suggested_how_to`) |
| Panes (2026-10-19) | `widgets::panes::{arrange_for, show}` | the website's Files page (`web/pages/files-panes.js`), its places too (2026-10-19) | `bg_card`, `border`, `border_radius`, `accent`, `spacing_sm/md/lg` |
| Waveform and sound player (2026-10-19) | `widgets::waveform::show`, `widgets::sound_view::SoundView` | the browser's `<audio>` | `bg_tertiary`, `accent`, `text_muted`, `text_primary`, `border`, `border_radius`, `spacing_xs/sm`, `font_size_small`, `button_height` |
| Video in a chat message, and its place and volume bar (2026-11-06) | `pages/chat/inline_video.rs` (`draw_in_card`: the picture box with a drawn Play mark, the seek bar, Play or Pause, the time, Mute, the volume, Full window) on `widgets::video_view::{VideoView, track_bar}` (a plain bar: no gradient and no animated ring, so a paused row asks for no repaint) | the browser's own `<video controls>` in the chat's file card (`web/chat/app.js` `fileCardHtml`) | `bg_primary` (the picture box), `bg_card`, `border`, `text_primary`, `text_secondary`, `text_muted`, `danger`, `accent`, `slider_track`, `slider_track_height`, `slider_thumb_radius`, `spacing_xs/sm/md`, `font_size_small`, `button_height` |
| A page with nothing in it yet (2027-01-01) | `widgets::empty_page::show`: a picture, the words, one button; true when it is pressed | `hosEmptyPage`, `.hos-empty` | `text_primary`, `font_size_body`, `accent` |
| Cover slot, thin bar, choice pills, fixed table cell (2026-10-19) | `widgets::cover_tile::{paint_cover, paint_cover_without_letter, thin_bar, choice_pills, fixed_cell}`; an empty title paints the plain panel alone (a name is drawn once: on the cover, or under a picture) | the website's Apps page's plain covers (`apps-app.js`, 2026-10-20) | `bg_tertiary`, `bg_card`, `text_primary`, `text_strong`, `border`, `slider_track`, `accent`, `text_on_accent`, `bg_secondary`, `pill_radius`, spacing |
| Library shelf (2026-10-19) | `widgets::shelf::{toolbar, grid, tile_frame, list_headings, list_row, details_panel, section_heading, facts}`; a tile's card margin is `spacing_xs` plus a pixel (the Apps page's short tiles) | the website's Apps page (`apps-app.js`, 2026-10-20) | `bg_card`, `border`, `accent`, `accent_hover`, `row_stripe`, `border_radius(_lg)`, spacing |
| Tinted section, six colours (2026-10-17; cyan, magenta, yellow 2026-10-19) | `widgets::tint_section::{show, color, edge, Tint}`: Red, Green, Blue (the chat sidebar's `dm_bg`, `group_bg`, `server_bg`, edged in `nav_legacy_*`) and Cyan, Magenta, Yellow (`section_cyan_bg`/`section_cyan` and kin). A section always carries its name too: never the colour alone | `.tint-section` (`tint-red/green/blue`); `--section-cyan(-bg)` and kin in `theme.css` | the tokens named |
| An icon by name, or by page (2026-10-19; one drawing for both apps since 2026-12-23) | `widgets::icons::named(name)` and `nav_icon(page)`, each an `Icon` to `.paint(painter, rect, colour)`. The drawings are `data/gui/icons/<name>.svg` (its README says what a file may hold), drawn by `widgets::icons::pictures` at the exact pixels; a new icon is a new file, then `node scripts/gen-icons.js`. The `paint_*` functions draw their file too, and their own shapes only where there is none. How they look (thickness, border, fade, glow, shadow) is the theme's and never the caller's: Theme > Icons, `widgets::icons::look` | `hosIcon(name, size)` in `web/shared/icons.js`, written from the same files; `hosIconLook` there lays the person's look over them all | the colour given, and `theme.ron` `icons` |
| Card grid and a card's parts (2026-10-30) | `widgets::cards::{Grid, status_badge, plain_badge, gauge, fold, clamped, prose, readable, group_heading, detail_heading, columns_for}`: cards in rows that fill the width (as many to a row as fit at a minimum width, the cards of a row one height; a cell's place fixed by its index, so opening a fold never moves another card), and `Grid::show_with_details`, where a card's opened long words draw in a panel the grid's width under its row (so they read at a comfortable width and never stretch the cards beside it); a word in a tinted pill, a have-of-need bar, a small "How this is worked out" line, words cut to a few lines with the whole on hover. The Home page first | `.card-grid` (dense flow) + `.card-cell`, `.card-detail` (a whole row after its card, opened by a `.fold-btn` with `aria-expanded`), `.status-badge.tone-*`, `.gauge`, `.fold` (a `<details>`), `.clamp-2/3` in `web/shared/list-views.css`; the website's Home page | `bg_card`, `border`, `border_radius`, `card_padding`, `pill_radius`, `badge_padding_h/v`, `slider_track` (web `--bg-tertiary`), `success`, `warning`, `danger`, `info`, `accent`, `spacing_xs/sm/md`, `font_size_*` |
| View toggle: Table or Cards (2026-10-30) | `widgets::view_toggle::{show, remembered, set_remembered, ListView}`: two joined segments, each a painted picture and its word (`common.view_table`, `common.view_cards`, hints by key), the choice kept per list while the app runs; with `widgets::data_table::{show, Column, text_cell, dot, widths}`, a compact striped table whose columns share the width by weight, none under its minimum (it scrolls sideways past that). The Home page's animals and ideal loops | `HosViewToggle.render` (`web/shared/view-toggle.js`, the choice kept per list on the device) + `.view-toggle`, `.data-table` in `web/shared/list-views.css`; the website's Home page's loops | `bg_secondary`, `bg_tertiary`, `accent`, `text_on_accent`, `text_primary`, `text_secondary`, `border`, `pill_radius`, `compact_button_height`, `row_stripe`, `row_height`, `status_dot_size`, `spacing_*`, `font_size_small` |
| The dashboard's widgets (2026-12-18, Your home; docs/design/companion-play.md, "The dashboard") | `widgets::stat_tile::{show, Stat}`: a tile that says how one thing stands (a picture, its name, one headline figure, its state in words in its colour, a bar of that colour along its top), the whole tile one button that goes to the thing's widget. `widgets::tile_grid::{show, Tile, across, tile_size}`: a grid of square tiles, one per place of something (a tower's cups, a bed's plots, a rack's shelves), each its picture, a fill for how far along, an edge for a state, as many across as the data says when they fit (else as many as fit; never under the finger's 44 points on a phone), a hover card and a selection the caller keeps. `widgets::stacked_bar::{show, widths, Part}`: shares of one whole as one bar with a legend of each part's name and count. `widgets::level::{show, share, Shape}`: how full a tank or a battery is, as its picture. `widgets::band_bar::{show, place, inside}`: a reading on its scale with its good band drawn under it. Words beside each say what the colours say | *none yet*: the website mirrors Your home in rung 12 of companion-play.md, and these get their CSS twins with it | `bg_card`, `bg_tertiary`, `border`, `border_radius`, `card_padding`, `accent`, `slider_track`, `text_primary`, `text_secondary`, `text_strong`, `hover_over`, `hover_stroke`, `font_size_small`, `font_size_body`, `font_size_heading`, `font_size_title`, `spacing_xs`, `spacing_sm`, `spacing_md`, and the state colours the caller passes (`success`, `warning`, `danger`, `info`) |
| A flow chart and a line graph (2026-12-18, Your home's power, water and air, which took in the Ship status page; docs/design/companion-play.md, "The dashboard") | `widgets::flow::{show, End, thicknesses}`: where an amount comes from and goes (a Sankey diagram): the sources in a column on the left, the middle (the home) one bar in the centre as tall as the larger side, the sinks on the right, each end a bar with its name and amount beside it and a band as wide as its share, eased so it leaves and arrives level; each end at least as tall as its words and two points of band, so names never overlap and a small flow beside a large one still shows. `widgets::line_graph::{show, legend, Graph, Line, value_range, thinned}`: readings over time as lines, the oldest at the left and now at the right with the span in words under it, three values marked up the side, from 0 or from the lowest; pointing marks a moment and gives each line's value then; thousands of points keep each pixel column's lowest and highest, so a spike still shows; the legend under it names each line and its newest value. `view_toggle::Picture::None` gives the toggle's segments a word alone (a span of time), and every segment is a finger's size on a phone. Your home first | none yet: Your home has no website page (companion play rung 12 brings both) | `bg_card`, `border`, `slider_track`, `text_primary`, `text_secondary`, `text_muted`, the colours the caller passes (theme tokens), `spacing_*`, `touch_target`, `font_size_body`, `font_size_small` |
| A price over time (2027-01-01, docs/design/price-chart.md; on the Theme page with a made-up price) | `widgets::candle_chart::{show, Chart, Look}`: candles or a line by choice, the price of one or the value of all, what was traded under it, closer and further by buttons, keys, wheel and two fingers, a drag through the time, and one candle read out in words; hollow where the price ended higher and filled where lower, in one color; what is not known is hatched and never crossed by a line. The page keeps the `Look`; the sums are `humanity_protocol::candles` | `candleChart({ label, money, coins, ask })` (`web/shared/candle-chart.js`, a module) + `web/shared/candle-chart.css`, the joined buttons from `web/shared/list-views.css` | `chart_1`, `bg_card`, `text_primary`, `text_secondary`, `text_muted`, `border_focus`, `font_size_small`, `spacing_*` |
| A few lines of readings that each count, one for a month say (2027-01-01, the Money part's income month by month; docs/design/money-page.md) | `widgets::named_lines::{show, Lines, Line, round_top, step_under, apart}`: every reading has a mark of its line's own shape, each line is named at its right end (names that would stand on each other move apart, a thin line leading to them), a month with no reading breaks the line, and pointing says every line's value there. For thousands of readings of the last hours, `widgets::line_graph`; the two share the lines across | `namedLines({ label, lines, valueWords, under, told })` (`web/shared/named-lines.js`, styles in `money-view.css`): the same shapes, steps and places; it draws itself again when its width changes | `chart_1` to `chart_8`, `text_primary`, `text_muted`, `bg_card` |
| Characters past a limit (2026-10-24) | `widgets::over_limit::{layouter, count, layout_job, over_from}`: a `TextEdit` layouter drawing every character past the limit in the danger colour on the danger background, and its "312 / 280" count. A SOFT limit, for a field whose limit a server enforces: what is over shows and Save says to shorten it, where `char_limit` would cut a paste without a word. The chat's message box, the in-world chat panel's (one line) and the Profile page's bio | `hosOverLimit(input, limit)` (`web/shared/over-limit.js`, a mirror layer behind the box) + `web/shared/over-limit.css`; the chat's message box and the profile page's bio | `danger`, `danger_bg`, `warning`, `text_muted` |
| The bottom strip: the unfinished-software warning (2026-10-30) | `gui::bottom_strip::draw` (`src/gui/bottom_strip.rs`, app chrome rather than a widget: `engine/frame_ui_run.rs` draws it on every page but the first-person world, before the page, the warning outermost and the update line above it (the chat footer above them from 2026-11-15 to 2026-12-18, replaced by the chat box, `src/gui/chat_box.rs`, standing on the strip at the right); `docs/design/app-bottom-strip.md`) | `#hos-wip-strip.hos-wip-strip` built by `web/shared/shell.js` (`wipStrip`), the footer standing on it through `--hos-wip-h`, `.hos-bottom-spacer` ending every page (its height `--hos-bottom-h`, the strip's and the open footer's room, 2026-12-20) | `warning_bg`, `warning`, `text_primary`, `text_muted`, `accent` (its glossary word), `font_size_small` |
| The chat button and the chat box (2026-12-18; the notice bell and its panel from 2026-10-31) | `widgets::chat_button::{chat_button, count_text, label_with, paint_dot, paint_pill}` (a square button with the chat icon, `icons::paint_chat`, the count of notices not opened yet in a pill on its corner: nothing, the number, then "99+"; with none, the accent dot for a conversation unread; with the four corners it is the bottom right corner itself, `pages/menu/corners.rs`, 13.38); the box is app chrome, `gui::chat_box::{button, draw}` (the Chat page's own rows and composer in a box at the bottom right, its top-left corner the button that closes it; docs/design/navigation-redesign.md 13.17); the notices are a place in the chat, `pages::chat::notices` (docs/design/notifications.md section 3); with the four corners the count is on the bell beside the language button, in two numbers, from people and from the game, and the bell opens the chat at the Notices (`src/gui/pages/menu/bell.rs`, 13.28 and 13.32) | `.hos-chat-btn` + `.hos-chat-pill` / `.hos-chat-dot`, `.hos-corner` (`data-chat-kind="corner"`), `.hos-band-bell`, `.hos-chat-box` in `web/shared/shell.js` ("The chat button and the chat box", the Chat page itself in a frame); `.unified-notices-row`, `.notices-view` / `.notice-entry` in `web/chat/layout.css`, drawn by `web/chat/chat-notify.js` | `bg_secondary`, `border`, `border_radius`, `text_muted`, `text_primary`, `accent` + `text_on_accent` while open, `danger` + `Theme::ink_on` for the pill (web `--text-on-accent`), `realm_chat` (the band, the box's edge and its inner tint with the corners), `bg_card`, `font_size_small` |
| A link's mark on one tile (2026-11-29) | `widgets::logo_tile::show` (`src/gui/widgets/logo_tile.rs`): a site's real logo (its Simple Icons file in `assets/icons/brands/`, drawn by resvg in the brand's own colour on the tile's colour) or a neutral icon from `icons::social` on a theme tile, every one the sites file's `logo_tile` (36 points square, the mark 30 in its middle), so every mark on a row is one size on both apps; the site's name, or why there is no logo, as its hover and accessible name. Which mark: `humanity_protocol::profile_links::mark`. The Profile page's Social links, the Streaming list, the profile card | `HosProfileLinks.tileHtml` (`web/shared/profile-links.js`) + `.logo-tile` / `.logo-tile-neutral` in `web/shared/logo-tile.css`; the website's Profile page and chat profile card | `border_radius` (capped at twice the padding), `bg_tertiary`, `border`, `text_secondary` for the neutral tile; a logo's colours and the sizes are data in `data/social/sites.json`, never tokens (Tokens, above) |
| A control that cannot be used here, and says why (2026-12-10) | `widgets::unavailable::show(ui, theme, name, words, reason, size, Look::Button \| Look::Row { indent })` (`src/gui/widgets/unavailable.rs`): the control stays in its place greyed, a lock before its words and an arrow after them, never left out; it opens in place, the reason written under its words, while the pointer is over it, after a tap or a click until the next one, and while the keyboard is on it; a screen reader hears the words and the reason together; pressing it never does the thing. The reason is what the hardware-notice rule asks for (what it needs, what works instead). `Look::Row` sits in a list (the lock in the icon column, no box until pointed at). The title screen's Enter World and Characters where the 3D world cannot run (operator, 2026-12-10: "grey out the button ... then on tap on phone or mouse over on pc it expands to display the text as to why it is disabled") | `.btn-unavailable` (+ `.btn-unavailable-row`) in `web/shared/unavailable.css`, CSS only: open on hover, on focus (a tap gives it), and while `aria-expanded="true"`, the reason its `aria-describedby`; shown on the Widget Playground | `bg_secondary`, `bg_tertiary`, `border`, `border_radius`, `text_muted`, `text_secondary`, `nav_icon_size`, `button_padding_h`, `button_pad_y`, `spacing_sm/md`, `font_size_body`, `touch_target` on a phone |
| What the blockchain says about a coin (2026-12-22) | `widgets::coin_facts::coin_facts(ui, theme, &report)` (`src/gui/widgets/coin_facts.rs`): a server's report of a coin, drawn whole: any notice first, the coin's short name over its address, each question with its answer, its list, an address to copy where there is one (2026-12-23) and what it means, then when it was read and what that cannot tell. No colour for good or bad. "Check a coin" on the Donate page ([coin-check.md](https://github.com/Shaostoul/Humanity/blob/main/docs/design/coin-check.md)) | `CoinFacts.draw(box, report)` and `CoinFacts.ask(address)` (`web/shared/coin-facts.js`), `.coin-facts` (`web/shared/coin-facts.css`) | the text colours, `font_size_body`, `font_size_heading`, `spacing_sm` |
| Marked words in text (2026-12-08) | `widgets::marked_text::{marked_text, job}` (`src/gui/widgets/marked_text.rs`): text with byte ranges washed in the accent (the words a search found), emoji as pictures; a range off a character edge is skipped, never trusted. The chat's search results (`pages/chat/search_dialog.rs`) | `<mark class="hos-mark">` in `web/chat/modals.css`; the chat's search results (`web/chat/chat-local-search.js`) | `accent` at 35% behind the word, `text_primary` on it |
| Lay out only what is on screen (2026-10-31) | `widgets::offscreen` (`src/gui/widgets/offscreen.rs`): a block of a long list (a group, a row of tiles) wholly outside its scroll area's view is not laid out and takes the space it took last time, keyed by everything that decides its size, so a list costs what is on screen and not what exists (infinite-of-x). Never skips while a widget holds keyboard focus; obeys the Dev page's "Turn off all reuse". Use it for any list that can grow without bound. The Avatar page's Garden section | none: the website lists are short or paged | none (it draws nothing itself) |
| **Two pictures and a line** (2027-01-01) | `before_after::{show, show_kept, Side}`: how it is at the left of a line, how it would be at its right; the line is dragged, pressed to, or moved by the arrow keys | `.hos-before-after` (`lively.js` wires it; an `<input type="range">` underneath) | `bg_primary`, `text_strong`, `accent`, `border_radius_lg`, `spacing_sm` |
| **A setting tried out** | `setting_preview::{show, Ask}`: the line above over the world the person stands in ("Lively controls") | the shipped pictures in `.hos-before-after` | as above, `text_secondary` |
| **Picture cards** | `picture_cards::{show, pick, press, Card}`: choose by looking (`pick` also tells when the chosen one is pressed again; `press` draws them as buttons); the picture grows a little under the pointer and light follows it | `.hos-picture-cards` with `.hos-picture-card`, a radio button in each, or buttons (`aria-pressed` marks the chosen one) | `bg_card`, `border`, `accent`, `text_strong`, `text_secondary` |
| **Slider with marks** | `marked_slider::{show, Look, Mark}`: named places the knob holds on to, one of them the best, the value in a bubble | `.hos-marked-slider` with a `<datalist>` | `slider_track`, `accent`, `text_strong`, `text_secondary` |
| **Dial** | `dial::{show, Look}`: three quarters of a turn, or round and round | `.hos-dial` (`data-round`) | `bg_card`, `slider_track`, `accent`, `text_strong`, `text_secondary` |
| **Swatches** | `swatches::{show, Swatch}`: colors to press, the last square for any other | `.hos-swatches` | `border`, `text_strong`, `bg_primary` |
| **Sound level** | `sound_meter::show`: up at once, down softly, the loudest held for a second | `canvas.hos-sound-meter`, `HosLively.meter` | `slider_track`, `success`, `warning`, `danger` |
| **Ring that fills** | `ring::show`: how much is done, its words in the middle; it glows once when it is full | `.hos-ring`, `HosLively.ring` | `slider_track`, the color given, `success` |
| **A field to try the mouse speed in** | `look_field::{show, Look}`: press and hold, and it turns as far under the mouse as the game does, with a little land round it and a ring to bring to the cross; the engine gives it the mouse's own counts (`look_field::moved`) | none: the website has no game to look round in | `bg_card`, `info`, `success`, `accent`, `text_strong`, `border` |
| **Small touches** | `touches::{lit_card, done_glow, counted, heading_ground}`: light that follows the pointer over a card, a glow when something is done, a number that counts up, a quiet ground behind a heading | `.hos-lit`, `HosLively.done`, `HosLively.count`, `.hos-heading-ground` | `accent`, `info`, `success`, `text_strong`, `bg_card`, `border` |

### Widgets planned but not yet shared

- **Confirmation dialog** (replaces `window.confirm()` web and `modal_dialog` with Confirm/Cancel in native).
- **Context menu** (color-coded sections for role-based actions).
- **Inline tooltip** (hover-triggered, web has it partially in `shell.js`).

### Web-only (marked explicitly, for now)

- Compact mode toggle (web uses `[data-compact]` attribute to reduce spacing scale).
- Light theme (`[data-theme="light"]`).
- Accessibility overrides (high contrast, reduced motion). The desktop has
  related switches of its own but no twin of these: Theme > Movement (the theme's
  `animations_enabled` master switch) and a first-person Reduce motion that keeps the camera off the
  drawn head (`config.rs` `reduce_motion`, 2026-11-10); high contrast is one of its ready-made themes. Colours for
  color-blind eyes are in both apps, on the Theme page (checked against the code 2026-12-23).
- Service worker integration.

These do not need native equivalents until there is a clear user benefit. When one is requested, it promotes to the shared list.

## Lively controls (2027-01-01)

The operator: "For some stuff is there any way to show a live preview for settings that it is appropriate for? Also, we
can use a larger variety of widgets that could make the pages more appealing. ... We like simple and clean but, not
bland." All of them side by side: the app's Testing page, Controls (`src/gui/pages/testing/controls.rs`), and the
website's `/widgets`.

**Three rules, held by `src/gui/widgets/lively.rs` (the app) and `web/shared/lively.css` with `lively.js` (the website):**

1. Nothing moves by itself. Each movement answers a hand, or says that something is done, and ends within half a second
   (a glow when something is done: about one, once). Nothing moves while one reads.
2. Nothing flashes. Light swells and goes, once.
3. With Reduce motion on, or Movement off on the Theme page, everything is at once where it is going. In the app ask
   `lively::moves`, or use `lively::toward` and `lively::eased`, which do.

Every color is a theme token, every word and hint a key. Each says its name, its kind and its value to a screen reader,
shows where the keyboard is, and is worked with the arrow keys, Home and End. The mouse's wheel changes none of them: a
page scrolled over them stays as it was.

The plain slider and the checkbox every page uses (`custom_slider`, `custom_checkbox`) keep their look and have a little of
this since 2027-01-01: a soft light round the knob a hand is on, Home and End, and a tick that is drawn into its box. The
slider's rainbow edge is the one thing that moves by itself; with Reduce motion on, or Movement off, it now stands still.

### Which one for what

| To choose... | Use | Not |
|---|---|---|
| between looks that differ to the eye | picture cards | a list of words |
| one of two to five short words | the switch that glides (`view_toggle::show_choices`) | a dropdown |
| an amount with places that mean something | the slider with marks | a bare slider |
| an amount one turns by feel, a time of day, a direction | a dial, at most three on a page | a dial for an exact number |
| a color | swatches, with the last square for any color | a color picker alone |
| and to show how much is done | the ring, when it is one thing; a bar in a list | both |

### A setting shown before it is chosen

`setting_preview::show(ui, theme, state, width, &Ask { change, now, other })` shows the world the person stands in,
as their settings are and as they would be with `change` (settings by their names in config.json), a line between.

- **It is the game's own frame, not a model of one.** While the page shows it, `src/engine/setting_preview.rs` draws the
  world behind the page for some twenty frames each way, keeps a picture of both, draws it as it is once more, and stops. So any setting the
  drawing reads can be shown: add its name to `lendable!` in `src/gui/widgets/setting_preview.rs`.
- **The person's settings are never changed by it.** The other choice is lent to the drawing and taken back before the
  page is drawn; a save meanwhile keeps their own.
- **Cost.** Nothing before and after. While it draws, each frame costs what a frame of the game costs there. Measured
  2027-01-01 on Main Street by day on the highest graphics (RTX 4070, 2560x1387, 50 to 57 ms a frame): both pictures are
  there after 2.3 to 2.9 s, for plants and how far you see after 6.3 to 6.8 s, and the third drawing takes half as long
  again. Several on one page are drawn one after the other. What one took is in the log (`[SettingPreview]`).
- **Why a third time.** A place is never twice the same: grass sways, steam rises, the computer does something else. What the
  first and the third drawing differ by is the place's own doing, and only what goes beyond it is the setting's.
- **Frames a second.** Under the two pictures it says about how many frames a second each way would give here: a frame's
  work on the processor or on the graphics card, whichever is longer, the middle one of the last half of the frames.
  Where the two times of now are further from each other than the other way is from them, it says that both run about
  equally fast. Where the card has no timers it says nothing. `Shown::speed` has it, for a page that wants it in other words.
- **Where the two look the same** from where the person stands, it says so: when no more than twice as many pieces of the
  picture (16 by 16 dots, by their color) differ as between the two drawings of now. In a close-up the pieces are compared by
  how sharp they are, since smooth edges change single dots and no color. Where no world is loaded, the pictures
  `data/gui/pictures/settings/<setting>/<choice>.webp` stand in, and it says so too.
- How many frames, which settings need more, and which are shown dot for dot, twice as large (smooth edges):
  `data/gui/setting_previews.ron`.
- The website has no world to draw: it shows the shipped pictures in `.hos-before-after`.

## The universal button (v0.113.0)

Every button across the app, chat back-arrows, marketplace Buy, settings Cancel, governance Vote, recovery Approve, the entire desktop nav, even the small inline `+ Create Channel` ghost links, should go through `widgets::Button`. **One source of truth.** Edit the builder once, every site updates.

```rust
use crate::gui::widgets::{self, Button, ButtonSize, ButtonVariant};

// Five variant shortcuts:
Button::primary("Save").show(ui, theme);
Button::secondary("Cancel").show(ui, theme);
Button::danger("Delete").show(ui, theme);
Button::success("Confirm").show(ui, theme);
Button::ghost("\u{2190} Back").show(ui, theme);  // transparent, used for nav

// Modifiers (any combination):
Button::primary("Sign in").icon("\u{1F511}").full_width().show(ui, theme);
Button::secondary("Submit").size(ButtonSize::Large).show(ui, theme);
Button::danger("Delete").icon("\u{1F5D1}").disabled(no_selection).show(ui, theme);
Button::icon_only("\u{2699}").tooltip("Settings").show(ui, theme);
Button::primary("Save").icon_trailing("\u{2192}").show(ui, theme);
```

**Five variants:**
- `Primary`, filled accent, primary CTA
- `Secondary`, outlined, secondary action
- `Danger`, red filled, destructive
- `Success`, green filled, confirm
- `Ghost`, transparent, inline links / nav back / icon-only

**Three sizes:** `Small`, `Medium` (default), `Large`, drives both font size and min-height from theme tokens.

**Under the pointer** every variant takes the hover tokens' fill over its own and their outline round
it (2026-12-17, Tokens above). egui keeps a button's explicit fill and stroke whatever the pointer
does, so `show` picks the fill from the response egui already holds for the id the button is about to
take, and draws the outline from the button's own response.

**A line is the theme's one line (2026-12-23, theme-page.md).** In the app a line round a box or between things is
`theme::LINE` wide in `Theme::border`, and a control's edge is in one of the theme's edge colours: `gui/theme/drawing.rs`
knows them by that and draws them as thick, dashed, faded or glowing as the person chose. On the website write
`border: var(--line)`, or `var(--line-edge) var(--line-style) <colour>` for a control's edge (`web/shared/theme.css`), and
`font-weight: var(--text-weight)` for the everyday weight; `theme-page-web.test.js` refuses a line with a width of its own.

**No literal colors, no magic numbers.** All styling derives from `Theme`. Want different button corners app-wide? Edit `border_radius` in `data/gui/theme.ron`. Want all primaries to be tighter? Adjust `button_height`. Settings-page theming works for free.

**Icon support** is unicode glyphs in the `label` text run (e.g., `\u{2190}` for `←`, `\u{2699}` for `⚙`). For drawn icons, compose your own horizontal layout using `widgets::icons::named(name)`.

**Backward compatibility:** the older free functions `primary_button(ui, theme, "Save")`, `secondary_button(...)`, `danger_button(...)`, `btn_primary(...)`, etc. are preserved as thin wrappers and will keep working forever. New code should prefer `Button::primary("Save").show(ui, theme)` for the more flexible builder API. The duplication that previously existed between `widgets/mod.rs` and `widgets/button.rs` is gone, there's one definition now.

## How to add a new widget

1. **Start in native.** Write the widget in `src/gui/widgets/` using only `Theme` fields. No literal colors, no magic numbers.
2. **Add any new tokens** to `data/gui/theme.ron` and `src/gui/theme.rs` (struct field + default function).
3. **Regenerate `theme.css`** by running `node scripts/gen-theme-css.js`.
4. **Implement the web version** in CSS using the generated variables. Match the visual signature from native.
5. **Document it** by adding a row to the component registry table above.
6. **Use it** on at least one page in each UI before considering it shipped.

## How to add a new help topic

Help topics live in `data/help/topics.json`. Both UIs read from the same file.

```json
{
  "version": 1,
  "topics": {
    "my-topic-id": {
      "title": "What this is",
      "body": [
        "First paragraph.",
        "Second paragraph. Use <strong>tags</strong> for emphasis on web.",
        "Third paragraph."
      ]
    }
  }
}
```

**Web** consumes this via `window.hosHelp.show('my-topic-id')` and the `[data-help-id="my-topic-id"]` attribute on any button.

**Native** consumes via `src/gui/widgets/help_modal.rs`: the registry is loaded at start (`engine/engine_boot.rs`) and `help_modal::draw` runs over every page each frame (`engine/frame_ui_run.rs`), showing `gui_state.active_help_topic`. Checked 2026-12-11: `data/help/topics.json` has 14 topics (the "real-sim" topic, which described the removed Real/Sim toggle, was deleted that day), and its `pages` map (a website address such as `/chat` to a list of topic ids) decides which topics belong to which page on BOTH apps. The desktop finds a page's list by its `GuiPage` name turned into an address (`Chat` to `/chat`), or through the file's `native_pages` map when the name is not the address (`HowTo` to `/how-to`, `Library` to `/accord`); the keys panel ("?" at the top right) and the Menu page's Help chapter show that list (`HelpRegistry::topics_for_page`). The `help_button` beside a control is called only by the Studio page today (`pages/studio.rs`, four topics).

To add a help button next to any UI element:

- **Web:** `<button class="hos-help-btn" data-help-id="my-topic-id" aria-label="Help">?</button>`
- **Native:** call `widgets::help_modal::help_button(ui, theme, "my-topic-id", &mut gui_state.active_help_topic)`.

## How to add a new page

1. **Check existing pages first.** If there is an overlap, enhance the existing page instead.
2. **Check `docs/FEATURES.md`.** If the feature is listed, do not rebuild it.
3. **Create native page first:** add a file under `src/gui/pages/` (declared in `src/gui/pages/mod.rs`), add the variant to the `GuiPage` enum in `src/gui/mod.rs`, and register it in `src/gui/dispatch.rs`: its arm in `draw_tool_page`, its id in `page_id`, and its entry in `ALL_PAGES`.
4. **Register state in `GuiState`** for anything the page needs to remember across frames: in the area the page belongs to, one of the structs in `src/gui/areas/` (`state.tools.<field>` for a tool page; the table: [base-service.md](https://github.com/Shaostoul/Humanity/blob/main/docs/design/base-service.md), prep B).
5. **Create web page:** `web/pages/<name>.html` using the generated `theme.css`, sharing copy and structure with the native page. Its script lives in a file (`web/pages/<name>-app.js`), never in a `<script>` block, and its controls say what they do with `data-on-click="..."`, never `onclick` (next section).
6. **Put it in the menu through the data file, never by editing shell.js:** add an entry to its category in `data/gui/navigation.json` (its `page`, the `page_id` from step 3; its `label` and `hint` keys; its `icon`; its `web` address), then run `node scripts/gen-navigation.js`, which rewrites the generated block in `web/shared/shell.js` (a hand edit there is overwritten and fails `scripts/tests/navigation-web.test.js`). The desktop reads the same file. Add its help topics to the `pages` map in `data/help/topics.json`, and register it in `docs/PAGES.md`.
7. **Add to the component registry** if it introduces any new shared widget.
8. **Write its help and list it (CI, since 2026-12-16):** give the page at least one topic in
   `data/help/topics.json` (`scripts/tests/help-topics.test.js` fails on a built page without one, on
   either app), then run `node scripts/gen-every-page.js`, which rewrites the page list in
   `docs/user/every-page.md` from `navigation.json` (CI's `--check` fails on a stale list).

The whole flow, with the frame and the history it hangs on: [gui-architecture.md](https://github.com/Shaostoul/Humanity/blob/main/docs/design/gui-architecture.md), "Adding a page, step by step".

## The web's markup: no inline script (2026-11-20)

The site's Content-Security-Policy (`scripts/nginx/humanity.conf`, and the relay's own for a
self-hosted server) runs only script files from this site: `script-src 'self'`, no
`'unsafe-inline'`, no `'unsafe-eval'`, no outside host. So an injected `<script>` or `onclick`
never runs, and neither would ours; and a `data-on-*` handler runs only when the page itself wrote it. The rules, held by `scripts/tests/inline-script-web.test.js`:

- **No `<script>` block in a page** (JSON-LD data excepted) and no `onclick=`/`onchange=`/... in a
  page or in markup a script builds. A page's code is a file loaded where the block would stand.
- **Handlers are `data-on-<event>="..."` in a page's static HTML**, run by `web/shared/safe-markup.js`,
  which every page with one loads as the FIRST script of its `<head>`. The value is a small call
  language, parsed and never evaluated: calls, string/number/true/false/null arguments, objects and
  lists, and paths from `this` (the element), `event`, `hosOn` (its helpers) or a name the page
  defined on `window` (`showSection('ai')`, `savePref('k', this.checked)`,
  `event.stopPropagation(); open(this.dataset.id)`). A top-level `let` or `const` is not on window;
  anything with an `if` or an `=` is a named function the attribute calls, or one of the helpers
  `hosOn.ifSelf` (a backdrop closing only on itself), `hosOn.onKey`/`onKeyPrevent` (Enter or Space),
  `hosOn.set`, `hosOn.maybe` and `hosOn.byId` (an element by id). A handler never names the
  browser's own globals (`document`, `window`, `location`, storage, `console`, `Math`): those go in
  a named page function.
- **Markup built in script gets its handlers from `hosOn.attr(type, text)`**, never a
  `data-on-*` it writes itself (BUG-331): `'<b ' + hosOn.attr('click', 'openNote(' + hosArg(note.id) + ')') + '>'`.
  It keeps the text inside safe-markup.js under a token fresh for each page load and writes only
  `data-on-click="<token>"`. ONLY handlers the page wrote run: the static ones recorded while the
  parser built the page, and registered tokens. A `data-on-*` slipped in through an unescaped
  innerHTML write does nothing, so stored or relayed text cannot run script that way.
- **Data goes into a handler only through `hosArg(v)`** (a string) **or `hosNum(v)`** (a number).
  A quote in a name stays one string.
- **Text goes into markup through `hosEsc(s)`** (also in safe-markup.js) or the page's own
  `esc`/`escapeHtml`, each escaping `& < > " '`; better, set `textContent`.
  `scripts/tests/inner-html-web.test.js` counts, per file, the markup writes it cannot see are
  escaped, and the count only goes down.
- **No code from strings or other sites**: no `eval`, `new Function`, string timers, or `import()`
  from a CDN (vendor the module under `web/shared/vendor/`).
- Every page loads `/shared/icons.js` itself just before `shell.js`.

`scripts/preview-server.js` sends the same policy with every answer (`--no-csp` leaves it off), so
a violation shows in the preview's console before it reaches the site.

## Migration status (live)

- [x] `data/gui/theme.ron` is the canonical token source.
- [x] `src/gui/theme.rs` loads theme.ron natively.
- [x] `scripts/gen-theme-css.js` generates `web/shared/theme.css` from `theme.ron`.
- [x] Web colour palette aligned with native (one source, regenerated by `just theme`).
- [x] Universal help modal (web).
- [x] Universal help modal (native), `src/gui/widgets/help_modal.rs`.
- [x] Onboarding: no page of its own on either app. Its chains (`data/onboarding/quests.json`) are the
      Tasks page's suggested cards, on the desktop since 2026-10-30 and the website since 2026-12-22.
- [x] Pop-up notices (both: `widgets::draw_toasts`, `web/shared/notices.js`).
- [ ] Confirmation dialog (both).
- [ ] Context menu with role-coloured sections (both).

## Every page must earn its existence (operator principle, 2026-06-30)

HumanityOS has spent a long time getting the GUI right, especially the main menu /
top-level nav that ties every page together (see the "Merged super-tabs" and
"Category-landing pages" sections of `docs/PAGES.md` for the several rounds of nav
consolidation this has already been through). The standing rule going forward: a page
is only justified if it is irreplaceable and unique enough that merging it into
another page would lose something real. This cuts both ways, don't fold a genuinely
distinct page into another just to shrink the nav count, and don't add a new page for
something that's really a section of an existing one. When proposing a new page or a
merge, name specifically what would be lost by the other choice.

## A page with nothing in it yet (2027-01-01)

A newcomer meets Market, Votes and Watch before anybody has put anything in them. Such a page shows ONE PICTURE, TWO
SENTENCES (what the page is good for; that nothing is there yet) and ONE BUTTON for what a person can do about it now:
offer something, propose a vote, stream, listen in the app.

- `widgets::empty_page::show` in the app, `hosEmptyPage` (`web/shared/empty-page.js`, `.hos-empty` in `theme.css`) on
  the website; the pictures are `data/gui/pictures/page_<name>.svg`, the same ones in both.
- Under the button: what the page is for, as up to eight icons with a few words each, and ONE EXAMPLE, in a broken line and
  marked "Example". Both come from `data/gui/empty_pages.json`, by the picture's name; the words are keys of `en.json`.
- Never a made-up entry that looks like a real person's: an example is a thing, with no name, no face and no account.
- It stands only where there is truly nothing. A search that finds nothing, or no connection, says so in a line instead.
- **A button that cannot work on the website is not on the website**, or it says where it works ("Offer something in the
  app").
- A page that is mostly numbers opens with what they are about, as pictures, and has the numbers behind a press: Home plans
  shows one house large with four tanks for its figures, and the sums last (`src/gui/pages/home_plans.rs`, `data/homes/plans.json`), drawn from the files the game builds them
  from by `node scripts/gen-home-pictures.js`. Run that after a change to `data/homes/shipped/` or `data/homes/gardens/`:
  `scripts/tests/home-pictures.test.js` refuses an old picture.

## Page parity (web ↔ native)

The top bar's planned redesign (a Menu page as a table of contents, a breadcrumb, the bell and a
Notifications page, 2026-11-23): `docs/design/navigation-redesign.md`.

**The inventory is not duplicated here any more.** This document used to carry a
hand-maintained list snapshotted at v0.124.0, and by 2026-09 it named three pages
that exist in neither client and two that are no longer native pages at all.

The enforced sources, which cannot drift without failing a build:

- `docs/PAGES.md` is the canonical page registry, and its heading carries the
  live native and web page counts.
- `cargo test --test page_registry_lint` checks every page is registered.
- `cargo test --test page_parity_lint` checks the web and native sets against
  each other and requires a written reason for each deliberate difference.

The RULE still belongs here: when a web feature adds a UI pattern, ask whether
native needs it. If yes, port it before shipping. If no, record why in the
parity lint rather than letting the two silently diverge.

## Verifying the native UI (snapshots + headless interaction)

The native egui UI has two automated verification layers. Both run on the dev host;
the link-free parts also run in CI (`.github/workflows/verify.yml`).

### Snapshots (does it RENDER)

`just snapshots` renders pages to `tests/snapshots/*.png` via an offscreen wgpu
device (`src/gui/ui_snapshots.rs::render_page_png`). Read the PNGs to review layout.
These need a GPU, so they are `#[ignore]`d and run single-threaded.
`HUMANITY_SNAPSHOT_LANG=zh just snapshot tasks` draws the page in another language, into
`tests/snapshots/tasks.zh.png` (never committed): how a translation is checked for clipped buttons.

### Interaction tests (does it WORK)

Rendering is not interactivity: an egui panel can paint yet be un-clickable (the
"shows != works" trap). `ui_snapshots.rs` drives SYNTHETIC pointer input through the
app's own egui with NO GPU, so a click can be asserted in the normal lib-test pass
(`just test-lib`; a bare `cargo test --lib` fails on Windows with LNK1318, CLAUDE.md "Known
gotchas") and in CI:

- `headless_run(screen, frames, build)` runs `build` once per frame, feeding that
  frame's `egui::Event`s, and returns the `Context` to read post-run state.
- A click is the canonical 3-frame sequence: `PointerMoved(pos)`, then
  `PointerButton{pressed:true}`, then `{pressed:false}` in SEPARATE frames (same-frame
  press+release works for a plain `Button` but not for a re-`interact()`ed row).
- Locate a widget by recording its `rect` at layout time behind `#[cfg(test)]` (egui
  has no query-by-content API). See `RECORDED_HEADER_RECTS` + `test_recorded_header_rect`
  in `inventory.rs`, and the worked example `play_container_header_click_toggles_open`.

Two rules this discipline surfaced, worth following for any new clickable widget:

1. **Give a clickable region a STABLE `Id`** (`ui.interact(rect, Id::new(("thing", key)), Sense::click())`),
   not an auto-generated one. A stable Id makes the cross-frame press/release reliably
   attribute to the widget; an auto Id is sequence-dependent and the synthetic click is
   silently dropped. (This is also why the inventory container header got a stable Id.)
2. **A click target that claims `available_width()` can run wider than the screen** in a
   scroll context, so its `rect.center()` may be off-screen. Click a known on-screen
   point on the widget, not blindly its center.
3. **The words on a clickable row, card or area are part of it, not selectable text**
   (2026-12-18). egui labels are selectable by default, and a selectable label takes a press for
   a text selection. A container made clickable (`ui.horizontal(..).response.interact(..)`,
   `ui.vertical(..)`, or `ui.interact(rect, ..)` before its words are drawn) sits UNDER its words
   since egui 0.29, so a press on the words never reaches it: the desktop Donate page's questions
   would not open, nor a note in the Notes list. Set `ui.style_mut().interaction.selectable_labels
   = false` inside the clickable part (or use the shared widget that does). Words beside a control
   that are not on it belong to it: a switch's words flip it (`widgets::toggle`, and `widgets::toggle_beside` in a row of other controls, its box right after its words; until 2026-12-18
   they were selectable, and over the Maps page's map a press on them reached nothing). The other
   way round is a trap too: a clickable card drawn OVER a button inside it leaves the button
   dead. Held for every page by `src/gui/click_trap_tests.rs`, which draws every scene of the
   phone sweep at a desktop's size (1600 x 4000, so a long page is on the screen whole) and
   presses every word and control lying inside a clickable thing (`CLICK_TRAP_LIST=1` prints each
   one and where its press went), and by `widgets/settings_row_tests.rs` for a switch's words.

When you add a new interactive widget, add a click-assert here in the same increment,
the same way a new color token must appear in the Settings editor.

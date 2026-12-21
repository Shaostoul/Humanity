# Words (i18n): every word a person reads, by key, from one file for both apps

**Status (2026-12-11):** built. The word system since 2026-10-22 (the ELI5 mandate; the module
moved from `gui::i18n` into the core crate on 2026-10-31), the glossary marks since 2026-10-23,
hints by key since 2026-10-22, the first run's language step since 2026-12-08. English is complete
(`data/i18n/en.json`, 10,957 words on 2026-12-11); Spanish, French, Japanese and Chinese files exist
with 40 keys each (a few menu and common words, the chat's status words and the first run's
language step), so nearly everything shows in English in those languages today.
**Code:** `crates/humanity-core/src/i18n.rs` (native), `web/shared/i18n.js` and the generated
`web/shared/i18n-en.js` (web), `src/gui/widgets/hint.rs`, `src/gui/widgets/glossary_text.rs`,
`src/gui/glossary.rs`, `web/shared/glossary.js`, `scripts/i18n-add.js`, `scripts/gen-i18n.js`,
`scripts/i18n-web.js`. **Data:** `data/i18n/<code>.json`, `data/glossary.json`.
**Related:** [ui-system.md](ui-system.md) sections "Words", "The glossary on every page" and
"Hints" (the rules for page authors, not repeated here), [gui-architecture.md](gui-architecture.md),
[web-shell.md](web-shell.md), [typography.md](typography.md) (drawing every writing system).

## 1. What it is for

CLAUDE.md's "One word source" rule: every word a person reads comes from `data/i18n/en.json` by key,
every control carries a plain-language hint by key, and a jargon word is marked `[[term]]` for its
glossary card. The operator, 2026-10-22: "let's only focus on English for now but, make sure we prep
for all the other languages." So a translation is data (a new `data/i18n/<code>.json`), never a
code change, and both apps read the same keys, placeholders and marks, so one string serves the
desktop and the website. This document is the implementation: how the files load, how a lookup
falls back, how words are added, and what the ratchet tests count. How to write a page with it is
in ui-system.md.

## 2. How it works

### 2.1 The files

`data/i18n/en.json` is nested JSON; a key is the dotted path to a string
(`{"calculator": {"title": "Calculator"}}` is `calculator.title`). Keys are `<page>.<thing>`, lower
case with underscores; shared words live under `common`. Each file has a `meta` object
(`language`, its own name such as "Español"; `code`; `direction`, `ltr` or `rtl`). Strings may hold
`{{name}}` placeholders and `[[term]]` or `[[shown|term]]` glossary marks. A count has two keys,
`key.one` and `key.other`.

### 2.2 Native: loading and lookup

`crates/humanity-core/src/i18n.rs` builds a catalog once, the first time a word is asked for
(`CATALOG`, a `OnceLock`):

1. **The built-in copies first.** `en`, `es`, `fr`, `ja` and `zh` are compiled into the exe
   (`humanity_core::embedded_data::I18N_EN_JSON` and siblings, `include_str!` of the repo's
   files), so a data folder without `i18n/` still has every word.
2. **The disk file over each.** `data/i18n/<code>.json` from the data folder is absorbed over the
   built-in copy, so an edit or a mod wins, and an older file on disk cannot take away a word the
   exe knows. A missing or unreadable file writes the built-in-copy log line the rigs look for.
3. **Languages that exist only on disk** (a new translation dropped into `data/i18n/`) are added.
4. **English is moved to index 0**, the fallback every lookup ends at.

Each language keeps two maps: the words with marks removed (what `t` returns) and the words as
written (what `t_marked` returns). The language in use is an index (`CURRENT`);
`set_language(code)` changes it and returns false for a code no file provides. `config.rs` applies
the saved `language` field of `config.json` at start (falling back to `en`), Settings > Appearance
has the picker (`pages/settings.rs` `language_picker`, showing each language's coverage from
`i18n::coverage`), and the first run asks before anything else (`pages/title_language.rs`,
preselected from the device's language by `i18n::match_language`).

**The calls** (all in `humanity_core::i18n`; a page writes `use humanity_core::i18n::{t, tf, tn};`):

| Call | Returns |
|---|---|
| `t(key)` | the words, marks removed; the person's language, else English, else the key itself |
| `tf(key, &[("name", &v)])` | `t` with `{{name}}` filled |
| `tn(key, n, vars)` | `key.one` when `n == 1`, else `key.other`, with `{{n}}` set |
| `t_marked(key)` | the words with their `[[term]]` marks, for `widgets::glossary_words` |
| `t_dyn(key)`, `t_marked_dyn(key)` | the same for a key built at run time (`format!("nav.{id}")`); a key no language has is stored once rather than leaked every frame |
| `has(key)`, `language()`, `languages()`, `coverage(code)` | lookups for Settings and tests |

A missing key never panics and never shows blank: it shows the key, which a person can report, and
`tests/i18n_lint.rs` fails the build on any key written in the source that English lacks.

In a test build `set_language` chooses for the calling thread only (`CHOSEN_HERE`), because tests
run side by side in one process and most compare English words.

### 2.3 Web: loading and lookup

`web/shared/i18n-en.js` is generated from en.json by `node scripts/gen-i18n.js` and sets
`window.HOS_I18N_EN` (and `HOS_I18N_LANGUAGES`, every language by its own name), so English is there
the moment a page loads, without a fetch. `web/shared/i18n.js` keeps English as its fallback and
fetches another language from `/data/i18n/<code>.json` (the deploy publishes the tracked JSON files,
[web-shell.md](web-shell.md) 2.6), firing a `languagechange` event when it arrives so a page can
redraw. The choice is kept in `localStorage` `humanity_language`; the shell calls `i18n.load()` on
every page. Any key a language lacks shows the English; a key English lacks shows the key. A page
loads both files itself, at the top of `<body>` before its own scripts, since the copies the shell
adds run too late for a page that builds as it loads ([web-shell.md](web-shell.md) 2.1, BUG-586).

In script: `i18n.t`, `i18n.tn`, `i18n.hint(el, key)`, `i18n.fill(el, key)` (marks become
`<span data-term>`), `i18n.html(key)` (the same as escaped markup), `i18n.apply(root)`,
`i18n.matchLanguage` (the twin of the native `match_language`; both read the cases in
`scripts/tests/fixtures/language-match.json`). In markup: `data-i18n` (the text),
`data-i18n-title`, `-placeholder`, `-aria-label`, `-alt`, `-tip` (the hint), `-tip-title`,
`-content`. A static page keeps its English in the markup so it reads without script, and
`node scripts/i18n-web.js --html-write` rewrites every such element from en.json (`just i18n` runs
both generators).

### 2.4 Adding words

`node scripts/i18n-add.js --json '{"notes":{"title":"Notes"}}'` (or a fragment file). It:

- takes a lock (a directory `en.json.lock` beside the file; one older than 30 seconds is taken
  over as a crashed writer's), because several sessions add words to this checkout at once;
- puts each new key at its sorted place in its group without moving existing lines, so two
  branches adding to one group merge in git without a conflict
  (`scripts/tests/i18n-add-merge.test.js`);
- leaves an existing key with the same words alone and refuses one with different words unless
  `--replace` says the change is meant (two pages would be fighting over one key);
- regenerates `web/shared/i18n-en.js`.

Never write words into en.json by hand while other sessions are active, and never into a UI call.

### 2.5 Glossary marks

A word a newcomer may not know is marked where it is written: `[[relay]]`, or `[[relays|relay]]`
when the shown word differs from the entry. `data/glossary.json` holds the entries (505 terms in
11 categories on 2026-12-11), each with its term, category, definition and an optional link.

- **Native:** `gui::glossary::install` loads the glossary at start (`engine_boot.rs`), and
  `widgets::glossary_words(ui, theme, t_marked("notes.intro"), size, colour)` underlines each
  marked word and shows its card on hover. `widgets::definition_text` names a term directly.
- **Web:** `web/shared/glossary.js`, loaded by the shell on every page, fetches the glossary and
  watches the page for `[data-term]` elements, which `data-i18n`, `i18n.fill` and `i18n.html`
  build from the marks.

Mark the first use in body text, not every button. The rule and the card's behaviour:
ui-system.md, "The glossary on every page".

### 2.6 Hints by key

A hint is a key like any other (`<page>.<thing>_hint`), so it translates with the rest.

- **Native** (`src/gui/widgets/hint.rs`): `.hint("notes.new_hint")` on any `Response`,
  `Button::primary(..).hint(key)`, or `with_hint(ui, key, |ui| ...)` around a helper that returns
  `bool`. The person's hint mode (`HintDisplay`: Full, Hover, Off; Settings > Appearance) is set for
  each frame by `dispatch::draw_tool_page`.
- **Web:** `data-i18n-tip="notes.new_hint"` with `data-tip-desc="<English>"` written out in the
  markup (`just i18n` fills it), shown by `shell.js` on hover and on keyboard focus.

The full table and the exemptions: ui-system.md, "Hints".

## 3. Data and modding

- `data/i18n/<code>.json`: edit any string in Notepad; the desktop reads the files once, at start
  (there is no live reload), and the website on its next page load for languages other than
  English (English on the website needs `node scripts/gen-i18n.js`, because it is the generated
  `i18n-en.js`). A new language is a new file with a `meta` block: it appears in Settings and the
  first-run step with no code change, showing English for every key it has not translated.
- Keep placeholders (`{{name}}`) and marks (`[[term]]`) intact when translating; a mark must name
  a glossary entry (the test in section 5 fails otherwise).
- A key is never renamed casually: code asks for it by its exact name.
- `data/glossary.json`: a new term is a new entry; its words show on both apps.

## 4. Interfaces

- **Callers:** every page and widget (`t`, `tf`, `tn`, `t_marked`, `.hint`), the systems crate's
  notices (the reason the module sits in the core crate), the menu file (`navigation.json` names
  word keys, checked when read), the help topics are NOT keyed yet (section 6).
- **Settings key:** `config.json` `language`; the website's `localStorage` `humanity_language`.
- **The app's own voice in chat** (`src/gui/state_types/app_voice.rs`): a chat line carries the
  app's mark only when it was built from an i18n key written as a literal in the code, so text a
  relay chose can never pose as the app; the website's twin is `appLine(key, args)` in
  `web/chat/app.js`.

## 5. Rules that must stay true (the ratchets)

Each ratchet holds a per-file budget and fails on MORE than the budget (a new word written into
code, a new control without a hint) and on FEWER (asking for the win to be locked in with
`I18N_RATCHET_WRITE=1`).

| Test | What it counts | Budget file |
|---|---|---|
| `tests/i18n_lint.rs` `native_ui_literals_only_shrink` | words written into UI calls per Rust file (`I18N_DUMP=<file>` lists them) | `tests/i18n_literal_budget.txt` |
| `tests/i18n_lint.rs` `every_key_the_code_asks_for_is_in_english` | a key in the source that en.json lacks | none: always zero |
| `scripts/check-held-i18n-keys.js` (2026-12-15) | a key-shaped literal anywhere in Rust code (a `label_key()` fn, a data array, a key another crate returns) that en.json lacks | none: always zero |
| `tests/i18n_lint.rs` `every_language_file_is_a_subset_of_english` | a translation holding a key English no longer has | none |
| `tests/i18n_lint.rs` `native_hint_coverage_only_grows` | controls without a hint per page (`HINT_REPORT=1`) | `tests/hint_budget.txt` |
| `scripts/tests/i18n-web.test.js` | `i18n-en.js` is current; words written into each web file | `scripts/tests/fixtures/i18n-web-budget.txt` |
| `scripts/tests/i18n-before-page-web.test.js` (2026-12-20, BUG-586) | a page script asking for words before the page has loaded `i18n-en.js` then `i18n.js` | none: always zero |
| `scripts/tests/hints-web.test.js` | web controls without a hint, per page | `scripts/tests/fixtures/hint-web-budget.txt` |
| `scripts/tests/glossary-terms.test.js` | a mark naming no entry, a half-written mark, a marked key read without its marks | none |
| `scripts/tests/a11y-web.test.js` | controls without an accessible name and other static WCAG checks | `scripts/tests/fixtures/a11y-web-budget.txt` |
| `tests/terminology_lint.rs` | the retired account words (CLAUDE.md, "Account words") in anything people read | none |

Escape hatches for words that are the same in every language: `// i18n-exempt: <reason>` on a Rust
or script line, `translate="no"` on an HTML element; for a control that explains itself,
`// hint-exempt: <reason>` or `data-no-tip`. `tests/i18n_lint.rs` reads a call by its name, so a
local helper named like a UI call has its string arguments counted (ui-system.md says what to do).

## 6. Limits and known gaps

- **Translations are nearly empty.** The four other languages have about 40 keys each; everything
  else shows in English. Languages with more than two plural forms will need more keys and a
  change to `tn` and `i18n.tn` (the module's own note).
- **No live reload of words** on the desktop: the catalog is built once per run.
- **Help topics are not keyed.** `data/help/topics.json` carries English titles and paragraphs
  directly (with inline HTML for the web), outside the word system and its ratchets.
- `web/shared/i18n.js`'s header still calls itself "the web twin of src/gui/i18n.rs"; the module
  has been `crates/humanity-core/src/i18n.rs` since 2026-10-31.
- Budgets are still above zero for many files: words written into code remain across older pages,
  shrinking as pages are touched.

## 7. What is next

Written: [PRIORITIES.md](../PRIORITIES.md), "TIER 3: UX accessibility (the ELI5 mandate)". Suggestions,
not written plans: key the help topics into en.json so they translate and fall under the ratchet;
correct the stale path in `i18n.js`'s header.

## 8. Where to look

- `crates/humanity-core/src/i18n.rs`: the catalog, `t` and kin, `set_language`, `match_language`.
- `crates/humanity-core/src/embedded_data.rs`: the built-in copies.
- `web/shared/i18n.js`, `web/shared/i18n-en.js` (generated).
- `scripts/i18n-add.js`, `scripts/gen-i18n.js`, `scripts/i18n-web.js` (`--list <file>`,
  `--html-write`).
- `src/gui/widgets/hint.rs`, `src/gui/widgets/glossary_text.rs`, `src/gui/glossary.rs`,
  `web/shared/glossary.js`, `data/glossary.json`.
- `src/gui/pages/title_language.rs` (the first-run step), `src/gui/pages/settings.rs`
  `language_picker`.
- Tests: `tests/i18n_lint.rs`, `tests/terminology_lint.rs`, `scripts/tests/i18n-web.test.js`,
  `hints-web.test.js`, `glossary-terms.test.js`, `a11y-web.test.js`, `i18n-add-merge.test.js`.

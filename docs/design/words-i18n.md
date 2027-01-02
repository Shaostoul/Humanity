# Words (i18n): every word a person reads, by key, from one file for both apps

**Status (2026-12-21):** built. The word system since 2026-10-22 (the ELI5 mandate; the module
moved from `gui::i18n` into the core crate on 2026-10-31), the glossary marks since 2026-10-23,
hints by key since 2026-10-22, the first run's language step since 2026-12-08, translations that
know their English since 2026-12-21 (section 9), the longer texts with them (section 10). English is complete (`data/i18n/en.json`, 15,425
lines, about 145,000 words on 2026-12-21). Simplified Chinese is being translated since 2026-12-21
(the operator: "Can we add the mandarin translation?"); Spanish, French and Japanese have 39 lines
each, so nearly everything shows in English in those three.
**Code:** `crates/humanity-core/src/i18n.rs` and `i18n_texts.rs` (native), `web/shared/i18n.js` and the generated
`web/shared/i18n-en.js` (web), `src/gui/widgets/hint.rs`, `src/gui/widgets/glossary_text.rs`,
`src/gui/glossary.rs`, `web/shared/glossary.js`, `scripts/i18n-add.js`, `scripts/gen-i18n.js`,
`scripts/i18n-web.js`, `scripts/i18n-translate.js`. **Data:** `data/i18n/<code>.json`,
`data/i18n/translating/` (what a translator works from), `data/glossary.json`.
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
(`language`, its own name such as "Español"; `code`; `direction`, `ltr` or `rtl`; `made_by`, `ai`
for a translation AI made, which the language choice then says). A translation may end with
`made_from` (section 9). Strings may hold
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

That much says only who each language is. **Its words are read the first time something asks for
them** (`words`, 2026-12-21): a person reads one language, and a whole translation is as big as
English, so the others cost nothing at start.

Each language read keeps two maps: the words with marks removed (what `t` returns) and the words as
written (what `t_marked` returns). The language in use is an index (`CURRENT`);
`set_language(code)` changes it and returns false for a code no file provides. `config.rs` applies
the saved `language` field of `config.json` at start (falling back to `en`), Settings > Look and language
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

Every page loads a list of its own, `/shared/words/en/<page>.js`, with the few hundred words it uses
(section 13). It sets `window.HOS_I18N_EN` (and `HOS_I18N_LANGUAGES`, every language by its own name),
so English is there before the page's scripts run. `web/shared/i18n.js` keeps English as its fallback
and reads another language from `/shared/words/<code>/<page>.json`. Someone reading English fetches
none of it. `web/shared/i18n-en.js`, generated from en.json by `node scripts/gen-i18n.js`, holds every
English word; a page reads it, and the whole `/data/i18n/<code>.json`, only when its own list lacks a
word or the server has no such lists. For a person who chose
another language, `i18n.js` reads that page's words in step with the page, before the page's own scripts
run (`preload`, 2026-12-21): most of the site is built by scripts as it loads, and fetched later the
words arrived after the page was already drawn in English. A choice made in Settings loads the page
again for the same reason. `location /data/` in `scripts/nginx/humanity.conf` sends the file packed.
A `languagechange` event fires when a language is loaded, for a page that redraws itself. The choice is kept in `localStorage` `humanity_language`; the shell calls `i18n.load()` on
every page. Any key a language lacks shows the English; a key English lacks shows the key. A page
loads its list and `i18n.js` itself, at the top of `<body>` before its own scripts, since a copy the shell
adds runs too late for a page that builds as it loads ([web-shell.md](web-shell.md) 2.1, BUG-586).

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
  `bool`. The person's hint mode (`HintDisplay`: Full, Hover, Off; Settings > Look and language) is set for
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
  word keys, checked when read), the help topics and other longer texts are files of their own (section 10).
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
| `tests/i18n_lint.rs` `every_language_file_is_a_subset_of_english` | a translation with a key English never had, or a placeholder its English lacks (an outdated line is left alone: section 9) | none |
| `scripts/tests/i18n-translate.test.js` (2026-12-21) | a translation that lost a placeholder, a glossary mark, a tag, a line break or half of a pair; the website showing an outdated line | none |
| `tests/i18n_lint.rs` `native_hint_coverage_only_grows` | controls without a hint per page (`HINT_REPORT=1`) | `tests/hint_budget.txt` |
| `scripts/tests/i18n-web.test.js` | `i18n-en.js` is current; words written into each web file | `scripts/tests/fixtures/i18n-web-budget.txt` |
| `scripts/tests/i18n-before-page-web.test.js` (2026-12-20, BUG-586) | a page script asking for words before the page has loaded its own list then `i18n.js`; a page that loads another page's list | none: always zero |
| `scripts/tests/page-words-web.test.js` (2027-01-02) | a word a page asks for, also after everything on it was pressed, that its own list lacks; a key on screen; a list over 85 KB packed | none |
| `scripts/tests/light-website-deploy.test.js` (2027-01-02) | a deploy that would leave the lists out, or lay out another commit's | none |
| `scripts/tests/hints-web.test.js` | web controls without a hint, per page | `scripts/tests/fixtures/hint-web-budget.txt` |
| `scripts/tests/glossary-terms.test.js` | a mark naming no entry, a half-written mark, a marked key read without its marks | none |
| `scripts/tests/a11y-web.test.js` | controls without an accessible name and other static WCAG checks | `scripts/tests/fixtures/a11y-web-budget.txt` |
| `tests/terminology_lint.rs` | the retired account words (CLAUDE.md, "Account words") in anything people read | none |

Escape hatches for words that are the same in every language: `// i18n-exempt: <reason>` on a Rust
or script line, `translate="no"` on an HTML element; for a control that explains itself,
`// hint-exempt: <reason>` or `data-no-tip`. `tests/i18n_lint.rs` reads a call by its name, so a
local helper named like a UI call has its string arguments counted (ui-system.md says what to do).

## 6. Limits and known gaps

- **What stays English in Chinese** (2026-12-22): star names on the maps (planets, moons, asteroids and
  comets are translated), the bug report's severity and category lists (the relay accepts only the
  English), the name of a room in a home already built, a room or bin a person named, what the server
  says itself (a crew member's lines, a start it offers, the fleet's ledger), a cause of death kept
  in a save, and the pages section 7 names.
- **Two translations are nearly empty.** French and Japanese have 39 lines each; everything else shows
  in English. Spanish has what somebody new sees (2026-12-25). Languages that count otherwise than
  English need section 12's plural forms first.
- **No live reload of words** on the desktop: the catalog is built once per run.
- **Help topics keep their English in their own file**, `data/help/topics.json` (with inline HTML for
  the web), outside the ratchets; they translate as a longer text (section 10).
- Words written into code (2026-12-23): none are left on the desktop's screens (its budget is zero),
  and 32 on the website, in three files (`web/shared/shell.js`, `web/pages/tasks-app.js`,
  `web/sw.js`). What the relay answers a person (`src/relay/handlers/mute.rs` `WORDS`, for one) is
  English in its code, outside both ratchets.

## 7. What is next

Written: [PRIORITIES.md](../PRIORITIES.md), "TIER 3: UX accessibility (the ELI5 mandate)". For the
longer texts, section 10's list. Still to do before a translated page reads whole: the website's last 32
words in code and the relay's own answers (section 6), which show in English in every language.

## 8. Where to look

- `crates/humanity-core/src/i18n.rs`: the catalog, `t` and kin, `set_language`, `match_language`.
- `crates/humanity-core/src/embedded_data.rs`: the built-in copies.
- `web/shared/i18n.js`, `web/shared/i18n-en.js` (generated), `scripts/page-words.js` (each page's own list).
- `scripts/i18n-add.js`, `scripts/gen-i18n.js`, `scripts/i18n-web.js` (`--list <file>`,
  `--html-write`).
- `src/gui/widgets/hint.rs`, `src/gui/widgets/glossary_text.rs`, `src/gui/glossary.rs`,
  `web/shared/glossary.js`, `data/glossary.json`.
- `src/gui/pages/title_language.rs` (the first-run step), `src/gui/pages/settings.rs`
  `language_picker`.
- `scripts/i18n-translate.js` and `data/i18n/translating/`: section 9.
- Tests: `tests/i18n_lint.rs`, `tests/terminology_lint.rs`, `scripts/tests/i18n-web.test.js`,
  `i18n-translate.test.js`,
  `hints-web.test.js`, `glossary-terms.test.js`, `a11y-web.test.js`, `i18n-add-merge.test.js`.

## 9. Translations: made from a known English, and kept current (2026-12-21)

English changes many times a day, in several lanes at once, and nobody who changes it can write
Chinese. So a translation has to go stale safely, be easy to find when it has, and never stand in
the way of the person changing the English.

**A translation remembers its English.** Beside its words, `data/i18n/zh.json` keeps `made_from`: for
each key, the fingerprint of the English the words were made from (FNV-1a over the UTF-8 bytes,
folded to six hex digits; `fingerprint` in `i18n.rs` and `i18n.js`, held equal by
`scripts/tests/fixtures/i18n-fingerprint.json`). When the English has changed since, or is gone, the
line is **outdated**:

- **Both apps show the English for it.** An old translation can say something no longer true ("kept
  for 30 days" when it is 7), and a wrong promise about a key, a deletion or money costs more than a
  line in another language. The same rule already covered a word not translated yet.
- **No check fails.** Every test leaves an outdated line alone, so changing or deleting English never
  turns another lane's push red, and nobody edits a language file they cannot read.
- **`node scripts/i18n-translate.js status` counts them**, for every language; `status zh --list` shows
  each with the English now and the translation it had.

A line with no fingerprint always shows: a word someone changed on their own computer in Notepad is
theirs. In the repository every line of a file that keeps `made_from` must have one (`check`).

**Making and refreshing a translation**, the same four steps for ten lines or fifteen thousand:

1. `node scripts/i18n-translate.js batch zh --out <dir>` writes everything missing or outdated into
   files of about 4,500 words, whole pages together. Each line has its number, its key under a line that
   names the group, what it is and which file shows it (`# In chat`, `3|send|button, chat.rs|Send`), then
   its English.
2. Someone, or an agent, reads the page beside the batch (`<name>.sheet.md`, section 11) and writes
   `<name>.zh.txt` beside each file.
3. `merge zh <files>` checks each line (placeholders, glossary marks, tags, line breaks), refuses a
   broken one by name, merges the rest with their fingerprints.
4. A second reader goes through `pairs zh --out <dir>` (English and Chinese side by side) and answers
   with corrections only, merged with `--partial`. `terms zh` and `labels zh` list the lines that use
   another word than the terms list's, or name a button by another name than the button's own.

`set zh nav.home "首页"` changes one line, as for a correction a reader sends.

**A translator is told what a line is, who reads it and in what mood (2026-12-22).** "Open" is one word
as a button and another as a state, and a first-aid step is not said like a menu. Nobody writes this
by hand for each line:

- *What it is* (button, hint, heading, notice, one of a list, a piece of a longer line...) is read off
  the code by `scripts/lib/word-places.js`: the call around the key, the tag that holds it, or the
  key's own ending (`_hint`, `_title`). A line it cannot place says nothing rather than guess: about a
  third of them, most of them sentences that speak for themselves.
- *Who reads it, and the mood* come from `data/i18n/translating/areas.json`: a dozen areas (first run,
  safety and first aid, running a server, the story...), each with its reader and a line on its mood,
  in English, for every language. A line belongs to the area naming the closest part of its key; one no
  area names, to the area of the file that shows it; and failing both, to the first. So a new page needs
  nothing written down to land in a sensible place.
- *How that mood is made in one language* is `voice` in its terms file, area by area: Chinese says a
  first-run line as one speaks to a neighbour, without 立即 or a cheering ！.

`batch` and `pairs` print the area above its first line. `--area "first run"` takes one area alone, for
a reader who goes over it with its mood in hand. The guidance this came from, and what it turned up:
[the scan of 2026-12-22](../reference/research/2026-12-22-chinese-localisation/README.md).

**The careful words get a second check that cannot lean on the English.** `data/i18n/translating/careful.json`
names the words where a mistake costs someone their account, files, money, safety or health. For
those (`pairs zh --careful`), someone who sees only the Chinese writes down in English what it tells
them, and that is compared with the real English.

**It says who made it.** `meta.made_by: "ai"` in the language's file puts one plain line beside the
language choice, in the first run and in Settings on both apps: AI translated these words, no native
speaker has checked them all, and the Bugs page takes corrections.

**A new language** needs `data/i18n/<code>.json` with its `meta`, a
`data/i18n/translating/<code>-terms.json`, and the same four steps. The five languages in `BUILT_IN`
(`i18n.rs`) also travel inside the exe. Where the code alone does not say how the letters are drawn, `meta.tag`
does (`zh-Hans`): the website puts it on the page, so a device picks the right font.

## 10. The longer texts (2026-12-21)

Not every word lives in `en.json`. The dictionary, the help beside each page, the how-tos and the
Library's documents are data files of their own, read by both apps, and some carry more than words: a
how-to has a hash of its reviewed text, a glossary entry has links, a document is fetched by name.

**A translation is a file beside the English, never in it.** `data/glossary.json` in Chinese is
`data/i18n/zh/glossary.json`: the same path, under the language's folder.

- For a JSON file it holds `words` and `made_from`, each by the way to the English string:
  `terms/sheave/definition`, `steps/heat/text`. A thing in a list goes by its own `id` (or `file`)
  where it has one, so adding a step above another moves nothing.
- For a document it holds the translated sections, one for each `## ` heading, each under a comment
  naming the English section it was made from (`<!-- made_from a1b2c3 Its heading -->`).

**Laid over the English as it is read**, by section 9's rule: a string or section whose English has
changed shows in English. The desktop app's `humanity_core::i18n_texts` (`json`, `markdown`) and the
website's `i18n.texts(file, english)` do it, held to the same cases by
`scripts/tests/fixtures/i18n-texts.json`. A language's file with no `words` in it is that language's own list
and takes the English one's place whole (`front_door/search_words.json`; the desktop does so since 2026-12-22). The how-to's check and its hash stay those of the English a
reviewer read, and a translated one says beside its review that the translation was not checked. The
website asks only for files `scripts/gen-i18n.js` found (`texts` in `HOS_I18N_LANGUAGES`). When a person chooses another language, the desktop app reads them again
(`gui/texts.rs`, `i18n_texts::PerLanguage`).

**What is translatable is data**: `data/i18n/translating/texts.json` names each file and which of its
fields are words. Every command of section 9 takes `--texts` with a name from that file
(`dictionary`, `help`, `how-to`, `library`, ...) or `all`. A document is translated once it is in
`library`'s list, a section at a time: `batch` writes each section as Markdown under a line with its
number (and then every other line of that file in the same form), and `merge` refuses one that lost a
heading, a link, a list item, a table row or a code sample, or that swallowed another line's answer. The Library shows the titles of translated documents in the reader's language and the others
in English, so a reader sees from the shelf which are translated. A document AI translated says so under its
title, and that the English original is the one that counts (`library.translated_by_ai`). A document shown
in English to a reader of another language says why in the same place (2026-12-22): nobody has translated it
yet (`library.not_translated`), or its translation could not be loaded (`library.translation_not_loaded`,
the website only).

The chat's command list on the website (`data/commands.json`) is among them: its labels change, what
each one does never.

A line of such a file is known by its place, so a paragraph added near the top of a help topic moves
every one below it, and until the next `batch` those show in English. `batch` puts back each line
that only moved, found by its English's fingerprint, and hands out only what is really new or changed.

**The words that keep a person safe** are among them, and first after the help: the reasons for a
report, the warnings under messages, the warnings about files, help outside the server and the
protected setup (`data/safety/`, `data/gui/safety_presets.json`). Only their words change with the
language; the ids, numbers and rules come from the English file. The desktop app reads them so
(`src/net/`, `gui/texts.rs`), and the website through `i18n.texts`. The names of the bodies that take
reports stay as they are, so a person can find them. The phrases a warning looks for are English
still: a scam written in Chinese raises none.

**The game's own things (2026-12-22).** The names and descriptions of items, recipes, plants,
creatures, effects and quests live in CSV and RON files. `data/items.csv` in Chinese is
`data/i18n/zh/items.csv.json`, each line under its field and its own English, so it can be read and
corrected in Notepad and stays right wherever a row moves:

```
"name/Antiseptic": "皮肤消毒液"
```

`embedded_data::load_data_or_embedded`, the one loader of data files, lays a translation over every
file it reads (JSON too), so a registry holds its words already in the person's language and no page
asks for one. Ids, numbers and every field `texts.json` does not list stay English, so a rule that
compares an id never meets a translation. Choosing another language reads the registries again
(`engine/registry_reload.rs`). The server reads these files in English, since it cannot know a
person's language; a name that comes from another player (a trade) is shown by its id, in the
reader's own words. On the website a page that reads one asks `i18n.texts` for it. The same English
name in two files (an item and the recipe that makes it) is translated once: `batch` hands it out
once and gives the others the same words, unless a language already translated has a different word in
each place (walnut the nut, walnut the wood): then each is asked for.

Every other list with words in it goes the same way: gear, components, materials, the chemistry
tables, wounds and treatments, garden pests, machines, building pieces, rooms, the crew, the maps'
layers, the planets, the constellations, the donation answers, the laws, the operator's map. A law's
category is a word the page compares, so its lines and the category list must say the same
(`scripts/tests/i18n-texts.test.js` checks each language).
`texts.json` keeps them in two groups, "things in the game" (CSV, RON) and "lists in files" (JSON).

**On the website, page by page (2026-12-22).** A page that fetches a data file passes it through
`i18n.texts(file, data)` before it draws or searches it: a fetch without it shows English in every
language, and nothing says so. Three cases go another way:

- **A page whose file repeats the names of a table** (`data/recipes.json`, built from the item and
  recipe tables) asks for the table's own translation, `i18n.table('items.csv')`, so a name is
  translated once. `gen-i18n.js` lists only the two tables the website uses.
- **The How-to page's list** (`data/how_to/index.json`) holds each how-to's title, summary and search
  words again. `node scripts/gen-i18n.js` writes its translation, `data/i18n/<code>/how_to/index.json`,
  from the translated how-tos; nobody edits it by hand.
- **A list a language must write for itself**, not translate: the front page's search words
  (front-door.md, section 7.4). A file of the language's folder with no `words` in it is taken whole.

**Searching text written without spaces.** Chinese and Japanese put none between words, so
`i18n.spaced(text)` cuts what someone typed into words with the browser's own `Intl.Segmenter` before a
search splits it at spaces; text with spaces comes back as it was. The front page, the How-to page and
the Library use it.

**Full-width marks.** Chinese brackets, question and exclamation marks are drawn by the Chinese font, as
the characters round them are: egui's icon font also holds them, narrow and heavy, so
`src/gui/fonts/mod.rs` `hide_cjk_forms` takes them out of its character map.

**What a new loader must do:**

- A file read through `embedded_data::load_data_or_embedded` needs only its line in `texts.json`
  (`tables`, or `files` for JSON of one shape). In a field's path `*` is one step and never crosses a
  slash: where ids hold slashes (`lift:pod-p1/lift/0`) write `**`, or those lines are missed without a
  word, as `status` cannot count what the list does not name.
- A loader that reads its file by hand calls `humanity_core::data_words::text("garden/pests.ron", text)`
  on what it read, before parsing it. The call compiles into the server too, where it changes nothing.
- A static that keeps what it read for the whole run is a `data_words::PerLanguage`, not a `OnceLock`, so
  choosing another language shows at once.
- A CSV is read with the csv crate, never split at its commas: a translated cell may stand in quotes.
- A sentence made outside `src/gui`, in a crate the server compiles too, asks `humanity_core::words`
  (`t`, `tf`, `tn`, `list_and`), never `format!` with English in it: the app answers in the person's
  language, the server in English.
- Two sentences, or the pieces of a line, are never joined with `" "` or `", "`: `sentences(&[a, b])`,
  `sentences_of(&list)`, `add_sentence(&mut line, more)`, `clauses` and `list_and` (both `i18n` and
  `words` have them; web `common.two_sentences`, `common.list_separator`). Chinese has no space after
  a full stop and a comma of its own. The same for a remark in brackets and a label before its value:
  `aside(words, remark)` and `labelled(label, value)` (web `common.aside`, `common.label_value`),
  never `"{} ({})"` or `"{}: {}"`, because Chinese writes both signs full width. A label drawn apart
  from its value takes its colon from `label_alone(label)`.
- The space where a value meets the words around it follows the value, in Chinese: none beside Chinese,
  one beside a Latin letter or a number (`fill`, crates/humanity-core/src/i18n.rs; web `fillVars`; both
  pass `scripts/tests/fixtures/i18n-seams.json`). So a line is filled by `tf`, never by `format!` or
  `replace`, which would leave the translator's guess.
- A key built at run time from an id (`construction.door_style.{id}`) is asked for with
  `known(&key)`, which answers `None` for an id a mod added; show that id as it is written.
- Nothing finds a word by looking for spaces: `text::word_count`, `text::wrap` and `Glossary::cut`
  (web `i18n.wordCount`, `i18n.spaced`, `glossary.cut`) know the scripts that have none.
- A string that reached the page another way than through its file (kept in a static read once in
  English, saved with a home, sent by the server) is said where it is drawn:
  `data_words::said(&["machines/home.ron"], &text)` gives the words that file has for that English,
  and the text as it came when it has none. Never store what `said` returned.

**A name that is also an id needs both.** Some English names are what code compares, stores or sends: a
listing's category, a planet's name in the orbit math, a room type the music looks for. There the
file's value stays, and the translation is a second field beside it: `MarketCategory.shown` beside
`label`, `SolBody.shown` beside `name`, `RoomBounds.room_type` beside `display_name`. The page draws
`shown`; nothing compares it.

**A thing named by its id** (a recipe's `iron_ore_0`, an item's category `raw_material`) is shown
through `src/gui/names.rs`: the registry's name for an item, a plant or a station, and `kinds.<id>` in
`en.json` for a category, a material or a shelf. Never make words of an id by taking its underscores
out: that is English in every language, and often not the thing's name. A new kind without words
fails `names::tests::every_kind_the_data_names_has_words`. An id in the Library's Things lists (a
plant's stage `root_fill`, a creature's habitat) is `things.value.<column>.<id>` first, then `kinds.<id>`,
so one id can mean different things in two lists (a rifle's rail is no railway); the garden's tiles say a
plant's stage from the same words. A new id without words shows as its own words, in English. The Market's own choices (units, conditions,
ways to deliver) are `market.words.<id>` through `names::market`, held by
`names::tests::every_market_choice_has_words`; a listing still stores and sends the id. A machine or
garden bed the simulation knows only by its id ("grow_bed_2") is named by
`humanity_systems::words::placed`: English keeps the id's words, another language takes the machine's
label from the catalog and keeps the number.

**The Library: which documents.** It holds 306 documents, 1.6 million words, and most should not be
translated. The proposal, in order:

1. **What a person agrees to or relies on, and what this is** (12 documents, 22,000 words,
   translated 2026-12-21): the privacy policy, what is protected, who can read your messages, the
   content policy, unfinished software, the overview, getting started, the Humanity Accord and its
   absolute prohibitions, the mission, how HumanityOS helps, what to expect playing.
2. **Real-life guides that hold anywhere** (about 150,000 words): safe water, first aid, wounds,
   burns, heat and cold, hygiene, food keeping, growing food. Each needs more than a translation. They
   name American agencies, telephone numbers and rules, so the guide must say which country a rule
   or number belongs to and give the reader's own. **Thirteen are done (2026-12-23):** First Aid Until
   Help Arrives and Mental Health Under Strain; then the five others that the danger rows of the front
   page's search open: How Your Body Works, Bleeding and Wounds, When Food or Water Makes You Sick, Where
   Your Own Electrical Work Stops, Floating and Boats; then Treating Burns, Electricity and How It Flows,
   Your First Solar Power, Glue and Joints, Soap, Lye and Cleaning, and Identifying Wild Plants. The way
   they were done is the way for the next:
   - **The numbers go into the English first**, in one table near the top, because an English reader
     in Singapore needs them too; a step then says "911 (or your own emergency number)", and "in the
     United States" stands beside anything that holds only there. The Chinese says 拨打急救电话
     (在美国是 911).
   - **A guide without a table of its own points to the one in First Aid Until Help Arrives** and says at
     each 911 that it is American. Floating and Boats has a table because danger on the water has numbers
     of its own (the coast guard, the sea rescue centre).
   - **American practice is marked, not only American numbers:** the colours of wires, for one, are
     different elsewhere (a plain green wire is live in mainland China), and so are the voltage at a
     socket, the current that trips a safety switch, the strength of bleach, and which plants and
     mushrooms kill.
   - **The translator reports faults in the English, and they are looked up before the Chinese is
     finished.** It is the closest reading a guide ever gets: of the six done last, Treating Burns told a
     reader to keep water off white phosphorus, which has to be kept wet.
   - **Metric stands first, the English guide's figure after it in brackets.** A limit is rounded towards
     safety: "at least" up, "at most" down.
   - **A table goes by what is happening, not by the name of a service,** where more than one service
     could be meant. 急救电话 means the ambulance to a reader, and in mainland China someone about to
     take their own life, with nobody hurt yet, is a call to 110. So the mental health guide's columns
     are the dangers, and its steps say 紧急电话 or name the column.
   - **Each number is read on the official page of that place**, dated, with the words it was read
     from, in a finding (`docs/reference/findings/2026-12-23-emergency-and-crisis-lines.md`). One
     that no official page confirms is left out. They change: read them again when a guide is
     checked again.
   - **Doses, times, depths and the order of steps stay the English's.** Second readers who did not
     translate compare the two texts, and one who sees only the Chinese says its instructions back in
     English. Anything that comes back different is mended, and what was mended is read once more. (In
     these two they found no wrong number, and about ten conditions that had grown wider or narrower:
     "slow or shallow" breathing had become slow and shallow, a fall had become a fall from a height.)
3. **Making things for the game, and running a server** (about 75,000 words): the guides in Creating
   Content and Running Your Own Server, when someone who reads Chinese asks.
4. **Left in English:** project history, research findings, design and contributor documents (they
   change daily and their readers work in English), the guides about Silverdale's own land and
   weather, and the United States Constitution.

## 11. Making a translation cheaper (2026-12-25)

The app, the website and their longer texts hold about 530,000 words of English. The operator asked:
"Is there any way we can condense the translation process reliably?" What is done, and what each saves:

**A starter set comes first, the same for every language** (`data/i18n/translating/starter.json`,
about 73,000 words): what somebody meets in their first hours, and the guides on first aid and safe
water. Its part marked `smallest` (about 15,000 words: chat, groups and organisations, voting, the
market) is what one place needs to use the app together. Everything else shows in English until it
follows. `node scripts/i18n-translate.js starter [code]` counts it, `batch <code> --starter "<part>"`
writes one part, and `scripts/tests/translation-help.test.js` holds it under 90,000 words, because
every language pays for each word in it.

**A translator reads one page.** `batch` puts `<name>.sheet.md` beside each file: the language's rules,
only those terms of its word list whose English stands in that batch, and ten lines already
translated that show how it should sound. Before, a helper read the whole word list and three guides
for every batch, which cost more than the lines did.

**What was said before is offered.** A line whose English is translated elsewhere shows that
translation under it; the answer `12|=` takes it. One English line that stands twice in a batch is
answered once. A sentence known from another text is shown with its translation. Nothing is taken by
itself: "Open" is a button here and a state there, so whoever translates says yes.

**Few helpers with much to do, and few tools.** Measured on 2026-12-25 with 657 lines (4,218 words), one
helper drafting and one reading: 286,000 tokens. By our estimate a helper with every tool loads some
90,000 before it starts, one with only the file tools 30,417 (measured with an empty task). So a helper
gets three or four batches of one area, never one, and is of a kind that has file tools only.

**A script reads what a script can.** After `merge`, and for a whole language with `doubts <code>`, it
names lines whose numbers changed, that are still English, that are long for a button, and that break
the language's own `checks` (in its terms file): words to avoid (`usted`, a comma inside a number) and
words that must be there (when the English says never, the translation says it too). These are hints
to look, never a refusal, so the second reader's attention goes to the meaning.

**English that says the same keeps its translations.** Shortening a hint or mending a comma made every
translation of it outdated. `node scripts/i18n-add.js <fragment> --replace --same-meaning` marks them as
made from the new words. It is for changes where no fact, condition or warning came or went. A
translation that no longer fits (a placeholder is gone) goes stale as before, and the lines in
`careful.json` are refused: danger, medicine, money, consent and keys are translated again.

**Who drafts.** A smaller model may draft lines that are not careful (`batch --not-careful`), and then
someone reads every one against the English. In the trial above that reader corrected 50 of 657 lines,
and 28 of those had misled: a word alone in a list ("store" is storage there, not a shop), a "no" lost
in a long sentence, "soon" where the English promises nothing. Never without that reader. Careful lines are drafted by the strongest there is, and
get section 9's second check.

**What a whole starter set costs** (Spanish, 2026-12-25, its last 31,000 words: the home, the garden, the
names of things, first aid, safe water, illness). Tokens of the helpers alone:

| Part | Words | Draft | Second reader | Blind reader | For 1,000 words |
|---|---|---|---|---|---|
| Home and names, not careful | 14,000 | 202,000 (smaller model) | 223,000 | none | 30,000 |
| First aid, water, illness | 17,000 | 197,000 | 261,000 | 103,000 | 33,000 |

The trial with 4,218 words had cost 68,000 for 1,000, so helpers with four batches halve it. The account's weekly
meter went from 31% to 33% meanwhile, with other sessions at work too. So a new language of 73,000 words
takes about 2.3 million tokens. What the readers found:

- The second reader corrected 137 of about 3,500 lines of home and names, and 99 of them had misled.
- The reader who saw only the Spanish of the first aid guide and put it back into English found what
  comparing does not: a list under "how far your own help goes" that read as things to do instead of
  things not to do, and a word for gasping that sounds like breathing. Of the 55 changes that
  followed, 23 could have misled somebody acting on them. Text about danger always gets this reader.
- A name in a table needs its kind beside it (a jumper is clothing), which `batch` now gives.

## 12. One plan for every language: voice, dialects, plurals, right to left (planned 2026-12-25)

The base set, one at a time: Spanish, Hindi, French, Portuguese (Brazil), Indonesian, Bengali,
Russian, Arabic, Urdu, Japanese, German, Filipino, Ilocano. In each,
the laws come last. The cloud project does this work: its brief, with the order and every command, is
[translating.md](../ai/translating.md).

**One voice a language.** Warm and respectful, the form of address that good everyday apps use there.
It is written with its reason into the language file's `meta` (`voice`, `voice_why`), decided once, before
the first line. There is no switch between formal and informal: it would double the sentences to keep
right.

**A dialect is a small file with only the lines that differ.** `data/i18n/es-MX.json` (planned) says
`"falls_back_to": "es"` in its `meta` and holds a line only where Mexico says it otherwise. A word is
looked up in the dialect, then in the main language, then in English, and in each file only while it
was made from today's English (section 9). The rules:

- The main version uses words everybody understands and avoids a word that is rude or dangerous
  somewhere (`lejía` is bleach in one country and lye in another, so neither is called that). Most
  differences never need a dialect.
- A dialect is begun when people who speak it ask for one, never on a guess.
- `check` refuses a dialect's line that is the same as the main language's, so the file stays small and
  a correction to the main language reaches everybody.
- The language choice shows a dialect under its language, never as a language of its own.
- `match_language` already walks from `es-MX` to `es`; what is missing is `falls_back_to` in `Lang`
  (`i18n.rs`), in `load` (`i18n.js`, which would fetch two files) and in the longer texts.

**Counting.** English has two forms (1 file, 2 files), and `tn` knows only those. Others differ, and
Unicode's plural rules (which browsers carry as `Intl.PluralRules`) say how:

| Language | Forms | What to know |
|---|---|---|
| Spanish, German, Urdu | one, other | As in English |
| Hindi, French, Portuguese, Bengali | one, other | Nought counts as one: "0 fichier" |
| Indonesian, Japanese, Chinese | other | One form |
| Filipino | one, other | "Other" is for numbers ending in 4, 6 or 9 |
| Russian | one, few, many | 1, 21, 31; 2 to 4, 22 to 24; the rest |
| Arabic | zero, one, two, few, many, other | All six |
| Ilocano | not in the browser's list | Ask a speaker |

The plan: a translation may hold `key.zero`, `.two`, `.few` and `.many` beside the two English has;
`data/i18n/plurals.json` (planned) says for each language which number takes which form; `tn` and `i18n.tn` read
it, and a test compares it with `Intl.PluralRules` for 0 to 1,000; `check` asks for exactly the forms
the language has. Needed before French, the third language, and required for Russian.

**Right to left.** Text in Arabic letters is already shaped and ordered on both apps. The pages are
not: Arabic and Urdu need the whole interface laid out from the right (menus, lists, arrows, progress
bars, chat bubbles), with numbers, keys and English names kept in their own direction. The website
can do most of it with `dir="rtl"` and logical margins; the desktop app needs its layouts mirrored in
one place in `src/gui/widgets/`. Those two languages wait for it.

**Say when nobody has checked it.** `made_by: "ai"` puts that line beside the language choice. The first
aid guides carry it at their top as well, in every language, until a person who speaks it has read
them and the note is taken off that guide.

## 13. Each page its own words (2027-01-02)

Until this day every page of the website loaded every English word of the app and the website, 27,000 of
them: 2 MB, 586 KB on the wire, before the page's own scripts could run. Somebody who reads Spanish
loaded the whole Spanish on top of it. On a slow phone that was most of the wait. A page needs a few
hundred of them.

`scripts/page-words.js` reads what a page names, in its HTML, in every script it loads, at once or only
when something is opened, and in the data files those read or name (a menu's rows carry their key), and writes that page's words and no others:

- a key (`'donate.title'`), with its `.one` and `.other`;
- the beginning of keys (`'books.kind_' + id`): all that begin so;
- an ending (`key + '_hint'`): with every key the page names, where there is such a word;
- a pattern that a key from the server has to fit (`/^coin_facts\./`): all that fit.

`/shared/words/en/<page>.js` is the page's `<script>`, `/shared/words/<code>/<page>.json` the same words in
another language, with what no longer says what the English says left out (section 9). On average a
page's list is 24 KB on the wire, the chat's, the largest, 77.

**A word that a list lacks is still there.** `web/shared/i18n.js` then reads the whole list, once, in step
with the page, and the word comes a moment later; a key is never shown in its place. The address it asks
for names the word (`/shared/i18n-en.js?for=line.stand_hint`), so it can be found.
`scripts/tests/page-words-web.test.js` opens every page, presses everything on it, and fails for a
word the list lacks; every other test that opens a page through `scripts/phone-web.js` fails for it
too. The mend is to write the key, or its beginning, in one piece where the page asks for it.

**Where the lists are made.** They are in no repository, since 50 pages in every language would collide in
every merge. `scripts/pack-light-website.sh` packs them with the commit they were made from, on GitHub, beside the
scripts without our comments ([web-shell.md](web-shell.md) section 2.8), and `scripts/sync-web-root.sh` puts both in
place on a server when that is the commit it lays out:

- a server that follows main gets them from the deploy (`.github/workflows/deploy.yml`);
- one that follows the releases (public.guide) fetches the release's `light-website.tar.gz`, which
  `.github/workflows/build-desktop.yml` puts there. The first release after 2027-01-02 is the first with it;
- one that has node makes them itself. The live servers have none;
- the test servers (`scripts/phone-web.js`, `scripts/preview-server.js`) make the one that is asked for.

With none of these a server has no lists, and its pages read the whole one, as all did before.
None of this may hold up a deploy, a release or an update: each of its steps may fail, and a copy that broke off is not used
(`scripts/tests/light-website-deploy.test.js`).

`scripts/web-speed.js` measures what a slow phone waits, on two copies of the website in turn
(`--against <folder>`); `gh workflow run pictures.yml --ref <branch> -f web="front donate" -f speed=true`
does it on a machine that does nothing else. Measured there on 2027-01-02 at 400 KB a second, 150 ms to
the server and back and a processor four times slower, the middle of five first visits, until the
page's words and buttons work (main's website before, and this one; over HTTP/2 as the live server sends
them; run 53281998990):

| Page | English, before | now | Spanish, before | now |
|---|---|---|---|---|
| Front page | 3.7 s | 1.3 s | 6.3 s | 1.5 s |
| Chat, as somebody new meets it (reading) | 2.6 s | 1.0 s | 5.2 s | 1.1 s |
| Chat, for somebody who has joined | 5.8 s | 4.4 s | 8.3 s | 4.9 s |
| Game | 4.1 s | 1.4 s | 6.7 s | 1.5 s |
| Donate | 2.6 s | 1.1 s | 5.3 s | 1.3 s |

The chat itself is not under two seconds yet: it is 171 files and 1.4 MB, which takes 3.5 seconds to send
at that speed whatever the words weigh. What it still needs is to load less before it starts.


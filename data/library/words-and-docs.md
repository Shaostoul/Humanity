# Words and docs: the rules for everything a person reads

**Who reads this:** anyone whose change puts words on a screen (a label, a button, a hint, an error
message) or touches a document. It is the contributor's how-to; the word system itself, its files, its
lookup and its limits, is described in [../design/words-i18n.md](https://github.com/Shaostoul/Humanity/blob/main/docs/design/words-i18n.md), and the
widget rules in [../design/ui-system.md](/library#ui-system) ("Words", "The glossary on every
page", "Hints"). **Checked against the code 2026-12-11** (`scripts/i18n-add.js`, `tests/i18n_lint.rs`,
`tests/terminology_lint.rs`, `tests/emdash_lint.rs`, `scripts/check-doc-links.js`,
`scripts/build-library.js`, `scripts/check-library-fresh.js`), and the order a web page loads its
words in **2026-12-21** (`web/shared/i18n.js`, `scripts/tests/i18n-before-page-web.test.js`).

## Part 1: words in the app

### Every word comes from one file

No page writes the words a person reads into its code. Both the desktop app and the website ask
`data/i18n/en.json` for them by **key**, so a translation is a new `data/i18n/<code>.json` with no code
change, and any key a language has not translated shows in English. (The operator, 2026-10-22: "let's
only focus on English for now but, make sure we prep for all the other languages.")

To put a new label, button or message on a page:

1. **Pick a key.** Keys are `<page>.<thing>`, lower case with underscores: `notes.title`,
   `calculator.clear_hint`. Words every page shares live under `common` (`common.save`,
   `common.cancel`); reuse those rather than adding a second "Save". Search `en.json` first.

2. **Add the words with the script, never by hand:**

   ```bash
   node scripts/i18n-add.js --json '{"notes":{"title":"Notes","new_hint":"Starts a new, empty note."}}'
   ```

   It prints a line like `en.json: 1 added, 1 already there; web/shared/i18n-en.js regenerated`
   (both example keys already exist with exactly these words, so this example reports `0 added, 2
   already there`).

   It takes a lock (several sessions add words to this checkout at once), puts each new key at its
   sorted place so two branches adding to one group merge without a conflict, leaves an identical
   existing key alone, **refuses** to change an existing key's words unless you add `--replace`, and
   regenerates `web/shared/i18n-en.js` (the website's copy of English). A JSON fragment file works too:
   `node scripts/i18n-add.js my-words.json`.

3. **Use the key.**

   | | Desktop app (Rust) | Website |
   |---|---|---|
   | Words | `t("notes.title")` | `i18n.t('notes.title')`, or `data-i18n="notes.title"` on an element |
   | A value inside | `tf("notes.modified", &[("when", &when)])`, where the words are `"Modified: {{when}}"` | `i18n.t('notes.modified', { when })` |
   | A count | `tn("notes.count", n, &[])`, reading `notes.count.one` and `notes.count.other`, with `{{n}}` set to the number | `i18n.tn('notes.count', n)` |

   A static web page keeps its English in the markup so it reads without script: after adding words
   for one, run `just i18n` (it rewrites every `data-i18n` element from `en.json`). The test fails while
   the two differ.

   A web page whose own script asks for words (`i18n.t`, `i18n.tn` and the like) loads its words first:
   `/shared/words/en/<page>.js`, then `/shared/i18n.js`, as plain scripts (no `async`, no `defer`) before its
   own. Loaded later, whatever the page has already drawn shows the bare key and keeps it.
   `scripts/tests/i18n-before-page-web.test.js` fails for a page that gets the order wrong. The list is
   made from what the page's scripts name (`scripts/page-words.js`), so nothing has to be added to it by
   hand; write a key, or its beginning, in one piece where you ask for it (`'books.kind_' + id`).

4. **Give every control a hint.** Every button, box, list, slider, link and clickable row says what it
   does in one or two short sentences a person new to computers understands ("Starts a new, empty
   note."). The hint is a key like any other, named `<page>.<thing>_hint`. Desktop:
   `.hint("notes.new_hint")` on the control's response, or `Button::primary(..).hint(key)`. Website:
   `data-i18n-tip="notes.new_hint"` with `data-tip-desc="<the English>"` written out in the markup.

5. **Mark jargon for the glossary.** A word a newcomer may not know is marked in the words themselves:
   `[[relay]]`, or `[[relays|relay]]` when the shown word differs from the glossary entry. The entry
   must exist in `data/glossary.json` (add one if not). Mark the first time a page uses the word in its
   body text, not every button that repeats it. On the desktop, read marked words with
   `t_marked(...)` and draw them with `widgets::glossary_words(...)`; plain `t(...)` strips the marks.

6. **Run the word checks:**

   ```bash
   node scripts/run-lints.js i18n_lint terminology_lint emdash_lint
   node --test scripts/tests/i18n-web.test.js scripts/tests/hints-web.test.js scripts/tests/glossary-terms.test.js
   ```

   (`just lints` and `just rig-tests` run them along with everything else.)

### The word ratchets, and what their failures mean

Each file has a **budget**: how many words it still writes straight into UI calls, and how many of its
controls still have no hint. These counts may only go down. A file not on the list has a budget of
zero, so a new page starts fully translatable. The full table of tests and budget files is in
[words-i18n.md, section 5](https://github.com/Shaostoul/Humanity/blob/main/docs/design/words-i18n.md#5-rules-that-must-stay-true-the-ratchets).

- **"more than its budget"**: you wrote words into a UI call (`ui.label("Save")`) or added a control
  without a hint. Move the words into `en.json` and use the key; add the hint.
- **"fewer than its budget"**: you removed some. The test asks you to lock the win in so the freed
  count cannot be spent on new hardcoded words. For the native counts, compile the lint and run it
  with the switch:

  ```bash
  CARGO_MANIFEST_DIR="$(pwd)" rustc --test --edition 2021 -A warnings tests/i18n_lint.rs -o i18n_lint.exe
  I18N_RATCHET_WRITE=1 ./i18n_lint.exe native_ui_literals_only_shrink
  ```

  For a website test: `I18N_RATCHET_WRITE=1 node --test scripts/tests/<test>.test.js`. Both only ever
  lower a budget.
- **a key the code asks for is missing from English**: a typo, or words you forgot to add. A missing key
  is a failing build, never a key shown to a person. `node scripts/check-held-i18n-keys.js` catches the
  same for a key held anywhere else in Rust code: returned by a `label_key()` fn, kept in a data array,
  or handed back by another crate.

To see what is left in a file: `I18N_DUMP=src/gui/pages/notes.rs` with the native lint, `node
scripts/i18n-web.js --list <file>` for the website, `HINT_REPORT=1` for hint coverage per page.

**Escape hatches**, only for words that are the same in every language (a brand name, a unit symbol, a
code sample): `// i18n-exempt: <reason>` on a Rust or script line, `translate="no"` on an HTML element.
For a control that truly explains itself: `// hint-exempt: <reason>`, or `data-no-tip` on the website.

### The account words: one concept, one word

People new to technology meet these words first, so each means one thing (operator, 2026-09-29):

- **"Recovery phrase", never "seed phrase".** "Seed" is kept for plant seeds and world seeds, and no
  seedling emoji goes beside the recovery phrase. The verb is "Restore from recovery phrase".
- **"No sign-up", never "no account".** People do have an account: theirs, a key on their own device.
  What they skip is signing up with anyone (no email, phone number or password held by a company), and
  "no account" would hide that only the recovery phrase gets them back in.
- Where "no passwords" would go, say **"no passwords stored on any server"**: the desktop app does ask
  for a passphrase to unlock the key.
- The page for pictures, videos, models, sounds and other files is **Files**, no longer Media
  (2026-10-19). "Settings > Media" (video on in-world screens) and the playback engine `src/media/` are
  something else and keep their name.

`tests/terminology_lint.rs` fails on the retired words in anything people read (the native UI, the
website, the help and onboarding data, the user-facing docs, the README). Records stay as written:
history, posts already published, applications already sent. For a quotation or a sentence genuinely
about something else, put `terminology-exempt` on the line.

### One thing, one name, everywhere

When something a person sees is renamed, rename it in the code, routes, file names, config fields,
tests and docs too, in the same piece of work. The operator, 2026-10-19: "I'd rather sync the names now
while no one is using HOS where no one gets hurt. If we have differing names for anything that could
introduce a lot of confusion." No old internal name is kept "so links keep working" before v1.0.

### How the words should read

- **Plain language.** Write for a person new to computers: short sentences, the real-world word, and a
  glossary mark where a technical word cannot be avoided.
- **Em dashes sparingly.** A handful in a long document; two in one paragraph is the tell. A comma, a
  colon or a full stop is usually better. In the desktop app's strings the rule is stricter:
  `tests/emdash_lint.rs` fails on any em dash in a string literal under `src/gui/` (escape: `//
  emdash-exempt: <reason>`, for a quotation). The documents the in-app Library ships are held to a
  budget by `scripts/check-library-dashes.js`.
- **Quote exactly.** A statute, a licence, a constitution or a person's own words are reproduced
  exactly, punctuation included, even where that breaks a style rule. Changing punctuation inside a
  quotation is falsifying it.
- **Say what we will not build, and why.** When the project declines something because of a law, a
  patent or a platform holder's rule, say so plainly, in the docs and on the screen where the person
  runs into it, and name which of the three it is. Models to copy:
  [../reference/media-stance.md](https://github.com/Shaostoul/Humanity/blob/main/docs/reference/media-stance.md) and
  [../user/rights/laws_that_limit_this_software.md](/library#laws-that-limit-this-software).
- **Settings say what they change.** A graphics or hardware-dependent setting says in words what you
  will see differently and what it costs on this computer, and a feature your hardware cannot run says
  so where you meet it: [../design/graphics-settings.md](https://github.com/Shaostoul/Humanity/blob/main/docs/design/graphics-settings.md).
- **Cryptography: never write an algorithm name from memory.** Read
  [../reference/cryptography.md](https://github.com/Shaostoul/Humanity/blob/main/docs/reference/cryptography.md), the audited table, before naming one in
  code, docs, posts or the README, and update that table in the same commit when you change
  cryptographic code.

### Legal, licensing and patent questions: research, write it down, date it

Never answer a licensing, patent, terms-of-service or similar question from memory or from a design
doc's summary. Go to the primary sources and write a dated finding,
`docs/reference/findings/YYYY-MM-DD-<topic>.md`, with the parts
[../reference/findings/README.md](https://github.com/Shaostoul/Humanity/blob/main/docs/reference/findings/README.md) requires: the question in one
sentence, the research date at the top, the short answer, and each finding with its source link, that
source's own date and a quotation of the words that carry the meaning. A **negative** finding (what is
not allowed) is worth as much as a positive one. A design document's conclusion is not a source. Do not
overwrite an old finding when the answer changes: write a new dated one that links back.

A comparison of tools, models or libraries before adopting one goes in
`docs/reference/research/<date>-<topic>/`, with each candidate's licence quoted.

## Part 2: documents

### Before writing, search

- `docs/FEATURES.md` (the feature inventory), `docs/BUGS.md` and `docs/STATUS.md` are large: search
  them, never read them whole. `docs/PRIORITIES.md` is over 100 KB: read the top of TIER 0 and search
  the rest.
- If a doc already explains something in depth, link to it in two or three lines instead of writing a
  second copy that will drift.

### Where a document goes

[../README.md](https://github.com/Shaostoul/Humanity/blob/main/docs/README.md) routes the docs tree **by who is reading**; its folder map says what each
folder is for. In short: guides for people using the app in `docs/user/` (making content:
`docs/user/creating/`), server operators in `docs/admin/`, people building HumanityOS in
`docs/contributor/` (this folder), step-by-step "add a thing" walkthroughs in `docs/dev/`, system designs in
`docs/design/`, one card per crate in `docs/crates/`, sources and dated findings in `docs/reference/`,
and dated session notes and superseded plans in `docs/history/`.

- **A design doc** goes in `docs/design/` and gets a line in the folder's index,
  `docs/design/README.md`. Recent design docs open with a dated status line (what is built, planned,
  dormant), the code and data paths and related docs, then describe the real flow, the data, the rules
  that must stay true and the honest gaps. [../design/hot-reload.md](https://github.com/Shaostoul/Humanity/blob/main/docs/design/hot-reload.md) is a
  model.
- **A page** is listed in `docs/PAGES.md`, the page registry, in the same change that adds, removes or
  renames it; `tests/page_registry_lint.rs` holds the registry to the code, page counts included.
- **Strategic scope** lives in `docs/ROADMAP.md`; after editing it, regenerate the copy both apps show with
  `node scripts/roadmap-to-json.js`. A new item also needs an id, an icon, and its name and plain line in
  `data/i18n/en.json`: [roadmap-flight.md](https://github.com/Shaostoul/Humanity/blob/main/docs/design/roadmap-flight.md), section 6.

### Changing an existing document

- Fix wrong claims in place, and say near the top what you checked and when.
- A document replaced by a newer one is **not deleted**: it gets a dated "Superseded" banner under its
  title pointing at the replacement, and keeps its body as a record.
- Dated snapshots (audits, reviews, session notes in `docs/history/`, posts already published) are
  records: never rewrite them.

### The checks every doc change runs

1. **Links:** `node scripts/check-doc-links.js` resolves every relative link and repo path in the docs
   and must end with `Broken: 0`. CI runs it on every push and pull request. Use relative links between
   docs (`../reference/cryptography.md`).

   **File paths in backticks** (`` `src/gui/pages/files.rs` ``) are checked too, by
   `node scripts/check-doc-paths.js` (CI, since 2026-12-16): a path that resolves to nothing fails,
   whether the file went, was renamed or has not been made yet. Point it at the file as it is now,
   with its name's exact case: Windows finds "src/Gui/mod.rs" for `src/gui/mod.rs`, Linux and CI do
   not, so the check fails it on every computer (BUG-530). A
   file you name on purpose gets a word in brackets right after it: `` `src/foo.rs` (planned) ``, or
   (removed), (deleted), (renamed), (moved), (gone), (never made); a path right after "not ", "no ",
   "old ", "then ", "formerly " or "upstream " (another project's file) passes too. A design that
   names the files its plan will make lists them once, in a comment near its title,
   `<!-- planned files: data/a.ron src/b.rs -->`, and takes each off the list in the change that
   makes it (the check fails while a listed file exists). Run-time files that git ignores
   (`data/relay.db`, the keys) and records (`docs/history/`, the research and findings folders, dated
   audits, the KISS pass's ledger of deletions) are never flagged.
   `node scripts/check-doc-paths.js --list <doc>` shows what a doc names that is missing.

2. **The in-app Library:** the app ships a copy of some documents in `data/library/` (only `data/`
   travels with the exe). Which ones is listed in `data/library/catalog.json`: the Humanity Accord in
   `docs/accord/` and many guides beside it. After editing **any** listed document, rebuild the copies
   and commit them with your change:

   ```bash
   node scripts/build-library.js
   node scripts/check-library-fresh.js     # what CI checks
   ```

   A document can also carry `search` there: what someone who needs it would type ("my plant is
   dying; yellow leaves"), so the searches find it by a person's own words (front-door.md section 7.4).

   Never edit the copies in `data/library/` by hand. If `build-library.js` reports that it failed part
   way (Windows can briefly hold a file it just wrote), run it again before committing anything in
   `data/library/`.

3. **Encoding:** write files as UTF-8 without a byte-order mark. On Windows, never round-trip a repo
   file through PowerShell's `Get-Content`/`Set-Content`: it garbles every non-ASCII character.
   `node scripts/check-encoding.js` checks your changes; `--fix <file>` repairs one.

## Related

- [../design/words-i18n.md](https://github.com/Shaostoul/Humanity/blob/main/docs/design/words-i18n.md): the word system, its files, lookup and limits.
- [../design/ui-system.md](/library#ui-system): widgets, hints and the glossary in the UI.
- [checks-and-lints.md](/library#checks-and-lints): every check, including the word ratchets.
- [first-pull-request.md](/library#first-pull-request): from a change to a merged contribution.
- [../../LICENSING.md](https://github.com/Shaostoul/Humanity/blob/main/LICENSING.md): the docs are under CC BY-SA 4.0, the Accord and the data
  under CC0, the code under the AGPL.

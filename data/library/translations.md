# Translating HumanityOS

**Checked against the code 2026-12-21:** `crates/humanity-core/src/i18n.rs` (how the desktop app
reads the words), `web/shared/i18n.js` and `scripts/gen-i18n.js` (the website), the Language
choice in `src/gui/pages/settings.rs`, and `tests/i18n_lint.rs`. The example file below was
checked against English with the same rules the test uses. `scripts/i18n-translate.js` (translating
with the project). Checked again 2026-12-25: the languages' table, correcting a line, and the search words.

The words you read in HumanityOS (button names, headings, explanations, messages) are kept in
plain text files, one per language. You can change any of them, or translate the app into a new
language, with a text editor and no programming. This guide shows how.

If you have never changed one of the app's files before, read
[Modding basics](/library#modding-basics) first: it explains where your data folder is and how to edit
a file safely.

## How the words work

The program never holds the words themselves. It asks for a **key**, such as `common.save`, and
the word file answers with the words in your language: "Save" in English, "Guardar" in Spanish.

When your language has no words for a key yet, the app shows the English words instead, one key
at a time. So a language that is only partly translated still shows every page whole, with the
untranslated parts in English. (When even English lacks a key, the app shows the key itself:
the project's tests stop that from shipping.)

That is the rule for every word a person reads, and most of the app follows it. Not all of it yet:
some older pages still have words written into the program (the project counts them, and the count
may only go down). The longer texts, such as the dictionary and the how-tos, have files of their own
("The longer texts", below).

## Where the files live

`i18n` in your data folder, one file per language, named by its language code:

| File | Language | Words |
|---|---|---|
| `en.json` | English | Every key: the full list, and the fallback for all the others. |
| `es.json` | Español | By AI in December 2026: the whole starter set, about 12,400 lines with its longer texts (the front page, the first start, your account and recovery phrase, the menus, chat, people, the market, voting, organisations, safety and privacy, settings, help, your home and its garden, the names of things, first aid and safe water). The rest shows in English until it is done. Corrections are welcome. |
| `fr.json` | Français | 39 lines so far. |
| `ja.json` | 日本語 | 39 lines so far. |
| `zh.json` | 简体中文 | Every key, translated by AI in December 2026. Corrections are welcome. |

Each file is JSON. It begins with a `meta` block, and then groups of keys:

```json
{
  "meta": { "language": "Español", "code": "es", "direction": "ltr" },
  "common": { "save": "Guardar", "cancel": "Cancelar" }
}
```

The key `common.save` is the group `common` and, inside it, `save`.

- `meta.language` is the language's own name for itself, shown in the language list.
- `meta.code` is its code, the same as the file's name.
- `meta.direction` is `ltr` (left to right) or `rtl` (right to left). The website uses it; the
  desktop app does not yet, so a right-to-left language is drawn left to right there.
- `meta.made_by` is `ai` when AI made the translation. The app then says so beside the language
  choice. Leave it out of a translation you wrote yourself.

A translation kept by the project also ends with a long `made_from` block. It says which English each
line was made from, so that when the English changes, the app shows the new English instead of a
translation that is no longer true. You can ignore it: a line you change yourself keeps showing for
as long as the English behind it stays the same, and a file of your own needs no such block.

Note: `schemas/locale.toml` in the source code is about real **places** (the town the simulation
is set in, its climate and soil), not languages. There is no schema file for the word files; the
tests described below are their checks.

## Changing the words of the app

1. Open your data folder (**Settings**, then **Data**, then **Open** beside "Game data (modding)")
   and open `i18n/en.json` in Notepad (or the file of the language you use).
2. Find the words you want to change. Notepad's Find (Ctrl+F) on the words you see on screen is
   the quickest way.
3. Change the words between the quotes. Leave the key (the part before the colon) exactly as it is.
4. Save the file and **restart the app**.

The desktop app reads the word files once, when it starts. A change shows at the next start.

Your file can change words but cannot take them away: the app starts from the words built into
it and lays your file over them, key by key. A key missing from your file keeps the built-in words.

## Starting a new language

Say you want Portuguese.

1. In the `i18n` folder, make a new file called `pt.json` (the language's code, then `.json`).
2. Write the `meta` block and the first few keys you translate. Copy each key from `en.json`
   exactly, and put your words in place of the English:

   ```json
   {
     "meta": { "language": "Português", "code": "pt", "short": "PT", "direction": "ltr" },
     "common": { "save": "Guardar", "cancel": "Cancelar" },
     "settings": {
       "language": "Idioma",
       "language_coverage": "{{name}} ({{done}} de {{total}} palavras traduzidas)"
     }
   }
   ```

3. Save it as **UTF-8** (Notepad's "Save as" offers the choice), so letters like "ê" survive.
   Choose plain UTF-8, not "UTF-8 with BOM": the app's JSON reader does not skip the extra
   mark that choice puts at the start of the file.
4. Restart the app.
5. Press the language button, the one that shows the language in use in short ("EN"; yours will say
   what you wrote after `short`): with the four corners it
   is on the dark yellow at the top right; with the two rows, near the right end of the bar; with
   the one-row bar, at the top right of the Menu page. Your language is in its list by its own name.
   Choose it: the app changes language at once. **Settings**, then **Basics**, then **Language**
   has the same list with a count beside each, such as "Português (4 of ... words translated)": how
   many of English's keys you have.

You do not have to translate everything before trying it. Translate a page at a time and
watch the count grow.

The same language list is offered on the first run, with the language that best matches your
computer's own already chosen.

### Rules for translated words

- **Keep every `{{name}}` exactly.** These are placeholders the app fills in (a person's name, a
  number). You may move them within the sentence, but never translate or drop them, and never add
  one the English does not have.
- **Keep every `[[word]]` mark.** A word in double square brackets is a glossary word: the app
  underlines it and shows its explanation. `[[relay]]` shows "relay"; `[[verified|verified_member]]`
  shows "verified" and opens the glossary entry `verified_member`. Translate the shown part (before
  the `|`), and keep the part after it as it is. A mark with no `|` names the entry with the shown
  word itself, so when you translate that word, add `|` and the original term:
  `[[retransmisor|relay]]`.
- **Counts have two forms.** A key ending in `.one` is the words for exactly one, and the same
  key ending in `.other` for any other number (`{{n}}` is the number). Languages with more than
  two plural forms are not supported yet.
- **Only keys English has.** A key English does not have is never shown.

### The longer texts

The dictionary, the help beside each page, the how-tos and the Library's documents are not in
`en.json`: each is a file of its own in your data folder. A translation of one goes under your
language's folder in `i18n`, by the same path. `help/topics.json` in Portuguese is
`i18n/pt/help/topics.json`:

```json
{
  "words": {
    "topics/identity/title": "A sua identidade"
  }
}
```

Each line's name is the way to the English words: the group, the entry, the field. In a list, use the
entry's own `id` where it has one, and otherwise its place, counting from 0. What you leave out shows in
English. On the desktop the longer texts are read again when you change the language.

The game's own things (items, recipes, plants, creatures, quests) are tables, and theirs is the
shortest file of all. For `items.csv` in Portuguese it is `i18n/pt/items.csv.json`, each line named by
its column and the exact English words:

```json
{
  "words": {
    "name/Iron Beads": "Esferas de ferro",
    "name/Hammer": "Martelo"
  }
}
```

The other lists work the same way: gear, materials, chemistry, wounds and treatments, garden pests,
machines, building pieces, rooms, the crew, the maps' layers. Which columns of which file are words is
listed in `i18n/translating/texts.json`. The planets, the constellations, the lessons, the donation
answers and the laws are JSON files, and theirs name each line by the way to it, as the help's above does.

Only names and descriptions belong here, never an `id`. The desktop app shows them wherever the thing
appears, as soon as you choose the language.

A Library document is translated a section at a time, in `i18n/pt/library/` under the document's own file
name. The easiest way to start one is the project's tool (below) with `--texts`.

### Letters from other scripts

The app ships fonts for every living writing system, Chinese, Japanese and Korean among them, so a
translation shows its letters on any computer.

## Correcting a translation

A line that reads wrong is worth telling us, even one word. Two ways:

- **In the app or on the website:** open the **Bugs** page (Settings, beside the language, has a
  **Correct a translation** button that goes there) and write the words you see and better ones.
- **In the source code:** `node scripts/i18n-translate.js set zh nav.home "首页"` changes one line and
  remembers the English it was made from. Before changing many lines, read
  `data/i18n/translating/zh-terms.json` or `es-terms.json`: the one word the app uses in that language for
  each thing.

## Translating with the project

To translate many lines at once, from the source code's folder:

1. `node scripts/i18n-translate.js status` says how much each language has, and how much is outdated
   (the English changed after the line was translated).
2. `node scripts/i18n-translate.js batch zh --out my-batch` writes what is missing or outdated into text
   files: a number, the key, what the line is (a button, a hint, a heading) and the English on each line.
   A line above them says who reads that part of the app and in what mood, from
   `data/i18n/translating/areas.json`; your language's own terms file can add under `voice` how you make
   that mood. Beside each file stands one page to read first, `batch-01.sheet.md`: the rules, the words
   those lines need and ten examples. To begin a language, take the starter set first
   (`--starter all`; `node scripts/i18n-translate.js starter zh` counts it): what somebody meets in their
   first hours. Its part `together` (chat, groups, voting, the market) is enough to be of use alone.
3. Write a file with the same name ending in `.zh.txt` beside each: the number, `|`, and your words. A
   file that holds a Library document gives each piece under a line like `<!-- 3 | library/... -->`
   instead: answer that whole file the same way, each piece under a line `<!-- 3 -->` with its number.
   Where a line shows `= ...` under it, the same English is already translated elsewhere: write `12|=` to
   take that, if it says the same here.
4. `node scripts/i18n-translate.js merge zh my-batch/batch-01.zh.txt` checks each line and puts the good
   ones in. It names any line that lost a placeholder or a mark, and says which lines to look at again (a
   number that changed, a label too long for its button). `doubts zh --list` looks at the whole language.

Put your language's code in place of `zh`. For the longer texts, add `--texts all` to each command, or one
of the names in `data/i18n/translating/texts.json`, such as `--texts dictionary`.

## Checking your file

In the app: if Settings, Data lists your file under "Not used this run", the app could not read
it (usually a missing comma or quote) and used its built-in words. This works for the five
languages the app ships. A broken file of a **new** language is only skipped, with a line in the
app's log (`game.log`), and the language is missing from the list.

In the source code, the project's checks look at every word file:

- `tests/i18n_lint.rs` (run by `just lints`) refuses a word file whose `meta.code` is not its file
  name, that has no `meta.language`, that holds a key English no longer has, or that uses a
  `{{placeholder}}` the English does not.
- `node scripts/i18n-translate.js check` (or its tests, `scripts/tests/i18n-translate.test.js` and
  `i18n-texts.test.js`) refuses a line that lost a placeholder, a glossary mark, a tag, a line break, or
  one half of a `.one` / `.other` pair, and a document that lost a heading or a link, or that holds a
  line left over from an answer file. A line whose English has changed since is outdated, never refused.
- `scripts/tests/glossary-terms.test.js` refuses a `[[mark]]` naming no glossary entry, or a
  half-written mark.
- `scripts/tests/i18n-web.test.js` checks the website's copy of English (below), and
  `scripts/tests/first-run-language-web.test.js` checks how the first run picks a language.
- `src/gui/translation_fit_tests.rs` draws the app's pages in Spanish and in English with the text at 200%,
  and names each page where Spanish has more words cut off, pushed off the screen, broken in two or written
  over others. Shorten the line it names, or mend the page's layout. `scripts/tests/translation-fit-web.test.js`
  does the same for the website, at 200% and on a phone; it opens a browser some two hundred times, so it runs on
  GitHub, and here with `HOS_FIT=1` before it, or `HOS_FIT=settings,library` for those pages alone.

Run the node tests from the source code's folder, for example:

```
node --test scripts/tests/i18n-web.test.js scripts/tests/glossary-terms.test.js
```

## The website

The website reads the same files, from `/data/i18n/<code>.json`, when a page loads. Its English
and its list of languages are written into `web/shared/i18n-en.js` by a script, so after changing
`en.json`, or adding a language, run from the source code's folder:

```
node scripts/gen-i18n.js
```

`i18n-web.test.js` fails while that copy is out of date.

The front page's search needs one file you write yourself, not a translation: the words people type in
your language. Copy `data/i18n/zh/front_door/search_words.json` to your language's folder and replace its
rows. A row holds words that mean the same thing to someone in trouble, and only those: a near match in
a row about health sends a person to the wrong guide. Try words said of plants and of people alike ("died", "sick")
the way someone would say them of themselves. End a row with the English words the guides use, so it
also finds guides nobody has translated yet. Keep the `names` line as it is: it lets every plant's name in your
language (from your `plants.csv.json`) find the guides for plants. The `alone` rows are for a person in danger: write
what a frightened person types, then ask someone who has not seen your rows for some sentences, and try them.

One line of an `alone` row can stand for many sentences:

- `...` is any words, or none: `can't find ... pulse` fits "I can't find his pulse".
- `a/b` is either word: `took ... pills/tablets`.
- `someone` is any word of the file's `people` list, such as nan, he or baby:
  `someone ... collapsed` fits "my nan has collapsed".
- Apostrophes do not count: "can't" and "cant" are the same. Nor do accents, anywhere in the file:
  "corazón" and "corazon" are the same, so write each word once, as it is spelled.

People in a hurry also write what they hear. `sounds`, a list of [as written, as heard], says which letters of
your language sound alike: with `["z", "s"]` and `["ce", "se"]`, "balaso" is "balazo". It counts only for the
`alone` rows, and is done in the list's order. `data/i18n/es/front_door/search_words.json` has one to copy from.

While a guide is still in English, a short word of yours can begin an English one: "menta" (mint) begins "mental".
Put a space after such a word in its row, `"menta "`, and only the whole word counts.

In a language written without spaces, only `...` works: `吃了...药` fits "他吃了很多药". A phrase there is found
anywhere in what was typed, so make it long enough not to sit inside an everyday word. The first row that
fits decides, so put what cannot wait a minute, such as somebody who is not breathing, at the top.

## Adding new words to the app (for developers)

A new key in the program needs its English words in `en.json`. Add them with
`node scripts/i18n-add.js`, never by hand-writing words into the program. How keys, hints and
glossary marks fit together, and the checks that hold them: [Words and i18n](https://github.com/Shaostoul/Humanity/blob/main/docs/design/words-i18n.md)
(sections 2.4, 2.5 and 3).

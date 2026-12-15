# Translating HumanityOS

**Checked against the code 2026-12-11:** `crates/humanity-core/src/i18n.rs` (how the desktop app
reads the words), `web/shared/i18n.js` and `scripts/gen-i18n.js` (the website), the Language
choice in `src/gui/pages/settings.rs`, and `tests/i18n_lint.rs`. The example file below was
checked against English with the same rules the test uses.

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
may only go down), and the help topics in `help/topics.json` are not in the word files yet.

## Where the files live

`i18n` in your data folder, one file per language, named by its language code:

| File | Language | Words |
|---|---|---|
| `en.json` | English | Every key: the full list, and the fallback for all the others. |
| `es.json` | Español | About 40 keys so far. |
| `fr.json` | Français | About 40 keys so far. |
| `ja.json` | 日本語 | About 40 keys so far. |
| `zh.json` | 简体中文 | About 40 keys so far. |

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
     "meta": { "language": "Português", "code": "pt", "direction": "ltr" },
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
5. Open **Settings**, then **Appearance**, then **Language**. Your language is in the list,
   shown as "Português (4 of ... words translated)", counting how many of English's keys you
   have. Choose it: the app changes language at once.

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

### Letters from other scripts

The app ships no Chinese, Japanese or Korean fonts. It draws those letters, and any others its own
fonts lack, with the fonts installed on your computer. If you see empty boxes, install a font for
that language through your system's settings.

## Checking your file

In the app: if Settings, Data lists your file under "Not used this run", the app could not read
it (usually a missing comma or quote) and used its built-in words. This works for the five
languages the app ships. A broken file of a **new** language is only skipped, with a line in the
app's log (`game.log`), and the language is missing from the list.

In the source code, the project's checks look at every word file:

- `tests/i18n_lint.rs` (run by `just lints`) refuses a word file whose `meta.code` is not its file
  name, that has no `meta.language`, that holds a key English no longer has, or that uses a
  `{{placeholder}}` the English does not.
- `scripts/tests/glossary-terms.test.js` refuses a `[[mark]]` naming no glossary entry, or a
  half-written mark.
- `scripts/tests/i18n-web.test.js` checks the website's copy of English (below), and
  `scripts/tests/first-run-language-web.test.js` checks how the first run picks a language.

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

## Adding new words to the app (for developers)

A new key in the program needs its English words in `en.json`. Add them with
`node scripts/i18n-add.js`, never by hand-writing words into the program. How keys, hints and
glossary marks fit together, and the checks that hold them: [Words and i18n](https://github.com/Shaostoul/Humanity/blob/main/docs/design/words-i18n.md)
(sections 2.4, 2.5 and 3).

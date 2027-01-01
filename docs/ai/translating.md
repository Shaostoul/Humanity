# Translating HumanityOS (the brief for whoever translates)

For the HumanityOS cloud project (the Duet), for Grok since 2027-01-01 (the table below), and for
anybody after it. How the system works inside, and why: [words-i18n.md](../design/words-i18n.md),
sections 9 to 12. Its general rules still hold: [cloud-project.md](cloud-project.md) (pull requests,
never code). Everything here runs on Linux with Node alone.

## Where things stand (2026-12-25)

| Language | File | State |
|---|---|---|
| Simplified Chinese | `data/i18n/zh.json`, `data/i18n/zh/` | Complete but for what English gained this week. Keep it so |
| Spanish | `data/i18n/es.json`, `data/i18n/es/` | Complete on December 30, 2026: the app, the website, the guides, Help and the dictionary. No Spanish speaker has read it |
| French | `data/i18n/fr.json`, `data/i18n/fr/` | The starter set but for its first aid part. No speaker has read it |
| Russian | `data/i18n/ru.json`, `data/i18n/ru/` | The first hours and the home are in Russian. No speaker has read it |
| Japanese | `data/i18n/ja.json`, `data/i18n/ja/` | The first hours and the home are in Japanese. No speaker has read it |
| German | `data/i18n/de.json`, `data/i18n/de/` | The first hours and the home are in German. No speaker has read it |
| Bengali | `data/i18n/bn.json`, `data/i18n/bn/` | The starter set but for its first aid part. No speaker has read it |
| Indonesian | `data/i18n/id.json`, `data/i18n/id/` | The starter set. No speaker has read it |
| Portuguese | `data/i18n/pt.json`, `data/i18n/pt/` | The starter set. No speaker has read it |
| Hindi | `data/i18n/hi.json`, `data/i18n/hi/` | The starter set. No speaker has read it |
| Filipino | `data/i18n/fil.json`, `data/i18n/fil/` | The starter set. No speaker has read it |
| Ilocano | `data/i18n/ilo.json`, `data/i18n/ilo/` | Begun 2026-12-26 for a village in Kalinga: the starter set is done, about 74,000 of 538,000 words. No speaker has read it yet: the first aid guide, the water how-tos and the lines about accounts come first |

`node scripts/i18n-translate.js status <code>`, and the same with `--texts all`, gives today's count.
Traditional Chinese is not started, on purpose: do not make one by converting the Simplified.

## Who writes which language (from 2027-01-01)

The operator wants every language that has begun to reach 100%. One helper writes a language and the other reads it, so each
text meets two different models, and no two helpers change the same file.

| Language | Writes | Reads |
|---|---|---|
| Spanish, Simplified Chinese | The Duet | Grok |
| French, Japanese, German, Russian | The Duet, which has them begun | Grok |
| Portuguese, then Indonesian, Hindi, Filipino, Bengali | Grok, one after the other | The Duet |
| Turkish | The contributor of pull requests 211 and 215. Ask there before anybody else writes a part | The Duet |
| Ilocano | The Duet, last | A speaker: little of it is on the web to learn from |

The reader looks at about one line in twenty and at every line on safety, and answers on the pull request. First aid, safe
water, medicines and electricity still wait for a person who speaks the language.

## The order

1. **The Spanish gaps a visitor meets on the website**: the Library page, the How-to page, the example
   home, about 1,400 words of buttons and headings (the names of how-tos add some).
   `batch es --groups library,game_example,keep_time` and `batch es --texts "how-to page"`.
2. **The issues, as far as they are words:**
   - 126 (a time in English inside a Spanish line): translate the group `keep_time`, and add it to the
     part `together` in `data/i18n/translating/starter.json`, so that every new language gets it.
   - 127 (the "AI translated this" line stands in English): translate `library.translated_by_ai`, and
     add that key to the part `safety and first aid` in the same file.
   - 128 (Spanish permit lines said a guest may build): the words are right on main since
     `4172fd4f1c`. Compare the six lines it names with the English once more, then close it.
   - 130 (the Roadmap's themes and "Read more" in English): both pages read `data/roadmap.json`
     straight, so the code has to change first. Say so on the issue; translate when that is done.
3. **The rest of Spanish.**
4. **New languages, one at a time:** Hindi, French, Portuguese (Brazil), Indonesian, Bengali, Russian,
   Arabic, Urdu, Japanese, German, Filipino, Ilocano.

Within each language: the starter set, then the rest of the app with the server's pages, then the
developer pages, then the laws. And at the start of every round, the lines whose English changed in the
languages already there: `status zh --list`, `status es --list`. They come before new ones.

**Taken.** These have new English and new translations that are finished but not on main yet. Leave them
in every language until main has the new English: `mission.situation_disaster_body`,
`technical.replication_body`, `orgs.perm.announce_post`, `roadmap.items.trading` (it goes) and
`roadmap.items.giving` (it comes), and the `line` of `roadmap.items.` `big_picture`, `crafting`,
`earned_trust`, `locked_keys`, `market`, `profile_copies`, `real_or_game`, `signed_updates`, `worlds`.
Never translate from a branch: only English that is on main.

## Where the words live

- **The app's and the website's lines**: `data/i18n/en.json` is the source, `data/i18n/<code>.json` the
  translation. Beside its words it keeps `made_from`, a fingerprint of the English each line came from.
  When the English changes, the line is outdated and both apps show English until it is done again.
  Only the tool writes fingerprints, so lines go in through `merge` or `set`, never by typing.
- **The longer texts** (help, how-tos, dictionary, guides, names of items, plants and recipes, laws,
  the wallet guide): the English stays in its own data file, the translation is `data/i18n/<code>/`
  with the same path and `.json` behind it (a guide stays `.md`). `data/i18n/translating/texts.json`
  lists all of them. The tool sees them with `--texts all`, or `--texts "<name>"` for one kind.
- **What steers a translator**, in `data/i18n/translating/`: `<code>-terms.json` (rules, voice, words,
  checks), `areas.json` (who reads a page, in what mood), `careful.json` (lines where a mistake hurts),
  `starter.json` (what a new language gets first).

**Generated, never edited by hand:** `web/shared/i18n-en.js`, `data/i18n/<code>/how_to/index.json`,
`data/library/index.json`, `data/library/search-index.json`. When a merge clashes in one, take either
side and run its generator again.

## The work, step by step

```
node scripts/i18n-translate.js batch es --groups library --out /tmp/b --name lib   # what is missing or outdated
#   writes lib-01.en.txt (the lines), lib-01.sheet.md (rules, words, examples), lib-01.json
#   also: --starter "home", --texts all, --not-careful, --words 4500 (the size of one file)
# write lib-01.es.txt beside it: one line each, <number>|<translation>   (<number>|= takes the offered one)
node scripts/i18n-translate.js merge es /tmp/b/lib-01.es.txt                       # refuses a broken line by name
node scripts/i18n-translate.js pairs es --groups library --out /tmp/p              # both side by side, for the reader
node scripts/i18n-translate.js merge es /tmp/p/<file>.es.txt --partial             # the reader's corrections
node scripts/i18n-translate.js set es nav.home "Inicio"                            # one line
node scripts/gen-i18n.js                                                           # after every merge
```

For the longer texts give `--texts all` (or the kind) to `merge`, `pairs` and `set` too. Read the
sheet first: it holds the rules and only those words that stand in that batch. `batch` fills a name by
itself when the same English is translated elsewhere: read those lines in `git diff` ("Home" the
place is not "Home" the page).

**Two readers.** Whoever translates does not check it. A second reader compares every line with the
English. A line in `careful.json` (danger, medicine, money, consent, keys, deleting) and every safety
guide gets a third, who sees only the translation and writes back in English what it says. That reader
found what comparing had missed: a list of things not to do that read as things to do.
A smaller model may draft only what `batch --not-careful` gives, and never without the second reader.
Measured: about 30,000 tokens for 1,000 words, readers included; helpers with three or four batches
each, and file tools only, cost half of helpers with one.

**Checks, all green before a pull request:**

```
node scripts/i18n-translate.js check && node scripts/i18n-translate.js check es --texts all
node scripts/i18n-translate.js doubts es ; node scripts/i18n-translate.js terms es ; node scripts/i18n-translate.js labels es
node scripts/gen-i18n.js --check && node scripts/i18n-web.js --html-check
node scripts/build-library.js --check && node scripts/build-how-to.js --check
node scripts/check-encoding.js --all && node scripts/check-doc-links.js
node --test scripts/tests/i18n-*.test.js scripts/tests/translation-help.test.js scripts/tests/help-topics.test.js
```

The second line only gives hints: look at each, change what is wrong. GitHub's Verify runs the rest,
with the tests that need a compiler.

## Cutting the work

- One language and one area a pull request, about 5,000 to 15,000 words, named so: "Spanish: the
  Library and How-to pages". Say in it how many lines, who read them, and what is still open.
- Two pull requests in one language change the same file. Start the next from the branch of the one
  before, and say so in it. Different languages do not touch each other.
- Main may be closed for days: pull requests wait open, and the orchestrator merges them in order.
- No change of English in a translation's pull request. Where the English is unclear or wrong, open an
  issue with the key; do not guess in the translation.
- Commit files by name. Update the language's line in the table above in the same pull request.

## Marks that must survive

- `{{name}}`: exactly as often as in the English, never translated, moved where the language wants it.
  It may hold a person of any gender, one thing or many: build the sentence so that every one fits.
- `[[shown|term]]` opens a dictionary card. Translate the shown part and keep the term: `[[relay]]`
  becomes `[[retransmisor|relay]]`. As many marks as the English has.
- `.one` and `.other` are one and many. HTML tags, `**bold**`, line breaks (`\n` in a batch), a space at
  the start or the end of a piece: all kept.
- A button or page named in a sentence carries that language's own name for it (`labels` finds misses).

## Never translated

HumanityOS, Project Universe and other product names; people's names; `#channel` names; key names
(Ctrl, W); commands (`/redeem`), file names, paths, web addresses; units and chemical formulas; licence
texts; ship addresses ("3 Street 17"); names of algorithms. Also not: what people write in chat, release
notes, and the project's own documents under `docs/`. A source keeps its title, with the meaning after it.

## Voice and words

One voice a language, in its `meta` (`voice`, `voice_why`), chosen before the first line; no switch
between formal and informal, no dialect until its speakers ask for one.

- **Chinese**: 你, never 您; 我们 for the project; as written on the mainland; short, no cheering ！.
- **Spanish**: tú, never usted or vos; understood in all of Latin America and the United States; warm and
  plain; wording that fits everybody, with no @, x or (a); buttons in the infinitive (Guardar).

`zh-terms.json` and `es-terms.json` are the word lists, and `terms <code>` holds a file to them. The ones
that hurt when wrong:

| English | Chinese | Spanish | Never |
|---|---|---|---|
| recovery phrase | 恢复短语 | frase de recuperación | "seed phrase" in any language |
| key (cryptographic) | 密钥 | llave | clave (a password to many) |
| passphrase | 口令 | frase de contraseña | the word for password alone |
| tip (money given) | 打赏 | propina | a word for charity |
| commission | 佣金 | comisión | a word for a fine or a tax |
| lye | 烧碱 (first time: 烧碱（氢氧化钠）) | soda cáustica | lejía (bleach to many) |
| bleach | 漂白水 | cloro para ropa | lejía, lavandina |
| reactor | 反应堆 | reactor | |
| coming later | 稍后推出 | más adelante | a word that promises soon |

A new word that many lines will share goes into the list in the same pull request.

Words about coins and money say facts only: never "safe", "risky", "verified" or "scam" where the
English does not, and never that a coin funds or supports HumanityOS.

## Safety texts no speaker has checked

AI makes these translations, and the app says so beside the language choice (`meta.made_by: "ai"`).
The guides on first aid, illness and safe water also say it at their top, in that language: no person who
speaks it has checked this guide yet. That note stays until a speaker has read that guide and said so.
Doses, times, temperatures and steps stay exactly as in the English. Never soften or drop a warning. Never
add a telephone number, a dose or a product from memory: a number for another country needs an official
source and a dated finding first, as in
[emergency numbers](../reference/findings/2026-12-25-emergency-numbers-spanish-speaking-countries.md).

## A new language from nothing

1. Decide the voice and write `data/i18n/<code>.json`:
   `{ "meta": { "language": "Français", "code": "fr", "direction": "ltr", "made_by": "ai", "voice": "...", "voice_why": "..." }, "made_from": {} }`.
   The name stands in the language's own letters. For French and Japanese, fill in the file that is there.
2. Write `data/i18n/translating/<code>-terms.json` with the parts of `es-terms.json`: `about`, `rules`,
   `checks` (words to avoid), `voice` (area by area), `terms`. Settle about 300 shared words first, the
   table above before all: every batch leans on this file.
3. The starter set (about 73,000 words), smallest part first: `starter <code>` lists the parts;
   `batch <code> --starter together`, then `"first hours"`, `home`, `"safety and first aid"`, each once
   without and once with `--texts all`.
4. `node scripts/gen-i18n.js`, and both apps list the language by themselves; no code is needed.

What waits for code, so open an issue and take the next language meanwhile:

- **More than two forms for a number** (Russian, Arabic): section 12 of words-i18n.md has the table. In
  Hindi, French, Portuguese and Bengali nought counts as one: write `.other` so that "0" reads well too.
- **Right to left** (Arabic, Urdu): the pages must be mirrored first.

For a small language (Ilocano) ask a speaker to read before anything about danger goes out.

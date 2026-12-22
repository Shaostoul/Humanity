# The Library's catalog of things

<!-- planned files: data/things/sections.csv data/things/text/ -->

**Status:** rung 1 built 2026-12-08 (both apps). Rungs 2 to 7 planned below.
**Owner files:** `data/things/` (the catalog's two data files), `src/gui/pages/library/things.rs`
(the model), `things_view.rs` (the list in three views), `things_entry.rs` (one thing's entry),
`web/pages/library-things.js` (the website's twin of all three), `tests/fixtures/catalog/` (the
answer both apps are held to).

## 1. What was asked

The operator, 2026-12-08, verbatim:

> "On the library page we should have categories for all the objects/things/stuff for the game for
> real life stuff. We need to define what makes each item, how they work, what they are, their stat
> ranges, the lore/benefit (like IR glasses). We want to make easily searchable lists so people can
> learn about all the different plants. Like not just the grow stats for onions, garlic, etc. but
> also the medicinal/harmful effects. Any cool history about the plant. That way when someone picks
> up an item they can learn what it truly is. This way we can teach about their real-life counter
> parts in-game. There's a good chance no one will ever actually use a fork in game but, it'd still
> be cool to learn about all the different forks and their purpose. Maybe a way to view each list as
> a tiled list, detailed list, spreadsheet, etc."

So the catalog is a teaching tool first. Every thing the game holds (a plant, a creature, an item, a
material, an element, an enchantment, a mount, a recipe) gets an entry that says what it truly is,
how it works, what it is made of, its numbers and where they sit among its kind, what it is good
for and what harms, its history, and how the game uses it. The game is the way in: pick up a garlic
bulb and the entry teaches real garlic.

## 2. The rules that shape it

- **Native first, the website mirrors.** The egui page is the source; `library-things.js` follows it.
- **Infinite-of-X.** A list of things is a ROW of `data/things/categories.csv`; a column a list shows
  is a row of `data/things/columns.csv`. No Rust or JavaScript array names a list or a column.
- **Moddable with a text editor.** Both files are CSV with their columns explained in `#` comments;
  a modder adds a list by adding a CSV and one row, and the Library shows it (proved by a test).
- **One word source.** Every word around the data is a key in `data/i18n/en.json` (`things.*`,
  `library.things`); each list, shelf and column has its words and a plain-language hint by key.
- **Theme tokens only**; **every window fits a phone** (the Library's two panes become one at a
  time on a phone, `widgets/one_pane.rs`).
- **Two realities.** The catalog is the real-life side; the game's rules for a thing show beside the
  facts, labelled as the game's, never mixed with them.
- **Made up stays apart** (docs/design/respawn-and-revival.md 4.4 and 4.5). Magic, monsters, alien
  life and what only they give are marked made up by data rules and are listed in their own view,
  never in the real list.
- **Never invent a fact.** Rung 1 shows only what the data already holds. Prose about a thing
  (history, uses, hazards) comes later, cited claim by claim, and goes through a refutation pass
  before it ships (a review of species records once refuted 48 of 60; memory
  `project_teaching_data_needs_refutation`).

## 3. The data: two small files over the lists that already exist

The catalog adds no copy of anything. It READS the lists the game already reads (`plants.csv`,
`creatures.csv`, `items.csv`, `attachments.csv`, `equipment.csv`, `mount_kinds.csv`,
`components.csv`, `recipes.csv`, `materials.csv`, `chemistry/*.csv`, `status_effects.csv`,
`enchantments.csv`) through two files of its own.

### 3.1 `data/things/categories.csv`: the lists

One row a list: `id,shelf,file,key,name,text,group,sub,listed,joins,skip_when,made_up_when`.

| Column | Meaning |
|---|---|
| `id` | The list's id (its words are `things.cat.<id>` and `things.cat.<id>_hint`). |
| `shelf` | The row of buttons it sits on: `living`, `made`, `matter`, `game` (words `things.shelf.<shelf>`). |
| `file` | Its CSV under `data/`. |
| `key` | The column naming each row (usually `id`; elements use `symbol`). |
| `name`, `text` | The columns holding the name and the one-line sentence. `<list>.<column>` borrows them from another list by the same key (attachments take their names from items). |
| `group`, `sub` | The columns holding its kind and narrower kind (the filter chips, the Kind column). |
| `listed` | `no`: the list is not shown on its own; its rows only add numbers to the same thing's entry elsewhere (equipment adds warmth, armour and range to items). |
| `joins` | The list whose ids it shares (attachments and equipment are items). A joined row is shown once in "All", under its base. |
| `skip_when` | Rows to leave out, `column=value`, `column=start*` or `column=*` (any value), joined by `|`. |
| `made_up_when` | The same conditions, marking a row made up for the game. |

### 3.2 `data/things/columns.csv`: what each list shows

One row a column: `category,field,unit,kind,link,split,part,table,side,inherit,pair`.

| Column | Meaning |
|---|---|
| `category`, `field` | The list and its CSV column. |
| `unit` | Shown after the number and in the spreadsheet's heading: `kg`, `°C`, `mol/m²/day`, `W/(m·K)`. |
| `kind` | `number` (sorted as numbers, a range bar on the entry), `flag` (true/false as yes/no), `list`, `link`, or text. |
| `link` | For a link: the list its ids belong to. |
| `split`, `part` | How a cell holds several values (`|` or `:`), and which piece of `id:amount:...` is the id. |
| `table` | `y`: one of the spreadsheet's and the detailed list's columns. |
| `side` | `real` (a fact about the real thing), `game` (a rule of the game), or either. |
| `inherit` | `y`: a thing ONLY made-up rows name through this link is made up too (a dragon's scale is made up when only dragons drop it). |
| `pair` | `<list>.<column>`: rows of that list whose column names any of the same ids (an attachment's `fits` and another's `offers`: "Mounts on", "What mounts on it"). |

Every column's words are `things.field.<field>` (or `things.field.<list>.<field>` where a list means
something else by it) with a `_hint`, written in plain words. A reverse link's heading is
`things.back.<list>.<field>` ("Harvested from", "Used in", "Dropped by"). A cell that is an id
("root_fill", "wetland") is said as `things.value.<field>.<id>`, else `kinds.<id>`, else the id's own
words (`value_word` in `things.rs`, `valueWord` in `library-things.js`); names, sentences and units in
another language come from `data/i18n/<code>/` (words-i18n.md section 10).

### 3.3 Problems are shown, not hidden

A file that cannot be read, a column `columns.csv` names that its file lacks, a link to a list that
does not exist, a row named twice: each becomes a line under "N problems reading the files" at the
top of the catalog, in words, for whoever edits the files. Both apps' tests require the shipped data
to read with none.

## 4. The views

One toolbar for all three views:

- **Search**: every word must be in the thing's name, id, kinds or sentence. Best match first while
  searching (the name equal to the search, then starting with it, then containing it, then holding
  all its words), ties by name with a leading The, A or An set aside, as the Library's rail sorts.
- **Real things / Made up for the game**: two chips; never both in one list.
- **The lists**: "All", then a row of buttons per shelf, each with its count.
- **The kinds**: within a chosen list, its group column's values as chips.
- **The view**: Tiles, List, Spreadsheet (`widgets/view_toggle.rs` `show_choices`, a picture each;
  the web's `.view-toggle` with `.view-list`).
- **The order**: best match, name, list, kind, or any of the list's columns (the spreadsheet sorts by
  a click on its heading; a second click reverses it; empty cells stay last either way).

The three views draw [`Things::visible`] for the same query and nothing else, so they cannot
disagree: **Tiles** (a card each, its name, list and kind, its first two numbers, the made-up
mark), **List** (a row each: name and kind, its sentence on one line, up to five numbers),
**Spreadsheet** (the list's columns with their units; in "All", Name, List and Kind). Each column is
at least as wide as its whole heading, unit included; wider than the window, the table scrolls
sideways (native and web alike).

## 5. The entry

What it shows, in order, all from the data:

1. Its name, its list and kinds, the made-up mark and a line saying so when it is made up.
2. The data's sentence.
3. **The real thing**: the columns marked `real`, each number with its unit and a bar placing it
   between the least and the most of its kind ("0.2 to 3 among 45 of its kind"). No bar when
   fewer than two of its kind have the number, or when they all hold the same one ("0 to 0"
   teaches nothing).
4. **In the game**: the columns marked `game`.
5. **Details**: the rest.
6. **Also in &lt;list&gt;**: the same thing's rows in lists that share its id (an item's equipment
   numbers, its attachment row).
7. **Mounts on / What mounts on it**: the pairs.
8. **Where it is used**: every row of every list that names it, grouped by the list and column
   ("Harvested from", "Used in", "Made by", "Dropped by", "Good neighbour of").
9. **Words to know**: the Dictionary's terms found in its name and sentence; a click opens the term.
10. **Every value in its files** (folded): each column of each file it is in, exactly as written.
11. "From data/&lt;file&gt;": where every value came from.

Links open the entry they name; an id no list holds is shown as words ("steel (not in any list)"),
never as a link that goes nowhere.

### 5.1 The entry text to come: shape and who fills it (rung 3)

Prose about a thing lives in data, one file per list, so a modder and a translator edit text, not
code: `data/things/text/<list>.csv`, one row per CLAIM:

```
thing,section,claim_key,source,quote,checked
garlic,history,garlic.history.1,usda-plants-alsa,"<the source's words>",2027-01-04
garlic,hazards,garlic.hazards.1,ncbi-...,"...",2027-01-04
```

- `section` is one of the entry's parts, itself data (`data/things/sections.csv`: `what`, `how`,
  `made_of`, `history`, `benefits`, `hazards`, `medicinal`, `in_game`), so a new part is a row.
- The words people read are `claim_key` in `data/i18n/en.json` (so they translate and get
  `[[glossary]]` marks); the CSV holds only the claim's id, its source and the source's own words.
- `source` is an id in `data/sources/registry.json`, the citation registry the Library already uses,
  and `quote` is the passage that carries the meaning, so a reader (and a critic) can check it.
- **One source line per claim**, never a paragraph with a reference list at the end: a claim that
  is refuted is removed alone.
- **Medicinal and harmful effects** carry the source's own hedge ("traditionally used for",
  "evidence is limited") and never dosing; a toxic or lethal hazard is shown first in its section,
  in the danger colour, as the Library's "What there is to learn" view marks its lethal topics.

**Who fills it:** research agents, one list at a time (the `botanist` agent for plants, a creature
agent for animals, a materials agent for materials and elements), each writing claims only from
primary or authoritative sources (extension services, USDA, FAO, peer-reviewed reviews, museum and
standards bodies) and recording the source's own date; then a `critic` agent tries to refute every
claim against its quote, and only claims that survive ship. The `checked` date says when; a test
refuses a claim with no source, no quote, an unknown source id, or a key with no words.

## 6. Made up, by rule

`made_up_when` marks plants and creatures whose type is alien (and creatures typed monster, demon,
spirit), items whose subcategory is alien or exotic, and enchantments whose flavour is magic.
`inherit` passes it on: a thing every naming row of an inherit link marks made up is made up too
(an alien plant's harvest; a monster's only drop). Joined rows take their base's mark. Enchantments
that touch real life (`touches_real`) are skipped entirely, as the enchantments design requires.
Left for rung 2: status effects mix real conditions with game buffs, and a few seeds of alien
plants are items the rules cannot reach; a `reality` column in those files will say it per row.

## 7. The game hook (rung 2)

"When someone picks up an item they can learn what it truly is." Rung 1 has the place to open
(`library::show_place(state, "thing/<list>/<id>")`, the same place the website's link names); rung 2
adds `library::show_thing(state, list, key)`, which opens it and goes to the Library, together with
its callers (a function nothing called was not kept, 2026-12-09):

- **Inventory**: each item's detail gets "What it truly is" (the item's id is its catalog key, since
  items.csv is the list), opening its entry.
- **Pickup**: the pickup notice offers the same for a thing never seen before; seen things are kept
  in the player's save (a set of keys), so the offer is made once.
- **Crafting**: a recipe's inputs and outputs, and a plant in the garden, open their entries.
- **The website**: `/library#thing/<list>/<id>` is the same link.

## 8. The website mirror

`web/pages/library-things.js` is the model and the views in one file, written to the same rules
(the CSV reading of `humanity_core::data_parse::parse_csv`, the same search, sort, made-up rules,
links and reverse links). `scripts/tests/library-things-web.test.js` and the native
`things_tests.rs` read `tests/fixtures/catalog/` and must both match every line of its
`expected.json`, so the two cannot drift; `tests/page_parity_lint.rs` pins that both read
`data/things/categories.csv`. The deploy publishes the tracked data CSVs beside the JSON
(`scripts/sync-web-root.sh`). The address grammar is shared: `#things`, `#things/<list>`,
`#thing/<list>/<id>`. The web draws a list a few hundred at a time with "Show N more"; the native
list draws only the rows on screen. Words to know read the dictionary the page already holds:
`library.html` loads `/shared/glossary.js` before its own scripts, and the Library's Dictionary and
Things take its copy through `glossary.whenLoaded`, so `glossary.json` is fetched once.

**With no data folder** the app reads the copies built into the exe (`embedded_data`): the two
catalog files and every list they name are built in, and
`the_catalog_reads_whole_from_the_built_in_copies` holds that. A list added to the SHIPPED data needs
its built-in line too; a modder's list in their own data folder needs nothing.

## 9. Performance at thousands of entries

On 2026-12-08: 3,743 rows across 16 lists, 141 of them made up. The design holds to 100,000:

- **Read once, lazily**: the catalog is read the first time Things opens (and again on "Read the
  files again"), never at boot.
- **Work done at reading**: each thing's search text, sort name, made-up mark, link targets and
  reverse links are worked out once per reading; a search is a substring test per thing.
- **The visible order is kept** while the reading and the query are unchanged (a `reuse::keeps`
  site, so the Dev page's "turn off all reuse" switch rules it out in one click).
- **Only what is on screen is drawn**: every row and tile is one height, so the views draw the
  rows inside the scroll area's window (`virtual_rows`); a list of 100,000 costs what a screenful
  costs.
- **Rung 7** (only if measured slow): an inverted word index for search, built at reading.

## 10. The rung order

| Rung | What | What it needs |
|---|---|---|
| **1 (built)** | The catalog in both apps from the two data files: three views, search, kinds, real and made up, sort, the entry with every value, links, reverse links, pairs, ranges and Words to know; phone layout; tests holding both apps to one answer. | Done. |
| 2 | The game hook (section 7); a `reality` column for status effects and the stragglers; field-specific words where a column means two things. | Inventory and pickup call `show_thing`; a seen-set in the save. |
| 3 | Cited entry text, plants first (what, how it grows, history, benefits, hazards, medicinal), then creatures, materials, elements. | `data/things/text/`, `sections.csv`, the citation test; botanist and critic runs per list. |
| 4 | More lists the data already has and the catalog does not show yet (vehicles, structures, furniture sets, foods and their nutrition, fabrics). | One row each in the two files, their words, and a built-in copy (`embedded_data`). |
| 5 | Pictures: each thing's icon or model render on its tile and entry (the asset already exists for many items). | An image column in categories.csv; the model viewer for 3D. |
| 6 | Comparison: pick two to five things and see them side by side; the spreadsheet's columns chosen and saved per list. | A selection in the view state; a saved column set per list. |
| 7 | Scale: an inverted search index, filters by number range ("grows in 60 days or less"). | Measured need first. |

## Earlier documents this replaces

Deleted 2026-12-19 in the docs condense pass (CLAUDE.md, Keep It Stupid Simple); each can still be
read from git at the commit named, for example `git show 1e9c3e1c5:docs/design/knowledge_tab_architecture.md`.

- `knowledge_tab_architecture.md` (at 1e9c3e1c5): the March 2026 plan for a "Knowledge tab" markdown explorer (a file tree, a rendered page and an outline, over an allowlist of folders), which the Library replaced.

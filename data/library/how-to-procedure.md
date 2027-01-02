# Writing a How-to procedure

**Checked against the code 2026-12-11:** `schemas/how_to.toml`, `src/how_to/` (the model, the
checker and the folder scan), `scripts/build-how-to.js`, and the example below run through the
checker.

This guide shows you how to write a procedure for the **How-to** page: a list of steps a person
ticks off, with questions to check that each part worked and help for when it did not. You do not
need any programming experience, only a text editor and some care with commas and brackets.

If you have never changed one of the app's files before, read
[Modding basics](/library#modding-basics) first: it explains where your data folder is and how to edit
a file safely.

## What is a how-to?

A how-to is one file describing one procedure: what it achieves and for whom, how long it takes,
the steps, how to tell it worked, what can go wrong and what to do then, and where its facts come
from. The How-to page (under **Library** in the menu) shows every how-to in the data folder, sorted
into categories, and lets a person tick the steps, answer the checks and come back later to where
they stopped. The website's How-to page shows the same files.

The app ships how-tos for real life (keeping food, water, first aid) and for HumanityOS itself
(backing up your recovery phrase, restoring a save snapshot, changing a number in your data folder).

The whole design, including the parts not built yet (sharing how-tos, the game's crafting recipes
as how-tos), is in [the How-to design](https://github.com/Shaostoul/Humanity/blob/main/docs/design/how-to.md).

## Where the files live

Everything is under `how_to` in your data folder:

| File | What it is |
|---|---|
| `how_to/categories.json` | The tree of categories the page sorts by: eleven top-level ones (Household, Food, Water, Health and first aid, and so on, up to HumanityOS), each with its own sub-categories. |
| `how_to/<top category>/<id>.json` | One file per how-to. The folder is the how-to's **top-level** category, even when it sits in a sub-category: a how-to in `humanityos_saves` lives in `how_to/humanityos/`. |
| `how_to/planned.json` | How-tos that are wanted but not written yet. The page lists them as planned. |
| `how_to/words.json` | The How-to page's own words (its buttons and headings). It is not a list of how-tos. |
| `how_to/index.json` | A list made by a script for the website (see "Sharing it with everyone" below). The desktop app does not read it. Never edit it by hand. |

**There is no list to add your how-to to.** The desktop app finds every `.json` file in those
folders by itself. (Files named like `name.es.json`, with a language code before `.json`, are
skipped: that name is kept for translated how-tos, which are planned and not shown yet.)

The full list of fields, with what each one means, is `schemas/how_to.toml` in the source code.
The checker reads that file, so it is always the real list.

## What you need

1. **A text editor**, such as Notepad.
2. **Your data folder.** In the app: **Settings**, then **Data**, then **Open** beside "Game data
   (modding)". See [Modding basics](/library#modding-basics).
3. **One how-to to copy from.** `how_to/humanityos/restore_save_snapshot.json` is short and a good
   start.

## Step by step

### 1. Pick an id and a category

The **id** is the how-to's name for the computer: small letters, numbers and `_`, such as
`turn_setting_descriptions_on`. The file must be called the id plus `.json`, or it is refused.

The **category** must be an `id` from `categories.json`. Open that file and pick the closest one.
The file then goes in the folder named after the category's top-level parent.

### 2. Write the file

Here is a complete, small how-to. It passed the checker on 2026-12-11. Save it as
`how_to/humanityos/turn_setting_descriptions_on.json`:

```json
{
  "id": "turn_setting_descriptions_on",
  "title": "Show the words under every setting",
  "summary": "Have the line of explanation stand under each setting in the HumanityOS desktop app, without pressing its small ?.",
  "for": "Anyone who wants to read what every setting does.",
  "audience": "everyone",
  "category": "humanityos_start",
  "tags": ["project", "beginner"],
  "realities": ["real"],
  "apps": ["desktop"],
  "time": { "active_min": 1, "waiting_min": 0 },
  "difficulty": 1,
  "hazard": "none",
  "steps": [
    {
      "id": "open",
      "kind": "go",
      "text": "Open Settings, Look and language.",
      "page": "settings",
      "section": "basics",
      "cites": ["settings"]
    },
    {
      "id": "always",
      "kind": "do",
      "text": "Under Explanations, choose Always.",
      "cites": ["words"]
    },
    {
      "id": "see",
      "kind": "check",
      "text": "Is there a line of explanation under each setting now?",
      "no": "still_none",
      "cites": ["words"]
    }
  ],
  "worked_if": ["Each setting shows its explanation under it."],
  "problems": [
    {
      "id": "still_none",
      "sign": "There is still no line under the settings.",
      "why": "When I ask was chosen instead of Always: it keeps each line behind a small ?.",
      "fix": "Choose Always under Explanations.",
      "cites": ["words"]
    }
  ],
  "repeat": null,
  "makes": null,
  "sources": [
    {
      "key": "settings",
      "in_project": "src/gui/pages/settings.rs",
      "title": "Settings, Look and language: Explanations",
      "dated": "undated",
      "read": "2026-12-11",
      "note": "The Explanations choice: When I ask, Always or Never."
    },
    {
      "key": "words",
      "in_project": "data/i18n/en.json",
      "title": "The words of Explanations",
      "dated": "undated",
      "read": "2026-12-11",
      "quote": "Always: the words stand under every setting."
    }
  ],
  "review": { "status": "sourced", "hash": null, "checked": null, "by": null, "person": null },
  "written_by": "person",
  "updated": "2026-12-11"
}
```

What the parts mean:

- **`audience`**: `everyone`, `server_owner` or `developer`. Developer how-tos show only with
  Developer mode on.
- **`realities`**: use `["real"]`. (`sim`, for things done inside the game, is meant for the
  Workshop page in a later step of the plan and is not shown yet.)
- **`apps`**: `desktop`, `website` or both: which app the steps are written for.
- **`tags`**: each must be a tag id from `library/tags.json` (for example `beginner`, `guide`,
  `safety`, `food`, `project`).
- **`difficulty`** is 1 to 5. **`hazard`** is `none`, `caution`, `serious` or `lethal`.
- **`steps`**: each has an `id` (unique in the file), a `kind`, and a short `text`. The kinds:

  | kind | What the person sees |
  |---|---|
  | `do` | A line to tick. |
  | `check` | A question with Yes and No. `no` names the problem (or the step) a No leads to. |
  | `measure` | Something to write down (`record`). |
  | `choose` | A few `options`; later steps show or hide with `if`. |
  | `wait` | A timer, which keeps running while the app is closed. |
  | `go` | A button that opens a page of the app (`page`, and `section` on Settings). |
  | `call` | Another how-to, by its id. |
  | `command` | A command to type, with a Copy button. |
  | `action` | A button for an admin action (planned: the list it names has no entries yet). |

  Optional extras on a step: `why` and `detail` (lists of sentences shown in the Full view only),
  and `short: false` to leave a step out of the Short view.
- **`worked_if`**: how the person can tell it worked.
- **`problems`**: each has a `sign` (what the person sees), a `why` and a `fix`.
- **`sources`**: where the facts come from. Each has a `key` that steps and problems name in
  `cites`, and either `in_project` (a file in the HumanityOS source code) or `source` (an entry
  of `sources/registry.json`), plus a title, dates and an optional short `quote`.
- **`review`**: how far it has been checked. `sourced` means every claim cites a source; leave
  `hash`, `checked`, `by` and `person` as `null` until someone checks it (see "Review" below).

For a `go` step, the page names are the app's own page ids (`settings`, `files`, `how_to`,
`chat`, and so on), and a Settings `section` is the section's name in small letters: `account`,
`appearance`, `widgets`, `notifications`, `wallet`, `audio`, `music`, `graphics`, `gameplay`,
`controls`, `privacy`, `safety`, `media`, `ai`, `data`, `updates` and the rest in the Settings list.

Two rules catch most first attempts:

- **Only whole numbers** of 0 or more anywhere in the file (`"active_min": 1`, never `1.5` or
  `-1`). Write a decimal in the words instead.
- **No fields the schema does not list.** A misspelt field name refuses the whole file.

### 3. See it in the app

The How-to page reads its files **the first time you open it in a run** of the app. So:

1. Save your file.
2. If the How-to page was already open since you started the app, close the app and open it again.
3. Open **Library**, then **How-to**, and find your how-to under its category, or search for a
   word in its title.

## If something goes wrong

**Your how-to is not in its category, but the page has a "Could not be shown" list.**
The checker refused the file, and the list says why, with a short code. The common ones:

| Code | What it means |
|---|---|
| `json` | The file is not valid JSON: a missing comma, quote or bracket. |
| `shape` | A field is missing, misspelt, or the wrong type (text where a list belongs). |
| `whole_numbers` | A number with a decimal point, or below 0. |
| `file_name` | The file name is not the id plus `.json`. |
| `folder` | The file is not in its top-level category's folder. |
| `category_unknown` | The category is not in `categories.json`. |
| `duplicate_id` | Another how-to already has this id. |
| `no_target` | A check's `no` names no problem or step in the file. |
| `cite_unknown` | A `cites` names a source `key` the file does not have. |
| `page_unknown` | A `go` step names a page or Settings section the app does not have. |
| `tag_unknown` | A tag is not in `library/tags.json`. |
| `in_project_missing` | An `in_project` file does not exist in the source code. Checked only when your data folder sits in a copy of the source code; an installed app skips it. |
| `too_big` | The file is over 64 KB. (Over 16 KB gives only a warning.) |

The full list, with every rule, is in `src/how_to/check.rs`. A how-to marked `serious` or
`lethal` must also cite a source for every step that states a number, and carry safety notes with
a short line; copy one of the shipped food or first-aid how-tos when you write one of those.

**The page does not show your how-to and lists nothing under "Could not be shown".**
The page was opened before you saved the file. Restart the app.

## Review: sourced and checked

The page shows each how-to's review state beside it: **Sourced, not yet checked** for
`sourced`, **Not checked yet** for `stub`, and **Checked** with a date for `verified`. A
`verified` how-to needs the `hash` of the words that were checked. If the words change later, the
checker refuses the file (code `review_hash_stale`), so a check can never vouch for words it did
not see. A `lethal` how-to cannot be `verified` until a person has read it and put the date in
`person`.

## Sharing it with everyone

To ship your how-to with HumanityOS, it goes into the source code's `data/how_to/` folder (see
[Contributing](https://github.com/Shaostoul/Humanity/blob/main/CONTRIBUTING.md)). Then, from the source code's folder, run:

```
node scripts/build-how-to.js
```

It checks every how-to with the same rules as the app and writes `data/how_to/index.json`, the
list the website reads first. Each how-to's entry there carries its `hash`, the value a review
records. `node scripts/build-how-to.js --check` fails while that list is out of date, and the
project's checks run it, so a how-to added without the list being rewritten is caught.

A new top-level category is a bigger change: the app's own tests count the eleven top-level
categories, so adding one needs a developer. A new sub-category is one line in `categories.json`.

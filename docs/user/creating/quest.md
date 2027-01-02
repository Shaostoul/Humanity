# Creating a Quest

**Checked against the code 2026-12-11 (hot reload):** the quest files, a new one included, are now
read again a moment after you save one, with no restart, and a file the game cannot read is refused
with the reason on screen. **Earlier on 2026-12-11:** `prerequisite` was replaced by `after` (a
quest written with `prerequisite` is refused); six quest files, not five; every objective kind and
the `starts` field listed; where the data folder and the log are; `just validate-data` is for
source checkouts only. **Again 2026-12-23:** what the screen says when a file does not read.

This guide shows you how to add your own quest to HumanityOS. No programming
knowledge is needed. If you can open a folder and edit a text file, you can do this.

## What is a quest in HumanityOS?

A quest is a small goal the game gives you, like "craft a compass" or "gather
5 ore samples." When you finish all the steps, the game gives you a reward.
Every quest in the game is written in a plain text file, so you can read them,
change them, or add your own.

## What you need

1. **A text editor.** This is a program that edits plain text files. Windows
   comes with one called Notepad. Any text editor works.
2. **Your data folder.** This is the folder where the game keeps the files you
   can edit. To find it, open HumanityOS, go to **Settings**, then **Data**, and
   press **Open** on the line "Game data (modding)". (If you unpacked the
   game's download, it is the `data` folder next to `HumanityOS.exe`; some
   setups keep it in `%APPDATA%\HumanityOS\data` instead.) Inside it is a
   folder called `quests`. That is where all the quest files live.

Inside `data/quests/` you will find six files:

- `getting_started.ron`
- `tutorial.ron`
- `exploration.ron`
- `farming.ron`
- `construction.ron`
- `survival.ron`

The `.ron` ending means the file is written in RON. RON (short for "Rusty
Object Notation") is just a way of writing structured information in plain
text, using parentheses, quotes, and commas. You do not need to learn it in
advance. You will copy an example and change the words.

## Step by step

You can either add a quest to one of the six existing files, or create a
brand-new file in the same folder. The game reads every file in `data/quests/`
that ends in `.ron`, so both ways work. A new file is safest for your first
try, because you cannot break the existing quests, and because the game keeps
updating its own files for you as long as you have not edited them.

1. Open the `data/quests/` folder in your file browser.
2. Make a copy of `exploration.ron`. (Right-click the file, choose Copy, then
   Paste. You will get a file like `exploration - Copy.ron`.)
3. Rename the copy to something simple, like `my_quests.ron`. Keep the `.ron`
   ending.
4. Open your new file in your text editor.
5. Delete everything inside it, then paste in this skeleton. The outer square
   brackets `[` and `]` mean "this is a list of quests." Right now the list
   holds one quest:

```ron
[
(
    id: "exploration_first_survey",
    name: "Initial Survey",
    description: "Explore your immediate surroundings and gather information about the local environment.",
    steps: [
        (
            description: "Craft a compass to guide your survey",
            objective: Craft(recipe_id: "craft_compass", quantity: 1),
        ),
        (
            description: "Gather ore samples from the local terrain (5)",
            objective: Gather(item_id: "ore_sample_0", quantity: 5),
        ),
    ],
    rewards: [
        ("flashlight_0", 1),
    ],
    after: Quest("tutorial_first_habitat"),
)
]
```

6. Now change one field at a time. A field is one named piece of information,
   like `id:` or `name:`.
   - Change `id` to something unique, like `"my_first_quest"`. The id is the
     quest's internal name. No two quests may share an id: if yours has the
     same id as one of the game's, yours replaces the game's. Use lowercase
     letters and underscores, no spaces.
   - Change `name` to what players should see, like `"My First Quest"`.
   - Change `description` to a sentence explaining the quest.
7. Change the steps. Each step has a `description` (the text the player sees
   on the screen, cut off after 64 characters, so keep it short) and an
   `objective` (what the game actually checks). The most useful objective
   kinds are `Gather` (have that many of an item), `Craft` (make something
   from one recipe), `Make` (make an item by any recipe), `Harvest` (harvest
   a grown plant), `Plant`, `Eat`, `Drink` and `Travel` (walk to a place).
   The field reference at the bottom lists every kind and how to write it.
   For `Travel`, valid destination ids live in `data/entities/destinations.ron`,
   and a `Travel` step counts only while it is the step the player is on, so
   walking past the place earlier does not count.
8. Change the reward. `("flashlight_0", 1)` means "give 1 flashlight." The
   first part is an item id, the second is how many. Item ids must match real
   items listed in `data/items.csv`, and recipe ids (for `Craft` steps) must
   match `data/recipes.csv`. Open those files to find valid ids.
9. Change `after`. This says which quest must be finished first.
   `Quest("tutorial_first_habitat")` means "this quest starts by itself as soon
   as the player finishes the quest whose id is tutorial_first_habitat" (and if
   they finished it long ago, your quest waits for them in the Avatar page's Quests section,
   under Available). The other ways to write it:
   - `after: None` means nothing comes first: the quest waits under Available
     in the Avatar page's Quests section until the player chooses to take it.
   - `after: AnyOf(["tutorial_first_habitat", "food_grow"])` means "after
     whichever of these the player finishes first."
   - `after: AllOf(["water_first", "food_first"])` means "only after every one
     of these."
10. Save the file. That is it. Your quest is written.

Watch the punctuation: every field ends with a comma, text goes inside double
quotes, and every opening `(` or `[` needs a matching closing `)` or `]`.
Missing commas and quotes are the most common mistakes. Use only the field
names in the table below: a quest with a misspelled or unknown field name is
refused as a whole.

## Seeing it in the game

Just save. The game reads every quest file when it starts up, and while it
runs it reads them all again about a third of a second after you save one (a
new file you add to `data/quests/` counts too). A message on the
screen says "Data files read again:" and names your file, and your quest is in
the game with no restart. A quest already under way uses your changed steps
too, carrying on from the step number it had reached.

If a file has a mistake in it, the game does not crash.

- **While the game runs**, a saved quest file it cannot read is refused: the
  game keeps every quest as it had it, and the message on the
  screen names the file, the line and what is wrong ("The game could not use
  quests/my_quests.ron, line 12, so it keeps what it had." and the reason).
  **Settings > Data**, under "Live
  data files", says the same until you fix the file and save it again.
- **When the game starts**, it writes a note in its log and keeps loading
  everything else. The log is `game.log` in `%APPDATA%\HumanityOS\logs` (or in
  the `logs` folder beside the app, if you keep everything beside it). A quest
  file of your own that it cannot read is skipped, and the log line starts with
  "Quest file" and names your file. One of the game's own quest files that it
  cannot read (because you edited it, or because it was written by an older
  version of the game) is set aside for that run, and the copy built into the
  game is used in its place. Either way a message on the screen
  says so, and **Settings > Data** lists the file under "Not used this run".

For the curious: the code that does this is `QuestRegistry::load` in
`crates/humanity-systems/src/quests/mod.rs`. It reads each of the game's own
quest files from `data/quests/` (or its built-in copy), then every other
`*.ron` file there in name order, parses each one as a list of quest
definitions (`QuestDef`, which refuses unknown fields), and merges them all
into one registry keyed by quest id. It runs at app startup
(`src/engine/registries.rs`) and again after each save of a quest file or
another of the game's lists (`src/engine/registry_reload.rs`).

## If something goes wrong

- **First, look at Settings > Data, "Live data files".** It says whether the
  game read your save again, or names the file it did not read and why. Press
  **Reload data files now** to make it check.
- **Your quest does not show up.** Open `game.log` (above) and search for
  "Quest file". The line names your file and the place it could not read. Most
  problems are a missing comma, a missing quote, an unmatched parenthesis, or a
  field name the game does not know (such as the old `prerequisite`, which is
  now `after`).
- **The rest of the game is fine but your quest is missing.** The game skipped
  your file because of a mistake (or, if you added your quest to one of the
  game's own quest files, it used its built-in copy of that file: look under
  Settings > Data, "Not used this run"). It never crashes over a broken quest
  file. Fix the mistake and save the file again; the game reads it then.
- **Your quest never appears under Available.** Check its `after`: a quest
  that names another quest only appears once that quest is finished. Check
  `starts` too, if you used it: the quest is offered only to those starts.
- **The quest appears but a step never completes.** Check that the item id or
  recipe id in the objective really exists in `data/items.csv` or
  `data/recipes.csv`, and that a `Travel` destination exists in
  `data/entities/destinations.ron`.
- **You work from a copy of the source code.** Developers with the full
  source (and Rust and Node installed) can run `just validate-data` in it. It
  checks the data files in that copy, not your game's data folder, and its
  first run takes minutes because it builds the program.

## Field reference

One line per field, in plain words. This table is what the game reads today.
The technical schema in `schemas/quest.toml` also describes fields that are
only planned (such as `flavor_text`, `type` and `time_limit_s`); the game does
not read those yet, and a quest that uses one is refused.

| Field | What it means |
|---|---|
| `id` | The quest's unique internal name. Lowercase, underscores, no spaces. |
| `name` | The title players see. |
| `description` | A sentence or two shown to the player explaining the quest. |
| `steps` | The list of things to do, in order. Each step has a `description` and an `objective`, and may have a `place`: where it is done, an id of `data/entities/destinations.ron`, such as `place: Some("food_hall"),`. Doing it anywhere else counts as well. |
| `rewards` | Items given when the quest is done, as `("item_id", how_many)` pairs. Write `rewards: [],` for none. |
| `xp_rewards` | Optional. Skill experience given when done, as `("skill_id", amount)` pairs. |
| `after` | Optional (the default is `None`). `None` (offered under Available), `Quest("id")`, `AnyOf(["id", "id"])` or `AllOf(["id", "id"])`. |
| `starts` | Optional. The kinds of home start that are offered this quest, by their ids in `data/homes/starts.ron`, such as `starts: ["homestead"],`. Leave it out to offer the quest to everyone. |
| `needs_home` | Optional. `needs_home: true,` for a quest whose steps are done in the player's own home. While they are a guest on a server's ship, with no home there, it waits (no step is done and nothing is said) and is not offered. |
| `shows_way` | Optional. `shows_way: true,` and the game shows the way to where each step is done (a `Travel` step's place, another step's `place`), with a line on the floor. The player can switch it off beside their quests. |

The objective kinds (`crates/humanity-systems/src/quests/objectives.rs`). Where
a field is written `Some("...")`, you may leave it out to count any item:

| Objective | Done when |
|---|---|
| `Gather(item_id: "ore_sample_0", quantity: 5)` | the player carries, or keeps at home, that many of the item |
| `Craft(recipe_id: "craft_compass", quantity: 1)` | that one recipe was run that many times |
| `Make(item_id: "iron_beads_g", quantity: 1000)` | that much of the item was made by any recipe, so smelting iron with coal or with graphite both count. An id that ends in `_g` is counted in grams, so this is 1 kg |
| `Harvest(crop_id: "wheat", quantity: 10)` | that many of a plant (an id from `data/plants.csv`) were harvested |
| `Plant(crop_id: Some("wheat"), quantity: 1)` | the player planted that many (from a seed in the backpack, a tower or a bed) |
| `Build(blueprint_id: "storage_chest")` | the player finished building that piece once |
| `Travel(destination: "outdoor_fields")` | the player stands in that place while this is their current step |
| `Talk(npc_id: "dr_kel")` | the player opened a conversation with that person. The id is their name in lowercase with underscores ("Dr. Kel" is `dr_kel`); the crew come from the server you play on (`data/npc/crew.ron`) |
| `Eat(item_id: Some("..."), quantity: 1)` | the player actually ate that many |
| `Drink(item_id: Some("..."), quantity: 1)` | the player actually drank that many (eating never counts) |
| `Cook(item_id: Some("..."), quantity: 1)` | that many of a hand-cooked dish came out cooked through and safe |
| `Preserve(item_id: Some("..."), quantity: 1)` | that many of a food were preserved safely |
| `View(view: "vitals")` | that view came on screen (`"vitals"` is the Status section of the Avatar page) |
| `Do(act: "say_hello")` | the player did it: `"say_hello"` is a line sent to a public chat room or a word with one of the crew, `"ride_tram"` is a tram setting off with them in it, `"look_in_mirror"` is a mirror used, `"look_round"` is a look to every side, `"watch_sky"` is sitting down and looking up a while (how far and how long: `data/world/doings.ron`) |
| `Learn(page: "library:<file>")` or `Learn(page: "how_to:<id>")` | the player opened that Library guide or how-to |
| `Keep(reading: "vital.hydration", min: Some(60.0), hours: 24.0)` | a reading of the body stayed between `min` and `max` (both optional) for `hours` game hours without a break (leave `hours` out to count reaching it once). The readings are listed in `crates/humanity-systems/src/quests/readings.rs`; `survival.ron` has worked examples |

Why is it built this way? HumanityOS follows a rule called "infinite of X":
anything that can exist more than once (quests, items, recipes) lives in data
files, not in the program itself. That is what makes it possible for you to
add content with nothing but a text editor. You can read more about that idea
in [the infinite-of-x design note](../../design/infinite-of-x.md).

# Adding a Skill to HumanityOS

**Checked against the code 2026-12-11 (hot reload):** the skill files and `recipes.csv` are now read
again a moment after you save them; the words in `en.json` still need a restart; removing a skill
now drops its progress as soon as the game reads the file. **Again 2026-12-21:** your skills are
shown on the Avatar page, under You, in Skills (`src/gui/pages/avatar/skills.rs`).

This guide shows you how to add a skill to the game, give it named stages, and make something in the
game train it. You do not need any programming experience: everything here is editing text files.

A new skill takes a little more than an item or a recipe, because a skill is spread over a few small
files: one line says the skill exists, a few lines of words name it, a ladder says what each stage
means, and a recipe (or an action) trains it. The worked example below goes through each one.

## What is a skill?

A skill is something your character gets better at by doing it: farming, woodworking, swimming,
first aid. The game has ninety of them, in eleven families (Body, Food, Making, Building and so on).
You can see them all on the **Profile** page, in its **Skills** section, grouped by family.

Each skill has:

- **a level** that rises as you practise. There is no top level.
- **named stages**, from Novice to Master, each with a few "I can" sentences saying what a person at
  that stage can really do ("I can cut a basic joint such as a butt or lap joint that fits").
- **things that train it.** Crafting a recipe trains the skill the recipe names; collecting eggs
  trains animal husbandry; swimming trains swimming.

How practice counts (why the first time is worth most, why repeating the same task earns less, how a
Library guide or a teacher helps) is explained in [the skills design](https://github.com/Shaostoul/Humanity/blob/main/docs/design/skills.md).

## What you need

1. **A text editor.** Notepad works. Do not use Word or another word processor.
2. **Your data folder.** Settings > Data shows its path on the line **Game data (modding)**.
   [Modding basics](/library#modding-basics) explains the data folder, when changes show up, and how to
   undo them.
3. These files in it:

| File | What it holds |
|---|---|
| `skills/skills.csv` | One line per skill: its id, its family, how much practice a level takes. |
| `i18n/en.json` | Every word the game shows, including each skill's name, description and "I can" sentences. |
| `skills/stages.json` | Each skill's ladder: at which level each stage starts and which sentences it has. |
| `skills/families.json` | The families, in the order the Skills section shows them. |
| `skills/practice.json` | Which skills each action in the world trains, and how much. |
| `recipes.csv` | Recipes; each can name one skill it trains. |

## The skill file: `skills/skills.csv`

The header line names five columns:

```
id,family,xp_per_level,transfers,untrained_reason
```

| Column | What it means |
|---|---|
| `id` | The skill's internal name: lowercase, underscores instead of spaces. Every other file names the skill by this. |
| `family` | One of the family ids in `families.json`: `body`, `food`, `making`, `building`, `travel`, `science`, `safety`, `combat`, `community`, `flow`, `arts`. |
| `xp_per_level` | How much practice a level costs. Going from level L-1 to level L costs this number times L to the power 1.5, so level 1 costs it once and level 4 costs it eight times. Most skills use `100`; harder ones `120` to `200`. It must be a whole number, never empty. |
| `transfers` | Optional head starts into other skills, written `skill:fraction`, joined by `|`. On the `staff_spinning` line, `polearms:0.25` means: while your staff spinning is higher than your polearms, polearms practice counts 25% more. Only the biggest head start applies, they do not add up. |
| `untrained_reason` | Optional. A note on why nothing trains the skill yet. The game reads it but does not show it; it is for the next person reading the file. |

## Worked example: a Basketry skill

We will add **Basketry** to the Making family, give it a ladder, and add a recipe that trains it:
weaving a bread-proofing basket from plant fibre.

### 1. Add the skill

Open `skills/skills.csv` and add this line at the end:

```
basketry,making,100,,
```

That is the id, the family, the practice cost, and two empty optional columns (four commas, five
values).

If you want people who already know textiles to pick it up faster, find the `textiles` line and give
it a head start into basketry:

```
textiles,making,100,basketry:0.25,
```

### 2. Give it words

Open `i18n/en.json`. It is one big file of words in nested `{ }` groups. Find the line
`"skills": {` (the skills group; each skill inside it looks like `"woodworking": { "desc": ...,
"name": ..., "s1_a": ... },`). Right after the `"skills": {` line, add:

```json
    "basketry": {
      "name": "Basketry",
      "desc": "Weaving baskets, mats and trays from plant fibre, cane and willow",
      "s1_a": "I can twine a small flat mat from soft fibre while following the steps.",
      "s2_a": "I can coil and stitch a round basket with an even wall.",
      "s3_a": "I can weave a lidded basket that holds its shape when full.",
      "s4_a": "I can choose and prepare the right fibre for the load a basket must carry.",
      "s5_a": "I can make a fine, tight basket to a standard with no prompts.",
      "s6_a": "I can design a new weave, write a lesson on it, and assess other weavers."
    },
```

Keep the comma after the closing `}`, because more skills follow. Every word inside quotes; no quote
marks inside a sentence. `name` is what you see on the Avatar page, under Skills, `desc` the line under it, and
the `s` lines are the "I can" sentences the ladder points to next.

### 3. Give it a ladder

Open `skills/stages.json`. It has a `stages` list (the stage names, which you leave alone) and a
`ladders` group with one entry per skill. Find the line `"ladders": {` and add right after it:

```json
    "basketry": [
      { "stage": "novice",     "from_level": 1,  "can": ["skills.basketry.s1_a"] },
      { "stage": "beginner",   "from_level": 3,  "can": ["skills.basketry.s2_a"] },
      { "stage": "competent",  "from_level": 5,  "can": ["skills.basketry.s3_a"] },
      { "stage": "proficient", "from_level": 8,  "can": ["skills.basketry.s4_a"] },
      { "stage": "expert",     "from_level": 12, "can": ["skills.basketry.s5_a"] },
      { "stage": "master",     "from_level": 17, "can": ["skills.basketry.s6_a"] }
    ],
```

Each step names a stage (from the `stages` list: `novice`, `beginner`, `competent`, `proficient`,
`expert`, `master`), the level it starts at, and the sentences it shows (each one
`skills.<your id>.<the key you wrote in en.json>`). All three are needed on every step; a step with
no sentences writes `"can": []`. The levels above are the ones every shipped skill uses.

A skill with no ladder still counts levels, but it always shows as Untrained, so give every skill
one.

### 4. Make something train it

**With a recipe.** Open `recipes.csv` and add this line at the end:

```
weave_proofing_basket,Weave Proofing Basket,crafting,fiber_g:200,proofing_basket_0:1,60,,basketry,0,Coil and stitch plant fibre into a bread-proofing basket
```

The eighth column, `basketry`, is the skill the recipe trains, and the ninth, `0`, the level it
needs. A recipe at level 0 or 1 is always open; from level 2 the player must have reached that
level. Each craft trains the skill by a base of 10 plus 5 per level of the recipe, weighed by how
hard the recipe is for you and how well the craft came out. The empty seventh column means it is made
by hand, at no station. [Adding a recipe](/library#recipe) explains every column.

`fiber_g:200` is 200 g of fibre, which is what the basket weighs: an id that ends in `_g` is counted in grams. Fibre comes from
stripping a log (the Extract Fiber recipe), from bundling flax at a workbench, or from a berry bush
you cut down. The game works out a recipe of its own for a Proofing Basket
(`data/printing/put_together.ron`), and yours takes its place.

**With an action in the world.** `skills/practice.json` lists the actions the game reports and the
skills each trains:

```json
    "collect.fiber_flax_0": { "skills": ["foraging"], "xp": 5 },
```

You can add your skill to any line, `"skills": ["foraging", "basketry"]`, or change the `xp`. You
cannot invent new actions: the game only reports the ones it was built with (swimming, climbing,
driving, building, harvesting, trading and the rest already in the file). Two kinds take any name:
`collect.<item id>` for anything you collect with E (see [Creatures](/library#creatures)), and
`build.<blueprint id>` for anything you build.

### 5. See it in the game

1. Save every file.
2. **Restart the game.** The words in `en.json` are read only when the game starts. (The skill files
   and `recipes.csv` are read again a moment after you save them, so without a restart Basketry
   already appears, but under its raw word key, `skills.basketry.name`, until the game reads
   `en.json` at its next start.)
3. Enter the world, open the **Avatar** page and its **Skills** section, and open the "Materials
   and making" group (a group starts closed until you have practised one of its skills). Basketry
   is there, marked "Not practised yet".
4. Gather 200 g of fibre and make a Proofing Basket in the same page's Crafting section. Back in
   the Skills section, Basketry has reached Novice, with your first "I can" sentence.

To look at every stage at once without the practice, the Cheats page has an **Every skill to
Master** button, usable when Settings > Gameplay **Play mode** is **Dev** and the Cheats page's
**Cheats on** switch is on.

## A new family

To add a family, add `{ "id": "your_family" },` to the list in `skills/families.json` where you want
it to appear, and its words to `en.json` in the `skill_families` group:
`"your_family": { "name": "...", "desc": "..." },`. A skill whose family is not in the list still
works; its group is shown after all the others.

## Changing a skill that exists

Changing a skill's `xp_per_level`, its words, its ladder or what trains it is safe. **Renaming or
removing a skill is not:** the game deletes your character's progress in any skill id it no longer
knows, and since it reads `skills.csv` again a moment after you save it, that happens while you
play, not only at the next start; the next save of your game keeps it that way. A mistake in
`skills.csv` saved while the game runs is refused, so it costs nothing: the game keeps the skills it
had. But if the game **starts** with a `skills.csv` it cannot read, it uses its own built-in skill
list for that run, which does not have your new skills, so progress in them is lost. Check
Settings > Data (below) before you play on a save you care about.

## When your change shows up

**The skill files and `recipes.csv`: save, and the running game uses them.** They are among the
game's lists, read again about a third of a second after you save one (`skills/skills.csv`,
`stages.json`, `families.json`, `practice.json`, `practice_quality.json` and `guides.json`). A
message at the corner of the screen says "Data files read again:" and names the files.

**`en.json`: restart the game.** Every word on screen, a skill's name, description and "I can"
sentences included, is read only when the game starts.

[Modding basics](/library#modding-basics) and [the hot reload design](https://github.com/Shaostoul/Humanity/blob/main/docs/design/hot-reload.md) explain
which files change while the game runs.

## If something goes wrong

- **Look at Settings > Data, "Live data files".** It says whether the game read your save of a
  skill file again, or names the file it did not read and why (the game then keeps the skills it
  had). Press **Reload data files now** to make it check.
- **Look in Settings > Data's Data folder box.** When a file cannot be read as the game starts, the
  game uses the copy built into the program for that run, and Settings > Data lists the file under
  "Not used this run, because this version cannot read them", with the reason. The game's log,
  `game.log`, has the same line, starting with `[built-in data copy] data/skills/skills.csv` (or the
  file concerned). The log is in `%APPDATA%\HumanityOS\logs`, or in the `logs` folder beside the
  game if you keep the game in one folder.
- **The skill shows `skills.basketry.name` instead of a name:** the words are missing or misspelt
  in `en.json`, or the game was not restarted. If `en.json` itself cannot be read, every word in the
  game falls back to the built-in ones, and Settings > Data says so.
- **JSON is strict.** Every name and word in double quotes, a comma between entries but none after
  the last one in a group, every `{` and `[` closed. A missing comma sets the whole file aside.
- **In `skills.csv`,** a head start written without its colon or number (`basketry` instead of
  `basketry:0.25`) sets the whole file aside.
- **The skill never rises:** check the recipe's eighth column or the `practice.json` line spells the
  id exactly as `skills.csv` does. Practice for an id that is not in `skills.csv` is ignored.
- **Undo:** delete your lines and save. Settings > Data also offers "Use the game's copy", which puts
  the original file back and keeps yours beside it under a new name.

## Files that look like skill files but are not the game's

- `skills/xp_curve.json` is the website's copy of the level table. The game works out its levels
  from `xp_per_level` in `skills.csv`, so editing this file changes nothing in the game.
- `skills/default_profile.json` is read when the game starts, but nothing in the game shows or uses
  its numbers today.

`schemas/skill.toml` is not read by the game either, but unlike some schema files it matches what
the game reads today: it is the full reference for every skill file, with the rules the shipped set
follows (every skill real and assessable, every skill trained by something or saying why not yet).

`skills/guides.json` and `skills/practice_quality.json` *are* read: the first links a skill's stage
to a guide in the in-app Library (reading it to the end makes practice count more for a while), the
second holds the numbers behind "repeating the same task earns less". [The skills
design](https://github.com/Shaostoul/Humanity/blob/main/docs/design/skills.md) explains both.

## For the curious

The skill files are read by `SkillRegistry::from_csv`, `with_stages`, `with_families` and
`with_practices` in `crates/humanity-systems/src/skills/mod.rs`, called from
`load_data_registries` in `src/engine/registries.rs` at start and again after each save
(`src/engine/registry_reload.rs`). The progress in a skill id that is no longer a row is dropped in
`SkillSystem::tick`, in the same file. The Avatar page's Skills section is drawn by
`src/gui/pages/avatar/skills.rs` (the Profile page's until 2026-12-20).

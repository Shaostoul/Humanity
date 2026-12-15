# Changing Status Effects in HumanityOS

**Checked against the code 2026-12-11 (hot reload):** `status_effects.csv` is now read again a
moment after you save it, and an effect you already have follows the new row at once; the meal
grades in `food_system.ron` and the files in `data/medical/` still need a restart.

This guide shows you how to change the game's status effects, and how to add one of your own. You do
not need any programming experience: everything here is editing a text file.

Read the section "What a new effect needs" before you add one. Unlike items or recipes, a brand-new
effect does nothing until something in the game puts it on you, and only a few things can.

## What is a status effect?

A status effect is something that is true about your character for a while: Well Fed after a big
meal, Thirsty when your water runs low, Food Poisoning after eating something spoiled, Bleeding after
a bite. While it lasts it can slow you down or speed you up, take health away or give it back.

Every status effect is one line in one file, `status_effects.csv`. The game itself decides *when*
each effect starts: hunger starts Hungry, a full meal starts Well Fed, and so on. The file decides
*what the effect is*: its name, how long it lasts, and what it does while it lasts.

## What you need

1. **A text editor.** Notepad works. Do not use Word or another word processor: they add hidden
   formatting that breaks the file.
2. **Your data folder.** Settings > Data shows its path on the line **Game data (modding)**.
   [Modding basics](/library#modding-basics) explains the data folder, when changes show up, and how to
   undo them.
3. The file: `status_effects.csv` in that folder.

**What is a CSV?** A plain text file where each line describes one thing and the details on the line
are separated by commas. Lines starting with `#` are comments for people; the game skips them.

## The columns

The header line names thirteen columns, in this order:

```
id,name,type,duration_s,stackable,max_stacks,tick_interval_s,stat_modifier,damage_per_tick,damage_type,healing_per_tick,tags,description
```

| Column | What it means | Does the game act on it today? |
|---|---|---|
| `id` | The effect's internal name. The game starts effects by this id. | Yes |
| `name` | What players see: on the Inventory page's Effects line, and as the "Cause:" on the death screen when an effect's damage was what killed you | Yes |
| `type` | `buff`, `debuff`, `condition`, `environmental`, `disease`, `wound` or `poison`. A `disease` or a `wound` counts **game** time (so sleeping or a faster game clock moves it along); the rest count real seconds. | Yes, that difference |
| `duration_s` | How long it lasts, in seconds. `0` means "as long as its cause lasts" (Hungry lasts while you are hungry). | Yes |
| `stackable` | `true` or `false`. | Read, not acted on: no effect stacks yet, and getting one again restarts its timer |
| `max_stacks` | The most stacks. | Read, not acted on |
| `tick_interval_s` | How often the damage or healing below is applied, in seconds. `0` means the numbers are already per second. | Yes |
| `stat_modifier` | One change, written `stat:value:operation`, for example `speed:0.8:multiply`. Write `none:0:none` for no change. | Only for the stat `speed` (see below) |
| `damage_per_tick` | Health taken each tick. | Yes |
| `damage_type` | `fire`, `poison`, `cold` and so on. | Read, not acted on: there are no resistances yet |
| `healing_per_tick` | Health given back each tick. | Yes |
| `tags` | Words joined by `|`. A medicine ends the effects that carry a tag it names: `bleeding` (bandages, medkits), `bacterial` (antibiotics), `toxin` (the antidote). The list is in `data/medical/treatments.ron`, each medicine's `ends:`. | Yes, for medicine |
| `description` | A short sentence. | Not shown in the game today; write it for the next person who reads the file |

### The stat modifier, honestly

The file holds modifiers for many stats (`strength`, `stamina_regen`, `craft_speed`, `xp_gain` and
more), but **only `speed` changes anything today**: it multiplies (or adds to) how fast you walk and
run. Every other stat is written down for systems that do not read it yet, so Inspired's "+50%
crafting speed" does not happen. This is stated in
[the body and health design](https://github.com/Shaostoul/Humanity/blob/main/docs/design/body-and-health.md).

Two rules for writing one:

- **One modifier per effect.** Unlike `equipment.csv`, this column does not take a list. Writing
  `speed:0.8:multiply|strength:1.2:multiply` does not give two modifiers; it makes the whole column
  unreadable to the game, so the effect changes nothing.
- **Two operations work:** `multiply` (`speed:0.8:multiply` is 20% slower) and `add`
  (`speed:0.1:add` adds a tenth). Several effects at once combine: Thirsty at 0.8 and Well
  Nourished at 1.1 make 0.88.

## A first change: make Well Nourished stronger

The safest way to start is changing an effect the game already uses, because you know exactly when
it starts. Well Nourished starts when you eat until you are well fed.

1. **Open `status_effects.csv`** with Notepad.
2. **Find the line** that starts with `well_nourished`:
   ```
   well_nourished,Well Nourished,buff,1800,false,1,0,speed:1.1:multiply,0,none,0,food|sustain,A balanced full belly quickens your step (+10% movement speed)
   ```
   Against the header: lasts 1800 seconds (half an hour), makes you 1.1 times as fast.
3. **Change `speed:1.1:multiply` to `speed:1.25:multiply`.** Change nothing else on the line.
4. **Save** (Ctrl+S). No restart is needed: the running game reads the file again about a third of
   a second later, and a message at the corner of the screen says "Data files read again:
   status_effects.csv."
5. **Eat a proper meal**, until your Satiation is high. Press I: the Inventory page's **Effects:**
   line now shows Well Fed and Well Nourished with their time left, and you walk a quarter faster
   instead of a tenth.

The same way you can make Thirsty slow you more, make Food Poisoning shorter (its `duration_s` is
two days of game time, 172800 seconds), or rename an effect.

## What a new effect needs

A new line in the file gives the game a new effect it *could* put on you. Something still has to put
it on you, and most effects are started by the game's own code by id (`hungry`, `thirsty`,
`well_fed`, `rested`, `hypothermia` and the rest), which a text file cannot add to. These data files
can start an effect you made:

- **A cooked meal's grade**, in `data/food_system.ron`: each of the six `meal_quality_levels`
  (Terrible, Poor, Adequate, Good, Excellent, Masterwork) has a `status_effects` list and a
  `status_effect_chance`. Eating a dish you cooked by hand rolls each effect on that list. This is
  the one route an ordinary player meets. The effect must have a `duration_s` above 0, or it is
  skipped.
- **A bite**, in `data/medical/wounds.ron`: the `bite:` list names the effects a creature's bite
  starts. No biting creature appears in the world with the game's own files (see
  [Creatures](/library#creatures)), so this route needs a creature you place yourself.

Illnesses (`data/medical/illnesses.ron`) and wounds (`wounds.ron`'s `wounds:`) describe what an
effect of type `disease` or `wound` does to the body, but what *starts* an illness is the game's code
(spoiled or raw food starts Food Poisoning), so a new illness row has nothing to start it yet.

### Adding one: a "Hearty" meal

1. **Add a line at the end of `status_effects.csv`:**
   ```
   hearty,Hearty,buff,1200,false,1,0,speed:1.05:multiply,0,none,0,food,A warm home-cooked meal puts a spring in your step
   ```
   Twelve commas, thirteen values. No commas inside the description.
2. **Open `data/food_system.ron`** and find `meal_quality_levels`. A dish cooked until done comes out
   at the best level the cook's skill reaches: Poor at skill 0, Adequate at skill 1 or 2, Good from
   3. An overcooked dish is Poor at best. So for a beginner, Poor and Adequate are the two that
   matter. In each of those two, change
   ```
   status_effects: [],
   status_effect_chance: 0.0,
   ```
   to
   ```
   status_effects: ["hearty"],
   status_effect_chance: 1.0,
   ```
   `1.0` means every time; `0.5` would be half the time. The id in quotes must match your line
   exactly.
3. **Save both files and restart the game.** The new line in `status_effects.csv` is read as soon as
   you save it, but what eating a meal of each grade does is read once, when the game starts.
4. **Cook a dish by hand** and eat it. How cooking works (the method, the heat, the time, and when a
   dish is "done") is in [the cooking design](https://github.com/Shaostoul/Humanity/blob/main/docs/design/cooking.md). The Effects line on the
   Inventory page shows **Hearty** with twenty minutes on it.

## When your change shows up

**`status_effects.csv`: save, and the running game uses it.** It is one of the game's lists, read
again about a third of a second after you save it. An effect you already have follows its new row at
once (its speed change, its damage and its healing) and keeps the time it had left; a new duration
counts from the next time it starts. If you save a file the game cannot read, it keeps the effects
it had and the message at the corner of the screen says why.

**`food_system.ron` and the files in `data/medical/`: restart the game.** The meal grades (which
effects a meal starts) and the illnesses, wounds and treatments are read when the game starts and
not while you play. [Modding basics](/library#modding-basics) and
[the hot reload design](https://github.com/Shaostoul/Humanity/blob/main/docs/design/hot-reload.md) say which files change while the game runs.

## If something goes wrong

**The column trap.** The game refuses any column it does not know. The schema file,
`schemas/status_effect.toml`, describes a *planned* format with columns the game does not have
(`icon_id`, `immunity_after`, `immunity_duration_s`, `dispel_type`, `visual_effect_id`,
`sound_loop_id`, `applied_by`, and `stat_modifiers` with an s), and its three example rows use them.
**Do not copy the schema's example rows or add its columns.** One unknown column makes every line
unreadable, and the game then sets your whole file aside. The schema itself says so for
`dispel_type`, which was removed on 2026-10-05; trust the header in `status_effects.csv`.

When you save a file the game cannot read while it runs, it uses none of your save and keeps the
effects it had. When the game starts with such a file, it uses the effect list built into the
program for that run instead. So the sign of a mistake is that *every* change you made to the file
is missing.

1. **Look at Settings > Data, "Live data files".** It says whether the game read your save again,
   or names the file it did not read and why. Press **Reload data files now** to make it check.
2. **Look in Settings > Data's Data folder box.** For a file the game could not read when it
   started, it says under "Not used this run, because this version cannot read them" the file, the
   line and why. The game's log, `game.log`, has the same line, starting with
   `[built-in data copy] data/status_effects.csv`. The log is in `%APPDATA%\HumanityOS\logs`, or in
   the `logs` folder beside the game if you keep the game in one folder.
3. **Count the commas.** Twelve per line. A comma inside the description shifts everything after it.
4. **Never leave a number empty.** Write `0`. `true` and `false` are lowercase.
5. **Check the modifier** has exactly two colons and no `|`.
6. **Undo.** Delete your line or put the old value back, and save. Settings > Data also offers "Use
   the game's copy", which puts the original file back and keeps yours beside it under a new name.

## For the curious

The game reads the file through `StatusEffectRegistry::from_csv` in
`crates/humanity-systems/src/status_effects.rs` (its row type, `StatusEffectDef`, refuses unknown
columns), called from `load_data_registries` in `src/engine/registries.rs` at startup and again
after each save of one of the game's lists (`src/engine/registry_reload.rs`). The damage and healing are applied in the food system's effect tick
(`crates/humanity-systems/src/food.rs`), the walking speed in `src/engine/frame_move_setup.rs`. The
whole body model, including illness and wounds, is described in
[body-and-health.md](https://github.com/Shaostoul/Humanity/blob/main/docs/design/body-and-health.md).

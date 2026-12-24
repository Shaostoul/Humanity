# Adding a Creature to HumanityOS

**Checked against the code 2026-12-11 (hot reload):** the three creature files are now read again a
moment after you save them, but a creature copies its numbers when it appears, so the herd and the
wild creatures already in the world change only when the game builds your home's world again. The
Cheats page's list of species follows your saves (checked again 2026-12-12, after the spawner moved
there from the Dev page).

This guide shows you how to add a creature to the game: a farm animal, a wild animal, or a plant or
rock you gather from. You do not need any programming experience. If you can open a folder and edit
a text file, you can do this.

## First, what creatures do today

So that nothing here surprises you, this is what creatures are in the game as of 2026-12-11:

- **Every creature is drawn as a tinted box on legs**, sized by its weight. There are no animal
  models yet.
- **Farm animals and gathering spots work fully.** The homestead's chickens, goats and sheep wander
  near the fields and give eggs, milk and wool when you walk up and press E. Berry bushes, wild flax,
  fallen logs, stone outcrops and the like are "creatures" too: they stand still and give their
  yield on E, then grow it back.
- **Fighting works, but you will rarely meet a fight.** You can attack a creature (F, by default) and
  it drops its loot when it dies. Predators hunt and bite, but the game's own files place none: the
  wolves were taken out in July 2026 after a pack wandered into the home and killed a player who had
  only just arrived.
  A fight happens only with a creature you place yourself.
- **Only the Homestead start has creatures.** A Cabin home has no herd and no wilds.

The full picture, including what is hardcoded and what is planned, is in
[Creatures and combat](https://github.com/Shaostoul/Humanity/blob/main/docs/design/creatures-and-combat.md). Farm animals, their feeding and what
going hungry does to them are in [Farm animals](https://github.com/Shaostoul/Humanity/blob/main/docs/design/farm-animals.md).

## What you need

1. **A text editor.** Notepad works. Do not use Word or another word processor.
2. **Your data folder.** Settings > Data shows its path on the line **Game data (modding)**.
   [Modding basics](/library#modding-basics) explains the data folder, when changes show up, and how to
   undo them.
3. Up to three files in it:
   - `creatures.csv`: what each kind of creature *is* (one line per species);
   - `entities/wild_spawns.ron`: which creatures stand where in the wilds around the homestead;
   - `entities/livestock.ron`: which farm animals the homestead keeps.

**What is a CSV?** A plain text file where each line describes one thing and the details are
separated by commas. Lines starting with `#` are comments; the game skips them. **RON** is another
plain text format, with named values in brackets, like `(creature: "chicken", count: 3)`.

## The creature file: `creatures.csv`

The header line names twenty columns, in this order:

```
id,name,type,species,health_base,stamina_base,mana_base,size_category,weight_kg,movement_speed,movement_types,diet,hostility,habitat_biomes,loot_table,ai_behavior,domesticable,spawn_weight,description,renewable_product
```

Only some of them do anything yet:

| Column | What it does in the game |
|---|---|
| `id` | The creature's internal name. The spawn files name a creature by this. |
| `name` | What you see when you look at it. |
| `type` | `animal`, `plant`, `mineral`, `alien`, `monster` and so on. Killing a `passive` or `neutral` **animal** that is not one of your own herd counts as hunting (it trains the hunting skill). |
| `health_base` | Its health: how many hits it takes. A predator's bite does 15% of the predator's own health, at most 25. |
| `weight_kg` | Its size on screen (the box grows with the weight). |
| `movement_speed` | How fast it chases and flees, in metres a second, but never faster than you can run. A farm animal ambles at about a third of it. |
| `hostility` | Shown on the Cheats page's list, and part of the hunting rule above. |
| `loot_table` | What it drops when killed: `item:chance:min:max`, joined by `|`. The chance is a percentage. `raw_beef_0:100:2:4` always drops 2 to 4 raw beef. |
| `ai_behavior` | How it behaves; see the table below. |
| `renewable_product` | What you collect from it alive with E: `item:amount:seconds`. `egg_0:1:93600` is one egg every 26 hours. Leave it empty for none. |

`species`, `stamina_base`, `mana_base`, `size_category`, `movement_types`, `diet`,
`habitat_biomes`, `domesticable`, `spawn_weight` and `description` are read but nothing uses them
yet. Fill them in sensibly anyway: they are there for the systems still to come.

**`ai_behavior`, as it works today:**

| Write | What the creature does |
|---|---|
| `wander`, `flee`, `follow` | Passive. Farm animals amble around their spot and run from danger; wild ones wander nearby. |
| `stationary` | Stands still forever. Use this for plants, logs and rocks you gather from. |
| `hunt` | A predator. It chases and bites the player and passive creatures within 30 m. Placed in the wilds only when Hostile wildlife is turned on (below). |
| `ambush`, `swarm` | "Aggressive". Placed in the wilds only when Hostile wildlife is on; it attacks whoever is on another side, and only a creature spawned as an attacker (below) is on one, so otherwise it just wanders. |
| `guard`, `patrol` | "Guard". Also fights only another side, so today it stands where it is. |

Any other word is treated like `wander`.

**Items in the loot and yield columns** must be ids from `data/items.csv`. Older rows write some ids
without the `_0` ending (`feather`, `egg`); the game tries the id as written and then with `_0`
added, so both work. See [Adding an Item](/library#items) to make a new one.

## Worked example: a mushroom log to gather from

We will add a rotting log that grows oyster mushrooms, place three of them near the homestead's berry
bushes, and make picking them train foraging.

### 1. Describe the creature

Open `creatures.csv` and add this line at the very end:

```
oyster_log,Oyster Mushroom Log,plant,pleurotus_ostreatus,20,0,0,small,30,0,walk,none,passive,forest,vegetable_oyster_mushroom_0:100:1:2|wood_log_0:50:1:1,stationary,false,40,A rotting log sprouting shelves of oyster mushrooms,vegetable_oyster_mushroom_0:2:1800
```

That is: a `plant` with 20 health, 30 kg, standing still; it yields 2 oyster mushrooms every 1800
seconds (half an hour) on E, and if you destroy it you get 1 or 2 mushrooms and maybe a log. Count:
nineteen commas, twenty values. Never leave a number empty (write `0`), and keep commas out of the
description.

### 2. Place it in the wilds

Open `entities/wild_spawns.ron`. Inside the `spawns: [ ... ]` list, **after the last line** (just
before the closing `],`), add:

```
        (creature: "oyster_log", count: 3, pos: (58.0, 76.0), radius: 3.0, tint: (0.45, 0.36, 0.25)),
```

- `creature`: your `id`, in quotes.
- `count`: how many.
- `pos`: the middle of the group, as east-west and north-south metres in the homestead's world. The
  file's comments say where the home and fields sit (the home covers roughly x 0 to 40, z 0 to 70;
  the berry bushes are at 52, 82).
- `radius`: how far around `pos` they are scattered.
- `tint`: the box's colour, red, green and blue from 0 to 1.

Always add new lines at the end. Each line's position in the list feeds the scatter, so a line
inserted in the middle moves every creature below it.

### 3. Make picking it teach something (optional)

Collecting a yield trains whatever skill `data/skills/practice.json` names for
`collect.<the item's id>`. Open it, find the line `"collect.fruit_berries_0": ...`, and add a line of
the same shape below it:

```
    "collect.vegetable_oyster_mushroom_0": { "skills": ["foraging"], "xp": 5 },
```

Keep the comma at the end. [Skills](/library#skills) explains this file.

### 4. See it in the game

1. Save every file.
2. Enter the world. The game reads the creature files again a moment after you save them, and
   places the creatures when the world opens. If you were already in the world, restart the game
   (or switch to another save) so it builds your home's world again with your files.
3. Walk out past the fields toward the berry bushes. Three brown boxes stand there; look at one and
   press E to pick mushrooms.

## Farm animals: `entities/livestock.ron`

Each line places some animals of one species in one of the homestead's rooms, or by one of its machines:

```
(creature: "chicken", count: 3, at: Room("room-coop"), spread: 2.0, tint: (0.92, 0.88, 0.80)),
```

- `at` is where they stay. `Room("room-coop")` is the middle of a room, by its id in the home's design
  (`data/homes/homestead.ron`: `room-coop` is the hens' run, `room-grass` the open grass).
  `Machine("composter_1")` is round a machine, by its id in the home's machine file
  (`data/machines/home_cell.ron`). If the home has no such place, that line's animals are left out.
- `spread` is how far from it they wander, in metres. Animals walk through fences, so in a pen keep it
  under half the pen's shorter side: the run is 8 by 5 m, so 2.0.
- **A farm animal must have a `renewable_product`.** A species without one is skipped (the log
  says `livestock.ron: <id> has no renewable product`).
- What each species eats and drinks, what it breathes into the home's air, and what going without
  does, is `data/livestock/care.ron`. A species with no entry there needs nothing.
- **Two kinds that may not live together are not put in one room.** The line written first keeps the place,
  and the game tells you why the other was left out: ducks in the hens' run, say, because ducks can carry
  bird flu without looking ill. Which kinds may share is `data/livestock/sharing.ron`, one line a pair, and
  a pair with no line is kept apart. So give a new animal its lines there, or a room of its own.
- Animals of the herd that die stay dead in that save.

Adding a duck, which already has a line in `creatures.csv`:
`(creature: "duck", count: 2, at: Room("room-grass"), spread: 3.0, tint: (0.55, 0.45, 0.30)),`

## Placing one by hand: the Cheats page

To try a creature without editing a spawn file, use the Cheats page:

1. In **Settings > Gameplay**, set **Play mode** to **Dev**. (The spawner also needs the **Cheats
   on** switch at the top of the Cheats page; it is on unless you turned it off.)
2. Enter the world, open **Cheats** from the top menu, find the creature in the list (search by name
   or id) and press **Spawn**. It appears about 2 m in front of you. Careful with **Despawn all**: it
   removes every creature in the world, your herd and the berry bushes included, not only the ones
   you spawned. A restart brings the shipped ones back.
3. Look at any creature and press G to open its editor: rename it, change its health, size and
   colour, or despawn it. The editor changes that one creature, not the file.

Turn on **Spawn as an attacker** above the list and the next creature you spawn comes after you,
whatever its kind. It walks round walls and furniture and through open doors. A shut door keeps it
out. How it starts, stops and turns is `crowd/creatures.ron`.

The list and **Spawn** both use the creature list the game read last, so a species you add appears
in the list a moment after you save, and a number you change is used by the next one you spawn. A creature placed this way ignores the Hostile wildlife setting, so this is
how to meet a predator: spawn a `wolf`.

## Hostile wildlife

**Settings > Gameplay > Hostile wildlife** has three levels: Off (the default), Few and Normal. A
`wild_spawns.ron` line for a `hunt`, `ambush` or `swarm` creature is placed only at Few (about a
third of the group, at least one) or Normal (all of it). Turning it up takes effect the next time
the game builds your home's world (after a restart, or when you switch to another save); turning it
Off removes the hostile creatures at once. To bring the wolves back yourself, the shipped file keeps their line, commented out with `//`
at the front.

## Attacks on the ship

Now and then something tries to get into a shared part of the ship. Three files say when, where and what
a person can do about it, one more says which guns guard the ship, and each explains its own numbers at the top:

- `attacks/schedule.ron`: how many hours of play lie between attacks and how strong they are at each
  level of **Settings > Gameplay > Attacks**, and one entry for each attack that can come: the
  creature, by its id in `creatures.csv`, the most that can come, and how many seconds each step may last.
  `drill` is for practice: when the ship holds the first one, and how long a hit marks somebody out.
- `attacks/ways_in.ron`: the doors they try. Its points are metres in that place's own plan, as in
  `ship/shared_places.ron`.
- `attacks/jobs.ron`: what a person can do without fighting. How long it takes to brace a door and how
  much a brace stands before it gives, the steps of mending one in each level of **Settings > Gameplay > Fighting**, what
  each teaches and what it pays. To add a step, copy one and put it where it belongs in the order. It
  also has the ways the crew can be hurt when a door gives, how many of them, and the steps of treating each.
- `attacks/guns.ron`: the guns that guard a way in once somebody switches them on. How far one reaches, how fast it turns,
  how many rounds it fires and how often, by itself and by hand, and what each does; and for Realistic how many rounds it
  holds, how soon it is too hot and how often it jams. To make the yard gun harmless, set `damage` to a tiny
  number; to make it stop anything, a large one.

How a hit feels is one more file, `combat/hit_feel.ron`: how far the picture moves, how far a body leans, which
sound a blow makes and from how far off you hear it. It is read again as soon as you save it, so you can change a
number while the game runs and hit something to feel the difference. **Theme > Movement > Camera shake** turns the
movement of the picture down or off for you alone.

To send something else through the same door, copy the `yard_crate` entry, give it a new `id`, and
change `species`. To try it at once, open **Cheats**, find **Attacks** and press **Start an attack**,
then **Next step** to skip the warning. To try it with nobody hurt, open **Settings > Gameplay > Drills**
and press **Hold an attack drill now**. Both work in your own world; on a server its owner starts them.

## When your change shows up

**These files are read again a moment after you save** them: they are among the game's lists
([Modding basics](/library#modding-basics), section 3), and a message at the corner of the screen says
"Data files read again:" with the file names. But a creature copies what it needs from
`creatures.csv` when it appears (its name, health, speed, size, loot, yield and behaviour), and the
two spawn files are used only when the game builds your home's world. So:

- **Before you enter the world** in a run: save, and the world opens with your creatures.
- **Already in the world:** a creature you spawn from the Cheats page uses your edit. The herd and the
  wild creatures already there keep their old numbers and places until the game builds your home's
  world again: restart the game, or switch to another save.

Two things look the row up every time and change at once: the hunting rule (the `type` and
`hostility` columns) and a species' name on the Home plans page's Animals card.
[The hot reload design](https://github.com/Shaostoul/Humanity/blob/main/docs/design/hot-reload.md) explains what changes while the game runs.

## If something goes wrong

The game does not crash over a broken line.

- **First, look at Settings > Data, "Live data files".** If you saved a file the game cannot read
  while it runs, it names the file and why, and the game keeps the creatures and spawn lists it
  had. Fix the line and save again. **Reload data files now** makes it check.
- **`creatures.csv`:** if a line cannot be read when the game starts, the game sets your whole file
  aside for that run and uses the creature list built into the program. **Settings > Data** then
  lists the file under "Not used this run, because this version cannot read them", with the line
  and the reason. The same line is in the game's log, `game.log`, starting with
  `[built-in data copy] data/creatures.csv`. The log is in `%APPDATA%\HumanityOS\logs`, or in the
  `logs` folder beside the game if you keep the game in one folder.
- **The two `.ron` files:** a file that does not read is set aside the same way. A line that reads
  but names a creature that does not exist is skipped, and the log says
  `wild_spawns.ron: unknown creature <id>` (or `livestock.ron: ...`).
- **Nothing appeared?** Check you are in the Homestead (other homes have no wilds or herd), that a
  hostile creature has Hostile wildlife turned on, and that the game built your home's world after
  you saved (if you were already in the world, restart the game).
- **Count the commas** on a `creatures.csv` line (nineteen), and check for empty numbers.
- **Undo:** delete your lines and save. Settings > Data also offers "Use the game's copy", which puts
  the original file back and keeps yours beside it under a new name.

## The schema file

`schemas/creature.toml` describes a fuller, *planned* creature format: strength, agility and other
attributes, `model_id`, `faction_id`, `sound_set_id`, `rideable`, `tameable` and more. **The game
does not read those.** Adding them as columns does no harm (the game ignores columns it does not
know in this file) but does nothing either. The header line in `creatures.csv` is what the game
reads.

## For the curious

`creatures.csv` is read by `CreatureRegistry::from_csv`, and the two spawn files by
`LivestockSpawnList` and `WildSpawnList`, all in `crates/humanity-systems/src/livestock.rs` (which
also holds `behavior_type_for`, the table above in code). They are loaded by `load_data_registries`
in `src/engine/registries.rs`, at start and again after each save (`src/engine/registry_reload.rs`),
and the creatures are placed by `spawn_wilds` and `spawn_herd` in `src/engine/world_sim.rs` (the Dev
page's by `spawn_creature_at` in `livestock.rs`); each copies the creature's numbers as it places it.
How creatures behave is `crates/humanity-systems/src/ai/mod.rs`.

# Creating and modding HumanityOS

Most of what makes up HumanityOS is plain text files and ordinary media files that you can read and
change yourself: the items, the recipes, the plants, the planets, the keys, the colours, the words on
screen. You do not need to know how to program. If you can open a folder and edit a text file, you
can change the game and add your own things to it. Each guide below walks you through one kind of
thing, step by step, with every term explained as you go.

**Checked against the code 2026-12-11:** the index was rewritten to start with the basics every
guide builds on and to list every guide, and the old claim that nothing here needs programming was
replaced by the honest list at the end. **Again 2026-12-11 (hot reload):** the game's lists (items,
recipes, plants, skills, quests and the rest) are read again while the game runs, so the basics
entry no longer says "when you first enter the world". **Again 2026-12-22:** the guide for effects was added. **Again 2026-12-26:** what of the picture's look is data. **Again 2026-12-19:** the Ship and home entry
names the generated ship's files, which that guide now explains field by field.

## Start here

- **[Modding basics](/library#modding-basics)**: where your data folder is, how to edit the four kinds of
  file (CSV, RON, TOML, JSON) without breaking them, when the game notices a change (a moment after
  you save, as the game's lists are, or only after a restart), how to tell whether your change was
  used, what a game update does to your changes, and how to undo one. Read this first.

After that, pick whatever sounds fun. There is no required order.

## Change how the game feels

- **[Key bindings](/library#key-bindings)**: change which key does what, in Settings or in a text file.
- **[Tuning numbers](/library#tuning-numbers)**: gravity, walking speed and the other numbers you can
  tune, how the picture looks (the light, the water, stains and footprints, the graphics presets), and the
  ones that look tunable but do nothing yet.
- **[Patterns on cloth](/library#patterns)**: stripes, leaves, stars or your own on swimwear, each a small file.
- **[Themes](/library#themes)**: change the app's colours and sizes.
- **[Visual effects](/library#effects)**: change how fire, welding, spells and teleports look, make an effect
  of your own, and pick a look for the whole picture.
- **[Translations](/library#translations)**: put the app's words into another language.

## Add things to the world

- **[Items](/library#items)**: add anything a person can carry: a tool, a food, a material.
- **[Recipe](/library#recipe)**: teach the game how to turn some items into other items.
- **[Plant](/library#plant)**: add a plant you can grow, from seed to harvest.
- **[Creatures](/library#creatures)**: add animals, and say where they appear.
- **[Furniture](/library#furniture)**: add objects you place and use in a room, like a bed, shelf or desk.
- **[Vehicle](/library#vehicle)**: add something you can drive, like a truck or a rover.
- **[3D model](/library#3d-model)**: bring your own 3D shape into the game, like a crate or a statue.
- **[Audio file](/library#audio-file)**: add your own sound and tell the game when and how to play it.
- **[Music genre](/library#music-genre)**: how the app composes its music, and how to make a genre of your
  own.

## Places, homes and weather

- **[Planet](/library#planet)**: make a world of your own, with its size, colours and terrain.
- **[Ship and home](/library#ship-and-home)**: the ship you live in and the designs of the homes on it.
  (It replaces the older spaceship guide, which taught ship files the game no longer reads.) It
  ends with the generated ship's own files, `gen_rules.ron`, `drums.ron` and `looks.ron`, field by
  field: the floor's grid, the glass roof's ribs, gutters and columns, and how each material looks.
- **[Room structure](/library#room-structure)**: design a room layout the game can build from.
- **[Weather and climate](/library#weather-and-climate)**: storms and other weather events, lightning, what rain and
  snow leave on the ground, and each world's climate.

## Characters and what happens to them

- **[Characters](/library#characters)**: bodies, the way they move, their colours, and how people stand in your
  photographs.
- **[Skills](/library#skills)**: the skills a person learns, and how practice raises them.
- **[Status effects](/library#status-effects)**: effects such as being well fed, illnesses and their
  treatment.
- **[Quest](/library#quest)**: write a goal for players to chase, like "craft a compass".

## The app around the game

- **[Top menu](/library#top-menu)**: change the categories, pages and icons of the app's top menu.
- **[How-to procedure](/library#how-to-procedure)**: write a step-by-step procedure for the How-to page.

## Share your work

- **[Sharing a mod](/library#sharing-a-mod)**: package your changed files, describe them, give them to
  someone, and apply a mod someone gave you; and what the planned mod system will add.

## What still needs programming

A great deal is data, but not everything. As of 2026-12-11, these need a programmer (a change to the
program's code and a new build), and the guides say so where you would meet them:

- **New kinds of behaviour.** Data says *which* items, recipes or creatures exist and *how big* the
  numbers are; what an action or a system actually does is code. A key can be moved to any action,
  but a new action needs code ([key-bindings.md](/library#key-bindings)). A new level in Settings >
  Gameplay works only if its system understands it ([tuning-numbers.md](/library#tuning-numbers)).
- **Scripts.** Mods are data only. Nothing in the game runs a script from a mod, and no plan for one
  is written down ([mods.md](https://github.com/Shaostoul/Humanity/blob/main/docs/design/mods.md), section 7).
- **How the 3D world is drawn.** Many of its numbers are data (the light, the water, how skin and cloth
  shine: [tuning-numbers.md](/library#tuning-numbers)), but how the graphics card works with them is code. The main shader's
  parts (WGSL) reload while the game runs, and every other shader is built into the program.
- **Mouse buttons and a few page keys**, which are not in the key files yet
  ([key-bindings.md](/library#key-bindings), "What you cannot change yet").
- **Real mod packages.** Today a mod is a set of files copied by hand; the mod loader in the code is
  not switched on ([sharing-a-mod.md](/library#sharing-a-mod)).
- **Where downloads come from.** The lists of downloadable AI models and garment textures are built
  into the program on purpose, so a mod cannot point the app at other downloads
  ([mods.md](https://github.com/Shaostoul/Humanity/blob/main/docs/design/mods.md), section 3).
- **Some files are read by nothing**, so editing them changes nothing: fourteen rows of `game.csv`,
  `config.toml`, `player.toml` and `calendar.toml` ([tuning-numbers.md](/library#tuning-numbers)), and
  the old ship files in `data/ships/` (`starter_fleet.ron`, `bridge.ron`, `layout_medium.ron`,
  `reactor.ron`).

## What if I get stuck?

Every guide has a troubleshooting section and explains how to check your work.
[Modding basics](/library#modding-basics), section 4, shows the two places the game itself tells you a file
did not read: Settings > Data, and the log. If something still will not work, ask in the community
chat at [united-humanity.us](https://united-humanity.us). Someone will help.

## For people who change the program

The guides here are for changing data. To add a new *kind* of data, or change what the code does with
it, start at [the contributor guide](/library#00-start-here). The design documents behind
these guides: [hot-reload.md](https://github.com/Shaostoul/Humanity/blob/main/docs/design/hot-reload.md),
[config-and-data-folders.md](https://github.com/Shaostoul/Humanity/blob/main/docs/design/config-and-data-folders.md),
[input-and-key-bindings.md](https://github.com/Shaostoul/Humanity/blob/main/docs/design/input-and-key-bindings.md) and
[mods.md](https://github.com/Shaostoul/Humanity/blob/main/docs/design/mods.md).

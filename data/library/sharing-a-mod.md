# Sharing a mod

**Checked against the code 2026-12-11 (version 0.1589.7); again 2026-12-11 (hot reload): the game's
lists are now read again as you save them, so close the game before copying a mod in.** Read
[modding-basics.md](/library#modding-basics) first: this guide assumes you know where your data folder is
and how a game update treats your edits.

You changed the game: faster walking, a new planet, your own colours, a set of recipes. This guide
shows how to give those changes to someone else, and how to apply a change someone gave you, the way
it works **today**.

## What a mod is today

Today a *mod* is simply **a set of changed or added data files**, copied by hand into another
person's data folder.

The game's code does contain a mod loader, written on 2026-03-23, that would read mod folders from
`data/mods/` each with a description file called `mod.json`. **Nothing in the game switches it on**
(checked in the code on 2026-12-11), so a folder placed in `data/mods/` does nothing yet. The
`data/mods/README.md` in your game folder says the same. Real mod packages are planned design work,
covered at the end of this guide.

## What to include, and what never to include

**Include** only the files you changed or added, from your data folder.

**Never include** anything from your own settings folder (the one Settings > Data lists as
**Settings + identity**): `identity.json` is your account, `config.json` holds your settings, and the
other files there are your private stores. Do not include your logs or saves either. The one
exception: if your mod is a set of keys, your own `keybinds.toml` from that folder holds nothing but
keys, and is fine to share ([key-bindings.md](/library#key-bindings)).

## Step by step: package your changes

1. **Make a folder for your mod** somewhere outside the game's folder, such as your Documents. Name
   it after your mod, in lowercase words joined by hyphens: `faster-walking`.
2. **Inside it, make a folder named `data`.**
3. **Copy each file you changed into that `data` folder, at the same place it has in the game's data
   folder.** `game.csv` goes straight into `data`; a planet file goes into `data\planets\`; the theme
   goes into `data\gui\`. Make the folders as you need them.
4. **Write a `README.txt`** in the mod's folder (next to `data`, not inside it). Use the template
   below.
5. **Zip it.** In File Explorer, right-click the mod's folder, then **Send to > Compressed (zipped)
   folder**. Share the `.zip` file.

What you should end up with:

```
faster-walking/
    README.txt
    data/
        game.csv
```

### A README template

```
Faster walking
==============
What it does: walking in the Simplified pace is 6 m/s instead of 5.
Made with:    HumanityOS v0.1589.7 (Settings > Updates shows your version)
Made by:      <your name, or a name you go by>
Licence:      CC0 (public domain): do what you like with it.

Files:
  data/game.csv   REPLACES the game's game.csv (whole file).
                  The only line changed: walk_speed_simplified_mps, 5.0 -> 6.0

Install:  close HumanityOS, back up the files listed above from your data
          folder, copy this mod's data folder into your game's data folder,
          start HumanityOS.
Remove:   close HumanityOS and put your backed-up files back.
```

Write down **exactly which lines you changed or added**. A mod replaces whole files (next section),
so that list is what lets someone with an edited file of their own copy your lines into it instead
of losing their changes.

### Whole files, and what that means

Every file in a mod replaces the other person's file **whole**. So:

- if they had changed the same file, applying your mod throws their changes away (unless they back it
  up and merge by hand);
- two mods that change the same file cannot both be applied as they are: one must be merged into the
  other, line by line;
- for a list such as `items.csv` or `recipes.csv`, adding your rows to someone's own copy is often
  better than replacing their file: rows in a CSV are independent lines, so pasting yours in works as
  long as every `id` stays unique.

Files that are **new** replace nothing. A few folders are read whole, so a new file dropped into
them is picked up with no other file changing: `quests/` (every `.ron` file in it), `i18n/` (every
language file), `music/genres/` (with `music/moods/` and `music/instruments/`) and the category
folders of `how_to/`. Most other new files need a line in another file that names them: a new planet
file, for one, appears only once the star catalogue lists it ([planet.md](/library#planet)).

## Step by step: apply a mod someone gave you

1. **Close HumanityOS.** Many files are read only when it starts, and closing it means nothing writes
   over your files while you copy. (The game's lists, such as `items.csv` and `recipes.csv`, are read
   again as you save them while the game runs, so with the game open it could read a mod you have
   only half copied in.)
2. **Read the mod's README.** Check which version it was made for (your version is on **Settings >
   Updates**: "This version: v...") and which files it replaces.
3. **Open your data folder:** Settings > Data, **Game data (modding)**, **Open** (modding-basics.md,
   section 1).
4. **Back up** every file the mod will replace: copy them to a folder outside the data folder.
5. **Unzip the mod** and copy the contents of its `data` folder into your data folder. When Windows
   asks, choose to replace the files.
6. **Start HumanityOS** and try the change.
7. **Check Settings > Data.** If a file the mod brought is listed under "Not used this run", the game
   could not read it (most often the mod was made for another version, or has a mistake in it), and
   used its own copy of that file instead. The line tells you why.

**To remove a mod:** close HumanityOS, copy your backed-up files back, and delete the files the mod
added.

## Keeping a mod safe across game updates

- **Keep the mod's folder or zip outside the game's folder.** It is your master copy.
- **After an update, check Settings > Data.** A file the game carries inside itself that the mod
  changed is kept as it is and stays in use; Settings > Data lists it under "Kept as you left them".
  Another file the mod changed (a model, a texture, a sound) is replaced if the update changes it,
  and the mod's copy is kept in the `kept-edits` folder next to the data folder
  (modding-basics.md, section 5).
- **A kept file misses the update's own changes** to that file (new items, fixes). To bring the mod
  up to the new version: press **Use the game's copy** on Settings > Data, which puts the new file in
  place and keeps the mod's beside it as `<name>.yours-<version>`, then copy the mod's changed lines
  into the new file. Your README's list of changed lines is what makes this quick.
- **If the new version cannot read the mod's file**, the game sets it aside for that run and lists it
  under "Not used this run". Redo the change on the new file.

## Mods and shared servers

A mod changes your own game. A shared server keeps its own rules for the shared world, and checks
some things itself:

- **Movement:** the server checks every move against its own speed limit, so a faster walking speed
  in your `game.csv` cannot make you faster there than the server allows
  ([tuning-numbers.md](/library#tuning-numbers)).
- **The ship:** if your mod changes the ship's files in `data/ship/` (an order, the generator's
  rules, the shared places or the home pod), a server whose ship is different refuses to let you join, as "a different ship" ([ship-and-home.md](/library#ship-and-home)).

So test a mod in your own home first, and say in its README if it changes the ship.

## The licence of what you share

- **The game's data is public domain** (CC0 1.0), so you may change it and share your changes freely,
  with no conditions ([LICENSING.md](https://github.com/Shaostoul/Humanity/blob/main/LICENSING.md)). A few things in the data folder are other
  people's work under their own licences: the Library's texts (`data/library/`, CC BY-SA 4.0), the
  fonts in `data/fonts/`, and the datasets listed in [LICENSES.md](https://github.com/Shaostoul/Humanity/blob/main/LICENSES.md) (map regions,
  the star catalogue, some planet textures). If your mod includes one of those, keep its licence and
  credit with it.
- **What you made yourself is yours.** Say in your README which licence you give it. If you would like
  it to become part of HumanityOS itself, it is accepted under the licence of the folder it lands in
  (CC0 for data): [CONTRIBUTING.md](https://github.com/Shaostoul/Humanity/blob/main/CONTRIBUTING.md).
- **Do not put other people's work in a mod** (a model, a sound, a picture) unless its licence allows
  it, and include that licence.

## The planned mod system (not working yet)

What the code already describes ([mods.md](https://github.com/Shaostoul/Humanity/blob/main/docs/design/mods.md), section 4): a mod would be a folder
`data/mods/<id>/` holding its own copies of data files at the same paths as in `data/`, with a
`mod.json` naming it (`name`, `id`, `version`, `author`, `description`, `load_order`,
`dependencies`). Each of its files would replace the game's file whole, applied in load order, and
the game's own files would never need editing, so every update could bring them up to date
([data-folder-updates.md](https://github.com/Shaostoul/Humanity/blob/main/docs/design/data-folder-updates.md), "The mod overlay").

None of that runs today, and the design is not settled: where mods live, how they are ordered,
whether a mod can add or change single rows instead of whole files, what happens when two mods
change the same thing, how a mod says which versions it fits, what servers do with modded games,
how mods are shared and whether they are signed. Those open questions are listed in
[mods.md](https://github.com/Shaostoul/Humanity/blob/main/docs/design/mods.md), section 7. Until they are answered, the by-hand way above is the
way, and the format in `data/mods/README.md` may change before it works.

## Troubleshooting

**I copied a mod in and nothing changed.** If you copied it in while the game was running, look first
at Settings > Data, "Live data files": it says whether the game read the mod's files, or names the
one it refused and why. Then check the version (step 2), that you copied the *contents* of the mod's
`data` folder into your data folder (not a `data` folder inside your `data` folder), and that you
restarted. Then look at Settings > Data for "Not used this run".

**After applying a mod, a whole list went back to the original.** The mod's file could not be read,
so the game used its own copy. Settings > Data names the file and the line. The mod is probably for
another version.

**I put a mod in `data/mods/` and nothing happened.** Expected: that folder is not read yet. Copy the
mod's files into the data folder itself, as above.

**My own changes to a file disappeared when I applied a mod.** The mod replaced that file whole. Put
your backup back, then copy the mod's lines (its README should list them) into your file.

## For the curious

- The unwired loader: `crates/humanity-core/src/mods/mod.rs` (`ModManifest`, `ModLoader`; no caller).
- What an update keeps: `crates/humanity-core/src/storage/refresh.rs`, and
  `src/updater/data_sync.rs` (`kept-edits`).
- The design: [mods.md](https://github.com/Shaostoul/Humanity/blob/main/docs/design/mods.md), [data-folder-updates.md](https://github.com/Shaostoul/Humanity/blob/main/docs/design/data-folder-updates.md).

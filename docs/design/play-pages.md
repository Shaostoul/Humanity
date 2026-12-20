# Play's pages: your character, your worlds and their settings, the save editor, the aim upgrade

Status: PLAN (2026-12-15). Nothing here is built yet but the door on Play's band
([navigation-redesign.md](navigation-redesign.md) 13.14), which goes straight into the world. Each
rung below is one increment, checked and committed on its own.

**Checked against the code 2026-12-20:** Play's page is Avatar, the first of Play's four pages
([top-menu-and-game-pages.md](top-menu-and-game-pages.md) section 10); Your home, Colony and
Play's Market follow as pages of their own. Rung P4's Characters section is Avatar's banner.
**Checked against the code 2026-12-19:** Play's page now holds all of Play
([top-menu-and-game-pages.md](top-menu-and-game-pages.md) section 9): the Characters, Quests,
Inventory and Crafting pages folded into it, and its banner has a button per saved character, the
full picker and Enter the world. Play's groups in `data/gui/navigation.json` are Start (Play,
Servers, Worlds) and Your place (Your home). Rung P4 below (a Characters page) becomes a section of
Play, not a page of its own (the no-duplicate-pages rule); the Worlds page of P1 may follow it.
**Checked against the code 2026-12-16:** section 2 ("Today") and the code this plan builds on still
hold on main. Play's groups in `data/gui/navigation.json` were Doing (Crafting, Inventory, Quests),
Start (Play, Characters, Servers, Worlds) and Your place (Your home; Ship status folded into it on
2026-12-18). Worlds and Servers
are marked `"new": true` with no desktop page, and Characters opens the picker in the world
(`section: picker`). The door calls `pages/avatar.rs` `enter_world`. `cheats.rs`, `gameplay_levels.rs`,
`showroom.rs`, `frame_look_env.rs`, `PlayMode` and `Capability` (`src/config.rs`), `WorldSave`
(`persistence.rs`), `player_swing` (`combat/mod.rs`) and `saves/offline_home.json`
(`src/save_load.rs`) are all where this page says. None of rungs P1 to P6 is built.

**Code it builds on:** `src/gui/pages/avatar.rs` (the Avatar page, `enter_world`),
`src/gui/pages/showroom.rs` (the character picker in the world: WHO, WHERE, the look editor),
`src/gui/pages/cheats.rs` (the Cheats page and its gate), `src/gui/gameplay_levels.rs` and
Settings > Gameplay (the gameplay settings' levels), `src/config.rs` (`PlayMode`, `Capability`),
`crates/humanity-systems/src/persistence.rs` (`WorldSave`, snapshots), `src/save_load.rs`,
`crates/humanity-systems/src/combat/mod.rs` (`player_swing`), `src/engine/frame_look_env.rs`
(what the player looks at). **Data:** `data/gui/navigation.json` (Play's groups),
`data/gameplay/levels.json`, `data/equipment.csv`. **Related:** [play-characters.md](play-characters.md)
(WHO and WHERE), [top-menu-and-game-pages.md](top-menu-and-game-pages.md) section 4d (option D1, the
Worlds page), [cheats.md](cheats.md), [world-save-format.md](world-save-format.md),
[characters-and-servers.md](characters-and-servers.md), [creatures-and-combat.md](creatures-and-combat.md),
[loadouts.md](loadouts.md).

## 1. The operator's words (2026-12-15)

Asked what Play's band could hold, he answered (the whole message is in navigation-redesign.md
13.14):

> Then for play I like the idea of the door for immediate entry on the sliver. Then play can bring
> up the pages/widgets for characters, worlds, and what not. That way there's an easy place to see
> and modify my character and to see my world. With the ability to edit the world's config. Even a
> save editor. We know people are going to want certain cheats/dev tools. We need to use them
> anyways for testing. So, let's just make sure we incorporate them natively. Like how we know
> people are going to add aimbot we're adding it natively in the form of a modifiable upgrade for
> characters. Akin how the video game Phantom Crash has an aimbot that can be upgraded and has
> different shapes.

So: the door is the quick way in; Play's corner opens Play's pages, and those pages are where a
person sees and changes their character and their worlds, a world's settings and its save. What
people would otherwise add with outside tools (a save editor, cheats, an aimbot) is built in, so it
is safe, visible and the same for everyone.

## 2. Today

- Play's corner opens Play's table of contents (the Menu page holding Play's groups): Start (Play,
  Characters, and Worlds and Servers, which are not built), Doing (Crafting, Inventory, Quests) and
  Your place (Your home).
- **Characters** opens the character picker in the world (showroom.rs): a list of characters, the
  look editor (skin, hair, eyes, height) over the 3D figure, and the worlds to pair them with. It is
  the only place to see or change a character, and it is in 3D.
- **Worlds** does not exist. A world's details (what it is, who lives there, what is in it) show
  only as a few lines in the picker.
- **A world's settings** are not the world's: the gameplay settings' levels (hostile wildlife, how
  fast needs drain, death, and fifteen more) and the play mode (Normal, Creative, Dev) are kept for
  the whole app (`config.rs`), on Settings > Gameplay.
- **The save** is a JSON file a person can open in a text editor (`saves/offline_home.json`, each
  server's under `saves/servers/`), with snapshots kept (Settings > Data > Save snapshots). There is
  no editor for it in the app.
- **Cheats** have their own page in System's corner (cheats.md, rung 1, 2026-12-11): teleporting,
  flying, spawning creatures, stocking seeds and materials, every skill to Master, behind the Dev
  mode and the cheats switch.
- **Aiming** is only the F-key melee swing at what the crosshair is on; there are no ranged weapons
  yet (creatures-and-combat.md). The in-world screens have their own aim assist, a cone round the
  crosshair that picks the nearest button (in-world-screens.md).

## 3. The plan

### 3.1 A Worlds page (rung P1)

Top-menu-and-game-pages.md option D1, as planned there: one card per place you have a home or a
save (your own home on this computer, each server's save, named by its server), each saying what
it is (a Cabin, a Homestead; the household), who lives there (the character's name and look), when
you last played and what is in it (what you carry, what you have built and grown, the game time),
with **Play here** (into that world as its character) and, for a place with no home yet, Choose
where you live. Nothing is deleted from it. Desktop only: a browser holds no saves. It takes the
Worlds entry Play's groups already hold (`"new": true` until then).

### 3.2 The save editor, on the Worlds page (rung P2)

A card's **Edit the save** opens its save as a form: credits, what you carry (each thing and how
many), skills (level and practice), quests, the game time and the weather, the household. It is a
cheat, so it sits behind the Cheats page's gate (the Dev mode and the cheats switch), greyed with the
reason otherwise, as every cheat is. Before the first change a snapshot is taken (the save's own
snapshots, so Restore puts it back), and the save records that it was edited (cheats.md's honest
record). **Open the save file** shows the file in the Files page's HumanityOS folder, for a text
editor (the moddable-with-a-text-editor rule). A server's save on this computer is editable only
while you are not in that world; once servers send their own rules (cheats.md section 5), a server
that allows no cheats greys it there.

### 3.3 Each world's own settings (rung P3)

The gameplay settings' levels and the play mode move from the app into the world: a home's save
holds its own, a new world starts from the levels shown when it is made, and a server's world takes
the server's rules. The Worlds page shows and changes them on each card (the same controls Settings
> Gameplay draws today, from the same `levels.json`), and Settings > Gameplay goes, so there is one
place for them (the no-duplicate-pages rule). No old saves need reading: there is no
backwards-compatibility debt before 1.0, so a save made before this rung starts with the defaults.

### 3.4 A Characters page (rung P4)

One card per character: its name (renamed in place), its look (its colours, and **See in 3D**, which
opens the picker's look editor and comes back here), the worlds it lives in, and its **upgrades**
(3.5). It takes the Characters entry of Play's groups; the 3D picker stays the way to pair a
character with a world and go in, opened from the Avatar page, from this page and by the door when
nothing has been played yet.

### 3.5 The aim upgrade (rung P5, its own design document first)

The operator: an aimbot "natively in the form of a modifiable upgrade for characters ... upgraded
and has different shapes". So aim help is part of the game, the same for everyone, not an outside
tool for a few:

- **A targeting aid the character wears**, upgraded in levels: the realistic-first form is a fire
  control computer in the suit's display, the kind real sights and vehicles carry, which picks a
  target inside its zone and pulls the aim toward it.
- **Its zone has a shape** that a person chooses and that an upgrade widens: a circle, a wide box, a
  tall box, a cone. Each shape and each level (size, how hard it pulls, how fast it locks, what it
  may lock on: creatures, the arena's other players, things) is a row of data, so a modder adds a
  shape in a text editor.
- **Shown, never hidden**: its zone is drawn in the display while it is on, the Characters page
  shows its level and shape, and a game played with it says so.
- **A server decides**: it may allow it, cap its level or turn it off for its arenas (the server's
  rules, cheats.md section 5), and the page says when a server's rule is why.
- **First use**: the melee swing, which today strikes only what the crosshair is on, picks the
  target inside the zone; ranged weapons use the same aid when they come. The in-world screens'
  cone stays a separate, always-on help for pressing buttons.

The game borrows the idea of an upgradeable aim assist with shaped zones (common to mech games),
never another game's names, pictures or numbers. Its design document comes before its code: the
data shape, the per-frame cost, the network footprint (only the chosen shape and level travel, at a
low rate) and the arena rules.

### 3.6 More cheats, natively (rung P6, cheats.md section 5)

Built in the order cheats.md section 5 gives: can't be hurt (every harm through one function
first), give any item, set the time of day and the weather, set a vital, reveal the map, a key for
each cheat that makes sense in the world, and the server's rules on which cheats it allows. They
stay on the Cheats page in System's corner; the Worlds and Characters pages link to it where a cheat
changes what they show.

## 4. Rules every rung keeps

- Words by key, every control hinted, colours from the theme, numbers and shapes in data files.
- A cheat is greyed with its reason, never hidden (cheats.md's gate).
- Nothing is deleted without a snapshot, and a save edited or played with cheats says so.
- Each rung's tests are seen red once, and its page gets a snapshot looked at before it ships.

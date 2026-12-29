# Cheats: one page for every cheat

Status: rung 1 built 2026-12-11 (the category and the page, the switch and the play mode, the
cheats moved out of Dev). This document is the whole plan; later rungs are listed at the end.

## 1. The operator's words (2026-12-11)

Asked about the top menu's new order ("Life · Stuff · Chat · Humanity · Apps · Library · Play ·
Dev · Settings"), he answered:

> "I like your suggestion. Let's add a dedicated cheats button between dev and settings. That way
> we can trim some of the stuff from dev that's mostly just cheats. Like teleportation,
> immortality, no clipping, spawning items, whatever."

## 2. What a cheat is, and what stays in Dev

A **cheat** bends the game's rules for one player: it puts something in the world or the pack that
was not earned, moves the player where walking cannot, or takes a rule away (gravity, walls,
harm). A **dev tool** looks inside without changing what the game allows: a frame-cost table, the
planet tuner's readouts, the journal, the agents view, the AI engine, the skeleton overlay. Cheats
live on the Cheats page; dev tools stay on the Dev page and its row, and are never trimmed (the
forever-development rule in CLAUDE.md).

## 3. The gate

A cheat works while **both** hold (`GuiState::cheats_active`, src/gui/mod.rs):

- the play mode grants it (`Capability::Cheats`, src/config.rs: the Dev mode only; Normal plays
  by the survival rules, Creative gives free materials without cheats), and
- the **cheats switch** is on (`Theme::cheats_enabled`, kept in data/gui/theme.ron). Its one
  control is on the Cheats page (until 2026-12-11 it was Settings > Animations > Developer
  cheats); it saves itself at the frame's end.

The page shows which play mode is on and a button to Settings > Gameplay, where the mode is chosen.
While the cheats are unavailable, every control stays in its place, greyed, and opens to say why
(`widgets::unavailable`): the play mode first, then the switch. Nothing is hidden silently.

Every restriction a cheat had before it moved stays exactly: teleporting while joined to a
shared world needs the Dev mode and steps you out of that world first (others see you leave;
Return home steps you back in), and the page says so where it applies.

## 4. Rung 1 (2026-12-11): what moved

From the Dev page: the creature and person spawner (any species of data/creatures.csv in front of
you, despawn all, the count; its list is the creature registry's rows, `GuiState.world_people.creature_species`,
so a species a live edit adds is listed at once, 2026-12-12), the Travel card (teleport to any body of the solar system, land on
its surface, the fly speed, Return home, the F6 location bookmarks), and fly mode as a switch
(no gravity, through walls; F9 ends it, and without it leaves the body as a ghost for anybody, docs/design/astral-projection.md). From other pages: Stock seeds and Grow all
(Inventory's Garden), Stock all materials (Crafting) and Every skill to Master (Profile's skills).
The G walk-up creature editor, a cheat drawn in the world, is drawn from the Cheats page's module.

## 5. What Cheats grows into

- **Can't be hurt (immortality).** Not built in rung 1, on purpose: harm reaches the player's
  health in more than one place today (the food system's body pass for vitals, wounds and
  illness; the combat system for a blow; the atmosphere system for bad air; the disasters system),
  so a switch would mean scattered checks. The rung first funnels every harm to the player through one function,
  then puts the switch there, under the same gate.
- **Which cheats a server allows, as data.** A server's rules (data the server sends with its
  other rules, the way it sends gameplay levels) name the cheats its players may use; the page
  greys the rest and says the server's rule is why. Offline, the switch and the mode decide.
- **Key bindings for cheats in the bindings data.** F9 ends fly mode today (`leave_body` in
  data/keybinds.toml, the desktop's key file; data/keybindings/ holds the website's); each cheat
  that makes sense from inside the world (spawn the last species, Return home, can't be hurt) gets
  a binding there, rebindable in Settings > Controls and in a text editor.
- **More cheats as rows of data, not code:** give any item (the item registry, like the spawner's
  species list), set the time of day and the weather, set a vital, reveal the map. Each lists in
  a data file what it changes, so the page and an AI can enumerate them.
- **An honest record.** A cheat used in a game is noted in that game's save, so a screenshot or a
  record of a game played with cheats says so (the HUD's DEV tag already does on screen).

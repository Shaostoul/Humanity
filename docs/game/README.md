# docs/game: the first game design notes

This folder holds the game's first design notes, written mostly from March to June 2026, before the
engine, the ship and the simulation took the shape they have now. Most of them have been replaced by
a design doc in [docs/design/](../design/), which describes the systems as built. A replaced note
is deleted once its successor holds everything worth keeping; the successor names the commit to
read it at.

**Start in [docs/design/README.md](../design/README.md)**, the index of every system design doc.
Come here for the history of an idea, or for the few notes below that are still the only written
record of a direction. Rebuilt 2026-12-11 (this page used to list one file).

## Still the only record of an idea (not built, or partly built)

| Note | What it holds |
|------|---------------|
| [expedition-stealth-and-awareness.md](expedition-stealth-and-awareness.md) | The operator's 2026-06-13 idea for expeditions, stealth and awareness; the label level-of-detail and Tab reveal are its first built slice. |
| [turret-defense-minigame.md](turret-defense-minigame.md) | A point-defense minigame on the hull, captured 2026-06-13; not built (listed in [activities.md](../design/activities.md)). |
| [intro_sequence.md](intro_sequence.md) | "The Dream" intro, never built; [game-setting-and-intro.md](../design/game-setting-and-intro.md) and [intro-departure.md](../design/intro-departure.md) propose its replacement. |
| [session_modes.md](session_modes.md) | A LAN and direct host/join model; the multiplayer actually built is relay-authoritative ([relay-architecture.md](../design/relay-architecture.md)). |
| [social_vs_game_state_boundary.md](social_vs_game_state_boundary.md) | Which state belongs to the social network and which to the game. |
| [model-pipeline.md](model-pipeline.md) | The GLB model pipeline as of v0.734; the current how-to is [docs/dev/adding-3d-models.md](../dev/adding-3d-models.md). |
| [offline_playable_no_combat_milestone.md](offline_playable_no_combat_milestone.md) | The offline, no-combat milestone; its loop shipped, its CLI crate never existed. |
| [offline_world_loop_scaffold.md](offline_world_loop_scaffold.md) | The offline world loop's split; the headless runner that exists is [headless-sim-runner.md](../design/headless-sim-runner.md). |
| [crypto_exchange.md](crypto_exchange.md) | The March 2026 payment layer; superseded, and the wallet was removed on 2027-01-01 (see its banner and [wallet.md](../design/wallet.md)). |

## Superseded

| Note | Replaced by |
|------|-------------|
| [humanity_one.md](humanity_one.md), [ship_zoning_transit.md](ship_zoning_transit.md) | [mothership-master-plan.md](../design/mothership-master-plan.md) |

The other superseded notes here (farming and its folder, gardening, construction and its folder,
the quest engine, the difficulty matrix, the merge rules, world resources, celestial navigation,
the first-person controller contract, the traversal plan, the camera modes, character
customization, the command-line playtest mode and the geographic data plan) were deleted on
2026-12-19. Each successor design doc ends with "Earlier documents this replaces", which names
the commit to read the old note at.

When a note here is replaced, add the banner to it and move its row to the second table; a new game
design doc goes in docs/design/, not here.

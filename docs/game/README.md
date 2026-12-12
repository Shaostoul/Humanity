# docs/game: the first game design notes

This folder holds the game's first design notes, written mostly from March to June 2026, before the
engine, the ship and the simulation took the shape they have now. Most of them have been replaced by
a design doc in [docs/design/](../design/), which describes the systems as built. Each replaced
note carries a "Superseded" banner naming its successor; its body is kept as the record of the idea.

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
| [camera_modes_architecture.md](camera_modes_architecture.md) | Camera modes for play and planning; the camera as built is [camera-system.md](../design/camera-system.md). |
| [crypto_exchange.md](crypto_exchange.md) | The March 2026 payment layer; its key derivation is superseded (see its banner and [wallet.md](../design/wallet.md)). |

## Superseded (each banner names the doc that replaced it)

| Note | Replaced by |
|------|-------------|
| [farming.md](farming.md), [farming/](farming/) (README, states, processes) | [farming-crop-model.md](../design/farming-crop-model.md) |
| [gardening.md](gardening.md) | [farming-crop-model.md](../design/farming-crop-model.md), [quest-chains.md](../design/quest-chains.md) |
| [construction.md](construction.md), [construction/](construction/) (README, states, processes) | [building-in-the-world.md](../design/building-in-the-world.md), [construction-architecture.md](../design/construction-architecture.md) |
| [quest_engine_architecture.md](quest_engine_architecture.md) | [quest-chains.md](../design/quest-chains.md) |
| [difficulty_fidelity_matrix.md](difficulty_fidelity_matrix.md) | [game-modes.md](../design/game-modes.md) |
| [merge_rules_examples.md](merge_rules_examples.md) | [characters-and-servers.md](../design/characters-and-servers.md) |
| [world_resources.md](world_resources.md) | [two-realities.md](../design/two-realities.md) |
| [humanity_one.md](humanity_one.md), [ship_zoning_transit.md](ship_zoning_transit.md) | [mothership-master-plan.md](../design/mothership-master-plan.md) |
| [celestial_navigation.md](celestial_navigation.md) | [maps-zoom-to-anything.md](../design/maps-zoom-to-anything.md) |
| [first_person_controller_contract.md](first_person_controller_contract.md) | [gravity-and-movement.md](../design/gravity-and-movement.md), [movement-aboard.md](../design/movement-aboard.md) |
| [first_third_person_traversal.md](first_third_person_traversal.md) | [camera-system.md](../design/camera-system.md) |
| [character_customization_roadmap.md](character_customization_roadmap.md) | [character-animation.md](../design/character-animation.md) |
| [cli_playtest_mode.md](cli_playtest_mode.md) | [headless-sim-runner.md](../design/headless-sim-runner.md) |
| [geographic-data.md](geographic-data.md) | [whole-earth-maps.md](../design/whole-earth-maps.md), [planet-terrain.md](../design/planet-terrain.md) |

When a note here is replaced, add the banner to it and move its row to the second table; a new game
design doc goes in docs/design/, not here.

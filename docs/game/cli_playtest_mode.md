# CLI Playtest Mode

> **Superseded (2026-12-11):** by [headless-sim-runner.md](../design/headless-sim-runner.md), which
> describes the scriptable, GPU-free simulation that exists: `HumanityOS --sim` runs the game's
> real systems faster than real time, and `HumanityOS --sim verbs -` reads JSON verbs on standard
> input (`src/main.rs`, `src/engine/verbs.rs`). Kept as a record of an earlier idea, a
> `humanity-cli-game` REPL binary from a multi-crate layout that was never adopted; none of its
> commands below (`farm_tick`, `craft_filter`, `treat_water`, `save_db`/`load_db`) exist. (The
> repository has been a Cargo workspace building one binary, `HumanityOS`, since 2026-11-01; this
> banner used to say "single crate".)

CLI mode is an official testing surface, not a throwaway debug script.

## Purpose

- allow full gameplay loop testing in headless environments
- make deterministic scenario replay easy
- enable AI to execute game actions and validate outcomes

## Requirements

- command REPL and scriptable command stream
- status/inspect commands expose key world state
- save/load snapshot commands
- deterministic command processing
- mode/difficulty controls surface session orchestration behavior

## Initial command set

- `help`
- `status`
- `look`
- `move <n|s|e|w>`
- `look_dir <yaw_delta> <pitch_delta>`
- `rest`
- `drink`
- `eat`
- `gather <wood|fiber|scrap|food>`
- `craft_filter`
- `treat_water`
- `farm_tick`
- `inventory`
- `objective`
- `practice <skill>`
- `lesson`
- `set_difficulty <baby|easy|medium|hard|realistic>`
- `transition <offline|host|join|dedicated>`
- `save <path>`
- `load <path>`
- `save_db <db_path> <slot>`
- `load_db <db_path> <slot>`
- `events <db_path> <slot> [limit]`
- `quit`

## Future expansion

- construction and energy systems commands
- richer quest/economy command flows
- multiplayer simulation test commands
- deterministic replay execution from event logs

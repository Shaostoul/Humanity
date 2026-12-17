# SQLite Save Backend (In-Game Accessible)

> **Superseded (2026-12-11):** by [world-save-format.md](../design/world-save-format.md), which describes how the
> game is saved today: JSON save files on the device (`WorldSave`), written atomically with snapshots, and no
> desktop SQLite store, events table or `save_db` / `load_db` / `events` commands (none of those exists). The
> only SQLite game store is the relay's (`game_world_snapshots`, `player_progress`). Kept as a record of the
> first persistence plan.

## Goal
Use SQLite as the first persistence backend while keeping save management accessible from inside the game/CLI.

## Why
- transactional integrity for world data
- no dependency on external save editors
- in-game controlled save/load/event inspection

## Current scaffold

- module (single-crate layout, post-v0.90): world persistence in `crates/humanity-systems/src/persistence.rs`;
  relay-side SQLite domain modules in `src/relay/storage/`. (This doc originally
  referenced a `crates/persistence-sqlite` (removed) sub-crate, which no longer exists.)
- snapshots table with JSON world blob + tick metadata
- append-only events table for audit/replay preparation

## In-game/CLI accessibility

CLI commands:
- `save_db <db_path> <slot>`
- `load_db <db_path> <slot>`
- `events <db_path> <slot> [limit]`

## Security direction

- closed-profile dedicated servers should keep authoritative DB server-side
- clients may view selected profile metadata via game UI, not direct DB file edits

## Next migration target
Hybrid persistence:
- SQLite snapshot/checkpoint store
- CBOR event log for deterministic replay/audit

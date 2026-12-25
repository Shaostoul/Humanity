# 06-SOURCE-OF-TRUTH-MAP

<!-- planned files: crates/humanity-systems/src/orbital.rs crates/humanity-systems/src/carpentry.rs -->

This file links **vision -> design docs -> implementation status** so new humans and AIs can quickly tell what is already real vs planned.

**Checked against the code 2026-12-11:** corrected the "single Rust crate" claims (a workspace of
crates by layer, [02-ARCHITECTURE](/library#02-architecture)); replaced the `docs/design/` subfolders,
which do not exist (the folder is flat), and `web/activities/` (removed), which does not exist, with real
paths; the protocol crate's file list; the systems' registered and deferred counts; the update
distribution doc, which is at `docs/design/update_distribution_architecture.md`; and the crate
split's planned count (15 crates in `scripts/crate-layers.json`).

> For the real, current picture of the code use **[02-ARCHITECTURE](/library#02-architecture)**,
> **[../../CLAUDE.md](https://github.com/Shaostoul/Humanity/blob/main/CLAUDE.md)** and the docs router **[../README.md](https://github.com/Shaostoul/Humanity/blob/main/docs/README.md)**.

Last updated: 2026-12-11

## 1) Canonical source hierarchy

When files disagree, use this precedence:

1. `docs/accord/` (principles, governance, constraints)
2. `docs/design/` (architecture/system behavior and contracts)
3. `data/` (structured runtime/canonical datasets)
4. `src/`, `crates/`, `web/` (implementation layers: one Cargo workspace that compiles into one binary; `server/` and `native/` were folded into `src/` at v0.90 and no longer exist)
5. `docs/website/` content is presentation; canonical meaning stays upstream

See also: `docs/website/README.md`.

## 2) Current implementation snapshot (reality check)

### Rust workspace (one unified binary, post-v0.90)

- `src/`, the root package, all features behind flags, and the crates cut
  out of it so far: core, protocol, ship, terrain, systems, music, animation, ai-protocol and dm
  under `crates/` (the root `Cargo.toml`'s `[workspace] members` is the list; the crate split,
  `docs/design/crate-split.md`). `src/relay/` is the axum
  relay server (was `server/`); the rest is the game engine. Build
  modes: `HumanityOS` (native desktop) / `HumanityOS --headless` (relay).

### Other implemented runtime surfaces
- `web/chat/` (web client served by relay)
- `web/pages/` (the website's pages, mirroring the native app's) and `web/home/`
- `web/shared/` (shared front-end assets/scripts)
- `docs/website/` (public docs/presentation site)

### Important gap

Most domain systems are documented in `docs/design/` AND implemented as modules under `crates/humanity-systems/src/`. The live list of systems that exist but are not yet registered in the runtime is `DEFERRED_SYSTEMS` in `tests/engine_wiring_lint.rs`, which the build enforces; read that rather than this paragraph, because it cannot go stale without failing a test.

## 3) Design-to-implementation map

## A) Ecosystem vision and product direction

- Design sources:
  - `docs/OVERVIEW.md` (the whole project on one page)
  - `docs/ROADMAP.md` (the live, actively-maintained strategic roadmap; the old
    `product_roadmap.md`, `ecosystem_architecture.md`, and
    `project_universe_integration.md` drafts were archived to `docs/history/` 2026-06-30,
    superseded by this file)
- Implementation now:
  - Partially reflected in relay + web experience + native desktop app
- Status:
  - **Documented: strong**
  - **Implemented: partial**

## B) Identity, cryptography, signed object model

- Design sources:
  - `docs/design/client_side_identity_keys.md`
  - `docs/design/canonical_encoding_and_hashing.md`
  - `docs/network/object_format.md`
- Implementation now:
  - `crates/humanity-protocol/src/{encoding,hash,object,signed_request,key_card}.rs` (+ `pq_crypto.rs`, `did.rs`, `kdf.rs`); which algorithm does what: `docs/reference/cryptography.md`
- Status:
  - **Documented: strong**
  - **Implemented: strong (core foundation)**

## C) Relay/server, realtime transport, API surface

- Design sources:
  - `src/relay/relay.rs`'s `RelayMessage` enum is the only spec of the real
    WebSocket protocol; the old `realtime_transport.md` / `realtime_relay_protocol.md`
    docs described a fictional CBOR frame protocol that was never built and were
    deleted 2026-06-30
  - `docs/network/server_federation.md`
- Implementation now:
  - `src/relay/{relay,api,mod}.rs` + `src/relay/storage/*.rs` + `src/relay/handlers/*.rs` (entry point `src/program.rs`, `--headless`)
- Status:
  - **Documented: strong**
  - **Implemented: strong (MVP and beyond)**

## D) Systems domains (construction, farming, education loops, etc.)

- Design sources:
  - the flat `docs/design/` folder, one document per system (`docs/README.md` routes it);
    the ECS and how systems are registered: `docs/design/ecs-and-systems.md`
- Implementation now:
  - Domain systems live in `crates/humanity-systems/src/`, a crate of its own since the crate
    split's rung 2 (2026-11-02), registered in `src/engine/sim_boot.rs`
- Status:
  - **Documented: strong**
  - **Implemented: mostly registered.** On 2026-12-11, 24 systems are registered and 15 are
    deferred, each with a written reason in `DEFERRED_SYSTEMS` (`tests/engine_wiring_lint.rs`),
    which is the list to read, since it cannot go stale without failing a test.

## E) Game/immersive integration

- Design sources:
  - `docs/design/frame-loop.md` (the frame as built), `docs/design/engine-architecture.md`
    (the v1.0 engine target), `docs/design/gameplay-loop-map.md`
- Implementation now:
  - `src/` and `crates/` contain the Rust game engine and systems (one workspace); the web
    mirrors pages, not the 3D game
- Status:
  - **Documented: medium-strong**
  - **Implemented: engine substantial, content early.** The renderer, terrain,
    collision, audio, ECS and the farming/crafting/combat/AI systems are built and
    registered (the rapier rigid-body world is linked but never stepped:
    `docs/design/physics-and-collision.md`); what is early is game CONTENT and progression,
    not the engine under it. `DEFERRED_SYSTEMS` in `tests/engine_wiring_lint.rs` is the
    enforced list of what is still unwired.

## F) Desktop app distribution

- Design sources:
  - `docs/admin/distribution-mirrors.md`, `docs/admin/torrent-infrastructure.md` and
    `docs/design/update_distribution_architecture.md` (once under `docs/design/runtime/` (removed))
- Implementation now:
  - The native binary, published per-platform by `.github/workflows/build-desktop.yml`,
    mirrored to the VPS release directory; the in-app updater (`src/updater/`). Tauri was
    deprecated and removed.
- Status:
  - **Documented: present**
  - **Implemented: the native binary's releases and updater are live; the Tauri path is removed**

## G) Website/docs publishing

- Design sources:
  - `docs/history/md_information_architecture_plan.md` (the path here had an
    extra `docs/design/` prefix and pointed at nothing)
- Implementation now:
  - `docs/website/` + mirrored/public docs strategy
- Status:
  - **Documented: strong**
  - **Implemented: strong (presentation layer)**

## 4) Where new contributors should start

1. `docs/contributor/00-START-HERE.md`
2. `docs/contributor/01-VISION.md`
3. `docs/contributor/02-ARCHITECTURE.md`
4. `docs/contributor/03-MODULE-MAP.md`
5. This file (`docs/contributor/06-SOURCE-OF-TRUTH-MAP.md`)

## 5) Next execution step (recommended)

> Updated 2026-12-11: the v0.90 restructure removed the old workspace and
> its sub-crates; the crate split (decided 2026-10-30, `docs/design/crate-split.md`)
> brought back a workspace of crates BY LAYER (15 planned in `scripts/crate-layers.json`;
> rungs 0 to 2 cut 2026-10-31 to 2026-11-02, rung 3 next). New domains are still not crates of
> their own: add a domain as a **module** inside the crate its layer belongs to
> (`scripts/crate-layers.json`).

Add one pilot domain module (example: `crates/humanity-systems/src/orbital.rs` or
`crates/humanity-systems/src/carpentry.rs`) that:

- reuses shared primitives from `crates/humanity-protocol/src/` (crypto/encoding) and
  the ECS in `crates/humanity-core/src/ecs/` where appropriate,
- has clear inputs/outputs and `#[cfg(test)]` unit tests,
- maps directly to one existing `docs/design/*.md` doc,
- registers with the `SystemRunner` in `src/engine/sim_boot.rs` if it ticks per-frame
  (`docs/design/ecs-and-systems.md`, "How to add a system"),
- keeps domain content data-driven (`data/*.csv|toml|ron|json`) per the
  infinite-of-X rule, no hardcoded arrays of domain objects.

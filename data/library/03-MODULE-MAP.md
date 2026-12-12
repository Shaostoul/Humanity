# 03-MODULE-MAP

**Checked against the code 2026-12-11:** corrected the claim that everything is one `src/` crate
(the workspace is cut into crates by layer, [02-ARCHITECTURE](/library#02-architecture)), the physics
line (rapier is linked but never stepped), the orbital line (the solar system is
`humanity_core::cosmos`), and the paths of skills, crafting and farming, which are folders now.

This file defines feature/content domain intent in plain language. "Module" here
means a coherent feature area (a systems module under `crates/humanity-systems/src/`, or a data
domain under `data/`), NOT a Cargo crate of its own. The workspace IS split into crates, but by
layer (core, protocol, ship, terrain, systems, and the rest; [crate-split.md](https://github.com/Shaostoul/Humanity/blob/main/docs/design/crate-split.md),
the cards in [docs/crates/](https://github.com/Shaostoul/Humanity/blob/main/docs/crates/README.md)), never one crate per domain. See
`00-START-HERE.md`'s note on this: an earlier draft of this doc described a crate per domain with
dependency-isolation rules; that was never built and per the operator (2026-06-30) is not the
direction. Where each source file lives: [code-map.md](https://github.com/Shaostoul/Humanity/blob/main/docs/ai/code-map.md).

## Shared foundations

Cross-cutting concerns most domains touch, currently implemented inline where needed
rather than as their own module, promote to a shared module if duplication becomes a
real problem:

- **Math**: units, formulas, conversions, vectors, interpolation
- **Physics**: kinematics, dynamics, trajectories, orbital calculations. What runs is geometric
  collision, the walk's gravity and falls, and the solar system's Kepler orbits
  (`crates/humanity-core/src/cosmos.rs`); rapier3d is linked in `crates/humanity-core/src/physics/`
  but never stepped ([physics-and-collision.md](https://github.com/Shaostoul/Humanity/blob/main/docs/design/physics-and-collision.md))
- **Materials**: properties, constraints, process behavior (`data/chemistry/`, `data/materials.csv`)
- **Progression**: skill levels, mastery, prerequisites (`crates/humanity-systems/src/skills/`, `data/skills/skills.csv`)

## Domain areas

Each domain area, built or planned, should have:

- purpose
- inputs/outputs
- which `crates/humanity-systems/src/` module or `data/` file it lives in (or would live in)
- a test scenario
- how it surfaces in-game and in the real-world/platform side

Combat and crafting content domains (planned/partial, not all built yet, check
`docs/STATUS.md` and `tests/engine_wiring_lint.rs::DEFERRED_SYSTEMS` for what's
actually registered and ticking before assuming any of these exist):

- **firearms**: internal/external ballistics and handling logic
- **grenades**: throw dynamics, timing/fuse behavior, blast modeling
- **orbital**: spacecraft and planetary orbital mechanics (`crates/humanity-core/src/cosmos.rs`,
  `data/star_systems/sol.json`; ship flight in `crates/humanity-systems/src/flight.rs`)
- **carpentry**: measuring, cutting/joining, structure planning (ties to the real
  Construction/Build Editor, see `docs/STATUS.md`'s Construction section)
- **welding**: weld process parameters, materials joining outcomes
- **crochet**, **stained-glass**, **pottery**: creative/craft content (`data/creative_arts.ron`)
- **swordmaking**: forging flow, geometry, material treatment sequencing (ties to the
  real ore-to-ingot-to-alloy crafting chain, `crates/humanity-systems/src/crafting/`)

## Naming conventions

- Rust modules: `snake_case` (e.g. `crates/humanity-systems/src/farming/`)
- Public types: `PascalCase`
- Data files: match the domain name, `kebab-case` or `snake_case` depending on
  existing sibling files in that `data/` subfolder, follow local convention.
- Keep APIs explicit; avoid hidden global state.

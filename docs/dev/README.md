# docs/dev/ - Content Pipelines and Dev Instrumentation

How to ADD things to HumanityOS (data, pages, shaders, sounds, models, planets, systems, routes,
lints, settings) and how to measure the running game. Every guide is grounded in the actual code
with real file paths; when a guide and the code disagree, the code wins and the guide needs a fix.
House rules: plain language for three audiences (operator, contributors, AI agents), em dashes
sparingly (a handful in a long document, never two in one paragraph; CLAUDE.md, "Writing style"),
cross-link instead of duplicating.

**New to the project? Start with the ordered on-ramp in [docs/contributor/](../contributor/)**, in
this order: [setup-windows.md](../contributor/setup-windows.md) or
[setup-linux.md](../contributor/setup-linux.md),
[first-build-and-run.md](../contributor/first-build-and-run.md),
[dev-loop.md](../contributor/dev-loop.md), [checks-and-lints.md](../contributor/checks-and-lints.md),
[words-and-docs.md](../contributor/words-and-docs.md), then
[first-pull-request.md](../contributor/first-pull-request.md). Come back here when you know what you
want to add. For design rules see [docs/design/](../design/).

## Worked walkthroughs: one real change, end to end

| Guide | One line |
|-------|----------|
| [adding-a-system.md](adding-a-system.md) | A simulation system end to end (components, the tick, its data file, its tests), modelled on the livestock system. |
| [adding-a-relay-route.md](adding-a-relay-route.md) | A server route and its table on the relay, modelled on `GET /api/server-operator`. |
| [adding-a-lint.md](adding-a-lint.md) | A std-only lint in `tests/`, proved red first, modelled on `tests/fling_lint.rs`. |
| [adding-a-setting.md](adding-a-setting.md) | A desktop setting from its config field to its Settings control, modelled on `map_packs_on_wifi`. |

## The content guides

| Guide | One line |
|-------|----------|
| [adding-game-data.md](adding-game-data.md) | The data-driven content system: `data/` and `schemas/`, the built-in fallback copies, what `just validate-data` really runs (it needs a checkout with cargo), which files reload live and which need a restart, id conventions, and a worked add-a-plant example (kohlrabi, illustrative numbers). |
| [adding-ui-pages.md](adding-ui-pages.md) | A native egui page and its web mirror: `src/gui/dispatch.rs`, the menu in `data/gui/navigation.json` (generated into the website by `scripts/gen-navigation.js`), every word and hint by key, the fifteen lints that read page code, PAGES.md, snapshots; why not `just new-page` or `app/web/`. |
| [adding-shaders.md](adding-shaders.md) | The megashader's 14 numbered parts in `assets/shaders/pbr/`, its six classes and 16 registered pipelines, material types 0 to 30 and adding the next, bind groups, live hot reload of the parts, the naga/FXC gotchas, and `just verify-runtime`. |
| [adding-sounds-music.md](adding-sounds-music.md) | Music as data for the live composer (`crates/humanity-music`), and adding a sound effect today: the file, its `data/sounds.toml` entry, its name and loudness, `pending_sfx` or `push_sfx_event`, Settings > Audio > Sound levels. |
| [adding-3d-models.md](adding-3d-models.md) | The glTF pipeline: the single-mesh single-primitive loader, placed machines with several materials, fitted to their height, the repack/split script, type-19 textured rendering, `decorations.ron` scatter, triangle budgets. |
| [adding-planets-celestial.md](adding-planets-celestial.md) | Celestial bodies: the `sol.json` catalog, `PlanetDef` surfaces (reloaded live), the HOSALB1 albedo and heightmap pipelines, gas-giant shader params. |

## Measuring and testing the running game

| Guide | One line |
|-------|----------|
| [performance-profiling.md](performance-profiling.md) | Overlays (F2/F3/F4), the `debug/` file protocol, the portable perf probe, ChunkDiag, where the frame budget goes. |
| [visual-and-perf-sweeps.md](visual-and-perf-sweeps.md) | 3D visual-regression and performance sweeps that drive the real game through a fixed set of vantages. |
| [updater-testing.md](updater-testing.md) | Pre-release checklist for the auto-updater flow. |

## Records

Dated notes kept as written: findings from specific profiling sessions
(`performance-findings-<date>.md`), [rendering-research-atmosphere-water.md](rendering-research-atmosphere-water.md)
(2026-07-20 research; its baseline is the deleted `pbr_simple.wgsl`),
[code-structure-plan.md](code-structure-plan.md) (the 2026-07-24 structure assessment, partly
overtaken by the crate split), [docs-audit-2026-07-23.md](docs-audit-2026-07-23.md) and
[docs-audit-2026-12-11.md](docs-audit-2026-12-11.md) (the system documents, the modding guides and the
developer on-ramp: what was checked, written and found).

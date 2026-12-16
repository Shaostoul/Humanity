# Native engine: the early plans (2026-03 to 2026-06)

This folder holds the first plans for the native Rust and wgpu engine, written from March to June
2026, before most of the engine existed. They are kept as a record of what was proposed. They are
not the current design: for how the engine works today, start from the current documents below.
(Checked against the code 2026-12-11.)

## Where the current documents are

- The renderer: [docs/ai/renderer.md](../ai/renderer.md) (the rules every renderer change follows)
  and [renderer-roadmap.md](../design/renderer-roadmap.md) (what the renderer has, what it lacks,
  and the order to build it); the frame end to end, [render-frame.md](../design/render-frame.md);
  the materials and pipelines, [materials-and-pipelines.md](../design/materials-and-pipelines.md).
- The renderer crate's card: [docs/crates/humanity-renderer.md](../crates/humanity-renderer.md).
- Graphics settings: [graphics-settings.md](../design/graphics-settings.md).
- The crates and the workspace: [crate-split.md](../design/crate-split.md) and the crate cards in
  [docs/crates/](../crates/README.md).
- Planet terrain: the terrain crate's card, [docs/crates/humanity-terrain.md](../crates/humanity-terrain.md).
- The camera: [camera-system.md](../design/camera-system.md).
- Web pages on in-world screens: [readable-web.md](../design/readable-web.md),
  [in-world-screens.md](../design/in-world-screens.md) and, for watching video platforms,
  [embedded-browser.md](../design/embedded-browser.md).

## The files here, and what became of each

- `renderer_architecture.md`: the 2026-03 renderer proposal (Vulkan first, a deferred and forward
  frame graph). **Superseded** by renderer-roadmap.md; the game runs DirectX 12 on Windows as a
  forward renderer.
- `custom_rust_wgpu_runtime_plan.md`: the scaffold plan for `core-*` and `engine-*` crates.
  **Superseded** by crate-split.md; those crates were never made.
- `visual_downgrade_matrix.md`: five global quality tiers. **Superseded** by graphics-settings.md,
  where each control has its own levels, kept as data, each with its cost.
- `in_game_browser.md`: a Chromium-on-a-texture design. **Superseded** (its own banner, 2026-09-16)
  by the readable web, with embedded-browser.md for watching video.
- `planet_icosphere_voxel_plan.md`: icosahedron root patches, a quadtree per face, skirts and LOD.
  **Built** in that shape (`crates/humanity-terrain/src/planet_chunks.rs`); the planet's local
  voxel edit layer is not (asteroids have voxel volumes of their own, `asteroid.rs`).
- `asset_budget_policy.md`: early size budgets. Overtaken by the operator's rule of 2026-11-09,
  "Space is not scarce for real assets" (CLAUDE.md): its "avoid large unique 4K texture sets" no
  longer holds.
- `performance_targets.md` and `streaming_bundle_format.md`: early notes on frame-rate targets and
  update bundles. Each now opens with what exists instead (checked 2026-12-16): the sweeps' perf
  floors and the Performance page; the updater, data-folder updates, the offline web copy and the
  downloadable packs.

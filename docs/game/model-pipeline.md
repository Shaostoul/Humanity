# 3D Model Pipeline (GLB)

> Status as of v0.734 (2026-07-07): MACHINE models are WIRED — a machine def
> in `data/machines/home.ron` with `model: Some("models/x.glb")` renders the
> GLB instead of its primitive (primitive stays the fallback on any load
> error). A generated demo ships at `data/models/test_crate.glb` with a
> placeable "Model test crate" catalog entry — place one from the
> construction editor to see it. Vehicle-kit models (`kits.ron`) are the
> remaining wiring half.

## The format decision (operator, 2026-07-04)

- **GLB (binary glTF) is THE game format.** Never FBX.
- **STL stays for 3D printing** (the Prusa). GLB is not a print format; an
  export path from game models to STL can come later.
- `.gltf` (JSON + external buffers) also loads, but prefer single-file `.glb`
  so a model never ships with missing buffer files.

## Authoring rules (what the loader actually does)

These come from reading `load_gltf` — they are the engine's real behavior,
not aspiration:

1. **Units are meters.** Author at real size: a 4.85 m car must be 4.85 m in
   the file. Blender: work in meters, apply scale (Ctrl+A → Scale) before
   export. One exception (v0.1324): a MACHINE model is scaled uniformly on
   load so its height matches the `size` height in its `data/machines/*.ron`
   def (`parse_gltf_mesh_textured_fit_height` in `src/assets/mod.rs`), so
   there the def's `size` decides the drawn height, not the file.
2. **Y is up, -Z is forward** (glTF convention; Blender's exporter converts
   automatically when "+Y up" is checked, which is its default).
3. **Only the FIRST mesh is used.** Join your objects into one mesh before
   export (Blender: select all → Ctrl+J). A machine or furniture model may
   have several materials, each drawn with its own look (since 2026-12-22);
   each costs a draw, so keep them few. Plants, trees and decorations still
   read the first material alone.
4. **Indexed triangles are required.** Export as triangles (the Blender GLB
   exporter does this by default). A mesh without indices is rejected.
5. **Normals are optional** — missing normals get flat face normals
   generated. Smooth-shaded models should export their own normals.
6. **UVs are optional** — missing UVs get simple planar projection. Textured
   models should export real UVs (TEXCOORD_0).
7. **A machine model draws with its own metal, gloss and relief** (since
   2026-12-22; `parse_gltf_model` in `src/assets/model_pictures.rs`). Each
   material's base colour (at most 1024 px a side), metallic-roughness
   picture, occlusion, normal map and emissive picture (at most 512) are
   read, with the material's own factors and `KHR_materials_emissive_strength`
   multiplied in. Any of these switches it on: a metallic-roughness picture,
   a normal map, a glow, a metallic factor over 0, a roughness factor under
   0.8, or clear glass (alpha mode BLEND with a base colour alpha under 1).
   A matt material with a base colour alone, and one whose alpha mode is
   MASK, draws matt (roughness 0.85, not metallic) with its alpha as a
   cutout. Decorations, plants and trees use the base colour only. Every
   picture gets its smaller copies on loading. How metal gets something to
   reflect: `docs/design/blender-models.md`, section 3.
8. **Keep it light.** These render alongside a whole homestead: aim for
   game-prop budgets (a vehicle in the low tens of thousands of triangles,
   a machine well under that), not sculpt-resolution meshes.

## Where model files live

- **Contributors / dev repo:** `assets/models/<domain>/<name>.glb`
  (e.g. `assets/models/vehicles/NAME.glb`). `assets/` is the shared
  media tree; the repo is the source of truth.
- **Players / mods (once wired):** the loader resolves paths against the
  game's DATA directory, which is the hot-reloadable, player-moddable tree —
  so distributed model references will live under `data/models/…`. Portable
  installs keep `assets/` next to the exe; installed builds get models
  shipped into `data/`.
- **Sharing:** `.glb`/`.gltf` (plus `.blend`, `.stl`, `.obj`) attached in
  chat auto-publish to the server's public Shared Files library
  (`share=1` upload; see the Files page) — that's the community exchange
  path for models today.

## How a model attaches to a machine (SHIPPED v0.734)

Infinite-of-X — a data field, no code per model:

- `data/machines/home.ron`: give any machine def
  `model: Some("models/your_model.glb")`. The world object renders the GLB;
  the primitive `shape`/`size` stays as the fallback when the file is
  missing or malformed (a bad model never blanks the machine — check the
  log for the warning). `size` still drives the pick volume and label
  anchor, so keep it roughly matching the model's real bounds.
- Path resolution: the game DATA dir first (`data/models/…`, the
  distributed + moddable tree), then the dev repo root (`assets/models/…`
  works in a checkout).
- The shared-cache hazard documented earlier was dodged by design: machine
  models parse into a PER-INSTANCE mesh (no shared cache), so the editor's
  replace/reuse slot logic stays safe. Cost: duplicate GPU meshes for
  duplicate machines — fine at homestead scale; instancing is the later
  optimization.
- Demo: `data/models/test_crate.glb` (generated by
  `scripts/gen-test-glb.js` — also a reference for the GLB binary layout)
  + the "Model test crate" catalog entry, placeable from the editor.

Remaining half: `data/vehicles/kits.ron` gets the same optional `model`
field for deployed vehicle bodies (the Nova!). Same fallback contract.

## Checklist for adding a model (today)

1. Author in Blender at real-world meters, Y-up export defaults.
2. Join to one mesh, triangulate, apply transforms.
3. Export GLB → `assets/models/<domain>/<name>.glb`, snake_case name.
4. Commit it (Git handles binaries fine at these sizes) — or attach it in
   chat to publish it to the server's Shared Files for others.
5. When the `model:` field lands, reference the path from the RON row and
   the object renders it.

# Adding 3D Models

**Checked against the code 2026-12-11:** type 19 lives in `assets/shaders/pbr/90-fragment-main.wgsl`
(`pbr_simple.wgsl` is gone); `add_textured_material` is in `src/renderer/materials.rs`; machine models
load WITH their texture and are fitted to their def's height; `parse_gltf_mesh` and `load_gltf` have no
caller outside `src/assets/mod.rs` today; `decorations.ron` was emptied in v0.911 and now holds two
rows; the triangle counts come from the manifest; model-pipeline.md's texture rule was corrected on
2026-09-25, so the drift note is closed.

The real glTF pipeline: what the engine loader actually supports, how to
prepare a model so all of it renders, and where files go. Companion to
[docs/game/model-pipeline.md](../game/model-pipeline.md) (the GLB authoring
rules + the machine `model:` field); this doc covers the loader internals and
the photoscanned-plant pipeline added v0.904-v0.909.

## The loader, exactly (`src/assets/mod.rs`)

Four entry points on `AssetManager`, all native-gated:

- `parse_gltf_mesh(device, relative_path)` - geometry only, returns an
  uncached, caller-owned `Mesh` (uncached because a shared cache would let the
  construction editor's `replace_mesh` corrupt every copy, see the hazard note
  in model-pipeline.md). No caller outside `src/assets/mod.rs` today.
- `parse_gltf_mesh_with_texture(relative_path)` - CPU-only: geometry plus the
  base-color texture decoded to RGBA8, `Some((rgba, width, height))` when the
  first primitive's material has a `pbrMetallicRoughness.baseColorTexture`,
  `None` otherwise. The one most callers use: garden plants (`src/engine/plant_pass.rs`),
  near trees (`src/engine/near_tree_models.rs`).
- `parse_gltf_mesh_textured(device, relative_path)` - GPU convenience over the
  above: uploads the mesh, hands back `(Mesh, Option<texture>)` ready for
  `Renderer::add_textured_material`.
- `load_gltf(renderer, relative_path)` - the CACHED path: registers the mesh
  on the renderer and returns a mesh index, cached per path (re-read on every
  call with the reuse switch off). No caller outside `src/assets/mod.rs` today.

**Placed machines and furniture** use `parse_gltf_model(relative_path, pictures)` in
`src/assets/model_pictures.rs` (2026-12-22): the same shape and colour picture, and the
metallic-roughness, occlusion, normal and emissive pictures when the file has them. It reads the first
mesh with every one of its materials, and each is drawn by itself: an emission colour glows, and a
material the file marks as see-through is clear glass, drawn after the solid ones (2026-12-23).
`src/renderer/model_materials.rs` turns those into material type 30, which has metal, gloss and
relief; a file without a metallic-roughness picture draws as type 19, colour only
([blender-models.md](../design/blender-models.md)).

Two other readers exist for other jobs: rigged characters go through
`src/assets/skin.rs`, which reads every primitive drawn with a skin
([docs/design/character-animation.md](../design/character-animation.md)), and
the in-app model inspector has its own glTF and STL reader (`src/gui/model_view/load.rs`).
The limits below are the four entry points' limits; for a placed machine, 1 and 4 are what the
paragraph above says.

Hard limits every model must respect:

1. **Only the FIRST mesh's FIRST primitive is read**
   (`decode_first_primitive`). Everything else in the file is silently
   dropped. Multi-mesh or multi-primitive sources must be repacked first (next
   section).
2. **Indexed triangles required.** No indices = rejected with an error.
3. **Missing normals** get generated flat face normals; **missing UVs** get a
   planar projection. Export real ones for anything smooth or textured.
4. **One material.** A single base-color texture at most; normal/ARM maps are read only for
   machines and furniture (above), and `KHR_*` extensions are ignored.
5. **Textures decode to RGBA8 and downscale to max 1024x1024**
   (`decode_base_color_texture` + `downscale_rgba_if_needed`, Triangle filter,
   aspect preserved) to keep per-model VRAM sane. jpg and png sources work
   (whatever the `image` crate decodes); jpg decodes with alpha = 255.
6. **Units are meters, Y up.** The loader applies no scaling. A placed
   machine's model is then turned by its def's `model_yaw`, fitted to the
   def's `size` height and centred on its placement
   (`GltfCpuMesh::fit_for_machine`, `src/assets/mod.rs:156`; since v0.1324), so a
   machine model authored at the wrong scale still stands at its declared height.
   The axes, checked against the camera code on 2026-11-16 (right-handed, as glTF is):

   | Direction | Axis |
   |---|---|
   | Right / left | +X / -X |
   | Up / down | +Y / -Y |
   | Where the camera looks at rest (forward) | -Z |
   | Backward | +Z |

   A model's own front faces **+Z** (the glTF rule), and a placed machine faces its own +Z, turned by
   its rotation. Blender is Z-up: its glTF exporter converts when "+Y Up" is ticked (the default), so
   export with it on. The model inspector draws each empty's axes (X red, Y green, Z blue) and names
   up and front, so a wrongly turned model or empty shows at once. Y-up was kept on purpose
   (2026-11-16): it is glTF's convention and Godot's, and every position in the game's code and data
   uses Y for height.
7. **Path resolution** (`resolve_model_path`): the game DATA dir first
   (`data/models/...`, the distributed + moddable tree), then the data dir's
   PARENT (so `assets/models/...` works in a dev checkout).

Prefer single-file `.glb` for shipped models (never loses its buffers);
`.gltf` + external `.bin` + jpg textures is the working format for the
photoscan pipeline below.

## Repacking multi-mesh sources: `scripts/repack-plant-gltf.js`

Poly Haven photoscans (and most downloaded assets) are multi-node, multi-mesh,
multi-primitive scenes. Because of limit 1 above they render as one fragment
unless repacked. The repack script (node built-ins only, no npm install) has
two modes:

- **Merge mode** - `node scripts/repack-plant-gltf.js <folder|slug> ...` or
  `--all`: bakes every node's world transform into the vertices (positions
  via the 4x4, normals via inverse-transpose, winding flipped on mirrored
  transforms) and writes `<slug>_merged.gltf` + `.bin`, one mesh, one
  primitive, no materials. It re-parses its own output and hard-fails unless
  the triangle count matches the source sum.
- **Split mode** - `node scripts/repack-plant-gltf.js --split <folder|--all>`:
  source scenes often lay several plant VARIANTS side by side (5 grass clumps
  in a row). Split clusters mesh nodes by world X/Z (center-inside-bbox test,
  union-find), writes each variant as its own `<slug>_v1.gltf`, `_v2`, ...
  re-centered so its base sits at x=0, z=0 (y untouched, y=0 stays the ground
  plane), each carrying a minimal material that references the source
  `textures/` folder's base-color jpg by relative URI. Verified the same way
  (variant triangle sum must equal the source total).

Use the `_vN` variant files for scattering/spawning (they load through
`parse_gltf_mesh_with_texture` and bring their texture along); `_merged` keeps
the whole side-by-side scene for reference. Single-primitive means one
material per variant: multi-material variants carry the dominant-by-triangles
material (a sapling's ~500-tri trunk borrows the twig texture, acceptable
until a multi-primitive loader exists).

## Rendering textured models: material type 19

`Renderer::add_picture_material(&picture_levels(picture), sway)`
(`src/renderer/model_materials.rs`) uploads the RGBA8 picture with its smaller copies, a leaf
sheet's keeping their cover, and binds it as the draw's group-3 albedo texture. Material
type **19.0** is the textured-mesh path in the megashader's Surface entry
(`assets/shaders/pbr/90-fragment-main.wgsl`):
albedo texture times `base_color`, **alpha cutout at a < 0.35** (photoscan
leaf textures carry alpha; fragments below the cutoff `discard`), then the
normal sun-lit PBR path. See [adding-shaders.md](adding-shaders.md) for the
full material-type table.

## Scattering models in the world: `data/entities/decorations.ron`

Pure-visual decoration scatter (v0.909), no code per model. The operator moved photoscanned
greenery to planet surfaces in v0.911 (the file's header says why), so today the file holds two
rows of Quaternius crops (`carrot_4`, `tomato_4`) and stays as the placement system for future
ground structures. The row format:

```ron
(model: "grass_medium_02_v1", near: "grain_field_1", count: 8, spread: 5.0),
(model: "fir_sapling_v1", near: "grain_field_1", offset: (8.0, 0.0, 4.0), count: 1, spread: 1.0),
```

Each row scatters `count` copies of a variant near a machine instance from
`data/machines/home.ron`, within `spread` meters (+ optional `offset` and `scale`). Yaw
and scale jitter are deterministic, so layouts are stable across reloads. The file is
read when the world loads (`place_decorations`, `src/engine/world_load.rs`), and only for a
home whose start carries decorations.

## Triangle budgets

Measured guidance from the plant set's variant triangle counts in
`assets/models/plants/manifest.json`:

- **Scatter-safe: under ~3k triangles per instance.** The grass variants are
  714-2489 tris, ferns 784-2384. Scatter these freely.
- **Hero accents: up to ~200k.** The fir/pine saplings are 122k-157k tris,
  place them individually and rarely (each is a full extra draw's worth of
  geometry).
- Machines/props: game-prop budgets, a vehicle in the low tens of thousands,
  a machine well under that (model-pipeline.md rule 8).

## Folder layout and manifest

- Models live in `assets/models/<domain>/<name>/` (e.g.
  `assets/models/plants/fern_02/`): source `.gltf` + `.bin` + `textures/`
  folder, plus the generated `_merged` and `_vN` repacks next to them.
- `assets/models/plants/manifest.json` is the per-folder record: slug, source
  URL, license, file list, triangle counts, dimensions, and the generated
  `merged` + `variants` entries (the repack script updates those fields
  itself). New model families should copy this manifest pattern: it is how a
  future reader knows what a folder contains without opening Blender.
- Blender sources (`.blend`) may sit in `assets/models/` too; they are source
  of truth for hand-authored props.

## Licensing

Same rule as all imported media: **CC0 preferred** (Poly Haven is CC0), and
every imported model family gets an entry in `CREDITS.md` (repo root) with
source URL and license, plus the `license` field in its manifest.json. No
rips, no unlicensed "free" models.

## Checklist for adding a model

1. Get/author the model. Meters, Y-up, indexed triangles.
2. Put it in `assets/models/<domain>/<name>/`; write/extend the folder's
   `manifest.json`; add the credit line in `CREDITS.md`.
3. Multi-mesh source? Run the repack script (merge, or `--split` for variant
   sheets). Single-mesh single-primitive exports from Blender (join objects,
   Ctrl+J) can skip this.
4. Reference it from data (a `model:` field in `data/machines/home.ron`, or a
   scatter row in `data/entities/decorations.ron`).
5. Verify by booting the release exe and looking at it (screenshot protocol:
   boot it through a rig or `just launch-bg`, drop `debug/screenshot_request.json`,
   read the PNG; a game started any other way ignores dropped request files,
   BUG-524). Check
   `%APPDATA%/HumanityOS/logs/game.log` for loader warnings; a bad model falls
   back to the primitive shape rather than blanking the object.

## Doc drift, closed (2026-12-11)

This section once noted that `docs/game/model-pipeline.md` rule 7 called textures ignored. That
rule was corrected on 2026-09-25 ("Only the base-colour texture is used"), and the machine
`model:` path now loads through `parse_gltf_mesh_with_texture`, texture included
(`src/engine/home_meshes.rs`). Machine models draw with fixed roughness and metallic values
(model-pipeline.md rule 7).

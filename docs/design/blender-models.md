# Machine models made by scripts, in Blender

<!-- code: scripts/blender/build.js, scripts/blender/hos_model.py, scripts/blender/surfaces.json, scripts/blender/models/, src/assets/model_pictures.rs, src/renderer/model_materials.rs, src/engine/machine_models.rs, assets/shaders/pbr/86-shiny.wgsl -->
<!-- data: assets/models/machines/, data/machines/*.ron (`model:`) -->

Written 2026-12-22. The plan for replacing the plain boxes in a home with real 3D models: how they
are made, how the game draws them, what each may cost, and the order they are built in.

The operator, 2026-12-22, on working in Blender: "I'm actually interested in this, let's check it out.
Could drastically improve our available 3D models."

## 1. Where things stood

`data/machines/catalog.ron` had 116 rows, 73 of them with no model. Such a row draws as a box, a
cylinder or a body made in code, so a washing machine was a pale grey box. The other rows use Kenney's
furniture (CC0) or NVIDIA's SimReady props ([simready-props.md](simready-props.md)).

And a model lost most of itself on the way in: the game read its colour picture only. Metal, gloss and
relief were dropped, so every machine drew as matt plastic whatever its file said.

## 2. How a model is made

One small Python file per model (`scripts/blender/models/<name>.py`) says what the thing is made of,
in metres: "a box of enamel this big here, a chrome ring there". Everything shared is in
`scripts/blender/hos_model.py`: the shapes, joining them into one mesh, unwrapping it, baking the
pictures, writing the `.glb`. The surfaces (enamel, chrome, rubber, glass) are rows of
`scripts/blender/surfaces.json`, so one change to "chrome" reaches every model that wears it.

```
just blender-models                    # list the models, and which are out of date
just blender-models washer --preview   # build one, and draw a quick picture of it
just blender-models --stale            # build every model whose script or surfaces changed
```

It runs the person's own Blender in the background: no window, no add-on, nothing sent anywhere
(`--background --offline-mode`, its settings pointed at a scratch folder). The washing machine takes
about 15 seconds. Without Blender the command says so. **Players never need Blender:** the `.glb`
files are committed, CC0 like the rest of our own media (`assets/models/machines/SOURCE.md`).

`scripts/tests/blender-models.test.js` runs without Blender and refuses a script or a surface changed
without a rebuild, a model over its budget, and a row whose size is not the script's.

**After a change to a home's rows** (`data/machines/home*.ron`), two files made from them are made again, or
the full test run refuses them: `node scripts/gen-game-example.js` (the website's example of the game), and
`HUMANITY_WRITE_SHIP_PLAN=1 node scripts/lib-tests.js the_web_ship_plan` (the ship map's finds; it compiles, so
on a busy computer let GitHub run it). `scripts/tests/home-chairs.test.js` refuses a chair with its back to its table.

**No maker's name, mark or design.** Proportions come from the common sizes of the real thing.

### Why this way and not an AI inside Blender

| Way | Needs | Verdict |
|---|---|---|
| Scripts run by Blender in the background | Only Blender, which he has | **Chosen.** Nothing opens on his one screen, nothing leaves the computer, and the script is a source anyone can read, change and rebuild |
| Blender Lab's own MCP server | An add-on and an open Blender window | An option for modelling by hand |
| MCP for Blender (GPL-3.0) | An add-on, a local server, `uv` and an open window. It sends a small anonymous usage record unless switched off, and its AI model makers are paid services | An option for modelling by hand |

The comparison as it was made: [2026-12-22, "MCP for Blender"](../reference/research/2026-12-22-ai-game-skills/README.md).

What a script is good at is made things: boxes, bars, rings, glass, sheet metal. Soft shapes (a person,
an animal, a rumpled quilt) are left to other sources, and an existing CC0 or SimReady model is used
wherever one truly fits.

## 3. How the game draws a model's own surface

glTF, the file format, carries up to four pictures for each material: the colour; "ORM", three grey
pictures in one (how **o**pen each spot is to the light, how **r**ough, how **m**etal); a relief; and what
it gives off by itself. A material that says how metal or glossy it is, by a picture or by its numbers, or
that has a relief, a glow or clear glass, draws as **material type 30** (`fs_surface`,
[materials-and-pipelines.md](materials-and-pipelines.md)). A matt one with a colour only (the Kenney
palettes, every plant) draws as type 19, whose clear parts are cut away.

- **Loading** (`src/assets/model_pictures.rs`): the first mesh whole, one run of triangles for each of its
  materials, and each material's pictures with the file's own numbers multiplied in.
  `src/engine/machine_models.rs` reads a home's model files several at a time.
- **On the graphics card** (`src/renderer/model_materials.rs`): the colour with the openness in its
  alpha; and one more picture holding the relief's two directions, the roughness and the metal, in the
  slot only a ring floor used before (group 3, binding 11), with the glow as a second layer of it when the
  file has one.
- **Every picture has all its smaller copies**, a plant's and a tree's too, so nothing sparkles across a
  room or a garden. Where a relief is averaged away in a smaller copy, that copy is made rougher by as
  much (Toksvig 2005). A leaf sheet's copies keep its cover: each one's clear parts are scaled until as
  much of it is leaf as of the sheet itself, or a tree would thin to nothing as you walk away. The Kenney
  palettes need no copies: every triangle of such a model reads one point of its palette.
- **Several materials.** Each draws by itself, sharing the machine's place, label and pick volume
  (`HomeDraw::machine_parts`). Clear glass goes with the see-through things, and hides more of what is
  behind it the flatter it is seen.
- **What metal reflects** (`86-shiny.wgsl`). Metal has no colour of its own to light: its whole look is
  what it reflects, and the game gave an indoor surface nothing to reflect. A type 30 surface now gets:
  - **the room it stands in.** The bounced light pass already worked out the light on 8 x 8 spots of each
    of a room's six faces, to find the room's average. It now keeps them
    ([room-gi.md](room-gi.md), "What a shiny thing sees"), and a reflected ray looks up the spot it hits;
  - **the lamp as the square it is.** A ceiling panel lit a room as a single point, so a mirror showed a
    pinprick. `panel_m` in `data/lighting/light_types.ron` says how wide a panel is, and it is reflected so;
  - **the open deck of the world ship**, where there is no room round it.

**What it shows of the room:** since rungs 3a and 3b of the [renderer roadmap](renderer-roadmap.md)
(2026-12-22) every opaque surface reflects, walls and floors too, and a room is reflected with its
furniture, from a picture taken again and again from its middle. **What it cannot show yet:** you, and
anyone else. That is rung 3c (reflections of what is on the screen).

**The simplified mode** is Settings > Graphics > Furniture detail: Simple halves each side of a model's
pictures, Boxes draws the plain boxes and none of this.

## 4. What a model may cost

The size classes of [simready-props.md](simready-props.md), section 9, hold here too:

| Largest side | Triangles | Colour / surface picture | Video memory |
|---|---|---|---|
| Under 0.4 m | 3,000 | 512 / 256 | 2 MB |
| 0.4 to 1.2 m | 10,000 | 1024 / 512 | 7 MB, 8 with a glow |
| Over 1.2 m | 25,000 | 1024 / 512 | 7 MB, 8 with a glow |

**Measured in the home, 2026-12-22** (RTX 4070, 2560 x 1387, one run of the game with each switch turned in
turn, `HUMANITY_FRAME_COSTS=1`; other builds were running, so read them to about half a millisecond):

| Where the eye stands | Scene pass, boxes | Models, reflecting nothing | Models as they are |
|---|---|---|---|
| The wet room, washing machine in the middle | 14.7 ms | 15.8 ms | 16.2 ms |
| The same, close to the door ring | 14.5 ms | 16.5 ms | 16.3 to 16.7 ms |
| Kneeling before it, the ring filling much of the picture | 12.7 ms | 14.9 ms | 17.0 to 17.1 ms |
| The kitchen | 17.5 ms | 18.3 ms | 18.9 to 19.3 ms |

So what metal and gloss reflect costs about half a millisecond in an ordinary view, and 2 ms where shiny
things fill the picture. The rest of the difference is every model in the home, not this one.

- **The washing machine alone** takes 7.0 MB of video memory: 5.3 for its colour, 1.3 for its surface
  picture (each with its smaller copies) and 0.4 for its shape. Boxes takes none of it, Simple about 2.
- **All the home's models** take 40 MB of pictures and 273 MB of shapes. The shapes are the older props'
  and were there before; rung 5 is what brings them down.

## 5. The rungs

1. **One finished model: the washing machine.** Built 2026-12-22: `scripts/blender/models/washer.py`, 9,948
   triangles, in the wet room where a pale box stood (vantage `home-washer-close`). Its chrome ring bends
   the room round it and its glass shows the ceiling panels. Every other model whose file says how rough
   and how metal it is draws that way too: the steel bench in the plot under the home was grey card before.
2. **What a person meets first.** Built 2026-12-23, thirty-two more things drawn as themselves. In the
   standing home (`data/machines/home_cell.ron`) and the plot under it:
   - **the wet room**: the shower and the water heater, made here; the toilet and the basin, which had
     SimReady models all along. That file gives each machine its own water figures, an override replaces
     the whole row, and its rows named no model (`resolve_catalog` in
     `crates/humanity-ship/src/machines.rs`), so they drew as boxes. `home_solo.ron` had the same gap;
   - **the kitchen and the command room**: the sink in its cupboard, the home's server;
   - **the plot under the home**: the workbench, the refinery, the recycler, the rolling mill, the metal,
     plastic and ceramic printers, the battery bank, the carbon dioxide scrubber, the water tank, the purifier;
   - **round the whole home**: the composter, the respawner in the garden, the air handler under the ceiling,
     the ship's power and water at the trunk, the refuge's canisters, oxygen bottle, pressure valve and benches, and
     the box that waters the beds.

   And for other homes and the build menu: the single bed (the parts of the twin bed in the operator's own
   `assets/models/furniture.blend`), the stove, the oven, the sewing machine and the wood stove.
3. **The rest of the 73**, which stand only in other homes and the build menu, skipping what is not a thing
   with a shape (soil beds, fields). First, built 2026-12-23, the furniture of the living room, where Kenney's
   plain set stood: the double bed, the nightstand, the wardrobe, the desk, the chair, the low table, the
   pantry cupboard and the fridge with its freezer; and for other homes the couch, the bookshelf, the low shelf
   and the dining table. Kenney's fronts face -Z, so those rows have a
   `model_yaw` of 180 and no home had to turn its furniture; the bed, the chair and the couch are built facing the way
   Kenney's did, because the places a person sits and lies (`data/characters/interactions.ron`) are written
   in the model's own frame. The rug and the mirrors are left as they were (a mirror's glass is live).
   Built with them in mind, seven for the squares and the greens (2026-12-25, home-grid.md 13.7): a bench, a café table, its
   parasol, a café chair, a picnic table, a box of books and a market stall.
4. **Smaller pictures on the card.** Block compression (BC7) would take a model from 7 MB to under 2, and
   let the surface picture keep all its detail. Our own encoder (`scripts/lib/bc7.js`) and reader
   (`src/renderer/bc7.rs`) are there since the characters' pictures, so the files are encoded when they are built.
5. **A simpler shape far away**, and one draw for many of the same thing, as simready-props.md rung 4 has it.

A row with a special body of its own (`machine_body_mesh` in `src/engine/home_meshes.rs`) is looked at
first: some of those are better than a model.

**The shapes a script has** (`hos_model.py`): `box`, `cyl`, `ring`, `dome`; `pipe` (a tube along
points, its corners bent), `turned` (an outline spun round an axis, for a tank or a knob), `cushion` (a
stuffed thing), `sheet` (cloth or a thin board, from rows of points), `cut` (a hole through a part, for a window or a
drain) and `lean` (turns a part about a line, for a slanted leg). The front is the side facing
-Y, which a placement's `rotation` turns: 0 faces +z in the room, 90 +x, 180 -z, 270 -x. **A borrowed
model may face another way** (the SimReady toilet and basin face the other way about, the tap's spout points
to +x): look at it in the game before trusting its row, and where it lies across its box give the row a
`model_yaw`. **A model is fitted to its row by height**, so a tap
standing over a worktop belongs in the row's height.

**Where a pipe goes in** is the row's `anchor` on that port, in metres from the machine's foot (Blender's
(x, y, z) is the row's (x, z, -y)), and the model has a collar there. The bead pipe under the home ends on
it (`conduit_runs` in `src/engine/home_meshes.rs`); a port with no anchor takes the pipe by the middle of
the machine, which on a plain box nobody could see and on a printer went through the vase it was printing.

**Wood has a grain** (`grain` in `scripts/blender/surfaces.json`): each part of an oak thing is a board of
its own, the year's rings running along its longest side, a little paler or darker than the last.

`glow` on a surface makes it give off light and `clear` makes it glass you see through. The
washing machine's window stays solid all the same, its drum painted on it (`Model.rings` in
`hos_model.py`): smoked glass a person looks down at shows next to nothing of what is behind.
`apart` gives a surface a material of its own in the .glb, plain and solid, for a picture somebody else puts there
(2027-01-01): a notice board's cork is two faces made with `Model.face`, each with a whole picture's room on it, upright.

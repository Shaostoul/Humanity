# Graphics settings: every one says what it changes and what it costs

The operator, 2026-11-10: "I want to make sure when people change graphics settings they know what
they're actually changing." CLAUDE.md made it a standing rule the same day ("Every graphics setting
says what it actually changes"): each choice states in words what you will see differently and
what it costs (video memory, frame time, download size) on this computer; a bare "Low / Medium /
High" with no explanation is a defect; quality levels are data, and a level whose source art does
not exist yet is left out or says so, never upscaled and labelled as more.

This document is where the rule lives for every future setting: how the page meets it, the checklist
a new setting passes, and the audit of 2026-11-10 that brought every control on Settings > Graphics
up to it.

## How the page meets it

- **One row per control** in `data/gui/graphics_settings.ron` (compiled in): the control's name and
  hint by key (`graphics.<id>`, `graphics.<id>_hint` in `data/i18n/en.json`, or the section's own
  keys) and how its cost is known:
  - `Gpu([ids])`: it turns these passes on or off, or scales them. **Measured live**: the graphics
    card's time each frame from its own timers (`humanity_core::frame_costs`, the Performance page's
    numbers).
  - `Shares([ids])`: it changes work inside passes that do other work too (the world surface pass
    draws ground, planets, sky and water together). **Measured live**: the passes' whole time, and
    the line says this setting is one part of it.
  - `Cpu([ids])`, `Memory([ids])`: processor stages, video memory allocations. **Measured live.**
  - `Frame`: it caps or paces frames. **Measured live**: the frame time and rate.
  - `Computed`: its own lines work the cost out from the choice and show it with it (the bounced
    light levels' memory, the tree models' triangles, the grass tufts, the glow picture's memory,
    the garment texture pools, the star catalogues' memory).
  - `Download`: its sizes are on its buttons, read from the release record; nothing downloads until
    one is pressed.
  - `Free(key)`: nothing measurable, and the words say why (a number the shading already uses, how
    the window sits on the screen).
- **Under each control, `graphics_hint`** (`src/gui/pages/settings/graphics.rs`) draws the hint with
  its glossary marks and the cost line: "Cost on this computer: 1.25 ms of the graphics card's time
  each frame now, in the sun's shadow pass (measured)." It says when it cannot know: before the
  world has drawn a frame ("measured while you are in the world"), a pass this card cannot time (an
  adapter without timestamp queries, rather than a "0.00 ms" that reads as free), a pass not running
  now ("takes no time"). The person's hint mode applies (inline, behind a (?), or off).
- **The ratchet**: `every_graphics_control_states_its_cost` (`settings/graphics_tests.rs`) fails when
  a control on the page has no `graphics_hint` after it, a row is drawn by nothing, a row names no
  cost, a measured id is one the engine never records (it would read 0 and look free), or a row's
  words are missing; `the_cost_line_says_how_it_knows` holds the line's honesty.

### Checklist for a new graphics setting

1. Its name and hint by key (`node scripts/i18n-add.js`): the hint says what you will SEE
   differently, in plain words, jargon marked for the glossary.
2. A row in `data/gui/graphics_settings.ron` saying how its cost is known. Prefer a measurement: if
   the work it drives has no timer, add one (`frame_costs::stage`, a pass timer) rather than
   writing `Shares` of a large pass. A level list (a choice of sizes) is data, with each level's
   memory or download worked out and shown beside it.
3. `graphics_hint(ui, theme, hint, "<id>")` straight after the control.
4. A choice that needs hardware the card may not have says so in words (the hardware-notice rule):
   what it needs, what the card has, what works instead.
5. `just test-lib graphics_tests` green.

## The audit (2026-11-10)

Before: the page's words were written into the code (140 of `settings.rs`'s 420 literal words), most
hints said what you see but costs were words without figures ("more GPU", "small GPU cost", "a little
more FPS"), several said nothing of cost, two controls had no description at all, and one size was
wrong. "Sees" is whether the control said what you will see differently; "Cost" whether it said what
it costs; "Now" is how its cost is known since this audit.

| Control | Sees | Cost (before) | Now |
|---|---|---|---|
| Window mode | yes | none | Free: only how the window sits |
| Presets | names and hover notes (the presets file's own words) | Extreme "4x the reference cost" only | Free: what the controls it sets cost, each under its control. Since 2026-12-23 one of them stays chosen: "Everything at its best" below |
| VSync | yes | "frame rate capped" | Frame, measured |
| Foreground frame-rate cap (switch and slider) | yes | "saves power and heat" | Frame, measured |
| Background frame-rate cap (switch and slider) | yes | "frees your GPU and CPU" | Free, with why |
| Field of view | yes | none | Shares: scene and world surface passes, measured |
| Render distance | yes | vague ("more GPU work") | Shares: scene pass, measured |
| Prepare the 3D world (2026-11-20, new) | yes: on Play (default), in the background, at start | n/a | Computed: each choice's cost beside it; the one this start used shows this start's own times (pages ready, world ready) |
| Procedural surfaces | yes | vague ("small GPU cost") | Shares: world surface pass, measured |
| Planet sharpening threshold (was "LOD pixel threshold") | yes, jargon | vague | Shares, measured; "LOD" marked for the glossary |
| Most planet detail levels | partly | vague ("big meshes") | Shares and Memory (meshes), measured |
| Ground detail around you (was "Chunked surface detail") | yes | none | Shares and Memory (ground pieces), measured |
| Smooth detail transitions | yes | vague ("almost nothing") | Shares, measured |
| Terrain sharpness | yes | vague | Shares and Memory, measured |
| Ground pieces kept at once (was "Terrain patch budget") | yes | vague ("more memory + GPU") | Memory and Shares, measured |
| Fine ground detail distance | yes | vague | Shares, measured |
| Terrain stream speed | yes | "a few ms per frame" | Cpu (building and sending ground pieces), measured |
| Trees: 3D models within | yes | triangles a model, quadratic growth | Shares and Cpu (choosing the trees), measured |
| Trees: 3D models drawn at once | yes | worked-out triangles | Computed (unchanged) and Shares, measured |
| Trees: silhouettes out to | yes, and the effective reach measured | vague ("fill rate") | Shares, measured |
| Trees: forest density | yes | "0 is the cheapest" | Shares, measured |
| Grass: draw distance | yes | worked-out tufts and gathering cost | Computed (unchanged), Cpu and Memory, measured |
| Grass: tuft cap (was "instance cap") | yes | vague ("straight-line") | Memory and Cpu, measured |
| Grass: ground cover | yes | **wrong**: "about how the world LOOKS, not how fast it runs" (more tufts are drawn and kept) | Shares and Memory, measured; the claim removed |
| Grass: blade detail | yes | "for frames" | Shares, measured |
| Water: wave detail | yes | "open ocean costs the same" | Shares (water pass), measured |
| Sun shadows | yes | vague ("a little more FPS") | Gpu (shadow pass), measured; since 2026-11-10 also the near sun view's pass |
| Room light shadows (new 2026-11-10, docs/design/local-light-shadows.md) | yes: what casts, which lamps, Off loses the near sun shadows too | (new) | Levels as data (data/gui/shadow_levels.json: Off, Simplified, Full), each level's lamps, face size, near-sun texel and memory computed beside it; Gpu (the two atlas passes), Cpu (choosing and drawing the casters) and Memory (the atlas), measured; the card's memory against the level, warned past an eighth; how many lamps cast shadows this frame. Since rung 1b (2026-11-12, local-light-shadows.md section 10) also Shares (the scene pass, where the lookups run): Off compiles the lookups out of the shading, so it costs the scene pass nothing, and the line says so in words ("Off costs nothing in the scene pass"), or, for the second or two the shading takes to rebuild after a change, that it still carries the lookups |
| Many lights at once | yes | vague ("slightly cheaper") | Cpu (light tiles) and Shares, measured |
| Bounced light detail | yes | memory per level, worked out | Computed (unchanged) and Gpu (bounced light pass), measured |
| Shadow strength | yes | none | Free: a number the shading uses |
| Aerial haze strength | yes | "almost free" | Free: a number the shading uses |
| Light shafts (was "God ray intensity") | partly | none | Gpu (light shafts pass), measured; "god rays" marked for the glossary |
| Glow round bright lights (new 2026-12-23, renderer/bloom.rs) | yes, each level | (new) | Gpu (the glow's passes) and Memory (its pictures), measured |
| Sun glare: camera opening | yes | "costs nothing" | Free |
| Brightness; Eyes adapt gradually (new 2026-12-22, renderer/exposure.rs) | yes | (new) | Gpu (the exposure meter), measured |
| Eyes get used to a light's colour (new 2026-12-23, renderer/eye_white.rs) | yes | (new) | Free: nine numbers in a pass that runs anyway |
| Colours fade in the dark (new 2026-12-23, renderer/eye_night.rs) | yes | (new) | Free: a few sums in the same pass |
| Ambient occlusion | yes | none | Gpu (contact shading pass), measured; marked |
| Scattering atmosphere | yes | none | Shares (world surface, sky table), measured |
| Cloud layer | yes | vague ("very old GPUs") | Gpu (cloud passes), measured |
| Lightning in storms (new 2026-12-23, engine/lightning.rs) | yes, with the flash limit and Reduce motion | (new) | Gpu (one pass, while there is a flash), measured |
| Live weather | yes | "needs internet once" | Free, with the download: about 0.4 MB once a day (measured 2026-12-26), capped at 16 MB |
| Cloud quality | yes, each level | none per level | Gpu (cloud passes), measured at the chosen level |
| Surface detail | yes | vague ("very old GPUs") | Shares (world surface, water), measured |
| Underwater clarity | yes | none | Free |
| Orbit rings | **no description** | none | Gpu (sky lines pass), measured; description added |
| Constellation figures | **no description** | none | Gpu (sky lines pass), measured; description added |
| Milky Way glow (switch and brightness) | yes | none | Shares (star pass), measured; its picture's memory computed (128 MB, or 512 MB at Ultra) |
| Glow picture (Standard, Ultra download) | yes | "99 MB", "about 512 MB of GPU memory" | Computed and Download (the size read from the release record: 103,902,016 bytes) |
| Star halos | yes | none | Shares (star pass), measured |
| Star catalogue to load | yes | none | Shares (star pass), measured; memory computed |
| Star catalogue downloads | yes | **wrong**: Ultra "~350 MB" for a 241 MB file | Download, sizes from the release record (37,412,217 and 252,662,356 bytes); memory computed (12 bytes a star: about 29 and 286 MB) |
| Real waves (2026-12-23, in place of "Ocean wave spectrum") | yes | none | Gpu and Memory, measured; shares (water pass) |
| Effects (2026-12-22, in place of "Rain and snow on the graphics card") | yes, each level | none | Gpu, Memory, measured |
| Townspeople (2026-12-24, [crowd-simulation.md](crowd-simulation.md), "One town's day") | yes, each level: how many people at which hour, and that Busy is three times life | none | Cpu (where everybody is and how they stand) and Shares (scene pass), measured; levels as data (`data/crowd/town_day.ron`) |
| How far ship detail is drawn (2026-12-24, [ship-generator.md](ship-generator.md) section 11) | yes: how many metres off homes with windows, plainer homes and trees are still built in 3D | none | Shares (scene pass, see-through pass), measured; the distances computed |
| The ship's roof by day (2026-12-25, [ship-generator.md](ship-generator.md) section 9) | yes, each choice | none | Shares (scene pass), measured |
| Look (2026-12-22) | yes, each look | none | Gpu, measured; nothing with none chosen |
| Outline what you can use (2026-12-22) | yes | none | Gpu, measured |
| Far tree sheet | yes | none | Shares, measured |
| Furniture detail | yes | memory per level, measured in the home | Computed (unchanged); its description through `graphics_hint` |
| Furniture models | yes | download size | Download (unchanged) |
| Garment textures | Full and Low memory, each with its memory | memory per level | Levels as data (512, 1K, 2K; 4K not offered), memory per level, the download, the card notices: section "Garment textures" below |
| Machine label distances (three sliders) | yes, but the description sat above the sliders | none | Shares (labels pass), measured; description under them |
| Show roof, Show hull | yes | none | Shares (scene pass), measured |

Elsewhere: the Dev page's graphics controls are developer tools and exempt (the brief); the
Theme page shapes the interface, not the 3D world. Every control on Settings > Graphics
now takes its words from `data/i18n/en.json` (`settings.rs` 420 to 280 literal words; the new
`settings/graphics.rs` none), and five more controls have their description straight after them.

### What the lines read on the operator's RTX 4070

The engine's own numbers at the crowd vantage (`anim-crowd-near`, the Commons' mess hall indoors,
fifty people, rig default graphics, 2560x1387, 2026-11-10; `HUMANITY_FRAME_COSTS=1`), which is what
the cost lines show there: the scene pass 7.57 ms of the graphics card's time each frame, the cloud
passes 1.43 (Cloud quality, Cloud layer), the see-through pass 0.65, the bounced light pass 0.36
(Bounced light detail), the star and Milky Way pass 0.088, the world surface pass 0.059 (indoors:
outdoors it is most of the frame), the contact shading pass 0.044 (Ambient occlusion), the sun's
shadow pass 0.016 (indoors, the sun mostly off-screen); 13.46 ms of GPU stages in all. Video memory
for textures, all of them: 325.3 MB with the garments at 1K, 517.3 MB at 2K. Each figure is a reading of
that place and those settings: the line on the page is the reading where the person stands.

### What a measured cost can and cannot say

- It is measured at the **current** choice on this computer: to compare Low and High cloud quality,
  pick each and read the line (it settles within a second; the numbers are smoothed so they do not
  strobe).
- A `Shares` cost is the whole pass: the line says so. Splitting the world surface pass (ground,
  planets, sky and water share one megashader pass) is what would make those exact: the Performance
  page's registry notes the same limit.
- On a card without GPU timers the passes with a processor-side twin read that twin and the rest say
  they cannot be timed.

## Anti-aliasing and Sharpening (2026-11-13)

Settings > Graphics > Image (renderer roadmap rung 1a, `src/renderer/taa.rs`). Anti-aliasing is a
choice of modes from `taa::MODES` (Off, Edges only, Temporal), each with its own
line saying what you will see (`graphics.anti_aliasing_says.<id>`); under Temporal the page works out
the history's video memory at this window's size (two frames of 8 bytes a pixel: 54 MiB at 2560 x
1387) against the card's own and warns past an eighth, and Sharpening (0 to 1) appears. Cost rows:
`anti_aliasing` is `Gpu(["gpu.taa", "gpu.edges_only"])` (whichever is chosen; the resolve and the sharpen, measured 0.25 to 0.28 ms on the
RTX 4070 at 2560 x 1387), `Shares(["gpu.scene", "gpu.celestial"])` (the motion every opaque pass
writes) and `Memory(["vram.taa_history", "vram.edges_only"])`; `sharpening` is `Gpu(["gpu.taa"])`. `render_scale` ([render-scale.md](render-scale.md)) is `Gpu(["gpu.taa"])`, `Shares` of the scene
and celestial passes, whose pixels it leaves out, and `Memory(["vram.render_scale"])`. `hdr_display` ([hdr-display.md](hdr-display.md)) is `Gpu(["gpu.hdr_display"])` and
`Memory(["vram.hdr_display"])`, both nothing unless Windows says the display is in HDR. The page also says
plainly why DLSS, XeSS and FSR 4 are not offered: the project's own open-source rule, not a law, a
patent or a platform holder's rule.

## Everything at its best, and new packs by themselves (2026-12-23)

The operator, 2026-12-23: "Just assume I want max graphics. I want everything on my PC. If we add new
instrument set for the procedural music, I want. If we add higher res textures, I want them. Whatever we
can to do maximize visual fidelity."

**What was missing.** Ultra and Extreme are lists of fixed values, copied into the settings once, when
the button is pressed. They left out the clothes, the mirrors, the furniture, the glow picture and more,
and a higher level added later reached nobody who had chosen them.

### The choice: kept as a choice, never as numbers

Checked against the code 2027-01-01: the choice is the picture **Beautiful** at the top of Graphics, beside Smooth, Balanced
(what the app comes with) and My own, which lights up by itself when one setting is changed and brings a person's own mix
back (`settings/choice.rs`, `graphics_own` in config.json). Ultra and Extreme, which measure, stand under "For building and
testing". A preset with a `picture` in the file is one of the pictures; the others are listed there.

It began as a third button in the same row, **Everything at its best**. config.json keeps `graphics_best: true` and
the rows the person holds back (`graphics_held`); what "best" means is worked out again at every start
(`src/gui/graphics_presets.rs`), so a level added by an update is taken at the next start.

- **What it covers** is the preset `best` in `data/gui/graphics_presets.json` (`"kept": true`), in the
  same shape as the others. `"highest"` in place of a value means the highest level of that setting's own
  list, by what a level does and not by its place in the file: the most probes (bounced light), the
  biggest shadow picture, the sharpest reflection, the most particles, the full furniture textures, the
  largest clothes textures a published pack or the app itself holds. A number or a switch there is read
  from the file at each start too, so a better value reaches everybody who made the choice.
- **It lies over the person's own settings and never replaces them.** Turned off, or another preset
  pressed, each setting is what it was before. A run with the simplest settings, and a rig's, does not lay
  it over, and what somebody changes in such a run is held back from then on.
- **Holding one back needs no new control**: a row changed while the choice is on stays as it was set and
  is listed under the button as held back, with one press to give it back to the best. The choice stays on.
  A setting that belongs to another (`"with"`: the clouds' picture size to the clouds' quality) goes with it.
- **Realistic, not exaggerated.** Haze, light shafts, contact shading and grass stay at their true
  strength; Extreme is the one that goes past it.
- **Left to the person, since more is not better there**: the window, the frame caps, the field of view,
  sharpening, the sun's camera opening, underwater clarity, the lines in the sky, the looks and outlines,
  the experimental sheet of far trees, and **any depth of field or motion blur: they stay off until
  somebody turns them on, whatever preset is chosen**.

**What this computer can hold.** A level that alone would take more than a quarter of the graphics card's
own memory (`most_share`) is passed over for the next one down, and the page says which and why. Under the
button the page says what the choice needs (the video memory that can be worked out, added up), what this
computer has, and how long a frame takes now; past half the card's memory it names the setting that would
give the most back, and that Ultra asks less of everything. A computer whose card shares the main memory
is told so, since nothing can be measured against it.

### The switch: Download new packs as they come

Beside it, off for everybody until they turn it on. It says how much is missing now, pack by pack, before
it is turned on. On, the app fetches what its own lists hold and this computer does not
(`src/gui/new_packs.rs`, `data/gui/new_packs.ron`): clothes textures, furniture models, instruments, the star
catalogue and the glow picture, the maps.

- **One at a time, the smallest first**, each checked against the SHA-256 its list names before it is used,
  and continued where it stopped after a break.
- **Never on a connection that is paid by the amount.** Windows says so, for a phone's hotspot or a
  connection the person marked as metered. Linux and Mac cannot be asked, and the page says so there. One
  that is under way is stopped when the connection becomes such a one (asked every `watch_every_s`) or the
  switch is turned off, what arrived is kept, and it goes on from there later.
- **Never the same megabytes over and over.** One that breaks off goes on from where it was, after a longer
  wait each time and not past `most_tries` in one run; one that arrived as something else than was published,
  or that the disk did not take, waits for the next start.
- **Room is left on the disk** (`keep_free_gb`); a pack that would go below it waits, and the page says so.
- **What a person removes stays removed**, until they download it again themselves.
- **Never an AI model** (AI is optional: each is a download a person chooses), and never a program.
- **On a phone** only the maps have such a setting, their own (Settings > Data), since the phone app does
  not draw the 3D world.

For somebody who wants the packs once and not the switch, two buttons stand under the list while it is off:
all of it, or only what the 3D world draws (clothes, furniture, the stars, the Milky Way), each with its size.
A press is the person's own yes, so it is not held back by a connection paid by the amount. With Everything at
its best chosen, the page says that the next lower level is drawn until these are here.

What comes by itself changes no other choice: the clothes stay at the level that was picked, the sky at its
picture. Everything at its best uses each as soon as it is here. A test run never has the switch on, whatever
the player's own settings say (`scripts/lib/rig-gameplay.js`).

### What it costs

Nothing by itself: the frame costs what its settings cost, each measured under its own control. The clouds
drawn at the window's full size are the dearest of them, about four times Ultra's; a person who holds the
clouds back gives up the least for the most frame time. To be measured in the game on the operator's card:
the frame at Ultra, at this choice, and at this choice with the clouds held at High.

### Rungs

1. The two sky downloads use the app's own checked and continued download, with their SHA-256. Built
   2026-12-23 (`src/engine/sky_downloads.rs`).
2. The choice, its held rows and what this computer can hold. Built 2026-12-23.
3. The switch and what is still missing. Built 2026-12-23.
4. The figures from the game, and the choice on the operator's own PC (the orchestrator sets it).

## Garment textures

Section 16 of `docs/design/character-animation.md` holds the levels' build. In short: the converter
measures each garment's source maps; a garment is drawn at most at its colour map's size; a level is
offered only where some garment's art reaches it (512, 1K and 2K today: 24 garments were made at
2048, 6 shoes at 1024, the 16 brows and lashes at 512, and no colour map is 4096, though seven
outfits have 4096 normal maps); 512 and 1K ship; 2K is an optional pack built by the converter,
downloaded only when picked, resumable, checked against the compiled-in SHA-256, removable; each
level shows its video memory on this card and its download before anything downloads, and a level
whose pools would pass an eighth of the card's own memory says so in words. Measured at the crowd on
the RTX 4070: 90.7 MB of pools at 1K, 282.7 MB at 2K (256 MB to download), each 2K texture into its
slot in about 0.9 ms, the GPU's work unchanged.

## Gameplay settings follow the same rule (2026-11-11)

The operator, 2026-11-11: "I feel like we need to provide more than two options for our gameplay
settings. Including just turning settings off completely. Like body heat, illness, etc." The rule
above (say what a choice changes before it is chosen; levels are data) applies to Settings >
Gameplay as it does to graphics. A gameplay level costs no frame time worth a line (each is a
branch in a system that runs anyway), so its words say what changes in play instead.

- **One row per setting** in `data/gameplay/levels.json` (compiled in as the fallback): its name,
  an optional longer note, its default (the softened level, CLAUDE.md's dual-modes rule) and its
  levels, gentlest first. Each level has a name and a sentence saying what it changes, both by key
  in `data/i18n/en.json`. Settings shows the sentence of the chosen level under the row and every
  level's sentence as its radio's hint (`src/gui/pages/settings_gameplay.rs`).
- **Off wherever a system can be off**, and then at least two more levels (the file refuses Off
  and only one other). A system that cannot be off (walking, the bodies' animation) has no Off,
  and its levels say why they differ.
- **Off means off, held by a test per system**: body heat (the neutral core always, no harm), illness and
  injury (none happens, any present heals at once), farm animals (they need nothing), carrying
  weight (no limit), death (the player cannot die), the mining drone (free trips), hostile
  wildlife (no predators). Each test was seen red first (docs/FEATURES.md lists them).
- **Every level is understood by its system**: `gameplay_levels::understood` asks each system's
  `Mode::from_level`, and a test fails on a level in the file that its system does not know.
- **Saved** as config.json's `gameplay` (setting id to level id). A level the file no longer
  lists, and a config from before the levels, read as the default.
- **A shared world**: these levels are the person's own; the relay enforces none of them (it keeps
  no body heat, illness, carrying or death rules of its own today), so Off on one player's machine
  changes only what that player's own systems do. When a server comes to enforce one (a server's
  survival rules), its Settings row must say so in words beside the choice, and which levels the
  server allows.

### The garden's and the ship's levels (2026-11-12)

The five settings the first pass left as hand-drawn switches joined the file in its `"garden"`
group (drawn under the "Garden and ship" heading; `Setting::group`), each level saying what it
changes, every level held by a test in its system that was seen red first, and published each
frame by `engine/garden_levels.rs` (its test holds that every level reaches its system as that
system's own value). A config.json from before reads each as its default.

| Setting | Levels (default in bold) | Why these levels |
|---|---|---|
| Garden pests, diseases and weeds | Off, **Gentle**, Realistic (0, 0.5, 1) | Already three. No further level: Realistic is the losses the extension guides report, so a harsher one would invent damage no source gives, and one between Off and Gentle would only be a smaller number with nothing new to do or learn. |
| Pollination | Off, **Gentle** (new), Realistic (0, 0.5, 1) | Was Off / On. Gentle keeps the whole loop (hand, hive, fan; the notice and the card) but a crop nobody pollinates loses half of what it would, the same rule as the pests' Gentle, so a new player learns pollination without losing a tomato crop to it (`pollination::kept`). |
| Soil pH | Off, **Gentle** (new), Realistic (0, 0.5, 1) | Was Off / On. Gentle keeps the drift and the lime and sulfur, but a crop outside its window loses half the harvest Realistic takes (`soil_ph::crop_ceiling`). |
| Picking | Off (new), **Forgiving**, Realistic | Was Forgiving / Realistic. Off turns picking over a season off: every crop is harvested once when ripe, its whole season at once, and the spot is free again (a plant already part picked gives only what it had left). |
| Ship life support | **Station-supplied**, Realistic | No Off: the air, the water and the carbon are the garden's physics at every level (a crop breathes and drinks through this air), so there is no system to switch off, and Station-supplied already asks nothing of the player. A middle level, "the station powers the air machines only", would mean something, but the power simulation cannot yet tell an island's air machines from its other loads (`ship_power::feed_watts` feeds a whole island), so it is left for that work. |

Two settings stay switches because they are cosmetic and a level would add nothing: **pipe
markings** (Simplified or Full; how the pipes are labelled, not what they carry) and **survival
bars on the HUD** (which bars show and when; the needs underneath are the same at every choice).

### Checklist for a new gameplay setting

1. A row in `data/gameplay/levels.json`, its words added with `node scripts/i18n-add.js`.
2. The system's `Mode::from_level` (or the number it reads), and a line in
   `gameplay_levels::understood`.
3. Off, if the system can be off, with a test that Off means off, seen red first; a test per
   further level, seen red first.
4. The level reaches the system through `SettingsState::level` (engine/survival_env.rs publishes
   the survival ones each frame, engine/garden_levels.rs the garden's and the ship's).

## Earlier documents this replaces

Deleted 2026-12-19 in the docs condense pass (CLAUDE.md, Keep It Stupid Simple); each can still be
read from git at the commit named, for example `git show 1e9c3e1c5:docs/native/visual_downgrade_matrix.md`.

- `native/visual_downgrade_matrix.md` (at 1e9c3e1c5): the 2026-03 plan of five global quality tiers.

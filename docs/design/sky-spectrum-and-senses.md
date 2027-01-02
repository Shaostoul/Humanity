# The sky in every band, augmented senses, and the interactive sky

<!-- planned files: data/sky/ingredients.ron data/sky/colormaps/element_palettes.ron data/sky/objects/
data/sky/bands.ron data/sky/boundaries/iau_1930.ron data/sky/stars/spectral_types.ron
data/sky/stars/resolved.ron data/senses/senses.ron data/senses/implants.ron
data/gui/sky_detail.json data/senses/places.ron data/sky/packs.ron -->

**Status: a design, written 2026-12-08 against main at 03c4cd3df. Nothing in it is built.** The
operator asked for it in four messages on 2026-12-08 (section 0.1). It plans the whole feature, all
its bells and whistles, and then cuts it into rungs (section 15), each a real rung of the final
architecture. Every recommendation is the author's (an agent's) unless it is marked as his words.
Section 18 holds the questions only he can answer, each with a recommendation; he answered
questions 1, 3 and 4 on 2026-12-08, and asked what question 6 meant (it is reworded).

**How claims are marked** (the convention of [game-setting-and-intro.md](game-setting-and-intro.md)):

- Repo facts cite a file, and a name where it helps, read at 03c4cd3df. Lines drift.
- World facts cite the research or a source and its date. Licence verdicts are the research's.
- "Computed" is arithmetic on cited figures (Appendix A shows the working). "Estimate" is a judgement.
- "(m)" marks a fact from memory that was not re-read on the day: check it before building on it.
- Draft words (what a person would read) are marked as drafts. Words people read come from
  `data/i18n/en.json` by key when built; this design writes no UI.

**The research it builds on** (read in full; not redone here):

- Whole-sky maps in every band: [band-sources.md](../reference/research/2026-12-08-sky-spectrum/band-sources.md),
  with its findings on [NASA's archives](../reference/findings/2026-12-08-sky-nasa-archives.md),
  [ESA's archives](../reference/findings/2026-12-08-sky-esa-archives.md),
  [JAXA's AKARI](../reference/findings/2026-12-08-sky-jaxa-akari.md) and
  [the survey teams](../reference/findings/2026-12-08-sky-survey-teams.md).
- Famous objects, constellations, sky cultures and star portraits:
  [objects-and-stars.md](../reference/research/2026-12-08-sky-spectrum/objects-and-stars.md), with its
  findings on [constellation data provenance](../reference/findings/2026-12-08-sky-constellation-data-provenance.md),
  [deep-sky catalogues](../reference/findings/2026-12-08-sky-deep-sky-catalogues.md),
  [image publishers](../reference/findings/2026-12-08-sky-image-publishers.md),
  [sky cultures](../reference/findings/2026-12-08-sky-cultures.md) and
  [star parameters](../reference/findings/2026-12-08-sky-star-parameters.md).
- What a body-sized implant can sense, and what physics forbids:
  [implant-senses.md](../reference/research/2026-12-08-sky-spectrum/implant-senses.md).
- **Gaia:** ESA's licence page says Gaia data is CC BY-NC 3.0 IGO (verified 2026-12-08, the
  star-parameters finding). The Ultra star tier and the Ultra galaxy glow are Gaia-derived, and the
  operator has a draft email to ESA. **Nothing new in this plan is built on Gaia until that is
  settled**; every rung below names its non-Gaia source.

---

## 0. In short

- **One tile format for every sky: HiPS** (section 3). The astronomers' standard pyramid of
  HEALPix tiles answers his mipmap question for the whole sky, not just a background crop: the
  whole sky appears from 12 small tiles at once and sharpens as you look closer. The game, the
  website and the downloads all read the same tiles, and anyone can open them in astronomy software.
  Most band maps are published as HEALPix, so most layers become tiles with no resampling at all.
- **Every band, radio to gamma** (section 4), each layer a data row naming what it shows, its
  source, its licence state, its real resolution and its size. Nine published sources can ship now
  (NASA's CC0 missions, JAXA's AKARI, two CC BY 4.0 products), plus our own starlight bake; about a
  dozen more wait for one email each; ESA's are non-commercial; whole-sky maps of oxygen and sulphur
  light do not exist anywhere.
- **"What is this made of"** (section 5): each colour is a different measurement of one ingredient
  (hydrogen atoms, molecular gas, dust, carbon molecules, hot plasma, radioactive aluminium), with a
  pick tool that reads every layer's value at a point, and real element close-ups of the Pillars of
  Creation from the first rung (ESA/Hubble's three 1995 frames, CC BY 4.0).
- **Famous objects and the structures within** (section 6): faint markers shown by default, opened
  by a key, a click or a list; a card with the real photograph, the element layers, the bands, the
  facts, the lore and the credits. Built from OpenNGC (CC BY-SA 4.0) and public-domain catalogues.
- **The held-key constellation highlight** (section 7), his design: hold a key while looking at a
  constellation and its lines light up in the house RGB cycle (`channeling_color`), its stars swell
  into portraits, and its card opens. Every held key also has a toggle and a click.
- **Star portraits** (section 8): true colour from temperature, true relative size, a darker edge,
  boiling surface cells sized by physics, spin and spots, and the real photographs of the few stars
  ever imaged as discs.
- **Lore in our own words; sky cultures with care** (section 9): 23 Stellarium cultures are CC
  BY-SA; living Indigenous cultures only with their keepers' approval, seasons kept, and the screen
  saying why when one is missing.
- **Augmented senses as game mechanics** (section 10): five tiers from the naked eye to linked
  instruments, by place (Earth's ground, Mars, space, inside a hull). The physics decides what each
  tier sees: diffraction blurs what a small sensor can resolve, air blocks what cannot reach the
  ground. Crew who spread out can link into one radio dish. Survival senses (radiation and a flare
  alarm, invisible gases, leaks, ultraviolet) come first. What physics forbids is listed, and goes
  to magic only if he chooses.
- **The real-life side** (section 11): the Maps page's Night Sky becomes an astronomy tool showing
  what real instruments saw, named by instrument and year. No implant fiction there.
- **The website and the downloads** (section 12): a Sky view on the web Maps page (the mirror), and
  a "Sky pictures" list on the download page with every picture at its honest maximum size, its
  licence and its credit. Section 0.2 answers his URL question for today.
- **Nineteen rungs, 0 to 18** (section 15), smallest first, the highlight among the first; **twelve
  questions** for him (section 18).

## 0.1 The operator's words (quoted exactly)

**(a) The star background, its structures and its chemistry, 2026-12-08:**

> What URL on united-humanity can people use to download the different max res images of the real star background? There were a few, we can do highlighting all the different visual structures within. I'd love to even be capable of the like chemical makeup? So we can see stuff like the pillars of creation.

**(b) Every band, and augmented humans, the same day:**

> We already have the constellations. Let's go full visible and invisible spectrum. We'll say that humans are evolved and aided by embedded implants making us as capable as possible in our tiny bodies. Y'know just incase we're going somewhere we've never gone and our normal human bodies are too weak to survive because we couldn't see/hear/sense something that we could while augmented. Obviously we want to be as realistic as we can. For things impossible with technology we can use magic. We're trying to avoid as much not theoretically sound technology for the time being.

**(c) Famous objects and the held key, the same day:**

> Famous objects could be interactable gui elements that show up by default but require interacting with / triggering some how. Like a key press. Looking at constellations with a button held could light up the constellation line in RGB and increase the size of the stars so we can see what they actually look like instead of just little dots of light. We could then display lore about the constellation and other information.

**(d) Loading gradually, the same day** (as recorded in commit 50539f00e, which built the website
background's ladder of sizes in response):

> Are we able to mipmap the background for the website? So people can start with downloading the lowest to highest resolution gradually instead of going to full resolution immediately. That way they can see something immediately instead of sitting on a black screen for a long time?

## 0.2 His first question, answered for today

**There is no download page for the sky pictures on united-humanity.us yet.** The pictures that
exist, and where they are:

| Picture | Size | Where | Built from | Terms |
|---|---|---|---|---|
| Standard Milky Way glow | 8192 x 4096 PNG, 19,100,123 bytes (read from the file; written smaller on 2027-01-01, every dot the same) | inside every install and the repository, `data/galaxy_glow.png` | the ATHYG catalogue (about 2.5 million stars) plus an analytic bulge term (`scripts/build-galaxy-glow.js`) | as ATHYG: CC BY-SA 4.0 per search results (ATHYG's own page was not read, and its Gaia question is open: the star-parameters finding, "still unknown") |
| Ultra Milky Way glow | 16384 x 8192 PNG, 103,902,016 bytes (`GALAXY_GLOW_ULTRA_BYTES`, `src/renderer/stars.rs`) | `https://github.com/Shaostoul/Humanity/releases/download/assets-glow-1/galaxy_glow_ultra.png` | the Gaia G<14 catalogue (about 25 million stars) | ESA's terms: CC BY-NC 3.0 IGO, non-commercial, until ESA answers |
| Website background | a ladder of crops 640, 1280, 1920 and 2560 wide | `/shared/bg/` on the site (commit 50539f00e, 2026-12-08, not yet on main when this was written) | a crop of the Ultra glow (`web/shared/shell.js`, the space-background comment) | as the Ultra glow |

Rung 1 (section 15) adds those entries to a "Sky pictures" section of the download page, each with
its size, resolution, source, terms and credit, so the honest answer becomes
`https://united-humanity.us/download#sky` (proposed address). Two corrections ride with it: the
website background's credit must name ESA/Gaia/DPAC and ESA's terms, since it is a Gaia crop, and
`data/credits.ron` must stop calling Gaia "freely available with acknowledgement" (the ESA finding
says that record "needs correcting whatever is decided").

---

## 1. What exists today (read from the code)

- **The game sky** (`src/renderer/stars.rs`): star points from three catalogue tiers in one 15-byte
  format (Standard `stars.bin` from HYG, about 120,000 stars, shipped; Extended `stars-athyg.bin`,
  about 2.5 million, a download; Ultra `stars-gaia25m.bin`, about 25 million, a download); the Milky
  Way glow as one equirectangular texture (8K shipped, 16K a download, `sky_glow_tier` in
  AppConfig); halos on the brightest stars; constellation lines (setting `sky_constellations`, theme
  token `constellation_line` in `data/gui/theme.ron`). The star renderer costs about 0.9 to 1.2 ms of
  GPU per render (per `docs/design/frame-cost-arc.md`, as quoted in
  [maps-zoom-to-anything.md](maps-zoom-to-anything.md) section 5.10).
- **Star colour** comes from `ci_to_rgb`, a five-piece hand-tuned curve from B-V; the Maps page
  uses a second function, `spectral_color`, from the spectral letter; the web Maps page writes hex
  colours by hand. Three colour rules for one physical fact.
- **The Maps page's Night Sky view** (`src/gui/pages/maps/night_sky.rs`): an RA/Dec canvas with the
  stars to magnitude 5.5 and the figures of `data/constellations.json`, both from the catalog the 3D
  sky draws (`night_figures.rs`, `StarCatalog`, since 2026-12-25), and on hover the myth, season, key
  stars and notable objects. A star's name on hover still comes from `data/stars-catalog.json`.
  Checked against the code 2026-12-25.
- **`data/constellations.json`**: 88 constellations, 602 segments between named stars, a myth and a
  season on all 88, key stars on 27, objects on 34 and a fun fact on 14, all the project's own work
  (the provenance finding). Famous objects exist only as text inside it ("Orion Nebula (M42),
  stellar nursery").
- **`data/constellations.geojson`**: uncredited, read by nothing, shipped in every release; almost
  certainly a conversion of a BSD 3-Clause dataset whose notice we do not carry (the provenance
  finding). The KISS pass already proposed deleting it.
- **`data/astronomy_tools.ron`**: 37 instruments (telescopes, navigation, communication, sensors)
  with aperture, resolution and power: the natural home of the "linked instruments" of section 10.
- **The house RGB cycle**: `channeling_color` (`src/gui/pages/escape_menu.rs`) animates active nav
  buttons and separators, holds a static colour when `theme.animations_enabled` is off, and is
  mirrored on the web by `@keyframes channeling` in `web/shared/shell.js`. His "RGB" is this
  family.
- **Bindings**: `data/keybinds.toml` (since 2026-12-08 the one keymap; Settings > Controls and a
  person's own keybinds.toml change it) uses W, A, S, D, B, C, E, F, G, H, I, M, O, Q, R, V and Tab
  among the letter keys; N, P, T, U, X are free there.
- **The web Maps page** (`web/pages/maps-app.js`) has no Night Sky view, writes its stars as a
  hand-typed list (`{ name: 'Sirius', ... }`), and draws the website background crop behind its
  galaxy.

---

## 2. The whole feature at a glance

One sky, drawn from data, shown in two realities:

| Layer of the sky (back to front) | What it is | Section |
|---|---|---|
| Band layers | whole-sky maps, one per band or ingredient, as HiPS tiles, false colour with a legend | 4, 5 |
| Close-ups | partial tile sets over famous objects (element filters, X-ray, infrared), placed exactly | 5.3 |
| Integrated starlight | the Milky Way glow, now a HiPS layer of the visible band | 3, 4 |
| Stars | catalogue points, their brightness and colour depending on the band | 4.3 |
| Lines and outlines | constellation figures, IAU boundaries, structure and object outlines | 6, 7, 9 |
| Markers | faint famous-object markers, shown by default | 6.2 |
| Highlight | the held key's RGB figure, swollen star portraits | 7, 8 |
| Cards | the constellation, object, star and culture cards | 6.3, 7, 8, 9 |

| | The game (a place you walk into) | The app's pages (your real life) |
|---|---|---|
| Who sees the bands | a character, through senses: eyes, evolved traits, implants, linked instruments | you, through the instruments that really measured them |
| Words | "Your far-infrared implant shows warm dust" (draft) | "AKARI, a Japanese satellite, measured this in far infrared in 2006 and 2007" (draft) |
| Limits | where you stand (air, hull), your sensor's size, its power | none but the data's own resolution and coverage |
| Section | 10 | 11 |

**The house rules, and where this design keeps each:**

- **Native first, the web mirrors**: every rung builds the egui piece first; the web Sky view ports
  the native shader and reads the same files (12.1).
- **GUI-first, and a held key always has another way**: the band picker, pack downloads, culture
  picker, detail level and highlight are all in the app; the held key has a toggle setting and a
  HUD button; objects open from a list as well as by aiming (6.2, 7).
- **Infinite-of-x**: bands, layers, packs, colour maps, ingredients, objects, close-ups, cultures,
  senses, implants and places are data files (13).
- **One theme source and one word source**: every UI colour is a token in `data/gui/theme.ron`
  (4.4); every word is an i18n key or a lore file, with `[[term]]` glossary marks (9).
- **Realistic-first**: a virtual-texture tile pyramid, colour from the spectrum, cells sized by
  physics, senses limited by diffraction and air: the techniques a 2030 release would use.
- **Two modes**: simple and full cards and portraits; Simplified, Realistic and Hardcore senses,
  with a plain toggle (6.3, 8, 10.4).
- **Compute is a hard budget**: every effect's milliseconds and memory are in section 14; nothing
  cosmetic is networked.
- **Say plainly when hardware cannot**: the "Sky detail" levels say their memory and warn when a
  level would take more than a twentieth of the card's memory (the bounced-light precedent); a
  browser without WebGL2 is told so (12.1).
- **Every graphics setting says what it changes and costs**, for example (draft): "Sky detail: High.
  Keeps the sky sharp when you zoom in with a telescope or an implant. Uses up to 128 MB of video
  memory for each band shown."
- **No caches between runs**: packs are installed data the person chose; the tile pool is in-memory
  reuse that obeys `HUMANITY_NO_REUSE` (3.4).
- **Every download asked first**, with its size; **AI optional**: nothing here uses AI.
- **Say what we will not build, and why**: a missing band, layer or culture is named on screen with
  its reason (4.2, 9).

---

## 3. One tile format for every sky: HiPS (the pyramid question)

His mipmap question (d) was answered for the background crop by a ladder of sizes. A whole-sky
viewer, a game sky you can zoom into with a telescope, and downloads at "max res" need the same idea
on a sphere: a pyramid of tiles, coarse first, sharp where you look.

### 3.1 What HiPS is

- **Source:** Fernique, Allen, Boch and others, "Hierarchical progressive surveys. Multi-resolution
  HEALPix data structures for astronomical images, catalogues, and 3-dimensional data cubes",
  *A&A* 578, A114 (2015), arXiv:1505.02291, submitted 9 May 2015, abstract read 2026-12-08:
  "HiPS uses the HEALPix tessellation of the sphere to define a hierarchical tile and pixel
  structure". It is an IVOA standard (HiPS 1.0, 2017 (m); `ivoa.net`'s robots file refuses all
  crawlers, so the standard's own text was not read: read it by hand before building).
- **HEALPix** cuts the sphere into 12 equal-area cells, each split in four, again and again. A HiPS
  tile at **order k** is one of the 12 x 4^k cells, stored as a small picture (usually 512 x 512
  pixels) (m). Order 0 is 12 tiles for the whole sky; order 3 is 768 tiles.
- **Layout** (m): `Norder<k>/Dir<d>/Npix<n>.<ext>`, a `properties` text file (title, frame,
  orders, format, copyright), a small whole-sky preview file, and optionally a coverage map
  ("MOC", another IVOA standard) for surveys that cover only part of the sky. Tiles may be JPEG or
  PNG (pictures) or FITS (real values in physical units). A third axis makes a **HiPS cube**
  (velocity for 21 cm hydrogen, wavelength for SPHEREx).

**Pixel size by order** (computed, 512-pixel tiles; Appendix A):

| Order | Tiles | Pixel | Raw size of the whole sky, one value of 2 bytes a pixel |
|---|---|---|---|
| 0 | 12 | 6.9 arcmin | 6.3 MB |
| 1 | 48 | 3.4 arcmin | 25 MB |
| 2 | 192 | 1.7 arcmin | 101 MB |
| 3 | 768 | 0.86 arcmin | 403 MB |
| 4 | 3,072 | 0.43 arcmin | 1.6 GB |
| 12 | 201 million (only where a close-up exists) | 0.1 arcsec | per object: about 180 tiles for a 10 x 10 arcmin field |

Our 16K glow's pixel is 1.32 arcminutes at the equator (band-sources), so **order 3 already
out-resolves the Ultra glow**, and order 2 matches the Standard 8K (2.64 arcminutes).

### 3.2 The alternatives compared

| Pyramid | Sphere without waste | Partial coverage | Real values | Read by astronomy tools | Fit |
|---|---|---|---|---|---|
| **HiPS on HEALPix** | yes (equal-area cells) | yes (MOC) | yes (FITS tiles) | yes, the standard | **chosen** |
| Equirectangular ladder (today's background) | no: about a third of its pixels are spent near the poles (computed: an equirectangular image is 2/pi efficient) | no | possible | partly | fine for a backdrop crop, wrong for a zoomable sphere |
| Cube map with mip levels or virtual textures (the games' way) | nearly | no standard | possible | no | GPU-friendly, but every HEALPix source would be resampled (lossy) and the layout would be our own invention |
| TOAST (WorldWide Telescope's tiling) (m) | nearly | partly | partly | WorldWide Telescope | one tool's format |
| Deep Zoom or IIIF flat pyramids | no (flat pictures) | no | no | no | wrong shape |

### 3.3 Web viewers compared (licences read 2026-12-08 on each repository's page)

| Viewer | Publisher | Licence (quoted) | HiPS | Note |
|---|---|---|---|---|
| Aladin Lite | CDS, Strasbourg | "Aladin Lite is currently licensed under LGPL-3.0-or-later" | "An astronomical HiPS visualizer in the browser" | Rust compiled to WebAssembly, "Rust/WebGL2 new rendering engine" |
| Stellarium Web Engine | Stellarium | a `LICENSE-AGPL-3.0.txt` file (the page states no licence in words) | "HiPS surveys rendering" | a planetarium engine, more than a tile viewer |
| WorldWide Telescope WebGL engine | the WorldWide Telescope project (m) | "The WWT code is licensed under the MIT License" | not mentioned on the README read (WWT does show HiPS (m)) | its own TOAST format first |
| HEALPix in Rust (for our own) | CDS (`cds-healpix-rust`) | "Apache-2.0, MIT licenses found", "at your option" | the tile math, with "modules to generate libraries in WebAssembly, Python" | usable in both the native renderer and a web build |
| Our own drawer | us | AGPL-3.0, ours | yes, by design | mirrors the native renderer exactly |

### 3.4 Recommendation and what it changes

- **Every sky layer is a HiPS** (pictures as JPEG or PNG tiles; measured maps as FITS tiles holding
  values in physical units, so the pick tool of section 5.2 reads real numbers).
- **Native draws HiPS itself** (the 2030 technique: a virtual texture on the sphere). Each frame
  the renderer asks which HEALPix cells the view covers at the order whose pixel matches the
  screen's (CDS's HEALPix crate from `cds-healpix-rust`, Apache-2.0 or MIT; crate name
  `cdshealpix` (m)), keeps those tiles in a fixed GPU tile pool (a texture array), loads missing ones on worker threads from the installed packs, uploads at most
  a set amount per frame (the gradual-work rule), and draws each visible tile as a small curved
  patch whose vertices the shader places from the tile's HEALPix index. A coarser parent tile shows
  until a finer one arrives, so nothing is ever black. Video memory is the pool's size, whatever the
  data's resolution: the Ultra glow's 512 MB texture becomes a 128 MB pool that is sharper when you
  zoom (computed, section 14).
- **The equirectangular glow textures retire** (KISS; no backwards compatibility before v1.0): the
  glow bake writes HEALPix tiles straight from the catalogue, with no reprojection.
- **The web draws the same tiles** with our own small WebGL2 drawer that mirrors the native shader
  (section 12.1). Aladin Lite is the fallback if ours proves costly, and the downloads page links
  "open in Aladin Lite" so anyone can use the standard viewer on our tiles.
- **No third-party tile server at run time.** The app reads only installed packs; the website
  serves only our own copies. Streaming from CDS or NASA would send every user's address to them
  and fail when they are down (CDS was down on 2026-12-08 after a cybersecurity incident, per the
  band research).
- **In-memory reuse obeys the switch.** The tile pool is reuse kept across frames, keyed by layer,
  pack version and tile; with the Dev page's "turn off all reuse" (`HUMANITY_NO_REUSE=1`) it drops
  every tile each frame and decodes them again: slow, correct, and it rules stale tiles in or out
  with one click. Installed packs are data the person chose to download, like the star tiers, not a
  cache.

### 3.5 Lossless tiles and coordinate frames

- **A HEALPix map becomes HiPS tiles without resampling** (computed from the scheme, check against
  the standard): a tile of order k with 2^9 pixels a side holds the pixels of a HEALPix map of
  Nside 2^(k+9), in the NESTED ordering. So AKARI and the IAC PAH maps (Nside 4096) are exactly
  order 3; HI4PI and Finkbeiner's H-alpha (Nside 1024) are order 1; Haslam and WMAP (Nside 512) are
  order 0; Dame's CO (Nside 256) is order 0 with 256-pixel tiles. The band research expected "one
  reprojection step" per layer; for these it becomes a lossless re-tiling.
- **Frames.** Most surveys are in Galactic coordinates; our sky contract is equatorial J2000. Each
  layer's row names its frame, and the renderer applies the fixed Galactic-to-equatorial rotation
  per layer (a test locks it: the Galactic centre lands at RA 266.40 degrees, Dec -28.94 degrees
  (m)). Only flat sources (tile mosaics, single images) are resampled, once, by the build script.

---

## 4. The band layers

### 4.1 Every band: what it shows, its source, licence, resolution and size

Licence colours are the band research's: **green** ships with credit; **yellow** silent, ask once;
**orange** "scientific and educational" or commercial use reserved, ask; **red** non-commercial
(ESA), cannot go into `data/`. Sizes are raw for one value of 2 bytes a pixel at the order named
(computed, section 3.1), before compression (estimate: a half to a third smaller); "unread" means
the archive did not show it and it must be read before the download is planned.

| Band | What a person sees in it | Layer, source | Licence | Real detail, HiPS order | Size (shipped pack, raw) | Status |
|---|---|---|---|---|---|---|
| Visible, integrated starlight | the Milky Way's glow, dust lanes as shadows | our bake from ATHYG; from Gaia only if ESA allows | as ATHYG (CC BY-SA 4.0) | order 2 by default, order 3 at the top detail | RGB JPEG, about 10 to 45 MB (estimate) | ship (replaces the 8K and 16K PNGs) |
| Visible, H-alpha | glowing hydrogen: the Orion, Lagoon and Eagle nebulae, faint warm gas everywhere | Finkbeiner 2003 composite; WHAM for velocity; SHASSA and MDW as detail | yellow (with a SHASSA restriction inside); orange | 6 arcmin, order 1; WHAM 1 degree | 31 MB; WHAM cube 359 MB gzipped (source) | ask |
| Visible, [O III] and [S II] | oxygen's teal and sulphur's red | **no whole-sky map exists** (band-sources section 8) | | | | close-ups only, or modelled (question 8) |
| Radio continuum | electrons spiralling in magnetic fields: the North Polar Spur, supernova remnants, radio galaxies | WMAP K band and its synchrotron map; Haslam 408 MHz; GLEAM-300 for detail | green (CC0); yellow; green (CC BY 4.0) | about 1 degree, order 0; 56 arcmin, order 0; about 2 arcmin, order 2 over 80% of the sky | 6 MB each; GLEAM unread | WMAP and GLEAM ship; Haslam ask |
| Radio, 21 cm hydrogen | atomic hydrogen, and by velocity the Galaxy turning, the Magellanic Stream | HI4PI column density and velocity cubes | orange | 16.2 arcmin, order 1 | 31 MB; cubes tens of GB (source, size unread) | ask |
| Microwave | the afterglow of the Big Bang, and our motion through it | WMAP 9-year ILC | green (CC0) | about 1 degree, order 0 | 6 MB | ship |
| Millimetre, CO | molecular gas, where stars form (the Pillars are made of it) | Dame and Thaddeus 2022 composite | yellow | 0.25 degree map, order 0 at 256 px | under 2 MB | ask |
| Far infrared | dust warmed by starlight; its temperature from four colours | AKARI FIS 65, 90, 140, 160 micrometres | green (ISAS: "compatible with Creative Commons BY 4.0") | 1 to 1.5 arcmin, **order 3** | per band: order 2 about 130 MB, order 3 about 540 MB (orders 0 to 3) | ship |
| Far infrared lines | ionized carbon and nitrogen cooling | COBE FIRAS [C II] and [N II] | green (CC0) | 7 degrees | under 1 MB | ship |
| Mid infrared | carbon molecules (PAHs) glowing near hot stars | Meisner and Finkbeiner WISE 12 micrometre map; WISE W3 tiles | yellow; green but terabytes of tiles | 12 arcmin (LAMBDA copy); about 6 arcsec | 6 to 25 MB | ask; W3 tiles not planned |
| Near infrared | starlight through dust, carbon molecules at 3.3 micrometres, ices as dark dips | SPHEREx DR1 all-sky cube, 102 channels, 0.75 to 5 micrometres; IAC SPHEREx PAH maps | green (CC0); yellow | cube's pixel unread; PAH maps 2.6 arcmin, order 3 | cube unread; PAH 540 MB (orders 0 to 3) | SPHEREx ship once sized; PAH ask |
| Ultraviolet | starlight scattered by dust, hot young stars | GALEX diffuse FUV and NUV (Murthy 2014); FIMS/SPEAR line maps | green (CC BY 4.0); unsettled | 2 to 6 arcmin, order 1 to 2; 7 arcmin | 25 to 100 MB; FIMS small | GALEX ship; FIMS ask MAST |
| Soft X-ray | gas at a million degrees: the Local Hot Bubble, the eROSITA bubbles, oxygen in hot plasma | ROSAT diffuse maps; eROSITA DR1 half sky with its O VII band | yellow; yellow | 12 arcmin, order 0 to 1; 3 arcmin, order 1 to 2 | 6 to 50 MB | ask |
| Hard X-ray | X-ray binaries and active galaxies, mostly points | Swift BAT 157-month catalogue, drawn as points | green (CC0) | about 20 arcmin | kilobytes | ship |
| Gamma ray | cosmic rays striking gas, pulsars, the Fermi bubbles; aluminium-26 from dying massive stars | Fermi LAT band maps we build; COMPTEL 1.809 MeV map | green (CC0) | 0.1 to 1 degree, order 0; about 4 degrees | 6 MB a band; photon files unread (source) | ship |
| (Non-commercial) | Planck, INTEGRAL (511 keV antimatter line), the Planck CO and SZ maps | ESA | red | | | not in `data/` (question 10) |

**What ships with no question asked:** visible starlight, radio (WMAP, GLEAM), microwave (WMAP),
far infrared (AKARI, FIRAS), near infrared (SPHEREx, once its size is read), ultraviolet (GALEX),
hard X-ray (Swift), gamma (Fermi, COMPTEL). Every band from radio to gamma has at least one green
layer; 21 cm, CO, H-alpha and soft X-ray wait for an email.

### 4.2 Rules every layer obeys

1. **Honest resolution.** A layer is drawn at its own detail and never sharpened; the band picker
   and the legend say "finest detail about 1 degree" (draft) in words. No pack, download or
   picture is ever offered larger than its data's detail (the graphics-settings rule: "never
   upscaled and labelled as more").
2. **Gaps show as gaps.** Where a survey has no data (the eastern Galactic half eROSITA-DE did not
   release, Dame's southern high-latitude sky,
   GALEX near the Galactic plane), the layer draws a faint hatch and the words "no data here"
   (draft), never invented texture.
3. **Tracers say so.** CO stands in for molecular hydrogen; H-alpha is dimmed by dust in front;
   gamma rays measure gas times cosmic rays. The legend carries one plain sentence per layer.
4. **Line of sight.** Every map adds up everything along the view; only the velocity cubes (21 cm,
   H-alpha) say how far. The legend says so once.
5. **Credit under the picture.** Each layer's credit line is shown verbatim wherever the layer is,
   and the Credits page is generated from the same rows.
6. **Where it can be seen.** In the game, a layer appears only where its band reaches the person
   (section 10.2), and the band picker greys the rest with the reason in words.
7. **Status is data.** A layer's row says `ship`, `pending_permission`, `not_usable` (with the
   reason and which of law, patent or rights holder's terms it is, per the house rule on saying what
   we will not build) or `no_data`. A lint refuses a red layer inside `data/`.

### 4.3 Stars in every band

A star's brightness depends on the band: a red giant blazes in infrared, a hot blue star in
ultraviolet. Rung by rung:

- **Modelled from temperature** (first): each star's band brightness from its blackbody at its
  temperature and its radius (section 8), labelled "modelled from the star's temperature" (draft).
- **Measured where a catalogue exists** (later): 2MASS J, H, K and WISE (NASA, CC0 at IRSA) for
  infrared, GALEX for ultraviolet, the Swift BAT points for hard X-rays. A measured value always
  beats the model; the star card says which it is.

### 4.4 Colour maps and legends

- **Measured layers are single values**, coloured in the shader by a colour map from data
  (`data/sky/colormaps/*.ron`), so a person can switch colour maps live and a pack never holds a
  baked colour choice. The default maps are perceptually even and colour-blind-safe (a viridis or
  cividis kind (m)); every legend has words and numbers with units, never colour alone.
- **Ingredient colours** for the chemistry view are a named set (section 5.1); element colours for
  close-ups follow section 5.4.
- **UI colours** (markers, the highlight, legend frames) are theme tokens in `data/gui/theme.ron`,
  each editable in Settings (`theme_editor_coverage`). Proposed new tokens: `sky_highlight_line`
  (the static colour when animations are off), `sky_highlight_star_ring`, `sky_object_marker`,
  `sky_object_marker_focus`, `sky_structure_outline`, `sky_no_data_hatch`, `sky_legend_frame`.

---

## 5. "What is this made of"

### 5.1 Whole-sky ingredients

The chemistry view shows one ingredient at a time with its legend, or up to four together, each in
its own colour from the ingredient set (colour-blind-safe by default). Each is a different
measurement, never an artist's guess (band-sources section 13):

| Ingredient | Layer | Plain note shown with it (draft) |
|---|---|---|
| Atomic hydrogen | 21 cm (HI4PI) | "Measured directly by its own radio line." |
| Molecular hydrogen | CO (Dame), estimated with a conversion factor | "Estimated from carbon monoxide, which travels with it." |
| Ionized hydrogen | H-alpha (Finkbeiner); radio free-free (WMAP component) | "Dimmed by any dust in front of it." |
| Ionized carbon and nitrogen | FIRAS [C II], [N II] | "Very coarse: 7 degrees." |
| Dust | AKARI 65 to 160 micrometres, with its temperature from the colour ratio | "Silicate and carbon grains, 15 to 25 degrees above absolute zero." |
| Carbon molecules (PAHs) | SPHEREx 3.3 micrometres; WISE 12 micrometres | |
| Ices (water, carbon dioxide, carbon monoxide) | SPHEREx absorption dips | "Seen as shadows against light behind them." |
| Hot plasma, 1 to 10 million degrees | ROSAT; eROSITA | |
| Oxygen in hot plasma (O VII) | eROSITA narrow band | "Half the sky only." |
| Warm-hot gas (C IV, O VI) | FIMS/SPEAR | |
| Fast electrons and magnetic fields | radio synchrotron | |
| Cosmic-ray protons hitting gas | Fermi gamma rays | |
| Radioactive aluminium-26 | COMPTEL 1.809 MeV | "Where massive stars died in the last few million years." |
| The early universe | WMAP ILC | |

The ingredients are a data file (`data/sky/ingredients.ron`): a new measured map of a new
ingredient is a new row, never code.

### 5.2 The pick tool and the spectrum at a point

Point at any spot (or tab through the "objects in view" list) and a panel lists every installed
layer's value there in plain words and units, with each layer's resolution beside it ("Dust: about
X; hot gas: none measured here; aluminium-26: survey too coarse to say", draft). The values come
from the FITS tiles, read on demand. With the SPHEREx cube installed the panel also draws a real
spectrum from 0.75 to 5 micrometres at that point, with the carbon-molecule bump at 3.3 and the ice
dips marked: the clearest "what is this made of" a person can see.

### 5.3 Element close-ups: the Pillars of Creation and other showpieces

The tallest Pillar is about 2 arcminutes long (m), one or two pixels of the 16K sky, so no whole-sky
survey shows it (band-sources section 13). Close-ups come from telescope pictures:

- **First**: ESA/Hubble's three 1995 frames of the Pillars, one per element (502 nm oxygen
  [O III], 656 nm hydrogen H-alpha, 673 nm sulphur [S II]), about 6.3 MB each, CC BY 4.0 (the
  image-publishers finding).
- **Then our own compositing** from MAST (CC0 for most data; ESA's archives are non-commercial, so
  fetch from MAST): the 2014 Hubble Pillars (same three elements), Webb's 2022 Pillars (hydrogen at
  1.87 micrometres, carbon molecules at 3.35, molecular hydrogen at 4.7), the Carina "Mystic
  Mountain", the Crab Nebula ([O I], [S II], [O III]), Webb's Rho Ophiuchi, and Chandra X-ray
  pictures of supernova remnants, so the invisible bands are real for single objects too.
- **Each close-up is a partial HiPS with a coverage map**, placed exactly in the sky, so zooming
  with a telescope or the Maps page flows from the whole-sky layer into the close-up with no seam.
  The object card (section 6.3) also shows the published colour picture with its credit unaltered.
- **Objects without telescope pictures** take their element layers from the whole-sky maps, cut
  out with the object's outline, at those maps' coarse detail, said plainly.

### 5.4 Element colours

**Real emission colour by default** (hydrogen-alpha deep red, [O III] teal-green, [S II] a deeper
red, each computed from its wavelength by the same colour-matching function as the stars), with the
**Hubble palette** as a named option and one sentence saying it is a convention (Hubble's own
caption shows oxygen "blue", "hydrogen and nitrogen (green), and sulphur (red)"). Both are rows in
`data/sky/colormaps/element_palettes.ron`. Question 7.

### 5.5 The forbidden-line gap

Whole-sky [O III], [S II] and [N II] maps do not exist (WHAM observed them only toward selected
regions). Two honest choices: show those lines **only on imaged objects** (recommended), or **model**
them from H-alpha with an assumed ratio and label the result "modelled" on screen and in the
legend. Question 8.

---

## 6. Famous objects and the structures within

### 6.1 Families and sources

One data file per family under `data/sky/objects/`, built by a script that records each row's
source and licence tag (the deep-sky finding):

| Family | Source | Licence | Holds |
|---|---|---|---|
| NGC, IC and Messier | OpenNGC (Mattia Verga, v20260501) | CC BY-SA 4.0, handled like HYG | position, axes, angle, magnitudes, type, Messier number, names, outlines of the brightest nebulae |
| Caldwell | our own cross-reference of 109 catalogue numbers | facts | the C-number column |
| Glowing hydrogen clouds | Sharpless (313), HEASARC | US government work | positions, sizes |
| Dark clouds | Lynds (HEASARC); Barnard 1927 (349) | data.gov listing; public domain by age | area, darkness 1 to 6; positions, sizes |
| **Structures** (his "visual structures within") | our own list and outlines | ours | the Great Rift, the Coalsack, the Galactic centre and bulge, the Large and Small Magellanic Clouds, Barnard's Loop, the Gum Nebula, the Orion-Eridanus superbubble, the North Polar Spur (radio), the Fermi bubbles (gamma), the eROSITA bubbles (X-ray), the Magellanic Stream (21 cm), the Local Hot Bubble |
| Showpieces | our own curated rows | ours | fame rank, close-ups, lore, the "fly closer" target |

Outlines: OpenNGC's for the brightest nebulae first; later our own outlines traced from openly
licensed layers in each band, so an object's outline changes with the band (the North Polar Spur
has an outline only in radio and soft X-ray). The objects doc's caution stands: OpenNGC's outlines
were traced over DSS2 images, a judgement call it sets out.

### 6.2 Markers: shown by default, opened by a trigger

- **Shown by default**, faintly: a small ring or brackets at the object's ellipse in the
  `sky_object_marker` token, scaled by fame and apparent size, thinned by a density choice (few,
  many, all) so the sky never becomes a label soup, hidden entirely by a "clean sky" choice.
- **Opened by a trigger**, his "interacting with / triggering some how": look at it (the view's
  centre within its ellipse) and press the interact key; or click its marker in cursor mode; or
  pick it from an **"objects in view" list** (keyboard and screen-reader friendly, sorted by fame);
  or select it on the Maps page.
- **Structures** light up their outline while the highlight key (section 7) is held with
  "structures" chosen, in the bands where they show.

### 6.3 The object card

Tabs (the simple mode shows the first and one sentence; the full mode shows all):

1. **Picture**: the published photograph, its credit line under it unaltered, as every publisher
   requires.
2. **Elements**: the close-up's element layers, each a switch, in real or Hubble colours.
3. **Bands**: the object in each installed band: its close-up where one exists, otherwise cut from
   the whole-sky layer with the plain note "this map's finest detail is 6 arcminutes; the Eagle
   Nebula is about 30 arcminutes across, so it shows as a blur of a few dozen pixels" (draft).
4. **Facts**: distance, true size, age, what it is made of, each number with its source.
5. **Lore**: our own words (section 9), and other cultures' names for it.
6. **Credits**: every source, licence and credit line for this card.

In the game, the card's "fly closer" uses a linked instrument (section 10.3): the ship's telescope
from `data/astronomy_tools.ron` points at it and the view zooms into the close-up tiles.

---

## 7. The held-key constellation highlight

His design, made into rules:

- **The trigger.** A new binding action, `sky_highlight`, **hold** by default (proposed key N, "N
  for night sky", free in the binding defaults; rebindable in Settings > Controls, where the
  conflict check refuses a clash). Settings offers **toggle** instead of hold (accessibility), a
  click on a small sky button on the HUD does the same, and the Maps page opens the same card by
  clicking a figure.
- **What it picks.** The figure whose lines are nearest the view's centre (in cursor mode, the
  cursor), the way the Maps page already finds a figure by line distance; later the IAU boundary
  that contains the view's centre settles ties. A "what to highlight" choice offers
  constellations (default), structures, objects or all.
- **The lines light up in RGB.** The figure's lines thicken, brighten and take the house RGB cycle,
  the colour `channeling_color` computes, flowing along each segment so the figure reads as one
  lit shape. With animations off (`theme.animations_enabled`) or reduced motion, they hold the
  static `sky_highlight_line` colour.
- **The stars swell.** The figure's stars grow from points into portraits (section 8): true colour,
  true relative size, a darker edge, later moving surface cells. Other stars dim slightly (a data
  value, about 20%, estimate) so the figure stands out.
- **The card opens** beside the figure, never over it: the culture's name for the figure; season
  and "where to find it tonight"; the lore; key stars (each opens its star card); objects inside it
  (each opens its object card); its IAU area; a fun fact; and **"seen from the side"**, which turns
  the figure in 3D from the stars' real distances (`data/stars-map.bin`), showing that Orion's
  stars lie hundreds of light-years apart and only line up from here.
- **Release** and the sky returns to real brightness over about a quarter of a second (no
  animation under reduced motion).

The same highlight on the Maps page's Night Sky view and the web Sky view: hover shows the name,
click or the key opens the card.

---

## 8. Star portraits

### 8.1 What each portrait needs, and where it comes from

| Value | Changes on screen | Source, first rung | Source, later |
|---|---|---|---|
| Temperature | true colour | HYG's spectral type through a spectral-type table, falling back to Ballesteros's formula on B-V (the star-parameters finding) | Gaia DR3 `teff_gspphot`, only if ESA allows |
| Radius | size against the Sun | luminosity and temperature (Stefan-Boltzmann) from HYG; the published disc diameter for the few resolved stars | Gaia `radius_flame`, only if ESA allows |
| Surface gravity | size of the surface cells | mass estimate and radius | Gaia `logg_gspphot` |
| Spin | flattening, a brighter pole | per-star literature (Altair, Vega, Regulus (m)) | Gaia `vsini_esphs` |
| Spots, variability | spots, changing brightness and size | HYG's variable flag; literature per star | |

These are computed when the catalogue loads (8,835 naked-eye stars: a few milliseconds, estimate),
from `data/stars.csv` and a small spectral-type table, so no derived file is kept between runs.

### 8.2 The technique

1. **True colour.** One function: the star's spectrum weighted by the CIE 1931 colour-matching
   functions, converted to screen colour, brightness kept separate. First a blackbody spectrum; later
   model spectra, because real stars differ ("Red dwarf stars ... actually look orange to the human
   eye", Harre and Heller 2021). The CIE table's licence is unstated, so the first rung uses a
   published analytic fit to the curves (Wyman, Sloan and Shirley 2013) written in our own code.
   **The same function replaces `ci_to_rgb` for the sky's dots, `spectral_color` on the Maps page,
   and the web's hand-typed colours**, so a dot, its portrait and its map entry agree, held by one
   shared test fixture.
2. **The darker edge.** The power-2 limb-darkening law (Maxted 2018), coefficients by temperature
   and gravity.
3. **Surface cells sized by physics.** Cells 3 to 10 times the pressure scale height (Tremblay and
   others 2013), which grows with temperature and falls with gravity: the Sun is a fine-grained
   ball of about two million 1,500 km cells; pi1 Gruis has a handful, each "more than a quarter of
   the star's diameter". Drawn as animated cellular noise on the sphere, its speed labelled ("shown
   100,000 times faster than real", draft; R Doradus's cells turn over in about a month).
4. **Shape and spin.** Fast spinners flattened and darker at the equator (gravity darkening).
5. **Size against the Sun.** The card's lineup shows the star beside the Sun at true scale.
6. **Real photographs.** For the stars imaged as discs the card offers the picture with its credit:
   Betelgeuse (Hubble 1996, "the first direct image of a star other than the Sun"; ESO's 2019
   before-and-after dimming pair), Antares (ESO 2017), pi1 Gruis (ESO 2017), R Doradus (ALMA 2024),
   WOH G64 (ESO 2024, its dust cocoon), all CC BY 4.0; Polaris through its CC BY 4.0 journal figure.

### 8.3 Sizes in the highlight

Real radii in one figure range from a few times the Sun's to hundreds of times (Orion: Bellatrix to
Betelgeuse). **Recommended default:** each swollen star's size follows its true radius on a
compressed scale so the small ones stay visible, with a legend in words ("Betelgeuse is about 760
times as wide as the Sun; shown smaller so the others fit", draft, the radius cited per star), and a
**true scale** switch beside it. The card's lineup is always true scale.

---

## 9. Lore cards and sky cultures

- **Our own words.** Facts and ancient myths are free; translations and modern retellings belong
  to their authors (the cultures finding, quoting the US Copyright Office). Every lore card is
  written fresh, cites where each fact came from, and passes an adversarial review before it ships
  (48 of 60 researched species records were refuted on such a review: teaching data needs one, and
  cultural and numerical claims most of all).
- **Western figures first**: ours (`data/constellations.json`), labelled as one convention; the IAU
  1930 boundaries as the "official" layer, since the IAU fixed boundaries and names, not figures.
  Whether to keep our figures or adopt a licensed set is question 5.
- **Then historical cultures** from Stellarium's 23 CC BY-SA cultures (Chinese, Norse, Ruelle, Rey,
  Belarusian, Romanian and others), credited, share-alike on the files we build. Not used: the 10
  GPL v2.0 cultures (a software licence on data, unsettled beside our AGPL program), the 4 CC BY-ND
  Arabic cultures (no changes allowed; their permission names Stellarium Labs), Kamilaroi and Lokono
  (non-commercial; their permission names Stellarium only). Each missing culture is named on screen
  with its reason (draft: "Not shown: its licence allows only non-commercial use, and HumanityOS
  lets anyone use what it ships for anything").
- **Living Indigenous cultures last, and only with their keepers' approval** (the protocols of Lee
  and others, International Planetarium Society 2020: the community "must give final approval for
  all content and delivery options"). Each such culture's file carries an approval record (who,
  when, what they approved), and a lint refuses a living culture without one. The features they ask
  for: a **names and figures only** mode; **story seasons** said plainly ("This story is told in
  winter", draft: Diné winter stories "from late September to mid-March"; a rule like the Ojibwe
  "when there is snow on the ground" is shown as words and the story held back unless the keepers
  say how they want it handled); each culture's own name for itself; knowledge holders credited by
  name where they wish; no images or names of people who have passed away where that is the rule.
  Question 6.
- **A culture picker** on the card and in Settings switches every figure, name and story at once.
- **Lore files** follow the how-to precedent ([how-to.md](how-to.md), Languages): the culture's data
  holds figures and sources; text sits in sibling files per language holding only text fields, so a
  translation can never change a figure. Short labels (card headings, buttons) are `data/i18n/`
  keys; jargon is marked `[[term]]` for its glossary card.
- **Constellations from another star** (a later bell): figures are drawn from the stars' real 3D
  positions, so if the fleet ever jumps light-years, the figures distort as they really would.

---

## 10. Augmented senses as game mechanics

His premise (b): humans "evolved and aided by embedded implants", "as realistic as we can", magic
only for what is impossible. The implant research supplies the physics; this section makes it
play. Its labels are kept: **People**, **Animals**, **Theory** for evidence; **Sound**, **Far**,
**Forbidden** for physics.

### 10.1 The ladder

| Tier | What it is | Physics | Lost at respawn? |
|---|---|---|---|
| 0, naked human | eyes, ears, skin | | nothing to lose |
| 1, evolved | within biology: up to two to three times sharper sight, a fourth cone type, ultraviolet to about 315 nm (at a cost to the retina), trained echolocation, thin-air and breath-hold genes | People and Animals; Sound | in the genes, so every new body has them (decided 2026-12-08, question 4) |
| 2, embedded | sensors in or on the body, openings up to head size: near infrared, a thermal camera behind a germanium window, ultraviolet photodiodes, X-ray and gamma counters, a millimetre horn, suit radio antennas, a dosimeter, gas, pressure, ultrasound, magnetic and body sensors, a worn power pack | Sound, mostly near engineering | a standard crew set is refitted in every new body; specialty implants are lost (decided 2026-12-08, question 3; game-setting 2.4) |
| 3, linked | the implant shows what the ship's, a satellite's or a crew array's instruments see | Sound | the link is not in the body |
| 4, beyond physics | section 10.7 | Forbidden | only if he chooses magic (section 17) |

### 10.2 What each tier senses, by place

Where you stand decides what reaches you (implant research sections 1, 5 and 8, condensed):

| Sense | Tier 0 | Tier 1 | Tier 2 | Tier 3 | Earth's ground | Mars's ground | Space | Inside a hull (estimate) |
|---|---|---|---|---|---|---|---|---|
| Visible sharpness | 1 arcmin | 0.3 to 0.5 arcmin | 5.5 arcsec with a 25 mm optic | arcseconds and finer | open | open, dusty | open | through windows only |
| Faint stars | magnitude 6 (the Standard catalogue) | small gain | magnitude 9 to 12 (the Extended catalogue is about this) | any depth | open | open | open | windows |
| Near infrared | none | none | to 1.3 micrometres at the retina, 1.7 at the surface | telescopes | J, H, K windows | open | open | through most glass |
| Thermal infrared | radiant heat on skin | none | surface camera: people, fires, frost, hot machines (not the faint sky) | cooled telescopes | one window, 8 to 13 micrometres | mostly open | open, your own suit glows | not through ordinary glass (m) |
| Far infrared | none | none | none useful | cooled telescopes | blocked | partly | open | no |
| Millimetre | none | none | a horn: degrees; the Big Bang's glow and our motion through it | crew arrays a few metres apart | high dry sites only | probably open | open | no |
| Radio | none | none | suit antennas: tens of degrees; the Sun, Jupiter's bursts, the Milky Way, hydrogen | crew arrays: 720 m apart for 1 arcmin at 21 cm | 10 MHz to 30 GHz | down to about 3 MHz by day | open | partly |
| Ultraviolet | none | to 315 nm, at a cost | photodiodes and imager, safe | telescopes | only above about 290 nm | down to 200 nm (ultraviolet C reaches the ground) | open | not through ordinary glass (m) |
| X-ray | none | none | counters; head-sized masks 5 to 20 arcmin | X-ray telescopes | blocked | blocked below 20 keV; 0.2 to 7% at 30 to 100 keV overhead | open | partly |
| Gamma | flashes in the eye from cosmic rays (space) | none | counters, degrees; prospecting ice and ores | space telescopes | blocked | 23 to 71% at 0.5 to 10 MeV overhead | open | passes through |

**What this means for play** (implant research, "For play"): on Earth an augmented person gains
near infrared, heat, a blurry radio sense and many more stars, but never X-rays or gamma; on Mars
they add hard ultraviolet, a dim hard X-ray and gamma sky and low radio; in space every band opens,
and so do its dangers. The place table is data (`data/senses/places.ron`), so a new world is a new
row.

### 10.3 Mechanics, all from real physics

- **Diffraction sets sharpness.** Each sense's finest detail is 1.22 x wavelength / opening. The
  renderer shows a band at whichever is blurrier, the data or the sense, by choosing a coarser HiPS
  order (free) or, for beams of tens of degrees, a small blur (section 14). The legend says why:
  "your radio antennas are smaller than the waves, so they only tell direction to about 40
  degrees" (draft).
- **Hold still to see fainter.** An implant adds up light for seconds, not the eye's fraction of a
  second; faint stars fade in over about 10 seconds while the view is steady (implant research
  section 2: about 3.5 magnitudes from efficiency and time). It teaches signal and noise with no
  words needed.
- **Night vision is colourless to the naked eye.** Faint light is seen by rods, so the naked-eye
  Milky Way is grey-white and only sensors show its colour (a tier 0 touch, if the HDR eye model
  does not already do it).
- **Power and heat.** Implants draw from a worn power pack (a Lepton-class thermal camera is about
  150 mW; an active implant's surface may run at most 2 degrees C above body temperature); cryocoolers do not fit, so the faint
  thermal and far-infrared sky stays a linked-instrument view.
- **The crew array** (co-op). Crew whose implants link form one radio or millimetre dish as wide as
  their spread: the view sharpens as they move apart (about 720 m for naked-eye sharpness at 21 cm,
  3.6 m at 1 mm), computed on each machine from positions the game already streams. Only bright
  sources (the Sun, Jupiter, the hydrogen glow). A real technique (LOFAR's fields of dipoles).
- **Linked instruments.** The ship's telescopes (`data/astronomy_tools.ron`) and satellites give any
  band at any sharpness they reach, with real light-time delay for distant ones. The object cards'
  close-ups are, in the game, what the ship's telescope sees.

### 10.4 Modes (the dual-mode rule)

- **Simplified**: named views (Eye, Night, Heat, Radio, Microwave, Infrared, Ultraviolet, X-ray,
  Gamma) offered wherever the place lets that band through, with no implants, power or openings to
  manage.
- **Realistic**: the full ladder: what you have fitted, its openings, its power, the place.
- **Hardcore**: as Realistic, with implants as your own kit, the respawn design's one device (crew
  issue in Simplified and Realistic, your own kit in Hardcore, respawn-and-revival 1.3).
- **A plain toggle** for development and accessibility, "Show every band without gear" (draft),
  like the gas overlay's toggle (fire-props section 6, answer 1). Where the place would block the
  band, the view still says so ("Shown by the toggle: no X-rays reach Earth's ground", draft), so
  the toggle never teaches a falsehood.

### 10.5 Survival senses beyond the sky

His reason for the premise: "incase we're going somewhere we've never gone and our normal human
bodies are too weak to survive". Built first, in the implant research's order, each reading a
system that holds the real state (never inventing its own):

| Sense | Why people miss it | Reads | What it shows |
|---|---|---|---|
| Radiation dose and the flare alarm | nothing is felt until sickness | a space-weather event source (new, data-driven) and the place's shielding | dose rate and total; "the Sun flashed: get to shelter" when flare X-rays arrive, 8.3 minutes after the flare, before the protons (10 minutes to hours) |
| Carbon monoxide, low oxygen, carbon dioxide, hydrogen sulphide | colourless, odourless, or smell fails exactly when it matters | the room-air values of the fire-props design | parts per million and percentages against the real danger lines (NIOSH, OSHA) |
| Pressure and leaks | ears feel change, not level | the hull and suit pressure state | pressure, rate of change, and the direction of a leak's ultrasonic hiss |
| Ultraviolet dose | sunburn shows hours later | the place (Mars: ultraviolet C reaches the ground) | ultraviolet index and dose |
| Heat and cold strain | skin reads the surface, not the core | vitals | core temperature, strain |
| Magnetic field | no human sense | the planet's field (none on Mars or the Moon) | heading; "no field here" where there is none |
| Infrasound and ultrasound | outside hearing | weather, geology, machines | distant storms, eruptions, failing bearings |
| Sound on thin-air worlds | Mars sound is weak and travels at two speeds about 10 m/s apart below and above 240 Hz | the place | amplified sound, the two speeds kept |
| The body itself | fatigue hides hypoxia | vitals | blood oxygen, sugar, pressure, core temperature |
| Ground composition | invisible | geology and mining data | water ice and ores under your feet on airless worlds (gamma and neutron spectrometers) |

### 10.6 The sky from a moving ship

The fleet cruises at a few per cent of light speed (game-setting 3.1). At 0.05 of light speed the
real sky changes (computed): stars crowd forward by up to 2.9 degrees (aberration), the sky ahead is
blueshifted by 5.1% and behind redshifted, and the Big Bang's glow becomes a 136 mK hot spot ahead,
forty times the 3.36 mK the Sun's own motion makes. A per-vertex transform in the star and tile
shaders, almost free, and a lesson nobody forgets.

### 10.7 What physics forbids: the magic candidates

From the implant research, section 9, each forbidden at body size by a named law: a sharp radio,
microwave or far-infrared picture from one person (diffraction); zoom past what the opening allows
(diffraction); seeing through a wall with nothing shining through it; seeing what gives off and
reflects nothing; seeing a distant star as it is now (relativity); sensing neutrinos, gravitational
waves or dark matter with a body; seeing TeV gamma-ray air flashes by eye; a compass with no field;
instant senses between stars; sensing thoughts at a distance. **Not built until he answers the magic
question** (section 17); if any is ever built, it carries the MAGIC marks of respawn-and-revival 4.5.

---

## 11. The real-life side: the Maps page as an astronomy tool

The app's pages are real life ([two-realities.md](two-realities.md)), so the Maps page's Night Sky
shows what real instruments saw, with no implant fiction:

- **A band picker named by instrument and year** ("Far infrared: AKARI, 2006 to 2007", draft), with
  the same legends, gaps and honest resolution as the game, and a plain answer to "why can't we
  see this from the ground?" ("Earth's air absorbs X-rays; this map was made from orbit by ROSAT",
  draft).
- **The chemistry view and the pick tool**, the object and constellation cards, the cultures, the
  star portraits: the same data and the same widgets as the game.
- **Real gear instead of implants**: what your own eyes, binoculars and a small telescope show
  (limiting magnitudes about 6, 9 to 10 and 13 to 14, estimate), the real-life mirror of the
  implant ladder.
- **Tonight from where I am** (a later rung): the horizon and the sky now for a place the person
  chooses; the location stays on the device and is never sent anywhere (safe by default). A light
  pollution layer needs its own licence finding first.
- **Debts it retires**: the Night Sky takes a star's name on hover from `data/stars-catalog.json`
  while its stars and figures, and the game's, come from HYG (2026-12-25; until then all of it did);
  both should read one catalogue.

---

## 12. The website mirror and the downloads

### 12.1 The web Sky view

- **A Sky view on the web Maps page**, the mirror of the native Night Sky (today the web has none:
  a parity gap), drawn by our own small WebGL2 HiPS drawer that ports the native shader, reading
  the same data files (figures, objects, cultures, layers) as native. The hand-typed star list in
  `web/pages/maps-app.js` goes (infinite-of-x).
- **It loads the way he asked in (d)**: the 12 order-0 tiles (or the standard's whole-sky preview)
  paint the whole sky in the first second; finer tiles arrive only where the person looks. Web
  tiles are 8-bit pictures of each layer (small), coloured by the shader's colour map so the legend
  and colour map match native; the pick tool fetches the FITS tile for real values.
- **The same highlight and cards**: hover shows a name, a click or the held key opens the card;
  the RGB cycle uses the web's `channeling` stops; reduced motion and the theme's animation switch
  stop it.
- **Hardware said plainly**: a browser without WebGL2 gets a still picture and the words "Your
  browser cannot draw the full sky (it needs WebGL 2); here is a still picture" (draft).
- **The website background** keeps its ladder, regenerated from the same glow bake.

### 12.2 The downloads page: "Sky pictures"

On `https://united-humanity.us/download#sky` (proposed), one entry per layer:

- What it shows in plain words, the instrument and its years, the finest detail.
- **Pictures at every honest size**: equirectangular PNG in equatorial J2000 (the format
  planetarium software and wallpapers use), 2K, 4K, 8K and 16K wide **only up to the data's own
  detail**, with "this map's finest detail is about 1 degree; larger copies would add no detail"
  (draft) where it applies. This is the "max res images" of his question (a).
- **The HiPS folder as one zip**, for Aladin, Stellarium and other astronomy software, with an
  "open in Aladin Lite" link.
- **Close-up packs** per showpiece.
- The size of every file beside its link; its licence and credit line verbatim; a `CREDITS.txt`
  inside every zip.
- Entries that cannot be offered say why (ESA's terms; waiting for a team's answer).

### 12.3 Where the files live

- **Large single files and zips**: GitHub release assets under a non-`v` tag (proposed
  `assets-sky-1`, always `--latest=false`), as the star and glow tiers already are: free CDN, no
  CI triggered.
- **Tiles the website shows**: unpacked from those assets into `/sky/<layer>/` on the server by a
  server recipe (standing permission for safe server work), served by nginx; nothing tile-sized goes
  into git. Order 0 to 2 of every green layer is about 100 to 300 MB on disk (estimate); a visitor
  viewing one band at screen size loads about 30 to 60 tiles, roughly 1 to 4 MB (estimate).
- **In the app**: optional pack downloads in Settings > Graphics (and from the band picker), each
  with its size, video memory and licence shown before the person chooses, from the same release
  assets; checked for exact size and tile count after download, as the glow tier is.

---

## 13. Data shapes

### 13.1 Files and fields

All under `data/`, hot-reloadable, RON unless noted. Names are proposals.

| File | One row is | Key fields |
|---|---|---|
| `data/sky/bands.ron` | a band | id, name and hint keys, glossary term, wavelength or energy range, what it shows (key) |
| `data/sky/layers/<id>.ron` | a sky layer (one survey, one quantity) | band, ingredient, quantity and unit, frame (equatorial or galactic), source (survey, publisher, version, address, date read), licence id and colour, credit line (verbatim), status and reason, finest detail (arcmin), coverage (whole, or a MOC file), pack name, orders available, tile format (FITS, PNG, JPEG), value scale (linear, log, asinh) and range, default colour map, tracer note key, modelled flag, real-life label key (instrument and years), minimum sense (game), download bytes per detail level, build script |
| `data/sky/packs.ron` | an installable pack | id, layers, detail level, release-asset address, exact bytes, tile count, licence file (replaces the hard-coded `StarCatalogTier` enum: star catalogues become pack rows too) |
| `data/sky/colormaps/*.ron` | a colour map | id, name key, stops, colour-blind-safe flag; `element_palettes.ron` holds real and Hubble element colours |
| `data/sky/ingredients.ron` | an ingredient | id, name key, glossary term, layers that measure it, plain note key, conversion factor with its source and "estimate" flag |
| `data/sky/objects/<family>.ron` | a famous object | id, catalogue ids, name key, kind, position (f64 degrees), ellipse (axes, angle) or outlines per band, magnitudes, distance with uncertainty and source, true size, constellation, fame rank, minimum sense, close-up ids, lore id, source and licence tag |
| `data/sky/closeups/<id>.ron` | an object's close-up set | layers (element or band, wavelength, instrument, date, credit verbatim, licence, pack), the published picture and its credit, placement (coverage map) |
| `data/sky/cultures/<id>/culture.ron` | a sky culture | own name, region, era, living or historical, licence, credit, sources, restrictions (names-only, deceased), story seasons, approval record (living cultures) |
| `data/sky/cultures/<id>/figures.ron` | a figure | id, lines as pairs of Hipparcos numbers (names kept beside them for reading), IAU constellation it sits in, lore id |
| `data/sky/cultures/<id>/lore/<figure>.<lang>.json` | a figure's text in one language | story, how to find it, science note (text fields only) |
| `data/sky/boundaries/iau_1930.ron` | an IAU boundary | constellation, vertices (J2000), source (needs its own licence finding: the 1930 publication, the machine-readable copy) |
| `data/sky/stars/spectral_types.ron` | a spectral class | temperature, typical gravity, source (needs a finding) |
| `data/sky/stars/resolved.ron` | a star imaged as a disc | Hipparcos number, measured diameter and source, photographs with credits |
| `data/senses/senses.ron` | a sense | id, band or hazard, tier, hardware (implant, worn, linked), opening (m), detail formula, sensitivity, power and heat, places it works, what it shows (layer, readout, tone, touch), Simplified view id, toggle id, evidence and physics labels, sources |
| `data/senses/implants.ron` | an implant item | slot (eyes, ears, skin, cortex link, power pack), senses it grants, power, heat, tier, crew issue or own kit, cost |
| `data/senses/places.ron` | a place | id (Earth ground, Mars ground, Moon, near-Earth space, deep space, inside a hull, behind a window), transmission per band, magnetic field, sound speeds, ultraviolet and radiation levels with sources |
| `data/gui/sky_detail.json` | a "Sky detail" graphics level | tile pool size, maximum order, words for what it changes and its memory (the `bounced_light_detail.json` pattern) |

**The constellations file moves**: `data/constellations.json` becomes the western culture's
`figures.ron` plus lore files (a format change made outright, before v1.0), and its `objects` text
becomes links to object rows.

### 13.2 How a modder adds things

- **A band layer**: make a HiPS of any map (our build script or any HiPS generator), put it in a
  pack folder, write one `layers/<id>.ron`. It appears in the band picker, the legend, the
  downloads list and the Credits page with no code.
- **An object**: a row in a family file (or a new family file); a close-up is a `closeups/<id>.ron`
  plus its tiles.
- **A culture**: a folder with `culture.ron`, `figures.ron` and lore files. A living culture also
  needs its approval record, or the lint refuses it.
- **A sense**: a row in `senses.ron` and an implant item that grants it. A new world: a row in
  `places.ron`.

### 13.3 Debts this plan retires

The hard-coded `StarCatalogTier` enum (tiers as code); three star-colour rules; the Maps page's
second star list; the web's hand-typed star list; the missing web Night Sky; the uncredited
GeoJSON; the Gaia credit wording.

---

## 14. Budgets

Per CLAUDE.md: per-frame milliseconds and video memory per effect, stated before building. The
target is his display, 2560 x 1440 at 120 fps (8.3 ms a frame), on his RTX 4070. These are budgets
to measure against with `HUMANITY_FRAME_COSTS=1`, not measurements; rung 0 measures today's sky first.
On a low-end integrated GPU expect about four times the GPU figures (estimate), which is why "Sky
detail" and the layer count are settings.

| Effect | CPU per frame | GPU per frame | Video memory | Network |
|---|---|---|---|---|
| Constellation highlight (pick, lines of one figure) | 0.05 ms | 0.05 ms | none extra | none |
| Star portraits, simple (up to 40 stars, while held) | 0.02 ms | 0.1 ms | none extra | none |
| Star portraits, full (moving cells, spin) | 0.02 ms | 0.3 ms | none extra | none |
| Object markers (culled by HEALPix cell, about 15,000 objects, estimate) | 0.1 ms | 0.05 ms | under 1 MB | none |
| One band layer (visible-tile query, patches, one sample and a colour map per pixel) | 0.02 ms | 0.15 ms | the pool: 64, 128 or 256 tiles at 0.5 MiB (one value) or 1 MiB (colour): 32 to 256 MiB by level | none |
| Chemistry view, up to four layers in one pass | 0.05 ms | 0.3 ms | four pools | none |
| Tile uploads (decoded on worker threads) | at most 2 MiB a frame | | | none |
| Pick tool | on click only | | | none |
| Close-ups (in view) | 0.02 ms | 0.2 ms | 64 MiB pool | none |
| Sense blur (coarser order: free; widest beams) | | 0.1 ms | none | none |
| Crew array (baseline from positions) | 0.01 ms | | | a "joined" flag of a few bytes; positions already stream |
| Moving-ship aberration (per vertex) | | about 0 | none | none |
| Survival readouts | 0.05 ms each | | | hazards are gameplay state, synced at a low rate; the readouts are local |

**Against today** (computed): the Standard glow texture takes 128 MiB and the Ultra 512 MiB. The
tile pool at "High" (128 colour tiles) takes 128 MiB and stays sharp to order 3 and beyond when the
view zooms; a whole-sky view needs only about 30 to 60 tiles at screen resolution (Appendix A).
Everything is drawn on each machine; nothing cosmetic is networked.

**Download sizes in the default install** (estimate): the glow HiPS at orders 0 to 2, about 10 to 15
MB (replacing the 24.9 MB 8K PNG); the object families, about 2 to 4 MB; the green band layers at
order 0 to 1, under 10 MB each. Everything else is an optional pack, asked first.

---

## 15. Rungs in build order

Each rung is a piece of the final architecture, not a throwaway; each lists its budget, its
download and what it needs from him. Native first; the web mirrors in the same or the next rung.

**Rung 0: records, baseline, letters.** Correct the Gaia row in `data/credits.ron` to ESA's current
terms; add ESA/Gaia/DPAC credit to the website background; delete `data/constellations.geojson`
(the KISS pass proposed it; nothing reads it) unless he says keep; measure today's sky passes (frame
cost, video memory) as the baseline; draft the permission emails (question 1). Budget: none. Needs:
who sends the emails.

**Rung 1: the "Sky pictures" list.** The download page's section with today's three pictures, their
sizes, terms and credits; the answer to his URL question. Budget: none in the app. Download: none
new. Needs: question 9 (how to list the Gaia-derived 16K meanwhile).

**Rung 2: the held-key constellation highlight.** The `sky_highlight` binding (hold or toggle, the
HUD button), the figure pick, RGB lines through `channeling_color`, swollen stars as simple coloured
discs, the card from today's myth, season, key stars and objects (moved to lore files and i18n
keys: the western culture's folder of section 13 starts here), the same card on the Maps page by
click. Budget: CPU 0.05 ms, GPU 0.05 ms, no memory.
Download: none. Needs: nothing.

**Rung 3: true star colour and simple portraits.** One temperature-to-colour function replacing
`ci_to_rgb`, `spectral_color` and the web's hex colours; temperature and radius derived at load
from HYG; portraits with true colour, darker edge and relative size in the highlight; the star card
with its Sun lineup. Budget: GPU 0.1 ms while held; a few ms at load. Download: none. Needs: nothing.

**Rung 4: famous objects.** The build script and family files (OpenNGC, Sharpless, Lynds, Barnard,
Caldwell, structures, showpieces); markers by default with the density choice; the trigger (look
and interact, click, the objects-in-view list); the object card with picture, facts, lore and
credits; a picture pack per family (asked first). Budget: CPU 0.1 ms, GPU 0.05 ms; card picture up
to 64 MB while open. Download: object data about 2 to 4 MB shipped; picture packs about 50 to 200 MB
each (estimate), optional. Needs: yes to the picture packs.

**Rung 5: the tile engine.** The native HiPS renderer (tile pool, worker decode, upload budget,
reuse switch obeyed), the "Sky detail" setting as data with its memory in words, the glow baked
straight into HEALPix tiles from ATHYG, and the equirectangular glow textures retired (the Ultra glow
comes back as a deeper order only if ESA allows). Budget: GPU 0.15 ms per layer; pool 64 to 256
MiB by level against today's 128 or 512 MiB. Download: the glow HiPS about 10 to 15 MB at orders 0 to
2 shipped, order 3 an optional pack. Needs: nothing (it replaces a shipped feature outright, which
the no-compatibility rule allows; say so in the release notes).

**Rung 6: the web Sky view and HiPS downloads.** The web Maps page's Sky view (our WebGL2 drawer,
the highlight, the objects, the cards); the tiles on the server under `/sky/`; the downloads list
gains the glow's HiPS zip and every honest size. Budget: the first whole-sky picture within about a
second on a phone (estimate), web GPU under 4 ms a frame on his phone (target). Download: per
visitor, a few MB per band viewed. Needs: nothing (server work is a standing permission).

**Rung 7: the green band layers.** WMAP (K band, synchrotron, ILC), AKARI's four far-infrared bands,
FIRAS lines, GALEX diffuse, GLEAM-300, Swift BAT points, Fermi LAT bands, COMPTEL aluminium-26;
the band picker (instrument names on the Maps page, Simplified views and the toggle in the game),
colour maps, legends, gaps, honest detail; stars in each band, modelled from temperature. Budget:
GPU 0.15 ms per shown layer, its pool. Download: source data on the build machine (AKARI about 4 x
770 MB, Fermi photon files unread), shipped packs from under 10 MB (WMAP) to about 130 MB per AKARI
band at order 2 (order 3 an extra pack). Needs: yes to each source download and each pack size.

**Rung 8: "what is this made of".** The ingredients view over the installed layers, the pick tool,
and the SPHEREx DR1 cube as a HiPS cube with the spectrum at a point. Budget: up to four layers in
one pass, GPU 0.3 ms. Download: SPHEREx unread (its Explanatory Supplement must be read first).
Needs: yes to the SPHEREx download once sized.

**Rung 9: element close-ups.** The Pillars from ESA/Hubble's three 1995 frames, then the MAST
compositing script for the showpieces and Chandra's X-ray pictures, as partial HiPS placed in the
sky; element colours real by default with the Hubble palette as an option. Budget: GPU 0.2 ms in
view, a 64 MiB pool. Download: about 19 MB for the first three frames; about 10 to 100 MB per
showpiece pack (estimate). Needs: questions 7 and 8; yes to the MAST downloads.

**Rung 10: the layers waiting for permission.** As each answer arrives its row's status changes
from pending to ship: Haslam, HI4PI (with the velocity slider through the Galaxy's turning), Dame's
CO, Finkbeiner's H-alpha and WHAM, ROSAT and eROSITA (with its oxygen band), the IAC PAH maps,
Meisner's WISE 12 micrometre map, SHASSA and MDW as detail. Budget: as rung 7; a cube adds one
sample. Download: HI4PI cubes tens of GB on the build machine (unread); shipped cube packs perhaps
hundreds of MB (estimate). Needs: the emails sent; yes to each download.

**Rung 11: full star portraits.** Moving surface cells sized by scale height, spin and gravity
darkening, spots, variability, the resolved-disc photographs, colour from model spectra (a licence
finding on the model spectra library first). Budget: GPU 0.3 ms while held. Download: a photo pack
of about 10 to 20 MB (estimate). Needs: nothing.

**Rung 12: sky cultures.** Figures by Hipparcos number, the culture picker, the IAU boundaries (after
their finding), the CC BY-SA historical cultures with credits; then living cultures only after
contact and approval, with their seasons and modes. Budget: negligible. Download: kilobytes to a
few MB. Needs: questions 5 and 6.

**Rung 13: the senses ladder.** Senses, implants and places as data; implant slots; the band picker
greying by place with reasons; diffraction by order choice; hold still to see fainter; the power
pack; Simplified views, Realistic ladder, Hardcore own kit; respawn's handling of implants as he
decides. Budget: as section 14. Network: fitted implants as part of the player's state, on change.
Needs: questions 3 and 4.

**Rung 14: survival senses.** In the research's order: dose and the flare alarm (with a
data-driven space-weather source), the four gases (reading the fire-props room air), pressure and
leaks, ultraviolet dose, heat strain, the body's alarms; then magnetic, infrasound and ultrasound,
Mars sound, ground composition. Each waits for the system it reads. Budget: 0.05 ms per readout.
Needs: nothing beyond question 3.

**Rung 15: crew arrays and linked instruments.** The co-op radio dish from crew spread; the ship's
telescopes and satellites as linked views with light-time delay. Budget: CPU 0.01 ms. Network: a
"joined" flag. Needs: nothing.

**Rung 16: the sky from a moving ship.** Aberration, Doppler colour and the Big Bang glow's hot spot
at the fleet's speed; figures that distort after a jump. Budget: about 0. Needs: nothing.

**Rung 17: tonight from where I am.** The Maps page's horizon and real-time sky for a chosen place,
on the device only; real gear tiers; light pollution after its finding. Budget: as the Maps page.
Needs: nothing.

**Rung 18: forbidden senses as magic.** Only if he chooses a magic option that admits them, marked
MAGIC wherever they appear. Needs: his magic answer.

**If ESA allows Gaia**, two rungs return: the glow at order 3 and beyond from Gaia's 25 million
stars, and portraits at scale from Gaia DR3's temperatures, radii and spins.

---

## 16. Checks (how each rung proves itself)

- **Positive controls first** (the house lesson on checks that cannot fail): the tile engine's
  first test draws the old equirectangular glow and the new HiPS glow side by side at the Galactic
  centre and fails when one is deliberately shifted.
- **Tile math** against known directions (the Galactic centre, the poles, a tile corner), with
  `cdshealpix` checked against hand-worked cases; the Galactic-to-equatorial rotation locked.
- **One colour fixture** shared by the native function and the web's port.
- **Lints**: every layer, close-up and culture row has a licence and a credit; no red layer in
  `data/`; no living culture without an approval record; every lore file names its sources; every
  pack row's bytes and tile count match its release asset.
- **Snapshots and vantages**: a vantage facing Orion with the highlight held; a snapshot of each card;
  a band-picker snapshot from Earth's ground showing X-ray greyed with its reason.
- **The reuse switch**: a rig run with `HUMANITY_NO_REUSE=1` draws the same sky (slower).
- **Frame costs** per rung with `HUMANITY_FRAME_COSTS=1`, against section 14.

---

## 17. Where this meets the open questions (stated, not decided)

1. **Respawn and body mods.** The setting's table says implants are "Gone. They were added to the
   body, not born in the genes" ([game-setting-and-intro.md](game-setting-and-intro.md) 2.4). If
   implants are what keep a person alive somewhere new, a respawned body wakes without its
   radiation and gas senses. The respawn design's device, "the modes differ by what the fleet issues
   you, never by physics" ([respawn-and-revival.md](respawn-and-revival.md) 1.3), offers a frame:
   crew issue could refit a standard set at the respawner. Question 3. **Decided 2026-12-08**:
   the standard set is refitted in every new body, and specialty implants are lost (the setting
   table now says so, game-setting 2.4).
2. **What "evolved" means.** The same table keeps what is "born in the genes". Heritable tier 1
   traits would survive respawn; "genetic modifications" are listed as lost. One sentence of setting
   decides which. Question 4. **Decided 2026-12-08**: evolved traits are in the genes, so a new
   body has them, and gene modification is offered on top.
3. **The lifeline and implants.** A mind on brain and lifeline at once suggests something in the
   body that links to it; if an implant carries it, that part is made up too, and the Library's
   "What is made up in this game" page should say so (game-setting 2.5).
4. **Magic's place.** His words: "For things impossible with technology we can use magic". The
   respawn design's options M1 to M4 are open (respawn-and-revival 4.2, recommendation M2 with M3
   and M4, not decided). The forbidden list (10.7) is exactly where magic would land: under M2 as a
   rare device nobody aboard understands, under M3 only in worlds with magic on, under M4 only in
   the Arena and play halls. The physics-sound senses never need it. His idea for the list, 2026-12-08,
   quoted exactly: "What if we justify it as the data in being piped in via AI neural implants? Like
   the neuralink but, a century of R&D." The rule proposed to him in reply (his confirmation
   pending, so not adopted): the implant is the display, and it can show you anything a real
   instrument somewhere measured and sent to you no faster than light. That moves most of the
   list into tier 3 (linked: a ship, satellite or crew array measures, the implant shows); only
   what no instrument can measure at all, or what would have to arrive faster than light, stays
   magic.
5. **Two realities.** Whatever the game shows as a real sense stays true; the app's pages never
   mention implants.
6. **The vision filters already planned** ([universe-scale.md](universe-scale.md), "Vision filters
   (naked-eye vs enhanced)") become this design's senses ladder; that line should point here when
   this is adopted.

---

## 18. Questions for the operator

Each in plain words, with a recommendation and what each answer changes.

1. **Who sends the permission emails?** **Answered 2026-12-08**: "Yes, let's at least get them
   written. I'll send them when I feel appropriate." Fifteen drafts are in
   [the permission requests](../outreach/permission-requests/2026-12-08-sky-data.md); he sends
   them from his own address when he chooses. The question as it was put: About a dozen short requests turn the yellow and orange
   layers green: M. Remazeilles (Haslam 408 MHz, 2014 reprocessing), the HI4PI team, T. Dame (CO),
   D. Finkbeiner (H-alpha), Las Cumbres Observatory (SHASSA), the WHAM team, MPE (ROSAT and
   eROSITA), the IAC (PAH maps), A. Meisner (WISE 12 micrometres), the MDW survey (Columbia), MAST (FIMS/SPEAR), astronexus
   (ATHYG and Gaia), and ESA (your Gaia draft; Planck could ride in it). **Recommended:** an agent
   drafts each, you send them from your own address, because teams answer a person and the
   permission should name the project's owner. Each yes moves one layer from "waiting" to
   "shipped" by changing one data row; each no is written on screen where that band would be.
2. **The downloads.** Nothing has been downloaded. On the build machine: AKARI about 3.1 GB (four
   bands), HI4PI 577 MB plus velocity cubes of tens of GB (size unread), SPHEREx and Fermi unread,
   MAST close-ups tens to hundreds of MB each; WISE tiles (terabytes) are not planned. In the app,
   optional packs from under 10 MB to about 540 MB per layer at full detail (estimate), each asked
   with its exact size. **Recommended:** yes in rung order, each asked at its rung with its read
   size, source data on a data drive rather than C:. Saying no to one only removes that layer.
3. **Implants: standard kit refitted in every body, or not?** **Answered 2026-12-08**: "Agreed.
   Specialty implants could be lost. Like an alien implant that was found while on mission." So
   the recommendation below is the rule, and rare finds (an alien implant found on a mission) are
   specialty implants, lost with the body. The question as it was put: **Recommended:** a standard crew
   implant set (dose and flare alarm, gases, pressure, the body's alarms, basic near infrared,
   thermal and ultraviolet) refitted by the respawner as crew issue in Simplified and Realistic;
   advanced implants (X-ray eye, millimetre horn, array link) are your own kit, lost at respawn and
   refitted at their cost; Hardcore keeps everything as your own kit. Yes means a respawned player is
   never blind to radiation, and the setting's "Gone" line gains "except crew issue, refitted at the
   respawner". No means every respawn starts at tier 1 until refitted.
4. **What does "evolved" mean?** **Answered 2026-12-08**: "Yes. With the option to gene modify
   to adjust aspects genes can." So evolved gifts are in the genes and every new body has them,
   and gene modification is offered for what genes control. The setting's table still lists
   genetic modifications among the body mods a new body does not have (game-setting 2.4), so a
   modification is lost with its body unless he says otherwise; whether one made to the genes
   the fleet grows you from should carry over is left for him. The question as it was put: **Recommended:** evolved gifts are in the genes (sharper sight, a
   fourth colour cone, thin-air and breath-hold genes), so a new body has them, like your look;
   implants are added and follow question 3. The alternative, "evolved" as added changes, makes
   every gift lost at respawn.
5. **Whose constellation figures?** Ours (today's, written by the project), or a licensed set
   (Stellarium's "western", CC BY-SA, or the IAU and Sky & Telescope charts, CC BY 3.0).
   **Recommended:** keep ours as the default, labelled "one convention", and add the licensed sets
   as cultures to switch to. Choosing a licensed set as the default means carrying its credit and
   share-alike on the figures.
6. **Living Indigenous cultures and seasonal stories.** (He asked what this meant, 2026-12-08.
   In plain words: some of the sky cultures Stellarium carries, such as the Navajo (Dine), Maori,
   Inuit and Hawaiian ones, belong to peoples who still keep and teach that sky knowledge today.
   Their own astronomers ask that it be shared only with permission, that some stories be told
   only in their season (Dine winter stories "from late September to mid-March"), and that some
   knowledge be kept for certain people; the sky-cultures finding quotes them. A free licence on
   the file is not that permission.) **Recommended:** show them only after
   writing to the keepers each Stellarium description names and receiving approval; offer "names and
   figures only"; hold a story out of season and say so ("This story is told in winter", draft).
   Until then the screen says why they are missing. The alternative, never showing them, loses
   their knowledge for everyone; showing them without asking breaks the protocols their own
   astronomers wrote.
7. **Element colours.** **Recommended:** real glow colours by default (hydrogen deep red, oxygen
   teal), the famous Hubble palette as a named option with one sentence saying it is a convention.
   The reverse would match the pictures people know, and teach the wrong colours.
8. **The oxygen and sulphur gap.** No whole-sky map of [O III] or [S II] exists. **Recommended:**
   show them only on objects really imaged in those lines. The alternative models them from
   hydrogen with an assumed ratio and labels the result "modelled" everywhere it appears.
9. **Gaia meanwhile.** Until ESA answers, should the Gaia-derived 16K picture and the website
   background stay up with ESA's terms stated (free for non-commercial use with credit), or come
   down? **Recommended:** stay up with the terms and credit stated, and build everything new from
   ATHYG. Coming down means the website background is regenerated from the 8K glow.
10. **ESA's non-commercial layers (Planck, INTEGRAL).** **Recommended:** leave them out until ESA
    answers, and ask about them in the Gaia email. The alternative is an optional download carrying
    ESA's terms, never inside `data/`.
11. **Hosting the website's tiles.** **Recommended:** serve the web Sky view's tiles from the
    existing server (about 100 to 300 MB of disk, estimate) and keep large files on GitHub's release
    assets. If traffic ever grows, only the website's sky viewer is affected; the app never depends
    on the server for its sky.
12. **The highlight's key.** **Recommended:** hold N by default (free today), toggle as a setting,
    rebindable. Any other free key changes only the default.

---

## Appendix A. Computations

- **HEALPix pixel size**: a map of Nside N has 12 N^2 equal pixels over 4 pi steradians, so a pixel
  is about sqrt(pi/3)/N radians wide. With 512-pixel tiles, order k has Nside 2^(k+9): order 0,
  Nside 512, 6.87 arcmin; order 1, 3.44; order 2, 1.72; order 3, 0.86; order 4, 0.43; each further
  order halves it, so order 12 is about 0.1 arcsec.
- **Tile counts and sizes**: order k has 12 x 4^k tiles of 512 x 512 = 262,144 pixels. At 2 bytes a
  pixel: order 0, 6.3 MB; 1, 25.2 MB; 2, 100.7 MB; 3, 402.7 MB; 4, 1.61 GB. Orders 0 to 3 together:
  about 535 MB.
- **A close-up field**: 10 x 10 arcmin is 0.0278 square degrees; an order-12 tile covers 41,253 /
  (12 x 4^12) = 0.000205 square degrees, so about 136 tiles, about 180 with the coarser orders above.
- **Tiles in view**: a 2560 x 1440 screen is 3.7 million pixels, about 14 tiles' worth at matching
  resolution; allowing for partly visible tiles and a margin, about 30 to 60 tiles per layer at any
  zoom.
- **Equirectangular efficiency**: an equirectangular image of the sphere stores its area in a
  rectangle of pi x 2 pi against the sphere's 4 pi, an efficiency of 2/pi, about 64%.
- **Video memory**: an 8192 x 4096 RGBA8 texture is 128 MiB; 16384 x 8192 is 512 MiB. A 512 x 512
  tile is 0.5 MiB at 2 bytes a pixel (one value) and 1 MiB at 4 bytes (colour).
- **Moving at 0.05 of light speed**: aberration at 90 degrees, cos(theta') = beta, so theta' = 87.13
  degrees, a 2.87 degree shift; Doppler factor ahead sqrt((1 + beta)/(1 - beta)) = 1.0513; the Big
  Bang glow's dipole about T x beta = 2.72548 K x 0.05 = 136 mK, against 3.36 mK from the Sun's
  369.82 km/s (implant research, [S17]).

## Appendix B. Sources read for this plan (2026-12-08)

Beyond the research files linked at the top:

- Fernique and others, *A&A* 578, A114 (2015), arXiv:1505.02291, abstract page (submitted 9 May
  2015): the HiPS quotation in section 3.1.
- `https://github.com/cds-astro/aladin-lite` (repository page): "Aladin Lite is currently licensed
  under LGPL-3.0-or-later"; "An astronomical HiPS visualizer in the browser"; "Rust/WebGL2 new
  rendering engine". No release date shown.
- `https://github.com/cds-astro/cds-healpix-rust` (repository page): "Apache-2.0, MIT licenses
  found", "at your option"; "CDS implementation of the HEALPix tesselation in Rust and modules to
  generate libraries in WebAssembly, Python, ...".
- `https://github.com/WorldWideTelescope/wwt-webgl-engine` (repository page): "The WWT code is
  licensed under the MIT License"; HiPS not mentioned on the page.
- `https://github.com/Stellarium/stellarium-web-engine` (repository page): a `LICENSE-AGPL-3.0.txt`
  file; "HiPS surveys rendering".
- Not read: `ivoa.net` (its robots file disallows all crawlers), so the HiPS 1.0 standard's own text
  and its date are from memory, marked (m); `aladin.cds.unistra.fr/hips/` (404 on the day).

Not legal advice: the licence verdicts are the research's readings of public pages, dated
2026-12-08.

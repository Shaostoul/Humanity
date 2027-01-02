# Third-party data and licences

HumanityOS ships real-world measurements, not invented ones. Some of the sources
carry obligations. This file records them for anyone redistributing the repo or a
release bundle; the in-app **Settings > Credits** page shows the same list to
players, generated from `data/credits.ron`. The project's OWN work is mapped folder by folder in
[`LICENSING.md`](LICENSING.md) (code AGPL-3.0-or-later, Library and docs CC BY-SA 4.0, data CC0);
this file is about other people's.

If you add a data source, add a row to `data/credits.ron` in the same commit. A
unit test (`crates/humanity-core/src/credits.rs`) fails if a source marked `attribution_required`
does not name a surface where its notice is actually shown.

## OpenStreetMap - the one with real obligations

The whole-Earth map packs, `data/maps/packs/*.hmpack` (HOSMPAK1, built by our own
builder, `just map-packs`, from Geofabrik's OpenStreetMap extracts), carry
OpenStreetMap's coastlines, water, roads and building footprints in their
`osm_water`, `osm_ways` and `osm_buildings` layers. The app ships the packs around
home (Silverdale and Seattle Center). The packs' other layers are NOT OpenStreetMap
data and are never edited with it in the file (below under "Heights and land cover").

**Map data (c) OpenStreetMap contributors, ODbL 1.0**
<https://www.openstreetmap.org/copyright>

ODbL creates **two separate obligations**, and it is easy to satisfy one and
believe you are done:

1. **The rendered view is a Produced Work.** Anything that DRAWS this data must
   show the credit where the drawing is shown. In this repo that means the Maps
   planet view footer and the in-world credit line, both of which take their text
   from `credits::OSM_NOTICE`. A credit that lives only in this file does NOT
   discharge this - which was exactly the state of the in-world view before
   v0.1226, where the notice went to a log line and the debug console and no
   player ever saw it. Since 2026-11-09 the in-world line is drawn by its own
   layer (`src/gui/map_credit.rs`), not inside the HUD, so it also shows in the
   construction editor, in the showroom and with the HUD turned off.
2. **The packs' OpenStreetMap layers are a Derivative Database.** They are an
   extracted, re-cut subset of OSM, so publicly distributing them means offering
   them under ODbL 1.0 as well. They are hereby offered under ODbL 1.0, and every
   pack says so itself: its manifest names each layer's source, snapshot date and
   licence, carries the ODbL notice and offer, and names where its format is
   specified (`crates/humanity-terrain/src/map_pack.rs`), so a pack passed on alone
   still carries the offer. If you redistribute a release bundle containing
   `data/maps/packs/`, you carry this obligation forward.

The application NEVER contacts OSM servers at runtime. Packs are built at
development time from downloaded extracts and committed (the home packs) or
published as release files.

This is a plain-language summary written by developers, not lawyers. Where it and
the ODbL text disagree, the licence governs.

## Heights and land cover (GEDTM30, NOAA ETOPO 2022, ESA WorldCover)

- **GEDTM30 v1.2** (OpenGeoHub) - the land heights (`land_h`) inside the map
  packs, 30 m bare earth. CC BY 4.0
  (<https://creativecommons.org/licenses/by/4.0/>), record
  <https://zenodo.org/records/18887460>. Credit: Land heights: GEDTM30 v1.2,
  Global Ensemble Digital Terrain Model (Ho, Hengl, Parente et al., OpenGeoHub,
  2026), CC BY 4.0. GEDTM30 is built partly from the Copernicus DEM, so until the
  finding's open question 1 is answered its notice travels too: © DLR e.V.
  2010-2014 and © Airbus Defence and Space GmbH 2014-2018 provided under
  COPERNICUS by the European Union and ESA; all rights reserved. The organisations
  in charge of the Copernicus programme by law or by delegation do not incur any
  liability for any use of the Copernicus WorldDEM-30.
- **NOAA ETOPO 2022** - Earth's shipped heights on land and under the sea
  (`data/planets/earth_heightmap.bin`, built by `examples/build_earth_grid.rs`),
  the connected-ocean mask derived from them (`earth_ocean_mask.bin`), the
  optional 15 arc-second tile tier, and the seabed layer (`sea_h`) of the map
  packs. NOAA's metadata: "NOAA waives any potential copyright and related rights
  in these data worldwide through the Creative Commons Zero 1.0 Universal Public
  Domain Dedication (CC0-1.0)." Nothing is owed; it is credited anyway, in the
  citation NOAA asks for: NOAA National Centers for Environmental Information.
  2022: ETOPO 2022 15 Arc-Second Global Relief Model. DOI: 10.25921/fd45-gt74.
- **ESA WorldCover 2021 v200** - the land cover layer (`cover`) of the map packs.
  CC BY 4.0, with the project's own credit line: © ESA WorldCover project 2021 /
  Contains modified Copernicus Sentinel data (2021) processed by ESA WorldCover
  consortium.

The region surveys (`data/maps/regions/*.dem.bin`, AWS Open Data Terrain Tiles)
that stood under Silverdale and Seattle Center until whole-Earth maps rung 2
(2026-11-09) are retired with the region files. All four sources are rows in
`data/credits.ron` (`gedtm30`, `copernicus_dem`, `noaa_etopo`, `esa_worldcover`);
the research behind them, quoted and dated, is
`docs/reference/findings/2026-11-08-whole-earth-map-data.md` (findings 12, 14, 16
and 21).

## NASA (public domain)

- **GIBS / Worldview** - live global cloud-cover imagery (MODIS cloud fraction).
  <https://worldview.earthdata.nasa.gov/>
- **Blue Marble** - Earth's surface colour grid.
  <https://visibleearth.nasa.gov/collection/1484/blue-marble>

NASA imagery is generally public domain and carries no attribution requirement.
It is credited anyway.

## Minor Planet Center orbits (the Maps page's asteroid belts)

`data/maps/belts.json` holds the orbits of 20,000 real minor planets (the main
belt, the Hildas, Jupiter's trojans, the Kuiper belt and beyond), derived by
`scripts/build-belts.js` from the Minor Planet Center's `MPCORB.DAT`
(downloaded 2026-10-21). It is **not** under the project's own licence: the MPC
asserts copyright in its data files, and the header of `MPCORB.DAT` lets
software include the data on three conditions, all met here:

- **the header ships with the data**: `data/maps/MPCORB-header.txt`, byte for
  byte as the MPC wrote it;
- **attribution to the Minor Planet Center**: on the Maps page wherever the
  belts are drawn (app and website), in `data/credits.ron` and here;
- **how to get updated copies**: <https://www.minorplanetcenter.org/iau/MPCORB/MPCORB.DAT>,
  updated daily; rerun `node scripts/build-belts.js` to refresh the file.

Every row keeps its `ref` and `computer` columns, which is how the header says
the people who computed each orbit are credited. The research behind this,
with the MPC's own words quoted and dated, is in
`docs/reference/findings/2026-10-21-mpc-orbit-data.md` (a reading of public
sources, not legal advice; it names the one message to the MPC that would
settle its two open points).

## Star catalogues - the second share-alike source

The app ships THREE star catalogues and lets the player choose between them in
Settings > Sky, so people on lesser hardware can pick a smaller one. Two of the
three come from astronexus and **both are CC BY-SA 4.0**, verified by fetching
the LICENSE file from each repository on 2026-09-07. Before v0.1300 this file,
`CREDITS.md`, `data/credits.ron` and `docs/design/maps-multi-scale.md` each gave
a different answer, and `credits.ron` recorded the licence as the placeholder
"See the ATHYG repository".

- **HYG database** (astronexus), **CC BY-SA 4.0** - the STANDARD ~120k-star
  catalogue that ships with the app and is what every player sees by default.
  `data/stars.csv` is this catalogue, and `data/stars.bin` is built from it by
  `scripts/build-stars-bin.js`. <https://github.com/astronexus/HYG-Database>
- **ATHYG database** (astronexus), **CC BY-SA 4.0** - the EXTENDED ~2.5M-star
  catalogue, an optional in-app download. HYG combined with Tycho-2. The GitHub
  repository is archived; the project moved to
  <https://codeberg.org/astronexus/athyg>

**CC BY-SA is share-alike, not merely attribution, and that has two
consequences this project has to state rather than assume.**

1. `data/stars.csv`, `data/stars.bin`, `data/stars-map.bin` and `data/stars-named.json` are adapted material. They are tracked
   in git and copied into every release archive by the wholesale `cp -r data/`
   in `.github/workflows/build-desktop.yml`. Distributing them means offering
   them under CC BY-SA 4.0, which is hereby done. If you redistribute a release
   bundle, you carry that obligation forward, exactly as with the OpenStreetMap
   region files above.
2. `stars-athyg.bin` is published by this project as a GitHub release asset
   (`assets-stars-1`) and fetched by the in-app downloader at
   `src/renderer/stars.rs`. That is redistribution of adapted material from our
   own server, and no licence text currently travels with it.

This is the same shape as the OpenStreetMap problem and it means the root
`LICENSE` (the AGPL, which covers the project's code) does not describe the whole
tree. The project licenses what its contributors wrote, folder by folder
([`LICENSING.md`](LICENSING.md)). It also redistributes third-party works, some
share-alike, that it cannot and does not relicense.

- **ESA Gaia** - the optional ULTRA catalogue (G<14, ~25M stars) and the
  integrated galaxy glow baked from it. Gaia asks for this acknowledgement:

  > This work has made use of data from the European Space Agency (ESA) mission
  > Gaia (<https://www.cosmos.esa.int/gaia>), processed by the Gaia Data
  > Processing and Analysis Consortium (DPAC,
  > <https://www.cosmos.esa.int/web/gaia/dpac/consortium>).

## NVIDIA SimReady Assets - the first 3D models that are not CC0

`assets/models/simready/` (the home's furniture, fixtures, tools and safety gear,
shipped in the app) and the Medical Bay model pack (downloaded from Settings >
Graphics > Furniture models into `<data>/models/packs/simready-medical/`) are based
on **NVIDIA SimReady Assets** (<https://huggingface.co/datasets/nvidia/simready-assets>),
**by NVIDIA**, licensed under **CC BY 4.0**
(<https://creativecommons.org/licenses/by/4.0/>). They stay CC BY 4.0 inside this
project: they are NOT public domain, unlike the CC0 model packs credited in
`assets/models/LICENSE-cc0-model-packs.md` and unlike the project's own data and
media (CC0, [`LICENSING.md`](LICENSING.md)).

HumanityOS converted each one from OpenUSD to glTF and modified it (joined and
simplified its mesh, baked its materials into one texture set, moved its origin,
computed collider hulls, carried its physics values into `physics.ron`, and in seven
cases painted out a maker's name, logo or a protected emblem). Each folder holds
the asset's own `LICENSE.txt`, unchanged, and a `SOURCE.md` listing its changes;
`assets/models/LICENSE-nvidia-simready.md` lists every folder and package. The
licence grants no trademark rights and no endorsement: NVIDIA's name appears only to
credit the source. NVIDIA's MDL shader files carry different terms and were never
downloaded or shipped. The research, quoted and dated:
`docs/reference/findings/2026-11-08-nvidia-simready-assets.md`.

Redistributing these models (in a fork, a release archive or a website) means
keeping that credit, the licence link and the note that they were modified: under
CC BY 4.0 a failure to credit ends the licence until it is put right (section 6).

## The bodies and their clips (MakeHuman and Quaternius, CC0)

`assets/models/characters/makehuman/` (the female and male bodies) is made by
`scripts/gen-makehuman-body.js` from **MakeHuman**'s assets
(<https://github.com/makehumancommunity/makehuman>, commit `a8bc2d54`, fetched
2026-11-09), which are dedicated to the public domain under **CC0 1.0**: MakeHuman's
`LICENSE.md`, section C, "These assets have been released under CC0 1.0 Universal."
MakeHuman's source code is AGPL and none of it is used. `SOURCE.md` in that folder
lists every input with its git blob hash. Not CC0: the files named in
`MHR-SOURCE.md` (the next section).

Beside them (2026-11-09, "the look"), `makehuman_details.bin` and `garments/` (clothes,
shoes, hats, hair, brows and lashes, each with its MakeHuman textures copied unchanged) are
made by `scripts/gen-makehuman-look.js` from MakeHuman's face and body detail targets (the
same commit) and its system asset pack (`makehuman_system_assets_cc0.zip`, SHA-256
`b542127a8e25547c7c29c19f2d1d2adb9a664c80396ecd694095dbc8028a0107`), also **CC0 1.0**: every
clothes, hair and material file in the pack opens with "This asset was explicitly released as
CC0 in september 2020.", and the pack's own manifest gives `"license": "CC0"` for all 94
assets. `LOOK-SOURCE.md` in that folder lists every input with its hash and the CC0 text.
`skins/` (2026-12-24) is twelve of the same pack's photographic skins, also **CC0 1.0**, made by
`scripts/gen-makehuman-skins.js`; `SKINS-SOURCE.md` lists them with their hashes.

`assets/models/characters/quaternius_ual/` (the walk, jog, sprint, idle, crouch, jump,
sit, punch, sword and being-hit clips) is trimmed by `scripts/gen-quaternius-clips.js` out of **Quaternius**'s
Universal Animation Library [Standard], downloaded 2026-11-09 (zip SHA-256
`cc73fc4e495b82958207316596317a3f40b9fa38065bde1027937452da537724`), which the
`License.txt` inside it dedicates under **CC0 1.0**; that file sits beside the clips
unchanged. Quaternius's licence page showed a different licence (QAL v1.0) when it
was read on 2026-11-08; the instrument that came with these bytes is CC0. The
research, quoted and dated: `docs/reference/findings/2026-11-08-character-assets.md`
and its 2026-11-09 addendum.

Neither asks for anything in return; both are credited in Settings > Credits.

## The bodies' shape (MHR, Apache License 2.0)

The bodies and their sliders in `assets/models/characters/makehuman/` (`MHR-SOURCE.md` there names each
file) are derived from **MHR (Momentum Human Rig)**
(<https://github.com/facebookresearch/MHR>, release v1.2.2), "Copyright (c) Meta Platforms, Inc. and
affiliates.", licensed under the **Apache License 2.0** (<https://www.apache.org/licenses/LICENSE-2.0>).
HumanityOS changed it: our own body's points (MakeHuman, CC0) were moved onto MHR's surface, and none of
MHR's own files is shipped. As section 4 of the licence asks, its text travels beside the files
(`MHR-LICENSE.txt`) and the changes are stated in `MHR-SOURCE.md`. MHR publishes no NOTICE file.

These files are NOT public domain, unlike the MakeHuman files beside them. In a fork, a mod, a release
archive or a website, keep `MHR-LICENSE.txt` and `MHR-SOURCE.md` with them and say what you changed. The licence
grants no trademark rights: Meta's name appears only to say where the shape came from, and Meta does not
endorse HumanityOS. The research, quoted and dated:
`docs/reference/findings/2027-01-01-mhr-body-licence.md`.

## The AI downloads (llama.cpp, Granite 4.0 1B and Ministral 3 3B) - never inside the app

AI is optional in HumanityOS (the operator, 2026-11-09: "AI needs to be optional, not
required"), so none of what follows ships with the app. It is downloaded only when a
person chooses AI in Settings > AI, from the project's own `assets-ai-1` release, and
checked against the SHA-256 of each file compiled into the app (`data/ai/catalog.ron`).
Remove all AI deletes it again. The design: `docs/design/embeddable-ai.md`.

**The AI engine** (`humanity-ai-engine-v1-windows-x64.zip`, unpacked into
`ai/engine/<version>/`) is built by the project from pinned source and contains
**llama.cpp and ggml** (<https://github.com/ggml-org/llama.cpp>), **MIT License**,
"Copyright (c) 2023-2026 The ggml authors". MIT asks that the copyright notice and the
permission notice travel with every copy: the zip carries llama.cpp's `LICENSE` as
`licenses/llama.cpp-LICENSE.txt`, and Settings > AI shows the same text
(`data/ai/licences/llama.cpp-mit.txt`) before the download. The llama.cpp source is the
`llama.cpp/` folder of the crate **llama-cpp-sys-2** 0.1.161 from the **llama-cpp-rs**
project (<https://github.com/utilityai/llama-cpp-rs>, MIT OR Apache-2.0; crates.io
checksum `e9bea77fde41bbc15a278891cd5edd2ba07c5260d162614b41080ba1f100b39b`, commit
`e7af607e`), pinned by `crates/humanity-ai-engine/llama-src/Cargo.toml`; none of that
crate's own code is compiled in. The engine's Rust parts (serde, serde_json, itoa,
memchr, zmij: MIT or Apache 2.0, memchr also Unlicense) carry their licence files in
the same `licenses/` folder. The research: `docs/reference/findings/2026-11-09-model-runtime.md`.

**Granite 4.0 1B** (`granite-4.0-1b-Q4_K_M.gguf`, installed into
`ai/models/granite-4-0-1b/`) is **IBM**'s own GGUF
(<https://huggingface.co/ibm-granite/granite-4.0-1b-GGUF>), unmodified, licensed under
the **Apache License 2.0** (<https://www.apache.org/licenses/LICENSE-2.0>). Its SHA-256,
`22ec0f9cc99a90185312de3c882c84e7bd6789bdd050389844380a01a831d7f1`, is IBM's own (the
Hugging Face storage id), so anyone can compare the project's copy with IBM's. As
Apache 2.0 section 4(a) asks, the licence text travels beside the file (`LICENSE.txt`,
apache.org's text) with a short credit `README.md`; IBM publishes no NOTICE file. IBM
publishes the datasets that trained it:
<https://github.com/ibm-granite/granite-4.0-nano-language-models/tree/main/disclosures>.
The research, quoted and dated: `docs/reference/findings/2026-11-08-granite-4-0-1b.md`
and its 2026-11-09 addendum.

**Ministral 3 3B Instruct 2512** (`Ministral-3-3B-Instruct-2512-Q4_K_M.gguf`, installed into
`ai/models/ministral-3-3b/`) is **Mistral AI**'s own GGUF
(<https://huggingface.co/mistralai/Ministral-3-3B-Instruct-2512-GGUF>), unmodified and the text
model only (the vision projector file is not included), licensed under the **Apache License
2.0** (<https://www.apache.org/licenses/LICENSE-2.0>). Its SHA-256,
`9ed150d4367e68df0ac8e1540f6ddc65b42d0ee26378329d1ecbca60f93fc5f8`, is Mistral AI's own (the
Hugging Face storage id). It is published in two parts, each with its own hash, joined and
checked whole on the person's computer. Mistral's repository has no LICENSE and no NOTICE file,
so the licence text beside the file (`LICENSE.txt`) is apache.org's, with a short credit
`README.md`. The project runs it with its own system prompt, never the repository's (which
presents the model as Mistral's own assistant), and labels every line it writes as AI. Mistral
does not disclose its training data. The research, quoted and dated:
`docs/reference/findings/2026-11-08-ministral-3-3b.md` and its 2026-11-11 addendum.

Redistributing these files means keeping their licence texts with them; both licences
also disclaim every warranty, and the AI tag on every line a model writes (rung 3)
says that a model, not a person, wrote it.

## The instrument packs - two credited downloads (CC BY 4.0)

The recorded instruments in the app's core set (`data/music/`) and in most instrument packs are
public domain (CC0 1.0, or the Unlicense for the steel pan): the list and every licence text are in
`docs/reference/instrument-sources.md`. Two packs, downloaded only when a person chooses them in
Settings > Audio > Instruments and never inside the app, are **not** public domain (operator,
2026-11-13: credited libraries in optional packs only, never in the core set):

- **Choir**: **epic-choir** by thepok (<https://github.com/thepok/epic-choir>), a derived work of
  **VocalSet** (Wilkins, Seetharaman, Wahl, Pardo 2018, <https://doi.org/10.5281/zenodo.1442513>),
  licensed under **CC BY 4.0** (<https://creativecommons.org/licenses/by/4.0/>).
- **Electric pianos**: sampled by **Greg Sullivan** (<https://www.sullivang.net>), licensed under
  **CC BY 4.0** by his own site since 21 October 2026; the SFZ mapping by kinwie
  (<https://github.com/sfzinstruments/GregSullivan.E-Pianos>) carries CC BY 3.0 Unported.

HumanityOS trimmed their samples and converted them to Ogg Vorbis. Each pack carries its licence and
attribution text in every sample folder, and the app credits both on the Credits page
(`data/credits.ron`) and in each pack's licence line; a test fails if a credited pack loses its
credit (`src/instrument_packs/data_tests.rs`). Redistributing these packs means keeping that credit,
the licence link and the note that they were changed. The research, quoted and dated:
`docs/reference/findings/2026-11-13-free-instrument-libraries.md`.

## The written music (Mutopia Project, public domain)

Three pieces of written music in `data/music/scores/` were converted to MEI by HumanityOS
(`scripts/ly-to-mei.js`, 2026-11-20) from LilyPond files of the Mutopia Project
(<https://www.mutopiaproject.org/>), each placed in the public domain by its typesetter:

- **Für Elise**, WoO 59 (Beethoven), Mutopia piece 931, typeset by **Stelios Samelis** from the
  Breitkopf & Härtel edition of 1888.
- **In the Hall of the Mountain King**, Op. 46 No. 4, in Grieg's own piano arrangement, Mutopia piece
  1888, typeset by **Coyau** from The University Society edition of 1918.
- **Symphony No. 5**, Op. 67, first movement (Beethoven), Mutopia piece 941, typeset by **Stelios
  Samelis** and adapted to LilyPond 2.16.2 by **Johannes Heinecke**, from the Breitkopf & Härtel
  edition of 1862 to 1865.

Nothing obliges a credit; the app credits Mutopia and the typesetters as a courtesy, on the Credits
page (`data/credits.ron`) and under each piece on the Music page. Our conversions are dedicated to the
public domain (CC0), like the rest of `data/`. Each file names its source, its edition and the
SHA-256 of the file it came from. The research, quoted and dated:
`docs/reference/findings/2026-11-20-public-domain-scores.md` (findings 16 and 20).

## OpenMoji - the emoji pictures (CC BY-SA 4.0, the third share-alike source)

All emojis designed by [OpenMoji](https://openmoji.org/) – the open-source emoji and icon project.
License: [CC BY-SA 4.0](https://creativecommons.org/licenses/by-sa/4.0/#)

That is OpenMoji's own requested attribution, word for word. `assets/emoji/openmoji/` holds all
4,495 of OpenMoji's colour pictures from release 17.0.0 (2026-11-20), and the website's chat draws
every emoji from them (`web/shared/emoji.js`), so no visitor's browser asks another site for one. The
desktop app's chat draws the same pictures (since 2026-11-20, `docs/design/emoji.md`), from the copy
every download carries in `assets/emoji/`, with the same credit at the foot of its reaction picker.
Since 2026-12-05 the app also compiles in OpenMoji's one-colour font, OpenMoji Black from the same
release (`data/fonts/OpenMoji-black-glyf.ttf`, unchanged, with `data/fonts/OpenMoji-LICENSE.md`
beside it giving its source and checksums), which draws any emoji that is not shown as a picture.
They stay OpenMoji's, under
**CC BY-SA 4.0** (<https://creativecommons.org/licenses/by-sa/4.0/legalcode>): not public domain,
unlike the project's own media.

- **Unchanged drawings.** Two files had a garbled word inside an `id` attribute repaired (nothing
  drawn changed); `assets/emoji/openmoji/SOURCE.md` names them, with the release and the zip's
  checksum, and `LICENSE.md` beside the pictures carries the credit and the licence.
- **Passing them on** (a fork, a copy of the website, a download) means keeping that credit, the
  licence link and the note of what was changed.
- **Changing a picture** makes an adaptation, which must be shared under CC BY-SA 4.0 too. The
  HumanityOS emoji that volunteers draw to replace OpenMoji's one at a time
  (`docs/outreach/volunteers-wanted.md`) are drawn from scratch, not traced or edited from these
  files, so they can be public domain as offered there.

The research, quoted and dated: `docs/reference/findings/2026-11-20-openmoji.md`. (Before this, the
chat drew Twemoji's pictures, CC BY 4.0, straight from a CDN and credited them nowhere: the
attribution audit's gap 8, `docs/reference/attribution-audit-2026-09-06.md`. Nothing of Twemoji is
used or shipped any more.)

## Simple Icons - other sites' logos on profile links (CC0 1.0 drawings; the marks are their owners')

`assets/icons/brands/` holds 19 logos from Simple Icons release 16.39.0 (<https://simpleicons.org/>,
downloaded 2026-11-29, unchanged): Twitch, YouTube, Rumble, Odysee, X, Bluesky, Mastodon, Threads,
Reddit, Discord, Facebook, Instagram, GitHub, Codeberg, Patreon, Ko-fi, Liberapay, SoundCloud and
Spotify. Both apps draw one beside a person's link to their page on that site, the shape filled with
the colour that site's own rules name (`data/social/sites.json`), since the operator decided on
2026-11-29: "Let's use their real icons. It'll be better for the users that they see the real icons."

- **The drawings:** Simple Icons releases its collection under **CC0 1.0** (its `LICENSE.md`), while
  its disclaimer adds that this "doesn't mean to imply that all icons within the project are also
  CC0" and asks every user to "seek the correct permissions". It records CC0 1.0 for Codeberg's and
  Liberapay's drawings.
- **The marks:** every logo is a **trademark of its owner**, never covered by this project's CC0,
  AGPL-3.0 or CC BY-SA 4.0 (`LICENSING.md`). Each is shown only to say where a link goes, under that
  brand's own rules for the use; their being here implies no endorsement.
- **What each brand allows, and where a logo is left out** (TikTok and GitLab do not allow it,
  LinkedIn is not in Simple Icons, Kick's and Bandcamp's rules are not read yet, SoundCloud's is drawn
  only from 48 pixels): the dated finding
  `docs/reference/findings/2026-11-29-brand-logos-for-profile-links.md`.
- **The files, their checksums and how to update them:** `assets/icons/brands/SOURCE.md`.

## The Noto fonts for every writing system (SIL Open Font License 1.1)

`data/fonts/noto/` holds 203 fonts from the Noto project (<https://github.com/notofonts>), one static
Regular file of each non-CJK family, downloaded unchanged on 2026-12-07 from the project's own
repository `notofonts/notofonts.github.io` (`fonts/<Family>/unhinted/ttf/`), after the operator asked
for a full set "instead of seeing boxes everywhere". The desktop and phone app reads each file the
first time a character of its writing system appears (`data/fonts/scripts.json` says which file
draws which script). Noto Sans itself, the interface's typeface, has shipped as
`data/fonts/NotoSans-Regular.ttf` with `data/fonts/OFL.txt` since before this.

- **The licence:** SIL Open Font License 1.1, `data/fonts/noto/OFL.txt` (the repository's own
  licence file, unchanged), and the same words in each font's licence field. The fonts "can be
  bundled, embedded, redistributed and/or sold with any software" provided each copy carries the
  copyright notice and the licence, and no font is "sold by itself".
- **Passing them on** (a fork, a download, a copy of `data/`) means keeping `OFL.txt` beside the
  fonts. The fonts stay under the OFL, not the project's CC0 for `data/`; documents made with them
  are not bound by it.
- **No Reserved Font Name** is declared, and the files are not modified.
- **The research, quoted and dated:** `docs/reference/findings/2026-12-07-noto-fonts-every-script.md`.

## Noto Sans CJK, for Chinese, Japanese and Korean (SIL Open Font License 1.1)

`data/fonts/noto-cjk/NotoSansCJK-Regular.ttc` is the Noto Sans CJK collection, version 2.004
(<https://github.com/googlefonts/noto-cjk>, `Sans/OTC/`), downloaded unchanged on 2026-12-13 after
the operator asked that the app ship the fonts it needs rather than borrow the computer's. One file,
ten faces: simplified Chinese, traditional Chinese (Taiwan and Hong Kong), Japanese and Korean
designs, each also in a monospace design. The desktop and phone app reads it the first time a
Chinese, Japanese or Korean character appears, and draws each in the design of the text's language.

- **Copyright:** © 2014-2021 Adobe (http://www.adobe.com/). Noto is a trademark of Google Inc.
- **The licence:** SIL Open Font License 1.1, `data/fonts/noto-cjk/OFL.txt` (the repository's own
  `Sans/LICENSE`, unchanged), and the same words in each face's licence field. The same conditions
  as the other Noto fonts above: keep `OFL.txt` beside the font, never sell the font by itself,
  and it stays under the OFL.
- **No Reserved Font Name** is declared, and the collection is not modified. A small part of it,
  `data/fonts/noto-cjk-first/NotoSansCJK-First.otf` (4,827 letters, made by `scripts/first-letters.js`),
  ships beside it under the same licence, with its own copy of `OFL.txt`.
- **The research, quoted and dated:** `docs/reference/findings/2026-12-13-noto-sans-cjk.md`.

## The word lists that wrap Thai, Lao, Khmer and Burmese (Unicode-3.0, and two BSD-style notices)

The desktop and phone app wraps lines of these four scripts, written without spaces between words,
where a word ends, with Unicode's line breaker: ICU4X's `icu_segmenter` 2.4 and its word lists,
compiled in (Unicode-3.0; their notice is in `THIRD-PARTY-NOTICES.txt`). ICU built its Lao and
Burmese lists from lists published under the terms below, which ask that a binary distribution
reproduce them; the Thai and Khmer lists are IBM's and Unicode's, under the Unicode licence.
ICU4X's learned (LSTM) model is not used. The research, quoted and dated:
`docs/reference/findings/2026-12-07-word-ends-thai-lao-khmer-burmese.md`.

The Lao word list (ICU's `laodict.txt`), as ICU's licence file carries it:

```text
Copyright (C) 2013 Brian Eugene Wilson, Robert Martin Campbell.
All rights reserved.

Redistribution and use in source and binary forms, with or without
modification, are permitted provided that the following conditions are met:

Redistributions of source code must retain the above copyright notice, this
list of conditions and the following disclaimer. Redistributions in binary
form must reproduce the above copyright notice, this list of conditions and
the following disclaimer in the documentation and/or other materials
provided with the distribution.

THIS SOFTWARE IS PROVIDED BY THE COPYRIGHT HOLDERS AND CONTRIBUTORS
"AS IS" AND ANY EXPRESS OR IMPLIED WARRANTIES, INCLUDING, BUT NOT
LIMITED TO, THE IMPLIED WARRANTIES OF MERCHANTABILITY AND FITNESS
FOR A PARTICULAR PURPOSE ARE DISCLAIMED. IN NO EVENT SHALL THE
COPYRIGHT HOLDER OR CONTRIBUTORS BE LIABLE FOR ANY DIRECT,
INDIRECT, INCIDENTAL, SPECIAL, EXEMPLARY, OR CONSEQUENTIAL DAMAGES
(INCLUDING, BUT NOT LIMITED TO, PROCUREMENT OF SUBSTITUTE GOODS OR
SERVICES; LOSS OF USE, DATA, OR PROFITS; OR BUSINESS INTERRUPTION)
HOWEVER CAUSED AND ON ANY THEORY OF LIABILITY, WHETHER IN CONTRACT,
STRICT LIABILITY, OR TORT (INCLUDING NEGLIGENCE OR OTHERWISE)
ARISING IN ANY WAY OUT OF THE USE OF THIS SOFTWARE, EVEN IF ADVISED
OF THE POSSIBILITY OF SUCH DAMAGE.
```

The Burmese word list (ICU's `burmesedict.txt`), as ICU's licence file carries it:

```text
Copyright (c) 2013, LeRoy Benjamin Sharon
All rights reserved.

Redistribution and use in source and binary forms, with or without
modification, are permitted provided that the following conditions
are met: Redistributions of source code must retain the above
copyright notice, this list of conditions and the following
disclaimer.  Redistributions in binary form must reproduce the
above copyright notice, this list of conditions and the following
disclaimer in the documentation and/or other materials provided
with the distribution.

Neither the name Myanmar Karen Word Lists, nor the names of its
contributors may be used to endorse or promote products derived
from this software without specific prior written permission.

THIS SOFTWARE IS PROVIDED BY THE COPYRIGHT HOLDERS AND
CONTRIBUTORS "AS IS" AND ANY EXPRESS OR IMPLIED WARRANTIES,
INCLUDING, BUT NOT LIMITED TO, THE IMPLIED WARRANTIES OF
MERCHANTABILITY AND FITNESS FOR A PARTICULAR PURPOSE ARE
DISCLAIMED. IN NO EVENT SHALL THE COPYRIGHT HOLDER OR CONTRIBUTORS
BE LIABLE FOR ANY DIRECT, INDIRECT, INCIDENTAL, SPECIAL,
EXEMPLARY, OR CONSEQUENTIAL DAMAGES (INCLUDING, BUT NOT LIMITED
TO, PROCUREMENT OF SUBSTITUTE GOODS OR SERVICES; LOSS OF USE,
DATA, OR PROFITS; OR BUSINESS INTERRUPTION) HOWEVER CAUSED AND ON
ANY THEORY OF LIABILITY, WHETHER IN CONTRACT, STRICT LIABILITY, OR
TORT (INCLUDING NEGLIGENCE OR OTHERWISE) ARISING IN ANY WAY OUT OF
THE USE OF THIS SOFTWARE, EVEN IF ADVISED OF THE POSSIBILITY OF
SUCH DAMAGE.
```

## The AlternativeTo badge (the website's download page)

`web/shared/badges/alternativeto.svg` is AlternativeTo's own badge (`badge-compact-color.svg`,
downloaded 2026-11-18), not under the project's licences. It is used as their badges page allows
(https://alternativeto.net/badges/, read 2026-11-18): "You can host the image yourself if you would
rather not hotlink ours. Save the SVG and point the img tag at your own copy, just keep the link
pointing at your listing." It links to the HumanityOS listing; the website serves its own copy, so a
visitor's browser makes no request to their site.

## Other people's code: THIRD-PARTY-NOTICES.txt

The programs are built from about 600 open-source Rust packages each (746 across the six programs a
release ships: the four desktop builds, the phone app and the headless server), and the website
serves three outside JavaScript libraries. Their MIT, BSD and Apache-2.0 licences ask that their
copyright and licence notices travel with the program, so
[`THIRD-PARTY-NOTICES.txt`](THIRD-PARTY-NOTICES.txt) carries, for each package, its version, licence,
repository and the full text of every licence and notice file it ships (NOTICE files included). It
travels beside the program in every download (`scripts/lib/release-files.js`), beside the headless
server as its own release asset, and the app shows it under **Settings > Credits**. The website's
vendored code keeps its licence files beside it (`web/shared/vendor/licences.json`).

It is generated, never edited by hand: `just notices` (`node scripts/gen-third-party-notices.js`)
rewrites it from `Cargo.lock` and the local copies of each package, with no download, and
`scripts/tests/third-party-notices-fresh.test.js` fails when it falls behind `Cargo.lock` or a
linked package arrives under a licence nobody has reviewed. Which licences those are, and what each
asks of an AGPL-3.0 program:
[`docs/reference/findings/2026-11-20-dependency-licences-and-agpl.md`](docs/reference/findings/2026-11-20-dependency-licences-and-agpl.md).
The two shader compiler files beside the Windows program, `dxcompiler.dll` and `dxil.dll` (the
DirectX Shader Compiler, by Microsoft), are built by this project from DXC's open source
(`.github/workflows/build-dxc.yml`), under the University of Illinois/NCSA Open Source License.
That licence travels beside each file in the download as `dxcompiler.LICENSE.txt` and
`dxil.LICENSE.txt`, with DXC's `dxc.ThirdPartyNotices.txt` and the build record
`dxc.BUILD-INFO.txt`. Why we build them ourselves:
[`docs/reference/findings/2026-11-21-dxc-redistribution.md`](docs/reference/findings/2026-11-21-dxc-redistribution.md).

## The project's own code

HumanityOS source is licensed as stated in the repository root. These
third-party entries cover DATA, which is licensed separately from the code that
reads it.

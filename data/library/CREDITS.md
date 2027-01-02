# HumanityOS Credits

HumanityOS is built by a very small team with a very large amount of help.
Everyone and everything that contributed in some way belongs on this page.
If you contributed and are missing, tell us - being remembered is the point.
("Ne Obliviscaris - Forget Not.")

Everyone named here asked to be here. Nobody is added without being asked
first, and anyone can ask to be removed at any time. Contributors choose how
they appear: real name, alias only, or not at all. One thing worth knowing
before choosing: a real name added here stays in this project's public git
history permanently, even after it is removed from this file. Alias-only
avoids that, and is an equally respected choice.

## Creator

- **Michael Boisson (Shaostoul)** - vision, direction, design, testing, and seven
  years of refusing to give up on the idea that a game can help end poverty.

## Making this possible

Room and board for the entire life of this project. This is the largest
material contribution HumanityOS receives, every month, for years, and
without it none of the rest of this exists.

- **Destiny Perez-Glaubitz (Dizzy)** - pugetsoundpsychic.com
- **PaganSteel**

## Support and encouragement

Years of belief from people with their own lives to live, who kept the
creator going through the long stretches. Not every contribution is code.

## AI development partners

- **Anthropic Claude** (Opus, Sonnet, and Fable model generations) -
  pair-programmer and co-developer across ~1,300 releases: engine, relay,
  renderer, gameplay systems, and documentation. AI agents are first-class
  citizens of this project.

## Community testers

Early relay and gameplay testers from the united-humanity.us community,
including (chat handles): Brave, PaganSteel, Marcuswark, Martek_DaoRen,
Martek_RenDao, eaarthnet, Epsilon, ILIAS, Blindedjourneyman, noobistheway,
Nugget, Roos, Josch567, Jonnyntnsisian, daemonsters, DevBot testers, and
everyone who joined #general to poke at the build. Thank you.

## Contributors

People who have done work on HumanityOS, listed as each of them chose. Some
contributors asked not to be named at all. Their work is in here anyway.

Since 2026-12-11 the list is kept as data, `data/contributions.json`, one entry
per piece of work taken in (what it is, the name its author chose, when, and
the terms it came in under), and the People page shows it, in the app and
on the website, as "People who built it". Work given from the app (the Donate page, "Give
something you made") and pull requests are logged the same way
(docs/design/contributions.md).

## Advocates

People who helped others find this project. Added only on request. Nobody is
listed here for a kindness they did not ask credit for.

## Data and imagery sources

- **NASA Blue Marble Next Generation** (Earth surface imagery, Aug 2004
  composite) - NASA Earth Observatory. Public domain.
- **NOAA/NCEI ETOPO** global relief (terrain + bathymetry tiles) - public
  domain.
- **NCEP/NCAR Reanalysis 1**, monthly means 1991 to 2020 of the Earth's air and
  rain (where snow lies on the mountains and plains:
  `data/environment/earth_climate_grid.csv`). NCEP-NCAR Reanalysis 1 data
  provided by the NOAA PSL, Boulder, Colorado, USA, from their website at
  https://psl.noaa.gov. Public domain.
- **NASA GIBS / MODIS** live cloud-fraction imagery (the in-game live
  weather) - public domain.
- **HYG database** (astronexus) - the Standard 120,000-star catalog that ships
  with the app and is the night sky most players see. CC BY-SA 4.0.
  https://github.com/astronexus/HYG-Database
- **ATHYG database** (astronexus) - the Extended 2.5-million-star catalog, an
  optional in-app download. HYG combined with Tycho-2. CC BY-SA 4.0.
  https://codeberg.org/astronexus/athyg
- **ESA Gaia DR3** - the Ultra 25-million-star catalog and the galaxy glow
  baked from it. ESA/Gaia/DPAC.
- **OpenStreetMap contributors** - real coastlines, water, roads and building
  footprints in the whole-Earth map packs you can walk through, and the Maps
  planet view. ODbL 1.0. https://www.openstreetmap.org/copyright
- **GEDTM30** (OpenGeoHub) - the 30 m bare-earth land heights inside the map
  packs. CC BY 4.0. https://zenodo.org/records/18887460 . Built partly from the
  Copernicus DEM: © DLR e.V. 2010-2014 and © Airbus Defence and Space GmbH
  2014-2018 provided under COPERNICUS by the European Union and ESA; all rights
  reserved.
- **ESA WorldCover 2021** - land cover inside the map packs. © ESA WorldCover
  project 2021 / Contains modified Copernicus Sentinel data (2021) processed by
  ESA WorldCover consortium. CC BY 4.0.
- **Solar System Scope textures** (Moon, Mars planetary imagery bakes) -
  CC-BY 4.0, https://www.solarsystemscope.com/textures/ - based on NASA
  elevation and imagery data.
- **NASA New Horizons** Pluto global color map - NASA/JHUAPL/SwRI. Public
  domain.
- **USGS Astrogeology** planetary mosaics (reference + future bakes) -
  public domain.

## Asset libraries (models and textures)

- **Poly Haven** (https://polyhaven.com) - CC0 photoscanned plant models
  and textures. Thank you for keeping photoreal assets free for everyone.
- **ambientCG** (https://ambientcg.com) - CC0 PBR material textures.
- **NVIDIA SimReady Assets** (https://huggingface.co/datasets/nvidia/simready-assets) -
  3D models of the home's furniture, fixtures, tools and safety gear, and of the
  Medical Bay, by NVIDIA, licensed under CC BY 4.0
  (https://creativecommons.org/licenses/by/4.0/). Converted from OpenUSD to glTF,
  simplified and baked by HumanityOS; each folder in `assets/models/simready/` lists
  its changes in `SOURCE.md`. Unlike the rest of the project these models are not
  public domain: see `LICENSES.md` and `assets/models/LICENSE-nvidia-simready.md`.
- **MakeHuman** (https://github.com/makehumancommunity/makehuman) - the female and
  male bodies every person is drawn with: its CC0 base mesh, default skeleton and
  weights and young-adult shape targets (commit a8bc2d54, fetched 2026-11-09),
  converted by HumanityOS (`scripts/gen-makehuman-body.js`; the sources and hashes in
  `assets/models/characters/makehuman/SOURCE.md`); and since 2026-11-09 its face and body
  detail targets and its system asset pack's clothes, shoes, hats, hair, brows and lashes
  with their textures, CC0 too, converted by `scripts/gen-makehuman-look.js` (the sources and
  hashes in `assets/models/characters/makehuman/LOOK-SOURCE.md`).
- **MHR, Momentum Human Rig** (https://github.com/facebookresearch/MHR) - the shape of the female and
  male bodies, Copyright (c) Meta Platforms, Inc. and affiliates, Apache License 2.0. Changed by
  HumanityOS: our own body's points were moved onto its surface (release v1.2.2; the changes in
  `assets/models/characters/makehuman/MHR-SOURCE.md`, the licence text beside it). Not public domain. Meta does
  not endorse HumanityOS. Thank you for publishing it openly.
- **Quaternius** (https://quaternius.com) - the Universal Animation Library's CC0
  clips people walk, jog, sprint, stand, crouch, jump and sit with (downloaded
  2026-11-09, zip SHA-256 `cc73fc4e495b82958207316596317a3f40b9fa38065bde1027937452da537724`),
  trimmed to the clips used, with Quaternius's `License.txt` beside them in
  `assets/models/characters/quaternius_ual/`.
- Additional CC0/CC-BY packs under evaluation are listed in
  docs/reference/asset-and-map-sources.md; anything that ships gets
  credited here.

## Sound and music sources

The recorded instruments the live score can play (Settings > Audio > Instruments). Each download,
its size, checksum and licence text is recorded in `docs/reference/instrument-sources.md`.

- **FreePats** (https://freepats.zenvoid.org) - CC0 sound banks: the Kawai upright piano, the Hang in
  D minor, and since 2026-11-13 the button accordion (Jeff Stauffer, michael02022), the honky-tonk
  Piano FB (Piotr Barcz), the ukulele (Mateusz Dąbrowski), the bagpipe (Gilles Sadowski), the clean
  jazz electric guitar and the finger bass (Andrea Biasior).
- **Versilian Studios** (https://versilian-studios.com) - CC0: the Versilian Community Sample Library,
  VS Chamber Orchestra 2: Community Edition, and Virtuosity Drums (with Karoryfer).
- **Karoryfer Lecolds** (https://shop.karoryfer.com) - CC0: Black And Green Guitars, Big Rusty Drums,
  and since 2026-11-13 Swirly Drums, Sneakybass, Weresax, Bear Sax, Fashionbass and War Tuba.
- **Jeff Learman** - jSteelDrum versions 1 (CC0) and 2 (the Unlicense), a C tenor steel pan.
- **LMMS** (https://github.com/LMMS/assets) - CC0 drum hits and effects: kicks by Markus Hakala,
  risers by Deficio, acoustic drums and foley by Subaqueous and Ian Sannar.
- **AKWF, Adventure Kid Waveforms** (Kristoffer Ekstrand, https://github.com/KristofferKarlAxelEkstrand/AKWF-FREE) -
  CC0 single-cycle waves for the synthesiser.
- **epic-choir** by thepok (https://github.com/thepok/epic-choir), the Choir pack: choir samples
  derived from VocalSet (Wilkins, Seetharaman, Wahl, Pardo 2018), CC BY 4.0,
  https://doi.org/10.5281/zenodo.1442513; trimmed and converted to Ogg Vorbis by HumanityOS. Not
  public domain: see `LICENSES.md`.
- **Greg Sullivan** (https://www.sullivang.net), the Electric pianos pack: a Yamaha CP80, a Hohner
  Pianet T and a Wurlitzer EP200, licensed under CC BY 4.0; SFZ mapping by kinwie
  (https://github.com/sfzinstruments/GregSullivan.E-Pianos); trimmed and converted to Ogg Vorbis by
  HumanityOS. Not public domain: see `LICENSES.md`.

## Typefaces

The letters you are reading right now, in the app and on this site.

- **Noto Sans** - the Noto Project Authors, SIL Open Font License 1.1. The
  face the interface is set in. Chosen because its stated mission is the same
  shape as ours: no tofu for any human language. Licence text ships at
  `data/fonts/OFL.txt`. https://notofonts.github.io
- **The Noto fonts for every writing system** - the Noto Project Authors, SIL Open Font License
  1.1. One Regular file of each of 203 Noto families (Arabic, Hebrew, the scripts of India and
  South-East Asia, Ethiopic, Armenian, Georgian, Cherokee, the historic scripts and over a hundred
  more), unchanged, in `data/fonts/noto/` with the licence beside them as `data/fonts/noto/OFL.txt`.
  The desktop and phone app reads each one only when a character of its script first appears.
  https://notofonts.github.io
- **Noto Sans CJK** - © 2014-2021 Adobe, SIL Open Font License 1.1 (Noto is a trademark of Google
  Inc.). Chinese, Japanese and Korean, each in its own design (simplified and traditional Chinese,
  Hong Kong, Japanese, Korean), from one collection in `data/fonts/noto-cjk/` with the licence
  beside it as `data/fonts/noto-cjk/OFL.txt`. Read only when such a character first appears. A small
  file of 4,827 of its letters, `data/fonts/noto-cjk-first/`, is there until the collection has come.
  https://github.com/googlefonts/noto-cjk
- **ICU's word lists for Thai, Lao, Khmer and Burmese** - Unicode, Inc. (ICU4X, Unicode License
  v3); the Lao list from Brian Eugene Wilson and Robert Martin Campbell's, the Burmese list from
  LeRoy Benjamin Sharon's, both under BSD-style terms whose notices `LICENSES.md` reproduces. These
  four scripts are written without spaces between words; the lists say where a line may wrap.
  https://github.com/unicode-org/icu4x
- **Hack** - Christopher Simpkins and contributors, MIT plus the Bitstream Vera
  licence. Every monospace surface: identity keys, recovery phrases, invite
  tickets, the debug overlays, and the arrows and box-drawing characters the
  rest of the interface borrows from it.
- **Ubuntu** - Canonical, Ubuntu Font Licence 1.0. Kept in the fallback chain
  for the handful of symbols Noto Sans does not carry.
- **Noto Emoji** and **emoji-icon-font** - SIL OFL 1.1 and MIT respectively.
- **OpenMoji** (https://openmoji.org) - the emoji pictures in the chat, on the website and in the
  desktop app (drawn there with resvg, see THIRD-PARTY-NOTICES.txt). All emojis
  designed by OpenMoji – the open-source emoji and icon project. License: CC BY-SA 4.0
  (https://creativecommons.org/licenses/by-sa/4.0/). Release 17.0.0, kept in `assets/emoji/openmoji/`
  and served from our own server (the desktop download carries the same copy beside the program);
  not public domain: see `LICENSES.md`. The desktop and phone app also carry OpenMoji's one-colour
  font, OpenMoji Black (the same release and licence, `data/fonts/OpenMoji-black-glyf.ttf`), which
  draws any emoji that is not shown as a picture.
- **Simple Icons** (https://simpleicons.org) - the drawings of other sites' logos beside a person's
  profile links (release 16.39.0, CC0 1.0, kept in `assets/icons/brands/`). Each logo is a trademark
  of its owner, shown only to say where a link goes and implying no endorsement: see `LICENSES.md`
  and `assets/icons/brands/SOURCE.md`.
- Chinese, Japanese and Korean characters, and any character none of the fonts
  above has, come from fonts already installed on your own machine. We read
  them; we do not redistribute them, so Microsoft and Apple faces stay where
  they are.

## Technology

Rust, wgpu, egui, hecs, rapier3d, kira, axum, SQLite, and the whole
open-source ecosystem this project stands on. Every crate author in
Cargo.toml is part of this.

## AI, for those who choose it

None of this ships with the app: it downloads only when a person chooses AI in
Settings > AI, and Remove all AI takes it away again (`LICENSES.md` has the terms).

- **llama.cpp and ggml** (https://github.com/ggml-org/llama.cpp) - the ggml authors'
  MIT-licensed runtime inside the separate AI engine HumanityOS builds, which runs the
  model a person chooses on their own computer's processor.
- **llama-cpp-rs** (https://github.com/utilityai/llama-cpp-rs) - its crate
  llama-cpp-sys-2 0.1.161 is where the engine's pinned copy of llama.cpp's source
  comes from.
- **Granite 4.0 1B by IBM** (https://huggingface.co/ibm-granite/granite-4.0-1b-GGUF) -
  the first AI model, for talking characters on computers with about 8 GB of memory:
  Apache License 2.0, IBM's own file, unmodified. Thank you for publishing the
  datasets that trained it.
- **Ministral 3 3B Instruct 2512 by Mistral AI**
  (https://huggingface.co/mistralai/Ministral-3-3B-Instruct-2512-GGUF) - the stronger
  AI model for talking characters, beside Granite's quick one: Apache License 2.0,
  Mistral AI's own file, unmodified, the text model only (the vision projector file is
  not included).

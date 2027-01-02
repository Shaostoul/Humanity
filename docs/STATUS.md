# HumanityOS: what is built, and what is planned

**Rebuilt 2026-12-18 at v0.1590.0.** The file this replaces stopped at v0.684.0 (2026-07-04) and
had been flagged stale since 2026-09-20; its history is in git. This version is an index, not a
second inventory: each area gets one line on what works today and one on what comes next, read from
the status line of its design document (most were checked against the code on 2026-12-11 or later,
and each says so), and the design document is where to go for detail. How it was checked: the
`GuiPage` count against `src/gui/mod.rs`, the website's page count against `web/pages/*.html`, the
version against `Cargo.toml`, every other line against the named design document. The page counts,
the Market and the Game's pages were checked against the code again on 2026-12-21, and the ore, mining
and ship's air lines on 2026-12-22; Files, the ship and its homes, the home showcase and the characters on
2026-12-26. Nothing here
was booted from the cloud thread that wrote it.

**Where the other answers live.** What exists, feature by feature, with its files:
[FEATURES.md](FEATURES.md) (grep it, never read it whole). Every page: [PAGES.md](PAGES.md). What
gets worked on next: TIER 0 of [PRIORITIES.md](PRIORITIES.md). The public direction:
[ROADMAP.md](ROADMAP.md). Known bugs: [BUGS.md](BUGS.md). How each system works: the design index,
[design/README.md](design/README.md). Every algorithm: [reference/cryptography.md](reference/cryptography.md).

**Keeping it true.** When a rung of a system is built, update that system's design document first,
then its line here in the same change. A line here that disagrees with its design document is wrong
here.

## The app in numbers

- **The desktop app** (native egui): 44 `GuiPage` variants, 43 pages plus `None` (the world with no
  page open). The list is [PAGES.md](PAGES.md); the source is `src/gui/mod.rs`.
- **The website**: 50 standalone pages under `web/pages/`, each mirroring a page of the desktop app
  or saying why it does not ([design/web-native-parity.md](design/web-native-parity.md)).
- **Platforms**: the desktop app on Windows, Linux and macOS, and an Android app (its APK built by
  `.github/workflows/build-android.yml`); the website as an installable web app. The app updates itself, and on
  Windows a small program starts first, which can go back to the version before (2026-12-23,
  [design/updater.md](design/updater.md)). Not built: iOS and
  any store listing ([design/platforms.md](design/platforms.md)).

## Your real life: the app's pages

| Area | Works today | Next | Design |
|---|---|---|---|
| Chat | Servers, rooms and private messages; the web chat view partly rebuilt to mirror native | The rest of the web rebuild: rails, modals, shared view constants | [chat-layout.md](design/chat-layout.md) |
| Calls and voice rooms | Built: the server's own STUN responder and call forwarder, each person's Private or Direct choice, TURN over TLS on port 443, echo cancelling, the no-AI default noise filter, lost-packet repair | Later call-audio rungs | [calls-and-voice-rooms.md](design/calls-and-voice-rooms.md) |
| Voice messages | Rung 1 built in both apps (2026-12-08) | Later rungs | [voice-messages.md](design/voice-messages.md) |
| Notifications | Rungs 1 and 2: the in-app list, mutes, levels, kinds and exceptions, the tray icon | Later rungs in the plan | [notifications.md](design/notifications.md) |
| Identity and recovery | A key on your own device from a 24-word recovery phrase; no sign-up; key cards (2026-10-22); recovery through trusted people (2026-10-21) | | [identity.md](design/identity.md), [key-cards.md](design/key-cards.md), [recovery-through-trusted-people.md](design/recovery-through-trusted-people.md) |
| Blocking and safety | Mostly built: blocking (also hides a blocked person in the game), safety settings, reports, who can see your address | Section 9 of the design lists what is not built | [blocking-and-safe-mode.md](design/blocking-and-safe-mode.md) |
| Hide and keep | Rungs 1 to 5 built (2026-11-20) | Rung 6 decided, not built | [hide-and-keep.md](design/hide-and-keep.md) |
| Tasks | Rung 1, Mine, in both apps (2026-11-02) | Later rungs | [tasks.md](design/tasks.md) |
| Stuff | Rung 1 (2026-12-10): your things, kept encrypted on the device | Later rungs | [stuff.md](design/stuff.md) |
| Market | Real listings, in the Directory and the Classifieds; nothing in the game is bought or sold (2026-12-24) | The federated directory of providers | [market-directory.md](design/market-directory.md) |
| Check a coin | What the Solana blockchain says about any coin, in both apps, on the Donate page (2026-12-23). The crypto wallet was removed on 2027-01-01 ([wallet.md](design/wallet.md)) | Launch sites other than Pump.fun | [coin-check.md](design/coin-check.md) |
| Organisations | Rung 1 (members, roles, invitations, the directory, the audit log) and rung 2, both apps | Organisation votes (rung 6), not built | [organisations.md](design/organisations.md) |
| Laws | The page, the data model and nested jurisdictions (v0.496); the web mirror (2026-07-01) | More content, location auto-detect | [laws.md](design/laws.md) |
| Files | Built on both apps: one page for this computer, a server and in between (since 2026-10-19), with homes as a fifth kind of item (2026-12-25) | Tiles and Content views; sealed private files on a server | [files-page.md](design/files-page.md) |
| Library | Documents, the dictionary, the curriculum; the catalog of things rung 1 (2026-12-08) | Catalog rungs 2 to 7 | [library-catalog.md](design/library-catalog.md) |
| How-to | Increment 1 built (2026-10-23); real life, the game and this platform | Later increments | [how-to.md](design/how-to.md) |
| Apps | Built: the Games library (v0.1517.0) and HumanityOS's tools | No written plan beyond its open items | [apps-page.md](design/apps-page.md) |
| Music | Version 1's rung 1 (2026-11-13), version 2's rungs 1, 2 and 3a (2026-11-20 and 21) | Rung 3b on (section 20), and version 3 (section 28.12) | [music-page.md](design/music-page.md) |
| Studio and Watch | Go Live rung 1 (v0.853 to v0.854) | Later streaming rungs, simulcast, watch parties | [streaming.md](design/streaming.md), [studio-watch.md](design/studio-watch.md) |
| Settings | Built on both apps: 16 sections, with a search over them | A written reason for each difference between the two apps' sections | [settings-page.md](design/settings-page.md) |
| Donate | Built on both apps: the ways to give, and a Money part (2026-12-22, `/money` on a server's website) showing the books its owner published: an ordinary month, each cost and income, every payment. Hidden while a server has none | The CSV reader for bringing in a history; the coin checker's facts in a coin's book | [money-page.md](design/money-page.md), [funding.md](design/funding.md) |
| Server settings | Built on the desktop, mirrored at `/server-settings`. Holds The server's books (2026-12-22), where only the owner writes down costs, income and payments, previews them and publishes them signed | The relay to system bridge and the rest of in-app ops | [server-settings-page.md](design/server-settings-page.md), [in-app-ops.md](design/in-app-ops.md) |
| Navigation | Rungs 1 to 3 in the desktop app (the Menu page, the breadcrumb, the bell) | Later rungs | [navigation-redesign.md](design/navigation-redesign.md) |
| AI (optional) | Rungs 1 and 2 (2026-11-09): no AI installed by default, the door and the catalog | Later rungs; every model stays a download the person chooses | [embeddable-ai.md](design/embeddable-ai.md) |

## The game: the world you walk into from the Game page

| Area | Works today | Next | Design |
|---|---|---|---|
| Game modes | Powers and difficulty shipped (23 settings, server presets); offline worlds shipped; Peaceful or Combat, for your own world and for a server, and nobody steals; putting a thing down, picking it up, holding it out to somebody, and borrowing what a downed player held (2026-12-23) | A shared world live-tested; a named solo preset; handing a thing over in VR | [game-modes.md](design/game-modes.md) |
| Multiplayer | Wired, never live-tested as a whole. A new server lets only verified people into its shared world, until its owner opens it to all (2026-12-28) | The first-playable gap list | [first-playable.md](design/first-playable.md) |
| Ship homes | Increments 1 to 7 built (stacked homes and decks, v0.1537.0); a map of the ship's homes to pick yours on, moving house, and a bunk or a place on a list when the ship is full, in the app and on the website (2026-12-23 and 24). Joining gives nobody a home: people are guests until they pick one, once the server's owner has opened homes (2026-12-28). A map of the whole ship in the town square's floor, to pick a home on by standing there (2026-12-25) | Increments 8 onward; every player as a small sun on the floor map | [ship-homes-and-logistics.md](design/ship-homes-and-logistics.md) |
| The ship generator | Rungs 0 and 1 built 2026-12-17/18: every colony ship size from one order file, its figures tested against the master plan, side by side on Maps > Compare ships and at full size in the world's zone view (Z, F9 to fly round); goal 2 built 2026-12-18: the ships in their materials (X), from data/ship/looks.ron; goal 3 built 2026-12-18: the hand-built seed ship deleted, twelve plots and the shared places made from the plan (ring_plots.rs); 2026-12-19 and 20: the steel ship is your ship (two bare steel rings, 16,005 homes a ring, the 34 x 55 m plot, the hangars underneath, one dry disc at the stern), the colony orders removed; 2026-12-20 and 21: the gardens beside the homes planted, three kinds dealt plot by plot (five by now), and four parks across Main Street; 2026-12-23: the floor curves up and right round the ring and can be walked, homes on both sides of every street (3,003 open since 2026-12-25), the spine and the bow mast; 2026-12-24: lamps along the streets; 2026-12-26: its outside, with 39 petals of solar film, still rings and a bow of steel armor, in bare steel and aluminum | Walking the underside, the home's water, air and nutrient machines in its pod, furnishing | [ship-generator.md](design/ship-generator.md) |
| The homestead | Built (v0.1023 to v0.1028): the shipped home with power, water and plumbing | The minimum home | [home-grid.md](design/home-grid.md) (section 17 holds the earlier home docs' decisions) |
| The minimum home | Direction approved 2026-12-11; rung 1, the data model, built 2026-12-12 | The rest of its section 15 | [minimum-home.md](design/minimum-home.md), [home-grid.md](design/home-grid.md) |
| The Game's pages | Five, in both apps (2026-12-31): Game (the worlds you can play in, and the way in), Avatar (you, your pack, quests, skills), Home, the Workshop (everything you make) and Colony (the place your home stands in, and what things cost on Earth) | People and hangars on Colony | [top-menu-and-game-pages.md](design/top-menu-and-game-pages.md) |
| Home (your home in the game, without the 3D world) | Rungs 1 and 2 (2026-11-28 and 29): the whole home on one page, with its actions; its storage, garden, mining and vehicles too (2026-12-20) | Rungs 3 to 14 | [companion-play.md](design/companion-play.md) |
| Farming | Built: one system grows every crop in the home's grow machines | Farm clock rungs 3 and 4 | [farming-crop-model.md](design/farming-crop-model.md), [farm-clock.md](design/farm-clock.md) |
| Farm animals | Built: starter animals and their yields | Butchering and aquaponics fish (no design yet) | [farm-animals.md](design/farm-animals.md) |
| Offline progress | Built for crops and builds (2026-09-25) | The server clock for multiplayer | [offline-progression.md](design/offline-progression.md) |
| Crafting and economy | Built: recipes, the craft queue, printers, the ship's stores (no money in the game since 2026-12-24) | The right station per vehicle class, real bills of materials | [crafting.md](design/crafting.md), [ship-stores.md](design/ship-stores.md) |
| Skills | Rungs 1 and 2: 90 skills in 11 families, six named stages | Later rungs (section 10) | [skills.md](design/skills.md) |
| Survival quests | Rung 0 and the chains it needs (2026-11-20) | The rest, rung by rung | [quest-chains.md](design/quest-chains.md) |
| The body and health | Built: vitals and their real-scale meters, every frame | Wounds by region (loadouts rung 7), the body's load (rung 9) | [body-and-health.md](design/body-and-health.md) |
| Creatures and combat | Built and registered, little reachable in ordinary play. Attackers that walls and shut doors stop, and one attack on the ship, at the mall's goods door, with a warning and an end of its own, and, for whoever does not fight, a door to brace and mend and hurt crew to treat, and drills to practise in (2026-12-22). A hit is heard, seen and felt, and a gun guards the mall's yard while it has power, by itself or aimed by a person (2026-12-23). On a server everybody there has the same attack and fights it together (2026-12-23) | PvP arenas first, then PvE; next, species made from parts | [creatures-and-combat.md](design/creatures-and-combat.md) |
| Vehicles | Ground vehicles built (kits that deploy) | Getting down to a planet (undecided proposal); the gravity arc | [vehicles-and-flight.md](design/vehicles-and-flight.md), [leaving-the-ship.md](design/leaving-the-ship.md) |
| Ore to parts (real amounts, the refinery, 3D printers) | All seven rungs (2026-12-22): materials by weight, and every recipe weighed by a check; real rock and the refinery; the home's three printers, which with the workbench make every weapon and piece of armor; the recycler and the rolling mill; the bead pipe and the freight door; the mining tug, the dock's printer and a share of the ship's hauler; the yard, on Colony | What each rung left for later (its section 9) | [ore-to-parts.md](design/ore-to-parts.md) |
| The ship's air | Each ring's air worked out from its plants, soil, people, animals and machines, the same for everyone on a server; breathed in the streets, the Commons and your garden, and shown on Colony; a server's admin can start and end a drill (2026-12-22) | A hole in the hull; sections that seal | [ship-life-support.md](design/ship-life-support.md) |
| Drone mining | The home's drone and tug fetch rock by weight ([ore-to-parts.md](design/ore-to-parts.md)); the flight itself is design only (2026-11-06) | Its first rung | [drone-mining.md](design/drone-mining.md) |
| The home showcase | Built (2026-12-25): walk through a copy of your home or the example home, and post a copy in #showcase, which others walk through in the desktop app | | [home-showcase.md](design/home-showcase.md) |
| Characters | Real bodies with photographed skin, a slider for each muscle, hair grown from a recipe, a space suit under everybody's clothes, 63 made-up people to start from, and people who each stand in their own way (2026-12-24 and 25); animation rungs 0, 1 and 2. A town square has people on it all day (2026-12-24) | Creatures from the same recipe; animation rung 3; talking to the people of a town | [character-animation.md](design/character-animation.md), [bodies-from-bones.md](design/bodies-from-bones.md), [crowd-simulation.md](design/crowd-simulation.md) |
| Saves | Built: a home's save with its backpack and systems | A saved position and a save version | [world-save-format.md](design/world-save-format.md) |

## How the world looks

| Area | Works today | Next | Design |
|---|---|---|---|
| Planet terrain | Built: the chunked level-of-detail ground (2026-07-11) | Whole-Earth maps rungs 3 to 5 | [planet-terrain.md](design/planet-terrain.md), [whole-earth-maps.md](design/whole-earth-maps.md) |
| Sky and atmosphere | Built: every body of the solar system at its true position | Eye adaptation, among others | [atmosphere-and-sky.md](design/atmosphere-and-sky.md) |
| Clouds | Built, at "High" by default: heaped clouds one can fly up to, made ahead by a simulation of rising damp air, on Medium, High and Ultra; one flow for all of them, and a far view from space (2026-12-26); weather as a positioned region | The parts built but off | [clouds.md](design/clouds.md) |
| The rest of the renderer | See its roadmap: each missing piece with the 2030 technique and the order | | [renderer-roadmap.md](design/renderer-roadmap.md) |
| In-world screens | Native pages on screens in the world; video through our own player; websites through our own reader | Later rungs of the screens ladder | [in-world-screens.md](design/in-world-screens.md), [media-player.md](design/media-player.md), [readable-web.md](design/readable-web.md) |
| Maps | One Maps page (the Cosmos page joined it in v0.1145); into the ship deck by deck (2026-10-22); Find and Directions aboard, on foot, by lift and by stairs, in both apps, and Guide me in the world (2026-12-22) | The maps ladder's next rungs; aboard: people, the rest of the ship as it gets doors, rail | [maps-ladder.md](design/maps-ladder.md), [maps-zoom-to-anything.md](design/maps-zoom-to-anything.md) |

## The server, the network and the computer it runs on

| Area | Works today | Next | Design |
|---|---|---|---|
| The relay | The headless server (`HumanityOS --headless`), live on two servers | | [relay-architecture.md](design/relay-architecture.md) |
| Federation | Phase 1 (v0.722.0) and phase 2 (per-peer allowances, 2026-10-22) | The rest of phase 3 | [federation-activation.md](design/federation-activation.md) |
| The base service | Rung 0 and pieces 1a to 1c of rung 1 (2026-12-15) | The rest of rung 1 | [base-service.md](design/base-service.md) |
| HumanityOS as a Linux system | Planned 2026-12-16; nothing beyond step 0, and the operator said "Not yet" | Waits on the operator | [humanityos-linux.md](design/humanityos-linux.md) |

# docs/design: how each part of HumanityOS works

One document per system, page or decision: what it is for, how it works, what data drives it, the
rules that must stay true, its known gaps and what comes next. This index lists every document in the
folder (rebuilt 2026-12-11, after the documentation audit of that day,
[docs-audit-2026-12-11.md](../dev/docs-audit-2026-12-11.md)).

**How to use it.** Find the part you are about to change and read its document first; a document
names its code and data files at the top. A document that disagrees with the code is a bug in the
document: fix it in the same change, and add a "Checked against the code <date>" line saying what you
corrected. A superseded document is deleted once its successor holds
every decision (since 2026-12-19); the successor names the commit where the old text can be read. Dated audits and increment plans are snapshots and are never rewritten.

**Adding a document.** A system document follows the eight parts the 2026-12-11 audit used: what it is
for, how it works, data and modding, interfaces, rules that must stay true, limits and known gaps, what
is next, and where to look. Give it a line in the right section below in the same commit
([words-and-docs.md](../contributor/words-and-docs.md)). Other places to look: the inventory of what
exists is [FEATURES.md](../FEATURES.md) (grep it), built versus planned is [STATUS.md](../STATUS.md), and
the guides for people who want to change the game are [docs/user/creating/](../user/creating/README.md)
(modding with a text editor) and [docs/contributor/](../contributor/README.md) (developing).

## Contents

- [Start here: principles that bind every design](#start-here-principles-that-bind-every-design)
- [The engine: how the app is put together](#the-engine-how-the-app-is-put-together)
- [The renderer and how the world looks](#the-renderer-and-how-the-world-looks)
- [The world: the ship, homes, planets and maps](#the-world-the-ship-homes-planets-and-maps)
- [The simulation: gameplay rules](#the-simulation-gameplay-rules)
- [Characters, crowds and AI](#characters-crowds-and-ai)
- [Media, music and screens](#media-music-and-screens)
- [The app: pages, widgets and the website](#the-app-pages-widgets-and-the-website)
- [The server, the network and accounts](#the-server-the-network-and-accounts)
- [Community, safety and governance](#community-safety-and-governance)
- [Product direction and reach](#product-direction-and-reach)
- [Superseded documents](#superseded-documents)
- [Dated records: audits and increment plans](#dated-records-audits-and-increment-plans)
- [Folders](#folders)

## Start here: principles that bind every design

- [DESIGN.md](DESIGN.md)
- [HumanityOS on one page](../OVERVIEW.md), the whole project in one read
- [Accord Constraints](accord_constraints.md)
- [realism_constraints.md](realism_constraints.md)
- [simulation_laws.md](simulation_laws.md)
- [The two realities (foundational design axiom)](two-realities.md)
- [Infinite-of-X Principle](infinite-of-x.md)
- [The Keep It Stupid Simple pass](kiss-pass.md)
- [terminology.md](terminology.md)
- [testing_philosophy.md](testing_philosophy.md)
- [UI Invariants](ui_invariants.md)
- [Asset Rules](asset_rules.md)
- [Transparency Design Hooks](transparency_hooks.md)
- [Fibonacci Scope Model](fibonacci-scope.md)
- [Eight billion people: how HumanityOS works at the scale of everyone](eight-billion.md)
- [to_research](to_research.md)

## The engine: how the app is put together

- [The frame loop: how the app starts, and what one frame does, stage by stage](frame-loop.md)
- [The ECS and the systems: how the world's things and rules are stored and ticked](ecs-and-systems.md)
- [Splitting the crate: what goes where, and in what order](crate-split.md)
- [Hot reload: what changes while the app runs, and what needs a restart](hot-reload.md)
- [Live building: an AI builds the home around you by editing its files](live-building.md)
- [Config and data folders: where the desktop app keeps things](config-and-data-folders.md)
- [Input and key bindings: which key does what, and where that is written](input-and-key-bindings.md)
- [The Roadmap as a path to fly along: what a person sees, how it moves, how to add an item, and the shared look of pages in space](roadmap-flight.md)
- [Hardware: setting up mice, keyboards and other gear inside HumanityOS (planned, 2026-12-13)](hardware-customization.md)
- [Physics and collision: what keeps a body on the floor and out of the walls, as built](physics-and-collision.md)
- [The audio engine: how every sound the app makes reaches the speakers](audio-engine.md)
- [Mods: what works for modders today, and the unwired mod loader](mods.md)
- [The dev IPC and the dev MCP endpoint: how scripts and AI sessions drive the running game](dev-ipc.md)
- [A headless, GPU-free, faster-than-real-time simulation runner (design, 2026-10-22)](headless-sim-runner.md)
- [Where the CPU frame goes: FarmingSystem and the untimed 19 ms](sim-frame-cost.md)
- [Concurrency / Multithreading Roadmap](concurrency-roadmap.md)
- [data_model.md](data_model.md)
- [The data folder after an update (BUG-163)](data-folder-updates.md)
- [The updater: how the app updates itself, as built](updater.md)
- [Update & Distribution Architecture (GitHub-Independent)](update_distribution_architecture.md)
- [HumanityOS Staged Download + Trusted Seeding Model](staged_download_and_trusted_seeding.md)
- [Downloadable packs: optional content the person chooses to fetch](downloadable-packs.md)
- [Platforms: HumanityOS on every device](platforms.md)
  (each system's free route, the phone app's rungs, the updater's rules and what protects a person;
  how it was built, the reviews and the measurements: [the build record](../history/2026-11-platforms.md))
- [The base service: HumanityOS running light in the background, tools opened from the tray (planned, 2026-12-13)](base-service.md)
- [The crash window: why the game stopped, with a report to send or copy (built 2026-12-31)](crash-window.md)
- [HumanityOS Linux: HumanityOS as the whole screen of a computer, never a distribution of its own (planned, 2026-12-16)](humanityos-linux.md)
- [Developing on macOS and Linux: what the dev tooling needs (feasibility, 2026-11-16)](cross-platform-dev.md)
- [system_inventory.md](system_inventory.md)
- [Multi-agent workflow](multi-agent-workflow.md)
- [HumanityOS v1.0 Game Engine Architecture](engine-architecture.md)
- [Game Engine Decision: HumanityOS](game-engine.md)
- [Rust Engine to WASM Architecture](engine-wasm.md)

## The renderer and how the world looks

- [The render frame: every GPU pass the 3D world draws, in order](render-frame.md)
- [Materials and pipelines: the megashader, its material types, classes, pipelines and bind groups](materials-and-pipelines.md)
- [Lighting: where the light in a frame comes from and how a surface adds it up](lighting.md)
- [Atmosphere and sky: the air, the Sun, the Moon and the stars as drawn](atmosphere-and-sky.md)
- [Clouds: the volumetric cloud deck as it runs today](clouds.md)
- [Lightning and thunder](lightning.md)
- [The sea's waves](sea-waves.md)
- [Water rendering: how the sea, lakes and the view underwater are drawn](water-rendering.md)
- [Clear pipes and tanks: you see the liquids move](clear-pipes-and-tanks.md)
- [Ground materials: what the planet's surface is made of up close](ground-materials.md)
- [Procedural trees: how a species row becomes a 3D tree, a card and a far stand](procedural-trees.md)
- [Plant impostors: a garden's trees seen from far off, as pictures lit live](plant-impostors.md)
- [The renderer roadmap: what is missing, the 2030 technique for each, and the order](renderer-roadmap.md)
- [Visual effects: the unreal ones, and the building blocks every effect shares](visual-effects.md)
- [Fountains, splashes and floods: moving water](water-effects.md)
- [The Theme page: how the whole app looks, in one place](theme-page.md)
- [The frame cost arc: where the frame goes, and the order to take it back](frame-cost-arc.md)
- [Graphics settings: every one says what it changes and what it costs](graphics-settings.md)
- [The HDR scene target (PRIORITIES TIER 0 item 3b)](hdr-scene-target.md)
- [Shadows from room lights, people and furniture](local-light-shadows.md)
- [Near sun cascades with the home as a caster](sun-cascades.md)
- [Room GI: per-room irradiance probes](room-gi.md)
- [Room finishes: trim, wall, floor and ceiling finishes, per room with a per-wall override](room-finishes.md)
- [Wall corners with mismatched thickness (diagnosed, fix deferred)](wall-corners.md)
- [World-space line overlays (the "orbit path" primitive)](line-overlays.md)
- [Camera system: the player's view in first person, third person and the orbit camera](camera-system.md)
- [The sky in every band, augmented senses, and the interactive sky](sky-spectrum-and-senses.md)
- [The Environment Program (clouds, water, atmosphere)](environment-program.md)
- [Environment fields: giving the world's effects a place and a size](environment-fields.md)
- [Cloud Depth: why the deck reads flat, and the fenced fix](clouds-depth.md)
- [The cloud sun-shadow cache (perf arc increment 1), interface contract](cloud-sun-shadow-cache.md)
- [Weather needs spatial extent](weather-spatial-extent.md)
- [Weather + water: the hyper-realism roadmap](weather-water-roadmap.md)
- [Real oceans (design, 2026-07-17)](ocean.md)
- [Foliage wind driven by the real weather](foliage-wind-from-weather.md)
- [Procedural Plants: seed to senescence from numbers](procedural-plants.md)
- [Every species gets a baked card](vegetation-cards-every-species.md)
- [Billboard bake generalization: any model gets a card](billboard-bake-generalization.md)
- [Terrain detail, cliffs, caves, Agartha (design notes, 2026-07-17)](terrain-detail.md)
- [Terrain draw batching](terrain-draw-batching.md)
- [NVIDIA SimReady props in the homes](simready-props.md)
- [Machine models made by scripts, in Blender](blender-models.md): and how a model draws with its own metal and gloss

## The world: the ship, homes, planets and maps

- [World frames and coordinates: where things are, in which numbers, from the ship's deck to the planets](world-frames-and-coordinates.md)
- [World load sequence: from the app's start and the Play press to the first drawn frame of the world](world-load-sequence.md)
- [Home and ship structure: how the mothership and a home are written as data and become walls, floors, doors and collision](home-and-ship-structure.md)
- [The mothership, the player's acre, and the crew](the-mothership.md)
- [The mothership master plan: the whole ship, where everyone lives, and the fresh start](mothership-master-plan.md)
- [The mothership's spec sheet: every size of the ship and of its sister ships, in the game and planned (written by the study's `spec.js`)](mothership-spec-sheet.md)
- [A ring's spec sheet: its size, how it feels, what stands on it, its air and light, in the game and planned (written by the same `spec.js` as the ship's)](ring-spec-sheet.md)
- [The disc's spec sheet: its docks, engines, tanks and yard, planned, and a stronger disc as an idea (the same `spec.js`)](disc-spec-sheet.md)
- [The outside of the mothership, a spec sheet of the look chosen on 2026-12-26: a lotus of armor at the bow, 39 big leaves cupped round the rings, the still rings, the dark side and the lamps (the same `spec.js`)](outside-spec-sheet.md)
- [Ship looks: ten painted looks of the mothership for people to vote on, each a data file for one painter; the bare ship stays the default](ship-looks.md)
- [A town's spec sheet: one eighth of a ring, its homes, center, trips and barracks, in the game and planned (written by its study's `spec.js`)](town-spec-sheet.md)
- [Mothership superstructure layout (vision + plan, 2026-06-29)](mothership-superstructure.md)
- [Ship superstructure: from one home box to a mothership](ship-superstructure.md)
- [Ship geometry: shapes as recipes, levels, real structure and real damage](ship-geometry.md)
- [The home grid: one person, one plot, one lift](home-grid.md)
- [One network: streets, rails, roads, lifts and what they carry, worked out from one list of kinds (plan, 2026-12-31)](ship-network.md)
- [Inside the ship: every kind of place, what stands in it, what it still lacks, and which pieces come first](ship-inside.md)
- [The home showcase: a copy of a home that others can walk through](home-showcase.md)
- [Joined homes: people who want to live together, with three layouts of a home for ten (plan, 2026-12-25)](joined-homes.md)
- [Who may come into your home: permits, knocking, an open house (a plan)](who-may-come-in.md)
- [Structural building pieces (stairs, ladders, elevators, teleporters, trains, roads)](structure-pieces.md)
- [Utility grid hierarchy -- home -> substation -> generator -> fleet (vision, 2026-06-29)](grid-hierarchy.md)
- [Habitat generation: spines and drums](habitat-generation.md)
- [The ship generator: every size from one order, colour-coded, side by side](ship-generator.md)
- [Ship homes, plots and moving goods](ship-homes-and-logistics.md)
- [The claim staff: you plant your own staff where you want to live (a plan)](claim-staff.md)
- [The arrival monument: a newcomer becomes somebody (a plan)](arrival-monument.md)
- [The needle that points home to Earth, and the flight map (a plan)](home-needle.md)
- [The minimum home: one studio on a spiral, growing to the one-person homestead, cattle and trees](minimum-home.md)
- [Room-purpose architecture](room-purpose-architecture.md)
- [Home machines: what stands in a home, laid out from data and run by the simulation](home-machines.md)
- [Utility wiring -- connection ports + cables/conduit with real specs](utility-wiring.md)
- [Node-based conduits -- Stage 1 (shipped v0.581, 2026-06-27; this was its implementation plan)](conduits-node-graph.md)
- [Spline routing: pipes, hoses and cables laid along surfaces, to code, shown in the AR layer](spline-routing.md)
- [Ship life support: the home's air and the garden's water as closed loops](ship-life-support.md)
- [The ship's animals: who can share ground, and a pasture belt round each ring (plan, 2026-12-22)](ship-animals.md)
- [The gene vault: a copy of life in every ring and disc (plan, 2026-12-22)](gene-vault.md)
- [The lamps at a stop: daylight between the stars, and what goes dim first (plan, 2026-12-23)](ship-lamps.md)
- [Closing the loops, from one person to all of humanity: the test plan (2026-10-23)](closed-loop-test.md)
- [Homestead self-sufficiency: the variables, and a model for the score](self-sufficiency.md)
- [The real grow tower: a wide spiral of stacked bricks that stands in the open and works with or without gravity (plan, 2026-12-23)](real-grow-tower.md)
- [Flood defense: doors by role, room kept for known members, and a puzzle under attack](flood-defense.md)
- [Shared building](shared-building.md)
- [Movement aboard: walking, standing and falling on the ship and on the ground](movement-aboard.md)
- [Gravity and movement: one vector, many sources](gravity-and-movement.md)
- [World interactions: what E does](world-interactions.md)
- [The build editor: editing your home, and building pieces in the world](build-editor.md)
- [Planet terrain: from a planet file to the ground under your feet](planet-terrain.md)
- [Planet vegetation: trees and grass on a planet's surface](planet-vegetation.md)
- [Voxel terrain on the icosphere (cliffs, overhangs, caves, digging)](voxel-terrain.md)
- [Agartha: the artificial planet (and per-planet physics in general)](artificial-planet.md)
- [Real-scale universe (vision)](universe-scale.md)
- [Cosmos Architecture](cosmos-architecture.md)
- [Whole-Earth maps: one grid for the map and the ground](whole-earth-maps.md)
- [The Maps Ladder](maps-ladder.md)
- [Multi-Scale Map Redesign](maps-multi-scale.md)
- [Maps: zoom from the solar system to your bunk](maps-zoom-to-anything.md)
- [OSM 3D Extrusion: the build plan (maps ladder rung 3, increment 2)](osm-extrusion-plan.md)
- [Leaving the ship: down to a planet and back](leaving-the-ship.md)
- [Between planets: designing for light speed, and what it gives Earth now](interplanetary.md)
- [Drone mining: distant asteroids are the ship's ore, drones fetch it, and anyone may fly one](drone-mining.md)
- [Slag: every use aboard the fleet, and why mining's waste is an endless sink](slag.md)
- [The game's setting and its intro: why the fleet is between the stars, and how you arrive](game-setting-and-intro.md)
  (the drafts, the first answers, the questions as asked and the sources:
  [the record](../history/2026-11-game-setting-and-intro.md))
- [The departure: watching the strike from Mount Rainier, then the journey to the Kintsugi](intro-departure.md)
  (the physics in full, its working and its sources: [the record](../history/2026-12-intro-departure.md))
- [The forward operating base: the fleet's colony in a lava tube on Agartha (proposal, 2026-12-20)](forward-operating-base.md)
- [First Playable: multiplayer co-presence gap list](first-playable.md)

## The simulation: gameplay rules

- [Activities: every minigame that makes up the one game](activities.md)
- [Game modes: what ships, what is designed, what is missing](game-modes.md)
- [Engagement Modes: How Players Meet Their Needs](engagement-modes.md)
- [The game clock: one clock for the garden, the body, the air and the sky](game-clock.md)
- [The farm on its own clock: exact long steps, then events, then computed when looked at](farm-clock.md)
- [Farming: the crop model, from seed to basket](farming-crop-model.md)
- [The starter survival garden: the fewest crops, the least space, everything plants can give](survival-garden.md)
- [Farm animals: what a kept animal needs, what it gives, and how it is cared for](farm-animals.md)
- [Cooking: heat, time and doneness](cooking.md)
- [Ingredients and labels: a real-life ingredient record, and a label reader that runs on your own device](ingredients-and-labels.md)
- [Crafting: recipes, hand tools, grades and the craft queue](crafting.md)
- [Ore to parts: real rock, feedstock, and 3D printing as the way most things are made](ore-to-parts.md)
- [Pulleys: the block and tackle as real gear](pulleys.md)
- [Building in the world: the rules a built piece follows](building-in-the-world.md)
- [Construction Architecture (next-generation)](construction-architecture.md)
- [Realistic fire props, fire, smoke and gases (and, second, asteroid impacts)](fire-props-and-combustion.md)
- [The body and its health: vitals, wounds, illness, treatment, falls, sleep and intake](body-and-health.md)
- [Body heat](body-heat.md)
- [Death and your pack](death-and-your-pack.md)
- [Respawn and revival: the field lifeline, Hardcore's costs, and magic](respawn-and-revival.md)
- [Creatures and combat: damage, hits, death, loot and creature behaviour as built](creatures-and-combat.md)
- [AI rooms: a public chat room for each AI that works on HumanityOS (a plan)](ai-rooms.md)
- [Combat on two rings: a range on the front ring, a fight on the back ring (a plan, in pieces of one pull request each)](combat-on-two-rings.md)
- [Alien invasions: endless attackers from data, an attack from first warning to clean-up, other forms of existence, and raids on derelict stations (direction decided 2026-12-22)](alien-invasions.md)
- [Drills: practice for a fire, a power failure, an air leak or an attack, where nothing is really damaged (a plan)](drills.md)
- [Detection & sensing -- multi-modal "seeing" (sight / RF / smell / sound / seismic)](detection-sensing.md)
- [Vehicles and flight: driving a vehicle, and the gravity a body feels aboard](vehicles-and-flight.md)
- [The ship's stores, and why there is no money in the game](ship-stores.md)
- [The colonies: Earth and the mothership, Earth's real market, and what drones mine](colonies.md)
- [economy_model.md](economy_model.md)
- [Stuff: what you own, and where it is](stuff.md)
- [Containers that remember what they held](containers.md)
- [Loadouts: the body as a host, containment that means something, and the loadout designer](loadouts.md)
- [Door / wall LOCKS](locks.md)
- [Skills: the base set, how a skill levels, what a level gives](skills.md)
- [Progression: skills, abilities, gear](progression-skills-gear.md)
- [Survival quest chains: water, food, warmth, air, cleanliness, first aid and rest](quest-chains.md)
  (each fact's sources and the build notes: [the record](../history/2026-10-quest-chains.md))
- [Offline progression](offline-progression.md)
- [The world save: what a home's save file holds, where it lives, how it is kept safe](world-save-format.md)
- [Resource budgets: allocate your machine](resource-budgets.md)
- [Sim-Realism Roadmap — master gap-analysis + build order](sim-realism-roadmap.md)
- [Educational Gameplay: Design Philosophy](educational-gameplay.md)
- [education_model.md](education_model.md)
- [Gameplay loop map](gameplay-loop-map.md)
- [Decision briefs: the queued taste calls](decision-briefs.md)
- [Playing without the 3D world: Your home on any device](companion-play.md)

## Characters, crowds and AI

- [Bodies from bones and muscles: photographed skin, a slider for each muscle, creatures later](bodies-from-bones.md)
- [Character animation: one body, from the player to a ship of crew](character-animation.md) (how each
  rung was built and measured: [the build record](../history/2026-11-character-animation.md))
- [Play and Characters: the WHO/WHERE restructure](play-characters.md)
- [Play's pages: your character, your worlds and their settings, the save editor, the aim upgrade](play-pages.md)
- [Characters, profiles, and save custody](character-and-save-custody.md)
- [Characters and servers: self-custodial vs server-authoritative (open vs closed)](characters-and-servers.md)
- [Crowd navigation](crowd-navigation.md)
- [Crowd simulation: how a mothership holds a population](crowd-simulation.md)
- [NPC crowd stress test: groundwork design note](npc-crowd-stress.md)
- [Embeddable AI: talking characters, a helper and a computer voice, on your own computer, never required](embeddable-ai.md)
- [ai_interface.md](ai_interface.md)
- [VR Integration & Indoor Positioning](vr-tracking.md)
- [The play journal: what happened while you played, readable by an AI](play-journal.md)
- [Preserving: drying, canning and salting against spoilage](preserving.md)

## Media, music and screens

- [Music and the ship's hum: a calm score composed live, tuned to A = 432 Hz](music.md) (the plans,
  measurements and rungs behind it: [the build record](../history/2026-11-music.md))
- [The Music page: listen, explore, written music, your music, the orchestra](music-page.md) (the
  earlier layouts and how each rung was built: [the build record](../history/2026-11-music-page.md))
- [The score player: written music stored as MEI, played on our own instruments](score-player.md)
- [Loudness: every sound at the loudness of its kind, and the volume a video starts at](loudness.md)
- [The media player core (in-world screens ladder, rung 5)](media-player.md)
- [In-world screens: native pages on displays in the 3D world](in-world-screens.md)
- [Streaming: capture, encode, transport](streaming.md)
- [Social links, "streaming live now", and watching on in-game screens](stream-live-status.md)
- [Studio and Watch: streaming in and around the Chat page](studio-watch.md)
- [An embedded browser engine on an in-world screen: the measurement](embedded-browser.md)
- [The Readable Web](readable-web.md)
- [Voice messages](voice-messages.md)
- [Emoji: one set of pictures for both apps](emoji.md)
- [The 3D model viewer](model-viewer.md)
- [The model inspector](model-inspector.md)

## The app: pages, widgets and the website

- [The GUI frame and page model: how the desktop app's pages are held, chosen and drawn](gui-architecture.md)
- [HumanityOS UI System](ui-system.md)
- [Words (i18n): every word a person reads, by key, from one file for both apps](words-i18n.md)
- [Languages: translating the app together, a language game, and a dictionary (a plan)](languages.md)
- [Typography: one typeface, and why the dyslexia font is not it](typography.md)
  (the rules, the numbers to hold to, what is still open, and how every writing system is drawn; the
  evaluations, their studies and the measurements: [the record](../history/2026-09-typography.md))
- [The markdown reader: drawing documents in the app and on the website](markdown-reader.md)
- [The web shell: how the website's pages load and share one frame](web-shell.md)
- [Web ⇄ Native Parity: rebuild plan](web-native-parity.md)
- [Navigation redesign: the Menu button, the breadcrumb, the bell and the Notifications page](navigation-redesign.md)
- [Every page's guide, on the page: where it stands, its tab when folded, the words](page-guides.md)
- [Spec sheets: one sheet for every kind of thing, with a live picture you can change](spec-sheets.md)
- [Navigation: the double top menu, the layers, the six questions, and Back and Forward](navigation.md)
- [The top menu, the game buttons, and the Humanity page as the overview](top-menu-and-game-pages.md)
- [The bottom of the app screen: an unfinished-software warning, a chat footer, an Overview page](app-bottom-strip.md)
- [The website's front door: a title screen with tools in it](front-door.md)
- [The Humanity Page: the mission of our civilization](humanity-page.md)
- [The Settings page: every personal choice, in one scrolling page, saved and reloaded](settings-page.md)
- [The Server Settings page: one server's settings, in tiers by who may use them](server-settings-page.md)
- [The Files page: one page for the files on this computer, on a server, and in between](files-page.md)
- [Media showcase (design, 2026-10-10), now the Files page](files-showcase.md)
- [The Apps page: your games, HumanityOS's tools, other programs and help, in six coloured parts](apps-page.md)
- [The developer pages: the tools for building, debugging and inspecting HumanityOS from inside it](dev-pages.md)
- [Cheats: one page for every cheat, its switch, and what it grows into](cheats.md)
- [Unlocking the key and handling the recovery phrase: the screens a person sees](unlock-and-recovery-phrase-ui.md)
- [Chat layout: web view rebuilt to mirror native (sync backbone)](chat-layout.md)
- [Notifications](notifications.md)
- [How-to: step-by-step procedures for real life, the game and this platform](how-to.md)
- [The Library's catalog of things](library-catalog.md)
- [Projects System](projects.md)
- [Tasks: mine, shared with people I choose, and a server's board](tasks.md)
- [Homes as Profiles](homes-as-profiles.md)
- [Feature Web Design](feature_web.md)

## The server, the network and accounts

- [The relay: how the server carries a message, end to end](relay-architecture.md)
- [Relay request checks: how the server decides a request is genuine and within limits](relay-request-checks.md)
- [The desktop's network side: sockets, requests, peer links and what happens offline](desktop-network-client.md)
- [Storage Architecture](storage-architecture.md)
- [Identity Architecture](identity.md)
- [Accounts on a server: a key you hold, a name the server remembers](accounts-on-a-server.md)
- [Names in any alphabet: one alphabet a name, and no lookalikes](names.md)
- [Key cards](key-cards.md)
- [Client-Side Identity Keys With Server Verification](client_side_identity_keys.md)
- [Recovery through trusted people](recovery-through-trusted-people.md)
- [The server's owner: one key, claimed once, handed on deliberately](server-owner.md)
- [Direct messages: sealed mail in the recipient's mailbox, kept on their own devices](direct-messages.md)
- [Forward secrecy and disappearing messages for direct messages](dm-forward-secrecy.md)
- [Unpairable direct messages: your own copies off the server, and cover traffic](unpairable-dms.md)
- [The Outbox and the Inbox: post once everywhere, read every reply in one place](outbox-and-inbox.md)
- [The chat's channels: #global, #feedback, and #local as a channel row](chat-channels.md)
- [Chat access levels: who can read and who can post in each channel](chat-access.md)
- [Chat that respects prepaid data and weak connections](chat-data-saving.md)
- [Calls and voice rooms: how a call connects, through the server, and how its sound is made](calls-and-voice-rooms.md)
- [The Files page's server half: what the relay stores, its limits, takedowns and resumable uploads](files-server.md)
- [Files at scale: pieces, swarms and fair shares](file-transfer-at-scale.md)
- [Synced folders: a folder kept the same on all my devices](synced-folders.md)
- [Device Mesh: design](device-mesh.md)
- [P2P Groups: Design](p2p-groups.md)
- [Hybrid Network With Mandatory Relay Fallback](hybrid_network.md)
- [Federation Activation: design](federation-activation.md)
- [Federation UX: servers, the Commons, and how multi-server chat should feel](federation-ux.md)
- [Snow: lying deep, trodden, and played with](snow.md)
- [Open sky: how much of the sky each place on a planet sees, and what the ground wears](open-sky.md)
- [Astral projection: out of your body as a ghost](astral-projection.md)
- [A camera's blur, and photo mode](camera-blur.md)
- [Render scale: a smaller world, built up to the window's size](render-scale.md)
- [The look of the picture](picture-looks.md)
- [HDR displays: brighter than white](hdr-display.md)
- [See-through things in their true order](see-through-order.md)
- [The near shade: corners, under tables, and where a cup stands](near-shade.md)
- [Surface relief: stones, bark, bricks and boards that stand out](surface-relief.md)
- [Light in the air: dust, fog and smoke](lit-air.md)
- [Surface marks: stains, scorches, prints and wear](surface-marks.md)
- [Surface finishes: skin, cloth, clear coats and eyes](surface-finishes.md)
- [Mirrors: a planar reflection](mirrors.md)
- [Telecommunications -- data media (copper / WiFi / fiber / ...) with real specs + consequences](telecom.md)
- [In-App Ops: design](in-app-ops.md)
- [Server → Services (operator feature + daemon toggles)](services-toggles.md)
- [Hide and keep: a reported post out of view at once, a sealed copy for the hotline](hide-and-keep.md)
- [Credentials, DIDs, trust and selective disclosure: the /api/v2 identity layer as it exists](credentials-and-trust.md)
- [Canonical Encoding and Hashing Standards](canonical_encoding_and_hashing.md)
- [Tiered signing: release signing and governance re-vote signing](signing-tiers.md)
- [HumanityOS Platform Architecture](platform-architecture.md)

## Community, safety and governance

- [Organisations: a group that runs itself](organisations.md)
- [Contributions: giving something you made to HumanityOS from the app, reviewing it, and logging it](contributions.md)
- [Roles System (data-driven custom roles + per-role capabilities)](roles-system.md)
- [A server's gameplay rules](server-rules.md)
- [Blocking, safety settings, reports and who can see your address](blocking-and-safe-mode.md)
  (every rule that protects a person, and the messages behind each; the survey, the options and the
  proofs: [the build record](../history/2026-10-blocking-and-safe-mode.md))
- [Names in the shared world: who sees yours](names-in-the-world.md)
- [Per-person controls: your settings for one person](per-person-controls.md)
- [Signed Moderation Logs And Space-Declared Authority](signed_moderation_logs.md)
- [design/action_log.md](action_log.md)
- [Scheduled re-votes](scheduled-revotes.md)
- [Votes one can choose in, and a vote that leads to another](votes-with-choices.md)
- [Laws: location-aware rules and rights](laws.md)
- [The privacy notice, the 404 page and the share previews](privacy-notice.md)
- [Check a coin: what the blockchain says about who can change one](coin-check.md)
- [The crypto wallet: removed on 2027-01-01, and the way out for coins in one](wallet.md)
- [The Market: a federated directory of providers and offerings](market-directory.md)
- [Real products: real makers' goods in the Market](real-products.md)
- [Your earnings: what you earned, paid and sold, kept on your own device](earnings.md)
- [A price over time: candles or a line, and where old prices come from](price-chart.md)
- [Funding & Donation System](funding.md)
- [Live funding: what donations bring in against what the project costs](live-funding.md)
- [The Money page: one address for what comes in, what goes out, its history, and the coin checker](money-page.md)

## Product direction and reach

- [The everyday suite: what Microsoft's services do for people, and our route to each](everyday-suite.md)
- [A village pilot on phones: what would stop daily use, and what to build first](mobile-pilot.md)
- [The tester's path on a phone (2026-11-27)](phone-tester-path.md)

## Superseded documents

The superseded design documents were deleted on 2026-12-19 (the docs condense pass, CLAUDE.md's Keep
It Stupid Simple rule), once each successor held their decisions. Each successor ends with "Earlier
documents this replaces", naming the commit where the old text can still be read:
[DESIGN.md](DESIGN.md) (architecture.md, engine_entrypoints.md),
[activities.md](activities.md) (gameplay-loops.md),
[library-catalog.md](library-catalog.md) (knowledge_tab_architecture.md),
[files-showcase.md](files-showcase.md) (library.md),
[blocking-and-safe-mode.md](blocking-and-safe-mode.md) (report-system.md),
[accounts-on-a-server.md](accounts-on-a-server.md) (server-membership.md),
[materials-and-pipelines.md](materials-and-pipelines.md) (shader-organization.md),
[studio-watch.md](studio-watch.md) (studio-streaming.md, its first vision moved in),
[embeddable-ai.md](embeddable-ai.md) (tiered_ai_system.md),
[characters-and-servers.md](characters-and-servers.md) (two_timeline_offline_model.md) and
[web-native-parity.md](web-native-parity.md) (web_vs_native_capabilities.md).

## Dated records: audits and increment plans

- [A newcomer's first hour, walked on the website (2027-01-01)](first-hour-2027-01.md): the list, the worst first, each with its place and department
- [A new player's first hour, with stakes on (audit, 2026-10-04)](first-hour-audit-2026-10-04.md)
- [Gardening, crafting, inventory and storage: what exists, what is missing](gameplay-gaps-2026-09-25.md)
- [What a person can actually play today](playable-assessment-2026-09-19.md)
- [Page audit, 2026-11-24: every page a person can visit, and whether they can find it](page-audit-2026-11-24.md)
- [Page walk, January 2027: every page of the app and the website in pictures, with marks, the ten worst first](page-walk-2027-01.md)
- [UI review (2026-06-21)](ui-review-2026-06-21.md)
- [WCAG 2.1 AA audit of HumanityOS (desktop app and website)](wcag-audit-2026-10-23.md)
- [World audit, 2026-11-06: everything placed in today's game world](world-audit-2026-11-06.md)
- [BUG-191 build plan: people's apps sign the copy of their profile that other servers keep](bug-191-profile-copies-plan.md)
- [Media, round 5: build plan](media-round-5-plan.md)
- [Increment 5 build plan: building only on your own plot](ship-homes-increment-5-plan.md)
- [Increment 5b build plan: the household page, and walking into a permitted plot](ship-homes-increment-5b-plan.md)
- [Increment 6 build plan: the starts as data, the Cabin, the mess hall](ship-homes-increment-6-plan.md)
- [Increment 7 build plan: stacked homes and decks](ship-homes-increment-7-plan.md)

## Folders

- [intro-departure/](intro-departure/): the script that computes every strike figure of
  [intro-departure.md](intro-departure.md) (`impact.js`), and its saved output.
- [sun-cascades-wip/](sun-cascades-wip/): draft code for the sun's shadow cascades, kept as the record
  [sun-cascades.md](sun-cascades.md) and PRIORITIES cite; not compiled.

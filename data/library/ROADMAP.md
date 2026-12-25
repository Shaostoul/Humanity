# HumanityOS Roadmap

> **STRATEGIC roadmap. For what is being worked on RIGHT NOW, read
> `docs/PRIORITIES.md`,** which is the tactical list and moves far faster than
> this file. This document is the themed, public view; when the two disagree,
> PRIORITIES is newer.
>
> **This is the source of truth for where HumanityOS is going.** It is both
> the public roadmap (so anyone can see what we are building and why) and the build
> to-do list (the maintainers work the items here in order). When the to-do list
> changes, this file changes, and the public roadmap at
> [united-humanity.us/roadmap](https://united-humanity.us/roadmap)
> updates with it. One list. Everyone sees the same thing.

**Mission:** end poverty and unite humanity, by giving every person (and every AI)
free tools to meet their own needs: water, energy, food, shelter, knowledge, and a
voice. Not a startup. Infrastructure for civilization. Everything here serves that.

## How to read this

Every item carries a status tag:

| Tag | Meaning |
|-----|---------|
| `[done]` | Shipped and live. You can use it today. |
| `[building]` | Actively being worked on right now. |
| `[next]` | Immediately queued, starts as soon as the active work lands. |
| `[planned]` | Designed and committed, not started yet. |
| `[future]` | On the long horizon. Real, but not scheduled. |

Versions in parentheses (like `v0.342`) mark when something shipped. The full
release history lives in `git log` and `docs/history/`.

This roadmap is **strategic** (the themes below). The day-to-day "what gets touched
this hour" detail lives in the maintainers' journal
(`data/coordination/orchestrator_state.json`).

---

## Right now

The active queue, strict-ranked. The top item is what is being worked on next.
Tactical, per-iteration detail lives in `docs/PRIORITIES.md` and
`data/coordination/orchestrator_state.json`; this is the strategic summary.

**Since 2026-12-04 the communication app comes first** (operator: "Let's focus on the communication
app side of things for now. Since this will be the most appealing to most people."). Item 1 below
outranks the game items under it, which are paused where they stand until the operator changes
the order (PRIORITIES TIER 0, "NOW"). Synced from PRIORITIES on 2026-12-18.

1. `[building]` <!-- now_talk chat --> **The communication app first: calls, phones, then organizing.** Calls that
   stopped after one or two, the website's mute, lost-audio repair and Send my log, and the fixes
   that would stop real people on phones (whole-app updates, the hang on reopening, swipe typing and
   emoji, notifications after a restart) all shipped in v0.1588.0; calls over TCP and TLS on port 443
   are live on united-humanity.us since 2026-12-09. What remains of the first two steps is one
   test session on a phone. NOW: organize and vote. Organisations rung 3 (events in the one
   Calendar, the organisation's chat and announcements in the one Chat) was built in both apps on
   2026-12-14; votes with the minute book (rung 6a) are being built. NEXT, in the operator's order:
   the village server (federation between servers run by different people, private messages across
   servers), marketplace polish, money. Detail: `docs/PRIORITIES.md` TIER 0,
   `docs/design/organisations.md` and `docs/design/mobile-pilot.md`.
2. `[building]` <!-- now_worlds globe --> **Planet-scale rendering realism**, the arc the project has been built
   around since v0.85x. SHIPPED: chunked-LOD Earth at true 1 m scale, live NASA weather
   and seven cloud families, Gerstner oceans, a real sun shadow map, SSAO, god rays and
   triplanar ground; then the realism pass (physical atmosphere, the ocean rework with
   depth-baked shorelines, synthesized Moon/Mars/Pluto terrain, geomorph LOD crossfades,
   a sky-view LUT); then the cloud arc, where the rosette and then the orbital "TV
   static" were each root-caused and fixed (v0.1326.0): cloud edges now widen with the
   sample footprint, so an edge seen from orbit stops being a per-pixel coin flip. Since
   then: weather is a place with a position and a radius rather than one global setting
   (v0.1330); the night-side coast glow was traced to one frame-wide number and fixed
   (v0.1331); continent-sized cloud sheets now break into fronts and storm arcs (v0.1333
   to v0.1337); the aurora has its own light pass drawn after the clouds, so the cloud
   deck no longer erases it (v0.1382); and daylit clouds are lit through each step of the
   march, so they read white instead of greyer than the desert below (v0.1384).
   NEXT, in order: the rest of weather-as-a-place (disasters you can see, then
   temperature, pressure and wind as fields); cloud structure (a baked weather field and
   a realistic mix of cloud types); cloud grain at the dusk line; a high-dynamic-range
   scene target to end the banding in dark gradients; light in the ship's rooms (bounce
   light, and the home casting sun shadows); then the far-rung gates, the deeper cloud
   work that is merged but not yet switched on. After those, from the frame-cost arc: a
   pipeline cache, a near-tree level-of-detail ladder, and light clustering.
3. `[building]` <!-- now_screens monitor --> **In-world screens: the app's pages as touchscreens in the 3D world.**
   SHIPPED (v0.1313 to v0.1325): a wall screen draws the real inventory or tasks page
   (the same page, the same data, not a picture of it) and takes look-and-click, scroll
   and typing; a screens den with six live walls (the great room's east end since
   2026-11-13); an in-game camera post; a purpose-built WebM/AV1/Opus player with
   spatial audio, click-to-pause and a seek bar you can scrub; and the readable web (HTML parsed and drawn by us, no
   JavaScript, no Chromium), off by default, with `data/web/sites.json` recording per
   site whether embedding it has been reviewed, enforced by a placement gate (a site
   whose terms forbid it is never shown, an unreviewed one says so). NEXT: playback
   synchronised between players, and subtitles. Design in
   `docs/design/in-world-screens.md`, `readable-web.md`, `media-player.md`.
4. `[building]` <!-- now_playable games --> **Make the game legible and durable.** An honest assessment against the
   code (`docs/design/playable-assessment-2026-09-19.md`) found eleven loops that close
   end to end, and that what was missing is the layer between the simulation and the
   person. Done since: what you build is saved, and crops, crafts, machines, the mining
   drone and animals catch up by the time you were away; food, water, energy, air and
   body temperature are on the HUD; crop speed is a setting; and built things work (a
   furnace smelts, a bed sleeps the night, a chest holds items). Alongside it, with the
   spaceship chosen first, the ship's life support became real closed loops and the
   body keeps itself warm by a real heat balance. Building became real in September 2026:
   a piece goes in your hands with a see-through ghost, on the ship or a planet's ground;
   what you build is solid and can be taken down again; doors and windows set into walls;
   walls on uneven ground meet the roof; and a roof on three walls keeps the wind off only
   with its open side away from the wind. Remaining: a scripted first run; a second storey,
   which needs standing on what you built; and a fire to keep warm by.
5. `[planned]` <!-- now_people person --> **Populate the ship, and seat a dozen players.** Simple AI inhabitants who
   live their lives in a mothership sector (aggregate population, a derived roster, an
   embodied set only for what you can see, so cost scales with what is visible rather
   than with who lives there), and co-op that seats at least a dozen. Honest gap first:
   nothing in the engine can path an agent around a wall yet, and there is no skeletal
   animation, so a crowd today would be sliding markers. Design in
   `docs/design/crowd-simulation.md` and `docs/design/game-modes.md`.
6. `[planned]` <!-- now_together users --> **Multiplayer co-presence + the character selector**, paused behind the
   graphics arc. Client wiring shipped (v0.472): two players share the VPS world, stream
   position, and see each other as avatars; pending a two-player live test. Remaining:
   nameplates, the world-snapshot prefill, and the CHARACTER LAUNCHER (self-custodial
   LOCAL vs server-authoritative SERVER characters, open / closed / hybrid). Design in
   `docs/design/characters-and-servers.md`.
7. `[next]` <!-- now_by_hand key --> **Operator-held:** sign the published releases (the desktop updater only
   offers signed builds, and v0.1313 onward are unsigned), **GitHub branch + tag
   protection on `main`** (deploy auto-pushes to the live relay with no approval gate),
   and the backup-restore drill.

---

## Survival and self-sufficiency

The heart of the mission: in-game systems that map to real-world systems a person can
actually build, then a parts list to build them, then (last) the app monitoring and
automating the real thing.

- `[done]` <!-- crafting crafting --> Crafting loop, mine to refine to craft, with a 2-tier ore to ingot to
  alloy chain (v0.329 to v0.333).
- `[done]` <!-- cooking flame --> Cooking, nutrition, and vitals: eat, decay, conditions, well-fed (v0.330).
- `[done]` <!-- gardening leaf --> Gardening: plant, water, harvest, with a Garden panel (v0.331).
- `[done]` <!-- asteroid_mining rocket --> Drone and asteroid mining: commission, trip, mine a finite asteroid,
  deliver (v0.332).
- `[done]` <!-- real_materials box --> Real amounts of material: metal, plastic and glass by weight, asteroid rock
  taken apart by a refinery, 3D printers, a recycler and a rolling mill at home, a
  mining tug, and the yard that builds the ship's next ring (2026-12-22).
- `[done]` <!-- skills star --> Skills and XP, with tech-unlock gating and a quest chain (v0.340 to v0.342).
- `[done]` <!-- grow_towers leaf --> Aeroponic towers end to end: curated configs, a compatibility check, a 3D
  placeholder, the inventory tree, plant to grow to harvest, and a real-world parts
  list (v0.382 to v0.394).
- `[done]` <!-- seeds seed --> Seed economy: survival mode consumes seeds, a starter grant, and a harvest
  that returns seeds so the loop sustains itself (v0.398 to v0.399).
- `[done]` <!-- home_designs blueprint --> Homestead designs: the Fibonacci self-sufficient blueprint as a browsable
  design, plus a self-sufficiency model (coupled energy / water / food / waste loops)
  (v0.379 to v0.380).
- `[done]` <!-- saving save --> Save and load: offline progress (inventory and skills) now persists between
  sessions (v0.381).
- `[done]` <!-- ways_to_grow grid --> Garden plot-types registry: each way of growing is a data entry
  (`data/garden/grow_media.ron`: aeroponic towers, grain trays, soil and oilseed beds,
  mushroom racks, aquaponic tanks, and legume, tuber and oilseed fields), moddable with
  no code change (v0.508, extended through v0.1367).
- `[done]` <!-- deep_gardening droplet --> Gardening depth: yield follows season health, light and grow lights, N-P-K
  and a nitrogen loop, pests with integrated pest management, per-crop nutrient
  removal, soil pH, pollination, weeds, humidity and fungal disease, and plants drawn
  at their real spacing, from cited extension and USDA sources (v0.1350 to v0.1378).
- `[building]` <!-- ship_air weather --> Ship life support: air handlers return the water the crops breathe out
  to the tanks, carbon dioxide and oxygen are a mass balance with a scrubber modelled
  on the ISS's, the mushroom tents' own carbon dioxide counts, and there are two modes
  (Station-supplied and Realistic). The energy meter is honest (solar and wind counted
  at the home's real site, the generator shown apart as a backstop) and batteries carry
  the night. Not closed yet: neither home's energy budget balances in either mode and
  neither grows all its food; how to close them is the operator's call (v0.1377 to
  v0.1384).
- `[done]` <!-- time_away moon --> Beds, chests and time away: a built bed sleeps the night, a built chest
  holds items across restarts, and the Barn's automated machines, the mining drone and
  livestock catch up by the time you were away, in single player; the multiplayer
  server clock is still to come (v0.1387).
- `[done]` <!-- body_heat heart --> Body heat: the Gagge two-node heat balance (body heat, clothing, wind,
  humidity, wet clothes, sweating and shivering), in a Forgiving default mode and a
  Realistic one. Rest is a short nap; only a bed restores energy (v0.1388).
- `[building]` <!-- library_guides journal --> The Library curriculum: plain-language guides to real skills, tied to
  their sources. The newest, Growing Mushrooms and Testing and Correcting Soil, were
  also checked claim by claim by an independent pass; more are being written. About
  90 of 143 topics still have no guide.
- `[planned]` <!-- first_day steps --> First Playable arc: persistence depth, a 3D vitals HUD, walk-up
  stations, death and respawn, and a guided first day.
- `[future]` <!-- real_home home --> Real-hardware control layer: bind a home to real monitoring and
  automation hardware (for example real aeroponics, solar, water), the north star
  where the game becomes the control panel for your actual homestead.
- `[future]` <!-- home_sensors network --> Open sensor protocol: a simple JSON-over-HTTP spec so a 5-dollar ESP32
  feeds your real pH / EC / temperature / water readings into the live home sim, the
  exact moment the game becomes the control panel for your actual homestead.
- `[future]` <!-- disasters warning --> Disaster Mode: aim the disaster / weather / hydrology / atmosphere systems
  at real preparedness, a location-personalized prep plan computed from the codex and
  your battery days-of-autonomy.
- `[future]` <!-- parts_lists clipboard --> Parts-list-to-real: for every buildable system, a refined bill of
  materials you can 3D-print, buy, or trade for.

## Identity and privacy

You own your identity and your data. No sign-up, no passwords stored on any server, no tracking. Even the
server operator cannot read your private messages.

- `[done]` <!-- your_key key --> Post-quantum identity: a Dilithium3 / ML-DSA-65 key derived from a BIP39
  24-word seed (which is also your Solana wallet). The canonical crypto details live
  in `docs/reference/cryptography.md`.
- `[done]` <!-- private_messages lock --> End-to-end encrypted DMs: pure Kyber768 / ML-KEM-768 to BLAKE3-KDF to
  AES-256-GCM. The relay stores only ciphertext.
- `[done]` <!-- locked_keys shield --> Encrypted vault (PBKDF2 600k both clients) with three auto-unlock modes.
- `[done]` <!-- recovery_phrase lifebuoy --> BIP39 24-word recovery, so losing a device never locks you out forever.
- `[done]` <!-- trusted_people users --> Recovery through trusted people (v0.1541.0): a few friends you chose earlier each
  keep one locked piece of your recovery phrase and send it back after checking by phone or in
  person that it is really you. No one piece is any use alone, and the server cannot read them or
  learn who your trusted people are. In Settings > Account and at /recovery on the website.
- `[done]` <!-- proof check --> Proof-of-possession at connect: a signed challenge-response before the
  relay binds your identity (closes identity spoofing).
- `[done]` <!-- signed_updates download --> Release signing: a hybrid Ed25519 + Dilithium3 signature on every release
  (both must verify), so a compromised GitHub or a stray tag can never push code to
  your machine (v0.418 to v0.421).
- `[done]` <!-- less_kept eye-off --> Member-directory opt-out, plus the rest of the 2026-08 privacy arc:
  sealed-sender DMs (the relay stores no sender and no DM social graph), removal
  of the server-side follows graph, client-held friendship certificates, DM size
  padding, encrypted backups, EXIF stripping on upload, and an opt-in Tor onion
  service. A privacy setting so you can join a server
  without appearing in its public member list, with a user-facing toggle.
- `[planned]` <!-- characters user --> Self-custodial vs server-authoritative characters: your identity and look
  are always yours; a server holds your in-world progression only when you choose its
  closed realm (open vs closed Battle.net). Designed in
  `docs/design/characters-and-servers.md`.
- `[future]` <!-- second_device phone --> Multi-device key sync: authorize a second device by QR or short code over
  an encrypted channel (part of the device mesh).
- `[future]` <!-- skill_passport profile --> Skill Passport: a portable, offline-verifiable, post-quantum proof of
  competence (W3C-style credential, but federated and PQ), direct infrastructure for
  the unbanked and undocumented.
- `[future]` <!-- prove_part eye --> STARK selective disclosure: prove a fact about yourself without revealing
  the underlying data.

## Communication and federation

Talk, meet, and organize without a gatekeeper. Servers are meeting places, not owners
of your identity, and your identity is portable across all of them.

- `[done]` <!-- chat chat --> Chat: channels, threaded replies, reactions, pins, search, and direct
  messages.
- `[done]` <!-- web_calls phone-call --> Voice and video calling on the web (WebRTC with screen share). Since v0.1470 calls and
  voice rooms go through the server's own call forwarder, so nobody in a call sees another
  person's network address, and Google is no longer asked for anything (calls work once the
  server's call port is opened). Since 2026-10-22 each person chooses how their own calls
  connect, on both apps: Private (the default), Direct (device to device where possible, the
  people in the call see your address), or Direct also asking a public address service you pick.
- `[done]` <!-- staying_safe shield --> Safety tools, on both clients (v0.1465 to v0.1473, design
  `docs/design/blocking-and-safe-mode.md`): safe by default, with "who can reach me" for
  messages, calls and trades and a Message, Call and Trade tick per friend; Block (they are not
  told); reports the admins can check against the sender's own signature; help outside the
  server for a child or someone in danger; warnings on messages, checked on your device only;
  your recovery phrase stopped before it is sent; and a protected setup, a PIN lock a parent can
  put on a device's safety settings. Never described as making anyone safe, and it checks no
  one's age (dated findings in `docs/reference/findings/`).
- `[done]` <!-- group_reports block --> Safety follow-ups (v0.1475.0): a report about a group reaches the group's creator,
  whose app checks it against its own copy of the group and can remove the person; and a server's
  admins can erase everything it stores about a member (v0.1474.0).
- `[planned]` <!-- hidden_unlock eye-off --> Camera-safe sign-in: unlocking without typing a PIN or passphrase where a
  camera or a stream could see it (options in PRIORITIES, waiting on the operator's pick).
- `[done]` <!-- groups users --> Peer-to-peer groups: signed objects, end-to-end encryption, and a group
  that behaves like a channel, on both web and native (Phases 1 and 2).
- `[done]` <!-- profile_copies copy --> Signed profile replication: your profile reaches the servers linked with yours,
  so there is no single home server to lose. Your own app signs the copy they keep, and it
  holds only what anyone may see: a field you keep for friends is left blank. A linked
  server that was down catches up when its link returns, and going unlisted or erasing
  your own account takes your profile off them (BUG-191, fixed 2026-10-12) (v0.1490.0).
- `[building]` <!-- same_website website --> Web-to-native parity: rebuilding the web chat view to mirror the native
  app one-to-one (Track W).
- `[building]` <!-- linked_servers federation --> Federation activation: the admin panel to add, trust, pause and remove peer
  servers is built (desktop and website), and a second operator-run relay, public.guide,
  federates with united-humanity.us both ways (checked by hand on 2026-10-24). Next: vetted
  third-party peers.
- `[planned]` <!-- groups_alone network --> Peer-to-peer groups Phases 3 to 5: relay-independent transport (a group
  survives even if its home relay dies) and serverless discovery.
- `[planned]` <!-- everyone globe --> Everyone on Earth (`docs/design/eight-billion.md`, 2026-10-11): every feature
  works with no server, with one small one, and across many; sealed mailboxes delivered
  between servers, a signed "where to reach me" record and a directory spread across
  servers to find anyone by their key, live streams carried by a fan-out tree of servers,
  and big calls through a forwarding unit. The desktop app already is a server, so anyone
  can host their household, club or town.
- `[done]` <!-- voice_rooms mic --> Native voice: mic capture, Opus over WebRTC, and per-channel voice rooms
  that interoperate with the web client for live two-way audio, with RNNoise noise
  suppression and selectable transmit modes (open mic, push-to-talk, voice-activated,
  push-to-mute).
- `[next]` <!-- better_voice speaker --> Native voice polish: per-peer volume and mute controls, web transmit-mode UI
  parity, an in-process WebRTC test harness for CI, and graceful relay restart so
  deploys do not drop active calls.
- `[planned]` <!-- app_video video --> Native streaming and video: the screen-share and video transport native
  still lacks (web users have video today).
- `[future]` <!-- live_shows film --> Regular self-hosted livestreaming from the relay via the Studio (OBS-like)
  page, once the daily-release cadence settles down enough to make a stream worth
  watching (operator intent, 2026-06-30).
- `[done]` <!-- android phone --> The app on Android: the same pages, chat, calls and Settings as the desktop's, as an APK
  you install yourself (no store lists it yet).
- `[future]` <!-- iphone phone --> The app on iPhone and iPad.

## Everyday life suite

What a person gets from one big provider (mail, files, documents, calls, a calendar, sign-in codes,
forms, photos), built into the app you already use, private by default and with no sign-up.

The gap analysis behind this list, service by service with the evidence and the open alternatives, is
`docs/design/everyday-suite.md` (2026-11-14). The operator: "I guess we need to separate things
between what we can do with the cheap hardware today and what would need millions in funding to
actually work." So everything runnable on today's small servers and people's own computers comes
first, and the last item is what needs real funding.

- `[planned]` <!-- run_a_group building --> Organisation tools (the operator: "This definitely sounds high priority"): one place
  where a group (a volunteer group, a club, a cooperative, a class, a small business) runs itself:
  members and roles, a shared calendar with RSVP, sign-up forms, a booking page, shared folders and
  shared tables, the task board, announcements, signed decisions, and printable flyers.
- `[planned]` <!-- shared_calendar calendar --> A calendar that follows you: kept in step across your own devices (sealed, like
  Tasks of my own), shared calendars for groups, invitations with RSVP, reminders, recurring
  events, and `.ics` files in and out so a school's or employer's calendar opens.
- `[planned]` <!-- better_files storage --> Files grown into everything a file explorer should be: version history in every
  place, folders shared with people you choose (sealed), your own devices kept in step, and a
  photo view (by date, albums) over the same files, never a second store.
- `[planned]` <!-- open_documents image --> Office documents, rung 1: open .docx, .xlsx, .pptx, OpenDocument and PDF on the
  Files page, drawn by our own code so the same view shows on the website and on in-world screens.
  On the sources read, Microsoft's and OASIS's terms ask no licence or royalty to implement these
  formats; other companies' patents stay a question for a lawyer (dated finding
  `docs/reference/findings/2026-11-14-office-file-formats.md`).
- `[planned]` <!-- edit_documents edit --> Office documents, rung 2: edit spreadsheets and documents on both apps, save as
  .xlsx, .ods and .docx, and print or export through Typst.
- `[planned]` <!-- write_together link --> Editing together: a shared document merges everyone's edits on their own devices
  (a CRDT), each batch sealed under the document's key and signed by its author, carried by any
  federated server without it reading them, and still working offline.
- `[planned]` <!-- forms tasklist --> Forms and surveys, built beside the signed voting: many question kinds, answers
  sealed to whoever asked, an anonymous option, sign-up sheets joined to the calendar, summaries.
- `[planned]` <!-- shared_notes palette --> Notes that sync between your devices and can be shared with a group, and a shared
  whiteboard that reads and writes the open Excalidraw format.
- `[planned]` <!-- family heart --> Family safety on the Safety page: a family group under the protected setup, time
  limits inside HumanityOS, and location shared only within the family, sealed between its own
  devices.
- `[future]` <!-- passwords lock --> Sign-in codes and a password vault (the operator: "This sounds like a big difficult
  task too"): codes to the published standards, passwords in the KeePass format so people can
  always leave, secrets sealed under the vault that exists, a written threat model, and an
  independent audit before it is offered to everyone.
- `[future]` <!-- email chat --> A bridge to standard email, later (the operator: "I'm fine letting email be third
  party for a long time"). First an in-app mail client for the mailbox you already have, so no
  server holds anyone's mail; then receive-only and forwarding addresses per server, sealed on
  arrival; then your own domain. The rules and the law are in two dated findings of 2026-11-14.
- `[future]` <!-- ai_helper robot --> An optional AI helper that uses the models a person chose to download, never
  required; then translation of messages and documents and captions on calls, on the person's
  own computer, last in this list.
- `[future]` <!-- needs_money coin --> Needs real funding, not today's servers: keeping everyone's mail and sending mail at
  scale (people to handle abuse and delivery), server backup of everyone's files and photos
  (storage), calling ordinary phone numbers (telephone networks), a web search index of our own,
  and games or PCs run in a data centre (compute).

## Governance and economy

Turn groups into cooperatives. Coordinate work, trade fairly, and govern by a
constitution rather than a promise.

- `[done]` <!-- accord journal --> The Humanity Accord: a CC0 constitution that binds the platform, readable
  in-app.
- `[done]` <!-- tasks tasklist --> Tasks and mission control: a Fibonacci-scoped board for coordinating work
  at every scale.
- `[done]` <!-- market market --> Marketplace: listings, images, reviews, and seller ratings.
- `[done]` <!-- earned_trust star --> Reputation: peer-endorsed skills signed with your identity key.
- `[planned]` <!-- group_votes clipboard --> Group governance: proposals, ranked-choice voting, and quorum rules,
  with every vote signed and tamper-evident.
- `[done]` <!-- trading storefront --> Native trade UI: requests, offers, confirm and cancel (v0.756), offers
  naming items you carry and a finished trade moving them (v0.1433.0, but the
  desktop app only received trade updates from v0.1437.0, BUG-113). Escrow
  waits on server-held inventories.
- `[building]` <!-- vehicles car --> Vehicle pipeline (economy Phase 2, staged): kits deploy into real
  vehicles (Stage 1, v0.677), the ship's printer at the dock makes whole vehicles
  from their materials and parks them by your home (Stage 2, v0.679; at the dock
  since 2026-12-22), and a summoned vehicle
  DRIVES ITSELF to you (Stage 3 first slice, v0.680, with live production status in
  v0.681). Remaining: follow-cam, take-over driving, and the buy-side order flow.
- `[future]` <!-- learning_paths steps --> Learning paths: complete a module, get peer-endorsed, unlock the next.
- `[future]` <!-- hours watch --> Time-Bank: log and exchange hours of help as the on-ramp economy before
  anyone has money, so the poorest can participate from day one with skills and time.
- `[future]` <!-- buy_together wallet --> Build-It-For-Real: a structured bill of materials with local sourcing and
  a neighbor group-buy button on every survival system, because poverty is often a
  minimum-order-quantity problem, not a knowledge one.
- `[future]` <!-- mission_pulse chart --> Mission Pulse: a federated, privacy-preserving, aggregate-only impact
  dashboard (each server publishes signed counts, no per-user data leaves home).
- `[future]` <!-- ai_rules robot --> AI agent governance: evolve Article 14 of the Accord from documented
  intent into enforced rules with appeals as more AI participants join.

## The simulation

A 3D educational world where you learn real survival and production skills by doing.
The game teaches the homestead; the homestead is real.

- `[building]` <!-- screens monitor --> In-world screens: native app pages, live feeds, video and the readable
  web drawn on displays placed in the 3D world and driven by look-and-click; the
  screens den they populate (the great room's east end); the websites database with
  an embed-legality field per site. All six rungs are merged (v0.1313 to v0.1325), including the video player with
  a seek bar, and the embed-legality placement gate (2026-09-25). The screens den
  now holds the 30 fps cap with its walls live (the old 9 fps predates the shader
  split). What remains: playback synchronised between players, and subtitles.
- `[done]` <!-- engine cube --> Engine: a wgpu PBR renderer, an ECS, and 40-plus game systems wired in.
- `[done]` <!-- worlds globe --> World: icosphere planets with level-of-detail, voxel asteroids, and a
  ship-at-origin starting world.
- `[done]` <!-- sandbox hammer --> The full production, survival, and progression sandbox (the gameplay-loop
  arc, v0.329 to v0.342).
- `[done]` <!-- one_look palette --> UI consolidation: a slim top navigation, universal reusable widgets, the
  Humanity Mission Dashboard, and the in-app Library.
- `[done]` <!-- build_inside house --> In-app construction editor: build the homestead from inside the app: a
  top-down plan, a 3D astral camera + room grab, a three-column editor, doors and
  windows as placed objects you add / move / resize on still-solid walls, and
  multistory with level-aware adjacency so stacked rooms never cut doors into floors
  (v0.463 to v0.471).
- `[done]` <!-- strength tool --> Structural de-risk spike: a pure node-beam solver (load routing, cascade
  failure, disconnected-island detection) so the structural-integrity pass is proven
  before it is wired to geometry (v0.471).
- `[done]` <!-- better_builder wrench --> Construction editor v2, the homestead-builder rebuild (v0.532 to v0.603): a
  fixed outer box plus freely-placed interior walls (rooms emerge by flood-fill),
  data-driven wall materials / thickness / surface layers, mitred corners, doors and
  windows with animated styles (swing / slide / iris / rotate / fold / energy / nanowall
  / fixed) plus locks and control panels, per-home lights, a unified single-line object
  browser, move / duplicate gizmos, undo / redo, a CAD dimension overlay, a construction
  console (the AI act surface) + live JSON home introspection (the AI read surface), and
  first-person wall / door collision.
- `[done]` <!-- stairs arrow-both --> Structural pieces (v0.583 to v0.592): a data-driven registry of buildable
  stairs, ramps, ladders (climb), elevators (ride), teleporters, train rail, decks, and
  roads as a curved node graph; walk on them in first person.
- `[done]` <!-- home_power bolt --> Home power sim + buildability (v0.437 to v0.606): machines are live ECS power
  entities (generators / consumers / batteries) that load-shed by priority and charge /
  discharge with the solar swing; a design-time buildability validator (power source,
  energy balance, wiring, conduits, power circuit).
- `[done]` <!-- pipes link --> Utility wiring, no magic transmission (v0.604 to v0.628): power, water, air,
  and data travel through rated cables and pipes (real AWG / ampacity / voltage-drop
  physics); machines declare IN / OUT ports by utility, rendered as real port-node
  gizmos with a viewport drag-to-connect gesture; pipes/wires terminate at the port
  node instead of a generic anchor (grid S1). Coupled water/air/power consequence
  chains are live (cut the power, the cistern drains and the air scrubbers stop).
  Design in `docs/design/utility-wiring.md`.
- `[building]` <!-- mothership rocket --> Mothership superstructure (v0.629 to v0.637, M1 + M2 shipped): the
  homestead-to-fleet scale-up. ZONES (M1): a labelled bounded volume, the macro
  analogue of a room, data-driven zone types, full gizmo interactivity (click / drag /
  duplicate). RAIL (M2/M2b): a multi-stop rail node graph mirroring the road graph,
  with animated rail cars so a line reads as living transit, not static topology. Grid
  S2: per-utility usage meters + a home self-sufficiency fraction. M2c (v0.638.0)
  populated the zones: residential slots clone the working home design, and every other
  zone type gets a data-driven interior filler instead of an empty wireframe. Paused
  awaiting the operator's steer on M1's editor architecture, M3 (the civic mall) and
  grid S3 (multi-home substations). **Priority order confirmed: the player's own home
  first**, because it has to work before anything mirrors from it, then mothership
  population. Known gap: it draws through the same merged-vertex path as every other
  homestead feature, which is fine at placeholder density and will need real instancing
  before it scales. Design in `docs/design/mothership-superstructure.md`.
- `[next]` <!-- together users --> Multiplayer co-presence + the character / server model: two players in one
  world on the VPS; self-custodial local characters vs server-authoritative ones (open
  vs closed Battle.net); the Play launcher with character select, homes, and a default.
- `[planned]` <!-- walk_up person --> First Playable: walk-up stations, a 3D vitals HUD, and a guided first
  day (shared with the survival theme above).
- `[next]` <!-- real_or_game door --> Real/fake multi-save model + real-life-first boot (revised 2026-06-30, was
  a blanket "sim opt-out toggle," rejected as confusing). Every save's houses and
  characters carry a real or fake flag; real ones map to actual life (the operator's
  real house, car, furniture, clothing, entered as data), fake ones are today's sim
  sandbox. Default app state is real-life; the sim/game world loads only for a
  fake-flagged save or an explicit Settings opt-in, not unconditionally on boot like
  today's early-dev Esc-from-chat shortcut. Detailed scope in `docs/PRIORITIES.md`
  TIER 2 item 9.
- `[future]` <!-- one_crew heart --> Generation-Ship co-op: a shared life-support habitat where selfishness
  literally collapses the colony, the first mission-shaped multiplayer scenario.
- `[future]` <!-- sage info --> AI Mentor "Sage": a first-class NPC citizen with its own identity and a
  scripted-fallback decision tree (ships with zero LLM dependency, pluggable later).
- `[future]` <!-- ten_billion building --> A single default mothership design scaled to house up to 10 billion
  humans, simulated at that scale to see how food/water/power/waste flows hold up and
  where people actually enjoy spending their time (operator north star, 2026-06-30).
  **Reframed 2026-07-01 after a research pass**: 10 billion is only achievable as an
  aggregate population-capacity number the per-zone resource math is checked against
  (a `population: u64` rolled up per zone/deck feeding per-capita demand/supply
  coefficients, the same aggregation pattern the utility-trio's per-island power/water
  sim already uses one tier down), NOT as literally-rendered/simulated individuals,
  the renderer's instancing path is confirmed dead code and a single home's ~104
  machine meshes already forced the draw-call cap up once (256 -> 1024, v0.528).
  Concrete near-term path: add `population` to `Zone`, add a
  `zone_resource_profiles.ron` + a pure report function mirroring
  `MachineHome::buildability_report`, then wire zone-to-zone rollup as the same
  mechanism as grid-hierarchy.md's S3 substation tiers below, build those together.
  Individual "living their lives" NPCs (a `Needs`/`Schedule` component, `AISystem`
  flipped on, one NPC on a 3-stop daily schedule riding the existing rail cars) are a
  small, separately-bounded layer on top for flavor, not the mechanism computing
  whether the ship's numbers close. Sequenced well after the peaceful gameplay loop is
  solid; this is a stretch target for the zone-population work above, not a near-term
  build, but the aggregate-model groundwork (population field, resource profiles) is
  cheap enough to start on sooner. See `docs/design/mothership-superstructure.md`'s
  "Open questions" + reconciliation section for the full reasoning.
- `[future]` <!-- give_and_take chart --> Population consumption/production economy: every occupant tracks what
  they've produced versus consumed (the fleet can start with "infinite" resources as a
  bootstrap assumption while this is built). Ties combat expeditions to the economy,
  e.g. going off-ship with new gear to acquire resources (steel from a hostile
  faction) that feed back into what the expedition's home/guild can build. Sequenced
  after combat exists, which is itself sequenced after peaceful gameplay is solid.
- `[future]` <!-- arena games --> Armory with a firing range and an arena (zone types added 2026-06-30,
  interiors not yet populated), the eventual home of combat expeditions, explicitly
  gated behind the peaceful survival/construction/economy loop working first (operator
  priority order, 2026-06-30).
- `[future]` <!-- opponents games --> Non-LLM tactical combat AI: compelling, humanlike PvP with a wide variety
  of real tactics, driven by self-play (the AI plays itself to get good) rather than an
  LLM behind every decision, both for cost and for genuinely emergent tactical depth.
  No design work started; this is explicitly a "once peaceful gameplay works" goal.
- `[future]` <!-- more_world compass --> Game-world depth: more content, characters, and deeper coupled systems.
- `[future]` <!-- looks_real image --> Render quality bar (operator, 2026-07-01): "when the renders start looking
  like real life instead of everything being cubes, pyramids, spheres, you'll know the
  render engine is doing well." Two concrete near-term-feeling targets inside that:
  infinite procedural textures that avoid visible tiling/repetition, and real-looking
  dirt/soil (chunks, footprints, disturbance) so planted crops read as planted in
  actual ground, not a flat color swatch. No design work started.
- `[future]` <!-- real_places map --> Real-terrain world generation from real elevation data (USGS / SRTM /
  Copernicus) keyed to a place's latitude and longitude.
- `[future]` <!-- vr eye --> VR support and a "boot straight into Play" mode.

## Accessibility and onboarding

The mission requires that anyone, of any age or background or ability, can use this.
This layer is not optional.

- `[done]` <!-- easy_eyes eye --> Accessibility modes: high-contrast, colorblind, and reduced-motion (now
  wired and applying on every WEB page too, not only native, with the Settings toggles
  actually taking effect, v0.471; for color-blind eyes, sets of colours that stay apart, on the
  Theme page, 2026-12-23).
- `[done]` <!-- word_list info --> Glossary overlay on the web (150-plus plain-language term definitions).
- `[done]` <!-- languages translate --> Localization in 5 languages (English, Spanish, French, Japanese, Chinese).
- `[done]` <!-- big_picture clipboard --> The Mission Dashboard: makes "what I am doing" and "what we are doing
  together" instantly clear to anyone.
- `[building]` <!-- start_guides journal --> Three-audience onboarding: clear, separate getting-started guides for
  standard users, server admins, and AI agents (this refactor).
- `[building]` <!-- hints info --> A tooltip on every interactive element, in plain language: the controls of 22
  pages have one so far (v0.1544.0), and a check fails when a page gains a control without one.
- `[done]` <!-- first_minutes play --> A "first 5 minutes" guided tour for brand-new users (v0.1544.0), in the desktop app
  and on the website: the recovery phrase written on paper, a first message, the first steps in
  the world, then where help lives. It can be skipped or picked up again later.
- `[planned]` <!-- more_languages translate --> Localization expansion: Arabic, Hindi, Portuguese, Russian, German,
  Swahili, and more.
- `[done]` <!-- app_words search --> A native glossary widget to match the web (v0.1544.0): a marked word is underlined,
  and resting the pointer on it shows the same definition card the website shows.
- `[planned]` <!-- open_to_all person --> A full WCAG 2.1 AA accessibility audit with fixes.
- `[future]` <!-- make_a_thing plus --> Schema-driven in-app "Make-a-Thing" editor: a form generated from each
  data schema so a teacher anywhere can add local crops, recipes, and lessons with no
  code (the keystone for community content and against founder-dependence).
- `[future]` <!-- survival_book lifebuoy --> Offline Survival Codex: the chemistry / biome / water-and-nutrient corpus
  bundled, printable, and with built-in calculators that work with no internet.

## Infrastructure and sovereignty

The platform must survive disasters, censorship, and the maintainer stepping away.
Every operator gets the same sovereignty tools, not just the original.

- `[done]` <!-- one_program apps --> One unified binary: full desktop app, or headless relay server, from the
  same code.
- `[done]` <!-- heals_itself refresh --> Resilience: off-site 3-2-1 backups, SQLite corruption recovery, a liveness
  watchdog with self-heal, and multi-channel alerting.
- `[done]` <!-- abuse block --> Abuse resistance: fail2ban, per-key rate limits, signed-request anti-replay,
  and per-author submission quotas (the security sprint, v0.420 to v0.422).
- `[done]` <!-- two_homes download --> Distribution: GitHub plus a self-hosted Forgejo mirror. A BitTorrent seeder
  for release downloads is built but not serving today: the release manifest carries no
  magnet links (checked 2026-09-14, `docs/admin/torrent-infrastructure.md`). Decided
  2026-12-17: keep it and restore seeding on the server, not retire it.
- `[done]` <!-- update_check check --> Release-signing pipeline verified end to end (a release dual-signed
  Ed25519 + Dilithium3, the fail-closed updater offering it) plus a `check-signing`
  health gate so an unsigned latest release can never again silently freeze auto-update
  (v0.470).
- `[done]` <!-- parts_checked search --> First dependency security audit (`cargo audit` on the cadence): three TLS
  certificate-validation advisories patched via a rustls-webpki upgrade (v0.470).
- `[building]` <!-- run_from_app ops --> In-app ops console: bring every admin action into the app (the GUI-first
  mandate), paying down the CLI-only debt. Concrete driving case (2026-06-30): the
  operator should be able to edit what a hosted website shows from the HumanityOS exe
  on their own PC, authenticated by their existing admin-tiered Dilithium identity, no
  SSH required, and no one without that admin role should be able to. The native
  Server Settings service-control bridge already does this for relay ops; the web
  admin surface is still read-only (`web/pages/server-settings.html`/`server-settings-app.js` has a single
  GET, no mutating calls) and is the next parity gap to close.
- `[future]` <!-- many_sites website --> Multi-site hosting from one relay: united-humanity.us is the first
  HumanityOS-branded site; the operator may stand up additional branded sites
  (candidates floated 2026-06-30: public.guide, shaostoul.com, project.universe,
  our.universe) off the same relay/exe rather than standing up separate
  infrastructure per site.
- `[planned]` <!-- big_files upload --> Files at scale (`docs/design/file-transfer-at-scale.md`, 2026-10-11):
  files as pieces under one BLAKE3 fingerprint (resume from anyone, identical files stored
  once), big private files sent device to device with the receiver accepting, groups
  sharing a file among their members instead of each downloading it from the server,
  public Media seeded by the people watching it (opt-in), shares of the server's disk and
  bandwidth that shrink fairly as it fills, and a ledger of what each person used and
  contributed. The server is a mailbox, not an archive; many servers, not one big one.
- `[planned]` <!-- my_devices server --> Device mesh: a "My Devices" dashboard, backup designation, restore flow,
  and direct LAN sync, so your own devices back each other up.
- `[done]` <!-- live_backup storage --> Continuous backup (v0.1544.0, built 2026-10-22, `docs/admin/continuous-backup.md`): every change
  copied within seconds (about a 1-minute recovery point), sealed with the server's backup key,
  to a folder, an S3-compatible bucket or another HumanityOS server; restore to any moment in
  the history kept; a restore drill in the app and a monthly one from the owner's PC. Built
  into the relay (WAL shipping in Rust) instead of Litestream. Turned on 2026-10-25:
  united-humanity.us and public.guide keep each other's copies, and both copies were seen arriving.
- `[planned]` <!-- guarded_code lock --> GitHub branch + tag protection and required signed commits on `main`
  (deploy auto-pushes to the live relay today with no approval gate).
- `[planned]` <!-- in_background bell --> The base service (`docs/design/base-service.md`, 2026-12-13; the operator: "this
  background mode would be like Steam or Discord running but, lighter with configurable options that
  boot"): HumanityOS running light in the tray with no 3D and no graphics card, keeping the jobs you
  switch on going (messages and calls, calendar reminders, synced folders, a copy of your server's
  backups, remapped keys). From the tray you open just Chat, just the Calendar or any other tool page
  in a small window of its own; Play opens the full app and the 3D world. You choose what starts when
  you sign in, each job is off until you turn it on, and it never weakens how your key unlocks. Fully
  designed before any code, at the operator's request. The first download will hold the tools only;
  the game, Project Universe, downloads the first time you press Play ("Yes, tools first").
- `[planned]` <!-- your_gear settings --> Hardware: your mice, keyboards and other gear set up inside HumanityOS
  (`docs/design/hardware-customization.md`, 2026-12-13; the operator: "since I often change hardware
  ... and constantly have to learn new software, what if we build device handling/customization via
  HumanityOS?"): see what is plugged in, check a mouse or keyboard for faults with a report to send
  its maker, layouts that carry over to your next device, accessibility options, and settings saved
  in the device itself, always read and backed up before anything is written. Waits on a comparison
  of existing open tools and a dated legal finding.
- `[future]` <!-- between_planets globe --> Between planets (`docs/design/interplanetary.md`, 2026-10-11): designing for
  light speed (minutes to hours each way, two weeks of silence when Mars is behind the Sun) gives
  six rules that help on Earth now: self-contained signed bundles, no round trips, no single
  "now" (hybrid logical clocks, data that merges by rule), read near you, send only what the
  other side is missing, and honest delivery steps.
- `[future]` <!-- by_hand box --> FederationBundle: one signed-object bundle that travels over any medium
  (USB, QR, LoRa, sneakernet), so identity and knowledge move with no internet at all.
- `[future]` <!-- hand_over heart --> Continuity Capsule: self-sovereign succession via a Shamir-split seed
  across trusted contacts, for every citizen, not just the operator.
- `[future]` <!-- radio network --> LoRa mesh radio integration (needs hardware on hand).
- `[future]` <!-- more_shops download --> Distribution beyond GitHub: Codeberg, Software Heritage, a WinGet
  manifest, and IPFS.

---

## Recently shipped

Newest first. This lists milestones, not every release (the project is past v0.1388
with more than 1,300 tagged releases); for the granular per-release history see
`docs/history/`, the release notes, and `git log`.

- `v0.1465.0` to `v0.1473.0` Safety tools on both clients: safe-by-default "who can reach
  me" with a tick per friend, Block, reports the admins can check, help lines for a child or
  someone in danger, warnings and a recovery-phrase guard, calls through the server so no one
  sees your address, and a protected setup a parent can lock with a PIN. Started after the
  operator asked for tools that let people protect themselves, and a mode for children.
- `v0.1388.0` Your body keeps itself warm: a real heat balance (the Gagge two-node
  model) with clothing, wind, humidity, wet clothes, sweating and shivering, in
  Forgiving and Realistic modes. Before it, stepping outside at 15 C made you
  hypothermic in 4.5 seconds.
- `v0.1387.0` Built beds sleep the night and built chests hold items; the Barn's
  machines, the mining drone and livestock catch up while you are away; two new
  Library guides, Growing Mushrooms and Testing and Correcting Soil, each checked claim
  by claim by an independent pass.
- `v0.1384.0` Clouds lit through each step of the march, so a daylit deck reads white
  again; batteries carry the home through the night; solar and wind counted at the
  home's real site.
- `v0.1382.0` The aurora gets its own light pass after the clouds, so the cloud deck no
  longer erases it; and 14 app pages that rendered wrong in their snapshots were fixed
  (sliders with no rail, near-black bold labels, a cut-off Send button, overlaps).
- `v0.1377.0` The ship's closed loops: air handlers return the crops' water to the
  tanks, and carbon dioxide and oxygen are a mass balance, in Station-supplied and
  Realistic modes; mushroom yields sourced (the old figure was about seven times high).
- `v0.1376.0` Video screens start muted, with an Unmute button, and an instance a
  script launches opens no audio device (a 440 Hz demo tone had played on every boot).
- `v0.1374.0` An over-wide borrow between threads in the AV1 decoder (rav1d 1.1.0),
  undefined behaviour even though no pixel was ever wrong, fixed in a vendored copy; it
  had been aborting the test run now and then.

- `v0.1326.0` The orbital cloud static is fixed: cloud edges now widen with the sample
  footprint, so an edge seen from orbit stops being a per-pixel coin flip. Verified
  clean at 873 km with the near ground and the 12 km approach unharmed.
- `v0.1325.0` A seek bar on the in-world video screen: click to jump, drag to scrub,
  works while paused, with a readable clock. Proven on a two-hour film on a wall.
- `v0.1324.0` The furniture stops being a doll's house. A machine's model is now scaled
  to the size its data declares, which also exposed four pieces whose declared size
  described the thing they were named after rather than the model they are.
- `v0.1323.0` Pressing Play threw the player onto the Profile page for two releases. The
  bedroom mirror is a real profile screen, in-world screens draw real pages against the
  same state as the main UI, and that page navigated the app back out of the world. A
  page draw may no longer steer the app, and a gate now walks the shipped home to prove
  it.
- `v0.1322.0` **Downloaded builds contain their art.** The release workflow had never
  copied the 3D models or textures, so every download ever published rendered the world
  as untextured boxes; only a build run from a source checkout looked right. Also in the
  same release: boot time 16.8 s to 9.1 s, the starting home rebuilt from one open hall
  into 23 rooms, and two character stations that had never actually worked.
- `v0.1313.0` In-world screens, rungs 1, 2 and 4: a second egui context rendered
  into a texture that an unlit material samples, so a wall shows the real inventory
  page and takes clicks; screens as machine defs with a scheme-prefixed source; the
  console room and rooms that take their zone's name; plus the video decoder core
  (WebM, AV1, Opus, pure Rust) and the readable-web core with `data/web/sites.json`.
- `v0.924-v0.930` Dev tooling + perf: megashader hot-reload (edit `pbr_simple.wgsl`
  live, no rebuild), threaded terrain builds, parked-selection skip, async sky-sphere
  builds + linear amortized cache shrink (the multi-second departure hang is dead), the
  3D visual-regression + perf sweeps, and the frame-lock proximity auto-switch (fly
  Moon-to-Earth and re-entry engages).
- `v0.915-v0.923` Rendering realism loop: sun-disc transmittance, aerial perspective,
  three-tier exposure calibration (killed the washed sky + the grazing-white water),
  depth-baked shorelines, a mipped ocean-wave texture (no more zebra/moire), synthesized
  Moon/Mars/Pluto cratered terrain, geomorph LOD crossfades, god rays that respect
  planetary occlusion, planet-frame momentum on liftoff, and vegetation LOD stage 1.
- `v0.874-v0.901` The planet marathon: chunked-LOD Earth at true 1 m scale with live
  NASA weather, seven cloud families, Gerstner oceans, planet-fixed vegetation, god rays,
  cloud ground shadows, SSAO, and the first real sun shadow map.
- `v0.639-v0.873` Everyday-use features: storage chooser + portable mode, in-app file
  browser, chat daily-use parity (saved servers, unread, voice calls, markdown), machine
  cards, typed containers, the economy phase-2 kit->factory->drone chain, and ground
  textures.
- `v0.638` M2c: mothership zone interior population -- residential zones clone the
  player's home into every slot; every other zone type gets a generic tiled filler
  tinted by its zone colour; two new zone types (armory, arena).
- `v0.637` M2b: animated rail cars -- a box car animates along each rail edge in build
  mode so the rail graph reads as a living transit line, not static topology.
- `v0.636` Viewport hide-per-type: a Hide/Show toggle beside Lock in each object-browser
  group header, decluttering the busy construction editor.
- `v0.635` Superstructure M2: the rail node graph -- a multi-stop rail line (mirrors the
  road graph), `HomeStructure` gains `rail_nodes` / `rail_edges`.
- `v0.634` Zone interactivity (completes superstructure M1): zones are first-class
  gizmo objects -- click / drag / duplicate, like machines and nodes.
- `v0.633` Machine rotation (yaw): a placed machine can rotate about Y to face a chosen
  direction.
- `v0.632` Conduit node tiers + service-entrance grid-tie: a conduit node's detail panel
  sets its tier (Main / Sub / Subsub) in the trunk hierarchy.
- `v0.631` Mothership superstructure M1: the zone primitive -- a labelled bounded volume
  (the macro analogue of a room), data-driven zone types.
- `v0.630` Grid S2: per-utility usage meters + a home self-sufficiency fraction (power /
  water / data generation vs demand).
- `v0.629` Build-editor Phase 2 (viewport pipe-graph) + the mothership-superstructure
  design doc; the autonomous loop-mode build run engaged.
- `v0.628` Grid S1 first step: pipes terminate at port nodes instead of a generic floor
  anchor.
- `v0.627` Port-node gizmo redesign (a real node with cardinal arrows, colour-coded by
  utility) + the grid-hierarchy vision doc.
- `v0.626` Construction viewport-first push, Phase 1: clickable pipes, per-conduit
  gizmos, decluttered auto-routing.
- `v0.625` Viewport drag-to-connect: wiring becomes a 3D gesture (select a machine, its
  ports render as coloured handles) instead of panel dropdowns.
- `v0.624` Root-cause fix for the v0.623 cistern-cap winding bug (both end caps were
  wound inward) plus a toolchain-recovery detour.
- `v0.623` Conduit flow-viz refinement + a build-editor click-footgun fix, addressing 7
  operator items on the v0.622 flow visualization.
- `v0.622` Build-editor: conduit FLOW VISUALIZATION -- emissive colour-coded spheres flow
  along each pipe so you can read where connections go + which utility (legible in the dark).
  Plus the multi-modal detection/sensing vision captured in docs/design/detection-sensing.md.
- `v0.621` Telecom Stage 2: data routing -- machines demand internet (Mbps), a data
  connection picks its medium (Cat6 / fibre / WiFi) in the editor, and a Data-links
  buildability check sizes bandwidth + range (its wireless-RF-near-a-grow caution was removed
  2026-09-27 with the crop harm below).
- `v0.620` Telecom consequence: a powered WiFi router's RF HARMED the grow -- the
  FarmingSystem drained crop health by the home RF level. REMOVED 2026-09-27 by the
  operator's decision ("We'll assume no wi-fi crop harm at this time"), on the evidence in
  docs/reference/findings/2026-09-27-wifi-and-plants.md.
- `v0.619` Telecom / internet utility Stage 1: real data media (Cat6 ethernet, fibre,
  WiFi) with bandwidth / range / latency / RF-emission tradeoffs + a link-physics check.
  Next: emissions become enemy/player detection signatures + pheromones.
- `v0.618` Air life-support Stage 2: occupancy + a powered air recycler -- cut the power
  and the scrubbers stop, O2 falls, and the player suffocates (power -> air -> Vitals).
  All three life-support utilities (energy, water, air) now have real consequences.
- `v0.612 to v0.617` Build-editor backlog (multi-select, snap guides, lock-per-type), the
  cable picker + superconductor bulk-upgrade, a CI-lint fix, and AIR life-support Stage 1
  (the AtmosphereSystem is live: a sealed home air space + a Live air Home-page card).
- `v0.611` Water to food: the FarmingSystem reads the live cistern level -- a dry cistern
  stops auto-irrigation and the garden wilts, completing power to water to food (cut the
  power, the pump stops, the cistern drains, then days later the crops die).
- `v0.610` Water sim fix (adversarial review): the seed home now actually fills when
  powered + drains when cut (the pump was over-modelled; the towers were inert islands).
- `v0.608` Live water / plumbing sim coupled to power: cisterns store, powered pumps +
  purifiers fill them, fixtures draw, all per pipe island -- and cutting the power stops
  the water (the first power -> water consequence chain). Shown live on the Home page.
- `v0.604 to v0.607` Utility wiring: real copper-cable physics + a conduit registry,
  machine IN / OUT ports, the Conduits + Power-circuit buildability checks, a physically
  wired seed home, and runtime per-island power-flow gating (no magic transmission).
- `v0.583 to v0.603` Structural pieces (stairs, ramps, ladders, elevators, teleporters,
  train rail, decks, roads as a curved node graph) plus build-editor polish: a unified
  object browser, move / duplicate gizmos, a wall wireframe + dimension overlay.
- `v0.532 to v0.582` The home-construction rebuild: a fixed box plus interior walls
  (rooms emerge by flood-fill), wall materials / thickness / layers, mitred corners,
  doors / windows / locks / lights, the construction console, and live JSON introspection.
- `v0.512 to v0.517` The nested-container spatial inventory (person to pocket to wallet).
- `v0.601` Crash-safe logging: every log line tees to disk plus a panic hook, so a
  windowed crash leaves its cause in the app data logs folder.
- `v0.473` Battery state-of-charge: the home's battery banks now charge and discharge
  with the day/night solar swing, with a live HUD readout (so "autonomy" is a draining
  number, not a static string).
- `v0.472` Multiplayer co-presence: the client joins the relay's shared world over the
  existing socket, streams its position, and renders other players as moving avatars
  (the relay half was already done). Needs a two-player VPS test to confirm.
- `v0.471` Multistory editor (level-aware adjacency), the structural de-risk spike, and
  the web accessibility modes wired into every page.
- `v0.470` First `cargo audit` on the cadence (TLS advisories patched) and the
  release-signing pipeline verified end to end with a `check-signing` health gate.
- `v0.469` Website parity: the landing became the app Mission Dashboard, the header
  mirrors the app nav, the service worker went network-first, plus openings as placed
  objects in the construction editor.
- `v0.463 to v0.468` The construction editor arc: top-down plan, 3D astral camera and
  room grab, the three-column editor, and the door/window slide gizmo.
- `v0.437` Live home sim, increment 1: machines spawn as ECS entities and a live power
  budget (solar + electrical) drives a HUD readout.
- `v0.422` Vault-sync anti-replay; release signing activated and independently verified.
- `v0.421` Release signing ACTIVATED: hybrid Ed25519 + Dilithium3, fail-closed updater.
- `v0.420` Security sprint: relay rate limits, per-author object quotas, gossip-flood
  caps.
- `v0.418 to v0.419` Signed-manifest auto-updater and signed local-build launcher.
- `v0.416` The relay-build fix (CI had been red for 25 releases) plus retired-page
  cleanup.
- `v0.409 to v0.414` The universal nested-expandable widget, inline item cards, and
  Mining and places on universal rows.
- `v0.400 to v0.404` The inventory one-panel spreadsheet redesign.
- `v0.398 to v0.399` The seed economy loop.
- `v0.382 to v0.394` Aeroponic towers, end to end.
- `v0.379 to v0.381` Homestead designs and the first working save and load.
- `v0.329 to v0.342` The gameplay-loop arc: the full survival, production, and
  progression sandbox.

---

## How this roadmap stays honest

- **It is the to-do list.** Maintainers pull the next item from "Right now." When scope
  shifts, this file is updated in the same change, and the website re-renders from it.
- **Status tags are kept truthful.** `[done]` means shipped and live, not "coded but
  not deployed." If something regresses, its tag moves back. We would rather under-claim.
- **The website mirrors this file** via `scripts/roadmap-to-json.js` (which generates
  `data/roadmap.json`) and `web/pages/roadmap-app.js` (which renders it). Edit this
  file, regenerate, and everyone sees the change.
- **Want something on here?** Open an issue or a discussion, or (for contributors)
  propose an edit to this file. The roadmap is CC BY-SA 4.0 like the rest of the docs.

# Docs to update: code that landed, for the cloud project

This file hands work from the code sessions (on the operator's PC and laptop) to the HumanityOS
cloud project, which writes everything except code (`docs/ai/cloud-project.md`). The operator,
2026-12-18: "Since you're focusing on code and the claude duet is focusing on everything else,
make sure you inform the duet to update docs as you develop them."

## How it works

- **Whoever lands code on main adds an entry here in the same commit.** That is the orchestrator
  when it merges a session's branch, or a session that lands its own work. Each entry gives the
  date, the commit, what changed in plain words (what a person now sees or can do), and the docs
  it leaves out of date that the change itself did not fix. To find them, grep the page's,
  setting's or file's name in `docs/user/`, `docs/admin/`, `data/help/` and `docs/OVERVIEW.md`.
- **The code change still keeps its own design doc and agent docs true in the same change** (the
  Router in CLAUDE.md), so the next agent never acts on a stale one. It also records its own bug
  in `docs/BUGS.md`. Everything else goes here:
  - the user and admin guides;
  - the in-app help and how-tos, and the glossary;
  - `docs/FEATURES.md` and `docs/STATUS.md`, when the change did not touch them;
  - the overview and the outreach notes.
- **A cloud thread takes entries from the top.** It updates the docs against the code, adding a
  dated "Checked against the code" line where the doc carries one, and deletes the entry in the
  same pull request. Several entries for one doc can share a pull request.
- **Coming** lists code still on a branch. Leave its docs alone until it lands, or they get
  written twice.

## To update

### 2027-01-01, the ship points its disc at the Sun (docs/design/world-frames-and-coordinates.md, ship-generator.md 3g)

What a person sees: the great disc at the ship's stern faces the Sun always, the rings ride in its shade, and Earth goes round the ship once a
day in place of lying under the floor. Earth lights the hull from outside, brightest at the ship's noon. Aboard, the compass names BOW and STERN. F11's
card chooses which way the ship points: the disc at the Sun, the bow at the Sun, the floor at the planet, or the same way always.

- Done in the same change: world-frames-and-coordinates.md, ship-generator.md, FEATURES.md.
- Out of date: any guide or picture that has Earth under the ship's floor, sunlight that crosses the deck once a day, or N, E, S and W aboard;
  the F11 card's new words in the other languages.

### 2027-01-01, every world has one calendar (docs/design/game-clock.md, "One calendar per world")

A new home begins on today's date, or on the one written beside the other choices on Characters > A new home. The sky, the season, the
weather and the outdoor crops follow that date; the clock line on the screen shows it instead of "Day 12"; a field crop out of its season
says on its card when it grows again; the days the game is closed count on it; an admin can set a server's date (Shared world clock, app
and website). To bring up to date: whatever guide or help says a world begins in spring or shows "Day N" (grep `docs/user`, `data/help`),
the guide to starting a home (the date it begins), the server owner's guide to the shared world's clock (its date), and the gardening
guides (a winter start: plant under a roof first; the season's row on a crop's card). The Earth leans by its real tilt since the same
day: the noon Sun stands low in December and high in June, days are short and long with it, and a solar panel on the ground gives less in
winter. A guide that calls the days equally long on a planet's ground, or a panel's yield the same all year, is out of date; aboard the
ship the day is twelve hours all year, as it was.

### 2027-01-01, people stand on a better body, and adults can wear swimwear (branch claude/better-body)
What a person sees: woman and man have smoother, truer shapes at every slider (Meta's MHR, Apache 2.0, carried onto MakeHuman's points,
so sliders, clothes and hair fit as before). The space suit lies smooth. Adults can wear a swimsuit or swim shorts in place of the suit.
Shirts, coat and jumper lie better over a large chest, and trousers no longer come through them. Out of date: `docs/FEATURES.md`, the
paragraph "The bodies are MakeHuman's (CC0)" (and the heights in it); `docs/user/creating/characters.md`, the lines on the sliders, on the
suit under the clothes, on the files of our own (add `swimwear.ron`) and on `clothes`. Right already: `docs/design/bodies-from-bones.md`,
the finding and the notices.

### 2027-01-01, room for many people behind one address (branch local/three)
- Server Settings, Flood defense has a new switch, "Room for many people behind one address", off as shipped: for a server whose people sit
  in one school or behind one phone company. On: 150 connections at once from an address and then 5 a second (60 and 2 without it), and 20
  signing in at once (8 without it). For data/help on running a server and `docs/admin/SELF-HOSTING.md`.
  Facts: `docs/design/flood-defense.md` sections 3 and 5.

### 2026-12-31, which kind of door where (branch claude/doors-plan)
- A bedroom's door stays as you leave it: look at it and press E to shut it. A front door falls shut gently. Shops, cafes, the food hall, the market, mess
  halls and the town hall's entrance stand open from 6 to 22 and have a shutter at night, which rises for whoever comes. Washrooms, first aid and quiet rooms
  have sliding doors, greenhouses sliding glass ones. For `docs/FEATURES.md`, `docs/STATUS.md` and data/help on doors and keys.
  Facts: `docs/design/home-and-ship-structure.md` ("Which kind of door where"), `data/blueprints/opening_styles.ron`.

### 2026-12-31, tests and rigs write outside the temp folder (branch claude/crash-window)
- Every test, rig and lint run from `scripts/` writes into one folder of its own, `C:\HumanityScratch\run-...` (Linux and Mac: `~/.cache/humanity-scratch`;
  `HUMANITY_SCRATCH` names another), and deletes it at the end, also after a failure. On GitHub a run that leaves a file in the system's temp folder
  fails. For the contributor guides wherever they say how to run tests or where their files go: docs/ai/builds.md has the whole of it.

### 2026-12-31, the game says why it stopped (branch claude/crash-window)
- When the game stops unexpectedly a window opens: why in a sentence, what to do, when it was last saved, and Start again, Send feedback, Copy and
  Close. Send feedback shows the whole text first, holds no names, addresses or keys, and goes to the Bugs page. Without a connection it is kept and offered
  at the next start. On a phone the next start says it.
- When the graphics card stops answering, the game saves before it closes.
- For the help on problems with the game and on reporting a bug, `docs/STATUS.md`, and the guides that say where the crash log is. Design: `docs/design/crash-window.md`.

### 2026-12-31, a new server gets the project servers' settings; the Download page on other servers (branch claude/server-batch)
- `scripts/provision-vps.sh` now also sets the network, the ssh door and nginx as the two project servers have them (`scripts/server-settings.sh`;
  docs/design/flood-defense.md, section 24). For docs/admin/SELF-HOSTING.md: what the setup does with ssh (three tries for each connection, so
  whoever has more than three keys names the right one), and `sudo bash scripts/server-settings.sh apply` for a server set up before.
- The Download page of a server without a release list offers the phone app from GitHub's newest release, and a server that follows releases
  keeps the list by itself. For any guide that says the phone app shows "not published yet".

### 2026-12-31, ask to be let in (branch claude/ask-in)
- Whoever is not verified no longer has to write in a channel to get into the shared world: on the Avatar page, in the app and on the website, they say
  where they found the server and press "Ask to be let in". The owner and admins read it in Server Settings > The line for the shared world and press "Mark
  verified"; the person is told at once. For docs/user/getting-started.md (joining the shared world), the admin guides on verifying members,
  data/help on the shared world, and the entry of 2026-12-28 below, whose "reads whom to write to in the chat" is out of date.

### 2026-12-31, the shared world's day can be set (branch claude/world-day)
- Server Settings, "Every admin action": "Set the shared world's day" says which day it is in the shared world from now on, for everyone, at the same
  hour. Crops, food, machines and the next meals are as far along as they were. For the hosting guides, wherever the Shared world clock is explained.

### 2026-12-31, what you watch runs on real seconds (branch claude/still-there)
- Messages after a swing, a catch or an ability stay 3 to 4 real seconds in the shared world too, and "Your next crew meal is ready in" says real time. For
  any guide that says how long those take. docs/design/game-clock.md section 5.

### 2026-12-31, a connection that died quietly is noticed (branch claude/still-there)
- Two new settings in data/server-config.json, `quiet_ask_secs` and `quiet_answer_secs` (60 and 60): for the guides on running a server, and on putting one
  behind a service that closes quiet connections (lower the first). docs/design/flood-defense.md section 25.

### 2026-12-31, gardens are open to walk through and only the house is shut (branch claude/gardens-open)
- On the ship anybody may walk through anybody's garden. Whoever was not let in is stopped at the doors of the house, with "That home is not open to you: its
  owner has not let you in." Harvests, machines, building and beds stay the household's on the whole plot. Whoever was shown out keeps off the garden too. The
  knock is offered at the gate as before, and now before the house as well. Hints changed: "Nobody" under Who may come in, and "Tell me when somebody knocks".
  For data/help on homes and visitors and docs/user on the shared world.

### 2026-12-31, no fences between homes (branch claude/no-fences-joined)
- Everybody walks through everybody's garden and over their grass; the house (its greenhouses too) is shut to whoever was not let in, and so are
  taking, harvesting and building. The fences on the plots' edges and between a garden and its grass are gone; the hens' run, the pastures
  and every safety rail keep theirs. A person can put a fence round their own garden: Home, "How your house looks", "Round your garden".
  They see it, and so does everyone they let in. For `docs/FEATURES.md` (the entries "Open shell spans and fences on your plot line" and "Hedges
  and dry-stone walls between the homes"), `docs/STATUS.md`, data/help on homes and visiting, and any page that says a neighbour's garden is closed.
  Facts: `docs/design/home-grid.md` 17.6, `crates/humanity-ship/src/indoors.rs` and `garden_edge.rs`.

### 2026-12-22, a server's books: what it costs and what comes in, at /money

Left, and only this: `docs/outreach/for_funders_and_sponsors.md` ("The books, itemized") points at `/money` once
the operator has published his own figures, not before.

Updated in the commit: visual-effects.md, mirrors.md, FEATURES.md and the design docs that name particles.

### 2026-12-22, the big home's ventilator is in no December budget (data/home_outline.json)

Not a code landing, and a design choice more than a wrong word (looked at again on 2026-12-26). The big home's December
load of 11.0 kWh a day still leaves out its heat recovery ventilator (165 W with the weakest fan 10 CFR 460.204 allows,
4.0 kWh a day all winter; the climate loop's line says "NOT YET SETTLED"), and its 28 panels give 11.02. Choose one: 11
more panels (39 in all; the 10 the file speaks of fall just short), or a better ventilator (at 4 cubic feet a minute for
each watt it takes 49 W, and 3 more panels are enough; that is arithmetic, not a product found). The floor pumps and
the spot air conditioner are not added up either.

### 2026-12-22, the ship's master plan cites the setting by old line numbers

Not a code landing. docs/design/mothership-master-plan.md cites docs/design/game-setting-and-intro.md by line numbers that no
longer fit. The ship's own sessions still change this doc most days (71 commits from 2026-12-20 to 2026-12-29), so ask them
first. The section each citation should name instead, by its old numbers and the plan's lines on 2026-12-31 (each section was
looked up and says that):

- `:1099-1116` (143): section 10.1. `:811` (1910): 6.2. `:730-732` (1956): 5.5 (General Services is in the town centre now).
  `:645-647` (2080): 5.2. `:687-690` (2083): 5.4. `:747-760` (2086): 5.6. `:884-885` (4566): 8. New since: `:66` (142), the arrival
  brief, which is section 0.1 (e).
- Hangar Bay 1 still stands in the bow at 78, 1828, 1908, 2125 and 4757. The setting says that district is gone; the
  newer plan is home-grid.md 11.8 and the master plan's own 3.22.16.

### 2026-12-21, "Simplified Chinese": what is left of the English the translators questioned

Everything else in this entry was checked and put right by 2026-12-26. Left:
- Two how-tos, each with a review hash that binds the review to the exact words, so a change needs its second reader again
  (then `hash`, `checked` and `by` are written anew): `change_furnace_filter`'s two "Stop and call" lines say only "call 911"
  (better: "call the emergency number where you are (911 in the United States)"; the line under them, `who`, says so
  already); `boil_water_safe` gives the CDC's 6,500 feet with no metric beside it (add "(about 2,000 metres)").
- The Accord's closing line (docs/accord/humanity_accord.md, second to last) begins with a stray comma, ", Michael
  Boisson (Shaostoul)": the sweep of em dashes on 2026-06-12 (62a1a843c) turned the dash before the name into it.
  It is the Accord's own text, so the operator says how it should read; then its Library copy and its Chinese.
- Comments in code, with the next change to each file: `src/engine/file_transfer.rs` line 9 ("straight to R's device") and
  `web/chat/chat-file-transfer.js` lines 11 and 12 (they quote the old "instead of through the server" line). A big file
  passes through the server's call relay by default, which keeps nothing. `src/net/outside_help.rs` lines 9 and 10 and
  `web/shared/report.js` lines 329 and 330 name one finding behind `data/safety/outside_help.json`, which has four
  since 2026-12-28, and `src/net/outside_help_tests.rs` (lines 3, 81 and 100) says no row there has a null
  `child_report`; 34 of the 52 have.

### 2026-12-18, the home and ship design docs: fold the overlaps (the operator's ask)

Not a code landing: a cleanup the operator asked for. When the home pod landing (3ee6b2c90) had to
touch 34 docs, he asked: "Can we condense this? Why so many docs?" Most of those edits were one or
two lines, because each design doc names the files it reads at its top. But the home is described
in four overlapping design docs, and the ship in more:
- `docs/design/minimum-home.md` (81 KB), `docs/design/home-grid.md` (36 KB) and
  `docs/design/home-and-ship-structure.md` (27 KB); **the fourth this list named, and five more
  superseded home docs: done 2026-12-20** (folded into `home-grid.md` section 17 and deleted,
  every operator quote and live decision moved with its date, every link redirected);
- `docs/design/habitat-generation.md` (20 KB), which `docs/design/ship-generator.md` looks to
  have overtaken;
- `docs/design/mothership-master-plan.md`, now over 250 KB with 3.22 (the fleet as a train).

Propose and make the fold: one design doc for the player's home (what it is, its sizes and rungs,
the grid and lift it stands on), one for how ships are generated, and the master plan split so its
decisions read apart from its research (the research can move under `docs/reference/research/`
beside the scripts). Keep every decision and figure, with its date and source; redirect every link
(`node scripts/check-doc-links.js` at 0), update `docs/design/README.md` and each code file's
pointer, and rebuild the Library if a folded doc is in `data/library/catalog.json`. The design
lanes are mid-work in the master plan (3.22, fleet design) and `ship-generator.md` (colony ships):
fold those two last, after asking the orchestrator which lanes are still writing there.

### 2026-12-18, the docs condense pass: less to read for every agent (the operator's ask)

Not a code landing. The operator: "Are there any other docs that we should clean up? Maybe that we
can condense? Maybe it'll save tokens and reading time?" The orchestrator measured what agents read
and did two parts itself: the journal (131 KB to 31 KB, 52ee1e8c2) and a CLAUDE.md trim (on a
branch, landing after review). The rest is yours, ranked by how often it is read:

1. **`docs/PRIORITIES.md` TIER 0:** done 2026-12-19 (144 KB to about 6 KB, and the fenced arcs to a
   line each; the old text word for word in `docs/history/priorities-archive-2026-12.md`).
2. **The agent docs local sessions read on every compile or release:** done 2026-12-22 for
   `docs/ai/builds.md` and `docs/ai/orchestrator.md`, and 2026-12-26 for `docs/ai/release.md` (42.1 KB
   to 37.5 KB; its first 11 KB are what every release needs). The stories and measurements are word for word
   at the end of `docs/history/gotcha-incidents.md`.
3. **Superseded design docs:** done 2026-12-19 for the twelve `docs/design/README.md` listed as
   superseded (each successor ends with "Earlier documents this replaces" and the commit). Then 29 more
   outside docs/design (docs/game, network, native, contributor, reference), the same way. Left
   bannered on purpose: `docs/game/humanity_one.md` and `docs/game/ship_zoning_transit.md` (their
   successor, mothership-master-plan.md, is being written in by an open lane),
   `docs/admin/turn-rotation.md`, `docs/native/in_game_browser.md` and `docs/game/crypto_exchange.md`
   (superseded only in part, or still the record of a decision).
4. **Old drafts:** done 2026-12-19 (the org-round8 drafts v13 to v16 deleted; its README names
   the commit where each can be read).
5. **The largest design docs:** split each into its decisions (what the code must follow) and its
   dated logs and research (moved under `docs/reference/research/` or `docs/history/`), so a
   lane that reads the doc reads only the first part. In order of size: `files-showcase.md`
   (259 KB), `ship-homes-and-logistics.md` (224 KB, with the home docs fold above),
   `character-animation.md` (173 KB), `blocking-and-safe-mode.md` (163 KB), `music.md` (152 KB)
   with `music-page.md` (95 KB), `intro-departure.md` (151 KB) with `game-setting-and-intro.md`
   (95 KB), `platforms.md` (129 KB), `typography.md` (125 KB), `quest-chains.md` (124 KB) and
   `navigation-redesign.md` (108 KB; check what the four corners work has overtaken). Check
   whether each pair overlaps enough to merge.
   - `character-animation.md`: done 2026-12-22 (179 KB to 82 KB; the build log, the measurements
     and the questions as asked are in `docs/history/2026-11-character-animation.md`).
   - `music.md` and `music-page.md`: done 2026-12-22 (157 KB to 105 KB and 98 KB to 63 KB; their
     records are `docs/history/2026-11-music.md` and `docs/history/2026-11-music-page.md`). Not
     merged: one is the engine and the other the page, they overlap only in cross-references, and
     code cites the same section numbers in each.
   - `game-setting-and-intro.md` and `intro-departure.md`: done 2026-12-22 (135 KB to 115 KB and
     155 KB to 96 KB; their records are `docs/history/2026-11-game-setting-and-intro.md` and
     `docs/history/2026-12-intro-departure.md`). Not merged or re-sorted: they overlap only where
     the departure hands over to the arrival, both number their sections from 1, and code and data
     cite the setting's numbers (5.5 and 5.6 above all). The setting stays the larger half because
     the operator's canon and his words are kept in it whole.
   - `quest-chains.md`: done 2026-12-22 (128 KB to 95 KB; each fact's sources, the steps as first
     designed and the build notes are in `docs/history/2026-10-quest-chains.md`). The design keeps
     every fact itself, since a step is written from it.
   - `blocking-and-safe-mode.md`: done 2026-12-22 (172 KB to 122 KB; the survey, the options, the
     first plan and every step's proofs are in `docs/history/2026-10-blocking-and-safe-mode.md`).
   - `platforms.md`: done 2026-12-22 (132 KB to 93 KB; how the phone app and the updater were built,
     every review and the measurements are in `docs/history/2026-11-platforms.md`). Its updater rules
     and `updater.md` stay two documents: one says why, the other how, step by step.
   - `typography.md`: done 2026-12-22 (128 KB to 26 KB; the two evaluations, their studies and
     sources, the proposals, the judges and the measurements are in `docs/history/2026-09-typography.md`).

Leave alone: `docs/BUGS.md` (1.3 MB), `docs/FEATURES.md` (826 KB) and `docs/ai/code-map.md`
(453 KB, generated) are only ever searched, so their size costs nothing until a line is read; the
player guides in `docs/user/` are content, not agent reading. One pull request per numbered item,
smallest first, keeps each reviewable.

## Coming (still on a branch: leave these docs alone)

### 2026-12-25, people as real as the ship (docs/design/bodies-from-bones.md, character-animation.md, surface-finishes.md)

What a person sees, up close: hair shines by every lamp and in the shade, waves and ringlets are round, an afro and short
coils are made of small springs, and within about two metres hair and lashes are drawn hair by hair. Everybody has an iris of
their own with fibres and a dark rim, and the wet of the eye mirrors the room. People near you blink, look about, now and then
meet your eye, and their mouths move a little. Skin has pores and fine lines, and lips have creases. Hair shades the forehead,
a chin the neck, a collar the shirt. T-shirts, joggers and the business suit have folds. New setting: Settings > Graphics >
Single hairs (Off, Some, Full; Full as it ships).

- Done in the same change: bodies-from-bones.md, surface-finishes.md, near-shade.md, character-animation.md, FEATURES.md, the
  notes at the top of `hair.ron` and `characters.ron`, and the Chinese of the new words.
- Out of date: the player guide of the character page (eyes, hair), any list of the graphics settings, and pictures of people
  from before.

- **Bug fixes**: each fix adds its own entry when it lands.
- **Four corners, the rest**: the "You are here" line naming a corner's realm, a realm holding one
  page opening it straight from its corner, and the title menu drawn as the four corners for
  people who use them (the four corners lane, in that order). The chat box (13.17) and the top
  left's Back and Forward beside Life (13.19) have landed and their docs are done.
- **The fleet as a train** (2026-12-18, the mothership master plan's section 3.22): a design
  proposal, with nothing built, waiting for the operator's answers to its questions 23 to 30.
  Question 31 was decided on 2026-12-19 in two steps: the rings are bare (1.11), then no shield
  water anywhere, the discs, skirts and collars included, with a storm refuge on the deck below
  each home (1.16); the player-facing word stays "mind". The research's section 12 and
  game-setting-and-intro.md 2.1 carry it, and no player guide describes radiation doses yet.
  It proposes one standard ring of about 100,000 homes, rings riding a still spine between two
  still discs that build them, still homes and a hub on the discs, the jump field between the
  discs, one ring a leg, and food by sunlight piped down the axis. Corrected the same day after
  an independent check (the ends closed by the discs' faces and collars, the ring's energy,
  the hull materials, the sunline, the drive sized by power); nothing outside 3.22 and its research
  quoted the old figures. When he decides and the generator builds it, these go out of date:
  - `docs/user/creating/ship-and-home.md`: the order's new fields (`width`, the round-the-ring
    vaults, `head` and `tail` discs) and the disc files (with no water since 1.16);
  - `docs/user/story/what_is_made_up_in_this_game.md`, item 3: the jump carries everything
    between a train's two yard discs;
  - the in-app help and the glossary: "sunline", "yard disc", "end disc", "mirror-relay
    window";
  - if the fleet ledger's rungs are built, the Fleet ledger page's help.
- **F9 leaves the body** (2026-12-26, docs/design/astral-projection.md): it no longer flies the body, which the Cheats page's Fly mode
  does; F9 ends that. Out of date: `docs/user/creating/ship-and-home.md` ("**F9** flies", twice) and `docs/user/skills/floating_and_boats.md`
  (it quotes "[F9 to hover]" from the line under the
  compass, which reads "FLY x1 - gravity on [F9 to walk]" and "WALK x1 (fly mode off)" now, and says to press F9 twice: once is enough).
- **Snow has depth** (2026-12-26, docs/design/snow.md): on a planet, snow deeper than 3 cm is a surface you stand in, with a hole at every
  step (`data/weather/snow.ron`, Settings > Graphics > Surface marks above "Simplified"). A user page about cold weather or about modding the
  weather may name it; the glossary has no word for it yet.
- **Colored glass over the town avenues** (2026-12-26, docs/design/surface-marks.md, "Colored glass over the avenues"): on wires from lamp to
  lamp, with colored light on the paving by day and lantern light after dark. A user page about the ship's towns or about modding the streets
  may name it (`strings` in `data/marks/living.ron`).
- **Paintings on the walls** (2026-12-26, docs/design/home-grid.md, "Murals"): eight paintings on the halls' and some homes' outside walls,
  strokes in `data/art/murals.ron`. A user page about modding the ship's look may show how to add one's own painting.
- `docs/user/creating/weather-and-climate.md` (2026-12-26, evening): how often each weather comes by season is now `data/weather/seasons.ron`, with
  the two sets `Show` and `Real`; add its row to the table of files. In `region_kinds.ron` the part `aurora` also says how far the ring of northern
  lights is from the magnetic pole (`ring_deg`), how high and how pink they are; a planet's file may name its `magnetic_pole_deg`. For a page about
  the sky: northern lights can be seen from Silverdale, London and Berlin on every clear night, which is the game's and not the real world's.
  (2026-12-27: `aurora` has `from_space` too, how bright the ring is at least for somebody far out in space.)
- **A cloud of stars, with sliders** (2026-12-28, docs/design/visual-effects.md, "A smoke with a shape"): F5 leaves your body as a dark cloud full of
  stars and opens a panel that changes how it looks while you fly. A user page about leaving your body may name the key (`cloud_sliders`), and one
  about modding effects the lines `cloud`, `billows`, `glow` and `moves` (`data/effects/README.md` has them all), and `data/cloud_dice.ron`, from which "Surprise me" deals.
- **Snow caps** (2026-12-27, docs/design/snow.md): the same page's table of files gets `data/weather/lasting_snow.ron`, where snow lies for weeks
  on mountains and winter plains. A user page about the Earth may say that it is worked out from thirty years of measured air and rain.
- **Turkish has begun** (2026-12-28, pull request 211 by hamitarsln, the first translation from outside): the language list has a sixth entry,
  Türkçe, with 238 lines (the menus and the first choice of a language). `docs/FEATURES.md` (languages), `docs/ROADMAP.md` ("Localization in
  5 languages") and `docs/design/how-to.md` ("the app's five languages") still say five.
- **Spanish is almost whole** (2026-12-28, pull requests 143 and 148 to 180): 98% of the lines and all 167 guides. Still missing: 431 lines written
  after 25 December and 22 whose English changed (`node scripts/i18n-translate.js status es --list`). `docs/FEATURES.md` (languages) still says 12,400
  of 41,700. An example address in the Spanish, tusitio.com, belongs to somebody: example.com is the safe one.
- 2026-12-28, /hi is new (web/pages/hi.html, `hi_page.*` in data/i18n/en.json, 41 new words): it needs translating in every language that is in the app; the outreach texts and printed-card notes that call /hi "one short growing guide" are out of date. The question mark in System's column has "Help" under it and moving colours, and the website's bars show the sky (navigation-redesign.md 13.34): the guides to the menu may say so.
- **Lights to find the ship by, and paint that glows** (2026-12-28, docs/design/mothership-master-plan.md 1.36): a page about the ship or about flying may say that red is
  left, green right and white behind, as on ships and airplanes; that the ends of the petals flash, one row a second, and burn steadily with "reduce motion"
  on; that green rows lead into the 16 berths on the disc's back; and that the paint there glows by night like the exit markers on the space station.

- 2026-12-28, the introduction is the website's front page (docs/design/front-door.md section 13): /hi forwards to it, and the page with the search, "What brought you here?" and "What changed lately" is at /start. Texts that call that page the front page, the front door or the homepage, or send people to /#start, should say /start (`git grep -n "front door\|homepage"` in docs/user, docs/admin, docs/outreach and data/help). The words of the front page (`hi_page.*`) are what a visitor reads first: translate them before anything else.
- 2026-12-28, the page for a misspelled address asks "Did you mean Donate?" (docs/FEATURES.md, "The page for an address that is not here"): two new lines to translate, `not_found.did_you_mean` and `not_found.asked`. It also finds a page by its name in the reader's language, so a translated `nav.*` name is an address people may type.

- 2026-12-29, for the Claude Duet: three unclear Spanish lines a second reader found, none dangerous: treating burns, the sign of infection drops "more than" the normal clear fluid ([issue 229](https://github.com/Shaostoul/Humanity/issues/229)); identifying wild plants, "lo que cuesta creer" ([issue 231](https://github.com/Shaostoul/Humanity/issues/231)); the update line about files left out ([issue 228](https://github.com/Shaostoul/Humanity/issues/228)).
- 2026-12-30, for the Claude Duet: the privacy page was rewritten (`docs/outreach/privacy_policy.md`: four columns, what, why, who can see it, how long; calls, votes, groups, shared pages, backups and other companies are new). `data/i18n/es/library/privacy_policy.md` and `data/i18n/zh/library/privacy_policy.md` still hold the page of 26 December: translate them first, it is a legal page. The most important line: a private message stays 30 days on the server even after it is delivered.
- 2027-01-01, for the Claude Duet: the corner menus are still English in German, French, Japanese and Russian, while the guides beside them already name them in the reader's language, so a German reader looks for "Leben" and finds "Life" ([issue 261](https://github.com/Shaostoul/Humanity/issues/261)). None of the 54 `realm.*` keys of `data/i18n/en.json` has a line in `de.json`, `fr.json`, `ja.json` or `ru.json`: translate these first, before any more guides, and use the same word as `nav.own_life` and its neighbours do. The Spanish menu's "Orgs" ([issue 252](https://github.com/Shaostoul/Humanity/issues/252)) goes with it.
- 2027-01-01, camera flights round the ship (branch claude/film-5; docs/FEATURES.md, "Camera flights round the ship"): the Dev page has a card "Films of the ship" that plays a flight or films it into the pictures folder, and each flight is a text file in `data/cinema/`. The modders' guides in `docs/user/creating/` do not name that folder yet, nor the guide to the Dev page.

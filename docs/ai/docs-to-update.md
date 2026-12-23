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

### 2026-12-22, "Everything glossy mirrors its room" (renderer-roadmap.md rungs 3a and 3b)

What a person sees: every surface in the world, as much as it is smooth, mirrors what is round it. Indoors that is
the room with its furniture; on the ship's deck the land overhead; on a planet the sky. People do not show in it yet,
only in a mirror. New setting: Settings > Graphics > Light and sky > Surface reflections (Off, Low, Medium, High; High
as it ships), its levels in `data/gui/reflection_levels.json`. Updated in the commit: renderer-roadmap.md,
render-frame.md, materials-and-pipelines.md, mirrors.md, blender-models.md, docs/ai/renderer.md, FEATURES.md. To check:
any list of the graphics settings, and the modder guides' list of files under `data/gui`. Chinese: thirteen new words
under `graphics.surface_reflections*` and `graphics.pass.room_pictures*`, and `graphics.surface_reflections_hint`
said anew; the Performance page's "God rays + SSAO + bloom + reflections + anti-aliasing" is a new name (its Chinese
was changed with it, 反射 for reflections: to be read).

### 2026-12-23, the Stream switches in Server settings decide who may go live (BUG-702)

What a person sees: in Server settings > Roles, the Stream column now does what it says. Unticked in the "Server master"
row, nobody can go live on that server; unticked for a role, nobody with that role can; a stream already going ends within
seconds, and whoever presses Go Live is told which of the two it was. Both start ticked, for every role, so nothing
changes until an admin unticks one. The hints and the text over the table say so. Updated in the commit: roles-system.md,
streaming.md, in-world-screens.md, FEATURES.md, BUGS.md. Out of date: any guide for people who run a server that says
streaming is off by default or only for moderators and admins.

### 2026-12-23, six more guides in Chinese, and what their English got wrong

What a person sees: Treating Burns, Electricity and How It Flows, Your First Solar Power, Glue and Joints, Soap, Lye
and Cleaning, and Identifying Wild Plants are in Chinese. Mended in both languages: burns by white phosphorus are kept
wet (the guide said the opposite), dry lime is brushed off and then washed off, a chemical in the eye, no hunting for a
pulse, a tetanus date nobody remembers; CPR after a shock is for anyone, trained or not; a plain green wire is likely to
be live in mainland China, homes there have 220 volts, and the safety switch trips later than an American one; what to
do once mixed cleaners have made a gas, and swallowed lye is a call for an ambulance; no fan near solvent contact
cement, and adhesive remover outdoors only; the ambulance comes first when someone who ate an unknown plant is
unconscious, and the plants and mushrooms named are Washington State's. A second reader of each guide found more, mended
in both languages: look at what a shocked person is touching before anything else, and stay 10 metres from a power line
that is still up as well as from one that has fallen; a 30 mA safety switch does not promise that nobody is hurt; a burn
from a lithium-ion battery is cooled for at least 20 minutes (the fire service of South Australia); lye in the eye and
lye on the skin are separate steps, and the sum for how much lye takes the low end of the range; nothing is lit or switched until a solvent glue
has dried and the home is aired, and a tight chest means fresh air first; a hot, hissing or smoking battery is not
carried; the edibility test says "do not do it"; When Food or Water Makes You Sick gets everyone out of the room.
Updated in the commit: the seven guides and their Library copies, words-i18n.md section 10, FEATURES.md. Where Your Own
Electrical Work Stops has the green wire too. Out of date: `cold_and_hypothermia.md` says "If there is no pulse, start
CPR", where First Aid Until Help Arrives says not to hunt for a pulse (a very cold person's pulse and breathing are slow
and hard to find, so look up what the American Heart Association says for them first); `heating_a_home_safely.md`
works out a heater's current at 120 volts only.

### 2026-12-23, 911 and Poison Help say that they are American, in the guides that did not

What a person sees: thirty-two guides told the reader to call 911, or Poison Help, without saying that these are numbers
in the United States, or whom to call anywhere else. Each now says so, and points to First Aid Until Help Arrives for Hong Kong, Macao, mainland China,
Singapore and Taiwan: in a short paragraph at the end of the introduction where the guide names them often, or in a few
words on the spot where it names them once or twice. Electricity and How It Flows and Emergency Shelter also say how far
to stay from a fallen power line (10 metres). Updated in the commit: the guides, their Library copies, FEATURES.md. Left
as they were: Washington State's own lines (the shellfish hotline, the legislature's), which their guides give as
Washington's. For a new guide: name 911 once with "the number in the United States" and the link to First Aid Until Help
Arrives. Nothing is out of date that we know of.

### 2026-12-23, a banned or muted person sells nothing on that server, and cannot go live (BUG-698, BUG-699)

What a person sees: the market of a server leaves out the shops, offers, listings and sell orders of anyone banned or
muted there, and all of it is back when the ban or the mute is lifted. If they send a new one they are told why it was
turned away; they can still take an old one down. Votes and account recovery are untouched, and other servers decide for
themselves. A muted person cannot go live with video either, and a mute or a ban ends a stream already going. The words
over the Banned users and Muted users lists in Server settings say so. Updated in the commits: market-directory.md ("Who
is kept out"), chat-access.md, streaming.md, BUGS.md, the glossary's Ban and Mute. Out of date: any guide that lists what
a ban or a mute takes away, and FEATURES.md's lines on moderation and on the market.
### 2026-12-22, one brightness step for the whole picture (hdr-scene-target.md increment 5)

What a person sees: haze over far ground, clouds against the sky, glass over a room and light shafts mix as light does, where
before each layer was squeezed for the screen first and then blended. No new setting. Updated in the commit:
hdr-scene-target.md, lighting.md, render-frame.md, mirrors.md, materials-and-pipelines.md, plant-impostors.md,
atmosphere-and-sky.md, renderer-roadmap.md, adding-shaders.md, the agents' renderer.md, FEATURES.md. Out of date: nothing
known in the user guides.

### 2026-12-23, pages of one column stand in the middle

What a person sees: on every page that is one column of reading or settings (Mission, Humanity, Rules, Laws,
Roadmap, Devlog, Donate, Privacy, People, Bugs, Governance, Organisations, Stuff, Wallet, Server settings, the
Menu and more), the column stands in the middle between the corner menus, in the app and on the website, one
width for all of them. Settings > Widgets has a new slider, Page column width. On the website the footer's
arrow tab stands in the bottom bar on a wide window and no longer lies over the page's words. In the app's
Server settings > Channels, a channel's description is a box on a line of its own under its row. Updated in the
commit: PAGES.md ("Single-column pages"), ui-system.md, web-native-parity.md. Out of date: any picture or
sentence that places these pages' words at the left.

### 2026-12-22, "Homes stand on every plot of the ship"

What a person sees: past the first dozen homes the street goes on: each plot has its own house, in its own
walls, roof and paint, with greenhouses, beds and trees, and a paved street in front of it, from the street,
from the air and from outside the front wall, where only flat pictures lay on the floor before. Their rooms
are lit at night. All the homes' glass is clear now: you see through it, and it mirrors the light round it,
where it was near black by day. How far off the homes stand is in data/ship/drums.ron (`far_plots`:
`bars_m`, `whole_m`, `plain_m`, `trees_m`). Updated in the commit: ship-generator.md section 3c,
FEATURES.md, the guide docs/user/creating/ship-and-home.md. To update: any page that says the far plots are
empty or only pictures, or that the homes' glass is dark or tinted, and pictures of the ship's street taken
before today.

### 2026-12-22, a row of every particle effect on the first street (visual-effects.md section 3a)

What a person sees: with Developer mode on, the first street outside the home has a stand for every effect in
`data/particles.ron`, each with a sign with its name and what it costs a frame, in three rows: calm, as it is and strong. E at a
stand opens a panel that changes the effect while it runs, with Save (into the file, notes kept) and Put back.
The Dev page has a card with Stop all and a Go there for each. An explosion goes off as a burst, and no more than three
flashes a second are drawn anywhere. New for modders: `data/particles.ron` changes the running game when saved; its field
`burst`; `data/dev/effects_row.ron` says where the stands are. Updated in the commit: visual-effects.md,
hot-reload.md, fire-props-and-combustion.md, FEATURES.md, render-frame.md, performance-profiling.md. Out of date: no guide in
`docs/user/creating/` tells how to make or change a particle effect (the notes at the top of `data/particles.ron` do); how-to
pages about Developer mode do not mention the row. Wait with a guide until the next landing: the
fields for size, colour and pictures change with it. Chinese: the 72 words that start `effects_row.`.

### 2026-12-23, chili needs the pressure canner (BUG-696), and every ability has a row (BUG-695)

What a person sees: Can Chili asks for the pressure canner and a utility knife, as Can Carrots and Can Potatoes do, and
a jar of Canned Food keeps a year, not ten. On Avatar, each ability stands on its own row with its whole name. Out of
date: `pressure_canning.md`, "How the game models it", names only the carrots and the potatoes; Can Chili is the third
(pints, 75 minutes; the guide has no time for quarts). To check: any guide that says Canned Food keeps for years.

### 2026-12-23, the ship has better reactors (master plan 1.25)

What a person sees: Colony's Power card names a reactor cooled by helium that turns its own turbine, 302 MW each, where it
said the kind that powers Pevek, 30 MW. There are still 70, one for every 500 homes, so 21,140 MW in all. Nothing else
changes yet: the ship stands by a star. Out of date: `docs/user/story/what_is_made_up_in_this_game.md` could say that the
reactor is a real design from Japan that nobody has built. Chinese: the name in `data/ship_power.ron` and
`data/game_example.json` is new.

### 2026-12-23, five more safety guides in Chinese, and what their English got wrong

What a person sees: How Your Body Works, Bleeding and Wounds, When Food or Water Makes You Sick, Where Your Own
Electrical Work Stops, and Floating and Boats are in Chinese. Translating them turned up mistakes in the English,
mended in both: three places not to press, not one (an injured eye, a skull that may be broken, an object in the
wound); washing alone is not enough for a possible rabies exposure; a tourniquet's place in the first steps; how
far to stay from a fallen power line, and looking first at what a shocked person is touching; whom to call for
someone in the water, in six places; blood ketones, very high blood pressure, sepsis and a baby who may be dried
out, each with when to call; the game's Botulism and its broken bones; fly mode on the Cheats page. American rules, dates and markings say that they are American.
Updated in the commit: the five guides and their Library copies, words-i18n.md section 10, FEATURES.md, the finding
2026-12-23-emergency-and-crisis-lines.md.

### 2026-12-23, the living room's furniture is our own (blender-models.md rung 3)

What a person sees: in every home the double bed, the nightstand, the wardrobe, the desk, the chair, the low table, the
pantry cupboard, the fridge with its freezer, the couch, the bookshelf, the low shelf and the dining table are new models,
the wood ones oak with a grain, where Kenney's plain set stood; and the refuge has two steel benches where grey boxes were. Updated in the commit: blender-models.md, FEATURES.md.
To check: the third-party credits, which still name Kenney's Furniture Kit (right: the rug, the mirror's
frame and more of it are still drawn).

### 2026-12-23, thirty-one more things in the home are real models (blender-models.md rung 2)

What a person sees: in the homestead's wet room a glass shower, a water heater, a toilet and a basin; in the kitchen
a steel sink with a tap; in the plot under the home a workbench with a vise, a refinery, a recycler, a rolling mill, three
printers, a battery bank with its charge lamps, a scrubber, a purifier and a blue water tank with a level gauge; the respawner, the composter, the air handler, the refuge's canisters, bottle and valve, the trunk's power
and water boards and the garden's watering box. All were plain boxes. The pipe that brings beads to the printers ends in a collar on each. The single bed, stove, oven, sewing machine and wood stove of the
build menu are models too. Updated in the commit: blender-models.md, FEATURES.md. To check: any page or picture that
shows or describes these as boxes.

### 2026-12-23, models glow, have clear glass and wear several materials; no more sparkle (blender-models.md section 3)

What a person sees: things across a room and leaves across a garden no longer shimmer as you walk; the washing
machine's display is lit. For people who make models: a file may have several materials, an Emission colour
glows, an Alpha under 1 is clear glass. Updated in the commit: blender-models.md, materials-and-pipelines.md,
renderer-roadmap.md, adding-3d-models.md, model-pipeline.md, 3d-model.md and its Library copy, FEATURES.md.
To check: any guide that says a model may have one material only.

### 2026-12-23, first aid and mental health in Chinese, and the numbers for where you are

What a person sees: the guides First Aid Until Help Arrives and Mental Health Under Strain are in Chinese, and
both now have, in English too, a table of the numbers to call in Hong Kong, Macao, mainland China, Singapore,
Taiwan and the United States (ambulance, fire, police, poison, crisis line). American numbers say that they are
American. Updated in the commit: both guides and their Library copies, words-i18n.md section 10, FEATURES.md, the
finding 2026-12-23-emergency-and-crisis-lines.md. Out of date: `data/safety/outside_help.json`, which has none of
the five places (the guides still naming American numbers are listed in the entry above).

Later the same day, in Chinese only: the Mission page's promise and its first line read warmer, and the
Donate page's answer about the HOS coin says two things more exactly. No doc is left out of date by it.

### 2026-12-22, drills (alien invasions rung 3c, alien-invasions.md section 10)

What a person sees: after five hours played the ship holds a drill at the mall's goods door. Crew in bright
yellow-green tops play the raiders. A blow either way only marks somebody out, and when it is over nothing is
changed. Settings > Gameplay > Attacks has a new level between Off and Few, Drills only, and a button, Hold a
drill now, which works aboard the ship in a person's own world. Updated in the commit: alien-invasions.md,
creatures-and-combat.md (new 2.9), FEATURES.md, STATUS.md, the modder guide creatures.md and its Library copy.
Out of date: the help topic for Settings > Gameplay, and any page that lists the Attacks levels.

### 2026-12-22, the crew who are hurt in an attack (alien invasions rung 3b, alien-invasions.md section 10)

What a person sees: when the mall's goods door gives, up to three of the crew are hurt and sit at a table in
the food hall, each with a ring saying what is wrong. Standing by one and pressing the Use key (E) once gives
first aid: one go at Forgiving, or at Realistic the steps for bleeding, a bite or a broken arm, each with its
reason. It pays 5 CR a person and trains first aid. The ship's medics see to the rest within the hour and
nobody dies. The words of Settings > Gameplay > Fighting now say it decides this too. Updated in the
commit: alien-invasions.md, creatures-and-combat.md, FEATURES.md, STATUS.md, the modder guide creatures.md and
its Library copy. Out of date: first_aid_until_help_arrives.md's part on what the game has of first aid (its section
"How the game models it"), any list of ways to earn CR, and any list of what trains first aid.

### 2026-12-22, bracing and mending the door in an attack (alien invasions rung 3a, alien-invasions.md section 10)

What a person sees: while something is trying to get into the mall's goods door, standing inside it and
pressing the Use key (E) once sets a steel brace across it, and goes on with the next until they step away.
A door that was broken can be mended the same way, sooner than the crew's hour. Settings > Gameplay has a new
row, Fighting: Forgiving (one patch) or Realistic (clean, fit, weld, test, each with its reason). When an
attack is over, anybody who set braces or stopped attackers is thanked and paid 25 CR; mending pays 15 CR.
Updated in the commit: alien-invasions.md, creatures-and-combat.md, FEATURES.md, STATUS.md, the
modder guide creatures.md and its Library copy. Out of date: the help topic for Settings > Gameplay, any list
of ways to earn CR, and any list of what trains construction, repair and welding.

### 2026-12-22, "The refuge holds its own air, and the home loses its with the ship" (ship-life-support.md 13.9)

What a person sees: when a hole takes the air of their ring, or of the strip under their home, the house and the pod
lose theirs too, and a notice says so and where their refuge is. The refuge's door does not open while the air pushes on
one side: E turns its valve first, and its gauge, canisters and oxygen bottle show live figures. New for modders:
`data/ship/refuge.ron`. Updated in the commit: ship-life-support.md, FEATURES.md, and the modder guides ship-and-home.md,
modding-basics.md and tuning-numbers.md with their Library copies. Out of date: no player guide says what to do when
the ship loses its air (go down the lift, shut yourself in the refuge, turn the valve before you leave), and the glossary
has no card for "refuge".

### 2026-12-22, a danger is understood in many words (BUG-694, front-door.md section 7.4)

What a person sees: the guide searches understand most ways of writing that someone is in danger, first aid first. For
modders: a line of `alone` in `data/front_door/search_words.json` may use `...`, `a/b` and `someone`. Updated in the commit:
front-door.md, BUGS.md. To check: a modder guide that describes `search_words.json`, if there is one.

### 2026-12-22, a phone's footer tab leaves the page alone (web-native-parity.md)

What a person sees: on a phone the small tab with the up arrow, which opens the site's footer, stands at the right end of
the yellow warning strip on every page, where it was in the middle, over the page (with the strip muted: the bottom right
corner). The chat's message box stands lower for it. Updated in the commit: web-native-parity.md, phone-tester-path.md. To
check: pictures of the website on a phone.

### 2026-12-22, Colony's new cards in the menu's hint

Colony shows two more cards with the mothership chosen, **The ship's air** and **The yard**. The guides
and the help are done (2026-12-22). Left: the menu's own line for the page, `colony_hint` in
`data/i18n/en.json`, names the power, the captain, the crew and the hangars but neither of these. The line
is written into `web/shared/shell.js` too, so it goes with that file's next change: `gen-i18n.js`,
`gen-navigation.js` and `gen-every-page.js`, then a new `?v=` for shell.js on every page.

### 2026-12-22, the big home's ventilator is in no December budget (data/home_outline.json)

Not a code landing, and a design choice more than a wrong word. The two climate sums this entry asked for were
worked out again on 2026-12-23. Left: the big home's December load of 11.0 kWh a day has no climate power in it,
but its heat recovery ventilator can take about 4.0 kWh a day all winter (165 W, with the weakest fan 10 CFR 460.204
allows), and the 28 panels meet the 11.0 with nothing to spare. Either about 10 more panels, or a slower or better
ventilator, then the power loop's lines and the climate loop's balance line that says "NOT YET SETTLED". The floor
pumps and the spot air conditioner are not added up either.

### 2026-12-22, the ship's master plan cites the setting by old line numbers

Not a code landing. docs/design/mothership-master-plan.md cites the setting by old line numbers (1045, 1091, 1215,
1218, 1221, 3657) and still puts Hangar Bay 1 in the bow (76 to 79, 963, 1043 to 1046, 1199, 1260, 3848). The
Mothership session has this doc open: ask it first.

### 2026-12-21, "Simplified Chinese": what is left of the English the translators questioned

Everything else in this entry was checked and put right by 2026-12-23. Left:
- Two how-tos, each with a review hash, so a change needs its second reader again: `change_furnace_filter`'s two
  "Stop and call" lines say only "call 911" (the line under them, `who`, says 911 is the United States);
  `boil_water_safe` gives the CDC's 6,500 feet with no metric beside it (about 2,000 m).
- The Accord's closing line (docs/accord/humanity_accord.md, second to last) begins with a stray comma, ", Michael
  Boisson (Shaostoul)": the sweep of em dashes on 2026-06-12 (62a1a843c) turned the dash before the name into it.
  It is the Accord's own text, so the operator says how it should read; then its Library copy and its Chinese.
- Comments in code, with the next change to each file: `src/engine/file_transfer.rs` line 9 ("straight to R's
  device") and `web/chat/chat-file-transfer.js` line 11 (quotes the old "instead of through the server" line). A big
  file passes through the server's call relay by default, which keeps nothing.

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
   `docs/ai/builds.md` and `docs/ai/orchestrator.md` (the stories and measurements word for word at
   the end of `docs/history/gotcha-incidents.md`). Left: `docs/ai/release.md` (41 KB), the same way:
   cut repetition and move incident stories to that file, keeping every command, path, number and
   rule.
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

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

### 2026-12-23, the yard gun (alien-invasions.md section 10, rung 4)

What a person sees: on the wall at the end of the mall's service yard hangs a gun, and on the market's side of the same
wall, by the goods door, is its cabinet. From the first warning of an attack or a drill until it is over, standing at the
cabinet and pressing the Use key switches it on. It turns and fires by itself at the attackers only (paint in a drill), and
it needs the ship's power: the lamps on it and on the cabinet are green while it guards. The attack's card says whether it is off, on, or
without power. Whoever switches it on is thanked and paid as other helpers are. Once it is on, the same key at the cabinet shows
the view of its camera: look around to turn it, the strike key fires, the Use key again leaves it. With Settings > Gameplay >
Fighting on Realistic it runs out of rounds, gets too hot and jams; loading it and clearing a jam are jobs at the
cabinet. Updated in the commit: alien-invasions.md,
creatures-and-combat.md (new 2.11), turret-defense-minigame.md, activities.md, FEATURES.md, STATUS.md, adding-sounds-music.md,
the modder guide creatures.md and its Library copy. Out of date: help topics about attacks and drills, if they list what a
person can do. Chinese: the words that start `attack.gun` and `attack.job.gun_`, and `gameplay.fighting_note`,
`gameplay.fighting_forgiving` and `gameplay.fighting_realistic`, which now name the gun.

### 2026-12-23, how a hit feels (alien-invasions.md section 14)

What a person sees and hears: a blow has a sound, your arm swings (bare hands punch), what you hit leans away and
gets lighter for a moment, and an animal that dies falls over instead of snapping onto its side. When you are hit the
picture moves a little and a mark at the edge of the screen shows where it came from; a door giving way
and the steps of something heavy that is after you have a mark too. Crew who play raiders punch the door.
Settings > Animations has a new slider, Camera shake, 0 to 100%; Reduce motion turns the movement off. Settings >
Audio > Sound levels lists six new sounds. Updated in the commit: alien-invasions.md, creatures-and-combat.md
(new 2.10), character-animation.md (new 18), audio-engine.md, adding-sounds-music.md, FEATURES.md, STATUS.md, the
modder guide creatures.md and its Library copy, the humanity-animation card. Out of date: the help topics for
Settings > Animations and for accessibility, and the guide audio-file.md, which says a sound file must be .ogg (.wav
works too).

### 2026-12-23, the Stream switches in Server settings decide who may go live (BUG-702)

### 2026-12-23, the Rules page's table does not say all that a ban or a mute takes away (BUG-698, BUG-699)

The server owner's guide and FEATURES.md are done (2026-12-23). Left: the table on the Rules page, in the app and on the
website. Its row for Mute (`rules.mute_does`) names posting, reacting, commenting, calling and voice rooms, but not going
live, and neither it nor the row for Ban (`rules.ban_does`) says that the server's market leaves out what the person
offers until it is lifted. The words are in `data/i18n/en.json` and again in `web/pages/rules.html`, so both change
together, then the Chinese of both keys.

### 2026-12-22, one brightness step for the whole picture (hdr-scene-target.md increment 5)

What a person sees: haze over far ground, clouds against the sky, glass over a room and light shafts mix as light does, where
before each layer was squeezed for the screen first and then blended. No new setting. Updated in the commit:
hdr-scene-target.md, lighting.md, render-frame.md, mirrors.md, materials-and-pipelines.md, plant-impostors.md,
atmosphere-and-sky.md, renderer-roadmap.md, adding-shaders.md, the agents' renderer.md, FEATURES.md. Out of date: nothing
known in the user guides.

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
  file passes through the server's call relay by default, which keeps nothing. `src/net/outside_help.rs` lines 9 and 10
  and `web/shared/report.js` line 330 name one finding behind `data/safety/outside_help.json`, which has two since
  2026-12-23, and `src/net/outside_help_tests.rs` says no row there has a null `child_report`; five have.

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

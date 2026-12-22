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

### 2026-12-21, "The homesteads' gardens differ plot to plot, and dissolve between their levels" (home-grid.md 13.6 rungs 1 and 3)

What a person sees: the twelve homesteads no longer share one garden. Each is dealt a kitchen
garden, a market garden (long beds of one crop each) or an orchard (rows of fruit trees with grass
between), half, a quarter and a quarter, the same on every computer; and walking away from a
garden it thins smoothly instead of popping at 30 m or vanishing at 72 m. Which garden a plot gets
is data/homes/variety/homestead.ron (Notepad: a weight a plan). Updated in the commit: home-grid.md
13.1, 13.5, 13.6 and rung 9, FEATURES.md, the modder guide ship-and-home.md (and its Library
copy). Out of date: none found (a search of docs/user and docs/design for the garden plans
and the kitchen garden found no other page that names one fixed layout).

### 2026-12-20, "Parks and commons across Main Street" (ship generator, home-grid.md rung 9)

- **What changed:** a park or commons cell that the ship's grid puts across Main Street from the
  homes (the last column round, on the rows of the drawn homes) now stands as a plot of its own
  kind: on the steel ship, four parks. Nobody can claim one and none has a home pod. Each is drawn
  with the park's or the commons' home design (`data/homes/shipped/park.ron` and `commons.ron`,
  with their garden plans): an orchard round a lawn across the street from the drawn homes.
  Main Street is 1 m narrower on its far side, the parks' front walks. The design doc, the modder
  guide and FEATURES.md were fixed in the commit.
- **Out of date:** none found yet. A help topic or guide that shows the ship's places (Maps,
  Find) may want the parks named.

### 2026-12-20, "The gardens stand on soil and grass, not the deck" (home-grid.md rung 9's ground)

What a person sees: every homestead's garden and the open grass beside its house, the park's green
and the commons' green now lie on grass and soil in patches, at any distance, instead of the
design's white-grey steel floor; the patches run on from plot to plot. A garden plan names its
`ground` (areas and a look from data/ship/looks.ron), which a person can change in Notepad.
Updated in the commit: home-grid.md rung 9, FEATURES.md, the modder guide ship-and-home.md (and
its Library copy). Out of date:

- docs/design/ship-generator.md, where it introduces data/ship/looks.ron ("material looks is
  `data/ship/looks.ron`, one row a material"): the garden plans' `ground` now draws its rows too,
  so a new look row is also a ground a garden can name.
### 2026-12-20, "Numbering a bug keeps a versioned web script's new version true to its bytes" (BUG-591)

What changed: `just bug-numbers` (scripts/bug-numbers.js), when it numbers a bug inside a web
script a page loads by version, also records the numbered bytes under the version this push added
in scripts/tests/fixtures/script-versions.json. Nobody using the app sees it; it is contributor
tooling. The rules at the top of docs/BUGS.md and the versioned-scripts note in
docs/ai/code-patterns.md were updated in the commit. Nothing else is out of date.

### 2026-12-20, "The project pins Node 26.15.1: Node 24's process.exit can deadlock" (BUG-574)

What a person sees: `just brief` names a computer whose Node is not the pinned 26.15.1, and the
Linux setup installs Node 26. Updated in the commit: docs/BUGS.md (BUG-574), docs/SOP.md (Node
under "Keeping components up to date"), docs/ai/game-boots.md, docs/ai/linux-dev-box.md. Out of
date, each still saying Node 24 where the project now pins Node 26 (26.15.1 or newer):
- docs/contributor/setup-linux.md (lines 9, 83 to 93, 201);
- docs/contributor/setup-windows.md (Step 4);
- docs/user/install-linux.md (line 132);
- docs/admin/SELF-HOSTING.md (line 1014);
- docs/FEATURES.md (line 7947, the doctor's checks).

All but FEATURES.md are Library copies: run `node scripts/build-library.js`. Node 24 still runs
everything; only its `process.exit` can hang, rarely and mostly under heavy load.

### 2026-12-20, "A hospital bed grows no food" (BUG-573)

What a person sees: nothing changes in a shipped home. A hospital bed (or any machine whose id
happens to end in "_bed" or "_field") placed in a home no longer counts as a potato bed or a grain
field in the home's food a day, its garden card or the planned gardens. Updated in the commit:
data/garden/grow_media.ron's header, BUGS.md. Out of date: none found (no doc outside BUGS.md
and the history describes the "_bed" suffix); listed so the cloud project knows the matching changed.

### 2026-12-20, "A new home's car parks at its kerb, not in its garden" (BUG-578)

What a person sees: a brand-new homestead's car (the 1975 Nova) stands on the street beside the
garden, nose along the kerb, a few metres from the garden's gate, instead of among the garden's
beds. When the home moves to another plot, or away while its player is a guest elsewhere, a car
parked at its kerb goes with it. A home design names where its vehicles park, its `berth`, which a
person can move in Notepad. Updated in the commit: home-grid.md 12.10, vehicles-and-flight.md,
world-load-sequence.md, FEATURES.md, the modder guides ship-and-home.md and vehicle.md (and their
Library copies). Out of date:

- docs/design/home-and-ship-structure.md and ship-homes-and-logistics.md describe what a home's move
  carries (pieces and vehicles in the plot's box) without the berth beside it.
- docs/design/headless-sim-runner.md's list of what `sim_boot` does names `starter_vehicles` but not
  that the world's build parks them (`park_starters`).
- docs/STATUS.md, if it lists the starter car.

### 2026-12-20, "The freshness gate runs in the rig's own process" (BUG-574)

What a person sees: nothing; this is dev tooling. Every rig judges its exe with the freshness gate
inside its own process instead of starting the gate as a second program, after a rig on CI waited
two minutes for that program to end. `node scripts/check-fresh-exe.js` and the `just` recipes
that run it print the same words as before. docs/ai/game-boots.md and docs/BUGS.md were updated in
the commit. Out of date: none found (docs/contributor/first-build-and-run.md describes the command
line, which is unchanged). Delete this entry.

### 2026-12-20, BUG numbers are given at the push, not when the work starts (BUG-581)

- **What changed:** a new bug no longer takes a number while its work is in progress. It carries a
  placeholder until the push (the rules are at the top of `docs/BUGS.md`), and
  `scripts/bug-numbers.js` then gives it the next free number from main as it is at that moment:
  `just ship` runs it, `just bug-numbers` by hand, and the orchestrator's merge for an agent's
  branch or a cloud pull request. `node scripts/bug-numbers.js --check` (in `just lints` and
  GitHub's Verify) fails when main holds a placeholder or `docs/BUGS.md` gives one number two
  entries, and the hook on `git push` warns a session about to push one by hand. The commit
  updated `docs/BUGS.md`, `docs/ai/builds.md`, `docs/ai/orchestrator.md`,
  `docs/ai/cloud-project.md` and `docs/contributor/checks-and-lints.md`.
- **Out of date:** `docs/contributor/first-pull-request.md`, section 4's "Which docs you updated":
  a contributor who records a bug fix in `docs/BUGS.md` should head the entry with the placeholder,
  never a number of their own (the merge numbers it), and its section 5 could name the new Verify
  step.

### 2026-12-20, "The ship holds still under a still camera" (BUG-579)

- **What changed:** the generated ship no longer flickers coarse and back when you stop and look
  at it after flying round. The bug list, the design doc (ship-geometry.md, rung 1) and the code
  were fixed in the commit.
- **Out of date:** none found.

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
2. **The agent docs local sessions read on every compile or release:** `docs/ai/builds.md`
   (47 KB), `docs/ai/release.md` (41 KB) and `docs/ai/orchestrator.md` (33 KB). Cut repetition
   and move incident stories to `docs/history/gotcha-incidents.md`, keeping every command, path,
   number and rule. Start after the CLAUDE.md trim lands, since it may move text into them.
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
- **Play holds all of Play** (the Your home lane, operator 2026-12-19): Crafting, Inventory,
  Quests and Characters fold into the Play page as working panels. Until it lands, leave every
  doc that names those pages alone.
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
- **The 34 x 55 m home with a 55 x 55 m hangar on the deck below** (decided 2026-12-19, the master
  plan's 1.12; home-grid.md's note at the top). The built plots, the homestead and the home pod are
  still on the 21 x 34 m cell until the generator's lane rebuilds them. When it lands, these go out
  of date: `docs/FEATURES.md`'s homestead line ("one person on one 21 x 34 m cell"),
  `docs/user/creating/ship-and-home.md` if it gives the cell's size, and the in-app help for the
  plot and the hangar.
- **The player's home moves to the steel ship** (decided 2026-12-19, the master plan's 1.14; ring D
  removed). The game still builds the 1,000,000 module ring (7,765 x 9,318 m) until the generator's
  lane rebuilds. When it lands, these go out of date: `docs/design/ship-generator.md`'s status and
  its five orders, `docs/STATUS.md`'s ship generator row, `docs/FEATURES.md`'s lines on the
  1,000,000 module as the player's ship, and the in-app help that names the ring's size.

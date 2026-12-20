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

### 2026-12-20, "The homepage says both halves, and its search-engine data names the real licences" (BUG-575, BUG-576)

What a person sees: the homepage's line under the name now reads "One free app with two halves:
everyday tools for real life (private chat, tasks, notes, a marketplace, votes, and a library of
practical guides on food, water, power and first aid), and a 3D space game that teaches the same
skills." The tab title is "HumanityOS: free tools for real life, and a 3D space game", and search
results and link previews show a shorter form (`front_door.description`). Both homepages'
structured data now names AGPL-3.0-or-later for the code, CC BY-SA 4.0 for the Library and CC0 for
the data. The design doc (docs/design/front-door.md section 2) and docs/ai/grok.md were updated in
the commit. Out of date:

- `docs/outreach/2026-11-06-account-name-check.md`, "What every word rests on", cites the old
  `front_door.what` as the source of the profile bios it drafted. The bios are the operator's own
  accounts, so the doc needs a dated line saying the homepage's sentence changed and what it is
  now, not a rewrite of his bios.

### 2026-12-20, "just verify-changed: a data file is code for every test that reads it" (dev tooling)

What a developer sees: a change to a file under `data/` (except `data/library/`) now also runs the
lib tests of every workspace member whose source names that file, or reads its folder whole, and of
the members depending on them, and the rig tests when a script under scripts/ names it or reads its
folder; the plan prints one member a line with the source file that named it. The website's example-of-the-game check runs again (the step named a script that had been
renamed, so every run failed it). docs/ai/builds.md was updated in the commit. Out of date:

- docs/FEATURES.md still has no line for `just verify-changed` (the entry below says so); when it
  gets one, it can say data files bring in the tests that read them.
- CLAUDE.md's "Before a push" paragraph lists "the lib tests of what you changed and what depends
  on it": still true, but it does not say a data change counts as a change to the tests that read
  it.

### 2026-12-20, "The Library opens on its Overview" (markdown-reader.md section 2.3)

What a person sees: with nothing named in the address, both apps open the Library on its Overview
(the syllabus, "What there is to learn"), not the catalog's first document (Silverdale, Washington).
The rail's entry is called "Overview" now. Its address is `/library#overview`, and
`/library#curriculum` opens the Accord's "Curriculum: How Humans Learn". On the website, opening
the Overview or the Dictionary is a step for Back and Forward. The design doc, FEATURES.md,
how-to.md and the Teaching What You Know guide were updated in the commit. Out of date:

- Any help topic, guide or post that says the Library opens on a document, calls the view "What
  there is to learn" in the rail or "the Curriculum view", or links `/library#curriculum` meaning
  the view. None found in data/help/topics.json.

### 2026-12-20, "A Commons room is one list in time order, read back through the server you are on" (BUG-570)

What a person sees: in a room two of their servers share (the Commons), the list no longer opens
on one server's old posts above a gap. It shows the posts of the server they are on, newest at the
bottom, with the other servers' posts mixed in by time from there on; scrolling to the top reads
older posts and puts them above, and the other servers' older posts come in at their time as it
goes. The design doc (docs/design/federation-ux.md, "The Commons") was updated in the commit. Out
of date:

- No player guide explains the Commons view's reading back. The guide that covers chat across
  several servers (`docs/user/`) could say that the room's history is read from the server you are
  on, and scrolling up reads further back, to the room's first post.

### 2026-12-20, "Play's page is Avatar" (top-menu-and-game-pages.md section 10, the first of Play's four pages)

What a person sees: the page the Play button opens is called Avatar now, in both apps: you in the
game, with the world you go into, your characters, what you wear and carry, your quests and crafting.
Play names the realm (the bottom-left corner) and its button. On the website the page moved from
`/play` to `/avatar` with no redirect. The design doc, PAGES.md, FEATURES.md, two-realities.md, the
help topic (now `avatar`) and the generated every-page list were updated in the commit. Out of date:

- Player guides and Library pages that say "the Play page" for this page (`docs/user/`, `data/help/`
  beyond the topics already done, `data/library/` sources): it is the Avatar page now. "Play" alone
  is still right for the realm, its corner and its pages as a group.
- Anything that links to `united-humanity.us/play` (guides, outreach notes): it is `/avatar` now.
- Your home, Colony and Play's Market follow as pages of their own; each gets its own entry here.

### 2026-12-20, "The one-person homestead heats its water and breathes its resident" (BUG-568)

What a person sees: the one-person homestead's wet corner has a water heater in the corner beside
its door, and the Home page shows the home's Food loop: one person's 2,200 kcal a day against what
its greenhouses grow (about 3,170 on paper). Its air now counts the person living there breathing.
Out of date:

- Any help topic or Library page about the starting home that says it has no loops, or lists its
  fixtures without a water heater.
- docs/design/ship-life-support.md section 11 was re-measured in the commit; any page quoting its
  older figures (no one breathing) is out of date.

### 2026-12-20, "just verify-changed, and sccache ready behind an off switch" (dev tooling)

What a developer sees: `just verify-changed` runs, before a push, only the checks the change
touches, measured against origin/main, and prints first what it will run and why. `just build-slot
--sccache` (not yet switched on for the operator's PC) makes the dependency crates' compiles go
through sccache, never our own crates; `HUMANITY_NO_SCCACHE=1` or `HUMANITY_NO_REUSE=1` leaves it
out of one command, `just sccache-status` and `just sccache-clear` show and empty its cache, and
`just sccache-measure` measures what it saves on a fresh worktree's cold build.
docs/ai/builds.md and the contributor guides (first-pull-request, dev-loop, README,
checks-and-lints) were updated in the commits. Out of date:

- docs/FEATURES.md has no line for either, beside its build slot and warnings ratchet lines.
- docs/contributor/checks-and-lints.md says "Checked against the code 2026-12-11" above a table
  that now has a "Before a push" row.

### 2026-12-20, "The attack alert: the screen's edges and every line" (BUG-569)

What a person sees: on Settings > Animations, "Test attack pulse for 3s" now works, and so does
being hit while any page is open: for 3 seconds the screen's edges glow and every outline, line and
border turns the alert's colour (red pulsing by default; yellow, flashing white, or a steady colour
that does not move; or nothing, sound only). Two new sliders under the style set the glow's
strength and depth. The design doc (docs/design/ui-system.md, "The attack alert") and FEATURES.md
were updated in the commit. Out of date:

- No player guide mentions the attack indicator yet. A line in the guide that covers Settings or
  accessibility (`docs/user/`) could say what it does and that Solid (no motion), or the
  Animations switch Off, keeps it still for anyone bothered by flashing.

### 2026-12-20, "Gardens planted from garden plans" (home-grid.md, rung 9)

What a person sees: every homestead's garden on the ring is planted instead of bare: an orchard of
dwarf figs, oranges, lemons and bananas along its far fence, raspberries along the street, and a
block of soil beds in columns of one crop each (potatoes, beans, tomatoes, salad, carrots, corn,
pumpkins, beets, strawberries, garlic, sunflowers). The player's own garden shows the same planting
until they put down a bed of their own there. The ring's parks and neighbourhood commons have designs of their own now (a park: an orchard round an open lawn with allotment beds; a commons: a hall with a mess hall, lockers and the notice board, a laundry, a tool shed and a first-aid room), drawn once the generator places them. What grows where is a garden plan,
`data/homes/gardens/*.ron`, text files anyone can edit. Out of date:

- Any guide to the home or the garden (docs/user/) that says the garden starts as bare soil.
- docs/user/creating/: a modder's guide could gain a section on garden plans (a block of beds is
  one line, a tree is one line; positions in the design's metres).
- The glossary, if it defines "garden plan" (it does not on 2026-12-20).

### 2026-12-20, "The ship's own day, one disc at the stern and a dark roof frame" (ship generator rung 3a, master plan 1.18)

- **What changed:**
  - **The sunline:** inside a ring of the steel ship the light comes from the ring's axis, straight
    down onto every point of the floor, on one shared day by the clock you read aboard: daylight
    from 06:00 to 19:00, a dim warm evening to 22:00, an 8-hour night. The far side overhead is lit
    instead of black. The hours and the levels are `data/ship/sunline.ron`, a Notepad edit; there
    is no in-app control yet (logged in `docs/design/in-app-ops.md`).
  - **One disc:** the steel ship has one still disc, at its stern, and its front is open (the order's
    new `tail` field: `tail: Disc`; `head: EndDiscs` is gone). Compare ships has a "Tail" row.
  - **A dark roof frame:** the band roof's ribs, gutters, columns and the glass's frame lines are dark
    bronze (the material `dark_bronze_steel`, which replaces `white_painted_steel`).
  - Updated in the same change: `docs/user/creating/ship-and-home.md` (the order's `tail`, the
    discs rules, the roof's steel), `docs/FEATURES.md`, `docs/design/ship-generator.md`.
- **Out of date:** anything that says the ship has a disc at each end, end discs, or white ribs:
  grep `docs/user/`, `data/help/`, `data/library/` and `docs/OVERVIEW.md` for "end disc", "each
  end", "EndDiscs", "white rib" and "white_painted_steel". The glossary may want "sunline".
### 2026-12-20, "Find and Directions aboard: the map's GPS for the mothership, rung 1" (maps-zoom-to-anything.md, increment 4)

What a person sees: aboard, the Map page has a Find box at its top left. Typing lists what matches
on the ship, the nearest first: the shared places, the streets, every home by its address ("Home 3,
Street 16"), rooms, lifts, your home pod, the hangars and the ship's machines and stores. Choosing
one flies the map to it and draws Directions on the decks from where you stand: the distance, the
minutes on foot and each place walked through. Where no walk reaches yet (your pod and the hangars
are on the deck below, which the lifts join next) it says why. The website's Maps page has the same
in its Ship plan, with a "From" choice. The design doc and FEATURES.md were updated in the commit.
Out of date:

- `data/help/topics.json`, the `maps` topic: it describes the views but not Find and Directions
  aboard (desktop: the Find box on the Map page while aboard; website: the Ship button's plan).
- `docs/user/getting-started.md` or another guide, only if it tells a new player how to find the
  Commons or another place aboard: the Map page's Find now does it.
### 2026-12-20, "The homestead's air handlers" (BUG-549, BUG-567)

What a person sees: in the one-person homestead, an air handler hangs under the ceiling of each
greenhouse (two in the tropical one) and over the living room; the greenhouses hold 75% humidity
and the home's own air 50%, and the coils send every litre back to the tanks, where before the air
reached 100% and mould took the garden. The design doc (docs/design/ship-life-support.md, section
11) and FEATURES.md were updated in the commits. Out of date:

- `docs/user/skills/watering_and_irrigation.md` ("On the ship the water goes round") quotes the
  three-person home's measured day (780 litres drawn, 91 net), and that home no longer ships. The
  home that ships, the one-person homestead, on its measured day at full planting: the irrigation
  drew 381.8 litres, the coils returned all 362.0 that went into the air, and the crops kept 19.9
  (section 11). Its Library copy follows (`node scripts/build-library.js`).

### 2026-12-20, "The website's footer never covers a page; a finger's size for Settings' switches and the corners' arrows" (app-bottom-strip.md, phone-tester-path.md)

What a person sees on the website: the footer (the licence, GitHub, the mirror, Privacy, the content
policy) no longer flashes open over the bottom of a page as it loads, and opened with its tab, every
page keeps room for it, so a page's last lines, its window-tall panes and its bars at the bottom
stand above it instead of under it. On a phone, Settings' switches and its section list, and the
four corners' Back and Forward (a phone turned sideways), are a finger's size. The design docs and
FEATURES.md were fixed in the commit. Out of date: none found (no user or admin guide, help topic or
the overview describes the website's footer).

### 2026-12-20, "Play's pages in its section, on both apps; the website's door leans the right way" (navigation-redesign.md 13.18)

What a person sees: with the four corners, a realm holding few pages (Play today: Play and Your
home) has a button for each page in its part of the bottom bar, beside its corner's picture, in
place of the word "Play" and the list a press used to open; on a narrow window the buttons show
their pictures alone. On the website the door on Play's end now leans the same way as Play's end,
and Play's pages are the desktop's (Your home, "In the desktop app", in place of Worlds, which
neither app has built). The design doc, the modder guide (top-menu.md) and getting-started.md were fixed in the commit.
Out of date:

- Any help topic or Library page with a picture of the bottom-left corner as a single "Play" word.

### 2026-12-20, "The homestead on the steel ship, planned whole" (home-grid.md, sections 0 to 16)

A plan, no code: the top and bottom of the ring got their words (topside for homes and gardens,
underside for industry; "the deck" is only the 5 m structure between them), and home-grid.md now
holds the zoning, the town centre, the ways around the ship (stairs, lifts, ramps, ladders, trams,
fire walls, roads for vehicles and walking mechs, garages, a sold mech's route) and home variety, each with real sizes and sources. Out of date:

- The glossary and in-app help: "topside" and "underside" are the words for the two levels now;
  nothing a person reads should call the underside "level 0", "the deck below" or "the hangar deck"
  (none found in `docs/user/`, `docs/admin/` or `data/help/` on 2026-12-20).
- `docs/FEATURES.md` and `docs/STATUS.md`, if they describe the ring's levels or its town centre.

### 2026-12-20, "The website looks like the app, rung 4: the Settings page" (web-native-parity.md, rung 4)

What a person sees: the website's Settings page looks like the app's: each section in its own
colour (its name in the list, its tinted band, its title and group titles), plain rows with the
words in a column and the control beside them, checkboxes where there were sliding switches, and
the app's sliders, text boxes and buttons. The design docs were fixed in the commit. Out of date:

- Any guide, help topic or Library page with a picture or description of the website's Settings
  as grey names with icons, sliding on/off switches, or uppercase group titles.

### 2026-12-20, "The website looks like the app, rung 4: the Menu page" (web-native-parity.md, rung 4)

What a person sees: the website's Menu page lists pages as the app does (plain rows, the name large
and regular, no box round each), each chapter under a line in its colour, and How buttons show (on
the Menu and in Settings > Appearance) as the app's large radio rows. The design docs were fixed in
the commit. Out of date:

- Any guide or help topic with a picture or description of the website's Menu page as boxed rows,
  or of How buttons show as small round buttons in a bordered box.

### 2026-12-20, "The website looks like the app, rung 3, second part: the shared widgets" (web-native-parity.md, rung 3)

What a person sees: the website's Widget Playground (/widgets) now shows the app's own widgets (a
card, badges, tabs, a check box and its toggle row, radio rows, a slider, a text box, list rows,
a section heading), and its buttons and toggle are the app's (the sliding switch is gone: the app
never had one). A few chat and profile words that should have been in the main text colour now
are. The design docs (web-native-parity.md, ui-system.md's widget registry) were fixed in the
commit. Out of date:

- Any guide for people making website pages (docs/contributor/) that tells them to style their own
  card, badge, tab, check box, slider or text box: the shared classes in web/shared/theme.css
  (`.hos-card`, `.hos-badge`, `.hos-tabs`, `.hos-check`, `.hos-toggle`, `.hos-radio`, `.hos-slider`,
  `.hos-text`, `.hos-rows`) are what to use, with web/shared/widgets.js for sliders and tabs.
- The same guides, for a page's frame: `.hos-page` (2026-12-20), the whole width with the app's
  16-point margin, not a narrow centred column.

### 2026-12-19, "The website looks like the app, rung 3, first part: the theme's own defaults" (web-native-parity.md, rung 3)

What a person sees: every website page's corners are the app's 4 px (they were 8), and headings are
the app's sizes in the regular weight (a section heading is 24 px, no longer 28 and bold). On the
Settings page, the Border Radius, Line Height and the three state colours start as the theme's,
their Reset goes back to the theme's, and moving one slider no longer writes the others. A browser
that had saved the old page's numbers (8 px corners, the old colours) shows the theme's again. The
design doc was fixed in the commit. Out of date:

- Any guide or help topic that gives the website's default corner size (8 px) or the old default
  state colours, or that says the website's headings are bold.

### 2026-12-19, "The website looks like the app, rung 2: the chat page" (web-native-parity.md, rung 2)

What a person sees: the website's chat page draws its two side panels, the member list, the room
header's buttons and the composer's buttons as the desktop app does. The rails are the dark sidebar
colour, 220 px wide. The left rail's headings are the app's (28 px, the triangle, the counts: Servers
counts servers, Groups counts groups). An empty Groups says only "No groups yet": new and join are
the heading's + and arrow. Linked servers are server rows, not a "Federation" list. The member list
starts with My code and Scan (gone from the account menu), then "Friends (n)" and this server's
members, online first, with the follow arrows, a muted name for someone offline or blocked. The
website now has one shared button (`.hos-button`). Then (same day, a second commit) the DMs cog
opens the desktop's menu: Clear all DMs and Delete my server mailbox (each held 5 s) and the DM
notification switch; the mailbox delete is no longer a row at the foot of the DM list. The design docs were fixed in the commit
(web-native-parity.md, chat-layout.md, ui-system.md). Out of date:

- `docs/FEATURES.md`: the website's chat entries (the member list's look and order, My code and Scan
  above the people, the shared button), where they describe the old look.
- `docs/user/getting-started.md`: only if it says My code is in the website's account menu (it says
  "Chat's People has My code", still true).
- Any guide or help topic that tells a website user where "Delete my server mailbox" is (now the DMs
  cog's menu, as on the desktop) or that the DMs cog turns DM notices on and off directly.

### 2026-12-19, "The website looks like the app, rung 1: the corners its own, a phone partly" (navigation-redesign.md 13.21)

- **What changed:** with nothing chosen, the website now shows the four corners on a computer (it
  showed the two rows). On a phone, the website keeps the one-row bar, and so does the app with the
  corners chosen, but the realms keep their colours: the Menu opens on four big buttons (Life,
  System, Play, Society, placed as the corners stand on a computer, the one you are in lit), each
  page shows its realm's colour at the screen's edges, and the line under the bar is in that colour.
  The website's Settings > Appearance has the How buttons show choices too (the top bar among them),
  and the Four corners choice is offered on a phone.
- **Docs left out of date:** `docs/user/getting-started.md` (its Top bar list says "Four corners
  (computers only)" and that the two rows are what a new install shows; the website now starts in the
  corners and a phone shows them partly); `data/help/topics.json` (the Menu topic: "With the four
  corners (a computer's top bar)"; a phone's Menu now opens on the four realms); `docs/user/every-page.md`
  and `docs/user/creating/top-menu.md` where they describe the website's bar or a phone's Menu;
  `docs/FEATURES.md` (the four corners' entry: the website's own, a phone's realms).

### 2026-12-19, "One roof overhead: the homes, streets and halls stand open under the band roof" (BUG-566)

- **What changed:** on the world ship only the ring's own roof of glass vaults is overhead. The
  flat glass ceilings the homestead, the streets, Main Street, the shared halls and each home pod
  drew under it are gone, and the front walks have no glass lids. Each greenhouse keeps a glass lid
  of its own at 5 m. A home file can say `open_roof: true` (a new body field) for a home with no
  roof of its own. Updated in the same change: `docs/user/creating/ship-and-home.md` (the body's
  fields, `floors` as lids), `docs/FEATURES.md` and the end discs' wording in
  `docs/design/ship-generator.md` (the discs' design is rung 5, not built).
- **Out of date:** any guide, help page or Library text that says the home has a glass roof you
  see the stars through, or that the plot is under glass: grep `docs/user/`, `data/help/` and
  `data/library/` for "glass roof", "see the stars" and "roof_material".

### 2026-12-19, "The colony orders go: the steel ship is the only big ship" (master plan 1.14)

- **What changed:** the 10,000, 100,000 and 1,000,000 colony modules are no longer ships in the
  game: their order files (`data/ship/orders/colony_10k.ron` (removed), `colony_100k.ron` and
  `colony_1m.ron`) and their names are gone. The row of every size (Z, F9) and Compare ships show three ships: the
  sector car, Drum 1 train and the steel ship you live on. Updated in the same change:
  `docs/design/ship-generator.md` (its example order is the steel ship's) and `docs/FEATURES.md`.
- **Out of date:** any guide, help page or Library text that lists the colony modules as ships to
  look at, or tells a modder to copy `colony_100k.ron`: grep `docs/user/`, `data/help/` and
  `data/library/` for "colony_", "Colony 10,000", "100,000" and "1,000,000 module".

### 2026-12-19, "The steel ship ends in dry discs" (master plan 3.22.5 and 1.16)

- **What changed:** a still disc 4.7 km across stands at each end of the steel ship, 30 m off its
  rings: its steel frame alone, since no ship of the fleet carries shield water (1.16), with no
  skirts and no collar, so the ends and the gap between the rings stay open. The ship is 5,480 m
  long and 0.77 Gt. The order says `head: EndDiscs`, the sizes are `discs` in
  `data/ship/gen_rules.ron` (`water_m` 0, and the new `frame_t_m2` in place of `frame_share`), and
  the Compare ships form has a "Head" row (none, locomotive, end discs). Updated in the same change:
  `docs/user/creating/ship-and-home.md` (`head`, `discs`), `docs/design/ship-generator.md` and
  `docs/FEATURES.md`.
- **Out of date:** any guide, help page or Library text that says the steel ship's discs hold
  water, or that anything on it carries a water shield: grep `docs/user/`, `data/help/` and
  `data/library/` for "end disc", "collar" and "shield water".

### 2026-12-19, "Hangars under the homes" (master plan 1.12)

- **What changed:** under every pair of facing homes, on the deck 18 m below, the ship has a
  hangar 55 m long running round the ring, and between the hangars a 19 m strip under the homes'
  backs for their lifts, pods and freight lanes. The zone view (Z, F9) shows the hangars orange.
  The hangars' length is `stack.hangar_m` in `data/ship/gen_rules.ron`; their 13 m height is still a
  proposal. Updated in the same change: `docs/user/creating/ship-and-home.md` (`hangar_m`,
  `underside_lane_m`), `docs/design/ship-generator.md`, `docs/design/home-grid.md`'s status and
  `docs/FEATURES.md`.
- **Out of date:** any guide or help text that says the underside is one open hall, or that the
  freight lanes run under the round paths: grep `docs/user/`, `data/help/` and `data/library/` for
  "underside" and "freight lane".

### 2026-12-19, "The homestead turns onto the 34 x 55 m plot" (master plan 1.12)

- **What changed:** your homestead fills its whole plot. The house and its lift stand at the plot's
  back, the greenhouses, the hens' run and the open grass beside them, and the 34 x 34 m square
  from the street is a garden: you come in through its gate and cross it to the front door. A 2 m
  fence with a gate keeps the hens on the grass off the garden's beds. The home pod 18 m below turns
  with the house. You still wake inside the front door. A grid of machines in a home's machine file
  can now turn (`rotation` on an `arrays` row). Updated in the same change:
  `docs/user/creating/ship-and-home.md` (the homestead's size and its example wall),
  `docs/design/minimum-home.md` 5.1, `docs/design/home-grid.md`'s status,
  `docs/design/home-machines.md`.
- **Out of date:** any guide, help page or Library text that walks the homestead from the street
  straight into the living room, or draws it as 21 by 34 metres with the house on the street: grep
  `docs/user/`, `data/help/` and `data/library/` for "front door", "homestead" and "21 by 34".

### 2026-12-19, the website's Play is an example of the desktop's; the home's storage filled out

- **What changed:** united-humanity.us/play no longer keeps an editable list of items and equipment
  in the browser. It shows the desktop app's Play page as an example, read only: a new character of
  the Homestead start, their needs, the backpack, the home's furniture and machines room by room, the
  home's storage, the garden, the asteroids, the car, the first quest, the fleet's ledger and the
  recipe book, in the same four columns (one at a time on a phone), with Get the desktop app in the
  banner and a link to Stuff for a person's real things. The home's storage in the game itself was
  filled out too, so every new character has it: dishes, cutlery, pots and pans, linens and a pantry
  in the kitchen, a new Bedroom (the bed's linens, a wardrobe of spare clothes, the nightstand), the
  workshop's garden tools and cleaning cupboard, and the bathroom's towels and toiletries. The
  website's Settings lost its Clear Inventory row, and Settings' export and device sync no longer
  carry the website's inventory and equipment lists. Updated in the same change: the in-app help's
  Play topic, docs/design/top-menu-and-game-pages.md section 9, docs/PAGES.md, docs/FEATURES.md,
  docs/design/blocking-and-safe-mode.md (3.7) and the research note
  docs/reference/research/2026-12-19-home-items/README.md.
- **Out of date:** none found in `docs/user/`, `docs/admin/` or `docs/OVERVIEW.md` (grepped for
  the website's Play, its inventory and the home's storage). If a guide or outreach note says the
  website keeps "your own list of what you carry", it now shows an example instead; a guide that
  walks a new player through the home could name what the kitchen, Bedroom, workshop and bathroom
  keep (data/places/seed.json).

### 2026-12-19, no shield water anywhere; a storm refuge under each floor (master plan 1.16; design only)

- **What changed:** a design decision, nothing built. The operator, on the end discs' and collars'
  water: "Let's go ahead and get rid of it. Since we got rid of the main shields." Nothing on the
  fleet carries a water shield now: the rings were already bare (1.11), and the discs, skirts and
  collars hold none either. People sit out a solar storm in a refuge on the deck below their home.
  The steel ship falls from 1.14 to 0.75 Gt (32 GWh a home), and a floor near a star takes about
  85 to 150 mSv a year on it. The same change corrected the dose model, which had weighed the open
  ends twice: question 31's earlier "30 to 110 mSv" is now 35 to 125. The discs stay, dry, for the
  locomotive, the still homes and the docks; each ring is sealed by its own edge walls, so a disc
  can undock and fly off while its rings keep their air and their people. Updated in the same
  change: the master plan (1.16, question 31 and notes through 3.18 to 3.22), the fleet-train
  research (sections 12 to 15 and its scripts), and the Library page How Big a Ring Can Be (the
  energy column and "The cap"), with its copy in `data/library/`.
- **Out of date:** nothing in the player guides yet, since none describes radiation doses or
  storms. When the storm event is built, the in-app help and the glossary need "storm refuge" and
  the flare alarm's help. For the generator's lane (code, not the cloud project): the comment on
  `Shield::Bare` in `crates/humanity-ship/src/ship_gen/mod.rs` still says the discs and collars keep
  the water.

### 2026-12-19, People on both apps (navigation.md section 8, rung 7)

The Humanity row's Directory became **People**, on the desktop and the website (`/people`): this
server's counts (in the directory, connected, in the world), who runs it and its listed admins and
moderators (with one press to Rules), the member directory (only members who chose to be listed,
searchable by name; a name opens the person card on the desktop; each row's Look up fills the box
below), Look someone up (your DID, and any DID's key, trust score, AI status and credentials: the
Identity page until now), and who builds HumanityOS (the contributions log, moved out of Settings >
Credits, and Credits and Thanks in the Library; the licences stay in Settings > Credits). The desktop's
Identity page and the website's `/identity` are deleted, no redirect. The directory now names each
person's real role (it showed everyone as a member, BUG-557). On the website, the front door's "Restore
from recovery phrase" opens the chat's restore form (BUG-558), and `/settings#privacy` opens Privacy
(BUG-559).
Updated in the commit: `docs/design/navigation.md` (sections 8, 9, 14 and the status), PAGES.md,
FEATURES.md (People, the contributions entry), `docs/design/web-native-parity.md`,
`docs/design/contributions.md`, `docs/design/credentials-and-trust.md`, `docs/design/mobile-pilot.md`,
`docs/reference/ui-navigation-map.md`, `docs/user/every-page.md` (generated), CREDITS.md and its Library
copy, the help topic `people` and the `identity` topic's look-up sentence (`data/help/topics.json`), the Organisations invite hint (it sent a person to
the Directory page for their key; Settings > Account has it, with Copy) and the glossary's "endpoint"
(it said the Identity page prints them). Still out of date, for a cloud thread:
- `docs/UI-AUDIT.md`'s deferred item about the native Identity page (its look-up works since BUG-435,
  and the page is People's Look someone up now);
- any user guide or how-to that sends a person to the Identity page or `/identity` to see their DID
  (grep "Identity page", "/identity" and "Directory" in `docs/user/`, `data/how_to/` and
  `data/help/`): it is People > Look someone up now;
- `docs/ai/onboarding.md`'s route table: `/api/members` takes `?staff=true` (the listed owners,
  admins and moderators alone), and each entry's role is the one the server enforces.

### 2026-12-19, "The steel ship is the world ship, on the 34 x 55 m plot" (master plan 1.12 and 1.14)

- **What changed:** the ship you live on is the steel ship: two bare rings of S690QL steel, each
  4.6 km across at the floor and 2,670 m long, 17,055 homes a ring, a turn every 96 s
  (`data/ship/orders/steel_ship.ron`, `world_ship` in `data/ship/drums.ron`). Every home's plot
  is 34 m along the ship and 55 m round it (`gen_rules.ron`'s grid), so the row of every size
  (Z, F9) shows the steel ship beside the older orders, and the colony sizes that name their homes
  are wider (the 1,000,000 module 24 km across). A ring is now as long as its whole row pairs. The
  order form on Compare ships has a third shield choice, "None on the rings". The glass roof's
  vaults span a block of four plots (225 m on the steel ship), its ribs and columns sized for it.
  The vantages `zones-steel-ship-floor`, `looks-steel-ship-floor` and `zones-steel-ship-half`
  replace the 1,000,000 module's floor views. Updated in the same change:
  `docs/user/creating/ship-and-home.md` (the plot, the shield choice, the field values),
  `docs/design/ship-generator.md`, `docs/design/home-grid.md`'s status,
  `docs/design/home-and-ship-structure.md` and a new `docs/FEATURES.md` entry.
- **Out of date:** any guide, help page or Library text that calls the home ship the 1,000,000
  module, a plot "21 by 34 metres" or a cell "34 m round": grep `docs/`, `data/help/` and
  `data/library/` for "1,000,000", "21 x 34", "21 by 34" and "colony_1m". The master plan's 1.14
  "What follows, in the generator's lane" is built (the steel ship's order, its ring and the home on
  it; the discs are still to come).

### 2026-12-19, Play reflows to as many columns as fit

What a person sees: a Play page narrower than his TV no longer drops to one column at a time. It
shows as many columns as fit (each at least 420 points), and the rest stand under the first ones:
a window or wall screen 1280 wide shows You, Your home and the quests side by side, with Crafting
under You. Only a phone held upright shows one column at a time, with a button for each. Since a
later commit the same day, every section fits its narrower column: the garden's grow areas and the
asteroids stand two across there (four and three on his TV), and a tower's title row and a picked
item's Move to row wrap.

- **Updated here:** top-menu-and-game-pages.md section 9, PAGES (Play's row), FEATURES (Play), the
  play help topic, play.ron's comment.
- **Left for the duet:** any player guide that says a narrow window shows one column at a time, or
  that the garden always shows four grow areas across.

### 2026-12-19, Your home's power chart after the ship's power was counted once

What a person sees: on Your home's Power card (and Play's home section), a ship-fed home with no
generator of its own reads "Making 0 W"; its balance below nothing now shows in the ship's blue,
not amber, since the ship covering it is how the home runs. The flow chart's battery band is the
batteries charging: for about the first hour in the cell home, "From the ship" is about 2 kW more
than "Used in your home", and the difference is "Into the battery". A store a hair from full on the
ship's line still reads "Into the battery", never "Made, not used", and a watt or two of rounding
draws no band.

- **Updated here:** docs/design/companion-play.md ("The dashboard, as built", a checked line),
  docs/FEATURES.md (the ship's status in Your home: `power_ends`, `balance_ink`, the test).
- **Left for the duet:** any player guide that describes the Power card's colours or its bands
  (none found by a search of docs/user).

### 2026-12-19, the title screen opens where it settles

The title screen no longer jumps from the top of the window to the middle just after it opens. Its
first frame is laid out hidden, to measure its height, and it appears already in the middle.
Updated in the commit: `docs/design/navigation-redesign.md` 13.20 (point 6 and its tests). Out of date:
none found; no guide in `docs/user/` or `data/help/` describes the jump.

### 2026-12-19, Play holds all of Play: the Inventory, Quests and Characters pages folded into it

What a person sees: the Play page is the game itself. Across the top, the world Enter the world goes
into and who goes in, a button per character saved on this computer (pressing one chooses them),
"Choose who and where" (the full character picker) and Enter the world. Below, four columns: You
(status, what you wear, your pack), Your home (how it stands and what needs you, then storage, the
garden, mining, vehicles), Quests and the fleet (the quests step by step, then the fleet's stock)
and Crafting (the recipe book). The Inventory, Quests and Characters items are gone from Play's row
and corner (Crafting went earlier the same day); Play's row keeps Your home, plus Worlds and
Servers (planned). I, a chest's Store, the Map's asteroid and the Mission page's Get oriented open
Play at that part. Your home keeps its own page for the full dashboard; its band on Play opens it.
Arrange's file is now `data/gui/play.ron` (renamed `data/gui/avatar.ron` on 2026-12-20; was `data/gui/inventory.ron` (renamed)). On the website,
`/inventory` became `/play`: the desktop app's download beside the items, equipment and recipe
book; the website's Play tab opens it (it opened /download).

Updated in the change: `docs/PAGES.md` (the page registry), `docs/FEATURES.md` (the Play entry and
the inventory's sections), `docs/design/top-menu-and-game-pages.md` (section 9),
`docs/design/play-pages.md` (the checked line), `data/help/topics.json` (play, crafting, quests,
your-home; the inventory topic merged into play), the quests' and HUD's "Play > ..." paths.

Docs it leaves out of date (each says "the Inventory page", "the Quests page", "Inventory >",
`/inventory` or `data/gui/inventory.ron` (renamed), or describes Play as a hub of cards; it is now the Play
page's sections, `/play` and `data/gui/play.ron` (renamed: `/avatar` and `data/gui/avatar.ron` since 2026-12-20)):
- `docs/user/skills/*.md` and `docs/user/creating/` (items.md, quest.md, furniture.md,
  status-effects.md and others: grep "Inventory" and "Quests page"), then
  `node scripts/build-library.js`;
- `docs/user/every-page.md` is generated (`node scripts/gen-every-page.js`, run in the change);
- `docs/STATUS.md`, `docs/reference/ui-navigation-map.md`, `docs/design/companion-play.md`,
  `docs/design/play-characters.md`, `docs/design/crafting.md` and the many design docs that name the
  Inventory page in passing (grep "Inventory page", "Quests page", "/inventory" and "hub_summary"
  in `docs/design/`: about 60 files, mostly history notes; say the Play page where it describes
  today).

### 2026-12-19, "When the ship does not assemble, the game says so where you look"

- **What changed:** when a ship file cannot be read (most often a data folder newer than the app),
  the game shows the old default home and now says why in a red message that stays up 12 seconds:
  the file, its line and the parser's words, kept on the build editor's page too. For a field the
  app does not know, it adds that an update will fix a newer file. Every error message (toast) now
  stays up 12 seconds instead of 2.6. The design docs (home-and-ship-structure.md section 2,
  world-load-sequence.md's failure table) are updated in the same commit.
- **Out of date:** nothing else found; `docs/user/creating/ship-and-home.md` (the mistakes note in
  Part 4) says it in the same commit.

### 2026-12-19, "The ship's power is counted once" (the trunk's board is no generator)

- **What changed:** Your home and Ship status no longer read the ship's power twice. The home on its
  cell makes no power of its own, so it now reads nothing made, everything it uses drawn from the
  ship, and nothing given back (it read "making 69,282 W, giving back 69,282 W": the line's rating).
  The trunk's board (`trunk_power` in data/machines/catalog.ron) is the place the ship's line comes
  up, not a generator. The home's battery (its store for when the ship's power is cut) charges from
  the ship's line, so for its first hour the home draws up to 2 kW more while it fills.
- **Out of date:** nothing a person reads gives these figures; a guide to Your home's power, when
  one is written, says the home draws from the ship what it uses.

### 2026-12-19, "The release seeder is back in the repo, off until the operator turns it on" (BUG-556, GitHub issue 6, rung 1)

- **What changed:** nothing a person sees yet; no server seeds. The repo again holds everything a server needs to share its release downloads as torrents: `scripts/vps/regen-releases-manifest` is the seeder, `scripts/vps/release-seeding.json` holds its rules (which files, the trackers, the upload cap, the peer port), and `scripts/provision-vps.sh` installs transmission only with `HUMANITY_SEED_RELEASES=1`, TCP only. It seeds only while Server settings, Services, "Release seeding" is on, read from `/api/server-info` (new field `release_seeding`). The switch's hint and the glossary's "torrent" card now say what is true.
- **Out of date:** `docs/admin/SELF-HOSTING.md` (and its library copy, `node scripts/build-library.js`), where it describes what `scripts/provision-vps.sh` sets up: add `HUMANITY_SEED_RELEASES`, the operator's choice, which opens a TCP port and spends transfer allowance. Also any page that says HumanityOS seeds its downloads today: grep `docs/admin/`, `docs/website/` and `docs/OVERVIEW.md` for "torrent" and "seed" (the hits for "magnet" in `docs/user/` are about magnetism). `docs/admin/torrent-infrastructure.md`, `docs/design/services-toggles.md`, `docs/admin/distribution-mirrors.md` and `docs/FEATURES.md` are already updated.

### 2026-12-19, the title screen as the four corners (13.20)

With the four corners chosen as the top bar, the title screen (the returning player's table of
contents) lists the four realms in place of the categories: Life top left, System top right, Play
bottom left, Society bottom right, each realm's heading opening its table of contents, its groups
and pages under it A to Z. One column where two do not fit; the two rows and the one-row bar keep the
categories. Updated in the commit: `docs/design/navigation-redesign.md` 13.20 (and rung 6's status),
FEATURES.md (Title), `docs/user/creating/top-menu.md` (the `corner` bullet). Out of date: any guide
or post describing the title screen's chapters as the categories (Life, Stuff, Chat, ...) for a
person on the corners; none found in `docs/user/` or `data/help/`.

### 2026-12-19, Inventory in four columns, with Crafting folded in and the fleet's stock

What a person sees: Inventory stands in four columns, You (status, what you wear, your pack), Your
home (Home storage, the garden, mining, vehicles), The fleet and Crafting, each scrolling on its own;
Arrange moves a part to another column or hides it, and `data/gui/inventory.ron` (renamed) holds the same
choice for Notepad (renamed `data/gui/play.ron` (renamed) later the same day, `data/gui/avatar.ron` since 2026-12-20). The fleet column opens on a table: each kind the fleet counts, what the fleet
has of it (the infinity sign while the server's supply is unlimited) and what you used of it or
gave. The Crafting page is gone from the menu: its recipe book is Inventory's Crafting column (I
opens it), and the quests say "I > Crafting > ...". On the website, /crafting is gone and the
recipe book is the Inventory page's Crafting tab (`/inventory#crafting`). The Play hub has no
Crafting card; its Inventory card says how many recipes you can make now.

Docs it leaves out of date (each says "the Crafting page" or `/crafting`; it is now the Crafting
column of Inventory, or the website Inventory's Crafting tab):
- `docs/user/skills/*.md` (about 35 skill guides name "the Crafting page"; grep "Crafting page"),
  then `node scripts/build-library.js`;
- `docs/user/creating/items.md`, `recipe.md` (its "sidebar group" is now the kind picker; the
  website's crafting page is the Inventory page's Crafting tab), `skills.md`, `how-to-procedure.md`;
- `docs/STATUS.md` and the design docs that mention the Crafting page in passing (grep
  "Crafting page" in `docs/design/`; crafting.md, PAGES.md, FEATURES.md,
  ui-navigation-map.md and top-menu-and-game-pages.md section 8 are updated).

### 2026-12-19, "The Server page stops offering coturn and says when a server lacks the release seeder" (BUG-555, GitHub issue 6)

- **What changed:** the desktop Server page's Services section lists one helper program, release seeding (transmission). On a server without it, which is every server today, it says "not installed on this server" and offers no Start. The coturn (voice) row is gone, since coturn is banned, and so is the relay's permission to start it. The Server dashboard's line about "TURN (voice) and torrent services" now names the one real helper. `docs/design/services-toggles.md` and `docs/FEATURES.md` are updated in the same commit.
- **Out of date:** any admin guide that shows the Services panel with a voice row or calls its switches "soft gates". Grep `docs/admin/` and `data/help/` for "Services", "coturn" and "TURN". `docs/admin/torrent-infrastructure.md` and `distribution-mirrors.md` stay right: seeding is still not serving.

### 2026-12-19, "The music block-budget gate holds on every CPU it runs on" (BUG-554, issue 46) and "Comments name the documents that replaced the deleted ones" (issue 43)

- **What changed:** nothing a person sees. A music test that failed CI on some GitHub runners (retro FM costing 1.27 times the orchestra there, 0.87 times on the dev machine) now allows 1.5 times; `docs/design/music-page.md` (the block budget) says why, in the same commit. Four code comments that named deleted docs now name their successors.
- **Out of date:** nothing; no user, admin or help page names the block budget or those comments.

### 2026-12-19, the four corners: no "You are here" line, and where the Menu page's pieces went (13.19)

With the four corners chosen, a corner's page (a realm's table of contents) no longer shows "You are
here: ..." above its pages: its heading names the realm (the line had named the page it was opened
over, so Play's page read "You are here: Humanity · Chat"). With the two rows or the one-row bar the
Menu page keeps the line. With the corners nothing opens the page listing every page at once: every
page is in its corner's list, and Help and How buttons show end System's. Updated in the commit:
`docs/design/navigation-redesign.md` 13.19 (points 2 and 6), FEATURES.md, and two hints in en.json
(the realm colours' note in Settings, the wall screen's page hint); the docs queue had already given
`docs/user/every-page.md` and the Menu's help topic their corners sentence. Nothing else found:
no hint, help topic or Library guide tells a person on the corners to press Menu.

In the same commit, a corner whose part holds exactly one page opens that page straight away whatever
`realms.buttons_up_to` says (it did only while the number was 1 or more): 13.18 point 4, FEATURES and
`docs/user/creating/top-menu.md` updated. Once Play holds only the Play page, its corner opens it; a
guide that says Play's corner opens a list of Play's pages will then be out of date (none found today).

### 2026-12-19, "The ship seen from outside its frame stands as it flies" (world frames rung 6)

- **What changed:** past the ship's reach (733 km for the world ship; its frame lets go at about
  917 km) the home and the generated ship are drawn at the ship's attitude, not squared to the
  world's axes, so a ship seen from far off no longer swings end-on at the hand-over. The design
  doc (`docs/design/world-frames-and-coordinates.md`, section 2.2a, rung 6) is updated in the same
  commit.
- **Out of date:** nothing a person reads names this; `docs/FEATURES.md` has no entry for the
  ship's frame at all (rungs 1 to 6). A cloud thread may add one beside the ship generator's, in
  plain words: you can fly away from the ship and look back at it, and it stays as it is.

### 2026-12-19, (BUG-553): a Commons room keeps working with one server down, and a room bridged no more is left

In the desktop app a Commons room (a chat room two or more of your servers bridge) is now made of the servers whose channel lists bridge it, whether or not each is signed in at that moment: when one server's connection drops, the room stays in the Commons, its dot for that server goes, the number beside it still counts both, and what you type goes through the other server. A Commons room that fewer than two of your servers bridge any more (deleted, no longer federated, or the servers unlinked) is left for the same room on the server you are on, else #global. Updated in the same commit: `docs/design/federation-ux.md` (the Commons rules and build order 7), FEATURES.md. Out of date: nothing found in `docs/user/`, `docs/admin/` or `data/help/` (no guide describes the chat Commons; the in-app Commons explainer's words already say "two or more of your servers"). Delete this entry once checked.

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

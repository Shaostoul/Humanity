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

### 2026-12-18, the four corners' top left: Back and Forward beside Life (13.19)

With the four corners chosen, the top bar now holds Back and Forward alone beside Life's corner (each
wider than before): the Menu button and the path ("H · Notes") are gone from it, because the lit
corner already says where you are. The Menu's Help (guidance for the page you were on, Report a
problem) and How buttons show (button style, separator, which top bar) now close System's table of
contents, so that is where to change the top bar back; How buttons show is also in Settings >
Appearance as before. The one-row bar (a phone's) and the two rows are unchanged. Updated in the
commit: `docs/design/navigation-redesign.md` 13.19 (and 13.17's open list), `docs/design/navigation.md`,
FEATURES.md, `docs/user/getting-started.md`, `docs/user/creating/top-menu.md`, and two hints in en.json
(System's corner, the Four corners choice). Out of date: nothing else found in `docs/user/`,
`data/help/` or `docs/outreach/`. A guide or post that says "open the Menu page" to change the top
bar now needs "or, with the corners, System's corner" (none found today).

### 2026-12-19, (BUG-552): a channel reads back to its first post

Scrolled to the top of a room, the desktop app and the website now read the page before (a
hundred lines), draw it above and keep the reader's place, until the top says "This is the start
of #<channel>"; the top also says when a page is loading, and when one could not be read, with Try
again. The website's read view for visitors (`/chat/read`) has a Show older messages button. The
relay's `/api/messages` takes `before` and answers `older`. The operator asked for the whole of
#announcements back; nothing had been pruned. Out of date: nothing found in `docs/user/`,
`docs/admin/`, `data/help/` or `docs/OVERVIEW.md`; the in-app help could say how to read older
messages (scroll up). Delete this entry once checked.

### 2026-12-19, Chat without the server strip, and one Save for the channels table

On a computer, the Chat page no longer draws the server strip under the top menu (desktop and
website): its rooms list names the server the app is on, and a click on another server's room
switches to it. Media, Watch and Server Settings keep the strip; a phone's Chat still folds it into
its header. In Server Settings > Channels (desktop) and the website's Server settings page's
Channels panel, each row's Save is gone: one Save at the end of the column titles saves every
changed row at once, greyed while nothing has changed, and a line per row says what it saved or
why not. The columns have fixed widths, so every picker is as wide as its longest choice and each
column lines up under its title. Updated in the commit: `docs/design/media-round-5-plan.md` 3.11,
`docs/design/server-settings-page.md`, `docs/design/chat-access.md`,
`docs/design/app-bottom-strip.md`, `docs/design/navigation-redesign.md` 13.17. Out of date:

- `docs/admin/federation-live-check.md`, step 1: after ticking Federated, press Save at the end
  of the table's titles;
- any guide or help that sends a reader to the strip's Switch on the Chat page (none found today
  in `docs/user/`, `docs/admin/` or `data/help/`).

### 2026-12-18, the ship's status is part of Your home: one chart for the ship's power and the home's

The Ship status page is gone: its power, water and air are Your home's widgets now (the menu's Play
row and the wall screens that showed Ship status show Your home). Power opens with what the home
makes, uses and the balance in large figures, then one chart of where the power comes from (the
home's own generators, the ship, the battery) and where it goes (the home's machines, the battery,
back to the ship), each band as wide as its watts; then the battery and what the home has drawn
from and given back to the ship in all, and a line of each over time. Water is the same: what
comes in, what is used, the tanks, the store over time. Air shows its oxygen and carbon dioxide
over time under its readings. One toggle picks how far back every graph goes (10 minutes, an hour,
6 hours, a day of game time); the choices are `graph_minutes` in `data/gui/your_home.ron`. The
graphs fill while the world runs and start empty each time the app starts. Air no longer reads 0%
before you enter the world (BUG-551). Docs left out of date:
- `docs/design/navigation-redesign.md` (the table naming "Your place"'s pages) and
  `docs/design/navigation.md` (line naming Ship status under Play): Ship status is no page now;
- `docs/design/player-home.md`, the bedroom table's `_ship_status` cell: that wall's cell shows
  Your home (`_your_home`);
- `docs/reference/ui-navigation-map.md`, its opening paragraph names Ship status among the pages
  the map added;
- `data/help/topics.json`, Your home's second line ("It is for looking, not changing") is out of
  date since companion play rung 2 (2026-11-29) put the machines' controls on the page;
- `docs/user/creating/modding-basics.md` (the files a person may edit): `data/gui/your_home.ron`
  gained the graphs' spans;
- `docs/outreach/since-last-update.md`: worth a line for the next post (the ship's and the
  home's power in one chart, graphs over time).

### 2026-12-18, "The band roof's members" (ship generator rung 4)

The colony module's glass roof now stands on its ribs, gutters and columns at their real sizes (white
painted steel), drawn near the eye; the roof's glass panes are now 0.5 m round by 2 m along (they
were 4 m). New data: `data/ship/drums.ron`'s `members` list and `patches.member_side_per_width`;
`data/ship/gen_rules.ron`'s `structure` gains the roof's sections (`roof_rib_width_m`,
`roof_rib_depth_m`, `roof_panes_m`, `gutter_width_m`, `gutter_depth_m`,
`roof_column_width_m`); `data/ship/looks.ron` gains `white_painted_steel`. No guide covers the generated ship's data
files yet: `docs/user/creating/ship-and-home.md` describes the rooms' files only (checked: it never
names drums.ron, gen_rules.ron or looks.ron), so a modder's section on these three is a doc to
write, not to fix. FEATURES.md and ship-generator.md were updated in the same commit; the crate
cards list files, not items, so they need nothing.

### 2026-12-18, a corner's pages as buttons, for a realm holding few

With the four corners, a realm holding `realms.buttons_up_to` pages or fewer (`data/gui/navigation.json`,
4 as shipped) now shows them as buttons beside its corner when the corner is pressed, instead of
opening its table of contents; one page opens at once. No realm qualifies today (Play holds more than
four pages); Play's corner turns into buttons by itself once its pages are cut to three. Updated in the
commit: `docs/design/navigation-redesign.md` 13.18, FEATURES.md, `docs/user/creating/top-menu.md`
(the field). Out of date once Play is cut down: any user guide that says Play's corner opens a list
of Play's pages (none found today in `docs/user/` or `data/help/`).

Also out of date with the chat box above (13.17), which landed beside this:
`docs/outreach/posts/2026-12-18-four-corners.md`, Society's post, says "The bell beside the corner
holds your notices". The bell is now the chat button: it opens the chat in a box at the bottom right,
and the notices are the chat's Notices row. If the thread is not posted yet, change that line.

### 2026-12-18, the bell opens the chat: the chat box on every page, the Notices in the chat

The notices bell in every top menu is now the chat button. On a computer it opens the chat in a box
at the bottom right of any page (the Chat page's own rooms and conversation; resize it from its top
and left edges; its top-left corner closes it; Open in Chat opens the whole page); on the Chat page
it goes back; on a phone it opens Chat. Alt+C does the same. Its red number counts the notices not
opened yet, and a dot says a conversation is unread. The notices themselves are now a place in the
chat, "Notices", just under the scratch pad, in place of the bell's popup. The chat footer (the
line across the bottom of every page) and its Settings > Appearance row are gone. With the four
corners the button sits on the light cyan band by Society, and the page's colour runs round the
open box while Society's blue faces inward inside it. The website has the same button, box and
Notices. Design docs, FEATURES.md, the bottom strip, notifications and key-binding docs were updated
in the commit (docs/design/navigation-redesign.md 13.17). Out of date: `data/help/topics.json`'s
notifications topic ("The bell at the top shows how many notices..."; the website's mute "its bell"
is still right); nothing else found in `docs/user/` (getting-started's dot is the tray icon's,
still right), `docs/admin/` or `docs/OVERVIEW.md`.


### 2026-12-18, "Every ship is plated, not bare water" (ship generator goal 2, the materials look)

In the materials look (the X key; Settings > Graphics > Ship look) every ship's outside is now its
water shield's tanks: white thermal paint in 12 x 2.5 m plates, lit by the sun, where it was drawn
as deep water and read as near-black blue cylinders. The water shows only where a cut opens the ship
(Z: half or across), and a deck shows its grass on top and its steel plate underneath. What a face
of a part shows is data: `data/ship/drums.ron`'s new `skin` and `shows` on each material row, the
white `painted_tank_wall` in `data/ship/looks.ron`. Docs left out of date: any guide or help page
that describes the ships' materials look or its colours (grep "Ship look", "materials look" in
`docs/user/` and `data/help/`); `docs/user/creating/ship-and-home.md` if it lists drums.ron's
fields. The leftover lines naming the seed ship's deleted files were rewritten in the same commit
(`docs/FEATURES.md`, player-home.md, ship-superstructure.md, ship-homes-and-logistics.md).

### 2026-12-18, ab1425318 (v0.1593.0): the release's outreach entry

v0.1593.0 is tagged. Its release notes (`gh release view v0.1593.0`) are the source. Add its entry
to `docs/outreach/since-last-update.md`, one line each, the way a player would hear it:
- your home now stands on the generated colony ship, round its lift on the 1,000,000-home ring;
- the home pod 18 m below the floor, with the home's machines and stores, and the lift down to it;
- the ship stays where you left it when you step or fly outside it, bookmarks beside it bring you
  back beside it, and Return home always puts you aboard;
- pressing a note's words or a switch's words works again;
- the website's notes are back in the backup and the own-device sync, still sealed (BUG-543: the
  line the v0.1592.0 entry held back);
- the website's bell counts direct messages, and its folded footer no longer covers the window.

Leave out the contributor items (the test flake, the web bundle's homepage, the live-site file check).

### 2026-12-18, the home and ship design docs: fold the overlaps (the operator's ask)

Not a code landing: a cleanup the operator asked for. When the home pod landing (3ee6b2c90) had to
touch 34 docs, he asked: "Can we condense this? Why so many docs?" Most of those edits were one or
two lines, because each design doc names the files it reads at its top. But the home is described
in four overlapping design docs, and the ship in more:
- `docs/design/homestead.md` (23 KB), `docs/design/minimum-home.md` (81 KB),
  `docs/design/home-grid.md` (36 KB) and `docs/design/home-and-ship-structure.md` (27 KB);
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

1. **`docs/PRIORITIES.md` TIER 0 is 144 KB** of the file's 214 KB, and every top-level session
   reads "the top of TIER 0" (CLAUDE.md, START HERE step 2). Cut it to a short ranked list, about
   15 KB: each item one to three lines and a pointer to its design doc or plan. Move what is done,
   or detail that belongs in a design doc, to `docs/history/priorities-archive-2026-12.md` (planned) (the
   older archives' naming) word for word. "Fenced arcs" (38 KB) likewise. Keep every item's number,
   since docs and the journal cite them ("PRIORITIES item 15").
2. **The agent docs local sessions read on every compile or release:** `docs/ai/builds.md`
   (47 KB), `docs/ai/release.md` (41 KB) and `docs/ai/orchestrator.md` (33 KB). Cut repetition
   and move incident stories to `docs/history/gotcha-incidents.md`, keeping every command, path,
   number and rule. Start after the CLAUDE.md trim lands, since it may move text into them.
3. **Superseded design docs:** 26 files in `docs/design/` carry a "Superseded" banner, 1.78 MB in
   all (the 2026-12-11 audit, `docs/dev/docs-audit-2026-12-11.md`, bannered them rather than
   removing them). The KISS rule (CLAUDE.md) says remove what is superfluous: delete each one whose
   successor holds all its decisions (git keeps the old text; name the commit in the successor's
   "Superseded" note), fold any decision the successor lacks into it first, redirect every link,
   and update `docs/design/README.md`. Dated snapshots stay.
4. **Old drafts:** `docs/reference/research/2026-12-08-org-round8/` keeps v13 to v16 of its
   design (1.0 MB) beside the current `design.md` (v17). Delete the four, and have the README name
   the commit where each can be read.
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

### 2026-12-18, "The home pod and its lift" (ship generator goal 3, the furnishing)

Under every plot of the ring the ship now builds a home pod: an 8 x 8 x 3 m concrete room 18 m down
on the underside's floor (`data/ship/home_pod.ron`, zone `pod-<plot>`). The one under your home is
furnished from `data/machines/home_cell.ron` (zone `home-pod`): the workshop along its fore wall
(workbench, smelter, electronics bench, mushroom cabinet), the battery and the CO2 scrubber on its
west wall, the greywater recycler and the composter beside the lift's shaft, the cistern in a corner
of its own and the stores (the Barn, where the household's stock is filed). Your home's own lift
stands in it: call it from the landing beside the house (its car starts at the bottom, 18 seconds
away), step in, Shift rides down 18 m, Space rides up, at 1 m/s (`home_lift` in
`data/blueprints/structure_types.ron`, whose new `speed_m_s` field sets a lift's speed). The HUD names
it "Home lift" with its stops "Home pod, your home". First Steps can be walked to its end at home
again, so the release note's "stops at Craft a tool" line from the goal 3 entry is void. The Maps
page has a third level, Basement 1, the pods', and each level's plan draws only the bodies standing
on it (the pods are not on the ground, the houses not on Basement 1). The pod's roller door onto the
freight lane stays shut until the underside can be walked. The pod and its machines are the household's
(saved in its own file, on its own battery, on the Home page); the shared world, the crew and the
way-finding leave the pods out, as they leave the homes out. The Barn's shelves hold 48 of the
household's crates where you can see them (the goal 3 world drew none: its stores had no racks), and
the lift's landing doors stay shut while the car is on the other floor. A body standing in a
doorway over the pod no longer drops onto the pod's ceiling: a zone's own deck now floors its
whole footprint but for a lift's shaft. The headless walk (CI's "Headless walk" and `just
verify`) walks the cell homestead now (`scripts/lib/cell-walk.js`, 11 legs, the lift to the pod
and back); the storeys rig stays parked. The table's chair is pushed in and the home's spawn sits
just inside the front door, so the way in is clear.

The design docs (home-grid.md, ship-generator.md section 9, minimum-home.md, home-machines.md
section 2.9, movement-aboard.md section 2.2, headless-sim-runner.md, and the thirteen that still
described the hand-made seed ship), `docs/ai/onboarding.md`, `docs/FEATURES.md`
and the crate cards were updated in the commit. Still out of date:
- **`docs/user/creating/ship-and-home.md`**: add the home pod: `data/ship/home_pod.ron` (its header
  says what each part is and where every size comes from; `at` is the pod's corner from its plot's
  corner), and that a household's rows with `zone: "home-pod"` furnish the pod under its home,
  measured from the pod's corner.
- **`docs/user/creating/`'s structures guide** (if one lists `structure_types.ron` fields): the new
  optional `speed_m_s` of an Elevator, metres a second (the game's default 1.5 when left out).
- **Any modder guide that lists `data/blueprints/zone_filler.ron`'s fields**: the new optional
  `narrow`, the smaller unit a zone too small for the filler's own footprint gets, tiled from the
  zone's far corner (its header says how); the storage filler's is a home's shelving.
- **`data/help/topics.json`** and any guide that says the home has no workbench, smelter or stores:
  they are in the home pod, down the lift.
- **The glossary**: "home pod" (the room under your plot where the home's machines and stores
  are, reached by your lift) is new.
- **The release note**: the home pod with its machines and stores, the lift that rides 18 m, Maps'
  Basement 1; First Steps finishes at home.

### 2026-12-18, Your home is a dashboard

Your home (under Play) is no longer one long list. Across the top, a tile for each part of the
home (crops, animals, water, power, air, storage, machines, the drone, the loops) gives one figure
and how it stands; a click goes to that part. "Needs you in the world" is a line per job on one
kind of machine ("Aeroponic tower (16): 160 crops ripe to harvest"), and a click goes there. The
crops are a group per kind of grow machine, each machine a card with a small tile per cup, plot or
shelf: the plant's picture, how far along it is, ripe, dead or short of water, and its details on
hover (a click keeps them). Water shows its tank, power its battery and where the power comes from,
air each reading against its good range. The page's Arrange button shows, hides and moves the
widgets, and saves the choice in `data/gui/your_home.ron`, which Notepad can edit too (the page
picks a saved change up at once). Machine names replace the internal ids the page used to show,
and the ship's Commons garden is no longer counted as your home's. Docs left out of date:
- `docs/user/every-page.md`, the Your home row: say it is a dashboard of widgets you can arrange;
- `docs/user/creating/modding-basics.md` (the table of files a person may edit) and
  `docs/user/creating/tuning-numbers.md`: add `data/gui/your_home.ron` (which widgets show, their
  order and pictures, the tile and card sizes, the air readings' good ranges and their sources) and
  `data/garden/plant_icons.json` (each plant's picture);
- `data/help/topics.json`, if it has a Your home topic: the Arrange panel and the tiles' hover.

The design is `docs/design/companion-play.md`, "The dashboard"; check it against the code it names.

### 2026-12-18, (BUG-548): the ship no longer flies away from someone who steps or flies outside it

The ship's own frame now reaches past its hull (`data/stations/home.ron` `local_frame`; the design
is docs/design/world-frames-and-coordinates.md section 2.2a). Out of the hull with F9 dev flight you
still move with the ship: stop, and it hangs where you left it; fly back in, and you are aboard.
Only far out (50 of the ship's radii, about 730 km for the generated world ship) or down near a
planet's ground does the planet's or Earth's frame take over. The Dev page's Return home is offered
as soon as you leave the hull and always lands you aboard, riding the ship (at the pose saved when
you left if that was aboard, else at the home's arrival point); on a trip that stepped out of the
shared world it stays offered after you fly back into the hull, where it only ends the trip and takes
you back into the shared world. An F6 bookmark saved on
or beside the ship comes back on or beside the ship, wherever its orbit has carried it. Above the
fly speed cap, W now moves you near the ship instead of doing nothing until a sudden jump. Out of
date: `docs/FEATURES.md`'s Dev page entry (the Fly and Travel lines near "Return home, and the F6
location bookmarks") should say Return home lands you aboard and F6 bookmarks keep the ship's frame;
the modder guides in `docs/user/creating/` have no page on `data/stations/home.ron` yet, and the
file's own comments describe `local_frame`. Nothing found in `docs/admin/`, `data/help/` or
`docs/OVERVIEW.md`.

### 2026-12-18, the seed ship's files marked removed (after 1e61cea78, ship generator goal 3)

Goal 3 deleted `data/blueprints/ship_structure.ron`, `hull_profile.ron`, the cabin files and the
hull crate's `hull.rs`. Forty-odd doc lines still named them, which turned check-doc-paths red. They
now read "(removed)", which passes the check, but the sentences round them still describe the seed
ship. Rewrite these for people, against the generated ship (`data/ship/`, the entry for goal 3
below says what replaced what): `docs/user/creating/furniture.md`, `room-structure.md`,
`sharing-a-mod.md` and `ship-and-home.md`, `docs/contributor/dev-loop.md`, and
`docs/game/humanity_one.md`. The design docs that named them, and `docs/ai/onboarding.md`'s world
and starts (First Street, the cabins), were rewritten with the home pod's landing, not this queue's.

### 2026-12-18, (BUG-547): the check for files left on the live site runs before the commit

`scripts/tests/web-root-retired.test.js` now also counts pages and shared files deleted or moved
and not committed yet, so moving one without a removal line in `scripts/sync-web-root.sh` fails
the test before the commit, not only after the push. A contributor-side test; no person sees a
difference. Out of date: nothing found in `docs/user/`, `docs/admin/`, `data/help/`,
`docs/contributor/` or `docs/OVERVIEW.md`; delete this entry.


### 2026-12-18, (BUG-545): the website's service worker is in charge of its pages

The website's service worker is one file at the site root, `/sw.js`, registered once by the shell.
Before, it sat in `/shared/` and covered no page, and the chat registered a `/sw.js` that did not
exist ("SW failed" on every chat load). Now a person who has allowed notifications gets Web Push
from the website when no tab is open: the subscription never completed before. Nothing new asks
anyone anything (the chat still subscribes only after "Turn on" and the browser's own question).
The worker asks the network first for every file, so a page never runs or shows yesterday's file
while online; offline, an open page still gets what it fetched last. The design doc (web-shell.md
2.5), the notifications design, FEATURES.md and the crypto table's Web Push row were updated in
the commit. Out of date: nothing found in `docs/user/`, `docs/admin/`, `data/help/` or
`docs/OVERVIEW.md` (SELF-HOSTING.md's `/api/push/*` row is still true). For the release that
carries it, the outreach line: notifications from the website now reach you with no tab open.

### 2026-12-18, (BUG-546): the app's web bundle lists its homepage once

`scripts/bundle-web.js` no longer writes a redirect to the chat over `app/web/index.html`: the
bundle's `/index.html` is the homepage, listed once in its manifest. Nothing reads the bundle yet,
so nobody sees a difference. Out of date: nothing found (no guide in `docs/user/`, `docs/admin/`,
`data/help/` or `docs/OVERVIEW.md` describes the bundle); delete this entry.

### 2026-12-18, (BUG-543): the website's notes are in the backup and the own-device sync again, still sealed

The website's notes and log go into the file Settings > Export / Import > Export JSON downloads
again, and to your other devices when you press Sync in the chat, both still sealed under your
identity (BUG-534 had left them out of both, so a cleared browser lost them). Importing the file,
or syncing, merges them into the notes this browser keeps; they open only with the identity that
wrote them. Out of date: the Notes help topic in `data/help/topics.json`, "Notes are not copied to
a server or to your other devices": on the website they reach your other devices and your backup
file sealed, never a server.

### 2026-12-18, (BUG-542): words on clickable things are part of them

On the desktop, clicking a note's words in the Notes list opens it (before, only the gaps between
its lines did), and clicking a switch's words flips the switch, wherever the shared switch is drawn
(before, the words did nothing; the Maps page's "Open where I left it" sits over the map, and a
click on it reached neither). Out of date: nothing found. No guide in `docs/user/`, `docs/admin/`,
`data/help/` or `docs/OVERVIEW.md` says where to click, so this entry needs no update; delete it.

### 2026-12-18, eabd0169a (v0.1592.0): the release's outreach entry

v0.1592.0 is tagged. Its release notes (`gh release view v0.1592.0`) are the source. Add its
entry to `docs/outreach/since-last-update.md`, one line each, the way a player would hear it:
- the desktop's Mission, Rules, Roadmap and Devlog pages;
- the four corners menu finished;
- notes kept encrypted;
- the Identity page's Look up and the Wallet's honest send;
- the colony ships at full size (F9 to fly, Z for the zone view, X for the materials look) and
  Maps' Compare ships;
- moderation in the admin log;
- the certificates renewing without stopping the site.

Leave out the contributor items. The notes say the website's notes return to the backup and to
sync between your own devices in the next release. Write that line when the release that carries
BUG-543 is tagged, not before.

### 2026-12-18, "Your home on the generated colony ship" (ship generator goal 3, the home step)

The hand-made seed ship is gone, on the operator's yes ("Yes, delete them"): mothership-1 and
`data/blueprints/ship_structure.ron` (removed), First Street, the 55 x 89 m homesteads, the cabin and
apartment starts, the family household and the hull wrap (and its H key, Settings toggle and
`hull_profile.ron`). Your home now stands on one cell of the generated 1,000,000-home colony
module's floor: a one-person homestead round its lift (the house, the pillar of trunk, stair and
lift, four greenhouses, a hens' coop, open grass), furnished from `data/machines/home_cell.ron` (the acre's home.ron and home_solo.ron stay as files no start names). Its living room is a
new room type, the studio (living, kitchen and bed: its walk-up station is the wardrobe); the
mirror over the wet corner's basin is a real reflection now (the catalog's bathroom `mirror`
carries a mirror) and the look editor's station; the command center carries the acre bedroom's ten
page screens (in-world-screens.md section 6) round its seat, smaller (36 inches) and nearer. The ship's water main and power feed come up the trunk as
two catalog machines, `trunk_water` and `trunk_power` (`data/machines/catalog.ron`). The ring's
streets read "Street N" and the cross path at the floor's lowest point "Main Street"; General
Services stands in the middle of the homes, the Commons three pairs fore of it and the South Commons
four aft, so no home is over five minutes' walk from a mess hall.
The warm greenhouse's wall carries the garden's irrigation (its beds and towers stay watered).
What the home does not have yet, until its home pod below deck: a workbench and a smelter (so
First Steps stops at "Craft a tool"), stores with fertilizer and coal, a battery. A crew member's
AI is told the numbered streets as one ("Streets 90 to 104 each join Main Street"). The Cabin's
opening quest, Settling In (`gs_first_steps_cabin`), went with the cabin.
The ship's places are made from the generator's files and `data/ship/shared_places.ron` (the
Commons, General Services and the South Commons, on cells of their own), and the generated ship is
drawn round you always. Z steps your ship alone, every size beside it, and the cuts (no "off"
any more); the glass roof is see-through; the Render distance hint says your ship always draws
whole.

The design docs (ship-generator.md section 9, home-grid.md, minimum-home.md), the crate cards,
`docs/FEATURES.md` and `docs/STATUS.md` were updated in the commit. Still out of date:
- **`docs/user/creating/ship-and-home.md`**: every part about the ship file, plots along First
  Street, the cabin and the hull. The ship's places are now `data/ship/shared_places.ron` (each
  place's pair, its door and its zone; the header says what each field does); the home is
  `data/homes/homestead.ron` (one cell, 21 x 34 m; its header draws the plan); its furniture is
  `data/machines/home_cell.ron`; the starts file holds one start. Your home's corner is at the
  world origin (`home_at` in `data/ship/drums.ron`).
- **`docs/user/creating/key-bindings.md`**: `toggle_hull` (H) is gone; `toggle_zone_view` (Z) now
  steps your ship, every size, cut in half, cut across.
- **`data/help/topics.json`** and the guides that describe First Street, the cabin, the Commons'
  place beside the homestead, the hull or the 55 x 89 m homestead.
- **The glossary:** "First Street" and "cabin" cards, if any, go; "Main Street" (the cross path at
  the floor's lowest point; `spine` in the files) and "studio" (one room to live, cook and sleep in)
  are new.
- **`docs/ai/game-boots.md`, the `game-checks` skill and the Justfile's rig list:** the rigs that
  walked the seed ship (First Street, the cabin block, the Commons beside the acre, the copresence
  and door-points rigs) are parked until they are staged on the ring; `scripts/home-vantages.json`
  now holds the ring home's thirteen vantages. A visual vantage can now be parked: `"parked":
  "<why, and what re-staging needs>"` in `tests/visual/vantages.json`, and the probe sweep leaves it
  out, printing that sentence (`scripts/lib/parked-vantages.js`). The aboard vantages staged in the
  deleted acre, on First Street, at the cabin block and in the Commons' old place are parked so (the
  orbit, clock, zone-view and materials ones stay live); the visual-sweep skill's guide and
  `docs/ai/game-boots.md` should say what parked means. Nine are already re-staged on the ring home:
  `home-overview-noon` (so `game_boot`'s default park is live again), `home-kitchen-noon`,
  `home-bathroom-noon`, and, renamed off the deleted bedroom, `home-command-center` and the mirror
  checks `home-mirror` with its twins `-nobody`, `-away`, `-off` and `-low` (the wet corner's
  mirror); any doc or skill naming `home-bedroom-mirror` or `home-bedroom-command-center` follows.
- **The design docs that still describe the Cabin's Settling In as current**:
  `docs/design/game-setting-and-intro.md` (its rung table's row 8, the openings paragraph and the
  file table), `docs/design/quest-chains.md` (the openings line) and
  `docs/design/ship-homes-and-logistics.md` (the Cabin's opening bullet): mark it gone with the
  cabin on 2026-12-18.
- **The release note**, as above. Say plainly that First Steps stops at its fourth step ("Craft a
  tool") in the new home until the home pod below deck brings the workbench and smelter.

### 2026-12-18, "Ship generator rungs 0 and 1": every colony ship size, on Maps and full size in the world

Every size of colony ship (the sector car, Drum 1 as a three-car train, and the colony module at
10,000, 100,000 and 1,000,000 homes) is generated from one small order file in `data/ship/orders/`
by the rules in `data/ship/gen_rules.ron`. A new size is a new order file.
- **On the Maps page:** a fifth view, Compare ships. It shows every size side by side, cut in half
  along the spin axis, in flat zone colours, true scale or each fitted. Under each ship are its
  figures. A click on the legend shows one kind alone, a click on a part names it, and Change
  edits an order's fields in place.
- **In the world:** Z steps the zone view through whole, cut in half, cut across, and off. It is
  also Settings, Graphics, "Ship zone view", with its cost, and the Maps "Ship zones" layer. Every
  size stands at full size in a row past the far end of your ship, smallest first. F9 flies you
  round them, and the mouse wheel speeds the flight up. A saved order or rules file redraws
  within a second.

The design docs (ship-generator.md, ship-geometry.md, the master plan), the crate cards,
`docs/FEATURES.md`, `docs/STATUS.md` and `docs/PRIORITIES.md` were updated in the commit. Still
out of date:
- **`data/help/topics.json`, the Maps topic,** names four views. The Compare ships view and the
  Ship zones layer are missing.
- **`docs/user/creating/ship-and-home.md`** has no section on the ship generator's files. These
  are the order files (homes per ring or a radius, rings per car, cars, the band or drum shape,
  gravity, the shield, the hull material, the head), `gen_rules.ron` (the cell grid, path widths,
  shared cells), `zone_kinds.ron` (the colours) and `drums.ron` (the lineup, the patch settings,
  each part's material). Each file's header comments say what its fields do. Leave the seed ship
  parts alone: see Coming.
- **`docs/user/creating/key-bindings.md`** does not list `toggle_zone_view` (Z) among the actions
  you can rebind, if it lists actions.
- **The glossary:** no card for "zone view" or "spin axis", if the app's words mark them.
- **The release note** in `docs/outreach/since-last-update.md` for the release that ships it.

### 2026-12-18, "The generated ships in their materials" (ship generator goal 2), same landing

X in the zone view, or Settings, Graphics, "Ship look", switches the generated ships between their
zone colours and their materials. Materials is the default: the steel hull's welded plates, glass
roofs in their frames, grass and soil on the floor, the radiators' panels, the shield's water, lit
by the sun with shadows. Each look is one row of `data/ship/looks.ron`, editable in Notepad. Also
in this landing: from far off the ships no longer vanish past the render distance, and faces that
lay on one another no longer flicker.

The design doc (ship-generator.md section 6), `docs/FEATURES.md` and the crate card were updated in
the commit. Still out of date:
- **`docs/user/creating/key-bindings.md`**: `ship_look` (X) joins `toggle_zone_view` (Z), if it
  lists actions.
- **`docs/user/creating/ship-and-home.md`**: `data/ship/looks.ron` (each material's pattern,
  colours, plate size, seam width, roughness; its header says what each field does), beside the
  generator's other files in the entry above.
- **The release note**, as above.

### 2026-12-18, 0c156be85 and "Four corners: the hover made plain app-wide": the four corners finished

What a person now sees, in the desktop app and the website alike. Under the pointer every button
gets a lighter face and a 2-point outline (black on the corners' light bands, so it shows there
too). The clock writes UTC after the time when the Time zone setting is UTC, and a press opens the
Calendar on the day the clock shows. The bell beside Society shows a small dot when a conversation
is unread and no notice is waiting, and its panel says how many, with Open Chat. Tab reads the
bars left to right, top bar first; on a narrow window the clock gives way first. Out of date:
`docs/user/getting-started.md`, the Four corners line, says a press on the date and time opens
"the Calendar on today" (now the day the clock shows) and says nothing of the UTC word, the bell
beside Society or its dot. `docs/user/creating/top-menu.md` was checked and is current;
`data/help/topics.json` says nothing about the corners.

### 2026-12-18, 37716a1d5 (BUG-541): the desktop Wallet cannot send yet, and says so

The desktop Wallet page's send form is gone: its Send button wrote a "Sent" line into the history
and took the amount off the balance without sending anything. The card in its place says the
desktop app cannot send SOL yet and names the website's Wallet page, which can, from the same
wallet. Out of date: the wallet help topic in `data/help/topics.json` ("From the Wallet page you
can check your balance, send and receive payments, stake, see token swaps") is true of the
website only; say what the desktop page does (balance, address, history, tokens).

### 2026-12-18, aafc9374d (BUG-540) and a20e8ee8f (BUG-539): federation key words, every proposal kind

Both apps' New proposal forms now list every kind of proposal the server takes (the nine in
`data/governance/proposal_types.ron`, each with its own turnout and majority) where they offered
three. Out of date: `docs/user/skills/making_an_agreement_that_holds.md`, around line 494, names
the three ("a local rule, a change to one of the server's settings, or an amendment to the
Humanity Accord"). BUG-540 only renamed the Host Node page in messages and the website's Add by
key field (Server settings, under Federation); no guide named it.

### 2026-12-18, 027db82cb (BUG-435): the desktop Identity page's Look up works

Typing a DID on the desktop Identity page and pressing Look up (or Enter) now asks the server
and shows what it knows: the public key, the trust score and its parts, the credentials issued to
it, and whether it says it is an AI, with its own words for each kind of failure. Out of date:
the identity help topic in `data/help/topics.json` says nothing of the page's Look up. Found
while checking: the same topic says "The same key is also your wallet address", untrue since
2026-11-19 (the wallet key is made from the seed under its own label, `docs/design/wallet.md`).

### 2026-12-18, d32bb46f3 (BUG-535): every kick, ban and mute is in the admin log

A kick, ban or mute and their undoing, typed in chat (`/kick`, `/ban`, `/mute` and the rest), from a
profile's buttons or in a report's decision, and the typed `/verify`, `/unverify` and `/donor`, now
write a row in Server Settings > ADMIN > Every admin action > Admin log (what was done, never to
whom); before, only what Server Settings itself ran was logged. Worth a line in
`docs/admin/SELF-HOSTING.md`'s table of chat commands (around line 1153) and in `docs/admin/breach-plan.md`'s "Notice it".

### 2026-12-18, 863c6fad9 (BUG-533) and a6b7d30f0 (BUG-534): notes are kept encrypted per identity

Notes are now kept encrypted under your identity: on the desktop in a file per identity in the
`notes` folder beside config.json (no longer in plain text in personal.json), on the website in
this browser. They open only while your identity is unlocked; locked, the Notes page says so.
Out of date: the Notes help topic in `data/help/topics.json` ("kept in a file on this computer",
"kept in this browser"); check its passphrase-lock and Log lines against
`web/pages/notes-app.js` and `src/gui/pages/notes.rs`.

### 2026-12-18, "The desktop gets Mission, Rules, Roadmap and Devlog": four desktop pages, Civilization folded into Mission

The desktop app now has its own Mission, Rules, Roadmap and Devlog pages, mirroring the website's.
Mission holds the old Humanity page's mission text and the live community numbers (the website's
/civilization page was folded into /mission and deleted, no redirect). The **H** button's Humanity
page is now a hub of cards, one per page of the Humanity row (Mission, Governance, Laws, Rules,
Directory, Donate, Roadmap, Devlog, the Humanity Accord), on both apps. The Rules page's takedown
log and copyright form open on the Files page. The Roadmap shows the newest three updates at its
top, and the Devlog lists every release with Load older releases. The page list
(`docs/user/every-page.md`), `docs/PAGES.md`, `docs/FEATURES.md` and the help topics for Humanity
and Mission were updated in the commit. Still out of date:
- `docs/user/skills/the_law_where_you_live.md` ("How HumanityOS and the game model it") says the
  Laws section is on the Humanity page: Laws is its own page, a card on the Humanity page.
- `docs/user/rights/unfinished_software.md` names the roadmap in the Library and on the website;
  the desktop has a Roadmap page now too.
- The help topics for Roadmap, Devlog and Rules (`data/help/topics.json`) are true but say only
  the basics: what the desktop page adds (the newest updates on the Roadmap, Follow and Load older
  releases on the Devlog, "Open the log" and "Report a copyright problem" on Rules) is unwritten.
- The release note in `docs/outreach/since-last-update.md` for the release that ships it.

### 2026-12-17, c781a634d: certificates renew through the running nginx

Every certificate on the servers now renews by certbot's webroot method through the nginx that is
already running. A deploy hook reloads nginx after each renewal. The provisioning script still gets
the first certificate with nginx stopped, because nginx cannot start without one, and then switches
to webroot. Before this, renewal stopped nginx twice a day and the git mirror's certificate
failed to renew. Update every admin guide that describes getting or renewing a certificate:
`docs/admin/SELF-HOSTING.md`, `docs/admin/site-resilience.md`,
`docs/admin/forgejo-setup.md`, `docs/admin/call-forwarder.md`,
`docs/admin/torrent-infrastructure.md` and `docs/INCIDENT-PLAYBOOK.md`. Check them against
`scripts/provision-vps.sh` and `scripts/nginx/humanity.conf`.

### 2026-12-17, bedbf3268 (v0.1591.0): the Donate page's questions, the HOS coin

The Donate page's questions now open in the desktop app (BUG-529), and a new question there
describes the HOS meme coin, on both websites and in the app. Two updates:
- the v0.1591.0 entry in `docs/outreach/since-last-update.md`;
- the Donate page's help in `data/help/topics.json`, if it lists the ways to give.

Keep the coin's wording exactly as the page has it (`data/i18n/en.json`, the Donate FAQ keys).
It was written from a dated finding.

### 2026-12-15 and 16: the base service (rung 1, pieces 1a to 1f)

One launch now starts two programs: the base service (`HumanityOS --background`, in the system
tray, with no world and no GPU), and the game as a second program. The tray menu carries Play
Project Universe, Open Chat, Unlock or Lock, Mute everything and Quit HumanityOS. The servers
stay connected while the game is closed. The commits kept the agent docs, `docs/FEATURES.md` and
`docs/STATUS.md` up to date, but no guide for people describes any of it. Three updates:
- a short guide in `docs/user/` that assumes no experience: what the tray icon is, what each menu
  item does, and how to quit fully;
- the overview, `docs/OVERVIEW.md`;
- the help of any page that gained a control for it.

The design is `docs/design/base-service.md`; check what is built against the code it names.

## Coming (still on a branch: leave these docs alone)

- **Bug fixes**: each fix adds its own entry when it lands.
- **Four corners, the rest**: the chat box folded into Society's corner and fewer buttons in the
  top-left corner (Menu and the path). Both are mocked and waiting for the operator's answer. The
  corners themselves, the hover, the clock's UTC and the bell's dot landed on 2026-12-18 (To
  update, above); guides that describe the chat box or the top-left buttons wait for this.
- **The fleet as a train** (2026-12-18, the mothership master plan's section 3.22): a design
  proposal, with nothing built, waiting for the operator's answers to its questions 23 to 30.
  Question 31 was decided on 2026-12-19: the rings are bare, the discs, skirts and collars (back
  to 120 m) keep the water, and the player-facing word stays "mind"; the research's section 12
  and game-setting-and-intro.md 2.1 carry it, and no player guide describes radiation doses yet.
  It proposes one standard ring of about 100,000 homes, rings riding a still spine between two
  still discs that build them, still homes and a hub on the discs, the jump field between the
  discs, one ring a leg, and food by sunlight piped down the axis. Corrected the same day after
  an independent check (the ends closed by the discs' faces and collars, the ring's energy,
  the hull materials, the sunline, the drive sized by power); nothing outside 3.22 and its research
  quoted the old figures. When he decides and the generator builds it, these go out of date:
  - `docs/user/creating/ship-and-home.md`: the order's new fields (`width`, the round-the-ring
    vaults, the train shield, `head` and `tail` discs) and the disc files;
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

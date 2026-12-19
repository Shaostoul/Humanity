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

### 2026-12-19, (BUG-553): a Commons room keeps working with one server down, and a room bridged no more is left

In the desktop app a Commons room (a chat room two or more of your servers bridge) is now made of the servers whose channel lists bridge it, whether or not each is signed in at that moment: when one server's connection drops, the room stays in the Commons, its dot for that server goes, the number beside it still counts both, and what you type goes through the other server. A Commons room that fewer than two of your servers bridge any more (deleted, no longer federated, or the servers unlinked) is left for the same room on the server you are on, else #global. Updated in the same commit: `docs/design/federation-ux.md` (the Commons rules and build order 7), FEATURES.md. Out of date: nothing found in `docs/user/`, `docs/admin/` or `data/help/` (no guide describes the chat Commons; the in-app Commons explainer's words already say "two or more of your servers"). Delete this entry once checked.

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

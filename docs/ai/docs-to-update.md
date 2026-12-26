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

### 2026-12-24, Settings has a search, and Font Size is Size of everything (docs/design/settings-page.md 2.1b)

What a person sees: "Find a setting" over the list of sections, in the app and on the website. A word people use for a
setting finds it (GUI scale, zoom, mic, dark mode), a press goes to it and rings it for a moment. The setting that sizes the
whole app is called Size of everything, in Settings > Basics and Theme > Text. Settings > Credits shows its contents again.
- Done in the same change: settings-page.md, FEATURES.md, STATUS.md, the design docs that named the setting, the Chinese.
- Out of date: any guide, post draft or picture that says "Font Size" for this setting, or that tells a person to scroll to
  a setting where typing its name is quicker.

### 2026-12-24, the Apps page is a list with details and this computer beside it (docs/design/apps-page.md 2.1)

What a person sees: Project Universe, our own game, is the first row, with Play in its details. The Apps page opens as one list, A to Z, under four headings that never leave it and fold away: HumanityOS,
On this computer, Not installed yet, and Websites, help and services. The picked one's details are in the middle. At the right,
this computer: processor, memory, graphics card, drives, screens, system and what is plugged in, read only and never sent; for a
program whose maker says what it needs, whether each part is enough. Every app Windows' Start menu lists is there with its own
icon and starts from there, not only games and the catalog's programs. The arrow keys move and Enter starts. A narrow window and
a phone show one column at a time, with Back. The covers in six coloured parts are the page's other look, Grid. The website has the
same list; it cannot see what is installed, so it says so, and shows what the browser tells of the device. Eleven programs and shops people
use daily joined the catalog by name (Steam, Discord, Firefox and others).

- Done in the same change: apps-page.md, FEATURES.md, PAGES.md, the page's help topic, and the Chinese for the page, its help and
  the catalog's new entries.
- Out of date: any guide that says "the six parts" of the Apps page or starts at its Grid. No how-to yet for finding out whether a computer can run a program.

### 2026-12-25, the Roadmap is a path to fly along (docs/design/roadmap-flight.md)

What a person sees, in the app and on the website: every item of the roadmap is a world on a road through space. A finished one is alive,
one being built is half done with ships at work, a planned one is only lines. Press one for its name, its status and one plain line; Read
more opens the whole text. Done, Now, Next and Later jump, and the mouse wheel, a drag, the arrow keys and the buttons fly along. "As a list"
shows the same as plain text, as it was, and so does a window with no room for the path. The page's guide starts folded there. For whoever
edits `docs/ROADMAP.md`: every item has an id and an icon after its status and its name and line in `data/i18n/en.json`
(roadmap-flight.md, 6). Updated in the commit: roadmap-flight.md, PAGES.md, FEATURES.md, navigation.md, the page's guide. Left: any guide that
tells how to read the Roadmap. Its Chinese was done the same day.

### 2026-12-25, pages at the largest text size, the night sky's constellations, and Developer mode (BUG-759 to BUG-764)

What a person sees in the app: with Font Size at 200% the Market's Classifieds, Music, the title screen, the Calendar and the Solar System
map fit the screen. Maps > Night Sky draws all of every constellation (before, 48 had no lines and long lines crossed the sky). A page's
guide shows its arrows again ("Settings > Export"). Settings > Basics > Developer mode, turned off, now takes the developer's pages (Dev,
Testing, Performance, Planet Tuner, Claude, Journal, AI) out of every menu; Bugs and Cheats stay, and a developer's page still opens by its
address. Updated in the commit: navigation-redesign.md 13.31, music-page.md, FEATURES.md. Left: any guide that says where the Dev pages are
should say that they are listed with Developer mode on, which it is from the start.

### 2026-12-24, every page's guide stands on the page, and softer boxes (page-guides.md, theme-page.md)

What a person sees on a computer, in the app and on the website: each page's guide is shown beside the page. On a page that is
one column it fills the empty strip at the right; on a wide page it takes a strip down the right side; in a small window, and on
Chat, Maps, Studio and Watch, it starts folded. Its Fold button folds it to a slim "Guide" tab at the page's right edge, which
opens it again, and each page remembers the choice. A phone still has it in the Menu's Help. The boxes behind words are now half
see-through, so the picture behind the page shows softly; the Theme page's "How solid boxes are" sets it, and works over the
website's own sky too. Out of date: guides that say help opens from the ? button only, and the Theme guide where it says boxes
are solid until a picture is chosen.

### 2026-12-24, one place to make things: the Workshop (docs/design/top-menu-and-game-pages.md section 11)

Play has a page called Workshop, in the app and as an example on the website (`/workshop`). Making things moved there
from the Avatar page, which now has three columns: You, Quests and the fleet, and Skills. The Workshop has two parts,
Your workshop (by hand, and a home's own benches) and The colony's laboratory (the big machines everyone shares, such
as the dock's printer with the vehicles). Structures (walls, a campfire) are in Your workshop, among the recipes' kinds.

- Done in the same change: every guide that said "the Avatar page's Crafting section" now says "the Workshop page"
  (`docs/user/skills/`, `docs/user/creating/`, `docs/design/`), by the phrase alone. Worth a read: a sentence that says
  where on the page something stands ("on the right", "the column").
- `data/gameplay/activities.json` and `data/help/topics.json`'s other topics name crafting in passing.
- `data/i18n/zh/`: the Workshop's words (`workshop.*`, `nav.workshop`), the help topic `workshop` (it was `crafting`),
  Avatar's topic and hints, and the quest steps that say where to craft.

### 2026-12-24, there is no money in the game (docs/design/ship-stores.md)

The player has no credits any more, nothing in the game has a price, and the trade window is gone, in the app, on the
website and on the server. The trading post is the **ship's stores**: take what you need, give back anything, and
the ship thanks you. Vehicles are built (the Workshop's laboratory), not handed out. What each player uses and gives is
still counted, by weight and in kilowatt-hours, in the red or the black. Life's Market (real things, real money),
donations, tips and the server's books are unchanged. Play has no Market page either: `/game-market` has no redirect.

- Done in the same change: the design docs, the modder guides (`docs/user/creating/`), every skill guide that named the
  trading post, `docs/FEATURES.md`, `docs/STATUS.md`, `docs/PAGES.md`. The how-to about trading with another player is deleted.
- Worth a read: `docs/user/skills/trading_fairly.md` and `docs/user/skills/making_an_agreement_that_holds.md` say how the
  game handles giving; `docs/OVERVIEW.md` and the outreach notes, for "credits", "buy" and "sell" about the game.
- `data/i18n/zh/`: the ship's stores (`ship_stores.*`), "who may hold something out to me" (it was "who may trade with
  me"), the fleet ledger's words, the engagement mode "Stores", the guides above.

### 2026-12-23, HumanityOS finds its files whoever starts it (BUG-725, config-and-data-folders.md)

What a person sees: started from the tray, at sign-in or from a shortcut, HumanityOS now has every level in Settings > Graphics
and reads every file in its data folder, edits included. A choice in the settings is never replaced by itself: a level this
version does not know is drawn as the usual one and stays chosen. Whoever had clothes, mirrors, shadows, bounced light or
furniture detail lowered by v0.1598.0 or before chooses it once more. Out of date: nothing known; a line in the guides about
modding that says to start the app from its own folder can go, if there is one.

### 2026-12-23, the page's tabs, the bell and the language button in the top bar

What a person sees, with the four corners, in the app and on the website: pages that share a button (Profile and Wallet;
Tasks, Calendar and Notes) are slanted tabs in the top bar, right of Back and Forward, no longer a row under it (that is
for a narrow window and a phone). From Life's corner the bar's red steps darker to the right: the clock, Back, Forward
(slanted bands too, no longer buttons on black), then each tab. Left of the WIP badge stands the language button, on a darker yellow, no longer an icon
under System; left of it a bell, yellow with a number while a notice waits, black with none, which opens the chat at the
Notices. The chat button has no number any more, only its dot for a conversation unread. Updated in the commit:
`navigation-redesign.md` (13.28), `navigation.md`, `notifications.md`, `ui-system.md`, `FEATURES.md`, `tasks.md`,
`getting-started.md`, `top-menu.md`, `translations.md` and the help topics. Left: any other guide that says to press the
row across the top of a page, the first icon under System, or the number on the chat button.

### 2026-12-23, pop-up notices from under the bell

What a person sees: with the four corners, a short notice ("Saved", "Could not reach the server") comes out to the left of
the bell in the top bar instead of over the page; a long one stands just under the bar; on a phone they stay at the
bottom. The website has the same ones now, in the place of the browser's own boxes that stopped the page until they were
pressed. Both apps show a sample of each kind (Theme > Buttons and sizes, and `/widgets`). Updated in the commit:
`navigation-redesign.md` (13.27), `ui-system.md`, `FEATURES.md`, `BUGS.md`. Left: any guide that says a notice or a
message pops up at the bottom, or that the browser shows a box.

### 2026-12-23, the Theme page

What a person sees: a new page, Theme, in the System corner beside Settings, in the app and on the website (`/theme`). How
everything looks is there, in eleven parts: Buttons and sizes, Colors, Icons (all 122 with a search), In the game (the app
only), Lines and borders, Maps and charts, Menu and corners, Movement, Panels and backgrounds, Text, Themes. Settings no longer has Appearance, Animations or Widgets; its section Basics keeps text size, Reduce motion,
hints, language, times and Developer mode, and a button at its top opens Theme. In the app, Save theme
keeps the look when the data is in the person's own folder (BUG-719). Theme > Icons also says how the icons are
drawn, for all or for one: thickness, size, fill, sharp ends, one color, a border that is hard or fades, a glow, a
shadow, and six ready-made looks. Theme > Text says how the words are drawn (any font of the computer, its weight, the
space between letters and lines, a border, a shadow) and Theme > Lines and borders how every line is (thickness, dashes, a
fade, a glow, colors, round corners), each with ready-made looks, and both on every page; the text sizes moved from Buttons
and sizes to Text, the corners' roundness to Lines and borders. Reading Comfort on the website is that same spacing. Theme >
Themes has six whole looks (HumanityOS, High contrast, Light, Midnight, Neon, Paper), keeps a person's own under a name, and
gives one to someone else as a file or by copying; the same file works in the app and on the website. The website's color
schemes Midnight and OLED are gone (Midnight is a theme, and the dark one is black already), and its page now has every
color and size the app's has. Theme > Buttons and sizes starts with how a button looks when it is pointed at (a shade, an
outline, a glow), held down (darker, which it was not before) or off, and how filled a plain button is; an icon can grow or take a color
when it is pointed at or chosen (Theme > Icons). Theme > Panels and backgrounds puts a pattern, a picture of the galaxy or a
picture of your own behind every page (the website's Space Background switch is its first two tiles now). Theme > In the game
changes the crosshair, the bars and the cards of the 3D game. Theme > Maps and charts has three sets of colors for color-blind
eyes and shows a sample as such eyes see it; the website's Colorblind Mode in Settings > Accessibility is gone, a button there
leads to them (BUG-722). Updated
in the commit: `infinite-of-x.md`, `web-shell.md`, `orchestrator.md`, `theme-page.md`, `typography.md`, `web-native-parity.md`,
`settings-page.md`, `ui-system.md`, `navigation.md`, `PAGES.md`, `FEATURES.md`, `top-menu.md`, `translations.md`,
`themes.md`, `BUGS.md`. Left:

- any guide that sends a person to Settings for colours, animations or widget sizes (search for "Appearance").

### 2026-12-23, the corners in three shades, and one drawing of each icon

What a person sees: each corner is in three shades of its own colour, the corner itself the brightest, the piece
beside it (the clock, the door, the chat button) darker, its name darker again and its column of icons a step
darker than the name (13.30), no longer black. Theme >
Menu and corners has a colour for each (thirteen rows), and whatever is picked the order holds and the
icons stay readable. The app's icons are the website's drawings, each a file in `data/gui/icons/` that anyone can open
and change. For modders: `realm_chat`, `realm_clock` and `realm_door` left `data/gui/theme.ron` for
`realm_<corner>_bright` and `realm_<corner>_deep`. Updated in the commit: `navigation-redesign.md` (13.26, 13.30),
`ui-system.md`, `theme-page.md`, `top-menu.md`, `FEATURES.md`. Left:

- `docs/user/creating/themes.md`: a line on the corners' three shades, and one on the icon files, which can be changed
  the same way;
- any guide that calls the clock's strip pink, the door's yellow-green or the chat button's light blue: they are their
  corners' red, green and blue now.

### 2026-12-23, the website keeps the text size you choose, and follows a device set to reduce motion

What a person sees: the Font Size chosen in the website's Settings now holds on every page. On a computer or phone set to show
less movement the website stands still from the first visit, until Reduce Motion is turned off in Settings > Accessibility. A
browser set to larger text keeps its own size while nobody chose one. Updated in the commit: BUGS.md, FEATURES.md. To check:
nothing else says how either behaves.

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
longer fit. The Mothership session has this doc open: ask it first. The section each citation should name instead, by the
plan's own lines on 2026-12-26:

- 142: section 10.1. 1655: 6.2. 1701: 5.5 (General Services is in the town centre now). 1825: 5.2. 1828: 5.4. 1831: 5.6.
  4311: 8.
- Hangar Bay 1 still stands in the bow at 77, 1573, 1653, 1809, 1870 and 4502. The setting says that district is gone; the
  newer plan is home-grid.md 11.8 and the master plan's own 3.22.16.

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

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

### 2026-12-22, "The website's front door is dressed as the app's title screen"

What a person sees on united-humanity.us: the name HumanityOS in orange, smaller, with "End poverty. Unite
humanity." under it; the same search, Start here button, eight doors and update cards, in the app's sizes.
front-door.md and web-native-parity.md are updated.

Check: a guide with a picture or a description of the old front page ("the big white HumanityOS").

### 2026-12-22, "The website's Onboarding page is folded into Tasks"

What a person sees on united-humanity.us: no Onboarding page and no Onboarding link. Tasks shows the same six
guides (First Steps, Water Independence and the rest) as suggested cards, with no account too. The front door's
Start here and Mission's Get oriented open Tasks. Go to Quests is gone from Settings, Keybindings.
FEATURES.md, PAGES.md, navigation.md, front-door.md, ui-system.md, how-to.md and every-page.md are updated.

Check: guides that send someone to "/onboarding" or "the Onboarding page": grep both in `docs/user/`,
`docs/contributor/`, `docs/admin/`, `data/how_to/`, `data/library/` and `docs/website/`.

### 2026-12-22, "The website's Download page starts with your own device" (web-native-parity.md rung 4)

What a person sees on united-humanity.us/download: a card for the device they are on, with one button and the
steps from the downloaded file to the running program, then a card for every computer and phone, then five
questions that fold open. On a Mac the first start goes through System Settings, Privacy & Security, Open
Anyway (right-click and Open stopped working with macOS 15). The page's module list, its ideas and its
highlights are gone. getting-started.md, platforms.md, PAGES.md, release.md and SOP.md are updated.

Check: guides that walk someone through the old page or name its size: grep "download page", "380 MB" and
"What's inside" in `docs/user/`, `docs/admin/`, `docs/contributor/`, `README.md` and `data/help/`.

### 2026-12-22, "Donate, Organisations, Recovery and the small pages look like the app's" (web-native-parity.md rung 4)

What a person sees on united-humanity.us: those pages, Privacy, and the add, join, hi and not-found pages in
the app's look. On Recovery, Take all pieces back asks on the page (Take them all back / Keep them) instead of
in a browser box, and Look again is a button. The Humanity Accord has no page of its own any more: `/accord`
opens the Library at it. PAGES.md, web-native-parity.md and BUGS.md are updated.

Check: words that call the Accord page a page: grep "/accord" and "accord.html" in `docs/user/`,
`docs/contributor/`, `docs/admin/`, `docs/ai/onboarding.md`, `data/help/` and `docs/FEATURES.md`; and guides to
recovery through trusted people or organisations on the website: grep "/recovery" and "/orgs".

### 2026-12-22, "Six more of the website's pages look like the app's" (web-native-parity.md rung 4)

What a person sees on united-humanity.us: Humanity, Mission, Roadmap, Devlog, Rules and Laws in the app's
look. A Roadmap theme folds when its title is pressed (the arrow at its right is gone); on Laws a rule opens
in place. The words are the same, but Laws is headed "Laws and rights" as in the app. web-native-parity.md
and phone-tester-path.md are updated.

Check: guides that describe the Roadmap's or the Laws page's controls: grep "/roadmap", "/laws" in
`docs/user/`, `data/how_to/` and `data/help/`.

### 2026-12-22, "The website's Market looks like the app's" (web-native-parity.md rung 4)

What a person sees on united-humanity.us/market: the categories down the left as in the app, the Directory
and the Classifieds as two tabs, and what they open shown in the page with a Back button instead of a box
over it. My Listings is a tick box over the Classifieds; the Stores tab, always empty, is gone. Not signed
in, the page says to open Chat first. The website's Home plans is called that in the tab too (it said Home).
PAGES.md and web-native-parity.md are updated.

Check: guides that send someone to the website's Market tabs, or to a page called "Home" on the website:
grep "My Listings", "/market" and "/home" in `docs/user/`, `docs/admin/`, `data/how_to/` and `data/help/`.

### 2026-12-22, "The website's Server settings looks like the app's" (web-native-parity.md rung 4)

What a person sees on united-humanity.us/server-settings: the panels in the desktop app's order, in its
words, and Remove, Pause and Stop keeping asking on the button itself. PAGES.md and server-settings-page.md
are updated.

Check: `docs/admin/` guides that name a panel or a button of this page ("Add by key" is Pair now, "Copy the
key from that server's Host Node page" is Server settings, Federation).

### 2026-12-21, "The website's Ops and Widget Playground look like the app's" (web-native-parity.md rung 4)

What a person sees on united-humanity.us/ops: this server and this browser with Copy, the admin map, the
developers' commands. The sample buttons and the colour reference are gone from it; the button samples are
on /widgets. The two help topics are updated.

Check: guides that send people to Ops for a version or a connection check: grep "/ops" in `docs/`.

### 2026-12-21, "The website's Bugs looks like the app's" (web-native-parity.md rung 4)

What a person sees on united-humanity.us/bugs: the app's page. One description box in place of four (what
you did, what you expected and what happened go in it); a Vote button on each report; Refresh. A report
holding your recovery phrase is not sent.

Check: guides that walk through reporting a problem on the website: grep "Bugs page" in `docs/user/`.

### 2026-12-21, "The website's Dev looks like the app's" (web-native-parity.md rung 4)

What a person sees on united-humanity.us/dev: tabs for Icons, Files (the files this website serves, which
never loaded before), Shared pieces, Colours and Claude, each with its own address. Upload and Delete are
gone (Files adds a file). The page is called Dev, no longer "Dev Workbench".

Check: grep "Workbench" and "asset browser" in `docs/user/`, `docs/admin/`, `docs/contributor/` and
`data/help/`.

### 2026-12-21, "The website's Watch looks like the app's" (web-native-parity.md rung 4)

What a person sees on united-humanity.us/watch: the list of live streams first, with a Watch button on
each, and Watch by name under it; the video box is there only while watching, with Stop watching.

Check: `docs/design/streaming.md` and `docs/design/studio-watch.md` where they describe the website's
page as cards or with a box always shown; guides that name it: grep "/watch" in `docs/user/`.

### 2026-12-21, "The website's Governance looks like the app's" (web-native-parity.md rung 4)

What a person sees on united-humanity.us/governance: proposals are rows that open, each saying how
long it has left, how many voted and whether it is passing; Refresh is new; a browser with no key is
told so where the vote buttons go. The website has a new shared piece, `details.hos-fold` (the app's
row that opens), listed in `docs/design/ui-system.md` and on /widgets.

Check: guides that say a proposal on the website shows its closing date, or that name the filter
pills: grep "governance" and "proposal" in `docs/user/` and `data/help/`.

### 2026-12-21, "The website's People looks like the app's" (web-native-parity.md rung 4)

What a person sees on united-humanity.us/people: the same five parts in the app's look; a server that
does not answer says so in a yellow notice. Nothing moved or changed its name. The website has a new
shared piece, `.hos-alert` (the app's notice), listed in `docs/design/ui-system.md` and on /widgets.

Check: nothing known to be out of date.

### 2026-12-21, "The website's Library looks like the app's" (web-native-parity.md rung 4)

What a person sees on united-humanity.us/library: the page fills the window; on a phone two buttons,
Shelves and Reading, show the tree or the document, never both; a document has a Define words button
that underlines the words the dictionary explains; the Dictionary has its subjects as buttons.

Check: guides that tell someone where to find a document on the website from a phone ("scroll past
the list"), or how to look a word up: grep "Library" and "dictionary" in `docs/user/` and `data/help/`.

### 2026-12-21, "The website's Maps looks like the app's" (web-native-parity.md rung 4)

What a person sees on united-humanity.us/maps: it opens on the solar system instead of a drawn
galaxy, with a list of the planets, moons and asteroids down the left and the chosen one's facts at
the right. Planet, Solar System, Galaxy and Your ship are buttons beside the page's name; the slider,
the address line and the Sim / Real switch are gone. Scrolling still goes from the galaxy to a street.

Check: guides that tell someone to use the slider, "Real", or a click on a planet to visit it on the
website (a click now shows its facts; its name in the list, or Focus, goes there): grep "/maps",
"slider" and "Surface Map" in `docs/user/` and `data/help/`.

### 2026-12-21, "The website's Files looks like the app's" (web-native-parity.md rung 4)

What a person sees on united-humanity.us/files: the app's Files. Add to Files, Suggest a category,
Refresh (new) and Panes or Gallery sit beside the page's name. The places (Yours on, Your shared
files, Shared on, Shared files) are always down the left, in the Gallery too, where they were a row
across the top. On an item's page Edit, Copy link, Remove item and Report are under its name and
counts, above the description. The three panes start level (a bug, fixed). Nothing shared changes.

Check: any guide or help text that says where those buttons are on the website's Files page (grep
"Gallery", "Copy link" and "Add to Files" in `docs/user/`, `docs/admin/` and `data/help/`).

### 2026-12-21, "The website's Profile looks like the app's" (web-native-parity.md rung 4)

What a person sees on united-humanity.us/profile: the app's Profile. A list down the left in three
coloured groups (PRIVATE, PERSONAL, PUBLIC), then the part it opens across the rest of the window,
its boxes in rows. Pronouns, Location and Website each have a "Friends only" box beside them where a
button said "Public" or "Friends". Network Profile is one card. Streaming lists the links marked "I
stream here". Nothing a person had saved changes.

Check: any guide or help text that tells a person to press the Public or Friends button, or the
lock, on the website's Profile page (grep "Network Profile" and "friends only" in `docs/user/` and
`data/help/`).

### 2026-12-21, "The corners' pages fold together, 45 buttons to 27, with a strip to go between them" (navigation-redesign.md 13.23)

What a person sees, in the desktop app with the four corners and on the website (a phone's too): fewer
buttons in the corners, each its picture alone, and a row across the top of a page that shares its
button with others. Planner holds Tasks, Calendar and Notes; Library holds How-to; Apps holds
Calculator, Music and Websites; Profile holds Wallet; Dev holds the developer pages; Servers holds the
servers you run and Server settings; Humanity holds Mission; Roadmap holds Devlog; Rules holds Laws;
Watch holds Studio. **How buttons show** can bring the names back. The two rows and the one-row bar
still list every page. Updated in the commit: navigation-redesign.md 13.22 and 13.23, navigation.md,
page-audit-2026-11-24.md, tasks.md, FEATURES.md, the modder guide top-menu.md (and its Library copy).
Out of date, wherever a guide says how to reach one of the folded pages through the corners or a
phone's Menu: `docs/user/getting-started.md`, `docs/user/every-page.md`, `data/help/topics.json` and
`data/how_to/` (say "Planner, then Notes", "Profile, then Wallet" and so on).

### 2026-12-21, "Every corner's pages are buttons in its spot, and a corner opens its own page" (navigation-redesign.md 13.22)

What a person sees, in the desktop app with the four corners and on the website on a computer:
pressing Life opens your Profile, System opens Settings, Play opens Avatar and Society opens
Humanity; none opens a list any more. Every page of a part is a button beside its corner's word, in
one or two rows, with its picture and name (pictures alone on a smaller window). System's last
button, **More**, opens the list that ends with Help and How buttons show; on a small window any
corner whose pages do not all fit ends in More too. The title screen's four headings open the same
four pages. Phones are unchanged. Updated in the commit: navigation-redesign.md 13.18, 13.20 and
13.22, navigation.md, top-menu-and-game-pages.md, FEATURES.md, the modder guide top-menu.md (and its
Library copy). Out of date:
- `docs/user/getting-started.md`: "press System's corner, top right, and it is at the end of the
  list that opens" (now System's **More**); "Play's corner, like Life's, opens a list of everything
  in Play" and the sentence after it; "System's corner also holds Help".
- `docs/user/every-page.md`: "each corner opens its own pages, and Help and How buttons show are at
  the end of System's corner" (now under System's **More**), and its Help line near the end.
- `data/help/topics.json`: the same two sentences in the topic on the menu.

### 2026-12-21, "A channel the desktop could not read says so, and loads by itself after the server's wait" (BUG-613)

What a person sees: when the desktop app cannot read a channel's messages, the top of the channel
says so, with the server's own words and Try again; when the server asked this address to wait, it
says for how many seconds and then loads by itself. Until now the channel stood empty.
docs/design/chat-access.md was updated in the commit. To update: data/help/topics.json, if a topic
about channels should say what the message means.

### 2026-12-21, "The desktop refreshes an open private group with two reads and waits when the server asks" (BUG-612)

What a person sees: when a private group cannot be read, the desktop app keeps what it showed, and
a group that could not be read when it was opened says "This group's messages could not be read
just now. Trying again…". docs/design/p2p-groups.md was updated in the commit. To update:
docs/design/desktop-network-client.md, if it should name `src/net/read_wait.rs` (the server's
`Retry-After` on group reads) beside the other waits.

### 2026-12-22, stale lines the story and quest docs' split turned up

Not a code landing. Check each against the code or the setting, then correct it:
- docs/user/story/coming_back_as_yourself.md, lines 60 to 62: main bedroom pod, cabin block, Medical Bay (the hand-made ship's places).
- docs/FEATURES.md, 6796 to 6825 (First Street, Cabin Block A) and 6908 (the opening's old steps).
- docs/BUGS.md, BUG-216: says the game has no pressure canner; it has had one since 2026-11-21 (add a dated note, leave the entry).
- docs/game/turret-defense-minigame.md, line 33: "raiders" (attackers are never human, alien-invasions.md).
- docs/design/gravity-and-movement.md, 324 and 401: "no FTL" (the jump was agreed 2026-11-03).
- docs/design/respawn-and-revival.md, 3.6 and Appendix C item 7: cite the setting's 4.2, now in its record.
- docs/design/mothership-master-plan.md: cites the setting by old line numbers (1045, 1091, 1215, 1218, 1221, 3657) and still puts Hangar Bay 1 in the bow (76 to 79, 963, 1043 to 1046, 1199, 1260, 3848). The Mothership session has this doc open: ask it first.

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

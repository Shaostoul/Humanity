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

### 2026-12-21, "Opened, a Commons room waits for the server you are on" (BUG-603, GitHub #84)

What a person sees: opening a room under Commons in the desktop app says "Loading this room's
newest messages from your server…" until the server it is on answers, instead of showing another
server's old lines for a second and then jumping. docs/design/federation-ux.md and docs/FEATURES.md
were updated in the commit. To update: data/help/topics.json's "Shared rooms (the Commons)" line
could say that a room just opened says it is loading until the server you are on answers.

### 2026-12-21, "The #feedback room takes long feedback from anyone: a channel's own longest line" (BUG-602, GitHub #85)

What a person sees: a first-time visitor can post up to 10,000 characters in #feedback (before,
280 there as everywhere for a new name). Server Settings > Channels has a "Longest line" column in
both apps (0 shows "By role", each person's role limit); an admin can give any channel its own
limit, up to 10,000, and the registry action `channels.length` does the same. The message box
counts against the room's own limit there, and an edit is held to the same limit as a new line
(before, up to 2,000 for anyone but an admin). docs/design/chat-channels.md (section 3 and the section
4 table), docs/design/chat-access.md and docs/FEATURES.md were updated in the commit. Docs that may
say otherwise: an admin guide or help topic that lists Server Settings > Channels' columns, or says
a person's role sets their message length everywhere (none found in docs/user/, docs/admin/ or
data/help/ on 2026-12-21).

### 2026-12-21, "Simplified Chinese: a translation that knows its English" (words-i18n.md section 9)

What a person sees: choosing 简体中文 shows most of the app and the website in Chinese; a line AI
translated the language, no native speaker has checked it all, with a button to the Bugs page for a
correction, sits beside the choice in the first run and in Settings; a line whose English has
changed shows the new English until it is translated again. For whoever writes English words:
nothing to do. A changed or deleted line never fails a check over the Chinese;
`node scripts/i18n-translate.js status` says how many are outdated. Updated in the commit:
words-i18n.md, FEATURES.md, SELF-HOSTING.md (the `/data/` compression), the modder guide
translations.md and their Library copies. The longer texts (the dictionary, the help beside each page,
the how-tos) are Chinese too, as files under `data/i18n/zh/` (words-i18n.md section 10; how-to.md's
Languages line), and so are twelve Library documents and the words of the report window, the message
and file warnings and the protected setup, and the chat's command list. The website's chat, Files,
Settings, Server settings, Watch and Websites pages and the desktop's tool pages no longer hold words
in their code. A Library document AI translated says so under its title. Task labels and note tags now split on the Chinese commas
as well. Out of date by this change: none found (no other guide names the languages).

Two of the app's own sentences were false about someone's safety and now say what is true, words only,
each logged in BUGS.md with the fix wanted: the website's "Protect Key" (a readable copy of the key
stays in the browser) and the Studio's Go Live (it always sends the whole window to the HumanityOS
server; the help topics had called it a rehearsal that sends nothing).

English the translators read closely and think is wrong; each to be checked against the code, then
put right (its Chinese then shows as outdated until it is translated again):
- `docs/user/what_is_protected.md`, "What is kept private": the code has since 9 December removed
  the dates of MP4 and MOV films and the hidden details of WebM, MKV, TIFF and DNG files as well,
  and the website asks before it sends a HEIC or AVIF picture.
- `docs/outreach/who_can_read_your_messages.md`: "When the law asks" says group chats are never older
  than 30 days, but they never expire (what_is_protected.md is right), and blocked addresses stay about five weeks, not three days;
  "Quiet notices": the
  locked-screen line has been on by default since 1 December.
- `docs/OVERVIEW.md`: "Your identity and privacy": notes do leave the device, sealed, through
  settings sync, and mail is deleted read or not; "How it is built": not every word is in
  `en.json` yet.
- `docs/user/getting-started.md`, "Who is it for?": `../ai/` is no Library link.
- `docs/legal/content-policy.md`, the operators' section: the button is "Delete post".
- The how-tos (their review hash means each change needs its second reader again):
  `change_furnace_filter`'s two "Stop and call" lines say only "call 911"; `test_jar_seals` gives
  "each 1,000 feet higher" and `boil_water_safe` 6,500 feet and 1 quart with no metric beside them.
- "Messages are end-to-end encrypted" (the protected setup's and the warnings' screens,
  `data/gui/safety_presets.json`, `docs/design/blocking-and-safe-mode.md`) is too broad: direct and
  group messages are, channels are not.
- `docs/design/privacy-notice.md` and `docs/design/unlock-and-recovery-phrase-ui.md` (section 6): a
  passphrase does not take the plain copy of the website's key away; see the "Protect Key" entry in
  BUGS.md.
- The website's chat, small: `chat.help.group_*` describe commands that now only point at the Groups
  tab; `chat.controls.people_detail` names sections the list does not have;
  `chat.controls.account_detail` is a developer's note; the first-run guide's `profile_body` and
  `reopen` place your name and Help in the sidebar.
- `federation.alone_any_time`: a new peer server starts at trust 0, so nothing federates until it is
  raised to 2. `server_settings.all_actions.runs_at_web` sends a person to a panel "on this page" for
  `system.data_files`, whose panel is on the Files page. `planet_tuner.no_planet_line`: Travel is on
  the Cheats page. `studio.remove_source_hint`: the source goes from every scene, not Preview only.
- `docs/design/apps-page.md` line 116 (`WINGET_MISSING`) and `docs/design/dev-pages.md` line 119 with
  the `data/gui/dev_tests.json` comment: `label` now matches a row's English name.
- Big files between two people: `chat.big_file.over_limit_line` ("straight to ... instead of through
  the server") and `chat.transfer_rows.comes_straight` are not true by default: the file passes through
  the server's call relay, which keeps nothing (`chat.big_file.direct_setting_off` says it right). The
  same sentence is in `src/net/file_offer.rs`, `src/engine/file_transfer.rs` and the spec their tests quote.
- The Ops page lists `just build`, `dev-desktop` and `build-desktop`, which do not exist, and Tauri.
- The technical front page: one crate and no workspace, an Ed25519 wallet label, a guardian setup.
- The download page: 380 MB in one place and 600 in another; opening the app on a Mac by right-click
  and Open, which macOS no longer offers for an unsigned app (check on the current macOS first).
- Some lines say "Settings > Security"; the desktop's Settings has no such section.
- The Accord's closing line ends in a stray ", Michael Boisson" (check how the Accord is versioned
  and hashed before touching it).

### 2026-12-21, "The homesteads' gardens differ plot to plot, and dissolve between their levels" (home-grid.md 13.6 rungs 1 and 3)

What a person sees: the twelve homesteads no longer share one garden. Each is dealt a kitchen
garden, a market garden (long beds of one crop each) or an orchard (rows of fruit trees with grass
between), half, a quarter and a quarter, the same on every computer; and walking away from a
garden it thins smoothly instead of popping at 30 m or vanishing at 72 m. Which garden a plot gets
is data/homes/variety/homestead.ron (Notepad: a weight a plan). Updated in the commit: home-grid.md
13.1, 13.5, 13.6 and rung 9, FEATURES.md, the modder guide ship-and-home.md (and its Library
copy). Out of date: none found (a search of docs/user and docs/design for the garden plans
and the kitchen garden found no other page that names one fixed layout).

### 2026-12-21, "A member's signed read of a conversation has its own allowance at the relay, not the writes'" (BUG-593)

What a person sees: one device in a home reading a lot (the desktop app with a private group open)
no longer gets the other devices behind the same address refused when they open a room or post.
The relay counts signed reads of a room or group apart from writes, 120 at once and then 10 a second
per address. docs/design/relay-request-checks.md (section 2.7's table), docs/dev/adding-a-relay-route.md
and docs/admin/SELF-HOSTING.md were updated in the commit. Nothing else is out of date.

### 2026-12-21, "The website's Tasks looks like the app's" (web-native-parity.md rung 4)

The website's Tasks page is drawn as the desktop's: "Tasks" big at the top with "Hide
suggestions" and "+ New Task" at its right, the kinds as tabs, and on My tasks "Project:" (the
names in data/tasks/default_projects.json), "Search:" and "Priority:" above the columns. "+ New
Task" shows the form as a card above the columns instead of a pop-up. A task's card has its
priority as a small coloured badge beside the title and a "View" button (clicking the card itself
no longer opens it, and it shows no age). View opens "Task Detail" as a panel at the right of the
board instead of a drawer over the page; there "Edit" turns Status and Priority into lists with
"Save" and "Cancel" (a task no longer changes the moment a list moves), and "Delete" removes one
of mine. docs/design/tasks.md section 7, FEATURES.md and the parity doc were updated in the
commit. Out of date, found on the way: docs/user/skills/organising_shared_work.md (its paragraph
"Outside the game, HumanityOS's Tasks page") still says a task added in the desktop app is not
saved and a server's list replaces it, true only before BUG-217 was fixed on 2026-11-02: My tasks
are kept on the device and travel sealed between a person's devices (docs/design/tasks.md).

### 2026-12-21, "The website's Notes looks like the app's" (web-native-parity.md rung 4)

The website's Notes page is drawn as the desktop's: "Notes" big at the top of the list, "+ New Note"
(was "+ New"), "Search:" before the search box, each note a card saying when it changed ("Just
now", "5m ago") and its first line, the count under the list; above the note its title box with
"Saved" or "Unsaved changes" at the right, B and I, the word count and "Modified:", and "Delete
Note" under it, which now asks "Delete this note?" with Yes, Delete and Cancel instead of a
press-and-hold box. The save words and counts left the strip at the bottom. The Log tab looks the
same, in green. Docs that may say otherwise: a guide or how-to that describes the website's Notes
buttons (`docs/user/`, `data/help/topics.json`'s "notes" already says "New Note").

### 2026-12-20, "Play's Market: trading game items between players" (top-menu-and-game-pages.md section 10)

What a person sees: a new page under Play, Market (desktop and website, `/game-market`), holding how a
trade works, your trades of game items with other players (Trade with someone, the trade box, the
history) and the sell orders, now in the desktop app too. Life's Market keeps only the real listings
(the Directory and the Classifieds), with a line pointing to Play's Market; a listing has no Make an
offer any more, and the website's Market has no Sell orders tab. The design docs
(top-menu-and-game-pages.md, two-realities.md), PAGES.md, FEATURES.md and the help topics (Market,
the new Play's Market) were updated in the commit. Out of date:

- Player guides and Library sources that send people to the Market to trade game items or to find
  sell orders (`docs/user/`, how-tos): both are on Play's Market now; the Market under Life is real
  listings only.
- Guides that describe Make an offer on a listing: it is gone; a trade starts with Trade with someone.
- A how-to for trading with another player can follow section 10's "What two people need" list.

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

### 2026-12-20, "The website's chat says when a room could not be read, and a quick switch shows only the room opened" (BUG-590)

What a person sees: in the website's chat, a room whose messages the server refused shows why at
the top of the room instead of an empty room. When too many requests came from the person's
address at once, it says so and loads the room by itself after the server's wait; any other failure
says the messages could not be read, with Try again. Switching rooms quickly shows the room opened
last and only its messages and pins. Posts copied from a linked server show under that server's
name in a room's history, as they do when they arrive live. The design doc
(docs/design/chat-access.md section 7) was updated in the commit. Out of date:

- docs/FEATURES.md's chat history line ("Reading a room back...") says nothing of the newest read's
  failure being said, or of the read again after a "too many requests" refusal.
- No user guide covers the chat's refusal words; a chat guide could say what "Too many requests
  came from your address" means (several devices behind one home address share one allowance).
### 2026-12-20, "Colony: the place your home stands in" (top-menu-and-game-pages.md section 10)

What a person sees: a new page under Play, Colony (desktop and website), between Your home and the
Market in the operator's order. It says which colony your home is in and its address, shows the
colony's power plant and your home's meter on it (drawn now, given back now, the totals), has a
button to the Map, and holds spaces for the captain, the crew and the hangars. Your home's power
widget no longer shows the "Ship's reactor: Connected" and the drawn and given-back totals rows:
they are Colony's. The design docs (top-menu-and-game-pages.md, two-realities.md, in-app-ops.md),
PAGES.md, FEATURES.md and the help topics (Colony, Your home) were updated in the commit. Out of
date:

- Player guides and Library sources that send people to Your home for the ship's reactor or the
  meter's totals (`docs/user/`, how-tos): they are on Colony, in The colony's power.
- Guides that list Play's pages: Colony comes after Your home.

### 2026-12-20, "Zooming the website's map in never blanks it; the error note says what failed" (BUG-589, GitHub #52)

What a person sees: on the website's Maps page, scrolling in from the galaxy to the street no
longer blanks the map and shows "Something went wrong" partway (it did on about a third of window
heights, near "6 AU/px" and elsewhere in the solar system). On any page, the "Something went wrong.
Try refreshing." note now also names what failed, the error and the file and line, when Show
Expert Details is on in Settings or the page runs on a developer's own computer. The design doc
(docs/design/web-shell.md section 2.2) was updated in the commit. Out of date:

- Settings' Show Expert Details is described as "Technical info for developers and power users"
  and no guide says what it shows. A guide covering Settings could say it also makes the error
  note name what went wrong, which helps when reporting a bug.
- docs/FEATURES.md has no line for the error note naming what failed.

### 2026-12-20, "A locked note shows a lock in the website's note list" (BUG-588, GitHub #55)

What a person sees: on the website's Notes page, a note locked with a passphrase shows a drawn
lock and "Locked with a passphrase" as its line in the list, where it showed a block of SVG markup
as text. Nothing else about notes changed. Out of date:

- None found: the Notes help topic (data/help/topics.json) says a note can be locked with a
  passphrase on the website and does not describe the list.
- The desktop app's Notes page has no per-note passphrase lock (only the website has one), a
  difference no guide mentions. Say so wherever a guide tells people to lock a note, until the
  app has it.

### 2026-12-20, "The Library opens on HumanityOS on One Page" (markdown-reader.md section 2.3)

What a person sees: with nothing named in the address, both apps open the Library on "HumanityOS on
One Page" (`/library#overview`), not the catalog's first document (Silverdale, Washington). Which
document is named in `data/library/catalog.json` (`default`). "What there is to learn" lives at
`/library#what-there-is-to-learn` now, and `/library#curriculum` opens the Accord's "Curriculum:
How Humans Learn". (For a few hours on 2026-12-20, 53997e518 had the Library open on What there is
to learn instead, renamed "Overview" at `/library#overview`; this corrects that.) The design doc,
FEATURES.md, how-to.md and the Teaching What You Know guide were updated in the commit. Out of date:

- Any help topic, guide or post that says the Library opens on a document other than HumanityOS
  on One Page, or links `/library#curriculum` meaning the syllabus view. None found in
  data/help/topics.json.

### 2026-12-20, "Pages load their words first; a click closes a hint" (BUG-586, BUG-587; GitHub issues 56 and 57)

- **What changed**: the website's chat no longer shows word keys (`notifications.channel`,
  `storage_card.title` and the like) while it connects, and its "keep this site's data" card reads
  in words. The Add, Dev, Maps, Files and Settings pages load their words before they draw too, and
  the Back and Forward hints say "Nothing to go back to yet." instead of a key while a page loads.
  A hint now closes when you click or tap, and a click or tap no longer opens one: on
  `/chat/read`, clicking a channel tab used to leave "Shows this channel's posts." over the posts.
  The keyboard still gets hints (Tab to a control and its hint shows).
- **Docs it leaves out of date**: `docs/user/every-page.md` says "Rest the pointer on any button
  or box and a short hint says what it does": on the website, reaching it with the Tab key shows the
  hint too, and a click or tap closes it. `docs/contributor/words-and-docs.md` could say that a
  web page which builds with `i18n.t()` loads `/shared/i18n-en.js` then `/shared/i18n.js` at
  the top of `<body>` (`scripts/tests/i18n-before-page-web.test.js` refuses a page that does not).
  The design docs (web-shell.md, words-i18n.md, ui-system.md "Hints") were updated in the change.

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

### 2026-12-20, "The contact request goes by itself" (blocking-and-safe-mode.md 10c, "Changed 2026-12-20")

What a person sees: when someone's "Who can reach me" refuses their Follow or a message they
wrote, a contact request goes to that person by itself, once, carrying only their name; the notice
in the conversation has no Send request button any more and says the request went, and that the
refused message stays in their conversation marked Not sent, to send again once they accept.
Nothing is sent to someone not taking requests. Both apps. Updated in the commit: 10c, 10l and 10m
of blocking-and-safe-mode.md, FEATURES.md's Safety entry, and the how-to "Send a direct message"
(`data/how_to/humanityos/send_a_direct_message.json`, its fix and source). Out of date: none found
(grepped docs/user, docs/admin, data/help, docs/OVERVIEW.md and the glossary for "Send request",
"contact request", "only accepts messages" and "Who can reach me"); a cloud thread may delete this
entry once it agrees.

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
### 2026-12-20, "Skills on Avatar" (top-menu-and-game-pages.md section 10)

What a person sees: the game's skill sheet (every skill by family, its stage in words, what it lets
you do, the next stage) and the abilities with their Cast buttons moved from the Profile page's Skills
part to a Skills section on the Avatar page, under You. The app's Profile has no Skills part now. The
website's Avatar example shows the same section, every skill Untrained. The website's Profile Skills
tab (the real-life record) is unchanged. The design docs (skills.md, top-menu-and-game-pages.md,
two-realities.md), PAGES.md, FEATURES.md, the Profile and Avatar help topics and the modder guide
`docs/user/creating/skills.md` were updated in the commit. Out of date:

- Player guides that send people to Profile > Skills for their skill levels or abilities in the game
  (`docs/user/`, `data/library/` sources, how-tos): they are on Avatar, under You, in Skills.

### 2026-12-20, "Your home keeps your things" (top-menu-and-game-pages.md section 10, the second of Play's four pages)

What a person sees: the home's storage, garden, mining and vehicles moved from the Avatar page to
the Your home page, under a new heading, Your things. Avatar is now you: your character, what you
wear and carry, quests, the fleet and crafting, in three columns. Opening a stored chest or an
asteroid on the Maps page opens Your home there. The website has a new page, `/your-home`, an
example of the desktop page like `/avatar`. The design doc, PAGES.md, FEATURES.md, two-realities.md,
the Avatar and Your home help topics and the generated every-page list were updated in the commit.
Out of date:

- Player guides that send people to the Avatar (or Play, or Inventory) page for the home's storage,
  the garden, mining or vehicles (`docs/user/`, `data/library/` sources, how-tos): they are on Your
  home now, under Your things.
- `docs/user/getting-started.md` (line 125: "Your characters, the worlds, quests, inventory and
  crafting") and `docs/user/ONBOARDING.md` (lines 30 to 31) list Play's contents; Play is now
  Avatar, Your home, and Colony and Play's Market still to come.
### 2026-12-20, "The freshness gate runs in the rig's own process" (BUG-574)

What a person sees: nothing; this is dev tooling. Every rig judges its exe with the freshness gate
inside its own process instead of starting the gate as a second program, after a rig on CI waited
two minutes for that program to end. `node scripts/check-fresh-exe.js` and the `just` recipes
that run it print the same words as before. docs/ai/game-boots.md and docs/BUGS.md were updated in
the commit. Out of date: none found (docs/contributor/first-build-and-run.md describes the command
line, which is unchanged). Delete this entry.

### 2026-12-20, "A shared room's history holds every linked server's posts" (BUG-580)

What a person sees: a room two servers share holds both servers' posts in its history, the ones
from before they were linked included, and a bot's posts (the release notes in #announcements)
reach every linked server. public.guide's #announcements holds HumanityOS's whole update list once
both servers run this version. The design docs (docs/design/federation-ux.md, "The Commons", and
docs/design/federation-activation.md, "Filling in a shared room's history") and docs/ai/storage.md
were updated in the commit. Out of date:

- docs/admin/federation-live-check.md could add a step: after linking, the shared rooms' earlier
  posts arrive on the other server within a minute or two (the log says "copied N of <server>'s
  earlier posts in #room").
- The self-hosting guide's federation section (docs/admin/SELF-HOSTING.md) could say that linking
  copies the shared rooms' history both ways, and that a copy a moderator removes stays removed.

### 2026-12-20, "Play's corner is a button like Life's, its pages after it" (navigation-redesign.md 13.18)

What a person sees, on both apps with the four corners: Play's corner is the same button as Life's
again, its triangle, its word "Play" and its hint, and a press opens the list of everything in
Play, as Life's does. After its word, Play's pages stand as buttons in its green section in the
order the file lists them (today Avatar, then Your home, the operator's order "Avatar · Home ·
Colony · Market"; Colony and Market join as their pages land), then the door. The first button says
Avatar, not Play a second time: Play's realm gives the Play category's page Avatar's words. With the
words slanted there are no buttons, and no list opens beside a corner any more. Play's hint now ends
"Opens everything in Play.", as the other corners' do. The design doc, the modder guide (`docs/user/creating/top-menu.md`),
`docs/user/getting-started.md`, `docs/design/navigation.md` and FEATURES.md were updated in the
commit, and the Library's copies rebuilt. Out of date: none found.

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

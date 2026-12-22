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

### 2026-12-22, "On a phone the website's Tasks shows an opened task in the board's place"

What a person sees on united-humanity.us/tasks on a phone: View opens the task over the whole page, from its
top, as in the app; X or the phone's Back returns to the board where it was. It used to appear under the
board, below every column.

Check: nothing known to be out of date.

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

### 2026-12-22, "The ship's surfaces no longer ask every lamp about every pixel" (BUG-631)

What a person sees: the same picture, drawn in about half the time at home on the ship (the graphics card's work a frame, down from 27 to 36 ms to 11 to 19).
Updated in the commit: BUGS.md, frame-cost-arc.md, ship-generator.md's costs. Out of date: nothing
known.

### 2026-12-22, "The underside's ways: fire walls, roads, lanes, the round tram line, the edge wall's lifts" (ship generator, home-grid.md 12.5 to 12.9)

What a person sees: on the Maps page's ship lineup, five new parts named on the underside and at the
rings' hub ends. Nothing of them can be walked or driven yet. New for modders: `gen_rules.ron`'s
`underside_ways`. Updated in the commit: ship-generator.md, home-grid.md sections 12.7 and 14,
FEATURES.md, the modder guide ship-and-home.md and its Library copy. Out of date: nothing known.

### 2026-12-22, "The ring's far side shows its homes and gardens" (ship generator rung 3b)

What a person sees: looking up and round the ring from home, the far side is a town of homes and
gardens, where it was bare grass, and at night a town of small lights; the plots near you that are not drawn
show theirs on the ground from 60 m away. New for modders: `drums.ron`'s `far_plots` and `looks.ron`'s pattern `Homes` and row
`homes_from_above`. Updated in the commit: ship-generator.md, FEATURES.md, the modder guide
ship-and-home.md and its Library copy, renderer.md, materials-and-pipelines.md and
renderer-roadmap.md (14 of 16 sampled textures). Out of date: anything that says the ring's far side
is empty grass, and simready-props.md's count of sampled textures (13 of 16, an older reading).

### 2026-12-22, "The first ring's front wall is glass, with a promenade" (ship generator, master plan 1.21, question 40)

What a person sees: the wall at the steel ship's open front is glass, bowed out, with a paved street
along it; on the Maps page the ship lineup has a "Front wall" choice, Glass or Steel. Nobody can walk
there yet (1.3 km from the homes that are drawn). Updated in the commit: ship-generator.md,
FEATURES.md, the modder guide ship-and-home.md and its Library copy, and a dated line in
mothership-master-plan.md 1.21. Out of date: that plan's 1.19 and item 3 of 1.21 give the wall's
figures at 66 m tall (0.38 to 0.76 Mt, 33 degrees up from 100 m back); built, it is 30 m tall
(0.34 Mt, 17 degrees). A story or guide that lists places worth visiting can name the promenade.

### 2026-12-22, the ship's shared places breathe the ring's own air

"The Commons and the streets breathe the ring's air" (fleet design lane). The Commons, the streets and the
neighbours' plots had a fixed good air; they now have the ring's own temperature, humidity and oxygen, worked
out from its plants, people, animals and machines, and the same for everyone on a server. "The homestead's
open garden breathes the ring's air" (the same day): your house and greenhouses keep their own air, and your
garden, grass and coop breathe the ring's. **Colony shows it now** (the card "The ship's air", with the
mothership chosen): how the air of the ring your home is on stands, its readings, and what takes carbon
dioxide in and gives it back. Out of date:
- docs/user/skills/heating_a_home_safely.md, about lines 657, 689, 746 and 766 to 779: calls the home's air
  sealed and gives a whole home's cubic metres and its 3,100 kg of oxygen. In the homestead a stove in a
  greenhouse or outdoors burns the ring's oxygen, and only one in the house burns the house's;
- docs/user/skills/cold_storage_without_a_fridge.md, about lines 429, 440 and 577: check whether food left
  in the open garden still counts as in the home's air;
- docs/user/creating/ship-and-home.md: does not name `data/ship/air.ron`, which a modder can now edit to
  change what the ring's air does (its comments explain every number, the card's `lines` included);
- docs/STATUS.md: the ship's own air is not listed;
- any guide that lists Colony's cards (where you live, the power, find your way): the air card is new.

### 2026-12-22, "Real ore amounts, rung 7: the yard on Colony"

What a person sees now: Colony has a card, **The yard**: how far the ship's next ring has come (348 million tonnes, a
year's work), what sets its pace, and a press that gives it one tonne or ten of a home's iron, steel or nickel, which does not come back. Out of date:
- any docs/user guide that lists Colony's cards;
- docs/STATUS.md and docs/ROADMAP.md: the ore, printing and yard work (docs/design/ore-to-parts.md) has no line.

### 2026-12-22, "Real ore amounts, rung 6: the tug, the dock's printer and the ship's hauler"

What a person sees now: the Mining panel chooses which craft flies, the drone (85 kg a trip) or a **mining tug**
(about 8 t), which is printed at the dock and put into service with one press. Under it, **Your share of the
ship's hauler**: pick a kind of rock, and what was in 10 t of it comes to home storage by the freight door with
every load, away or not. Vehicles are made by the **Dock printer**, which is the ship's and is listed on the
Crafting page; the Vehicle assembler that stood in the older family home's yard is gone. What it finishes parks by the home. Out of
date:
- docs/user guides on mining, on getting a vehicle, or on what a home's machines are;
- docs/ROADMAP.md's vehicle pipeline line (the Vehicle Assembler machine), then `node scripts/roadmap-to-json.js`;
- the Chinese names of the new machine, item and recipe (`data/i18n/zh/machines/catalog.ron.json`, `items.csv.json`,
  recipes): the Chinese lane's.

### 2026-12-22, "Real ore amounts, rung 5: the bead pipe, the freight door and the district's plant"

What a person sees now: the Construction page has a new kind of line, **Beads**, from the refinery and the
recycler to the printers and the rolling mill. With Machine speed on Realistic a printer with no pipe waits
and says so. At the trading post, what a pack cannot take goes home by the freight door, and the Sell tab
lists the materials in the home's storage. Settings > Gameplay has **Leftover slag**: a home keeps 500 kg and
the district's plant takes the rest. Out of date:
- docs/user guides on wiring a home (water, power, and now beads) or on buying and selling;
- docs/user/creating/ guides that list a machine's ports or a home's lines (`data/machines/`): `beads` is new;

### 2026-12-22, "Real ore amounts, rung 4: the recycler, the rolling mill, the glass printer and the scales"

The home has a recycler, beside its printers. By itself it melts scrap back into beads; a whole thing goes in
only from the recipe book's new Recycling kind, with a Recycle button. A tool that wears out now leaves its
metal in the backpack as scrap, and the message says so. With Machine speed on Realistic the printers leave
scrap too. Hand tools (hammer, axe, rake and nine more) are forged in one piece from iron or steel, with no
plank. The website's Crafting page does not list what the recycler takes apart: that is nearly every item,
and the app lists only the ones a person has. Out of date:
- docs/user guides that name the home's machines, or say a worn-out tool is gone, or list the hammer's plank;
- docs/user/creating/: no guide names `data/printing/recycler.ron`, which a modder can edit (its comments
  explain every line);

Beside it now stand a rolling mill (rod, strip and wire: with Machine speed on Realistic a smith's recipes ask
for the form they would really use) and a glass and ceramic printer (cups, jars, plates and tiles, from glass
beads or a powder ground from the refinery's slag). The home's own wiring is aluminium. Cloth and leather are
counted by weight, woodwork leaves sawdust, brass things take brass, and a recipe's card says where the
weight it loses went. Out of date as well:
- docs/user guides that count cloth in bolts or leather in pieces, or make brass things from copper;
- docs/user/creating/: no guide names `data/feedstock/forms.ron` or `data/recipe_mass_notes.ron` (a modder who
  adds a recipe that loses over a tenth of its weight adds its line there, or `tests/recipe_mass_lint.rs` says so).

### 2026-12-22, "Real ore amounts, rung 3: the home's metal and plastic printers"

What a person sees now: two printers stand by the refinery. In Crafting, a tool, a pot or a plastic box shows
"On your machine" with a number and **Print**: it goes on the printer's list, and the printer makes it from
its own weight of beads or pellets, one after another, also while you are away. Every machine that works by
itself has such a list (on its card and on Your home). Every item's card says how it is made. A better hand-made
thing sells for more at the trading post again, because the post counts your time. The old "3D Printer" item,
which printed nothing, is gone: there is a Metal Printer and a Plastic Printer.

Docs it leaves out of date (`docs/design/ore-to-parts.md` sections 5 and 6 have the facts):

- any guide in `docs/user/` or `data/help/` that sends a person to the workbench or the forge for a plain tool
  could say the printer makes one, and that a person's hands make a better one
- any guide on selling crafts (what a better grade fetches: `data/manufacturing.ron`)

### 2026-12-22, "Real ore amounts, rung 2: the drone brings home rock, and the refinery takes it apart"

What a person sees now: an asteroid is a lump of one kind of rock (metallic, stony or carbon-rich) that
weighs millions of tonnes. You pick one and press Launch drone; there is nothing to share out any more. It
brings home 85 kg of rock, and the **refinery** (it stands where the smelter did) makes iron, nickel, water,
carbon, sulfur, slag and a trace of copper, gold and platinum of it, by itself. The asteroid's window says
what a trip makes. Settings > Gameplay has **Machine speed** (Simplified, 60 times faster, or Realistic). The
opening quest asks for rock and a kilogram of iron. Iron ore, copper ore and the rest are Earth's ores now:
the trading post sells them and the hand recipes smelt them, at real grades.

Docs it leaves out of date (`docs/design/ore-to-parts.md` section 4 has the facts):

- `docs/user/skills/stone_clay_and_earth.md` (what the drones bring; "the test asteroids' ores in src/lib.rs")
- `docs/user/skills/the_ground_under_you.md` (the mining section: ores, and one experience point an ore unit,
  which a machine working alone no longer gives)
- `docs/user/skills/making_and_controlling_fire.md` (the home's smelter runs Smelt Iron: it is the refinery,
  which burns nothing)
- any other guide in `docs/user/` or `data/help/` that sends a person to a drone for ore, graphite or coal

"What has failed in the ring's air is kept by the server, and an owner can start a drill" (the same day): a
world's owner can stop a ring's lamps, condensers, scrubbers, garden crop or hens for everyone aboard, and
mend them, from Every admin action. Out of date:
- docs/admin/: the guide that lists what an owner can do in the app does not name the ship's air drills
  (`air.list`, `air.fail`, `air.mend` in data/admin/actions.json).

"Hours in stuffy or thin air tell on a person" (the same day): a headache, tiredness, a short breath and a
light head, slowly, in the Realistic level of Settings > Gameplay > Ship life support; only a warning in
Station-supplied, the default. Out of date:
- docs/design/body-and-health.md: its list of what the body can feel lacks the four new effects
  (`air_headache`, `air_tiredness`, `short_of_breath`, `thin_air` in data/status_effects.csv);
- docs/user/: no guide says what too much carbon dioxide or too little oxygen does to a person. The sources
  are in docs/design/ship-life-support.md 12.6 and 12.12.

"The homestead keeps three hens" (the same day): they live in the coop's run. The guides and lessons that
name their place are corrected in the same change. Older than it, and still out of date since farm animals
began to eat (2026-10-12; docs/design/farm-animals.md has today's numbers):
- docs/user/skills/chickens_and_eggs.md, about lines 484 to 490: an egg every five minutes. A hen lays about
  one a day (93,600 s), and only fed and watered;
- docs/user/skills/keeping_animals.md, about lines 615 to 625 and 644 to 647: milk every 400 seconds and wool
  every 600 (a day and a year), and a killed animal coming back (it stays dead in that save);
- docs/user/skills/how_animals_work.md, about lines 455 to 457: "no animal eats".

### 2026-12-22, "Real ore amounts, rung 1: materials are counted in grams" (BUG-642)

What a person sees now: metal, plastic, rubber, glass and copper wire are weighed, not counted. The
smelter gives 5 kg of Iron Beads instead of an ingot; a gold ring takes 21 g of gold; a pickup truck
takes 2,000 kg of parts. Ingots, Rubber Sheet, Plastic Sheet and Copper Wire by the piece are gone
(Iron Beads, Steel Beads and so on, Rubber Pellets, Plastic Pellets, Copper Wire by weight, and Glass
Beads for lenses; a Glass Pane is still a pane). Amounts read "850 g", "3.5 kg", "2 t" on every page,
and the trading post prices a material by the kilogram. 21 recipes that gave something else than their
name are gone. The plan and its next rungs: `docs/design/ore-to-parts.md`.

Docs it leaves out of date (what each recipe takes: `data/recipes.csv`):

- `docs/user/skills/heating_a_home_safely.md` (heater, heat pump and wood stove recipes)
- `docs/user/skills/knowing_which_way_is_north.md` (the compass)
- `docs/user/skills/making_a_tool.md` (hammer, screwdrivers, axe, crowbar, file; the ingot's description)
- `docs/user/skills/nails_screws_and_bolts.md` (nails, screws and bolts from metal by weight)
- `docs/user/skills/pottery_and_firing.md` (porcelain and the ceramic composite give ceramic plates;
  `craft_floor_tile` is gone)
- any other guide in `docs/user/` or `data/help/` that names an ingot, a sheet or a wire as an item
- `docs/FEATURES.md` and `docs/STATUS.md` (materials by weight; every recipe weighed by a check)

### 2026-12-22, stale lines the safety, platforms and typography split turned up

Not a code landing. Check each against the code, then correct it. The comments in code files go with the
next change to that file, never alone:
- docs/accord/conformance_gaps.md, about line 100: leaves out voice messages.
- docs/reference/cryptography.md, line 34: "until that lands" about household permits, which exist
  (src/engine/household.rs); its APK row says the phone has no self-updater.
- android/README.md, 55 to 62 and 89: the same update text, and "A tap opens the app, not yet the conversation".
- docs/PRIORITIES.md, about line 500: rungs A1 and A4 "waiting on the phone".
- docs/admin/torrent-infrastructure.md, 209 to 211: "the desktop still replaces only its exe".
- docs/FEATURES.md, line 3836: the APK's size (125 MB in v0.1595.0).
- docs/reference/research/2026-12-06-pq-tls/README.md, line 287: cites platforms.md by line number.
- Comments in code: src/gui/pages/safety.rs (four kinds of contact, not three), crates/humanity-protocol/src/pq_crypto.rs
  about 262, src/relay/storage/friend_passes.rs (pass v3, and docs/ai/storage.md for the key files),
  src/updater.rs `InstallMode`, web/shared/theme.css about 14, src/gui/ui_snapshots.rs about 32,
  src/gui/pages/settings.rs about 980.

### 2026-12-22, two climate sums in the home plan to work out again

Not a code landing. data/home_outline.json, the climate loop, from the helper that redid the plan's sums; it
checked these two only roughly, with monthly temperatures from memory. Use a published climate normal for
the plan's own place, and follow any change through every line that quotes it:
- "About 900" heating degree days at base 8.9 C came out near 400, which would lower the small home's 650 kWh.
- Four people cutting the heating bill "about 12 percent" came out near 20.
- The 2 kWh a day beyond the heat pump is itemised nowhere, and the heat recovery ventilator's fan is in no
  budget.

### 2026-12-22, stale lines the story and quest docs' split turned up

Not a code landing. Check each against the code or the setting, then correct it:
- docs/FEATURES.md, "The opening: the first ten minutes": the opening's old steps (with BUG-617's fix).
- docs/BUGS.md, BUG-216: says the game has no pressure canner; it has had one since 2026-11-21 (add a dated note, leave the entry).
- docs/design/mothership-master-plan.md: cites the setting by old line numbers (1045, 1091, 1215, 1218, 1221, 3657) and still puts Hangar Bay 1 in the bow (76 to 79, 963, 1043 to 1046, 1199, 1260, 3848). The Mothership session has this doc open: ask it first.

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

Second part (2026-12-22): the game's own things are Chinese too: 1,545 items, the recipes, plants,
creatures, abilities, effects, trade goods, foods and quests, then every other list with words in it
(gear, chemistry, medicine, garden, machines, rooms, the crew, the maps, the sky, donations, laws, the
operator's map), as `data/i18n/zh/items.csv.json` and its
neighbours (words-i18n.md section 10, "The game's own things"; the modder guide translations.md says how
to do another language). A new item or recipe needs nothing for this: it shows in English until
`node scripts/i18n-translate.js batch zh --texts "things in the game"` is run and answered. Big numbers
are said in a language's own steps (`earth_market.steps`). In English too, the Crafting, Inventory,
trading post and home pages now call a thing by its own name ("Raw Clay", "Processed food") where they
showed an id ("Clay Raw", "food_processed"), through `src/gui/names.rs`. The desktop Market's units,
conditions and ways to deliver are words by key too (`market.words.*`: "sq ft" now reads "square foot",
"used good" reads "used, good"); the website's Market still shows the ids. To update: a guide with an
old name in a picture or a sentence, if any. The translators' list of English lines in the data that
look wrong (food safety, chemistry, growing, recipe products) goes to the operator in their report.

Third part (2026-12-22): the website's pages that still showed English lists in Chinese no longer do
(the Laws page's 188 summaries, in the app too; the front page's search, How-to, Library, Maps, Files, Avatar, Your home, Colony, the wallet guide). In
English too, the website's recipe book now names things as the item table does ("Raw Clay", not "Clay
Raw"). To update: none found. The wallet guide's English (`data/wallet/guide.json`) was then
corrected, with the other lines in `docs/reference/findings/2026-12-22-wallet-laws-and-sky-wording.md`:
their translations are out of date until done again.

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
- Some lines say "Settings > Security"; the desktop's Settings has no such section.
- The Accord's closing line ends in a stray ", Michael Boisson" (check how the Accord is versioned
  and hashed before touching it).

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

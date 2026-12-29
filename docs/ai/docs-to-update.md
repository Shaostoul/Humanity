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

### 2026-12-28, the sunflower: the ship as one sees it from outside (branch claude/sunflower-land)

What a person sees:
- From outside the ship has 39 big petals of clear amber film with their numbers, brown solar cells at their feet, a lotus of steel armor round
  its open bow, still rings beside the turning ones, and a hull of bare steel and aluminum. The two rings turn against each other.
- Through the glass roof the petals and the stars go round, once in 97 seconds. With Reduce motion they stand still.
- Settings > Graphics has a new row, "The ship's outside" (Simplified, Detailed, Full), with what it takes on this computer.

Docs: any guide that describes the ship from outside, that says its hull is painted, or that lists the graphics settings; `docs/STATUS.md`.
Not in it: the petals' power is not counted yet, and nothing in the game opens or folds them.

### 2026-12-25, the top right corner is four slanted bands: bell, language, size, WIP (docs/design/navigation-redesign.md 13.32)

What a person sees, in the app and on the website: before System, four narrow bands of one width, everything on them along
the slant. The bell has two numbers, above it what came from people and real life, below it what came from the game; none
for nothing, 9+ past nine. The Notices in the chat stand in the same two groups. The language's band shows its short name
(EN, 中文, ES); the list still names every language in its own words. The new band shows how large everything is ("150%"): a
press opens a small panel with four sizes, plus and minus, the same setting as Settings, Basics, Size of everything. It
stays on the screen and usable at the largest size, on a phone too. The website keeps that size in percent now, as the app
does, not in pixels.
- Done in the same change: navigation-redesign.md, notifications.md, ui-system.md, FEATURES.md, and the guides top-menu.md,
  translations.md and getting-started.md in English.
- Out of date: the Chinese and Spanish copies of those three guides; any guide, post draft or picture that shows the corner
  with three bands, the language as a symbol, or the bell with one number; any that tells a person to change the website's
  text size in pixels.

### 2026-12-25, people's names in the chat are in color (docs/design/chat-layout.md, "Each person's own color")

What a person sees: every name and round picture in the chat has a color of its own, the same in the app and on the
website. It comes from the person's account, so a new name keeps it. Two sliders set how strong and how light the colors
are: Theme, Colors, People's names and pictures. A person's role badge stands after their name on their messages in the
app too, and the small check beside one's own message is green: it means the server has it, not that somebody is verified.
- Done in the same change: chat-layout.md, chat-data-saving.md, web-native-parity.md, FEATURES.md.
- Out of date: any guide or post draft that shows the chat with white names, or that calls the check gray; the Theme page's
  guide does not name the two sliders yet. A color is a help to the eye and no proof of who somebody is: say so where a
  guide speaks of telling people apart.

### 2026-12-28, the evening: what is merged, and what waits for the Duet (branch claude/small-land)

- **Merged today:** Spanish whole (143, 148 to 180), Bengali, Indonesian, Portuguese, Hindi, Filipino and Ilocano but for their first aid
  parts (142, 144, 145, 181 to 183, 186 to 188, 194 to 196, 198 to 200, 202 to 204), the emergency numbers (193), the slang dictionary
  (185), the shorter release doc (141). GitHub shows some of them as closed: their base was another branch, all their work is in main.
- **Please first: the docs pull requests 135 to 140.** They are finished, and main has moved under them: 135 collides in 2 files, 140 in
  more than ten (`docs/PAGES.md`, `data/help/topics.json`, `docs/FEATURES.md`, `docs/user/creating/`). Join 140, the top of the stack,
  with main, keep main's words where the game changed, and say in the pull request that it holds 135 to 139 too.
- **First aid in five languages (146, 184, 189, 197, 201) is in main now** (the operator, 2026-12-28: "We should finish adding the languages
  we have written."), with its note that AI translated it and no speaker has checked it all. When a speaker writes, their corrections come
  first. Ilocano's table of emergency numbers is still the short one (23 rows of 45): the new rows need their countries' names.
- **Still English in Bengali, Filipino, Hindi, Indonesian, Ilocano and Portuguese,** and seen by everybody at once: `humanity.mission`
  ("End poverty. Unite humanity."), a few of the corner menus' names, and the yellow warning strip on phones.
- **One line of the Laws page changed** (issue 217): `rules/base-vision/summary` in `data/laws/laws.json` no longer says where on the page
  the real laws stand. Spanish still says "más abajo"; look at Chinese too.
- **The ship's spec sheet said "fusion".** `sheets.ship.reactors_hint` says nuclear and helium-cooled now; Spanish and Chinese still say fusion.
- **Live weather** has a satellite that still flies (NASA's Aqua), and its words say how old the clouds are (`live_weather_hint` and its neighbours).
- **Screens on walls** nobody uses rest, and are painted again when something on them changes (`docs/design/in-world-screens.md`).

### 2026-12-28, light, clouds and sea (branch claude/light-ready)

What a person sees:
- Clouds: Medium, High and Ultra all draw heaped clouds one can fly up to, with whole, soft shadows on land and sea. Low stays the
  flat painted deck. The hint of Settings > Graphics > Clouds has new words (`cloud_quality_hint`), so the translations need them too.
- The sea: deep water is blue, a bay is as murky as it is, weed grows in meadows with soft edges, and the Sun's glitter has streaks.
- Evening: a low Sun keeps its colour. Light shafts follow the haze near the ground and thin out with height.
- Aboard, the picture is the same and the graphics card has at least a quarter less to do for the scene (`docs/design/render-frame.md`, last section).

Docs: any guide or help text that says what each cloud level draws, or that clouds are flat up close; `docs/FEATURES.md` and
`docs/STATUS.md` where they list the clouds, the sea and the light shafts. Gone: `docs/design/cloud-far-rung.md` (gone) and its two scripts.

### 2026-12-28, gloves, boots and the whole sealed suit (branch claude/people-gloves)

What a person sees: in the wardrobe, new "Suit gloves" (hands) and "Suit boots" (feet), and above the slots a new row Whole sets whose
"Sealed suit" puts on helmet, gloves and boots with one press and takes off top and trousers. Docs: any guide to the wardrobe and to
the space suit, and the guide for people who add clothes (`docs/user/creating/`): the new kind Gloves, the tag `suit` and `data/cosmetics/sets.csv`.

### 2026-12-28, a newcomer's first minutes (branch claude/newcomer-snags)

- Coming into a shared world shows a plain picture, "Coming aboard" with the ship's name and what goes on, until the town round
  you stands lit (at most 18 seconds). Any page or guide that tells what somebody sees first in a shared world.
- The first free meal of "Around the Ship" is in the mall's food hall beside the town square, not the mess hall; every counter of
  the mall serves. Guides and help that name the mess hall as the only place for a free meal.

### 2026-12-28, the effects, the people, new clouds and friends' homes land together (branch claude/effects-land)

Most of it has entries of its own further down (street art, the cloud of stars, people as real as the ship, light on leaves). New here:

- **New clouds** (docs/design/clouds.md, atmosphere-and-sky.md): from the ground they have shaded sides and drift as one with their shadows,
  and from space they are veils, bands and swirls. Docs with pictures of the old ones: any in `docs/user/` that show Earth or its sky.
- **A home others may come into shows its real rooms while its person is away** (docs/design/who-may-come-in.md, rung 3): open to
  everybody, the server keeps a copy without names; open to some, a copy sealed to them that the server cannot read. Rooms kept private are
  left out. Docs: the player's guide to letting somebody in, `docs/user/` where it tells of privacy at home, and `docs/admin/` for what a
  server keeps (`game_home_copies`).
- **The town hall has beams, posts and a garden on its roof**, and the square planters, painted sidewalks and hanging shapes: new pictures of the
  town wherever a guide shows it.

### 2026-12-28, gardens with real leaves, borders and trees with wood of their own (branch claude/plants-land)

- Every garden plant's leaves and petals have their kind's own shape, bent and toothed, from a few numbers in `data/plants_visual.ron`
  (`leaf_shapes`, `leaves`, `flower`, `fruit`, `stem`); fruit trees have trunks and limbs of their own (`crown`, `wood`); a garden's cherry, birch
  and maple are the planet's own trees with real leaves and flowers near you (`planet_tree`, `planet_leaf`).
- Flower borders planted low in front and tall at the back, and flowers in lawns: `data/ship/lawns.ron`. The first garden to have them is
  home 1's (`data/homes/gardens/lawn_and_beds.ron`), with a brick walk; cherries or maples along a town's streets (`street_*.ron`).
- Docs: `docs/user/` where it shows or tells of a home's garden and of the town square (new pictures: home 1's borders, the apple tree);
  `docs/user/creating/` where it lists the garden files, for `data/ship/lawns.ron` and `data/homes/gardens/street_*.ron`.

### 2026-12-28, each name under its icon in the four corners' columns (branch claude/names-under-icons)

Updated in the commit: `navigation-redesign.md` (13.36), `FEATURES.md`, `docs/user/creating/top-menu.md`, `docs/user/getting-started.md`.
Out of date: any guide that says the corners' icons have no names or that "How buttons show" is a choice of the corners' own,
and pictures of the menu. The button to Organisations says Orgs (`nav.orgs`); the page is still Organisations.
For the Duet, English changed, to translate again: `nav.orgs` (a short form where the language has one, else its own word; long
ones are drawn smaller), `nav.orgs_hint` (the full word first), `nav.display_both_hint`.

### 2026-12-28, Life's corner is the sunflower ship, Play's the helmet (branch claude/corner-pictures)

Updated in the commit: `navigation-redesign.md` (13.35), `FEATURES.md`, `docs/user/creating/top-menu.md`. Out of date: any
guide that says Life's corner is a house or Play's a controller, and pictures that show them.

### 2026-12-28, a question mark that shows every button's name, and Download on the website (branch claude/every-name)

At the end of System's column (top right), after More, a question mark on a darker part shows the name of every
button on the screen at once, with what it does beside the ones in the columns; the ? key (Shift and /) does the
same and can be changed. A press anywhere or Escape takes them away. On the website the door beside Play is now
**Download**, with its word. Updated in the commit: `navigation-redesign.md` (13.33), `FEATURES.md`,
`ui-system.md`. Out of date:
- `docs/user/getting-started.md`, "The bar at the top of the window": More is no longer the last icon under
  System, the question mark is; worth a line for somebody new, and the ? key beside Alt+C (on the website F1 opens the page's help
  since the same day, no longer ?);
- `docs/user/creating/top-menu.md`: System's column ends in More and the question mark;
- the guide to changing keys, where it lists what `data/keybinds.toml` holds under `[everywhere]`;
- any page that says the website's door beside Play opens the download page.

### 2026-12-27, what somebody brand new meets on a server whose homes are not open (branch claude/newcomers)

- People who join while homes are closed arrive apart, each at a random spot on or round the glowing map of the ship in the
  first town's square, looking at it; are told that homes are not open yet (also on Home, Your home and Settings); hear nothing
  about a garden or power they do not have; and get the quest "Around the Ship": a line in chat, the mess hall and a free meal,
  the town hall, a ride on the tram, with the way shown on the floor. The quests done at home
  wait until they have one. `docs/design/ship-homes-and-logistics.md` question 20 point 6 has it all.
- The floor map itself is new in main (made 2026-12-25): the whole ring laid out in the paving of the town square, every home a
  small light, towns by name, "You are here". With homes not open it can be looked at and nothing chosen.
- `docs/design/materials-and-pipelines.md` section 2.1: its table of shader parts lacks `87-street-lamps`, `91-lived-in`,
  `92-clear-water`, `93-lakes` and `94-sea-waves`.
- Docs: a first-day guide for somebody who joins a server (`docs/user/`), `data/help/` where it says that First Steps comes first,
  and the Chinese and Spanish of the new words in `data/i18n/en.json` (`household.guest*`, `where_you_live.guest*`,
  `quests.waits_for_home*`).
### 2026-12-25, leaves and grass in the light (lighting.md 2.4e)

Light comes through leaves from behind, leaves deep in a plant are darker, and leaves and lawns shine; a new choice in Settings >
Graphics, "Leaves and grass in the light": Full or Simplified. A leaf's veins hold light back. For modders: `data/lighting/leaves.ron`. Updated in the commit: FEATURES.md,
lighting.md, ship-generator.md, plant-impostors.md. Still to update: `docs/user/` where it lists the graphics settings, and
`docs/user/creating/` where it lists the files under `data/lighting/`.

### 2026-12-27, news posts to our Telegram group (docs/outreach/news/README.md)

- A release now also posts one line in our Telegram group's Welcome topic, beside its post in #announcements, and
  a prepared post (words and up to four pictures) goes out when somebody starts "Post news" on GitHub, after the
  operator's yes. The code: `scripts/post-news.js`, `.github/workflows/post-news.yml`.
- Docs: `docs/outreach/README.md` can name the folder; where the docs say that a release posts in #announcements, add
  the Telegram group. Never the coin.

### 2026-12-26, how many can be connected: the server finds it, or the owner fixes it (docs/design/flood-defense.md section 24)

What an owner sees: Server Settings > Flood defense has "How many can be connected" at the top, in the app and on the website. The
server works the number out by itself from its free memory and shows it; the owner can type a number of their own, which holds exactly
and at once, or give it back. `max_connections` is gone from `data/server-config.json`; `memory_a_person_mb` and
`memory_kept_free_mb` are there instead. A server set up before that day needs `sudo bash scripts/nginx/room.sh` once.

- `docs/admin/`: any guide that names `max_connections` or 500 connections; how to fix a number of one's own.
- `docs/FEATURES.md`, the flood defense line. The new words for the translations: `flood.room_*` in `data/i18n/en.json`.

### 2026-12-26, a person's whole key goes over a connection once (docs/design/flood-defense.md section 23)

What a person sees: nothing. A chat line to somebody who has heard from its writer before is about 200 letters and no longer 4,100.
- Done in the same change: flood-defense.md 23, onboarding.md (the `identify` row), FEATURES.md.
- Out of date: nothing known.

### 2026-12-26, the server finds its own limit (docs/design/flood-defense.md section 22)

What a person sees: nothing new; they stand in the line only when the server is really full. What an owner sees: Server Settings, The line
for the shared world, says how many people the server has room for now. "People in the shared world" is "The most people at once",
0 as shipped: they need not set a number any more.
- Done in the same change: flood-defense.md 15 and 22, FEATURES.md, the English words, the website's settings and the app's.
- Out of date: the Chinese of `line_admin` (people, people_hint, room, room_full, cost); any guide that says a server takes 200 people.

### 2026-12-26, a crowd on every core (docs/design/flood-defense.md section 21, with the numbers)

What a person sees: people beside them move without delay in a far larger crowd. What an owner sees: the server uses every
processor core of its computer. Whoever runs one on the computer they also use can hold some back: `cores_held_back` in
`data/server-config.json`, read when the server starts.
- Done in the same change: flood-defense.md, blocking-and-safe-mode.md 4.5, crowd-simulation.md, in-app-ops.md, FEATURES.md, BUGS.md.
- Two settings in the same file took the place of `broadcast_capacity`: `waiting_messages` (256) and `waiting_mb` (2), the most that
  waits for one person whose connection is slow for a moment. Everybody has a mailbox of their own now, so nobody's welcome, answer
  or private message is lost because others are being told things (section 20).
- Out of date: the Chinese `data/i18n/zh/admin/ops_registry.json` still names `broadcast_capacity` in two places;
  docs/admin/SELF-HOSTING.md does not name `cores_held_back`; any text that says a server holds about 200 people in
  one place because of its processor, or that a person coming into view brings their whole key.
### 2026-12-24, glowing stones in every sidewalk of the ship (docs/design/surface-marks.md, "Glowing stones")

- Player guides that describe walking on the ship at night, and any page that lists what "Surface marks" in Settings >
  Graphics turns off: the sidewalks are a mosaic of colored glass by day and
  glow after dark, brightest round the eight town centres, each town in a pattern of its own and each street in a palette of its own
  (Main Street the rainbow), and Off takes them away. They always glow, and need no charging: paint that runs on a little electricity.
- The modder guides (docs/user/creating/): `data/marks/paths.ron` is a new file to change in Notepad (the colors by name, the palettes and what they glow: `Same`, `Inverse` or `Named`,
  which side of which street, what a town may be dealt; how brightly which streets shine, `shines`; the roads' lines, crossings and reflectors; where the grass
  stands and its up to five plants; `border`, the row of plain stones round every bed). It reloads live. `data/plants_visual.ron` has a new part, `glows`: how strongly a plant glows.
- The same guides, and `docs/user/creating/plant.md` (2026-12-26): `data/plants_visual.ron` also has `leaf_lights`, which leaves and petals glow after dark
  near the town centres and by which of six patterns, with two sets of numbers (`uses: Show` or `Real`). `docs/user/story/what_is_made_up_in_this_game.md`:
  the brightness and colors are made up; a petunia that glows a faint green is real and on sale since 2024.
- `docs/user/creating/weather-and-climate.md` (2026-12-26): `data/environment/region_kinds.ron` has a new part at its head, `aurora`: how strong the
  auroras are, how often a storm comes, how folded and rayed, with two sets of numbers (`uses: Show` or `Real`). The same story page: over the
  planet they are livelier and come far more often than real ones, which `Real` gives. The glossary: "aurora".
- `docs/user/creating/effects.md` has the new `Flames` layer already. The user guides that show a campfire (2026-12-26): it is a ring of
  stones round burning logs now, its flames can be walked round, its coals glow and its smoke is lit from below; `Real` in
  `data/effects/campfire.ron` makes it smaller and calmer.
- Fountains, pools and spouts (built 2026-12-24, joined 2026-12-26; docs/design/water-effects.md): the build editor has a "Pools and spouts" part
  (B), for the building guide in `docs/user/`; `data/water/fountains.ron`, `data/water/flood.ron` and `data/player_suns.ron` are new files to change in
  Notepad, the first with `show` and `real` numbers; Developer mode's effects street ends in a flood hall. The glossary: "spout".
- The guide to the graphics settings, where there is one: a new slider, Glowing plants (the streets' grass, and leaves and flowers near the town centres). Surface marks has a new level, Detailed, between
  Simplified and Full, and the levels now also say how many layers of art the ship's streets have (3, 6 and 8).
- The modder guides, again: `among` in `data/marks/paths.ron` (what stones are made of, gold lines, small tiles, and the leaves, flowers
  and fish of every pattern, one row a piece), and `art` in `data/marks/levels.ron` (which level shows which of them).
- Player guides on finding your way aboard: colored lines on the sidewalks lead to the park, the town hall, the tram, the reactors
  and your own home (only you see that one). The modder guides: `ways` in `data/marks/paths.ron`.
- 2026-12-26: "Reload data files now" (Settings > Data) finds every saved file of the data folder and names it; a guide that says it reads
  only the lists (items, recipes, plants) is out of date.
- 2026-12-26: near you the five lines come alive (Surface marks on Detailed or Full): steam trains to the tram, a leafy vine to the park, a
  stream with koi to the town hall, lightning to the reactors, little houses on the way home. Player guides that name the lines, and
  the modder guides: `data/marks/living.ron` is new (every part, how many, how fast, and `uses: Show` or `Real`), beside its short entry
  in ship-and-home.md.

### 2026-12-25, waking in a burst of light, and Soften flashes (docs/design/game-setting-and-intro.md 2.1)

What a person sees: when they die the picture dims slowly instead of going dark at once; on waking it is white for a moment and clears
into the room. Others near by see them flare. Settings, Basics has a new switch, Soften flashes: the burst, lightning and the
flashes of magic and blasts come up gently.

- Done in the same change: game-setting-and-intro.md, respawn-and-revival.md, visual-effects.md, lightning.md, settings-page.md,
  FEATURES.md, the guide to making effects.
- Out of date: any guide on dying and waking, or on comfort settings (motion sickness, bright flashes), says nothing of it.
- Its four words are in English only (`settings.soft_flashes`, `settings.soft_flashes_hint`, `settings.find.words.flashes`,
  `effects_row.name.asleep`).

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

### 2026-12-25, people under the ship's street lamps (lighting.md 2.4d, surface-finishes.md)

What a person sees: at night on the ship's streets a face has a soft edge to its shade and a glint in its eyes, and the lit paving
throws some light back up, so chins, benches and the undersides of things are no longer black. No new setting.

- Done in the same change: lighting.md, surface-finishes.md, FEATURES.md, BUGS.md.
- Out of date: pictures of people on the ship's streets at night.

### 2026-12-25, the picture is got ready on several cores (concurrency-roadmap.md)

The game shares the work of getting a picture ready between up to five processor cores, always leaves one free, and sends the
graphics card only what can be in view. Two new switches on the Performance page for chasing bugs: "Use one core only" and "Draw what
is out of view too", with a line that says how many solid things were sent. Out of date after it:
- `docs/dev/performance-profiling.md`: the two switches, the `counts` in the costs file, `just same-picture`;
- any guide that says what the game needs of a processor, or that a faster single core is all that helps;
- `docs/STATUS.md`: the row on multithreading, if it has one.

### 2026-12-25, leaves and grass in the light (lighting.md 2.4e)

Light comes through leaves from behind, leaves deep in a plant are darker, and leaves and lawns shine; a new choice in Settings >
Graphics, "Leaves and grass in the light": Full or Simplified. A leaf's veins hold light back. For modders: `data/lighting/leaves.ron`. Updated in the commit: FEATURES.md,
lighting.md, ship-generator.md, plant-impostors.md. Still to update: `docs/user/` where it lists the graphics settings, and
`docs/user/creating/` where it lists the files under `data/lighting/`.
### 2026-12-25, who sees your name in the world (docs/design/names-in-the-world.md)

What a person sees: Safety > Who can reach me has a new row, "Your name in the world": nobody, friends (until you choose) or anyone. Whoever
may not see a name sees none over the head and "Somebody" in an offer, at the door and in the list of who is in a home; the list of who
is here counts them ("3 here: Ada and 2 others"). The card of a person in the world (face them, E) has two new buttons, Block and
Report, which work for somebody without a name too. A report made there says "In the shared world" to the admins, who see who it was.

- Done in the same change: names-in-the-world.md, blocking-and-safe-mode.md, cryptography.md, onboarding.md, FEATURES.md.
- Out of date: guides, help and pictures that say everybody sees everybody's name in the game, or that list the rows of Who can reach
  me; the guide on blocking and reporting (the card is a new place for both); the new words in the other languages.

### 2026-12-25, daylight on the ship, and paints that keep their colour at night (lighting.md 2.8b and 2.9, ship-generator.md section 9)

What a person sees: the ship's streets, front walks and town squares are paved in warm slabs with joints, and by day they are no longer
burnt white. Shade under tables and trees is soft, a room's window shows the garden outside instead of a white pane, and the
Commons' mess hall is lit. At night yellow, red and green paints look yellow, red and green under the street lamps. New in Settings >
Graphics > Light and sky: The ship's roof by day (Clear glass, as it comes; Pale blue sky; Milk glass).

- Done in the same change: lighting.md, room-gi.md, ship-generator.md, home-grid.md, FEATURES.md, BUGS.md.
- Out of date: pictures of the ship by day (white streets, dark rooms), any guide that lists the settings under Light and sky, and the
  new setting's words in the other languages.

### 2026-12-25, a server without an owner says so in Server settings, not in the chat (server-owner.md 2.1)

What a person sees: on a server nobody owns yet, signing in no longer brings a line about the claim code in the chat. Server
settings offers Claim ownership, on the website too, where its button opens the window for the code.

- Done in the same change: server-owner.md, hide-and-keep.md, SELF-HOSTING.md.
- Out of date: any guide or picture that sends a server's owner to a line in the chat.

### 2026-12-25, walking through a copy of a home and posting it (docs/design/home-showcase.md)

The Your home page in the app has a new card under the map of homes, Show your home: "Walk through a copy of my home" and "Walk through the example
home". It puts you at the door of a copy; nothing you do there is kept, and H takes you back to where you
stood. From inside the
copy, "Put it in #showcase" takes a picture and opens the Files page's form with the copy: once sent, it is an item on the
Files page (a fifth kind, Homes) with a card in #showcase, and anybody in the desktop app presses Walk through on it. The
website shows the card and says where it can be walked through. A file ending in `.home` is taken only when it is one.
"Rooms visitors find closed" on that card is one list, saved with the home: the bathroom and any bedroom are closed until their
owner unticks them. "Homes you posted" opens the Files page on the person's own homes, each with its Remove. Everybody in #showcase can open a
posted copy, somebody the owner has blocked too. Under the protected setup no copy of a home can be posted or sent.

- `docs/FEATURES.md` and `docs/STATUS.md` have no line for it.
- What is written about the protected setup (Settings > Safety) doesn't say that a copy of a home stays on the device.
- `docs/user/` guides about the home and `data/how_to/humanityos/` say nothing of it.
- The Files page's guides and `docs/design/files-*.md` name four kinds of item; Homes is the fifth.
- Done 2026-12-25: its words in Chinese and Spanish, the key list's new row too.

### 2026-12-25, the Roadmap is a path to fly along (docs/design/roadmap-flight.md)

What a person sees, in the app and on the website: every item of the roadmap is a world on a road through space. A finished one is alive,
one being built is half done with ships at work, a planned one is only lines. Press one for its name, its status and one plain line; Read
more opens the whole text. Done, Now, Next and Later jump, and the mouse wheel, a drag, the arrow keys and the buttons fly along. "As a list"
shows the same as plain text, as it was, and so does a window with no room for the path. The page's guide starts folded there. For whoever
edits `docs/ROADMAP.md`: every item has an id and an icon after its status and its name and line in `data/i18n/en.json`
(roadmap-flight.md, 6). Updated in the commit: roadmap-flight.md, PAGES.md, FEATURES.md, navigation.md, the page's guide. Left: any guide that
tells how to read the Roadmap. Its Chinese was done the same day.

### 2026-12-25, the Spanish starter set is complete (words-i18n.md 11, translations.md)

What a person sees: with Español chosen, the home and the garden, crafting, the names of items, recipes, plants and creatures,
and the guides on first aid, safe water, rehydration and what is protected are in Spanish too. Each guide on first aid says at
its top, in Spanish and in Chinese, that no person who speaks the language has checked it yet. In the backpack a name is shown whole, on up to three lines.

- Done in the same change: translations.md, words-i18n.md, FEATURES.md.
- Out of date: the overview and the outreach notes, where they say which languages there are (as in the entry below).

### 2026-12-28, emergency numbers for 22 more countries (findings/2026-12-28-emergency-numbers-22-countries-and-a-second-look.md)

What a person sees: the table at the top of *First Aid Until Help Arrives* has 44 places, India, the Philippines, Brazil,
Indonesia and Germany among them. El Salvador gives 132 for the ambulance, Honduras has a second number, and nine countries are
named as not confirmed.

- Done in the same change: the guide, the finding, the Spanish and Chinese guides.
- Out of date: `data/safety/outside_help.json` (it lacks 15 of the 22 countries, and El Salvador's 132 and 913); the eight guides
  named in the entry of 2026-12-25 below.

### 2026-12-25, emergency numbers for the Spanish-speaking countries (findings/2026-12-25-emergency-numbers-spanish-speaking-countries.md)

What a person sees: *First Aid Until Help Arrives* opens with a table that has Spain and 15 Spanish-speaking countries of the
Americas beside the United States and East Asia, and the report window offers those countries when somebody is in danger.

- Done in the same change: the guide, `data/safety/outside_help.json`, the finding, both translations.
- Out of date: the eight guides in `docs/user/skills/` that say which places the table has ("Hong Kong, Macao, mainland China,
  Singapore and Taiwan"): bleeding_and_wounds, fuels_and_their_hazards, helping_your_neighbours_after_a_disaster,
  how_your_body_works, invasive_species, soap_lye_and_cleaning, when_food_or_water_makes_you_sick,
  where_your_electrical_work_stops. Add "and most Spanish-speaking countries".

### 2026-12-25, translating costs less, and the plan for a dictionary and a language game (words-i18n.md 11 and 12, languages.md)

What a person sees: with Español chosen, the market, voting and organisations are in Spanish too. For people who translate:
a new language begins with a starter set, and each batch comes with one page to read. Planned, not built: people translating
the app on their phone, a language game, and a dictionary to download (docs/design/languages.md).

- Done in the same change: translations.md, words-i18n.md, languages.md, FEATURES.md.
- Out of date: nothing else known.

### 2026-12-25, pages at the largest text size, the night sky's constellations, and Developer mode (BUG-759 to BUG-764)

What a person sees in the app: with Font Size at 200% the Market's Classifieds, Music, the title screen, the Calendar and the Solar System
map fit the screen. Maps > Night Sky draws all of every constellation (before, 48 had no lines and long lines crossed the sky). A page's
guide shows its arrows again ("Settings > Export"). Settings > Basics > Developer mode, turned off, now takes the developer's pages (Dev,
Testing, Performance, Planet Tuner, Claude, Journal, AI) out of every menu; Bugs and Cheats stay, and a developer's page still opens by its
address. Updated in the commit: navigation-redesign.md 13.31, music-page.md, FEATURES.md. Left: any guide that says where the Dev pages are
should say that they are listed with Developer mode on, which it is from the start.

### 2026-12-24, a key that saves a picture of the game (docs/design/camera-blur.md section 5)

F12 saves a picture of the screen (the debug console moved from F12 to F7), named by the date, the time and the place, to a folder the person chooses on
Settings > Graphics > Image (a HumanityOS folder in their Pictures until then). Photo mode and the Testing page save to
the same folder.

- `data/how_to/humanityos/report_a_bug.json` says "take a screenshot" without saying how: in the desktop app it is F12.
- The glossary's Screenshot entry (`data/glossary.json`) names the phone's and the computer's own ways only.

### 2026-12-24, people in a photograph

What a person sees: in photo mode (P), "Add a person" puts somebody made up in the picture: waving, dancing, carrying a
crate, sitting, asleep on a bench, in a handstand, or two in a high five. Move and turn them with sliders, or stand them where
you look. Only you see them, and they are gone when photo mode closes. For modders: `data/characters/poses.ron`, made for
Notepad and read again when saved. Updated in the commit: FEATURES.md, camera-blur.md section 4. Out of date: the photo mode
how-to asked for below should cover it; a modding guide on writing a pose is wanted.

### 2026-12-24, people on the town square

What a person sees: the town square has people going about their day, the same ones for everybody aboard, up to about 120 in
the evening and the crew at work at night. Settings > Graphics > Townspeople has four levels: Nobody, A few, As in life and
Busy, which is the start. They step round you when you are in their way. A name and what brings somebody show when you come
near; you cannot talk to them yet. Out of date: the settings guide's Graphics list; the modding guides under `docs/user/creating/`
could show `data/crowd/town_day.ron` and `data/crowd/townspeople.ron`, which are made for Notepad and read again when saved.

### 2026-12-25, HumanityOS speaks Spanish where somebody new starts (docs/user/creating/translations.md, front-door.md 7.4)

What a person sees: with Español chosen, the front page, the first start, the account and recovery phrase, the menus, chat, people,
safety and privacy, settings, the download pages and the help beside each page are in Spanish; the rest still shows in English,
line by line, until it is done. It says beside the language choice that AI made the translation, and the Bugs page's "Correct a
translation" is where a speaker says what is wrong. The front page's search takes Spanish words, with or without accents.

- Done in the same change: translations.md, front-door.md, FEATURES.md.
- Out of date: the overview and the outreach notes, where they say which languages there are.

### 2026-12-24, one block list for all your devices (blocking-and-safe-mode.md 10d, BUG-437)

What a person sees: whoever you block on one device is blocked on every device you use with the same recovery phrase, also
one that was off for months and one you set up later. A message still waiting for a connection when you block somebody never
goes to them, and says "Not sent: you blocked them." The Blocked people list shows the name each person went by when you
blocked them. Anyone blocked before this update must be blocked once more. A device added with a link code still has a list
of its own, and both apps go on saying so under Block. Updated in the commit, English and Chinese: the words on the Safety
page and its technical page. English: blocking-and-safe-mode.md, dm-forward-secrecy.md, device-mesh.md, accounts-on-a-server.md,
privacy-notice.md, the privacy policy, retention_and_deletion_semantics.md, cryptography.md, storage.md, FEATURES.md and the
glossary's "sync". Left: the Chinese of the privacy policy and the glossary, if they are translated, and any guide that says
blocks go to your other devices by private message.

### 2026-12-25, every chat room has a text at its top, a keep time of its own, and the ship has rooms (docs/design/chat-channels.md 8 to 10)

What a person sees: a few lines at the top of every room say what it is for and how to use it, and a press folds them; the messages
start at the bottom, beside the text box. New rooms: #help and #showcase, and under the heading "The ship" #ship, #ring-1, #ring-2 and
#town-1. #ama comes with its text when an admin makes it, for a server whose owner answers there. An admin sets in Server Settings >
Channels what a room's text says, the heading it stands under, and how long it keeps its messages, from a minute to forever; a shorter
time deletes at once, and the room says its time. A room made again by hand comes with its settings.

- Done in the same change: chat-channels.md, chat-layout.md, federation-activation.md, mobile-pilot.md, privacy-notice.md,
  storage.md, FEATURES.md, and the Chinese.
- Since 2026-12-25 the page for visitors without a name (`/chat/read`) has the newest message on top and older ones below; the chat itself
  keeps the newest at the bottom, beside the text box. A guide that shows a visitor reading should say so.
- Out of date: the chat guides name none of the new rooms and do not say that a press folds the text or where a room shows its time;
  the server admin's guide does not say how to write a room's text, give it a heading or a time, or how to make #ama; it calls one year
  the time messages are kept, which is now a setting; the privacy guide should say that a shorter time deletes at once and what
  backups and linked servers still hold.

### 2026-12-24, people have photographed skin, a slider for each muscle and a space suit under their clothes (bodies-from-bones.md)

In the look editor, Skin's age gives a face the lines, freckles, stubble and lips of a photograph in the skin colour
chosen, and Face and body details starts with a Muscles group (thirteen muscles, both sides together or each side on its
own). Crew members no longer all have one skin colour. Everybody wears a skin-tight space suit as the lowest layer: None in
the wardrobe shows it, it cannot be taken off, and bare feet have toes. Every body slider is on both bodies. Skin colours
are those of measured skin (they were far too light), and nobody is seen through at a collar or a sleeve. People stand at
ease, each in a way of their own: arms folded, a hand on the hip, hands behind the back, looking around, talking with small
gestures (`data/characters/standing.ron`, a text file anybody can change). Eight hairstyles are grown from a recipe, from long and straight to an afro,
and while one is worn a Hair group has sliders for its length, curl, fullness, frizz, parting and hairline. The look editor
opens with Start from somebody: 63 made-up people from all over the world, one or up to four mixed like a family, taking
their face, skin, hair or body each on its own; a new character starts as anybody of them. In the wardrobe, "Armor on the
suit" puts plates on the suit's mounts, over any clothes; it is looks only so far, and the page says so. The crew and the
people of a town wear the grown hair too. In a crowd everybody wears their real clothes and shoes however far off, not
clothes painted on. Out of date:
- `docs/user/getting-started.md`, where it lists what the look editor changes;
- `docs/user/skills/how_your_body_works.md` could point to the Muscles sliders, whose hints say what each muscle does;
- `docs/STATUS.md`, the people's row.

### 2026-12-24, Main Street has a road and sidewalks, and ways are the shortest there are (home-grid.md 12.2, crowd-navigation.md 4.1)

What a person sees: Main Street and every other path along the ring have a sandy sidewalk and a planted strip on both sides and a gray road of two lanes between
them, 11.5 m wide in all at the eight town centres and 7.5 m elsewhere; the streets round the ring have a dark shared lane between two strips of grass. "Guide me" and Directions give the shortest way, and
never send you back. What lies across a street is a text file, `data/ship/streets.ron`. Updated in the commits: home-grid.md, crowd-navigation.md,
ship-generator.md, FEATURES.md and the guide ship-and-home.md. Out of date: nothing known.

### 2026-12-24, the ship is the UHS Kintsugi everywhere (data/stations/home.ron)

What a person sees: the marker, the maps and the website call the ship "UHS Kintsugi", the placeholder until a vote, where they said "UHS
Mothership". "The mothership" is still the word for the kind of ship. The name is one line, `name` in `data/stations/home.ron`, with the
website's copy in `data/fleet.json`. Out of date: the outreach notes that name the ship; pictures of the maps with the old name.

### 2026-12-24, what stands on the back of the ship's disc (ship-generator.md section 3)

What a person sees: from behind, the ship ends in a disc 60 m deep with its docks (eight piers, 16 berths, 16 cranes), eight tanks of
water and eight of liquid air, engines, cooling blades, a repair bay, homes, dishes, rails, hatches and painted numbers, where it was a
bare circle. Compare ships names each of them. The ship is 6,770 m long from the mast's tip to the blades' (6,275 before). Updated in the
commit: ship-generator.md, FEATURES.md. The master plan's length is the fleet design's own to update. Nothing known out of date.

### 2026-12-24, a park in every column, and eight town centres round a ring (ship-generator.md 11.3)

What a person sees: the ring is 36 m wider across (2,322 m from its axis to the floor) and has 64 cross paths, so its trams, stops and
town centres are evenly spaced, eight centres round. The ring keeps the cells of all eight, and each stands, with the same places as Main Street's and named by its
avenue ("The mall, Avenue 15"), once its column is open; with two columns open that is Main Street's alone. A ring holds 16,005 homes, the ship 32,010:
three rows a ring are kept free for a race track, a sea and a stream, and are meadow until those are built. Main Street has three parks on its
far side. Every park and commons in a column that is open can be walked into, from Main Street or an avenue where it stands beside
one and from its own street where it does not, and Find names it by its address: "Park, 3 Street 13". Updated in the commits: ship-generator.md, home-grid.md,
the guides ship-and-home.md and how_big_a_ring_can_be.md, FEATURES.md. The mothership's master plan and ship-animals.md are the fleet
design's own to update. Nothing known out of date.

### 2026-12-24, two people who follow each other are friends at once (blocking-and-safe-mode.md 10c, BUG-748)

What a person sees: when you both follow each other you are friends, with nothing to accept, whoever followed first. Pressing
Follow or Add on somebody whose contact request is waiting counts as Accept. A request from somebody you do not follow is still listed
under Requests. Updated in the commit: the design. Left: any guide that says you must accept somebody you already follow.

### 2026-12-24, the mothership has a spec sheet on the Colony page (spec-sheets.md, rung 1)

What a person sees, in the app and on the website: with the mothership chosen, the Colony page has a "Spec sheet" button at its
head. It opens a window with a model of the whole ship to turn (drag, or the arrow keys) and its numbers beside it: length, homes,
weight, how long a turn takes, what a plot measures. "More numbers" shows the rest, and pointing at a row says what it means.
Every number is worked out by the game from the ship's own files. Modders: the rows are `data/sheets/ship.ron`. Out of date: the
modder guide's list of data files, and any guide that walks through the Colony page (its own guide is done).

### 2026-12-24, every page's guide stands on the page, and softer boxes (page-guides.md, theme-page.md)

What a person sees on a computer, in the app and on the website: each page's guide is shown beside the page. On a page that is
one column it fills the empty strip at the right; on a wide page it takes a strip down the right side; in a small window, and on
Chat, Maps, Studio and Watch, it starts folded. Its Fold button folds it to a slim "Guide" tab at the page's right edge, which
opens it again, and each page remembers the choice. A phone still has it in the Menu's Help. The boxes behind words are now half
see-through, so the picture behind the page shows softly; the Theme page's "How solid boxes are" sets it, and works over the
website's own sky too. Out of date: guides that say help opens from the ? button only, and the Theme guide where it says boxes
are solid until a picture is chosen.

### 2026-12-24, stones, boards and doors look worn, not cut, and the town square has a floor (surface-relief.md, lighting.md 2.8b, room-gi.md)

What a person sees: hard edges of stones, bricks, boards, doors, machines and trams are a little rounded and catch the light, and stone,
brick, plaster, concrete, soil and rust keep their grain however close one stands. It belongs to the setting "Surface relief", whose words say
so already; "Simplified" is without. A lit window seen from the street at night shows the room behind it. By day one can see into the dark under a
roof from a sunlit square. The town square is paved like the streets; the Commons' mess hall is light by day.
Out of date: the pictures of the town square and of a dry-stone wall in any guide, once new ones are taken.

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

### 2026-12-23, a map of the ship's homes on Your home, which shows now (docs/FEATURES.md, "Where you live: a map of the ship's homes")

The page Your home, in the app and on the website (`/your-home`), has a map of the ship's homes, in a person's own world
and on a server that says where they are. A person picks their home on it (by the map, by street and house number, or from a list), presses Live here, and can
move once a minute; with no home free it offers a bunk in the barracks, then a place on the emergency transport list
for the next mothership, where the server has those. It never says who lives in a home. On the website it needs no
app, only the key Chat makes in the browser; anybody can look at the map without one, with how many homes, bunks and
people waiting there are and how many were added in the last seven days.

- Then out of date: `docs/user/` and `data/help/` wherever they say how a home on a server is chosen, or that
  moving house comes later.

### 2026-12-23, HumanityOS starts with a small program first, on Windows (updater.md, "Two parts on Windows")

What a person sees: nothing new on a good day, besides an update of about 45 MB where it was 175. When the new version is
missing or damaged, HumanityOS itself asks in a plain window whether to go back to the version before; with none to go
back to, it says where to download it again. The first start after a download takes a few seconds longer and says
"HumanityOS is getting ready". A version downloaded by hand is the one that runs, also an older one. With this the entry
about going back to the version before (BUG-713 to BUG-715) is done, its Chinese included.
**What the download page and the help should say**, on Windows only:
- Size, on the download page: "About 45 MB to download (it was 175). HumanityOS unpacks itself the first time it
  starts, and keeps the version before each update, so it takes about 230 MB on the disk and about 400 later."
- The question, in the help: "If HumanityOS asks whether to go back to the version before, the new version has stopped
  several times in a row or its file is damaged. Going back first makes a copy of your files, saves and messages, then
  opens the version you had before. Keeping the new one changes nothing, and it asks again next time."
Updated in the commit, English and Chinese: getting-started.md. English: updater.md, config-and-data-folders.md, platforms.md,
release.md, updater-testing.md, FEATURES.md, the crate card. Left: the how-tos and data/help/, if one says that the
program is one file or names `HumanityOS.exe.old`; docs/OVERVIEW.md ("One program") may stay as it is, since both parts
are one program once it runs; docs/STATUS.md.

### 2026-12-23, the ring's floor goes all the way round, and homes stand on both sides of a street (ship-generator.md 11.3)

What a person sees: the streets and cross paths curve up and right round the ring, and can be walked. 112 homes can be lived in where
it was 54: the homes on the far side of each street are the same home turned half round, facing yours across it. The dozen homes
nearest to where you are have their rooms, lamps and gardens, and they change as you walk. The Dev mode's Plots list shows the
twelve plots nearest yours, with a box to find any other. A server tells a person who joins only of the streets near them. In
`data/ship/homes.ron`, `columns` says how many columns of homes are open, up to the whole ring, and each open cross path past Main
Street is then a place called an Avenue. Updated in the commits: ship-generator.md, ship-homes-and-logistics.md section 10,
FEATURES.md and the guide ship-and-home.md. Out of date: the Chinese for the new words (`ship_zones.avenue_n`,
`construction.ship_tools.plots_find`, its hint and `plots_shown`). Not said anywhere for a new player yet: how to find an address on
foot, with house numbers odd on one side of a street and even on the other.

### 2026-12-23, the ship's spine and bow mast (ship-generator.md; master plan 1.26)

What a person sees: overhead from every street a bright steel tube 300 m across runs down the middle of the ship, with the
dark spokes and lifts that reach it. Ahead of the bow, past the glass front, a mast carries a large leaning mirror and ends in
a glass ball, the observatory. Maps, Compare ships has a "Mast" button in its "Head" row. The mirror sends no light yet, the
observatory cannot be reached, and nothing shows the rings turning round the still parts. Updated in the commits:
ship-generator.md, home-grid.md, FEATURES.md and the story guide how_big_a_ring_can_be.md with its Library copy. Out of date:
the Chinese for the 12 new words (`ship_gen.parts`' mast and observatory rows, `ship_gen.lineup.head_mast` and its hint,
`ship_gen.refusals.mast_needs_a_spine`) and the spine's three. Nothing known in the help topics.

### 2026-12-23, the pasture belt (ship-animals.md, rung 3)

What a person sees: the last street's homes at one end of each ring are gone, and grass for the ring's sheep, goats and cows
runs right round the ship there, fenced, with gates. No animal stands on it yet. The Colony page counts 33,154 homes and 68
reactors where it said 34,110 and 70. Updated in the commit: ship-animals.md, ship-life-support.md, ship-lamps.md,
ship-generator.md, home-grid.md, crowd-simulation.md, ore-to-parts.md, the master plan, the-mothership.md, FEATURES.md,
STATUS.md, the guides ship-and-home.md, tuning-numbers.md and how_big_a_ring_can_be.md with their Library copies. Left as they
were on purpose: sums dated before 2026-12-23, which are for 17,055 homes a ring. Out of date: nothing known in the help topics
or the Chinese; no word on a screen changed.

### 2026-12-24, the ship's evenings, its roof far off, and how far its homes are drawn (ship-lamps.md, ship-generator.md 11)

What a person sees: after dark, lamps stand along every street and Main Street, and a home far down a street shows which of its rooms
are lit. The bars of the glass roof go on right round the ring where they used to stop part of the way. Settings, Graphics has "How far
ship detail is drawn", which says how many metres off the homes and their trees are still built in 3D. The Dev mode can stand the ship "Between
the stars", with no sun outside and lamps under the roof's bars shining straight down. The lamps' places, colours and strength are in
`data/ship/street_lamps.ron` and `data/ship/lamps.ron`. Out of date: the Chinese for the new words (`ship_detail`, its hint, `ship_detail_now`
and `ship_detail_off`, and the `stands` words). The guide ship-and-home.md does not name `street_lamps.ron` yet. What each costs a frame goes into
FEATURES.md and the design documents with this step's own commits.

### 2026-12-24, a home's name and address count outward from Main Street (ship-homes-and-logistics.md section 10)

What a person sees: the home across Main Street from 1 Street 17 is 3 Street 17, where it was 503. The two sides of Main Street take turns,
so the numbers stay small near the middle and no address moves when more of the ring opens or the ring changes size. Which of the model houses
stands on a plot goes by its name, so some homes across Main Street are other houses than before. Updated in the commits: the
design documents, the website's map files and shared-building.md. Nothing known out of date in the guides or the Chinese.

### 2026-12-23, HumanityOS finds its files whoever starts it (BUG-725, config-and-data-folders.md)

What a person sees: started from the tray, at sign-in or from a shortcut, HumanityOS now has every level in Settings > Graphics
and reads every file in its data folder, edits included. A choice in the settings is never replaced by itself: a level this
version does not know is drawn as the usual one and stays chosen. Whoever had clothes, mirrors, shadows, bounced light or
furniture detail lowered by v0.1598.0 or before chooses it once more. Out of date: nothing known; a line in the guides about
modding that says to start the app from its own folder can go, if there is one.

### 2026-12-22, "Everything glossy mirrors its room" (renderer-roadmap.md rungs 3a and 3b)

What a person sees: every surface in the world, as much as it is smooth, mirrors what is round it. Indoors that is
the room with its furniture; on the ship's deck the land overhead; on a planet the sky. People do not show in it yet,
only in a mirror. New setting: Settings > Graphics > Light and sky > Surface reflections (Off, Low, Medium, High; High
as it ships), its levels in `data/gui/reflection_levels.json`. Updated in the commit: renderer-roadmap.md,
render-frame.md, materials-and-pipelines.md, mirrors.md, blender-models.md, docs/ai/renderer.md, FEATURES.md. To check:
any list of the graphics settings, and the modder guides' list of files under `data/gui`. Its Chinese is in, to be
read by somebody who speaks it (`graphics.surface_reflections*`, `graphics.pass.reflect*`, `graphics.pass.room_pictures*`,
and the Performance page's "Screen effects" line, 反射 for reflections). Since 2026-12-25 skin, lacquer and eyes take part.

### 2026-12-23, lightning and thunder in storms

What a person sees: in a storm the clouds light up from inside, a bolt strikes now and then, the land and the rain are
lit for a moment, and the thunder comes three seconds later for every kilometre. Settings > Graphics > Lightning in
storms. For modders: `data/weather/lightning.ron`. Updated in the commit: FEATURES.md, lightning.md, clouds.md,
graphics-settings.md, render-frame.md, renderer-roadmap.md, visual-effects.md. Out of date: a guide on the weather that
names rain and wind only, and the accessibility guide (never more than three flashes a second; with Reduce motion the
clouds only glow and fade).

### 2026-12-23, people and furniture cast the Sun's shadow far off

What a person sees: out to 240 metres on a planet and 128 on the ship's deck, where shadows ended at 24 metres before.
Updated in the commit: FEATURES.md, lighting.md, local-light-shadows.md, render-frame.md, renderer-roadmap.md,
sun-cascades.md. Out of date: nothing known.

### 2026-12-23, colours fade in the dark

What a person sees: by starlight reds are nearly black and everything is a little blue, as for a real eye; a lit
window keeps its colours. Settings > Graphics > Image. Updated in the commit: FEATURES.md, graphics-settings.md,
lighting.md, renderer-roadmap.md. Out of date: nothing known.

### 2026-12-23, the sea takes the waves the wind makes

What a person sees: a calm sea is glass with an old swell under it, a gale raises six metres and more that break
white, and the waves turn when the wind does. Settings > Graphics > "Real waves". For modders:
`data/water/sea_waves.ron`. Updated in the commit: FEATURES.md, humanity-terrain.md, foliage-wind-from-weather.md,
frame-cost-arc.md, graphics-settings.md, materials-and-pipelines.md, ocean.md, planet-terrain.md, renderer-roadmap.md,
sea-waves.md, water-fft.md, water-rendering.md, world-frames-and-coordinates.md, abyssal-ocean-weather.md,
floating_and_boats.md. Out of date: a guide on boats or weather that says how high the game's waves are.

### 2026-12-23, furniture and people in the light a room throws back

What a person sees: on High and Ultra it is darker under a table, behind a cupboard and in a crowd, and a coloured
thing tints the wall beside it. For modders: `data/lighting/room_things.ron`. Updated in the commit: FEATURES.md,
renderer-roadmap.md, room-gi.md. Out of date: nothing known.

### 2026-12-23, shadows soften the farther they fall

What a person sees: sharp where a thing stands and softer farther off, by how large its lamp is, or by the Sun's half
degree, with "Lamp shadows" on Full. Updated in the commit: FEATURES.md, local-light-shadows.md, renderer-roadmap.md.
Out of date: nothing known.

### 2026-12-23, screens light the room

What a person sees: a wall screen, a television or a panel throws the colours of what it shows on the floor, the walls
and whoever is near. Settings > Graphics > "Screens light the room". For modders: `data/lighting/screen_light.ron`.
Updated in the commit: FEATURES.md, in-world-screens.md, lighting.md, renderer-roadmap.md. Out of date: nothing known.

### 2026-12-23, lamps no longer shine through walls

What a person sees: every lamp near you keeps a small shadow of what stands still round it, also those past the number
that Settings > Graphics > "Lamp shadows" draws anew each frame. Updated in the commit: FEATURES.md,
local-light-shadows.md, renderer-roadmap.md. Out of date: nothing known.

### 2026-12-23, lakes and rivers are water

What a person sees: a lake shows its bottom near the shore, mirrors the far one and ripples by its size, each as clear
as `data/water/lakes.ron` says (Lake Washington: 4.6 metres). Updated in the commit: FEATURES.md, renderer-roadmap.md,
water-rendering.md, whole-earth-maps.md. Out of date: a guide or a picture that shows a lake as a flat sheet.

### 2026-12-23, HDR displays

What a person sees: on a display with HDR on in Windows the Sun, lamps and fire are truly bright, and the rest looks
as it did. Settings > Graphics > Image > "HDR display", which says why when it is not in use. Not yet seen on a real
HDR display. Updated in the commit: FEATURES.md, graphics-settings.md, hdr-display.md, lighting.md,
materials-and-pipelines.md, render-frame.md, renderer-roadmap.md. Out of date: a guide on displays.

### 2026-12-23, render scale

What a person sees: for a slower graphics card the world is drawn smaller than the window (Quality, Balanced or
Performance) and built up to its size over the next frames; menus and text stay whole. Settings > Graphics > Image,
under Temporal. For modders: `data/lighting/render_scale.ron`. Updated in the commit: FEATURES.md,
graphics-settings.md, render-frame.md, render-scale.md, renderer-roadmap.md. Out of date: a guide on making the game
run faster, which should name it first.

### 2026-12-23, glass in front of glass

What a person sees: windows, film and holograms are drawn farthest first, so a curtain of film behind a window no
longer dulls its shine. No setting. Updated in the commit: FEATURES.md, render-frame.md, renderer-roadmap.md,
see-through-order.md. Out of date: nothing known.

### 2026-12-23, the colours of the picture

What a person sees: Warm, Cool, Soft, Vivid or Old photograph over Natural, as strong as you like, in Settings >
Graphics > Image and in photo mode. It is not the Look, which draws the world as a comic or as heat. For modders:
`data/lighting/picture_looks.ron`. Updated in the commit: FEATURES.md, picture-looks.md, render-frame.md,
renderer-roadmap.md. Out of date: a guide to the Look setting, which should say how the two differ.

### 2026-12-23, smooth edges without softness

What a person sees: Settings > Graphics > Image > Anti-aliasing has "Edges only" between Off and Temporal: each frame
by itself, with no trail behind what moves. Updated in the commit: FEATURES.md, graphics-settings.md, render-frame.md,
renderer-roadmap.md. Out of date: a guide that lists the anti-aliasing choices.

### 2026-12-23, photo mode, and a camera's two blurs, off until turned on

What a person sees: P in the world opens a camera beside you: fly it, choose its lens, what is sharp and how bright,
hold the world still, and save a PNG in the Pictures folder. Settings > Graphics > Image has Depth of field and Motion
blur, both Off. For modders: `data/gui/photo_mode.ron`, `data/lighting/camera_blur.ron`. Updated in the commit:
FEATURES.md, camera-blur.md, camera-system.md, render-frame.md, renderer-roadmap.md. Out of date: a list of the keys;
a guide on taking screenshots; a photo mode how-to is wanted.

### 2026-12-23, a sea you can look into

What a person sees: near the shore the bottom shows through the water with a net of light on it, the shore and boats
stand in its mirror, and under water daylight fades with depth, red first. Settings > Graphics > "Water surface":
Full, Simplified or Off. For modders: `data/water/clear_water.ron`. Updated in the commit: FEATURES.md, ocean.md,
quest-chains.md, render-frame.md, renderer-roadmap.md, water-rendering.md. Out of date: a guide on swimming or diving
in the game that says how it looks under water.

### 2026-12-23, grass parts round feet

What a person sees: it leans away from whoever walks through it, springs back, and keeps a path for some minutes. It
goes with "Surface marks". For modders: `data/marks/feet.ron`. Updated in the commit: FEATURES.md,
renderer-roadmap.md, surface-marks.md. Out of date: nothing known.

### 2026-12-23, stones, bark, bricks and boards stand out of their surface

What a person sees: within 15 metres they have real depth, hide what is behind them and shade each other, and rain
gathers in what is low. Settings > Graphics > "Surface relief": Full, Simplified or Off. For modders:
`data/materials/surface_relief.ron`. Updated in the commit: FEATURES.md, ground-materials.md,
materials-and-pipelines.md, renderer-roadmap.md, surface-relief.md. Out of date: nothing known.

### 2026-12-23, near shade: corners, under tables, the foot of a cup

What a person sees: a soft dark where things meet, aboard and on the ground, that dims only the light that is really
in the way. Settings > Graphics > "Near shade": Full, Simplified or Off. For modders: `data/lighting/near_shade.ron`.
Updated in the commit: FEATURES.md, renderer.md, humanity-renderer.md, frame-cost-arc.md, lighting.md, lit-air.md,
materials-and-pipelines.md, near-shade.md, render-frame.md, renderer-roadmap.md, adding-shaders.md,
performance-profiling.md. Out of date: a guide that names the old ambient occlusion setting.

### 2026-12-23, skin, cloth, paint and eyes

What a person sees: light soaks into skin, cloth shines at its edges, a car's paint has a clear coat, and eyes are wet
with pupils that open in the dark. Settings > Graphics > "Skin, cloth and paint". For modders:
`data/materials/surface_finishes.ron`. Updated in the commit: FEATURES.md, hot-reload.md, renderer-roadmap.md,
surface-finishes.md. Out of date: a modder guide that lists what a material can say.

### 2026-12-23, light in the air: dust, fog and smoke

What a person sees: sunbeams through a window, a glow round lamps in fog, and smoke over every burning fire, lit by
its own flames. Settings > Graphics > Light and sky > "Light in the air". For modders: `data/air/`. Updated in the
commit: FEATURES.md, hot-reload.md, lit-air.md, render-frame.md, renderer-roadmap.md, performance-profiling.md. Out of
date: nothing known.

### 2026-12-23, stains, scorch marks and footprints

What a person sees: rings where cups stood, scuffs in doorways, black ground under a campfire, and prints in snow, mud
and wet ground that fade with each step. Settings > Graphics > Light and sky > "Surface marks". For modders:
`data/marks/`. Updated in the commit: FEATURES.md, hot-reload.md, open-sky.md, renderer-roadmap.md, surface-marks.md.
Out of date: nothing known.

### 2026-12-23, shade under roofs and trees, and ground that gets wet and snowed on

What a person sees: on a planet a closed hut is dark inside and a porch has shade; rain darkens the ground that is
open to the sky and leaves puddles, and snow settles and melts by the weather there. Settings > Graphics > Light and
sky > "Shade under roofs and trees". For modders: `data/weather/ground_cover.ron`. Updated in the commit: FEATURES.md,
open-sky.md, renderer-roadmap.md, water-rendering.md. Out of date: a weather guide that says rain and snow leave the
ground as it was.

### 2026-12-23, indoor light: a flashlight, windows that let daylight in, a mirror with the room's light

What a person sees: a light of your own in the dark (the flashlight or lamp you carry, by a key that Settings >
Controls names), daylight that comes in through windows and glass roofs, and a mirror that shows the room lit as it
is. For modders: `data/lighting/held_lights.ron`. Updated in the commit: renderer.md, hot-reload.md,
input-and-key-bindings.md, lighting.md, local-light-shadows.md, mirrors.md, renderer-roadmap.md, room-gi.md. Out of
date: a list of the keys; a guide that says a lamp in the pack does nothing.

### 2026-12-23, every light has its real strength, and eyes get used to it

What a person sees: noon, a room under its lamps and a field under the Moon are each as bright as they really are, and
stepping from one to another takes the moment it takes an eye. White paper looks nearly white under a warm lamp. Far
more stars show in space than through air, and fewest over a lit street. Settings > Graphics > Image: Brightness,
"Eyes get used to the light gradually" and "Eyes get used to the light's colour". For modders: a lamp is written in
`lumens` (the number on its box), no longer in `intensity`; `data/lighting/exposure.ron`. Updated in the commit:
BUGS.md, FEATURES.md, renderer.md, humanity-renderer.md, atmosphere-and-sky.md, camera-system.md, clouds.md,
fire-props-and-combustion.md, graphics-settings.md, intro-departure.md, lighting.md, materials-and-pipelines.md,
plant-impostors.md, render-frame.md, renderer-roadmap.md, ship-lamps.md, visual-effects.md, water-rendering.md,
performance-profiling.md. Out of date: a guide or a picture that shows how dark a night or how bright a noon is; a
modder guide that gives a lamp an `intensity`.

### 2026-12-23, a glow round bright lights (renderer-roadmap.md rung 5b)

What a person sees: lamps, windows seen from a dark place and sunlit cloud edges have a soft glow, as in a camera or an eye.
Settings > Graphics > Image > "Glow around bright lights", 0 (off) to 2, says what it costs. For modders:
`data/lighting/bloom.ron` (how much, how far, the ceiling), read again when saved. Updated in the commit: render-frame.md,
renderer-roadmap.md, lighting.md, materials-and-pipelines.md, graphics-settings.md, fire-props-and-combustion.md,
intro-departure.md, performance-profiling.md, FEATURES.md, the glossary. Out of date: a modder guide that lists the
lighting data files.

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

### 2026-12-23, borrowing what a downed player held (game-modes.md section 7.7)

What a person sees: on a server in Combat, what somebody had in their hands when they went down lies where they fell. Anybody can press E and use
it: a weapon, a tool, a shield. Nobody can keep it. It is back in its owner's hand when the attack is over, or ten minutes after it was
borrowed when none is on, or when whoever borrowed it goes down, leaves or lets go of it. Both people are told. In Peaceful there is
nothing to borrow. Updated in the commit: game-modes.md, FEATURES.md. Left: a line in the how-to about playing together, if there is one.

### 2026-12-23, putting a thing down, picking it up and holding it out to somebody (game-modes.md section 7.6)

What a person sees: hold T to put down what is in your hand, tap T within a minute to take it back, press E at a thing that lies there to
pick it up. "Drop" on the backpack's page did nothing until now; it puts the stack down in front of you. On a server anybody can pick it up,
so this is how one person gives another something in the game. What nobody picks up is in your home storage after
ten minutes. A tool that was in the hand comes back as worn as it was. What a server keeps of it: each person's own list for 14 days, in
their export, gone with their account; it does not say who gave to whom.
E at another person opens their card: Give holds a thing out to them. The other reads a line on the screen and takes
it with E, or taps T for no thanks. Not taken within a minute, it is back in the giver's backpack. Only their friends can hold
things out to them, until they choose otherwise in the privacy settings (Gifts).
Updated in the commit: game-modes.md, FEATURES.md, the F1 key list. Left: docs/user/ and data/help/ (a key list, if one names T), a how-to
"Give somebody a thing in the game", docs/STATUS.md. Somebody you have blocked can give you nothing: what they hold out goes back, and what
they put down is not there for you. The words are in Chinese and Spanish (nobody who speaks them has checked these).

### 2026-12-23, a crowd at once: the member list and movement, and a load test (flood-defense.md section 14)

What a person sees: nothing new. In a crowd the server keeps up: people who are not among the 30 nearest move
on your screen from up to four updates a second instead of fifteen, and the member list may show someone who came or
left up to a second later. For whoever runs a server: `just load-test` measures what a relay holds, and
`data/ship/shared_world.ron` has three new numbers (`batch_every_s`, `nearest`, `others_every_s`). Updated in the
commit: flood-defense.md, mobile-pilot.md, shared-building.md, key-cards.md, privacy-notice.md, onboarding.md,
FEATURES.md. Out of date: `docs/admin/SELF-HOSTING.md`'s measured needs, which are for a handful of people (its
section on what a server needs could give the table for 100, 200 and 400).

### 2026-12-24, getting ready for a crowd on one day (flood-defense.md sections 3 and 15 to 20)

What a person sees: when 200 people are in the shared world, whoever comes next stands in a line, with their place, the
wait and "Go in" at their turn, while the chat stays open to them. The member list comes a hundred at a time as one scrolls, and
its search looks through everybody. Many new accounts from one address in an hour each do a short calculation instead of being
refused past five. When every home on the ship is taken, the home of whoever stayed away longest, more than 30 days, goes
to the next person who asks; where the owner allows it, somebody in the shared world can bring a friend ahead of the
line (a button on the friend's card). The things on such a home are kept and put up again on the next home of theirs. For whoever runs
a server, three new parts of Server Settings in both apps and two new numbers: Line for the shared world, Traffic this month (the host's
allowance has to be typed in), Homes on the ship, and the new accounts an hour under Flood defense; System health there says how far behind the
slowest connection is. Data files:
`data/server/world_line.ron`, `traffic.ron` and `homes.ron`. Updated in the commits: flood-defense.md,
ship-homes-and-logistics.md (question 19), tor-onion-service.md, storage.md, FEATURES.md, the retention document.
Out of date: `docs/admin/SELF-HOSTING.md` and the server guides name none of these settings; the play guides do not
say that there is a line, nor that a home can go to somebody else after a month away. The homes' numbers and holds have the entry
below.

### 2026-12-25, home numbers, homes held for somebody, and homes not open yet (ship-homes-and-logistics.md questions 19 and 20)

What a person sees: every home has a number on its ring, 1 the nearest to the first town hall, on the map of homes (type a number and
it shows that home, with the nearest free number beside one that is taken) and on a board by its front walk. A new server gives nobody
a home until its owner opens them (Server Settings, Homes on the ship); people are guests until then. The owner can hold a home for one
person, who may move there at any time, and keep numbers aside as gifts and prizes, which the map says; before homes are open,
"Let every home go" (All actions) frees those given out so far, with what stood on them kept. The first time homes are open their
numbers are written down and never change again. Data files: `data/server/homes.ron`, `data/ship/house_sign.ron`. Updated in the
commits: ship-homes-and-logistics.md, FEATURES.md, ship-and-home.md. Out of date: the server guides and the play guides say none of
this; `data/help/topics.json` has no line on choosing a home by its number.

### 2026-12-23, Everything at its best, and new packs by themselves (graphics-settings.md)

Settings > Graphics > Presets has a third button that stays chosen and takes the highest level of every
setting at each start, with the rows a person holds back listed under it, and a switch, "Download new packs
as they come", for our own clothes, furniture, instruments, sky and map packs. Left out of date:

- `data/help/topics.json`: the Settings help, if it names the presets (what the third one does, and that
  nothing that blurs is ever turned on by it);
- `docs/user/creating/`: the list of data files a person can edit (`data/gui/graphics_presets.json`, where
  `"highest"` may stand in place of a value, and `data/gui/new_packs.ron`);
- the glossary, if "pack" is not in it;
- the Chinese of the new preset (`data/i18n/zh/gui/graphics_presets.json`) and of `graphics.best*`,
  `graphics.new_packs*` and `new_packs.*` in `data/i18n/zh.json`.

### 2026-12-23, Peaceful or Combat, and nobody steals (game-modes.md section 7)

What a person sees: the first row of Settings > Gameplay is Peaceful or Combat. In Peaceful, the one to start with, a fight
never takes health or kills anybody: too many blows and you rest for half a minute. A server's card says which it is before
anybody joins, and in a server's Combat world the word COMBAT is on the screen. In a trade, what the other person offers now
says how worn it is, its grade, and for food whether it is safe. After they change their offer, Confirm waits three seconds. On
the website a trade is asked for, answered, watched and cancelled; what you offer is chosen, and confirmed, in the game.
On a server people can now strike each other, with what they hold, an ability or the yard gun aimed by hand: it hurts in Combat, friend
or not, and in Peaceful it is only seen. Nobody can be hurt by another person at a home, whosever it is, nor for ten seconds after
they come in, come back or wake up. A server's card asks for its rules again every half minute while it is open.
Planned in the same days and not built: offering a thing to somebody face to face, borrowing a downed friend's gear in Combat
(game-modes.md 7.6 to 7.8), stairs, walls and ceilings for creatures (crowd-navigation.md 3.6 to 3.8), and drills (drills.md).
What an owner sees: the same choice above the presets under Server Settings, ADMIN, Gameplay rules (and in the web chat's Game
Admin window). On a Peaceful server "Make a hole in the ship" is refused, and open holes close.
Updated in the commit: game-modes.md, server-rules.md, death-and-your-pack.md, alien-invasions.md, creatures-and-combat.md,
SELF-HOSTING.md, FEATURES.md. Left: docs/user/ and data/help/ (nothing there says that a fight can or cannot hurt you),
the how-to "Trade game items with another player" (its "look" step can say that wear, grade and food safety are shown),
docs/STATUS.md. Chinese: the words that start `gameplay.harm`, `attack.card_rest`, `attack.card_taken`, `attack.card_peaceful`,
`attack.you_rest`, `server_rules.now_`, `characters.rules`, and the new ones under `market.trades`.

### 2026-12-23, the Wallet checks coins (money-page.md step 4)

What a person sees: the Wallet page has "Check a coin", in the desktop app beside "Wallet" and on the website as the
last tab (and there without a wallet too). Paste any coin's address and read what the Solana blockchain says about who
can change it: make more, freeze it, rename it, take it back, charge a fee on transfers, stop them, and who gets the
creator fee. It opens on an example, the coin HOS, with the full notice of who earns from it; "Check another coin"
empties the box. The coin's short name ("$HOS") stands over its address. The last answer is what it trades for
(2026-12-23): SOL and dollars, always with the money really in the pool, the time and the pool's address to copy, read
again about once a minute while the page is seen. There is no score. The word for what Shaostoul earns from HOS is
"commission", and for what people give on the Donate page "tip". Updated in the commit: wallet.md, money-page.md,
ui-system.md, SELF-HOSTING.md, PAGES.md, FEATURES.md. Out of date: the wallet's help topic in `data/help/topics.json`
(nothing on checking a coin, and it still says that the website swaps and stakes, which it does not); the website's
`/wallet-guide`; the glossary, which could explain "creator fee" and "trading pool". The rules for any text about
this: facts only, never "safe", "risky", "verified" or "scam", and never that a coin funds or supports HumanityOS.
Chinese: all of `coin_check.*` and `coin_facts.*` (168 lines), with the independent check that words about money get.
The finding on a price chart (2026-12-23) recommends one source and nothing is built from it.

### 2026-12-23, the website keeps the text size you choose, and follows a device set to reduce motion

What a person sees: the Font Size chosen in the website's Settings now holds on every page. On a computer or phone set to show
less movement the website stands still from the first visit, until Reduce Motion is turned off in Settings > Accessibility. A
browser set to larger text keeps its own size while nobody chose one. Updated in the commit: BUGS.md, FEATURES.md. To check:
nothing else says how either behaves.

### 2026-12-23, attacks on a server (alien-invasions.md section 10, rungs 5b to 5d)

What a person sees: in a shared world everybody sees the same attackers and can strike them together. A blow takes health
from an attacker for everybody; whoever strikes the last one has what it carried, and everybody who struck one that went
down is thanked. They bite too, and leave somebody who has died alone. In a drill the crew in bright tops can be seen and
marked. The yard's gun can be aimed by hand there, by one person at a time. One comes by itself while two or more people are on.
What an owner sees: "Start an attack" beside "Hold a drill" (both need somebody in the shared world, and Attacks in the
server's gameplay rules on Few or Normal; Drills only allows the drill). To have none by itself: `enough_on: 0` in
data/attacks/schedule.ron, or Attacks off or on Drills only. Updated in the commit: alien-invasions.md, creatures-and-combat.md (new 2.12),
FEATURES.md, STATUS.md. Left: docs/admin/SELF-HOSTING.md (a section like the air drill's), docs/user/, data/help/.
Chinese: the words that start `attack.gun_theirs`.

### 2026-12-23, a drill for everybody on a server (alien-invasions.md section 10, rung 5a)

What a person sees: in a shared world everybody has the same attack at the same moment: one alarm, one card, one door. Two
people can brace it together, each hurt crew member is treated by whoever gets there first, and whoever helped is thanked in
their own game.
What an owner sees: under Admin, a group "Attacks on the ship" with "See how things stand", "Hold a drill" (it needs
somebody in the shared world, and Attacks not Off in the server's gameplay rules) and "End it". Updated in the commit:
alien-invasions.md, FEATURES.md, STATUS.md. Left: docs/admin/SELF-HOSTING.md (a section like the air drill's), docs/user/
(where drills are explained), data/help/.

### 2026-12-23, films and live streams never flash more than once in a second (visual-effects.md, section 4)

What a person sees: a film that flashes quickly gets darker for a moment, on a wall screen, in the chat, on the Media page
and on the Watch page, and plays on. Settings, Audio, Videos says why and what is not held yet (patterns inside a film). On the website a
video that flashes is darker until it is calm, and a GIF that flashes stands still. The help pages on videos and on accessibility want a sentence each.

### 2026-12-23, every visual effect is a text file, and the game plays them (visual-effects.md)

This takes the place of the entry on the row of particle effects: the guide that one said to wait with is written, and its
fields are the ones below.

What a person sees: a lit campfire has flames, smoke, sparks, light and hot air over it. Welding, explosions, engines, exhaust,
healing, a level gained, coming back to life and every ability that can be used each have an effect. A teleporter with a
pair is a portal: its frame shows the place it leads to, and walking in takes you there. A line goes round the thing the use
key would work on, and round everything in reach while Tab is held. Settings, Graphics has three new controls: Effects (Full
or Light, each saying what it changes and costs), Look (eleven of them: cartoon, sketch, big pixels, painted, night view, heat
view and more) and the outline's switch. "GPU particles" is gone from there: all particles are on the graphics card. Nothing
flashes more than three times in a second, and Reduce motion turns off all bending and streaks.

In Developer mode only, the first street outside the home has a row with a stand for every effect, in three strengths: calm,
as it is and strong. Each sign gives the effect's name, how many particles it has and what it costs a frame. E at a stand
opens a panel that changes the effect while it runs, with Save (into its file, notes kept), Put back, "Try it on me" and "Change
these particles". Two portals stand on the street. The Dev page has a card that shows or hides the row, stops it, and takes you
to any effect. The effect you look at goes off first. The street holds 37 effects; as soon as there are more (six are on their
way for the alien invasions), the row comes in parts: the first stand by the gate, "More effects", shows the next one with the
use key, and so does **Show the next part** on the Dev page's card. The help page on the row says "every effect in the game at
once" and needs a sentence on that then.

New for modders, all read again while the game runs: `data/effects/` (one file an effect; its README says what every line means),
`data/effects/pictures/`, `data/effects_when.ron` (what starts which effect), `data/looks.ron`, `data/gui/effect_levels.json`,
`data/particles.ron` and `data/dev/effects_row.ron` (where the stands and the portals are).

The guide is `docs/user/creating/effects.md`, in the same commit. It teaches changing, making and starting an effect, with
`lasts_s`, `layers`, `still` (`AsItIs` or `Instead`), `from`, `color`, `tint` and `picture`. It leaves the rest to the README and
the notes in the files, and a longer guide could teach them, one example each: the lists of `effects_when.ron` (`burning`,
`building`, `running`, `working`, `moving`, `open` and `once`); `at_s`, `for_s` and `strength` (what happens when), `amount`, `size` and
`speed` of a Particles layer, `power` and `reach_m` of a Light, `form`, `grow`, `edge_color`, `lines`, `uneven` and `gone` of a
Surface, `to`, `jagged` and `beads` of a Beam, `kind` and `push` of a Bend; and in `particles.ron` `burst`, `gravity`, `drag`,
`swirl`, `bounce`, `covers`, `spin`, `soft_m` and `streak_stretch`. `power` will become `lumens` when the renderer's real light
units land, so leave teaching that one until then.

### 2026-12-22, a server's books: what it costs and what comes in, at /money

Left, and only this: `docs/outreach/for_funders_and_sponsors.md` ("The books, itemized") points at `/money` once
the operator has published his own figures, not before.

Updated in the commit: visual-effects.md, mirrors.md, FEATURES.md and the design docs that name particles.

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
   `docs/ai/builds.md` and `docs/ai/orchestrator.md`, and 2026-12-26 for `docs/ai/release.md` (42.1 KB
   to 37.5 KB; its first 11 KB are what every release needs). The stories and measurements are word for word
   at the end of `docs/history/gotcha-incidents.md`.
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

### 2026-12-25, people as real as the ship (docs/design/bodies-from-bones.md, character-animation.md, surface-finishes.md)

What a person sees, up close: hair shines by every lamp and in the shade, waves and ringlets are round, an afro and short
coils are made of small springs, and within about two metres hair and lashes are drawn hair by hair. Everybody has an iris of
their own with fibres and a dark rim, and the wet of the eye mirrors the room. People near you blink, look about, now and then
meet your eye, and their mouths move a little. Skin has pores and fine lines, and lips have creases. Hair shades the forehead,
a chin the neck, a collar the shirt. T-shirts, joggers and the business suit have folds. New setting: Settings > Graphics >
Single hairs (Off, Some, Full; Full as it ships).

- Done in the same change: bodies-from-bones.md, surface-finishes.md, near-shade.md, character-animation.md, FEATURES.md, the
  notes at the top of `hair.ron` and `characters.ron`, and the Chinese of the new words.
- Out of date: the player guide of the character page (eyes, hair), any list of the graphics settings, and pictures of people
  from before.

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
- **F9 leaves the body** (2026-12-26, docs/design/astral-projection.md): it no longer flies the body, which the Cheats page's Fly mode
  does; F9 ends that. Out of date: `docs/user/creating/ship-and-home.md` ("**F9** flies", twice), `docs/user/skills/floating_and_boats.md`,
  `heating_a_home_safely.md` and `navigating_without_instruments.md` (they quote "[F9 to hover]" and "[F9 to fly]" from the line under the
  compass, which reads "FLY x1 - gravity on [F9 to walk]" and "WALK x1 (fly mode off)" now, and say to press F9 twice: once is enough).
- **Snow has depth** (2026-12-26, docs/design/snow.md): on a planet, snow deeper than 3 cm is a surface you stand in, with a hole at every
  step (`data/weather/snow.ron`, Settings > Graphics > Surface marks above "Simplified"). A user page about cold weather or about modding the
  weather may name it; the glossary has no word for it yet.
- **Colored glass over the town avenues** (2026-12-26, docs/design/surface-marks.md, "Colored glass over the avenues"): on wires from lamp to
  lamp, with colored light on the paving by day and lantern light after dark. A user page about the ship's towns or about modding the streets
  may name it (`strings` in `data/marks/living.ron`).
- **Paintings on the walls** (2026-12-26, docs/design/home-grid.md, "Murals"): eight paintings on the halls' and some homes' outside walls,
  strokes in `data/art/murals.ron`. A user page about modding the ship's look may show how to add one's own painting.
- `docs/user/creating/weather-and-climate.md` (2026-12-26, evening): how often each weather comes by season is now `data/weather/seasons.ron`, with
  the two sets `Show` and `Real`; add its row to the table of files. In `region_kinds.ron` the part `aurora` also says how far the ring of northern
  lights is from the magnetic pole (`ring_deg`), how high and how pink they are; a planet's file may name its `magnetic_pole_deg`. For a page about
  the sky: northern lights can be seen from Silverdale, London and Berlin on every clear night, which is the game's and not the real world's.
  (2026-12-27: `aurora` has `from_space` too, how bright the ring is at least for somebody far out in space.)
- **A cloud of stars, with sliders** (2026-12-28, docs/design/visual-effects.md, "A smoke with a shape"): F5 leaves your body as a dark cloud full of
  stars and opens a panel that changes how it looks while you fly. A user page about leaving your body may name the key (`cloud_sliders`), and one
  about modding effects the lines `cloud`, `billows`, `glow` and `moves` (`data/effects/README.md` has them all), and `data/cloud_dice.ron`, from which "Surprise me" deals.
- **Snow caps** (2026-12-27, docs/design/snow.md): the same page's table of files gets `data/weather/lasting_snow.ron`, where snow lies for weeks
  on mountains and winter plains. A user page about the Earth may say that it is worked out from thirty years of measured air and rain.
- **Turkish has begun** (2026-12-28, pull request 211 by hamitarsln, the first translation from outside): the language list has a sixth entry,
  Türkçe, with 238 lines (the menus and the first choice of a language). `docs/FEATURES.md` (languages), `docs/ROADMAP.md` ("Localization in
  5 languages") and `docs/design/how-to.md` ("the app's five languages") still say five.
- **Spanish is almost whole** (2026-12-28, pull requests 143 and 148 to 180): 98% of the lines and all 167 guides. Still missing: 431 lines written
  after 25 December and 22 whose English changed (`node scripts/i18n-translate.js status es --list`). `docs/FEATURES.md` (languages) still says 12,400
  of 41,700. An example address in the Spanish, tusitio.com, belongs to somebody: example.com is the safe one.
- 2026-12-28, /hi is new (web/pages/hi.html, `hi_page.*` in data/i18n/en.json, 41 new words): it needs translating in every language that is in the app; the outreach texts and printed-card notes that call /hi "one short growing guide" are out of date. The question mark in System's column has "Help" under it and moving colours, and the website's bars show the sky (navigation-redesign.md 13.34): the guides to the menu may say so.

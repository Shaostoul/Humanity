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

### 2026-12-23, first aid and mental health in Chinese, and the numbers for where you are

What a person sees: the guides First Aid Until Help Arrives and Mental Health Under Strain are in Chinese, and
both now have, in English too, a table of the numbers to call in Hong Kong, Macao, mainland China, Singapore,
Taiwan and the United States (ambulance, fire, police, poison, crisis line). American numbers say that they are
American. Updated in the commit: both guides and their Library copies, words-i18n.md section 10, FEATURES.md, the
finding 2026-12-23-emergency-and-crisis-lines.md. Out of date: the other guides that name 911, 988 or Poison Help
without saying they are American numbers (how_your_body_works.md, bleeding_and_wounds.md, floating_and_boats.md
and more: grep `docs/user/skills/` for 911), and `data/safety/outside_help.json`, which has none of the five places.

### 2026-12-22, drills (alien invasions rung 3c, alien-invasions.md section 10)

What a person sees: after five hours played the ship holds a drill at the mall's goods door. Crew in bright
yellow-green tops play the raiders. A blow either way only marks somebody out, and when it is over nothing is
changed. Settings > Gameplay > Attacks has a new level between Off and Few, Drills only, and a button, Hold a
drill now, which works aboard the ship in a person's own world. Updated in the commit: alien-invasions.md,
creatures-and-combat.md (new 2.9), FEATURES.md, STATUS.md, the modder guide creatures.md and its Library copy.
Out of date: the help topic for Settings > Gameplay, and any page that lists the Attacks levels.

### 2026-12-22, the crew who are hurt in an attack (alien invasions rung 3b, alien-invasions.md section 10)

What a person sees: when the mall's goods door gives, up to three of the crew are hurt and sit at a table in
the food hall, each with a ring saying what is wrong. Standing by one and pressing the Use key (E) once gives
first aid: one go at Forgiving, or at Realistic the steps for bleeding, a bite or a broken arm, each with its
reason. It pays 5 CR a person and trains first aid. The ship's medics see to the rest within the hour and
nobody dies. The words of Settings > Gameplay > Fighting now say it decides this too. Updated in the
commit: alien-invasions.md, creatures-and-combat.md, FEATURES.md, STATUS.md, the modder guide creatures.md and
its Library copy. Out of date: first_aid_until_help_arrives.md's part on what the game has of first aid (its section
"How the game models it"), any list of ways to earn CR, and any list of what trains first aid.

### 2026-12-22, bracing and mending the door in an attack (alien invasions rung 3a, alien-invasions.md section 10)

What a person sees: while something is trying to get into the mall's goods door, standing inside it and
pressing the Use key (E) once sets a steel brace across it, and goes on with the next until they step away.
A door that was broken can be mended the same way, sooner than the crew's hour. Settings > Gameplay has a new
row, Fighting: Forgiving (one patch) or Realistic (clean, fit, weld, test, each with its reason). When an
attack is over, anybody who set braces or stopped attackers is thanked and paid 25 CR; mending pays 15 CR.
Updated in the commit: alien-invasions.md, creatures-and-combat.md, FEATURES.md, STATUS.md, the
modder guide creatures.md and its Library copy. Out of date: the help topic for Settings > Gameplay, any list
of ways to earn CR, and any list of what trains construction, repair and welding.

### 2026-12-22, a server's books: what it costs and what comes in, at /money

What a person sees: the Donate page has a Money part, with an address of its own (`/money`). A server's owner writes
down what running the server costs, what comes in and every payment, in Server Settings > ADMIN > The server's books
(the app and the website), sees the page as others will, and publishes it signed with their own key. A published line
stays; a correction is marked beside it. A book about a coin is kept apart from the server's money. It replaced Funding
figures, in the app and in the web chat's Game Admin window. Updated in the commit: `money-page.md`, `live-funding.md`,
`funding.md`, `server-settings-page.md`, `FEATURES.md`, `PAGES.md`, `SELF-HOSTING.md`, `storage.md`,
`storage-architecture.md`, `cryptography.md`. Left: `docs/STATUS.md`; the in-app help and the how-tos (how an owner
publishes the books, what the Money part shows); the glossary ("book", "holding", if they are marked); and
`docs/outreach/for_funders_and_sponsors.md` ("The books, itemized"), which points at `/money` once the operator has
published his own figures, not before.

One word changed with it (operator, 2026-12-23: "Let's go with tips"): what people give him through Patreon, GitHub
Sponsors, PayPal, Cash App or an address is a **tip**, not a gift, a donation or a sponsorship. The page keeps its name,
Donate, and a charity is still donated to. Changed in the commit: the Donate page, Settings > Account > Addresses for
tips, `funding.md`, `settings-page.md`. Still saying gift or donation for it: `docs/outreach/for_funders_and_sponsors.md`
("The mechanics, stated plainly", which has a Library copy), the other pages of `docs/outreach/` and `docs/website/` that
name his Patreon, the rest of `funding.md`, and code comments in `src/config.rs`, `src/gui/loaders.rs` and
`src/engine/frame_tail.rs` ("donation address").

### 2026-12-22, a danger is understood in many words (BUG-694, front-door.md section 7.4)

What a person sees: the guide searches understand most ways of writing that someone is in danger, first aid first. For
modders: a line of `alone` in `data/front_door/search_words.json` may use `...`, `a/b` and `someone`. Updated in the commit:
front-door.md, BUGS.md. To check: a modder guide that describes `search_words.json`, if there is one.

### 2026-12-22, a phone's footer tab leaves the page alone (web-native-parity.md)

What a person sees: on a phone the small tab with the up arrow, which opens the site's footer, stands at the right end of
the yellow warning strip on every page, where it was in the middle, over the page (with the strip muted: the bottom right
corner). The chat's message box stands lower for it. Updated in the commit: web-native-parity.md, phone-tester-path.md. To
check: pictures of the website on a phone.

### 2026-12-22, "The washing machine is a real 3D model, and metal shines" (blender-models.md rung 1)

What a person sees: a white washing machine with a chrome door ring stands in the wet corner instead of a
grey box. Metal and glossy parts of any machine or piece of furniture whose file says how rough and how
metal it is (the faucet, the kettle, the tool chest) now mirror the room round them and its ceiling
lights. No new setting: Settings > Graphics > Furniture detail still picks Full, Simple or Boxes. The
model was made by a script that runs Blender (`just blender-models`); players never need Blender.
Updated in the commit: blender-models.md (new), room-gi.md, lighting.md, materials-and-pipelines.md,
renderer-roadmap.md, simready-props.md, hot-reload.md, adding-shaders.md, adding-3d-models.md,
model-pipeline.md, FEATURES.md, the modder guide 3d-model.md and its Library copy. To check: any page that calls the machines in a home
plain boxes.

### 2026-12-22, a person in danger decides what a search shows (BUG-692, front-door.md section 7.4)

What a person sees: typing that someone wants to die, is not breathing, is bleeding badly or took too many pills, in any
sentence, shows the guide that helps first, in every guide search of the website and the app. Hurt people and sick animals
find their guides too. Later the same day in Chinese as well, 14 kinds of danger, tried on what two readers wrote. Updated
in the commits: front-door.md, translations.md, FEATURES.md, BUGS.md. To check: nothing else describes the search's words.

### 2026-12-22, everything else is made at home too, and spinning gives thread

What a person sees: clothes, bags, blankets, power tools, lamps, kitchen things, instruments, books and paper are in
Crafting as "Make ...", each at the machine that really makes it (sewing machine, loom, electronics bench, kiln,
anvil or workbench). The dock printer builds the rest of the vehicles. An item no home makes says why on its card, and
the trading post sells it: six medicines, blood, garden insects and gunpowder, fourteen in all. The refinery gives salt,
lye and potassium bicarbonate as well as metal; toothpaste and slug bait are mixed at the chemistry set; Canned Food is
a pint of chili (Can Chili, with the pressure canner), no longer a tin. Fiber Bundles are gone: Fiber is counted by weight, Spin Thread gives Thread, and Weave Cloth takes Thread. Wool can
be carded into fiber. For modders: `put_together.ron` has `stations` and a line may name its `station`;
`made_how.ron` marks a way `not_made`; `forms.ron` has `whole` and `soft`. Updated in the commit: `ore-to-parts.md`,
`FEATURES.md`, `recipe.md`, `skills.md`, `tuning-numbers.md`, `modding-basics.md`, `making_a_tool.md`,
`fibre_cord_and_textiles.md`. Out of date: any other guide or help topic that says a thing can only be bought or found.

### 2026-12-22, the homepage's eight buttons have a heading (front-door.md section 2)

What a person sees: the eight buttons under the seven choices stand under "Or go straight to", with more room over it.
Updated in the commit: front-door.md, FEATURES.md, the Chinese words. To check: nothing else names them.

### 2026-12-22, "The searches read plain words" (BUG-689, front-door.md section 7.4)

What a person sees: "my basil is dying", "yellow leaves" or "bugs on my plants" now finds the right guide, in the
homepage's search, the Library and the How-to page, on the website and in the desktop app. Any plant's name from
`data/plants.csv` works, in the person's language too. A Library result opens at the section that answers the most.
Grow food under "What brought you here?" has a second line, "What is wrong with my plant?". For whoever writes a
Library document: `search` in `data/library/catalog.json` says what it answers, in the words people type. Updated in
the commit: front-door.md, how-to.md, words-i18n.md, translations.md, words-and-docs.md, FEATURES.md, BUGS.md. Out of
date: the help topics for the Library and the How-to page, where they say how to search. The other guides could use
`search` lines of their own (only the six on growing food have them). Later the same day: Chinese has the three
new lines, rows for what is wrong with a plant, and examples of its own; and "I want to die", "depressed" and "I am
sick" lead to the guides about people first, in both languages (BUG-690).

### 2026-12-22, "One reactor for every 500 homes" (mothership-master-plan.md 1.24)

What a person sees: Colony's card "The colony's power" used to say the whole ship ran on one 30 MW reactor. It now says there is
one for every 500 homes, what kind, and how many this ship has: 70, 2,100 MW in all. Its Yard card says the yard runs on
sunlight from its mirror, not on reactors. New for modders: `homes_a_reactor` in `data/ship_power.ron`. Nothing
changed in what a home draws. Updated in the commit: mothership-master-plan.md, ship-life-support.md,
closed-loop-test.md, FEATURES.md, tuning-numbers.md. Out of date: the glossary's "Ship's Reactor", the help topic for Colony if it
says "the reactor". Chinese: `colony.power_plant`,
`colony.power_plant_count`, `yard.limit_power`.

### 2026-12-22, the homepage's seven choices show at once (front-door.md section 7.3)

What a person sees: "What brought you here?" and its seven choices stand under the search on the homepage, where the
button "New here? Start here" was. One press shows the answer, on the same page. On a phone the choices are their
names, two across. https://united-humanity.us/#start still leads there. Updated in the commit: front-door.md,
navigation.md, web-native-parity.md, FEATURES.md, PAGES.md. To check: any guide, post draft or picture that tells
people to press "Start here" on the homepage. Chinese: `front_door.start` and `start_hint` are gone, `start_intro`
and `start_change_hint` are shorter, their Chinese read by the Chinese lane.

### 2026-12-22, "A pixel asks only the lamps that can reach it" (BUG-685)

- The lamps' box (BUG-631) is cut into slices that list their lamps, so a lit street or room costs what its own lamps do. No light changes and there is no new setting.
- Settings, Graphics, "Tiled light lists" is unchanged: it is still what lets a scene hold more than 256 lamps. It no longer saves time in a scene of fewer.
- `docs/FEATURES.md` and the lighting docs, where they say that every pixel asks every lamp.

### 2026-12-22, a server can serve the website itself, calls included (BUG-682, BUG-684)

From a `client/` folder, with no nginx. Its menu links gave the front page, and its pages were forbidden the
microphone and the camera. Updated in the commit: BUGS.md, SELF-HOSTING.md. To check: tor-onion-service.md (`client/`).

### 2026-12-22, "The first attack on the ship" (alien invasions rung 2, alien-invasions.md section 10)

What a person sees: Settings > Gameplay has a new row, Attacks (Off, Few, Normal; Few at first). After ten
hours played, now and then a card at the top of the screen warns that something is moving inside a crate in
the mall's yard. Ten minutes later hive drones come out, break the provisions market's goods door, eat and
leave. A ring shows the door and its distance. Nobody has to go, a home is never the target, and it ends by
itself. An amber lamp hangs over the door during the warning and a red one after it. The crew mend the door
an hour of play later. The Cheats page has an Attacks card that starts one now. In your own world only.
Updated in the commit: alien-invasions.md, creatures-and-combat.md, dev-ipc.md, FEATURES.md, STATUS.md, the
modder guide creatures.md and its Library copy. Out of date: the help topic for Settings > Gameplay, the help
topic for the Cheats page, and any page that says nothing attacks the ship.

### 2026-12-22, a one-to-one call outlives a server restart (BUG-679)

It ended whenever the chat connection dropped. Updated in the commit: BUGS.md, calls-and-voice-rooms.md (2.5),
blocking-and-safe-mode.md. To check: any guide for server owners that says a restart ends the calls going on.

### 2026-12-22, a one-to-one call outlives a short drop (BUG-678)

It ended at the first one. Now both apps say "The connection was lost. Connecting again…", try for 30 seconds,
and then end the call in words. Updated in the commit: BUGS.md, calls-and-voice-rooms.md, blocking-and-safe-mode.md.
To check: any guide to calls that says what a lost connection does. Chinese: `calls.connecting_again`.

### 2026-12-22, "A holed ring loses its air, and its spare air makes it up" (ship-life-support.md section 13, rung 3)

What a person sees: in a shared world whose owner starts a drill, Colony's card "The ship's air" says which hangar
hall or strip is holed, how much air goes out an hour, the pressure, the spare air left, and how many days until the
air is too thin. New admin actions: "Make a hole in the ship" and "Patch a hole in the ship". New for modders:
`spare_air` and `act_o2_kpa` in `data/ship/air.ron`. Updated in the commit: ship-life-support.md, FEATURES.md,
SELF-HOSTING.md, tuning-numbers.md. Out of date: any list of the admin actions.

### 2026-12-22, the corners' icons down the sides, and a language button (navigation-redesign.md 13.24 and 13.25)

- **What changed**: in the four corners each part's pages are icons in a column down (or up) the side of the window from its corner, not a row in the bar; the bars hold the corners, the clock, Back and Forward, the WIP badge, the door and the chat. Resting on an icon shows its name in bold, then what it does, on one line beside it. A button for the language is the first icon under System, in the app and on the website; on a phone it is at the right end of the Menu page's heading. Its list is every language by its own name, and a choice keeps the page. For modders `icon_height` replaces `rows_up_to` in `data/gui/navigation.json`.
- **Out of date**: `docs/user/creating/translations.md` step 5 names only Settings for choosing a language; any guide or help topic that tells a person how to change the language (say the button first, Settings second), or that says a page's button is "in the bar", "along the top" or "beside" its corner.

### 2026-12-22, a mute covers voice, calls, edits and reactions (BUG-676)

It covered only new lines and direct messages. Updated in the commit: BUGS.md, chat-access.md, the glossary's "Mute" and
the moderators' two texts. To check: the Rules page and any guide for moderators that says what a mute does. For
Chinese: `server_settings.page.muted_intro`, `report.decision.mute_tip` and the glossary's Mute.

### 2026-12-22, a data file broken while the game runs is one message (BUG-675)

It was three, and they disagreed. Updated in the commit: BUGS.md, hot-reload.md. Out of date: nothing known; a modder's
guide that shows the message should read "The game could not use <file>, line <n>, so it keeps what it had."

### 2026-12-22, the Wallet's history shows eight transactions (BUG-674)

It showed ten, of which one or more always came without its amount. Updated in the commit: BUGS.md, wallet.md. To check:
a guide that says how many the website's Wallet shows.

### 2026-12-22, a view of the Moon's ground names its day (BUG-666)

For developers only: showcase `sky_date` (`YYYY-MM-DD` or `auto`) holds the sky at a day, and a vantage of the ground on
another world must name one. Updated in the commit: BUGS.md, frame-loop.md, visual-and-perf-sweeps.md. Out of date:
nothing known.

### 2026-12-22, weapons, armor and ammunition are made at home

What a person sees: every weapon, piece of armor and round has a recipe. One of a single metal or plastic is on a
printer's list like a hammer; one of several materials is "Make ..." at the workbench (Crafting, Assembly),
taking beads, or printed parts with Machine speed on Realistic. A new table, `data/printing/put_together.ron`, says what
each is made of by share of its weight. Crafting's search also finds things by kind, material, station and skill.
What was cast in lead is iron now, in its name and weight too, because space rock holds almost no lead.
"Brew Healing Potion" and "Build Wood Wall Panel" are gone: they made a medkit and a door.
Updated in the commit: `ore-to-parts.md`, `FEATURES.md`, `STATUS.md`, `recipe.md`, `tuning-numbers.md`, `modding-basics.md`,
`making_a_tool.md`. Out of date: any other guide or help topic that says how a weapon or armor is come by.
These are game items: a guide never says how a real gun or round is made.

### 2026-12-22, "Holes in a hull, and air judged by its oxygen's own pressure" (ship-life-support.md section 13, rungs 1 and 2)

What a person sees: nothing new yet, because nothing in the game makes a hole. Behind it, a hall with a hole
loses its air as fast as the real sums say while its ring's air feeds it, and whoever stands there breathes
that air. Thin air now harms by how much oxygen reaches the lungs: in a vacuum a person can think for 5 seconds
in the Realistic level and 20 in the simplified one. New for modders: `data/ship/parts.ron`, and more in
`data/medical/bad_air.ron`. Updated in the commit: ship-life-support.md, artificial-planet.md,
construction-architecture.md, headless-sim-runner.md, FEATURES.md, and the modder guides modding-basics.md,
tuning-numbers.md and ship-and-home.md with their Library copies. Out of date: the glossary has no card for
"flap" or "refuge" in this sense.

### 2026-12-22, "Which farm animals can live together, and the ring's herds as counts" (ship-animals.md, rungs 1 and 2)

What a person sees: starting animals a modder writes into one room are left out, with the reason said in
the game, when the two kinds may not share it. The ring's air now counts 440 sheep, 60 goats and 40 cows a
ring; nobody can see them yet. New for modders: `data/livestock/sharing.ron` and `data/ship/animal_sections.ron`.
Updated in the commit: ship-animals.md, ship-life-support.md, FEATURES.md, and the modder guides creatures.md,
modding-basics.md and tuning-numbers.md with their Library copies. Out of date: the skill guide
`docs/user/skills/chickens_and_eggs.md` could say which animals not to keep with hens, from the same table.

### 2026-12-22, "The refuge holds its own air, and the home loses its with the ship" (ship-life-support.md 13.9)

What a person sees: when a hole takes the air of their ring, or of the strip under their home, the house and the pod
lose theirs too, and a notice says so and where their refuge is. The refuge's door does not open while the air pushes on
one side: E turns its valve first, and its gauge, canisters and oxygen bottle show live figures. New for modders:
`data/ship/refuge.ron`. Updated in the commit: ship-life-support.md, FEATURES.md, and the modder guides ship-and-home.md,
modding-basics.md and tuning-numbers.md with their Library copies. Out of date: no player guide says what to do when
the ship loses its air (go down the lift, shut yourself in the refuge, turn the valve before you leave), and the glossary
has no card for "refuge".

### 2026-12-22, "The gene vault's data" (gene-vault.md rung 2)

What a person sees: nothing yet. Every plant and animal in the game's files now has an answer to how it is kept
asleep and what it needs to live again (`data/ship/gene_vault.ron`). Updated in the commit: gene-vault.md,
FEATURES.md, modding-basics.md, tuning-numbers.md. Out of date: nothing known.

### 2026-12-22, "The ship's deck opens over a lift's shaft"

What a person sees: looking up a home lift's shaft from the pod, the shaft goes up to the house's floor;
the ship's deck used to lie across it 5 m lower, as a sheet of steel. Updated in the commit: ship-geometry.md
section 9, ship-generator.md, home-grid.md, FEATURES.md, the guide docs/user/creating/ship-and-home.md. Out
of date: nothing else known.

### 2026-12-22, "You no longer hit a creature through a wall" (BUG-665, BUG-667)

What a person sees: a creature behind a wall, a window or a shut door is no longer offered ("F swings",
"[E] collect") and cannot be hit, from either side; a low fence can still be reached over. An ability
now measures its range from where you stand, not from where you last appeared. Updated in the commit:
BUGS.md, creatures-and-combat.md. Out of date: nothing known.

### 2026-12-22, a data file the game cannot read (BUG-673)

- **What changed**: a data file with a typo, or one newer than the app, no longer leaves its things
  out of the game (one had emptied a home). The game uses its own copy of the file, a message at the
  corner of the screen names the file, the line and what is wrong, and Settings > Data lists it. A
  file the game has no copy of (a mod's own, a character's) is said as missing.
- **Already fixed with it**: `docs/user/creating/modding-basics.md` (section 4),
  `docs/user/creating/characters.md`, `docs/design/infinite-of-x.md`,
  `docs/design/data-folder-updates.md`.
- **To check**: the other guides in `docs/user/creating/` that say what happens "if you break it" for
  the machines, the gardens, the rooms, the credits or the drives (they came back empty before), and
  `docs/FEATURES.md`'s lines on the data folder and hot reload.

### 2026-12-22, the Wallet's history on a slow day (BUG-672)

What a person sees on united-humanity.us/wallet: when Solana is slow, the history still lists its rows; one whose
amount did not come in time says "Not loaded", and a "Try again" button asks once more. Updated in the commit:
BUGS.md, wallet.md. Out of date: nothing known.

### 2026-12-22, Chinese: rows that end where they should, and a translator told where a line sits

What a person sees: in the desktop app a row of Chinese no longer ends on an opening quotation mark or starts
with a name's dot or a slash; the example home's metals have Chinese names on the website; the story, quest and
first-run words read more naturally in Chinese. For whoever adds a language: `data/i18n/translating/areas.json`
(who reads each part of the app, in what mood), `voice` in a terms file, and what each line is, printed in every
batch. Updated in the commit: words-i18n.md section 9, translations.md and its Library copy, FEATURES.md,
vendor/README.md, the scan docs/reference/research/2026-12-22-chinese-localisation/. Out of date: nothing known.
Later the same day, from reading the desktop pages in Chinese: the space around a filled-in name or number follows
what fills it, in both apps, and a vendor's receipt says in one sentence what went home by the freight door.

### 2026-12-22, names in any alphabet

What a person sees: a name may be written in any alphabet (小明, محمد, Ада), one alphabet a name, up to 24
characters. One that mixes two, or could be taken for a name somebody else has on that server (by letters that look the
same, or one accent away: José beside Jose), is refused with the reason and that name, on both apps. `@name` works for names holding a `-`, in push messages too, and beside Chinese or Japanese
words written with no spaces. In the game a character's own name shows unless it passes for somebody else's. On the website an Arabic
or Hebrew message now reads from the right.
Updated in the commit: FEATURES.md, names.md, accounts-on-a-server.md, hide-and-keep.md, onboarding.md. Out of
date: any user guide or help text that says a name is A to Z (none found by a search for it).

### 2026-12-22, "The light in the shade on the ship's deck" (ship generator rung 3f)

What a person sees: at noon the neighbours' house fronts, garden walls and the undersides of their
eaves are lit by the grass below them and the ring's far side overhead, where they were near black;
at Full the ship's light casts shadows out to 128 m instead of 16. Updated in the commit:
ship-generator.md section 9 (3f), room-gi.md section 5, FEATURES.md, the Settings hint for Room light
shadows. The new pass has a name on the Performance page and under the shadow settings. Out of date: any
picture of the ship's deck taken before today, and the Chinese of the Room light shadows hint
(`graphics.local_shadows_hint`) with the new `graphics.pass.shadow_wide`.

### 2026-12-22, "One attacker that behaves" (alien invasions rung 1, alien-invasions.md section 10)

What a person sees: on the Cheats page, above the list of creatures, a new switch "Spawn as an
attacker". A creature spawned with it on comes after you, round walls and furniture and through open
doors; a shut door keeps it out, and the home's automatic doors do not open for it. Every hunting
creature stops in front of who it bites, moves at its species' own speed, never faster than you can run, and bites from about
1.3 m away, not 5 m, and never through a wall. No attack happens by itself yet. Updated in the
commit: alien-invasions.md, creatures-and-combat.md, dev-ipc.md, FEATURES.md, STATUS.md, the modder
guide creatures.md and its Library copy. Out of date: the help topic for the Cheats page may want the
switch, and the note in `data/entities/wild_spawns.ron` saying the
wolves wait for walls (they now wait only for the home being a safe zone).

### 2026-12-22, "The website's Wallet reaches Solana" (BUG-636)

What a person sees on united-humanity.us/wallet: balances, history (Sent or Received, how much, with whom),
stakes, NFT names and a QR code, none of which worked before. The Send tab sends SOL and USDC only where the
server's owner has turned payments on (`wallet_payments`, off at first), and otherwise says why not. The Swap
form is gone, with the reason (Jupiter's terms). A payment left behind by a closed page is looked for when it is
opened again. A server's owner sees two new switches in
`data/server-config.json`, `wallet` and `wallet_payments`. Updated in the commit: BUGS.md, wallet.md, FEATURES.md,
privacy-notice.md, SELF-HOSTING.md, in-app-ops.md, the two findings, the Wallet Guide (data/wallet/guide.json:
its section 7 is now about tokens, and its Chinese is gone until it is translated again). Out of date: nothing
known.

### 2026-12-22, voice rooms: who may be in one, and a lost connection made again (BUG-659, BUG-660)

What a person sees: whoever may read a channel may be in its voice room, and someone who loses that is taken out
and told why (servers from v0.1596.0 on). In the desktop app, a voice connection lost while both people are still
in the room is made again by itself, as on the website. Updated in the commits: BUGS.md, chat-access.md,
blocking-and-safe-mode.md, calls-and-voice-rooms.md. Out of date: nothing known.

### 2026-12-22, "Identity backed up" only when it is (BUG-618)

What a person sees: the website's Settings, Security says which backup there is (a file, the 24 words)
and no longer turns green for a password vault or a reminder waved away; under the shown words stands "I
have saved these words". Updated in the commit: BUGS.md, unlock-and-recovery-phrase-ui.md. Out of date:
nothing known.

### 2026-12-22, "The ship's surfaces no longer ask every lamp about every pixel" (BUG-631)

What a person sees: the same picture, drawn in about half the time at home on the ship (the graphics card's work a frame, down from 27 to 36 ms to 11 to 19).
Updated in the commit: BUGS.md, frame-cost-arc.md, ship-generator.md's costs. Out of date: nothing
known.

### 2026-12-22, "The underside's ways: fire walls, roads, lanes, the round tram line, the edge wall's lifts" (ship generator, home-grid.md 12.5 to 12.9)

What a person sees: on the Maps page's ship lineup, five new parts named on the underside and at the
rings' hub ends. Nothing of them can be walked or driven yet. New for modders: `gen_rules.ron`'s
`underside_ways`. Updated in the commit: ship-generator.md, home-grid.md sections 12.7 and 14,
FEATURES.md, the modder guide ship-and-home.md and its Library copy. Out of date: nothing known.

### 2026-12-22, Colony's new cards in the menu's hint

Colony shows two more cards with the mothership chosen, **The ship's air** and **The yard**. The guides
and the help are done (2026-12-22). Left: the menu's own line for the page, `colony_hint` in
`data/i18n/en.json`, names the power, the captain, the crew and the hangars but neither of these. The line
is written into `web/shared/shell.js` too, so it goes with that file's next change: `gen-i18n.js`,
`gen-navigation.js` and `gen-every-page.js`, then a new `?v=` for shell.js on every page.

### 2026-12-22, "Hours in stuffy or thin air tell on a person"

A headache, tiredness, a short breath and a light head, slowly, in the Realistic level of Settings >
Gameplay > Ship life support; only a warning in Station-supplied, the default. Out of date, and both are
medical wording, so they want a careful reader:
- docs/design/body-and-health.md: its list of what the body can feel lacks the four new effects
  (`air_headache`, `air_tiredness`, `short_of_breath`, `thin_air` in data/status_effects.csv);
- docs/user/: no guide says what too much carbon dioxide or too little oxygen does to a person. The sources
  are in docs/design/ship-life-support.md 12.6 and 12.12.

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

Third part (2026-12-22, GitHub #95 and #96): the website's menu, footer and keyboard help are Chinese,
the Library's Chinese documents are served, the first run's screens and the notices the simulation
makes (wounds, illness, machines, storage) are said by key. The footer's link reads "Take the tour",
as Settings names it; it was "Take Tour". Updated in the commit: words-i18n.md (joining sentences,
text without spaces), FEATURES.md, navigation-redesign.md, ui-navigation-map.md. To update: a guide
that quotes "Take Tour", if any (none found under docs/user/).

Fourth part (2026-12-22): the Library's Things lists say their kinds, units and stages in words, in English
too ("Root fill" for "root_fill"), and in Chinese their names on the website; a plant's stage in the garden,
the door styles in the build editor ("Swing" for "swing"), the Studio's platform and chat-corner choices and
the craft panel's station ("Stove", where it showed "stove_0") are words as well. The home plan's
arithmetic and assumptions are Chinese. Updated in the commit: words-i18n.md (brackets, labels, keys made
from an id), library-catalog.md, FEATURES.md. To update: none found.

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
"used good" reads "used, good"), the website's Market included. To update: a guide with an
old name in a picture or a sentence, if any. The translators' list of English lines in the data that
look wrong (food safety, chemistry, growing, recipe products) goes to the operator in their report.

Third part (2026-12-22): the website's pages that still showed English lists in Chinese no longer do
(the Laws page's 188 summaries, in the app too; the front page's search, How-to, Library, Maps, Files, Avatar, Your home, Colony, the wallet guide). In
English too, the website's recipe book now names things as the item table does ("Raw Clay", not "Clay
Raw"). To update: none found. The wallet guide's English (`data/wallet/guide.json`) was then
corrected, with the other lines in `docs/reference/findings/2026-12-22-wallet-laws-and-sky-wording.md`:
their translations are out of date until done again.

Fourth part (2026-12-22, GitHub #95): the website serves the Library's Chinese documents, which had shown
in English there, and a document shown in English to a reader of another language says why under its
title, in the app too. To update: none found.

Fifth part (2026-12-22, GitHub #104): `node scripts/i18n-translate.js check` reads the longer texts too, and
refuses a document holding a line left over from an answer file; a batch with a document in it gives every
line in one form. Updated in the commit: words-i18n.md, the modder guide translations.md. To update: none.

Two of the app's own sentences were false about someone's safety, corrected and then fixed (BUGS.md,
BUG-621 and BUG-622): the website's "Protect Key" (a readable copy of the key stayed in the browser
until 2026-12-22) and the Studio's Go Live (it always sends the whole window to the HumanityOS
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
- The how-tos (their review hash means each change needs its second reader again):
  `change_furnace_filter`'s two "Stop and call" lines say only "call 911"; `test_jar_seals` gives
  "each 1,000 feet higher" and `boil_water_safe` 6,500 feet and 1 quart with no metric beside them.
- "Messages are end-to-end encrypted" (the protected setup's and the warnings' screens,
  `data/gui/safety_presets.json`, `docs/design/blocking-and-safe-mode.md`) is too broad: direct and
  group messages are, channels are not.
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

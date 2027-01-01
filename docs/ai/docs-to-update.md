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

### 2026-12-31, the needle that points home on the Maps page (branch claude/home-needle)
- The Galaxy view draws the fleet's way to the next star, from `data/fleet/voyage.json`, with its words in the corner.
- While Earth is out of the picture in the Solar System or Galaxy view, a small needle at the map's edge points to it, with the distance and how long
  light takes. A press goes there. App and website.
- Docs: `docs/user/` on the Maps page, `docs/user/every-page.md`.

### 2026-12-31, weapons, armor and saved sets on Avatar (branch claude/avatar-gear)
- Avatar's Equipment now also says what your clothes and armor keep off you, lists the weapons in your backpack (Hold takes one in your hand) and your
  ammunition, and keeps **saved sets**: put on what belongs together, type a name, Save; "Put on" changes into it with one press, out of the backpack.
- Docs: `docs/user/` on what you wear and on fighting, `docs/user/every-page.md`.

### 2026-12-31, a pillar over your own home (branch claude/home-pillar)
- While you stand at a town square, and for as long as "Take me home" or "Guide me" leads you home, a tall pillar of glowing smoke stands over your own
  home, which nobody but you sees. It is gone once you are there. Its look: `data/effects/home_pillar.ron`; when it stands: the `pillar` line of
  `data/ship/floor_map.ron`.
- Docs: `docs/user/` on finding your way home, `docs/FEATURES.md` (Maps, Your home).

### 2026-12-31, the Game page (branch claude/game-page)
- **A page of its own for every place you can play in**, opened by the Game corner: the world you were in last large with Continue (or Start), up to
  three lines of what waits for you there, and the other places as cards (your own worlds, one you can still make, your servers, a friend's server by
  its address). The gear on a card shows its rules, and on the server you are connected to where you live. On the website: `/game`.
- **Avatar holds only you**: its "Enter the world" and the world's name are gone from it, and "Choose who and where" reads "New character or look". The
  character picker asks only who; its bar still says where they go.
- **The corner opens it** (branch claude/game-corner): Avatar is the first icon above the corner, and the planned Worlds and Servers pages are
  gone from the menu. For the Claude Duet: new or changed `realm.play_hint`, `realm.play_corner_hint`, and the page's own `nav.game_hint`.
- Docs: docs/STATUS.md. Done in the same change: getting-started.md, every-page.md, creating/characters.md, skills/how_your_body_works.md, the designs. data/help and the how-tos are done.

### 2026-12-31, the way home, and a home that is shut to you (branch claude/take-me-home)

- **"Take me home"** stands at the top of the pages Home and Game while you are in a world where you have a home: one press goes into the
  world and leads you to your own front door, with the ring and the line on the floor that "Guide me" on the Map has, by lift and tram too.
  The same button then reads "Stop showing the way". A guest has no such button.
- **Stood outside a home that is shut to you**, you read why in big words over the middle of the screen: "This home is shut", "Your visit is over" or
  "You were shown out", each with what you can do.
- Docs: `docs/user/` on finding your way and on visiting, `docs/FEATURES.md` (Maps, Your home), `docs/design/who-may-come-in.md` section 4.

### 2026-12-31, the Characters screen and the server owner's own home (branch claude/picker-and-owner-home)
- The Characters screen always shows your character, as a guest on a server too, and no notice lies over it. On a server whose homes are closed its
  card says so and offers nothing to choose. "12 members" now reads "12 listed members".
- Whoever owns a server gets a home on it with one button while homes are closed to everybody else: Play > Characters, on the server's card; the page
  Your home; or "Where you live" on the website. It names the home first and keeps it for them. "Give this home back" in the same places undoes
  it, and what they built is kept for their next home. For docs/admin/SELF-HOSTING.md ("Homes on the ship"), docs/user/getting-started.md, docs/FEATURES.md.

### 2026-12-28, nobody is given a home by joining: people pick their first one (branch claude/claim-your-home)
- Whoever has no home comes into the shared world as a guest, at the map in Town 1's square, and picks a home there (look at a free one and hold the key
  for 3 seconds), on Your home ("Live here") or under Where you live. The message on arriving says so. A home held for somebody waits until they
  pick it. Whoever has a home arrives at it as before.
- Turning on "Homes are open" in Server Settings turns on "Show the map of homes" too. For `docs/FEATURES.md`, data/help on homes and the shared world, and
  the hosting guides.

### 2026-12-28, the shared world is for verified people only (branch claude/verified-only)
On a new server, and on the official one, only people with the verified badge enter the shared world, and moderators, admins and the owner. Everybody else plays in
their own world and reads whom to write to in the chat. An owner turns it off in Server Settings > The line for the shared world >
"Only verified people may enter". Out of date: docs/user/getting-started.md (joining the shared world), the admin guides on hosting for friends and
on verifying members, data/help on the shared world, docs/STATUS.md. Design: docs/design/flood-defense.md section 15.

### 2026-12-28, homes: the note that homes may still be reset (branch claude/homes-note)
- Server Settings > Homes on the ship has a second switch, "Homes may still be reset" (`may_reset` in `data/server/homes.ron`, on by default, the
  signed action `homes.set`). While it is on, the app and the website say so above "Live here", the map in the town square says it under a free home,
  and so do the "Where you live" window and the words after somebody moved in. For the server owner's guide, `docs/design/ship-homes-and-logistics.md` (question 20) and `docs/FEATURES.md`.

### 2026-12-28, the sunflower: the ship as one sees it from outside (branch claude/sunflower-land)

What a person sees:
- From outside the ship has 39 big petals of clear amber film with their numbers, brown solar cells at their feet, a lotus of steel armor round
  its open bow, still rings beside the turning ones, and a hull of bare steel and aluminum. The two rings turn against each other.
- Through the glass roof the petals and the stars go round, once in 97 seconds. With Reduce motion they stand still.
- Settings > Graphics has a new row, "The ship's outside" (Simplified, Detailed, Full), with what it takes on this computer.

Docs: any guide that describes the ship from outside, that says its hull is painted, or that lists the graphics settings; `docs/STATUS.md`.
Not in it: the petals' power is not counted yet, and nothing in the game opens or folds them.

### 2026-12-31, the Game and Chat corners in the guides (GitHub issue 253, branch claude/menus-together)

- Done in the same change: every-page.md, ONBOARDING.md, OVERVIEW.md, getting-started.md, characters.md, two-realities.md, the contributor guides,
  ROADMAP.md and ui-navigation-map.md said Play where the menu says Game. Each was swept for "Play", "Your home" and "Governance" as names.
- CLAUDE.md, "No Real/Sim toggle", still says "through Play": the operator's file, for their own session to change.
- For the Claude Duet: `topics/menu/body/2` of data/help/topics.json has new words.

### 2026-12-31, Governance, the page, is called Votes (branch claude/votes)

The button, the title and the address (/votes) on both apps; /governance leads there until the DPG review ends (a dated comment in
scripts/nginx/humanity.conf). What keeps its name: the relay's storage and API (proposals, votes, `api_v2_governance.rs`), `data/governance*`, the
glossary's and the Library's books on governance as a subject.
- Done in the same change: PAGES.md, FEATURES.md, OVERVIEW.md, the design documents, the skill guides and the help topic.
- For the Claude Duet: the group `governance` in every language file is `votes` now, its words kept; to translate again: `nav.votes`,
  `votes.title`, `votes.page_title`, `humanity.nav_votes_hint`, `humanity.shape_rules_hint`, `front_door.dest_decide_hint`, `rules.change_votes`, `rules.change_votes_hint`.
- Said in plain words since (branch claude/menus-together), to translate again: `votes.subtitle`, `explainer`, `scope_all`, `tab_local`, `tab_civilization`,
  `scope_local`, `scope_civilization`, `filter_open`, `filter_all`, `verdict_passing`, `verdict_not_passing`, `verdict_below_quorum`, `tally_summary`,
  `quorum`, `kind_scope`, `unlock_to_propose`, `body_label`, `voting_window`, `type_proposer`; new: `no_list`. A guide that quotes "All scopes", "Civilization" or "quorum met" from the page wants the new words.

### 2026-12-31, Server Settings in topics and plain words is joined with what main gained since 12-25 (branch claude/server-settings-2)

The five entries below land together with it. New since they were written:
- How many can be connected: Security, For experts; one box, 0 means the server works it out.
- "Only verified people may enter" is a switch of Waiting line that says what it means on and off.
- SELF-HOSTING.md ("When a crowd comes", "Requirements") has the new places; any other guide that says "Server Settings > ADMIN" is out of date.
- For the Claude Duet: new words in flood.room_*, line_admin.verified_only_on and _off, numbers.connections and numbers.server_decides; reworded
  line_admin.cost, people, people_hint, verified_only_hint. Spanish and Chinese keep what both sides had; `node scripts/i18n-translate.js status`.

### 2026-12-25, Server Settings is a list of topics, one shown at a time (docs/design/server-settings-page.md, 2.2 and 7.1)

What a person sees: the topics at the left under six headings (You, Talking, People, The ship, The server, Upkeep), the one
they press at the right, and "Find a setting" on top. A member has three topics, a moderator five more, an admin the
rest; what only an expert needs is folded away under "For experts". Each topic saves only its own settings. In a narrow window the list is a menu. The website's page is as it was.
- Done in the same change: server-settings-page.md, in-app-ops.md, PAGES.md, FEATURES.md, SELF-HOSTING.md, breach-plan.md,
  the incident playbook, ops_registry.json (the Admin map), and every "Server Settings > ADMIN > ..." in the docs.
- Out of date: any help text, how-to, post or picture that speaks of the page's USER, MODERATOR and ADMIN parts, of its
  Overview and Members tabs, or of "Server policy". The new names: Alert channels are under Health, Federation under
  Linked servers, Flood defense is Security's "Protection against attacks", Registration is Security's "Who may join",
  the invite codes are under Inviting people, Server maintenance under Clean up.

### 2026-12-25, Server Settings has a Security topic (docs/design/server-settings-page.md, 2.3.4)

Right under the first page, for admins: one sentence for whether anything wants a look, then what protects the server from
outside and from inside, each with its state in plain words. "Flood defense" is called "Protection against attacks"
everywhere people read it, on the website too.
- Done in the same change: server-settings-page.md, flood-defense.md, FEATURES.md, PAGES.md, SELF-HOSTING.md, the incident
  playbook, SECURITY-CADENCE.md, breach-plan.md, ops_registry.json, actions.json.
- Keeping somebody out of the game is a switch on their page under Members now ("Playing"), and the list is under Muted
  and banned: a guide that asks for a player's public key is out of date.
- Out of date: any guide or post that says "flood defense" to people, or sends them to a place called Safety, Joining,
  Warnings, Files and sizes, Invites and codes or Banned from the game.

### 2026-12-25, Server Settings opens at an Overview (docs/design/server-settings-page.md, 2.3.2)

What whoever looks after a server sees first: a sentence for how it does, a tile for each number (people here, reports,
disk, this month's traffic, the last backup), "Needs you" with one button to each place, and the commonest jobs. A member's
page opens at You on this server, as before.
- Done in the same change: server-settings-page.md, PAGES.md, FEATURES.md.
- Out of date: any guide that tells a server's owner to open Health, Traffic and Backups one by one to see how the server
  does. The first page answers it, and a guide can begin there.

### 2026-12-25, Server Settings > Channels is a list with one channel open (docs/design/server-settings-page.md, 2.3.1)

What a person sees: the channels at the left as everybody has them in the chat, the one they press at the right with a
word over every box, one Save beside its name, "Put back as it was", and Delete at the end, which asks first. A drag or
Move up and Move down moves a channel. The website's Channels panel is as it was.
- Done in the same change: server-settings-page.md, chat-access.md, chat-channels.md, federation-live-check.md, FEATURES.md,
  ops_registry.json (the Admin map). The chat command `/channel-reorder` is gone.
- Out of date: any help text, how-to, post or picture that shows the channels as a table with a row for each and one Save
  at the end of the column titles, or says that Delete asks no question.

### 2026-12-25, Server Settings in plain words (docs/design/server-settings-page.md, 2.2 and 2.3.3)

What a person sees: every topic in words for somebody who never ran a server, numbers with their unit beside them, one Save
and one "Put back as it was" that works after a Save too, and what only an expert needs under "For experts" at the end of
its topic. Members is a list with the person pressed beside it (mute, put out, role, ban, free the name, erase). Roles is a
list too, each permission a switch that says what it does. Joining has one switch and a code for one person, shown on the
page. What can't be undone asks first and says what is lost. The website's page is as it was.
- Done in the same change: server-settings-page.md, SELF-HOSTING.md, continuous-backup.md, roles-system.md,
  services-toggles.md, FEATURES.md, ops_registry.json (the Admin map, with its Chinese), actions.json's group names.
- Out of date: any help text, how-to, post or picture that speaks of lockdown as a button, of "User management", of the Roles
  table and its "Server master" row, of typing somebody's name into a box to mute or ban them, of Restore drill in the app
  (now "Try whether it works"), of "Change where the copies go" (now "Where the second copy is kept") or of Services
  (now Helper programs, for experts, under Health).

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

### 2026-12-28, emergency numbers for 22 more countries (findings/2026-12-28-emergency-numbers-22-countries-and-a-second-look.md)

What a person sees: the table at the top of *First Aid Until Help Arrives* has 44 places, India, the Philippines, Brazil,
Indonesia and Germany among them. El Salvador gives 132 for the ambulance, Honduras has a second number, and nine countries are
named as not confirmed.

- Done in the same change: the guide, the finding, the Spanish and Chinese guides.
- Out of date: `data/safety/outside_help.json` (it lacks 15 of the 22 countries, and El Salvador's 132 and 913).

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

### 2026-12-24, stones, boards and doors look worn, not cut, and the town square has a floor (surface-relief.md, lighting.md 2.8b, room-gi.md)

What a person sees: hard edges of stones, bricks, boards, doors, machines and trams are a little rounded and catch the light, and stone,
brick, plaster, concrete, soil and rust keep their grain however close one stands. It belongs to the setting "Surface relief", whose words say
so already; "Simplified" is without. A lit window seen from the street at night shows the room behind it. By day one can see into the dark under a
roof from a sunlit square. The town square is paved like the streets; the Commons' mess hall is light by day.
Out of date: the pictures of the town square and of a dry-stone wall in any guide, once new ones are taken.

### 2026-12-22, "Everything glossy mirrors its room" (renderer-roadmap.md rungs 3a and 3b)

What a person sees: every surface in the world, as much as it is smooth, mirrors what is round it. Indoors that is
the room with its furniture; on the ship's deck the land overhead; on a planet the sky. People do not show in it yet,
only in a mirror. New setting: Settings > Graphics > Light and sky > Surface reflections (Off, Low, Medium, High; High
as it ships), its levels in `data/gui/reflection_levels.json`. Updated in the commit: renderer-roadmap.md,
render-frame.md, materials-and-pipelines.md, mirrors.md, blender-models.md, docs/ai/renderer.md, FEATURES.md. To check:
any list of the graphics settings, and the modder guides' list of files under `data/gui`. Its Chinese is in, to be
read by somebody who speaks it (`graphics.surface_reflections*`, `graphics.pass.reflect*`, `graphics.pass.room_pictures*`,
and the Performance page's "Screen effects" line, 反射 for reflections). Since 2026-12-25 skin, lacquer and eyes take part.

### 2026-12-25, home numbers, homes held for somebody, and homes not open yet (ship-homes-and-logistics.md questions 19 and 20)

What a person sees: every home has a number on its ring, 1 the nearest to the first town hall, on the map of homes (type a number and
it shows that home, with the nearest free number beside one that is taken) and on a board by its front walk. A new server gives nobody
a home until its owner opens them (Server Settings, Homes on the ship); people are guests until then. The owner can hold a home for one
person, who may move there at any time, and keep numbers aside as gifts and prizes, which the map says; before homes are open,
"Let every home go" (All actions) frees those given out so far, with what stood on them kept. The first time homes are open their
numbers are written down and never change again. Data files: `data/server/homes.ron`, `data/ship/house_sign.ron`. Updated in the
commits: ship-homes-and-logistics.md, FEATURES.md, ship-and-home.md. Out of date: the server guides and the play guides say none of
this; `data/help/topics.json` has no line on choosing a home by its number.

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

Everything else in this entry was checked and put right by 2026-12-26. Left:
- Two how-tos, each with a review hash that binds the review to the exact words, so a change needs its second reader again
  (then `hash`, `checked` and `by` are written anew): `change_furnace_filter`'s two "Stop and call" lines say only "call 911"
  (better: "call the emergency number where you are (911 in the United States)"; the line under them, `who`, says so
  already); `boil_water_safe` gives the CDC's 6,500 feet with no metric beside it (add "(about 2,000 metres)").
- The Accord's closing line (docs/accord/humanity_accord.md, second to last) begins with a stray comma, ", Michael
  Boisson (Shaostoul)": the sweep of em dashes on 2026-06-12 (62a1a843c) turned the dash before the name into it.
  It is the Accord's own text, so the operator says how it should read; then its Library copy and its Chinese.
- Comments in code, with the next change to each file: `src/engine/file_transfer.rs` line 9 ("straight to R's device") and
  `web/chat/chat-file-transfer.js` lines 11 and 12 (they quote the old "instead of through the server" line). A big file
  passes through the server's call relay by default, which keeps nothing. `src/net/outside_help.rs` lines 9 and 10 and
  `web/shared/report.js` lines 329 and 330 name one finding behind `data/safety/outside_help.json`, which has three
  since 2026-12-25, and `src/net/outside_help_tests.rs` (lines 3, 81 and 100) says no row there has a null
  `child_report`; 19 of the 37 have.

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
  does; F9 ends that. Out of date: `docs/user/creating/ship-and-home.md` ("**F9** flies", twice) and `docs/user/skills/floating_and_boats.md`
  (it quotes "[F9 to hover]" from the line under the
  compass, which reads "FLY x1 - gravity on [F9 to walk]" and "WALK x1 (fly mode off)" now, and says to press F9 twice: once is enough).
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
- **Lights to find the ship by, and paint that glows** (2026-12-28, docs/design/mothership-master-plan.md 1.36): a page about the ship or about flying may say that red is
  left, green right and white behind, as on ships and airplanes; that the ends of the petals flash, one row a second, and burn steadily with "reduce motion"
  on; that green rows lead into the 16 berths on the disc's back; and that the paint there glows by night like the exit markers on the space station.

- 2026-12-28, the introduction is the website's front page (docs/design/front-door.md section 13): /hi forwards to it, and the page with the search, "What brought you here?" and "What changed lately" is at /start. Texts that call that page the front page, the front door or the homepage, or send people to /#start, should say /start (`git grep -n "front door\|homepage"` in docs/user, docs/admin, docs/outreach and data/help). The words of the front page (`hi_page.*`) are what a visitor reads first: translate them before anything else.
- 2026-12-28, the page for a misspelled address asks "Did you mean Donate?" (docs/FEATURES.md, "The page for an address that is not here"): two new lines to translate, `not_found.did_you_mean` and `not_found.asked`. It also finds a page by its name in the reader's language, so a translated `nav.*` name is an address people may type.

- 2026-12-29, for the Claude Duet: three unclear Spanish lines a second reader found, none dangerous: treating burns, the sign of infection drops "more than" the normal clear fluid ([issue 229](https://github.com/Shaostoul/Humanity/issues/229)); identifying wild plants, "lo que cuesta creer" ([issue 231](https://github.com/Shaostoul/Humanity/issues/231)); the update line about files left out ([issue 228](https://github.com/Shaostoul/Humanity/issues/228)).
- 2026-12-30, for the Claude Duet: the privacy page was rewritten (`docs/outreach/privacy_policy.md`: four columns, what, why, who can see it, how long; calls, votes, groups, shared pages, backups and other companies are new). `data/i18n/es/library/privacy_policy.md` and `data/i18n/zh/library/privacy_policy.md` still hold the page of 26 December: translate them first, it is a legal page. The most important line: a private message stays 30 days on the server even after it is delivered.

- 2026-12-31, the old names are gone from the app's words and the guides: the corner is Game (was Play) and its page Home (was Your home).
  For the Claude Duet: 23 changed words (`git log -1 -p -- data/i18n/en.json`), among them `page_titles.your_home`,
  `graphics.world_prep_*`, `settings.boot_page_hint`, and the how-to guide `show_your_home`.
- 2026-12-31, Edit look has four corners, Face, Body, Hair and Clothes, and Undo (docs/design/play-characters.md, "Edit look in four corners"):
  guides that say "the Appearance tab", "the Wardrobe tab" or "Done at the top" are out of date. For the Claude Duet: new words
  `characters.corner_*`, `characters.undo`, `characters.undo_hint`, `characters.corners_unread`, `characters.detail_hint`; changed `characters.detail`,
  `characters.detail_reset_all` and its hint; gone `characters.detail_note`, `characters.appearance`, `characters.wardrobe` and their tab hints.
- 2026-12-31, the corners' pages are larger on a large screen and evenly spread, and Life's and Game's round pictures stand whole
  (docs/design/navigation-redesign.md 13.40). No new words; pictures of the menu in the guides show the older, smaller columns.
- 2026-12-31, the bottom right corner is the chat button and System's list opens with the title screen (docs/design/navigation-redesign.md 13.38,
  13.39): texts that say "the chat button beside Society" mean the corner Chat now. For the Claude Duet: new words `nav.front_page`,
  `nav.front_page_hint`; changed `nav.title_screen_hint`, `nav.top_bar_corners_hint`, `nav.top_bar_corners_phone_hint`, `realm.bottom_bar_name`, `realm.society_corner_hint`.

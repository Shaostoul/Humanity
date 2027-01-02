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

### 2027-01-02, one must be 18 or older to join (GitHub #285, branch claude/write-step)
- The number is `data/rules/age.json` alone. Any guide that tells how to join (`docs/user/locale/`, `docs/admin/`) may say "You must be 18 or older to join"; no guide may give another age.
- **For the other languages:** eight new words: `rules.age_line`, and `line.age_title`, `age_body`, `age_yes`, `age_yes_hint`, `age_no`, `age_no_hint`, `out_age` (keep `{{age}}` as it is); `rules.published` has one more date;
  the privacy notice (section Children) and the page for families changed too. `chat.login.age_lead`, `age_strong` and `age_after` are gone.



### 2027-01-01, livelier controls, and a setting shown before it is chosen (docs/design/ui-system.md, "Lively controls")

### 2027-01-02, the help of Settings tells of the page as it is (GitHub #303, branch claude/write-step)
- Settings opens on pictures; the part that was called Gameplay is **The game**. In the guides, 73 files still say "Settings > Gameplay" (62 of them in
  `docs/user/skills/`): `grep -rlE "Settings ?(>|,) ?Gameplay" docs/user docs/admin data/skills`, and put The game in its place. Then `node scripts/build-library.js`.
- Where a guide says Settings, Basics it is **Look and language**; Audio, Music and Media are under **Sound**; Data, Updates, AI and Credits under **This computer**;
  on the website Security is under **Account**.
- **For the other languages:** 36 English words changed with this (`settings.find.all`, `settings.link_device_how`, `settings.recovery.*`, and every word with "Settings > The game"
  or "Settings > Sound > Music"), with the help topics settings, identity, recovery-phrase, notes and dev, and five how-tos of `humanityos/`.

### 2027-01-01, the Workshop's benches as pictures (branch claude/workshop-benches)

- Each bench of the Workshop is a card with a drawing, in the app and on the website, and a phone opens on the benches and not on the recipes.
- Docs: `docs/user/` wherever it says how to find a recipe on a phone, `docs/user/every-page.md`. Nothing to translate.

### 2027-01-01, Notes, Stuff, Organisations, Profile, the Library and Laws (branch claude/five-pages)

- Website: Notes, Stuff, Organisations and Earnings show two large choices to somebody who is not signed in, "I am new here" and "I have an account",
  and Chat then has a bar that leads back. App: a locked page has its own Unlock button, and with no account on that computer a
  button "Make or restore an account" that opens Settings there.
- Organisations opens on "Start an organisation" and "I was invited". Profile opens on **You**: a card of yourself as everyone or your friends see it.
  The parts Identity and Network Profile are gone (both are You); Market and Organisations are no longer in Profile's list.
- The Library opens on pictures of its shelves, over the page it always opened on; its filters are behind one button, Filter, which names the one
  that is on. Laws asks "Where do you live?" first; its warning is one line with the whole text one press under it, and its kinds and
  categories are behind Filter, beside the search.
- The app's pages lie on our own galaxy, as the website's do; the Theme page, Panels and backgrounds, still has None.
- Docs: `docs/user/` wherever it says Network Profile, Identity (the Profile page's part) or "Unlock your key first", `docs/user/every-page.md`, the help topics
  of the Library and Laws, and `docs/FEATURES.md`'s Profile entry. To translate: `sign_in.*`, and what is new or changed in `library.*`, `laws.*`, `orgs.*`, `profile.*`,
  `profile_form.bio_placeholder`, `notes.*`, `stuff.*`, `earnings.locked` and `earnings.signed_out` (the old translations of changed words were taken out, so a missing key is one to write).

### 2027-01-01, papers on the notice boards (docs/design/surface-marks.md, "Papers on the notice boards")

The notice boards along the towns' avenues are full of papers: pictures and no words, a different set on each side, and a map of the
streets round the board with a red dot where you stand. Anybody can draw their own in `data/art/papers.ron` and hang it in
`data/art/boards.ron` with a text editor; the boards change as the file is saved. To write: a modder's guide to drawing a paper (one for
the chalk drawings in `data/art/drawings.ron` is the same guide), and the boards' map wherever a guide says how to find one's way in the ship.

### 2027-01-02, two ships are the same when one stands on and rides the same (docs/design/ship-homes-and-logistics.md, "The same ship")
- From the next release on, a server's ship may have other names, colors and lamps than your game's: you come in all the same. Where a wall or a door stands
  elsewhere you come in too and read once, on arriving, that others may seem to walk through a wall. Only other floors, plots, lifts or trams keep you out,
  and the game then says whether there is a newer version to get.
- The website's Game page asks the server at once when somebody comes back to its tab.

### 2027-01-01, a server says when the released game can't come in (branch claude/ship-line, docs/ai/release.md, "Our servers: one list")
- Server Settings, Waiting line, in the app and on the website, says "The ship here is not the released game's: whoever downloads the game can't come in
  until the next release" when that is so; `just servers` and the deploy's summary say it too. `just tag` writes `data/server/released_ship.json`.
- In the shared world a visitor's map says who homes are for, and a closed home has nothing to press (docs/design/flood-defense.md section 15).
- A visitor eats at the food hall for free, like everybody (docs/design/flood-defense.md section 15).
- No compile begins on the operator's PC while they play HumanityOS (docs/ai/builds.md).
- Out of date: a list of what `just servers` shows, if one is kept anywhere but in docs/ai/release.md.

### 2027-01-01, patterns on swimwear, and a body of one's own (branch claude/changed-body)
What a person sees: in Edit look the row Swimwear shows patterns to choose from beside the color: plain, the fleet's sports kit in three cuts, stripes,
waves, scales, leaves, star chart, brush strokes and tiles, each with its colors, Size and Turn, and a button "Surprise me". Body also lists bodies
somebody added by files at home. Out of date: any guide that lists what Edit look holds. Right already: `docs/FEATURES.md`,
`docs/user/creating/patterns.md`, `docs/user/creating/characters.md`, `docs/design/bodies-from-bones.md`.

### 2027-01-01, bodies measured against people, and bones under the skin (branch claude/people-joined)
What a person sees: women and men have faces of their own, hands, feet, wrists and arms as large as people's, shoulder blades, ribs, knees and
shins, and on bare skin near them collarbones and the two cords of the neck. "Show the bare form" in Edit look shows an adult's body alone, smooth,
in one clay color; with everything off an adult wears swimwear of real cloth in any color. Out of date: any picture of a person in the guides,
`docs/user/creating/characters.md` where it speaks of painted clothes. Right already: `docs/FEATURES.md`, `docs/design/bodies-from-bones.md`.

### 2027-01-01, hair as a mass (branch claude/hair-mass)
What a person sees: full hair one cannot look through, finer hairs, shade within a lock, a hairline that begins thin. Nothing is out of date; right
already: `docs/design/bodies-from-bones.md`.

### 2027-01-01, real colors, brows and lashes (branch claude/person-look)
What a person sees: in Edit look a row of real tones to click beside the free picker of skin, hair and eyes. Brows are dense and a shade darker than the hair, lashes darker and closer; before, close up, a few bright scratches. Nothing is out
of date; right already: `docs/design/bodies-from-bones.md`.

### 2027-01-01, three bodies to compare in Edit look (branch claude/three-figures)
What a person sees: under Body in Edit look a row "Figure" with three buttons, MakeHuman's, MHR (now) and Blender's. A press shows their own figure with
that body, N goes back and forth between the last two, and "Keep this body" makes it theirs. Only for bodies that look like an adult's. Out of date:
`docs/FEATURES.md`, the lines on Edit look. Right already: `docs/design/bodies-from-bones.md`, `docs/user/creating/key-bindings.md`.

### 2027-01-01, a summer dress, and skirts and coats that follow the legs (branch claude/a-dress)
What a person sees: a new piece in the wardrobe, Summer Dress, a cotton dress to the knee with short sleeves and small flowers. And the front of every
skirt, dress and long coat now lies on the leg that steps forward and its back on the other one, so knees no longer come through the cloth in a walk or
a jog. Out of date: `docs/FEATURES.md`, the lists of clothes and the lines on clothes that move. Right already: `docs/design/bodies-from-bones.md`,
`docs/user/creating/characters.md`.

### 2027-01-01, livelier controls, and a setting shown before it is chosen (docs/design/ui-system.md, "Lively controls")

What a person sees: new kinds of controls that other pages now use: two pictures with a line between them, cards to choose by looking, a slider with marks, a
dial, colors to press, a sound level, a ring that fills, a switch whose light glides, a field to try the mouse speed in. A picture setting can be
tried before it is chosen: the world you stand in, as it is and as it would be. All of them on the app's Testing page, Controls, and on the website's
/widgets. The plain slider answers to Home and End everywhere, and stands still with Reduce motion on.

- Done in the same change: ui-system.md, FEATURES.md, builds.md (pictures of website pages made on GitHub).
- Out of date: nothing yet. The guides to Settings change with the new Settings page, which has its own entry when it lands; the words
  `lively.*` in the other languages.

### 2027-01-01, a walk through every page, and the first mends (branch claude/page-walk)

Every page of the app and the website was drawn, marked and described: docs/design/page-walk-2027-01.md. The website's Avatar, Your home,
Colony and Workshop now say in one line what they are; Colony's cards for the captain, the crew and the hangars are hidden until there is
something to show; Your home's tiles come before "Show your home". Maps: the time's buttons wait behind "Change the time", the sky events
behind their own switch, and the details' column is there once a body is chosen. To translate: `maps.time.change`, `maps.time.change_hint`,
`maps.body.title`, `maps.bodies.title`, `workshop.lead_home`, `game.running`, the sky_events row of data/maps/layers.ron, `avatar.example_lead`, `your_home.example_lead`,
`your_home.lead`, `colony.example_lead`, `colony.lead`, `workshop.example_lead` (their old translations were taken out), and the
changed Colony topic in data/help/topics.json. Look through the user guides for the words "An example of" and for the captain's card.

### 2027-01-01, the crypto wallet is gone; "Check a coin" is on the Donate page (branch claude/no-wallet, docs/design/wallet.md)
- There is no Wallet page, no Wallet guide and no Wallet part in Settings, in the app or on the website. "Check a coin" is a bar under the Money part of
  the Donate page. Whoever has coins in an old wallet gets its key with `node scripts/wallet-key-out.js`.
- Done in the same change: the help topics, the dictionary, the how-to on the recovery phrase, FEATURES, PAGES, STATUS, OVERVIEW, the README, SELF-HOSTING,
  the privacy page, the getting-started guide.
- Out of date: older plans that list Wallet in a menu (`docs/design/navigation.md`, `navigation-redesign.md`), and pictures that show it beside Profile.

### 2027-01-01, the app asks a new person nothing about being visible (docs/design/first-hour-2027-01.md, point 4)

The "How visible do you want to be?" window at the first connection is gone, as on the website. Nobody is seen online until they
choose it in Settings > Privacy, where the three levels are. Stale: any guide or help that says a privacy window opens first.

### 2027-01-01, what anybody can do right away, said before the download (branch claude/before-you-download)
- The front page, the Download page and the Game page, on the website and in the app, say that with the desktop app you can play in your own world, chat and
  use every tool right away, and that the shared world opens with a small group first, with a link "How to ask to be let in". On the website's Game page
  the card "The shared world" now starts with how to ask; in the app the link opens the question on the Game page itself.
- The second sentence follows the owner's choice in Server Settings, Waiting line, "Who may enter": verified people only (as above), visitors too ("look round as a
  visitor... ask to be verified once you are in"), nobody ("closed for now"), everybody (no second sentence).
- Docs: `docs/user/` on getting started and on the Game page, `docs/user/every-page.md`, the help topics of Download and Game, `docs/admin/` on the waiting line.

### 2027-01-01, one list of all our servers (branch claude/our-servers)
- Every server we run is one line in `data/admin/servers.json`: the deploy, the mirror, the daily check and the operator's commands read it. `just servers` shows them all
  in one table, `just add-server <name>` sets a new one up.
- Server Settings has a new topic for the operator of such a server, "All our servers", in the app and on the website.
- Docs: `docs/admin/` on Server Settings (one more topic). The commands themselves are in `docs/ai/release.md`, already true.

### 2027-01-01, visitors in the shared world (branch claude/visitors)
- The owner of a server chooses who may enter the shared world: verified people only (as it stays until they change it), visitors too, everybody, or nobody.
- A visitor walks, looks round and rides. They can't have a home, build, or put down or take things. "Visitor" stands under their name, and they ask to be verified on
  the Game page while they are inside.
- Settings, Safety has a new switch, "See and hear visitors". Moderators find Mute, Send out and Keep out on a visitor's card in the world.
- Docs: `docs/user/` on the shared world and on Safety, `docs/admin/` on Server Settings, Waiting line, and on moderating.

### 2027-01-01, a newcomer's first hour (branch claude/newcomer-waits)
- A message written too soon after joining, or right after another, is no longer "Not sent": under it stands "Sends by itself in 42 s", and it goes then.
- Who stands in line for the shared world on the website keeps the place for an hour while the app downloads. Nobody has to be there within two minutes any more.
- Docs: `docs/user/` on the chat's first minute and the line for the shared world, `docs/admin/` on Server Settings, Waiting line (one more number).
- **A full ship's crowd** (2027-01-01, flood-defense.md section 27): with over 120 people near, those further off are sent less often, and only the nearest 1,000 are
  drawn; a chat room busier than one can read says how many more lines there were; a ship holds as many built pieces as its server's memory has room for (it was 4,096).
  Pages that say who sees whom, how many pieces a ship holds, or how the chat works in a crowd.

### 2027-01-01, the ship points its disc at the Sun (docs/design/world-frames-and-coordinates.md, ship-generator.md 3g)
What a person sees: the great disc at the ship's stern faces the Sun always, the rings ride in its shade, and Earth goes round the ship once a
day in place of lying under the floor. Earth lights the hull from outside, brightest at the ship's noon. Aboard, the compass names BOW and STERN. F11's
card chooses which way the ship points: the disc at the Sun, the bow at the Sun, the floor at the planet, or the same way always.
- Done in the same change: world-frames-and-coordinates.md, ship-generator.md, FEATURES.md.
- Out of date: any guide or picture that has Earth under the ship's floor, sunlight that crosses the deck once a day, or N, E, S and W aboard;
  the F11 card's new words in the other languages.

### 2027-01-01, every world has one calendar (docs/design/game-clock.md, "One calendar per world")
A new home begins on today's date, or on the one written beside the other choices on Characters > A new home. The sky, the season, the
weather and the outdoor crops follow that date; the clock line on the screen shows it instead of "Day 12"; a field crop out of its season
says on its card when it grows again; the days the game is closed count on it; an admin can set a server's date (Shared world clock, app
and website). To bring up to date: whatever guide or help says a world begins in spring or shows "Day N" (grep `docs/user`, `data/help`),
the guide to starting a home (the date it begins), the server owner's guide to the shared world's clock (its date), and the gardening
guides (a winter start: plant under a roof first; the season's row on a crop's card). The Earth leans by its real tilt since the same
day: the noon Sun stands low in December and high in June, days are short and long with it, and a solar panel on the ground gives less in
winter. A guide that calls the days equally long on a planet's ground, or a panel's yield the same all year, is out of date; aboard the
ship the day is twelve hours all year, as it was.

### 2027-01-01, small windows (branch claude/small-windows)
- Chat in a narrow window on a computer (under 720 points) shows one column at a time, as on a phone: the messages first, the rooms behind the arrow, the
  people behind the person sign. "Choose your privacy" is no longer cut off. In the world the needs and the quest stand under the clock and the power.
- Docs: `docs/user/` on Chat, where it describes three columns.

### 2027-01-01, people shift their weight, Edit look is lit like the place behind it, and no clothes in the colour of skin (branch claude/other-leg)
What a person sees: everybody who stands, their own figure too, moves their weight to the other leg every 25 to 70 seconds and keeps their
feet where they are. In Edit look the lamps follow how bright the backdrop is, so the figure is well lit before all of them. People who did
not choose their clothes never wear a shirt, trousers or a skirt close to the colour of their own skin. Out of date: `docs/FEATURES.md`, the
lines on ways of standing (one leg for good), on Edit look's lamps and on the colours of clothes. Right already:
`docs/design/character-animation.md`, `docs/design/bodies-from-bones.md`, `docs/user/creating/characters.md`.

### 2027-01-01, the ship hangs still on the Maps page (branch claude/still-map)
- On Maps the whole ship stands still in the view and its rings turn. Before, your home stood still and the ship and the Sun went round it every 97 seconds.
- After you drag the map or press "Stop following" near the ship, the view stays beside the ship as it flies, instead of losing it.
- Docs: `docs/FEATURES.md` (the Maps entry, "Stop following"), `docs/user/` on the Maps page.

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

### 2027-01-01, people stand on a better body, and adults can wear swimwear (branch claude/better-body)
What a person sees: woman and man have smoother, truer shapes at every slider (Meta's MHR, Apache 2.0, carried onto MakeHuman's points,
so sliders, clothes and hair fit as before). The space suit lies smooth. Adults can wear a swimsuit or swim shorts in place of the suit.
Shirts, coat and jumper lie better over a large chest, and trousers no longer come through them. Out of date: `docs/FEATURES.md`, the
paragraph "The bodies are MakeHuman's (CC0)" (and the heights in it); `docs/user/creating/characters.md`, the lines on the sliders, on the
suit under the clothes, on the files of our own (add `swimwear.ron`) and on `clothes`. Right already: `docs/design/bodies-from-bones.md`,
the finding and the notices.

### 2027-01-01, meadows behind the last gardens, a gate for the hens (branch claude/stream-meadow)
- A row of the ring kept free for the stream, and the places where a stair or a ramp will come up one day, are open meadows now: tall grass with flowers
  and a mown way, and people walk over them to the next street. They are in the ship's search as "Meadow" with their address.
- Every kind of garden has flowers along the line to the garden behind. The line between a garden and its own grass is an oak board in the ground.
- The hens' run has a garden gate of boards with narrow gaps. "Garden gate" is a new kind of door in the building editor.
- The station's glass head on the square has glass doors, and they open for everybody who comes near.
- Docs: `docs/user/creating/ship-and-home.md` (the styles of a door: `gate`; `bare_design` in `data/ship/gen_rules.ron`), any guide with a walk through the gardens.

### 2027-01-01, room for many people behind one address (branch local/three)
- Server Settings, Flood defense has a new switch, "Room for many people behind one address", off as shipped: for a server whose people sit
  in one school or behind one phone company. On: 150 connections at once from an address and then 5 a second (60 and 2 without it), and 20
  signing in at once (8 without it). For data/help on running a server and `docs/admin/SELF-HOSTING.md`.
  Facts: `docs/design/flood-defense.md` sections 3 and 5.

### 2026-12-31, which kind of door where (branch claude/doors-plan)
- A bedroom's door stays as you leave it: look at it and press E to shut it. A front door falls shut gently. Shops, cafes, the food hall, the market, mess
  halls and the town hall's entrance stand open from 6 to 22 and have a shutter at night, which rises for whoever comes. Washrooms, first aid and quiet rooms
  have sliding doors, greenhouses sliding glass ones. For `docs/FEATURES.md`, `docs/STATUS.md` and data/help on doors and keys.
  Facts: `docs/design/home-and-ship-structure.md` ("Which kind of door where"), `data/blueprints/opening_styles.ron`.

### 2026-12-31, tests and rigs write outside the temp folder (branch claude/crash-window)
- Every test, rig and lint run from `scripts/` writes into one folder of its own, `C:\HumanityScratch\run-...` (Linux and Mac: `~/.cache/humanity-scratch`;
  `HUMANITY_SCRATCH` names another), and deletes it at the end, also after a failure. On GitHub a run that leaves a file in the system's temp folder
  fails. For the contributor guides wherever they say how to run tests or where their files go: docs/ai/builds.md has the whole of it.

### 2026-12-31, the game says why it stopped (branch claude/crash-window)
- When the game stops unexpectedly a window opens: why in a sentence, what to do, when it was last saved, and Start again, Send feedback, Copy and
  Close. Send feedback shows the whole text first, holds no names, addresses or keys, and goes to the Bugs page. Without a connection it is kept and offered
  at the next start. On a phone the next start says it.
- When the graphics card stops answering, the game saves before it closes.
- For the help on problems with the game and on reporting a bug, `docs/STATUS.md`, and the guides that say where the crash log is. Design: `docs/design/crash-window.md`.

### 2026-12-31, a new server gets the project servers' settings; the Download page on other servers (branch claude/server-batch)
- `scripts/provision-vps.sh` now also sets the network, the ssh door and nginx as the two project servers have them (`scripts/server-settings.sh`;
  docs/design/flood-defense.md, section 24). For docs/admin/SELF-HOSTING.md: what the setup does with ssh (three tries for each connection, so
  whoever has more than three keys names the right one), and `sudo bash scripts/server-settings.sh apply` for a server set up before.
- The Download page of a server without a release list offers the phone app from GitHub's newest release, and a server that follows releases
  keeps the list by itself. For any guide that says the phone app shows "not published yet".

### 2026-12-31, ask to be let in (branch claude/ask-in)
- Whoever is not verified no longer has to write in a channel to get into the shared world: on the Avatar page, in the app and on the website, they say
  where they found the server and press "Ask to be let in". The owner and admins read it in Server Settings > The line for the shared world and press "Mark
  verified"; the person is told at once. For docs/user/getting-started.md (joining the shared world), the admin guides on verifying members,
  data/help on the shared world, and the entry of 2026-12-28 below, whose "reads whom to write to in the chat" is out of date.

### 2026-12-31, the shared world's day can be set (branch claude/world-day)
- Server Settings, "Every admin action": "Set the shared world's day" says which day it is in the shared world from now on, for everyone, at the same
  hour. Crops, food, machines and the next meals are as far along as they were. For the hosting guides, wherever the Shared world clock is explained.

### 2026-12-31, what you watch runs on real seconds (branch claude/still-there)
- Messages after a swing, a catch or an ability stay 3 to 4 real seconds in the shared world too, and "Your next crew meal is ready in" says real time. For
  any guide that says how long those take. docs/design/game-clock.md section 5.

### 2026-12-31, a connection that died quietly is noticed (branch claude/still-there)
- Two new settings in data/server-config.json, `quiet_ask_secs` and `quiet_answer_secs` (60 and 60): for the guides on running a server, and on putting one
  behind a service that closes quiet connections (lower the first). docs/design/flood-defense.md section 25.

### 2026-12-31, gardens are open to walk through and only the house is shut (branch claude/gardens-open)
- On the ship anybody may walk through anybody's garden. Whoever was not let in is stopped at the doors of the house, with "That home is not open to you: its
  owner has not let you in." Harvests, machines, building and beds stay the household's on the whole plot. Whoever was shown out keeps off the garden too. The
  knock is offered at the gate as before, and now before the house as well. Hints changed: "Nobody" under Who may come in, and "Tell me when somebody knocks".
  For data/help on homes and visitors and docs/user on the shared world.

### 2026-12-31, no fences between homes (branch claude/no-fences-joined)
- Everybody walks through everybody's garden and over their grass; the house (its greenhouses too) is shut to whoever was not let in, and so are
  taking, harvesting and building. The fences on the plots' edges and between a garden and its grass are gone; the hens' run, the pastures
  and every safety rail keep theirs. A person can put a fence round their own garden: Home, "How your house looks", "Round your garden".
  They see it, and so does everyone they let in. For `docs/FEATURES.md` (the entries "Open shell spans and fences on your plot line" and "Hedges
  and dry-stone walls between the homes"), `docs/STATUS.md`, data/help on homes and visiting, and any page that says a neighbour's garden is closed.
  Facts: `docs/design/home-grid.md` 17.6, `crates/humanity-ship/src/indoors.rs` and `garden_edge.rs`.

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
longer fit. The ship's own sessions still change this doc most days (71 commits from 2026-12-20 to 2026-12-29), so ask them
first. The section each citation should name instead, by its old numbers and the plan's lines on 2026-12-31 (each section was
looked up and says that):

- `:1099-1116` (143): section 10.1. `:811` (1910): 6.2. `:730-732` (1956): 5.5 (General Services is in the town centre now).
  `:645-647` (2080): 5.2. `:687-690` (2083): 5.4. `:747-760` (2086): 5.6. `:884-885` (4566): 8. New since: `:66` (142), the arrival
  brief, which is section 0.1 (e).
- Hangar Bay 1 still stands in the bow at 78, 1828, 1908, 2125 and 4757. The setting says that district is gone; the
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
  `web/shared/report.js` lines 329 and 330 name one finding behind `data/safety/outside_help.json`, which has four
  since 2026-12-28, and `src/net/outside_help_tests.rs` (lines 3, 81 and 100) says no row there has a null
  `child_report`; 34 of the 52 have.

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

### 2027-01-01, Settings opens on pictures (docs/design/settings-page.md, 2.1 and 7; branch claude/settings-new-look)

What a person sees, in the app and on the website: Settings opens on nine pictures (Graphics, Sound, Look and language, Controls,
The game, Notifications, Privacy and safety, Account, This computer; the website has Chat and This browser in place of the two it
cannot have). Each setting is one line, with its words behind a small ? at its end; Explanations under Look and language chooses
When I ask, Always or Never (they were Full, Hover and Off). Graphics opens on Smooth, Balanced, Beautiful and My own, with the
everyday settings beside a picture and every other one in ten groups that open. The website's settings save by themselves as
they did; its "Save Settings" button is gone. Sound opens on a dial for everything with a level that moves beside it, and each kind
of sound has a Play; the size of everything is a slider with marks that shows a line in the new size while it is held; Controls has a field
to try the mouse speed in; Notifications shows an example notice. In the app, "Measure here" under Smooth, Balanced and Beautiful tries each for a few seconds
in the person's world and writes the frames a second on the cards; a graphics setting opened in the world shows the place both ways,
and says under it whether the two look the same from there and how fast each runs, where that can be told;
and four small bars at the end of its line say what it costs. On the website the microphone and the camera chosen in Settings are
now the ones a call uses. In every part, what few people need stands behind a line that opens (linking a device, restoring, replacing
your identity, tip addresses, map packs, the data folder, each group of keys, each AI feature, what everyone on a server can always
see). The privacy level is one line, and pressing Private, Balanced or Open sets both switches at once: the button "Use this privacy
level" is gone from Settings (the app's first window still has it). Safety, in the app, reads the same way: one line for each way people
can reach you, "People I choose" behind a line that opens, and what each choice means behind its ?.

- Done in the same change: settings-page.md, ui-system.md (the hint modes), adding-a-setting.md, how-to-procedure.md, one how-to.
- Out of date: every guide or help card that says "Settings, then <section>" still leads there by the Find box, but the section now
  stands under a picture (Audio under Sound, Basics under Look and language, Data, Updates, AI and Credits under This computer);
  guides that name Hints with Full and Hover, or Ultra and Extreme as buttons at the top of Graphics (they stand under
  "For building and testing" now); pictures of Settings.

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
- 2027-01-01, for the Claude Duet: the corner menus are still English in German, French, Japanese and Russian, while the guides beside them already name them in the reader's language, so a German reader looks for "Leben" and finds "Life" ([issue 261](https://github.com/Shaostoul/Humanity/issues/261)). None of the 54 `realm.*` keys of `data/i18n/en.json` has a line in `de.json`, `fr.json`, `ja.json` or `ru.json`: translate these first, before any more guides, and use the same word as `nav.own_life` and its neighbours do. The Spanish menu's "Orgs" ([issue 252](https://github.com/Shaostoul/Humanity/issues/252)) goes with it.
- 2027-01-01, camera flights round the ship (branch claude/film-5; docs/FEATURES.md, "Camera flights round the ship"): the Dev page has a card "Films of the ship" that plays a flight or films it into the pictures folder, and each flight is a text file in `data/cinema/`. The modders' guides in `docs/user/creating/` do not name that folder yet, nor the guide to the Dev page.
- 2027-01-01, for the Claude Duet: Server Settings in Spanish tells the owner to press a button under another name than the button has, calls the page itself by a second name in two hints, and says somebody "left" the chat who was put out of it ([issue 271](https://github.com/Shaostoul/Humanity/issues/271), with the words to use).
- 2027-01-01, the Governance page is called Votes and lives at https://united-humanity.us/votes: `docs/outreach/dpg-application.md` still links the old address, and so do lines of `data/i18n/de.json`, `fr.json`, `ja.json` and `ru.json` (for the Duet). Dated findings stay as they are.
- 2027-01-01, the refuge at the foot of the home's lift has a real pressure door (branch claude/ship-details; docs/design/ship-life-support.md 13.9): steel, with an orange handwheel on both sides that turns before the door swings. Guides that describe the refuge can say so. One new line to translate, for the building editor's list of doors: `construction.door_style.pressure`. The 3D model of the ship on https://united-humanity.us/colony and on the app's spec sheet now shows the leaves, the armor and the still rings.
- 2027-01-01, the ship has no spine any more (branch claude/no-spine; docs/design/mothership-master-plan.md 1.32): nothing stands in her middle from the glass front to the disc, so the bow mast, its mirror, the glass observatory, the hub between the rings, the spokes and the lifts to the axis are gone too, and she is 6.0 km long and 919 million tonnes. Texts for everybody that still tell of a spine, a mast or an observatory need it taken out.
- 2027-01-01, for the Claude Duet and Grok: the Donate page was rewritten, in the app and on the website (docs/design/funding.md, its top): 27 new or changed
  lines under `donate` in `data/i18n/en.json`, the four short lines in `data/donate/methods.json`, and two answers in `data/donate/faq.json`. The coin's answer
  comes first: Spanish and Chinese show the English until theirs is made again. It no longer says that Shaostoul doesn't control the price, and it says that the
  commission reaches him in SOL and works a bit like an affiliate link. The Chinese note for the coin's book in `docs/design/money-page.md` follows it.
  Guides that call the page's first part "the maintainer on Patreon" can say that the four ways stand side by side.
- 2027-01-01, for the Claude Duet and Grok: the Donate page has monthly steps, a wishlist and "A server near you" in place of one goal (docs/design/funding.md,
  "What giving goes to"). New to translate: `donate_goal` (52 lines) and `giving_admin` (80 lines) in `data/i18n/en.json`, `server_settings.topics.giving`, and the
  texts of `data/donate/steps.json` and `data/donate/wishlist.json`. **Never translate `cite` in steps.json**: it is the line MIT asks for, word for word. Guides
  that speak of a goal of $100,000 a year, or of a "funding goal", can say "what it costs each month" instead.
- 2027-01-01, for the Claude Duet and Grok: a wish on the Donate page can open into its parts (docs/design/funding.md, "A wish that opens into its parts").
  New to translate: `wish_parts` (28 lines) in `data/i18n/en.json`, one wish in `data/donate/wishlist.json`, and the texts of `data/donate/parts/dream-pc.json`
  (names of products stay as they are).
- 2027-01-01, the lowest floor is a place you can walk, ride and drive through (docs/FEATURES.md, "The lowest floor, one line complete"; docs/design/ship-network.md): your pod has a roller door into a yard, a hall road and a lane lead to the cargo hall and to the foot of the town's tram stop, and the tram hangs 9 m under the deck with a view into the halls. `docs/user/getting-started.md` says "ride the tram" and nothing about the floor under the homes; `docs/outreach/since-last-update.md` names the pod and the first tram only.
- 2027-01-01, for the Claude Duet and Grok: pages with nothing in them yet (docs/FEATURES.md, "Pages with nothing in them yet"). New to
  translate: `market.empty_words`, `market.empty_offer`, `market.empty_app`, `market.empty_app_hint`, `votes.empty_words`,
  `watch.empty_words`, `watch.start`, `watch.start_hint`, `music_page.web_empty_words`, `music_page.web_listen_app`, `music_page.web_listen_app_hint`. Guides
  (the help topic `music` changed a sentence) that say the website's Music page shows greyed buttons are out of date.
- 2027-01-01, for the Claude Duet and Grok: Home plans is one page in the app and on the website (docs/FEATURES.md, "Home plans: a home to look at, to
  walk through and to build"): one house large, four tanks for what it makes and needs, "Walk through it" and "Build it for real". Guides that send people to
  Home plans for permits, for how their house looks or for their animals must say Home, under Game. New to translate: `home_plans` (all of it) and the help
  topic `home-plans`. Gone from `data/i18n/en.json`, so they may go from the other languages too: 32 keys of `home` (`your_home`, `no_blueprint`, `live_*`,
  `generation`, `consumption`, `balance`, `surplus`, `deficit`, `battery*`, `off_reactor`, `ship_reactor*`, `ship_metered*`, `production`, `filling`,
  `draining`, `cistern*`, `litres_per_minute`, `oxygen`, `co2`, `pressure`, `not_breathable`, `animals`, `animals_need_care`).
- 2027-01-01, the whole ship can be painted (branch claude/ship-looks; docs/design/ship-looks.md): Settings > Graphics has "The ship's paint", bare metal first and then every text file of `data/patterns/` that suits a ship, the lagoon as the first; clothes will use the same files. Guides that say how the ship looks from outside, and the modders' guide beyond its line in docs/user/creating/ship-and-home.md. Seven new lines to translate, `graphics.ship_paint` and after it, `patterns.name` and `patterns.says`.

- 2027-01-01, the whole ship can be painted (branch claude/ship-looks; docs/design/ship-looks.md): Settings > Graphics has "The ship's paint", bare metal first and then every text file of `data/patterns/` that suits a ship, the lagoon as the first; clothes will use the same files. Guides that say how the ship looks from outside, and the modders' guide beyond its line in docs/user/creating/ship-and-home.md. Seven new lines to translate, `graphics.ship_paint` and after it, `patterns.name` and `patterns.says`.
- 2027-01-01, the first download is small now, from the next release on (docs/design/downloadable-packs.md section 7): about 146 MB on Windows (154 on a Mac, 164 on Linux) with the program, the pages and the tools, and the game's world, about 620 MB, comes by itself once the app runs, on a quiet line with Pause. Play waits for it and says how long. Everything in one file stays a second choice on the Download page. **Only once a release after v0.1601.0 is out** (until then the download is the whole game, about 750 MB): texts that still say the download holds the whole game, or name its size, are to be changed (`docs/user/`, the guides, the welcome pages). New lines to translate: `world_files.*`, `download.world_after`, `download.whole`, `download.whole_hint` and `download.from_github`; eight lines `app_update.left_out_*` are gone.

- 2027-01-01, the first download is small now, from the next release on (docs/design/downloadable-packs.md section 7): about 146 MB on Windows (154 on a Mac, 164 on Linux) with the program, the pages and the tools, and the game's world, about 530 MB, comes by itself once the app runs, on a quiet line with Pause. Play waits for it and says how long. Everything in one file stays a second choice on the Download page. **Only once a release after v0.1601.0 is out** (until then the download is the whole game, about 750 MB): texts that still say the download holds the whole game, or name its size, are to be changed (`docs/user/`, the guides, the welcome pages). New lines to translate: `world_files.*`, `download.world_after`, `download.whole`, `download.whole_hint` and `download.from_github`; eight lines `app_update.left_out_*` are gone.

- 2027-01-01, the first download is small now, from the next release on (docs/design/downloadable-packs.md section 7): about 127 MB on Windows (135 on a Mac, 145 on Linux) with the program, the pages and the tools, and the Asian letters and then the game's world, about 550 MB, come by themselves once the app runs, on a quiet line with Pause. Play waits for it and says how long. Everything in one file stays a second choice on the Download page. **Only once a release after v0.1601.0 is out** (until then the download is the whole game, about 750 MB): texts that still say the download holds the whole game, or name its size, are to be changed (`docs/user/`, the guides, the welcome pages). New lines to translate: `world_files.*`, `download.world_after`, `download.whole`, `download.whole_hint` and `download.from_github`; eight lines `app_update.left_out_*` are gone.
- 2027-01-01, nobody loses their account on the website (branch claude/keep-your-account; docs/FEATURES.md, "Coming back with the 24 words alone"): coming back asks for the 24 words and no longer for a name, on the website and in the app, and a taken name is said under the box before an account is made. Guides that tell a person to type their name beside the 24 words are out of date. For the Claude Duet, new words in every language: `names.new_taken`, `names.new_alike`, `front_door.welcome_unnamed`.
- 2027-01-01, locking your account in the browser (branch claude/first-word; docs/design/first-hour-2027-01.md, point 5): "Protect Key" in Chat's account menu is now "Lock my account", its window "Lock your account in this browser", and its words say in two plain sentences what it is for. Guides that say "Protect Key" or "Key Protection" are out of date. For the Claude Duet, in every language: `identity.protect.title`, `off`, `off_state`, `lock_it`, `not_now`, `remove`, `remove_hint`, `removed`, `revert_hint`, `confirm_remove`, `chat.identity_menu.protect_key` and its hint, `passphrase.set_new_intro`, and new `chat_read.back`, `back_hint`, `picture`, `picture_hint`.
- 2027-01-01, one window before the first word on the website (branch claude/first-word; docs/design/first-hour-2027-01.md, point 4): the guide no longer opens by itself (Help opens it), the question how visible to be no longer comes up at the first sign-in (Settings > Privacy has it), and a line over the message box stays until the 24 words are saved. Guides that walk a newcomer through the six steps on the website are out of date. For the Claude Duet: new `save_words.*`, new `names.will_be`; changed `front_door.welcome_name_note`, `onboarding.wizard.welcome` and `what` (the place is called HumanityOS everywhere); gone `privacy.web_modal_intro`, `web_modal_scope`, `web_level_set`, `identity.backup.missing_notice`.
- 2027-01-01, many people at once cost less (branch claude/many-people; docs/design/character-animation.md, section 21): who is far off or out of the picture is moved less often and drawn with fewer triangles, and the numbers are in data/characters/characters.ron, "tiers" (seldom, unseen_wait_s, simpler_m, nobody_sees). Left out of date: docs/FEATURES.md, the row about people aboard.

- 2027-01-01, grass and ground wherever you walk on the ring, and our own models for beds, bunks and shop counters (branch claude/bare-places; docs/FEATURES.md,
  "Ground and grass wherever you walk on the ring" and "No room aboard is grey boxes"): a guide that says the Medical Bay pack is needed to see its furniture can
  say that the pack has finer ones.

- 2027-01-01, one window before the first page in the app (branch claude/app-one-window; docs/design/first-hour-2027-01.md, rows 28, 30, 33 to 35 and 40): the six steps are one window (the language, the name, "Join the community") and then "Where first?" with three pictures; a new account is kept by the computer itself, so no passphrase is asked for (docs/design/unlock-and-recovery-phrase-ui.md); a join link during the first start chooses the server at once; where the files go is a box at the foot of the first window. Guides and pictures that show Get Started, Your Identity, Finish Setup, "You are Ready!" or the window asking where to keep the files are out of date. For the Claude Duet: new `onboarding.begin.*`, `title.back_online` and `back_offline`, `unlock.key_gone`, `store_closed`, `password_first`, `bring_back`, `ask_again_hint`, `passphrase.not_now`, `settings.account.key_by_computer`; changed `passphrase.set_new_title`, `passphrase.encrypt_key`, `settings.account.set_passphrase_hint`, `settings.account.unlock_note`; gone 34 words of the old steps (`onboarding.files.*`, `ready.*` but `welcome`, most of `identity.*`).
- 2027-01-02, the card of a person you meet in the world (branch claude/person-card; docs/design/names-in-the-world.md, section 3): E no longer opens a list of things to give over the person. The card stands beside them and opens with who they are and four buttons, "Say hello", "Give something", "Block" and "Report"; the things are behind "Give something". Ten new lines and one changed (`giving.card`, `giving.with`) in `data/i18n/en.json`.
- 2027-01-01, every room of every home is open (branch claude/open-doorways; docs/design/home-and-ship-structure.md, docs/user pages about building a home): the home editor has a new kind of door, "Open doorway", a frame with no door in it; a door that waits for a hand opens with E when you look at it, panel or not ("[E] open door"), the trunk's access door first; the command center's seat and server stand in its back corner; a room its owner closes to visitors gets a locked door in such a doorway. A home somebody saved before keeps its seat and server where they stood.
- 2027-01-01, for the Claude Duet and Grok: pages with nothing in them yet, and Home plans (docs/FEATURES.md, "Pages with nothing in them yet"). New to
  translate: `home_plans` (14 lines), `market.empty_words`, `market.empty_offer`, `market.empty_app`, `market.empty_app_hint`, `votes.empty_words`,
  `watch.empty_words`, `watch.start`, `watch.start_hint`, `music_page.web_empty_words`, `music_page.web_listen_app`, `music_page.web_listen_app_hint`. Guides
  (the help topics `home-plans` and `music` changed a sentence each) that say the Home plans page opens with its loops, or that the website's Music page shows greyed buttons, are out of date.
- 2027-01-01, for the Claude Duet and Grok: votes with answers of their own (docs/FEATURES.md, "Votes with answers of their own"; docs/design/votes-with-choices.md).
  New to translate: `open_votes` (27 lines) and the texts of `data/governance/first_votes.json` (listed in data/i18n/translating/texts.json). Guides that say every
  proposal is yes, no or abstain, always has a last day, or that every vote is final, are out of date: that is true of the other nine kinds.
- 2027-01-01, for the Claude Duet and Grok: what an empty page is for, and one example on it (docs/FEATURES.md, "Pages with nothing in them yet"). New to translate:
  `empty_page` (47 lines) in `data/i18n/en.json`. No guide is out of date by it.
- 2027-01-01, for the Claude Duet and Grok: a shelf of real products in the Market (docs/FEATURES.md, "Real products"; docs/design/real-products.md). New to translate:
  `market.real` (15 lines), `stuff.recall` (13 lines) and `stuff.model`, `stuff.model_hint`, `stuff.model_placeholder` in `data/i18n/en.json`; `stuff.search_hint` changed;
  and the texts of `data/products/*.json` (listed in data/i18n/translating/texts.json; makers' and products' names stay as they are).
  A guide that says the Market has two parts, the Directory and the Classifieds, is out of date: there are three. One about the Stuff page
  lacks the model number and what it is for: recalls, looked up on the device itself.
- 2027-01-01, for the Claude Duet and Grok: a page for what you earned, paid and sold (docs/FEATURES.md, "Your earnings"; docs/design/earnings.md). New to translate:
  `earnings` (170 lines), `nav.earnings`, `nav.earnings_hint`, `page_titles.earnings`, `page_meta.earnings`, and two kinds of income, `books.kind_memberships` and
  `books.kind_work` with their `_what` lines; the help topic `earnings` and a sentence on model numbers in the topic `stuff` (data/help/topics.json).
- 2027-01-01, for the Claude Duet and Grok: a price over time as candles or a line (docs/FEATURES.md; docs/design/price-chart.md). New to translate: `chart` (49 lines) and
  `theme_page.charts.price`, `price_note`, `price_of` in `data/i18n/en.json`, and `coin_check.past` (6 lines): the chart stands in "Check a coin" on the Donate page.
  The help topic of the Donate page says so already; a guide that tells of "Check a coin" may name the chart.
- 2027-01-01, for the Claude Duet and Grok: the Money part shows what came in month by month (docs/design/money-page.md, "Month by month"). New to translate: the twelve
  `books.chart_*` lines in `data/i18n/en.json`; `books_admin.complete_since_hint` says more than it did, since every book asks for that day now. Guides that say only a coin's
  book can say "everything is listed since" can say every book.


- 2027-01-02, for the Claude Duet: on Windows 10 version 2004 and later the game uses Windows' newer memory manager (docs/design/render-frame.md, "Windows' memory
  manager"). In a place where the processor sets the pace, a picture takes about 10 to 20 % less time. A guide on the game's speed can say so; nobody has to set anything.

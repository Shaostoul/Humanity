# The top menu, the game buttons, and the Humanity page as the overview

<!-- planned files: data/overview/tiles.json -->

**SUPERSEDED in part (2026-11-02, later the same day): section 4's options are overtaken by the
double top menu, [navigation.md](navigation.md)**, the operator's own direction ("The more we
develop the more I think the going to a single top menu might've been a mistake."). That design
takes A1's grouping as its categories, B1 (the Humanity page is the overview), C1 (Play goes in at
once and says where) and D1 (a Worlds page and a Servers page, the picker their summary), so the
options below are no longer open choices but its inputs. **The findings stand:** sections 1 to 3
(what the menu, the Humanity page and Play and Characters are today), 4d's inventory of what the
Worlds and Servers pages build on, and section 5 (the Characters relayout, built). The questions in
section 6 are replaced by navigation.md's section 16, except question 6 (text size on the TV),
which is BUG-225. **Section 7 (2026-11-11)** is the operator's newer answer for Play: it opens the
game's hub and never goes into the world by itself. **Section 9 (2026-12-19)**: Play's page holds all
of Play, and the Characters, Quests, Inventory and Crafting pages folded into it. **Section 10
(2026-12-20)** is the newest: Play names the realm and its button, and its pages are Avatar (the page
section 9 built, renamed), Your home and Colony. **Section 11 (2026-12-24)** adds the Workshop, and
says why the game has no market. **Section 12 (2026-12-31)** adds the Game page, every place to play in, and
Avatar is only you.

Checked against the code 2026-12-20 (src/gui/pages/avatar.rs, avatar/layout.rs, data/gui/avatar.ron).

**Status (2026-11-02):** a plan with options. Sections 4a to 4d are taste decisions for the
operator: nothing in them is built or decided. Section 5, the Characters page relayout, is decided
(his concrete complaint) and built in the same piece of work.

Read against main at ee0d59ee1 (v0.1547). Sources: `src/gui/pages/escape_menu.rs` (the top menu),
`src/gui/pages/humanity.rs`, `src/gui/pages/showroom.rs` and `where_you_live.rs` (Characters),
`src/gui/pages/title.rs` (the title screen), `web/shared/shell.js` (the website's menu),
[app-bottom-strip.md](app-bottom-strip.md) sections 5 and 7, [two-realities.md](two-realities.md),
[play-characters.md](play-characters.md), [humanity-page.md](humanity-page.md),
`docs/reference/ui-navigation-map.md`, `docs/PAGES.md`.

## 0. The operator's words (2026-11-02, answer 5 of app-bottom-strip.md section 7)

> I feel like the Humanity page was kinda meant to be the overview but we're kinda missing the
> mark. Realistically we need to think about the top menu buttons/pages. I also think we need to
> work on the "game" buttons. Like play and characters. The characters page definitely needs work
> because, it looks confusing right now. The left and right bar areas are small so a lot of text is
> crammed vertically. We need to even things out.

And later the same day, on the plan (relayed by the orchestrator):

> I almost feel like we should have a like... worlds/saves/homes page. I also feel like we should
> have a dedicated servers page. Like listing the ones you're in and possibly like a server
> browser. I'm not sure. Thoughts?

Section 4d answers it.

His screenshot of Characters at 2000 x 1125 showed a 230-point WHO column and a 310-point WHERE
column (both fixed in code), about 1,580 points of starfield between them, the connected server's
whole card stacked in the WHERE column (eleven lines of details, then the three kinds of home each
as a long wrapped paragraph), and the other two servers below the fold.

## 1. The top menu today

`escape_menu.rs` draws one row (it wraps on a narrow window), in this order. Colours are the
group's theme token; a dot separates groups. Snapshot of the whole row at the operator's width:
`tests/snapshots/nav_bar_full.png` (and wrapped at 720 points: `nav_bar_wrapped.png`).

| # | Button | Group colour | Opens | What it is for |
|---|---|---|---|---|
| 1 | Play | sim purple | the world (page None) | repeats the last pairing (a character in a world); none recorded: the picker |
| 2 | Characters | sim purple | the picker (page None) | choose who and where, then Enter |
| 3 | Apps | sim purple | Apps | games on this computer, HumanityOS's own tools, other programs, help and services |
| 4 | Humanity | reality red | Humanity | the mission landing, Governance, Laws, Directory, Donate (its own side list) |
| 5 | Chat | legacy red | Chat | messages, groups, servers |
| 6-8 | Studio, Watch, Files | legacy red | their pages | stream, watch streams, the files people share |
| 9 | Profile | legacy green | Profile (`GuiPage::Profile`) | you as others see you, links, streaming, interests, notes, body and measurements (Market and Organisations have buttons of their own since 2027-01-01) |
| 10 | Home | legacy green | Home | your homestead's design and loops, the household, the animals, where you live |
| 11 | Quests | sim purple | Quests | the game's quests |
| 12 | Tasks | sim purple | Tasks | real to-dos (kanban), with the learn-by-doing chains suggested |
| 13 | Inventory | sim purple | Inventory | the character's backpack and equipment |
| 14 | Crafting | sim purple | Crafting | recipes and the craft queue |
| 15 | Maps | sim purple | Maps | planet, ship, solar system, galaxy, night sky |
| 16 | Dev | tools blue | Dev | bugs, testing, performance, dev tools, planet tuner, Claude |
| 17-18 | Library, How-to | reality red | their pages | what you read; what you do |
| 19 | Settings | settings grey | Settings | everything configurable |
| 20 | Aa | none | none | icons and words, icons only, or words only |

Beside the row, anchored to the window: the notices bell and the help (?) button.

**Where the buttons overlap or mislead (each read in the code today):**

1. **Three doors into the world.** Play (the pairing), Characters (the picker), and the title
   screen's "Enter World" (`title.rs`, which sets the page to None and takes neither the
   pairing nor the picker).
2. **Four pages about "you".** Profile (body, identity, notes, wallet, market), Home (the
   homestead), Humanity's Directory (identity lookup) and, on the Sim side, Inventory. Profile's
   sections are mostly Real; Home is mostly the game's homestead; neither is labelled Real or Sim.
3. **The colours do not mean what the groups say.** Quests, Tasks, Inventory, Crafting and Maps
   are each a group of one in sim purple, though Tasks and Maps serve the Real side too; Library
   and How-to share Humanity's red; Chat, Studio, Watch and Files share a "legacy red".
4. **Game systems sit in the app's chrome.** two-realities.md (operator, 2026-07-16): "The
   character, inventory, and crafting live inside the world, reached from a backpack / in-game
   menu, not from the app chrome." Inventory and Crafting are still top-menu buttons.
5. **Nineteen buttons.** At 2000 points they fit one row; under about 1,500 they wrap to two.

The website's menu (`shell.js`) mirrors it with the native-only entries mapped: Play to the
Download page, no Characters, no Studio, Quests as Onboarding.

## 2. The Humanity page today, and what an overview should show

**Today** (`humanity.rs`, snapshot `tests/snapshots/humanity.png`): a side list (Mission Dashboard,
Governance, Laws, Directory, Donate) and, by default, the Mission Dashboard: the heading and the
mission line, "For you" and "For all of us", a Start here card (Get oriented, See your Laws, Fund
the work, Shape the rules), then long essays (Why this exists, Early days, Our mission, and three
folds: Why it's built this way, What it protects, Built for every situation), How we get there,
Where we stand (the server's live community numbers), Be part of it, and a closing line. It is the
first screen by default (`default_page`). It says what the project is for; it says nothing about
the person reading it, their day, their home or their character.

**An overview of the person's world** (two-realities.md: the app is your real life, the game is a
place you walk into; app-bottom-strip.md section 5: "a tightly packed overview of the
default/demo/active character's stats"):

| Band | Side | What it shows | From (all values the app already has, unless noted) |
|---|---|---|---|
| You | Real | today's tasks, the next calendar event, unread messages, the newest note, Real Me's last measures (Profile > Body), what your homestead needs | Tasks, Calendar, Chat, Notes, Profile, Home (`power_balance`, `water_days_autonomy`) |
| Your character | Sim | Food, Water, Energy, Air, temperature, health, wounds; where they live; the next quest step; crops ready | `GuiVitals` through `hud::vital_rows` (in the world), else the active character's save read once, "as of" its time; quests; `GuiCrop` |
| Us | both | the server's members and who is online, open proposals, the community numbers, the mission in one line | `/api/civilization` (already fetched for Where we stand), Governance |

Each tile is data (`data/overview/tiles.json`, bottom-strip plan 5.6), a word beside every
number, colour never alone, its hint by key, and a click opens the page it summarises. A person
with no character yet sees the demo character labelled Example (plan 5.3).

## 3. Play and Characters today

- **Play** repeats the last pairing straight into first person (`GuiState::apply_last_pairing`);
  with none it opens the picker. Its hint does not say which pairing it repeats.
- **Characters** always opens the picker (`showroom.rs` mode 0): WHO on the left (your characters,
  New character, Name, Edit look), WHERE on the right (Your homes in red, Open Net in green, Closed
  Net in blue), the character on a 3D stage between them, and one Enter bar along the bottom that
  states the pairing ("Enter as Shaostoul -> united-humanity.us (shared)").
- **The title screen's Enter World** enters the world with neither.

Should they stay two? They do two different jobs (go now; choose first), and play-characters.md's
open question 1 settled that Play repeats what you last did. What is missing is that Play never
says what it will do, and that a third door does neither. Options in 4c.

## 4. Options for the operator

Costs are what each takes to build, read from the code today; "an increment" is one agent's
piece of work with its tests and snapshots.

### 4a. The top menu's grouping

**Option A1: regroup the one row by the two realities (recommended).** Seven groups, each a colour
that means one thing, and the game's own systems moved into the game:

`[Humanity]  [Play | Characters | Worlds | Servers]  [Chat | Watch | Studio | Files]  [Profile | Home | Tasks | Maps]  [Library | How-to | Apps]  [Dev]  [Settings]`

Inventory, Crafting and Quests leave the top menu and are reached from inside the world (the
backpack and the in-game menu two-realities.md describes) and from the overview's "Your character"
band. Worlds and Servers join the game group if 4d's D1 is chosen (without them the group is
Play and Characters). 18 buttons with them, 16 without, instead of 19. Cost: one increment (`escape_menu.rs`, its web twin `shell.js`,
`ui-navigation-map.md`, the nav snapshots, a test pinning the order and groups), and a door inside
the world first: today only Inventory has one (the I key, `lib.rs`), so Crafting and Quests need a
key or an in-world menu before their buttons can leave. Risk: someone who used them from the menu
looks for them; the in-world door and the overview's links answer that.

**Option A2: a category row with hubs.** Six category buttons (Overview, Play, Talk, Life, Learn,
Make) each opening a hub page with its pages in a side list, the way Humanity and Dev do now. Fewer
buttons, one more click to most pages. Cost: two or three increments (the hub pages, the menu, the
web twin). Risk: the app had a two-tier menu and category landing pages, and removed both
(v0.196: "single-row nav is cleaner"; v0.699 deleted the unreachable landing pages): this goes back
the other way.

**Option A3: keep every button, fix the meaning.** Same nineteen, regrouped and recoloured so a
colour means one thing (Real, Sim, both, tools, settings), Humanity first. Cost: half an
increment. Leaves the overlaps of section 1 in place.

### 4b. The Humanity page as the overview

**Option B1: an Overview section first on the Humanity page (recommended).** The side list gains
Overview at its top and it is what the Humanity button opens: the three bands of section 2 (You,
Your character, Us) as tiles from `data/overview/tiles.json`, with the mission in one line and a
link to the Mission section. The Mission Dashboard becomes the "Mission" section, every word kept.
Cost: the bottom-strip plan's rungs 4 and 5 (two increments: the tiles and readers with the demo
character; the saved state "as of" and the Real tiles), placed on the Humanity page instead of a
new page. Nothing is lost; the first screen becomes about the person and links out to the mission.

**Option B2: the overview replaces the Mission Dashboard's top half.** The hero, mission line and
Start here stay; under them the three bands; the essays move into folds lower down. One page, one
scroll. Cost: the same two increments, plus a rework of `draw_mission_dashboard`. Risk: one page
doing two jobs (who I am today, and what the project is), which two-realities.md warns against.

**Option B3: split by who it is about.** Humanity stays the collective ("us": mission, community,
governance); Home becomes the person's real overview ("me", as two-realities.md's "Home = your real
life" describes); Characters shows the character's state beside its stage (the Sim side). Cost:
three increments in three places. Closest to the axiom, but it answers "the Humanity page was meant
to be the overview" with "no, three pages are".

### 4c. Play and Characters

**Option C1: keep two buttons, make Play say what it does (recommended).** Play's hint and, on a
wide row, its label name the pairing it repeats ("Play: Shaostoul on united-humanity.us"; with none,
"Play: choose who and where"). Characters is unchanged. The title screen's Enter World becomes
Play (the same pairing logic). Cost: a small increment (`escape_menu.rs`, `title.rs`, words by
key, a test that the title screen and Play enter the same pairing).

**Option C2: one Play button with a "Change" segment.** A split button: the main part repeats the
pairing, an attached segment opens the picker. One fewer top-menu button. Cost: a new split-button
widget in `src/gui/widgets/` and its web class, plus C1's work.

**Option C3: Play always opens the picker,** with the last pairing preselected and Enter focused, so
going in is Play then Enter (or Play then the Enter key). Characters goes away. Cost: small. Costs
the one-click "straight into the game" the operator asked for on 2026-06-16
(play-characters.md 3, "preserves the behavior the operator likes").

### 4d. A Worlds page and a Servers page (the operator's question of 2026-11-02)

**Why they fit.** The picker answers three questions on one screen: WHO you are, WHERE you live,
and WHICH SERVER that is on. Today the WHERE column carries the second and third in full (every
home, every server, a server's whole card, every kind of home), which is why it towers. Pages of
their own for worlds and servers let the picker keep only what a person needs to choose, and give
the rest somewhere to live where it can grow (infinite of X: many saves, many servers). Play then
means "go, with the last character and world", and Characters means "pick".

**What exists to build on (read 2026-11-02):**

- *Saves.* `persistence::SaveSlot`: your own home is `saves/offline_home.json` (`Offline`), and each
  server keeps a save per identity on this computer, `saves/servers/<server hash>-<identity>.json`
  (`Server { server, identity }`, ship homes increment 6); other top-level saves (`auto_save.json`)
  are what the picker's `load_homes` scans today. A `WorldSave` carries its name, the character's
  name and look, its start (`Cabin`, `Homestead`), the time it was saved, the inventory, skills,
  constructions, crafts and game time: everything a Worlds card would show. The picker today lists
  only the top-level saves; the server saves are not listed anywhere a person can see.
- *Where you live.* `where_you_live.rs`: the live save's start and household (Settings > Gameplay,
  the Home page's line), a server's answer (`game_home`: your plot there, or the kinds of home free).
- *Servers you are in.* `GuiState.chat.chat_servers` (the saved list, kept in config.json since
  2026-08-14) and `connections` (one live socket per saved server, `engine/bg_connections.rs`); the
  chat sidebar's Servers section; the picker's Open Net card (the live row plus the saved ones);
  each server's `/api/server-info` (name, description, members, online, in the world, channels,
  the Accord), cached per server (`server_info_cache`).
- *Servers you run.* The Servers page that exists (`GuiPage::RelayControl`, "MY SERVERS", opened
  from the chat sidebar's Servers header): health, actions, the VPS console, a node on this PC.
- *The federation.* Each server's public `GET /api/federation/servers` (its linked servers: name,
  address, trust tier, the Accord, online or not, last seen), already fetched per connected server
  for the Commons (`pages/chat/commons.rs`). federation-ux.md planned the **Federation Directory**
  on exactly this ("Discovery, not auto-add": you discover, you choose to join; trust is never
  chained for you) and never built it.

**Option D1: a Worlds page and a Servers page, the picker their summary (recommended).**

- *Worlds:* one card per place you have a home or a save: your own home on this computer, each
  server's home (from `saves/servers/`, named by its server), any other offline world. Each says
  what it is (a Cabin, a Homestead; the household), who lives there (the character's name and
  look), when you last played, and what is in it (the things you carry, what you have built and
  grown, the game time), with Play here (opens the picker with this world chosen) and, for a
  place with no home yet, Choose where you live. Nothing is ever deleted from it: an erased or old
  save is set aside, as the save code does now.
- *Servers:* the servers you are in (saved and connected), each with its status, how many people,
  its description, the Accord, and your home there ("Where you live here: a Cabin, c2"); the
  servers you run (today's RelayControl page becomes this page's "Yours" part, one servers concept
  in one place, as federation-ux.md wanted); and **Find more**: the Federation Directory, every
  server your servers are linked to, each labelled with whose list it came from ("linked from
  united-humanity.us"), with Add to my list. Before a person adds a stranger's server, the page
  says plainly what that server will and will not have (its operator sees what you send there and
  your public name; your own home and your other servers' saves stay on this computer; a server
  starts you fresh and keeps your home there on this computer; its rules and whether it declares
  the Accord), each fact checked against the code before it is written (the crypto words only
  from `docs/reference/cryptography.md`).
- *The picker* keeps WHO, a WHERE column that is the summary of the two pages (a card per world
  and per server, the selected one's few lines, and "where you live here" with Choose, because a
  first-time player must be able to choose a home and enter from one screen), and the Enter bar.
  The details the picker folds away today move to those pages and the folds become links to them.
- Cost: Servers, two increments (the page with Yours and the servers you are in; then Find more
  with its safety words and a test that it never adds a server by itself); Worlds, one or two
  (listing the server saves needs a reader of `saves/servers/` that names each by its server).
  Each needs its web twin decided: the website can list servers (and already reads
  `/api/federation/servers`) but has no saves.

**Option D2: one Worlds page with two parts,** Worlds and Servers, under one menu button. The same
content as D1 behind one button. Cheaper in menu space; mixes "where my things are" with "who I
can visit".

**Option D3: no new pages; deepen the picker.** The WHERE column's folds open into a third panel
over the stage. The least code; the picker stays three pages in one, the thing this plan is about.

**The orchestrator's view, weighed:** "splitting WHO (Characters), WHERE (Worlds) and WHICH
SERVER (Servers) is what would let the picker stop being three pages crammed into one, and Play
then becomes 'go, with the last character and world, or pick'." Agreed, with one condition the
recommendation keeps: the picker stays the ONE place a pairing is made and stays complete for a
first run (who, a world or a server, a kind of home, Enter), so nobody has to visit three pages to
start playing. The new pages deepen it; they never become steps.

## 5. The Characters page relayout (decided; built 2026-11-02)

**What it fixes:** the operator's "The left and right bar areas are small so a lot of text is
crammed vertically." The picture is
`tests/snapshots/picker_operator.png`. (The worlds column went on 2026-12-31: section 12.)

**The layout, and why.** A person new to tech choosing who they are and where they go needs to see
all their choices at once and read each in sentences, not columns of three words.

**It is rung 1 of the recommended plan (4d, D1), not something D1 throws away.** The WHERE column
is laid out as the summary the Worlds and Servers pages would deepen: one card per home or world
and one per server (the cards those pages show in full), the selected server's few lines, and
"where you live here" with Choose (the part a first run needs on this screen). What is folded away
today is exactly what moves to those pages when they exist: "Server details" becomes a link to that
server on the Servers page, and a home's card gains a link to its world on the Worlds page. The
kinds of home keep their "What it is like" fold here, because it is part of choosing.

- **The columns are shares of the window**, not fixed widths: WHO a fifth (never under 260 points,
  never over 520), WHERE 0.44 (never under 400, never over 1,280), the stage the rest, and the two
  columns never more than three quarters of the window. At 2000 points that is 400, 880 and 720;
  at his window's real size, 2560 x 1387 (his screenshot was scaled to 2000), 512, 1,126 and 922.
  The character stands in the middle of the stage, not of the window (the camera's lens is
  shifted by the stage's offset, `Camera::lens_shift_x`; seen in the running game, the character
  at the stage's middle about 340 points left of the window's).
- **WHO**: the hint reads in two lines; the characters are a list that scrolls on its own (many
  characters), each with the home it lives in under its name; New character under them; Name and
  Edit look stay at the column's foot.
- **WHERE keeps its three coloured parts** (Your homes red, Open Net green, Closed Net blue: the
  trust language of play-characters.md) but uses the width:
  - the homes and the servers are rows of small cards side by side (a grid, so twenty servers
    wrap into rows rather than one long tower), the selected one edged in the accent;
  - the selected server's card shows the few lines a person choosing needs: its name with a
    Connected pill, its description, and how many people (members, online now, in the world);
    the address, version, channels, the Accord line and the admins' note fold behind
    "Server details";
  - the kinds of home are cards side by side, three across at the operator's size (two on a
    small window): each with its name, how many are free, its first sentence, the household
    choice on the card it belongs to (the Homestead's), Choose, and its own "What it is like" fold
    whose words (the whole sentence, the places shared aboard, food, water and power) open in a
    panel under the row at a readable width; the Apartment greyed with why on its card;
  - the note that a server starts you fresh closes the server's card.
- **Every word by key** (`data/i18n/en.json`, `characters.*` and `where_you_live.*`), every
  control with its hint, theme tokens only.

Nothing that was on the page is lost: every fact moved into a card, a pill or a fold.

**His screen, and the text size on it (2026-11-02).** His display is 2560 x 1440, a 65-inch TV
used as his monitor (the orchestrator, relaying him; the screenshot arrived scaled to 2000 x 1125);
the game's window on it is 2560 x 1387 maximized. The layout test treats 2560 x 1440 as his size
and keeps 2000 x 1125, the app's restored 1280 x 720 and 4K. The text is the other half of
"crammed": a 65-inch screen 2560 pixels wide has pixels about 0.56 mm wide (1,439 mm across),
against 0.23 mm on a 27-inch desk monitor of the same resolution, so the picker's small text (the
theme's `font_size_small`, 11.9 px: an em of 6.7 mm on his screen) seen from 2.5 m looks about 0.58
times the size it does on that desk monitor from 0.6 m (0.72 times from 2 m, 0.48 from 3 m).
Everything on the page is drawn from the theme's sizes, so a scale for the whole app would fix it,
but **the Settings > Appearance "Font Size" slider does nothing today**: `settings.font_size` is
saved and loaded (config.rs) and read nowhere else (2026-11-02). The fix is app-wide (egui's zoom
factor, or the theme's sizes from that setting) and is noted for the operator, not built here. The
picker is ready for it: the layout test also runs at 1707 x 960 points, his screen with everything
half again as large, and the WHERE column still fits without a scroll.

**The website:** it has no Characters page (no game runs in a browser; its Play goes to the
Download page). Its one mirror of a part of this page, the chat's "Where you live" window
(`web/chat/chat-home.js`), already shows the kinds of home as a short list in a centred window, so
it has no narrow-column problem to fix and keeps its shape; noted here so the difference is
written down (dual-UI parity).

## 6. Questions for the operator

1. **The top menu (4a):** A1, A2 or A3? Recommended: A1.
2. **The overview (4b):** B1, B2 or B3? Recommended: B1, built as the bottom-strip plan's rungs 4
   and 5 on the Humanity page.
3. **Play and Characters (4c):** C1, C2 or C3? Recommended: C1.
4. **A Worlds page and a Servers page (4d):** D1, D2 or D3? Recommended: D1, Servers first (it
   gathers three things that exist into one place: the servers you are in, the servers you run,
   and the planned Federation Directory), then Worlds.
5. **The Characters relayout (5)**, built as rung 1 of D1: the shares (a fifth and two fifths) and
   the folds are the parts most open to taste; say if a fact folded away should be on the card.
6. **Text size on the TV (5):** the Font Size setting does nothing yet. Recommended: make it scale
   the whole app (egui's zoom), with a starting value that suits a 65-inch screen from the sofa,
   its own small increment; the picker's layout already holds at half again as large.

**Taken together, the recommendation** is one shape: Humanity is the overview (B1); the game group
is Play (goes, and says where), Characters (the pairing screen, its WHERE column a summary), Worlds
and Servers (the depth) (C1 and D1); and the menu's colours mean one thing each, with the game's
own systems inside the game (A1). Built in rungs: the Characters relayout (done), Servers, Worlds,
Play's words, the menu, the overview.

## 7. Play as the game's hub (built 2026-11-11; its cards replaced by the pages themselves, section 9)

The operator, 2026-11-11: "Let's turn the play page into the MCP/overview of all the dedicated game
related pages. Then we can have the dedicated sub-pages of the game. Let's remove clicking play
immediately starting the game. We need to make more use of the play."

This settles section 3's two doors differently from C1: Play no longer goes in at all. A press on
Play in the top menu, of any length, opens Play's page, and the page is the game's master control
panel (`src/gui/pages/avatar.rs`):

- **The world you will enter**, a magenta tint section (the Play category's purple): who and where
  was played last, in words, and **Enter the world** (a click, or Enter on it). It and the
  Characters picker's Enter bar and the title screen's Enter World are the ways in, each a button
  pressed on purpose.
- **A card per game page**, each a tint section in its own colour (red, green, blue, cyan, yellow,
  round again), up to three across: the page's name, a live summary of what is in it now (each
  page's `hub_summary`, read from what the app already holds: no file read, no scan of the saves),
  and its Open button. The cards are Play's row in `data/gui/navigation.json`, every item that
  opens something, in the file's order, so Worlds and Servers get their cards the day their pages
  exist. A card's page opens as a step from the hub: Escape on it comes back.
- **Removed:** navigation rung 2's press and hold (800 ms straight into the world), its
  `timings.play_hold_ms`, the page's "Or press and hold Play" line and its test. The menu file now
  refuses a `play_hold_ms` (`navigation_tests.rs`), and `escape_menu_tests.rs`
  `play_only_opens_its_hub_and_the_hubs_button_enters` holds that a press held two seconds still
  only opens the hub.
- **The website:** no game runs in a browser, so the website's Play still opens /download and has no
  hub; its Inventory and Crafting pages are its own (the website's Inventory is the real-life
  inventory, with its own red, green and blue sections already).

## 8. Inventory in columns, with Crafting and the fleet (rungs 1 to 3 built 2026-12-19; the columns are Play's since section 9)

The operator, 2026-12-18, asked how Play's pages could come down to a few (relayed by the
orchestrator, verbatim):

> I'm trying to think of how we could possibly remove this directory page and instead maybe just
> have two to four buttons on the play button. I feel like we have two categories of things that
> must happen in-game vs those that can happen out of game. I was thinking the inventory page could
> be three or four columns. Like one column for the player gear and home inventory. Another for
> fleet inventory? Another for crafting? The fleet inventory could show the infinite symbol for
> available stock and then have another value next to it representing what the player has consumed
> or provided for the fleet. Then down the road the fleet could end up with real stock numbers so
> lead could run out, or whatever. Giving players things to focus on. At the very least the fleet
> always needs resources for producing ammo and gear players lose while on missions. The Play
> directory feels excessive if we can get this down to 1-3 pages.

So Play keeps three pages: Play (the hub, section 7; Quests and the Characters picker fold into it,
its own rungs), Your home (the home from outside the game; Ship status folded into it on
2026-12-18), and Inventory, which takes in Crafting.

**The layout.** Inventory's sections stand in four columns, left to right:

1. **You**: your body and what you carry (health, food, water, energy, weight and volume), what you
   wear, and your pack (the place tree's `person` entity with its backpack).
2. **Your home**: the home's storage (every other entity of the place tree: the home's rooms, its
   containers and built chests), the garden, the mining drones and the vehicles.
3. **The fleet**: what the fleet holds and your part in it. While the server's supply is unlimited
   (the operator's rule of 2026-10-04, `fleet_ledger.rs`), each kind shows ∞ (a glyph the egui font
   draws, `docs/ai/code-patterns.md`) with what you used beside it and what you gave, then the
   ledger's headline (in the red or in the black), Take a meal and Give at a fleet store, and held
   gives.
4. **Crafting**: the recipe book (the kinds, the recipes, the chosen recipe opened in place, the
   queue), which today is its own page.

Which section stands in which column, and in what order, is a data file (`data/gui/inventory.ron` (renamed `data/gui/avatar.ron`, section 9),
editable in Notepad and from the page, like `data/gui/your_home.ron`). A window too narrow for the
columns side by side (a phone held upright) shows one at a time with the column picker
(`widgets/one_pane.rs`), as Crafting does with its own columns today.

**Rungs**, each checked working before the next:

1. **The columns.** The sections move into their columns as they are; the place tree splits between
   You and Your home; the selected item's card opens in the column it was picked in.
2. **Crafting folds in.** The Crafting page's columns become one column (the kinds as a row of
   choices over the recipes, the chosen recipe opened under its row, the queue under the list).
   The Crafting page goes (`GuiPage::Crafting`, its menu entry, its wall screen cells), and every
   way that opened it opens Inventory with its Crafting column shown (on a phone, that column
   picked). The website mirrors it: the recipe book becomes a section of its Inventory page and
   /crafting goes.
3. **The fleet's stock.** The fleet column as a table: each kind the ledger counts
   (`data/ship/fleet_ledger.ron`: meals, power drawn and returned, items given), ∞ in stock, and your
   used and given beside it, in the red or in the black.
4. **Per good (later).** The relay sends a player's totals per good, so the table lists each good
   you used or gave (lead, steel, rations), not only each kind.
5. **Real stock (later, the operator's "down the road").** With the server's supply set to stocked,
   the column shows the fleet's real numbers, and the fleet's standing needs appear: the materials
   for the ammunition and gear players lose on missions, so lead can run out and players have
   something to bring in. Planned in [ship-homes-and-logistics.md](ship-homes-and-logistics.md),
   the fleet ledger's "Left for later".

## 9. Play holds all of Play (built 2026-12-19; the page is Avatar since section 10)

The operator, 2026-12-19, looking at the Play corner's page (relayed by the orchestrator, verbatim):
"How about instead of just a menu we actually move all of the data onto the play page? I'm sure
it'd all fit quite nicely with how much optimizing we're doing. I have such a big TV that I use."
(65 inches at 2560x1440, about four feet away.) It supersedes section 7's cards and section 8's
"Play keeps three pages": the page holds what every Play page held, as working sections, not links.

**The page** (`src/gui/pages/avatar.rs`):

- **The title row**: the page's name, Collapse all, Expand all, Start collapsed, Arrange, and
  Creative mode where the play mode allows it, with a line saying whether planting and crafting use
  things up.
- **The banner**, a magenta tint section: the world Enter the world goes into and who goes in, in
  words; a button per character saved on this computer (the character, and their home where its
  name differs), which chooses them for Enter the world; Choose who and where (the full character
  picker, the Characters page's job); and Enter the world. On a phone it says why there is no world
  (the hardware-notice rule). The saves are read once a run, not per frame.
- **The columns**, from `data/gui/avatar.ron` (Notepad, or Arrange; `avatar/layout.rs`, which was
  Inventory's): **You** (since 2027-01-02 the picture of you first, `avatar/picture.rs`; status, equipment, pack), **Your home** (`home`: how it stands and what
  needs you, drawn by `your_home.rs` with the same functions as its page; then storage, the
  garden, mining, vehicles), **Quests and the fleet** (`quests`: the quest cards, Available,
  Completed and the chain window; then `fleet`) and **Crafting**. Each column scrolls on its own.
  A column needs at least 420 points (`column_width` in the file): the fleet's table and a quest
  card need about that much, and at Inventory's old 320 they ran into the next column. As many
  columns stand side by side as fit at that width, and those that do not stand under the first
  ones, in order (`avatar.rs` `across`): his TV at 2560 shows all four, a window or wall screen
  1280 wide shows three with Crafting under You. Only where not even two fit (a phone held
  upright) does it show one at a time with a button for each (`widgets/one_pane.rs`). Nothing
  drawn in a column, words or frames, may reach the next at 2560, 1280 or 900 points
  (`avatar_tests.rs`, `nothing_in_a_column_runs_into_the_next`, on the snapshots' demo state; the
  reflow: `a_window_with_room_for_three_columns_shows_three`). So a section fits whatever column it
  is in: the garden's grow-area tiles and the asteroid cards stand as many across as fit
  (`inventory.rs` `AREA_TILE_LEAST`, `ASTEROID_CARD_LEAST`), a tower's title row and a picked
  item's Move to row wrap, and the mining map keeps its labels inside it. Checked against the code
  2026-12-19.

**Opening at a section.** Whatever opened a folded page opens Play at the section it showed
(`GuiState::go_avatar_at`, `shell.avatar_focus`): the I key at Status (the vitals step still finishes
there), a chest's Store at storage, the Map's asteroid at mining, the Mission page's Get oriented
at the quests. The column scrolls to the section, and where one column shows, that column is chosen.
Wall screens, notifications and room actions that showed a folded page show `page:play`.

**Your home keeps its own page.** Its section on Play is the top line, the status band and what
needs you; a press on a tile or a job, or Your home's full dashboard, opens the page at that part.
What stays on the page needs the whole width at 2560x1440: the crops machine by machine (25 beds,
seven across, about 1000 points tall), the power chart and the graphs over time, and the machines'
controls. In one of four columns about 620 points wide the crops alone would stack several screens
deep. If the dashboard comes down to what a column holds, it folds in too.

**Gone, with no aliases** (the no-duplicate-pages rule and the names rule): `GuiPage::Inventory`
and `GuiPage::Quests`, the Characters, Quests and Inventory items of Play's row and realm (the realm's
Doing group with them), `data/gui/inventory.ron` (renamed: now `data/gui/avatar.ron`, with the sections
`home` and `quests` added), the hub's cards (`play::cards`, each page's `hub_summary`), and the
help topic `inventory` (its words are the `play` topic's). Worlds and Servers stayed in Play's row,
planned (section 4d), until the Game page took their place on 2026-12-31 (section 12).

**The website** mirrors it as far as a browser can: `/inventory` became `/play` (`/avatar` since section 10; `avatar.html`,
`avatar-app.js`), and the website's Play tab opens it (it opened /download before; /download is now an
entry of its own outside the rows, so its path still names it).

**The website's Play is an example of the desktop's (2026-12-19).** The operator, looking at it on
his TV that day (relayed by the orchestrator, verbatim): "The play page on the web looks, weird. I
see the four columns but, we don't really have any gear or inventory for the home. Let's fill things
out. Furniture, cutlery, machines, etc. We can do an example version on the web since people can't
really play through the web." Until then it showed the website's own editable lists of items and
equipment, kept in the browser (`hos_inventory_v1`, `hos_equipment_v1`), mostly empty. Those are
gone, with their Clear button and export and sync entries on Settings and chat's device sync (the
names rule and the no-duplicate-pages rule): the things a person really owns are the Stuff page's
job.

**The top of these pages since 2027-01-01** ([page-walk-2027-01.md](page-walk-2027-01.md)): the title with its Example badge, one line that
says what the page is and what it is in the desktop app, and Get the desktop app; on Your home a picture of a home first. The
line beside a light bulb, the tinted banner and the sentence on Stuff, which said the same three times, are gone, and a card
that could only say "in the desktop app this card shows..." is not drawn.

- **The page** shows what a new character of the default start sees on the desktop's Play, read
  only: an Example badge by the title, Collapse all and Expand all; the magenta banner, where Enter
  the world becomes Get the desktop app, saying this is an example and that in the desktop app it
  is your own; then the same columns and sections from `data/gui/avatar.ron`, in the same tints.
  Status shows a new body's needs and the pack's weight and volume; Equipment its empty slots, with
  a line saying the everyday clothes worn under them are not listed (body heat counts them,
  `BASE_OUTFIT_CLO`); the backpack the start's kit; How your home stands the start's home, its
  furniture and machines room by room; Home storage the home's rooms and what each keeps; then the
  garden's grow areas, the asteroids, the vehicles, the opening quest with its steps, the fleet's
  ledger (and the recipe book until 2026-12-24, when it went to the Workshop, section 11).
- **The data** is `data/game_example.json`, written by `scripts/gen-game-example.js` from the
  files the game reads (its header names each): the default start in `data/homes/starts.ron`,
  its kit weighed in `data/items.csv`, its household's `data/machines/home_cell.ron` over the
  catalog, its storage `data/places/seed.json`, `data/asteroids/belt.ron`, the opening quest and
  `data/ship/fleet_ledger.ron`; a new body's needs and the pack's capacity are Rust defaults, read
  out of the source and refused loudly if they move. CI runs `gen-game-example.js --check` and
  `scripts/tests/game-example.test.js` (fresh, the desktop's columns, a filled-out storage, and
  nothing in storage a quest asks the player to gather). The desktop's snapshots fill their backpack
  from the same kit (`ui_snapshots.rs` `demo_state`).
- **The layout** follows the desktop's: as many columns of at least 420 pixels as the window holds,
  the rest under the first ones in the same order (`avatar-app.js` `across`, the window's width as
  `avatar.rs` takes the panel's): four at 2560, three at 1280 with Crafting under You, one at a time
  with a button per column on a phone. Each column scrolls on its own. Checked against the code
  2026-12-19.
- **The home it shows is the game's.** The storage was filled out for it the same day, in the
  game's own data so every new character's home has it: the kitchen's dishes, cutlery, pots and
  pans, linens and pantry; a Bedroom with the bed's linens, a wardrobe of spare clothes and the
  nightstand drawer; the workshop's garden tools and cleaning cupboard; the bathroom's towels and
  toiletries and the laundry's detergent. New items' masses:
  `docs/reference/research/2026-12-19-home-items/README.md`. The old rooms and their containers
  keep their places in the tree (a save's storage names a container by its place), the new ones
  follow them.

## 10. Play's pages: Avatar, Your home and Colony (2026-12-20)

The operator, 2026-12-20 (relayed by the orchestrator, verbatim, in order):

- "What if we do play, avatar, and home at the play area? I want a few buttons, maybe 1 or 2 more but,
  I feel like we could do better. Thoughts? Kinda like how we separate areas of concern. Play seems
  kind of redundant or extra at that point but, I feel like it is important too to signify that the
  bottom left isn't real-life."
- "Play should probably still be a button, like life, system, and society. I feel like we're getting
  closer. I like that it goes home then ship. How do you think we'd add Earth to it? Would it stay
  under ship or should we change it to colony? Then any planet, asteroid, station, etc. could be
  considered a home."
- On the Market: "I feel like we should incorporate the market already. That way we can start testing
  trading between players."

The shape: **Play** (the corner's word, Game since 2026-12-29, a button like Life's, opening its own page since
2026-12-21: Avatar until 2026-12-31, the Game page of section 12 since; navigation-redesign.md 13.22 and 13.42), **Avatar**,
**Home**, **Colony**, **Market**, then the door into the world. The corner and its buttons are the four
corners' ([navigation-redesign.md](navigation-redesign.md)); the pages are this section's, each a page
of its own, built in that order, one working before the next.

**Avatar (built 2026-12-20).** Section 9's page, renamed, since "Play" now names the realm rather than
a page: `GuiPage::Avatar`, page id `avatar`, `src/gui/pages/avatar.rs` (+ `avatar/layout.rs`,
`avatar_tests.rs`), `data/gui/avatar.ron`, the words' keys `avatar.*` and the help topic `avatar`; on the
website `/avatar` (`avatar.html`, `avatar-app.js`, its classes `game-*`, and `data/game_example.json`
from `scripts/gen-game-example.js`). `GuiPage::Play`, page id `play`, `pages/play.rs`,
`data/gui/play.ron` (renamed), the keys `play.*` and `/play` went with no alias (the names rule); the deploy
removes the website's old files (`scripts/sync-web-root.sh`). The Play category's page in the two rows
is Avatar, so pressing Play opens it there as well; the wall screens that showed `page:play` show
`page:avatar`. Everything section 9 says of the page holds under its new name. What leaves it for the
pages after it is said with each of them. Checked against the code 2026-12-20.

**Skills on Avatar (2026-12-20).** The brief lists skills among Avatar's ("Characters, health, gear,
what you carry ..., skills and Quests"), and the game's skill sheet stood on the Profile page, a page
of real life. So the sheet (every skill by family, its stage in words, what it lets you do, the next
stage and the bar to it, why the last practice gave what it gave, the guide for the stage) and the
abilities under it (Cast, energy, recharge) are a **Skills** section of Avatar's, under You in
`avatar.ron` (`src/gui/pages/avatar/skills.rs`, which was `profile_skills.rs`; the abilities' words came
out of the code into `avatar.ability_*`), and Profile has no Skills part. The skill rows are built on
the frames that draw Avatar, one rule for the sheet and the recipe book (`skills_mirror::read_this_frame`).
The website's Avatar example draws the section as a new character's: every family with its skills, each
Untrained (`data/game_example.json` `skills`). The website's Profile Skills tab is a different thing and
stays: the real-life twin ([skills.md](skills.md) section 5), your own record of where you stand in real
life; the app's Profile has no real-life twin yet. Checked against the code 2026-12-20.

**Your home (built 2026-12-20).** The brief: Home is "Your home as it is", where you wake and keep your
things (the barracks bunk of the launch's desert outpost will be one more home to wake in, later, not
built). So the page keeps its name and its dashboard: `GuiPage::YourHome`, page id `your_home`,
`src/gui/pages/your_home.rs` (+ `your_home/`), `data/gui/your_home.ron`; the corner's Home button opens
it. What changed is where the home's things are kept. Avatar's Your home column (its home section,
drawn by `your_home::section`, then storage, the garden, mining and the vehicles) left Avatar, since
Avatar is you and these are your home's: the home section went (it repeated this page's own top line,
status band and Needs you), and the other four are one new widget here, **Your things** (`things` in
`your_home.ron`, shown, hidden and moved by Arrange like the rest; last by default, under the
dashboard), under its own heading (the widget's picture, "Your things", and a hint saying what it
holds), the sections side by side, as many as fit at the layout's card width, in the order the
file's `things` lists them, drawn by inventory.rs's own `section` with its own `before` and `after`
(the item card, the garden and the mining windows). It shows even before the home's view is built,
since the places come from the save. Avatar keeps You, Quests and the fleet, and Crafting (which went to the Workshop on 2026-12-24, section 11; Skills have its column). What opened Avatar at
one of them opens this page there (`GuiState::go_your_home_at`: a stored chest's Open storage at
`things/storage`, an asteroid on the Maps page at `things/mining`, the prefix keeping them apart
from the dashboard's own Storage widget), scrolled to that section and outlined a moment. The
data they read moved with them: the Garden data (`engine/garden_mirror.rs`) and the home's view are
built while Your home is drawn, on the main screen or a wall screen, no longer for Avatar.

Two things left as they were, for the operator to decide. The Garden section's buttons (plant, harvest,
hoe, mulch, pollinate) came with it, so this page now holds hand jobs that its dashboard, by
[companion-play.md](companion-play.md) section 3, only lists ("Each is a line, never a button"); and
the Garden section's tiles per slot sit on the same page as the crops widget's tiles per place, two
views of the same crops. The end point is one: the crops widget's tiles, with the hand jobs as buttons
only where the character can do them (in the world, beside the plot). Until he chooses, both stand as
they were on Avatar, moved, not changed.

**The website's Your home** (`/your-home`: `web/pages/your-home.html`, `your-home-app.js`) is an
example like Avatar's: in `your_home.ron`'s order, where the status band stands the home as the default
start gives it (who lives there and what stands in each room) across the whole width, and where Your
things stands, its heading and the home's storage, garden, mining and vehicles as cards; the widgets
that read a running world say they are the desktop app's. The sections both pages draw are one file, `web/shared/game-example.js` (and
`game-example.css`), and `data/game_example.json` carries both layouts (`avatar_layout`,
`your_home_layout`). Checked against the code 2026-12-20.

**Colony (built 2026-12-20).** The brief: "the place your home stands in: the mothership today, later
the desert outpost, a station or an Earth town", worded "so it fits any colony, not only a ship". So the
page is about the place and never names a ship: `GuiPage::Colony`, page id `colony`,
`src/gui/pages/colony.rs`, its widgets in `data/gui/colony.json` (Notepad, read again when saved), the
corner's Colony button opens it (Play's realm group `your_place`, after Your home), and on the website
`/colony` (`colony.html`, `colony-app.js`), an example like the other two.

**The colonies are data (2026-12-21, [colonies.md](colonies.md)).** The operator: "let's start with 2
colonies. The first one is Earth and the other is the mothership." Each colony is a file in
`data/colonies/`; a switch at the top of the page names them, yours first and marked "(your home)",
then the rest A to Z, and the cards below are the chosen colony's: those of the layout file that fit
its kind (a ship: power, captain, crew, hangars; a planet: the planet; both: where you live and the
way to the Map). Its widgets, as many cards across as fit at the file's `card_width`, each in its tint
with its picture and hint:

- **Where you live**: whether your home is in the colony shown ("Yours is the first one at the top"
  when not) and, in the mothership, its address, the one the Map's Find knows it by ("Home 3, Street
  16": `humanity_ship::finds::address` over the ship as it stands); while the home is put away it
  says so.
- **The planet** (a planet colony): how many km across it is, its gravity against Earth's and the
  length of its day, read from the planet file the game draws it from (`data/planets/earth.ron` for
  Earth).
- **The colony's power**: its plant (`data/ship_power.ron`, copied from the data store on the frames
  that draw the page, `world.colony_plant`), whether your home is tied to it, what your home draws
  and gives back now, and the meter's totals. These rows were Your home's power widget's (the Ship
  status page's, folded into Your home on 2026-12-18), so they left it: Your home keeps its own power
  (made, used, stored, the one flow chart in which the colony's feed is one band, and the graph's
  drawn and given-back lines), since that is the home's; the meter on the colony's plant is the
  colony's. Ship status's water and air were the home's own already and stay there.
- **The yard** (2026-12-22, [ore-to-parts.md](ore-to-parts.md) rung 7): the sector of the ship's next ring being
  laid and how much of the ring there is, the rock coming in, what sets the pace, the days left, and what your home
  gave, with a press that sends one tonne or ten of its iron, steel or nickel (`world.yard`, `systems::yard`,
  `data/ship/yard.ron`).
- **Find your way**: a button to the Map, whose Find and Directions (Maps increment 4, 8101f7c70) find
  the colony's places, streets, homes, rooms, lifts and hangars; nothing of the map is drawn here.
- **The captain**, **The crew** and **The hangars**: spaces the crew-with-lives and logistics lanes
  fill. Hidden since 2027-01-01 (`"show": false` in the file), because a card that says nothing is there yet
  teaches nobody anything ([page-walk-2027-01.md](page-walk-2027-01.md)): whoever fills one shows it.

The page has no Arrange control yet: the file is how its widgets are shown, hidden and moved, a gap
logged in [in-app-ops.md](in-app-ops.md) (the plan: Your home's Arrange lifted into a widget both
pages share, rather than a third copy). On a phone it says which lines read the 3D world, which is
not on phones yet (the address, the power meter, the air and the yard), and shows the rest. The website's example draws
the same switch and cards from `data/game_example.json` (`colonies`, `colony_layout`,
`colony_plant`), its Map button the website's own Map page, and says what the desktop adds (the
address, the meter). Checked against the code 2026-12-21.

**Play's Market (built 2026-12-20, gone 2026-12-24).** The game's trading left Life's Market for a page of Play's
under the two-realities rule ([two-realities.md](two-realities.md)): the game's things are Play's and real goods
Life's. Life's Market (`GuiPage::Market`, `/market`) keeps the real listings and says where game items are
traded; a listing carries no Make an offer (Message the seller stays). The page's place in Play became the
Workshop's, and the game has no trading since 2026-12-24: section 11.

## 11. The Workshop (built 2026-12-24)

The operator, 2026-12-24 (relayed by the Desktop pages session, verbatim), once every page was listed and two
of them were named Market:

- "For play, let's change the market to the laboratory. That'll make it less confusing. Or even the workshop
  that's in ever player home. We could have a communal lab for bigger projects too. Could be for like
  modifying/creating/designing gear/loadouts."

He gave two names and did not say what becomes of trading between players. What this plan chooses, and why:

- **The page is Workshop.** Every home has one already (the pod's Workshop and Printers rooms,
  `data/ship/home_pod.ron`), so the page is named for a place a player stands in. **The colony's laboratory** is
  its second part, for what no home can make.
- **The game has no market.** Trading stood on Colony for part of the same day, until the operator took money and
  trading out of the game ("Let's keep anything involving money to the real world only.", [ship-stores.md](ship-stores.md)).
  One page is left with the name Market, Life's.
- **Crafting leaves Avatar for the Workshop**: one place to make things, not two. Avatar is you: how you are,
  what you wear and carry, your skills, your quests.

Play's pages are then Avatar, Your home, Workshop, Colony.

**The page.** A switch at its top names its parts, as Colony's names the colonies:

| Part | What it holds | From |
|---|---|---|
| **Your workshop** | the benches and machines of your home; the recipes; the recipe chosen, with its Craft button or its machine; what is under way | Avatar's Crafting column (`crafting.rs`, whose parts the page's columns draw) |
| **The colony's laboratory** | the machines the ship shares, and what they make; today that is the dock's printer with the 21 vehicles and the tug, kept out of the first part | the machines marked `shared` in `data/machines/catalog.ron` |
| **Gear** (rung 3) | the loadout designer | [loadouts.md](loadouts.md) section 9 |

Wide, a part stands in three columns: the benches, the recipes, the recipe chosen over what is under way.
Pressing a bench shows its recipes alone. Where only two fit (a phone held sideways) the bench is picked from a list
over the recipes, and where one fits there is a button for each, and it opens on the benches (2027-01-01: a phone
opened on over a thousand recipes). Each bench is a card with a drawing, `data/gui/pictures/bench_<name>.svg`, its
name the one the recipes use without the `_0`; one without a drawing shows its name alone. `data/gui/workshop.json` holds the columns, their
words and the least width of each; a machine is in one part or the other by its own `shared`, so no layout file
lists them (checked against the code 2026-12-24: `src/gui/pages/workshop.rs`).

A bench's card says whether your home has it, whether it has power, how many things it makes, and what it is
doing when it works by itself. What a machine keeps in stock is still set on Your home, where the home's loops are.

**The rungs.**

1. **Play's Market goes** from both, with no redirect (the names rule). Built 2026-12-24.
2. **The Workshop**, its first two parts, in the app and as an example on the website. Crafting leaves Avatar. The
   quests' steps and the guides that say where to craft are changed in the same landing or listed for the docs.
   Built 2026-12-24.
3. **Gear**: the designer's first cut, after the body as a host (loadouts.md rungs 1 and 2).
4. **The laboratory's own projects**: things several people build together, each giving parts and work. The first
   is worth making when a second player can stand beside the first; its plan is written then, from what the yard's
   gifts (`data/ship/yard.ron`) already do.
5. **In the world**: E at a bench opens the Workshop at that bench, and the Workshop's own screen on its wall.

## 12. The Game page (built 2026-12-31)

The operator, 2026-12-29: "Yeah, Play just takes me to the avatar page." Which world a person goes into was asked in
two places, a banner on Avatar and half of the character picker, and neither was called what it is. Agreed with the
operator the same day: the corner is named Game, its page holds every place a person can play in, and Avatar holds only
you. The corner and the band beside it ("Start", "Continue") are the menu's ([navigation.md](navigation.md)); this is
the page.

**What stands on it**, one screen without a scroll at 1280 by 720 and at the operator's own size of words:

1. **The world you were in last, large**: its picture, its name, who goes in, and one button, Continue. Start, for
   somebody who has not played yet. Beside it "Who plays" opens the character picker. While the 3D world is still being
   built after the press, how far along it is stands in the button's place (`src/engine/world_prep.rs`).
2. **Waiting for you**, at most three lines: what needs a hand in that home, a home that is a server owner's for the
   asking, and the quest under way. The operator, 2026-12-29: "No one is going to have a home on the mmo to have
   plants. Are they still going to get prompts?" So a line is only ever about that world and only what is true for
   this person in it, and with nothing waiting the whole part is gone.
3. **The other places**, a card with a picture each: your own worlds, the one you can still make, and your servers with
   how many people are in each world; then a friend's server, added by its address.
4. **The gear on a place** opens its rules in plain sentences (Peaceful or Combat first), a server's own words, and on
   the server you are connected to where you live (`where_you_live.rs`, as the picker had it). On the world you have
   not made yet it opens the kinds of home.

**The character picker asks only who.** Its second column went; the bar along the bottom still says where the chosen
character goes, and whoever is made from "Make it" gets the home picked behind that card's gear.

**What is data**: `data/gui/game_page.ron` holds the pictures (one for each kind of place, and one for a server by its
address), the sizes and how many lines may wait. It is read again when it is saved.

**A phone** shows the places, and says what the 3D world needs where the large button would be.

**The website** (`/game`) shows the server it belongs to, large, as that server describes itself (`/api/server-info`),
with the download where the app has Continue.

**On a server whose shared world is not open to everybody** (2027-01-01), both say under their first words what anybody can do right away and who may
come into the shared world: a small group first, with the way to ask; visitors too; or nobody for now (flood-defense.md section 15, `draw_who_may_enter`).

**Still to come**: a picture of your own last view, taken as you leave a world, in place of the shipped one; and what
waits in a world that is not running, kept in its save.

Checked against the code 2026-12-31 (`src/gui/pages/game.rs` and `game/`, `src/gui/pages/showroom.rs`,
`web/pages/game.html`).

## 13. Armed and armored: the foot of Avatar's Equipment (built 2026-12-31)

The operator, 2026-12-29: "I guess armory is part of avatar". So there is no Armory page: under the slots, Avatar's
Equipment says (`src/gui/pages/avatar/gear.rs`):

1. **What your clothes and armor keep off**, each kind of harm with its share, from everything worn together (the number
   the combat uses, `EquipmentRegistry::armor_from_worn`).
2. **The weapons in your backpack**, each with what a hit does and how far it reaches, and Hold.
3. **Ammunition**, how much of each kind is carried. No weapon uses it up yet.
4. **Saved sets**: what you wear and hold, kept under a name and put on again with one press
   (`crates/humanity-systems/src/saved_sets.rs`). A set names things and holds none: it is put on out of the backpack, each
   thing by the same rule as one thing is, what was on goes back into the backpack, and what is missing is named. What was
   borrowed is never in one. They are the app's, in config.json (`saved_sets`), so every character can use them.

A part with nothing to show is not there. The sets are the first and simplest loadouts of [loadouts.md](loadouts.md), whose
designer (section 9) will keep each one as a file of its own.

**Still to come**: the racks of an armory in the world opening Avatar here; a set put on at home out of the home's storage.

Checked against the code 2026-12-31 (`src/gui/pages/avatar/gear.rs`, `src/engine/frame_settles.rs`).

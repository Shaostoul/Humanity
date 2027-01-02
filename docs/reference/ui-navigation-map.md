# UI Navigation Map

**Checked against the code 2026-12-11:** rewritten from `data/gui/navigation.json`, `docs/PAGES.md`,
`src/gui/pages/settings.rs` and `web/shared/shell.js` as they are today. The old map predated Stuff
(2026-12-10), Music (2026-11-13), Your home (and Ship status, which folded into Your home's power,
water and air on 2026-12-18, so it is no page now), Trade's merge into Market (2026-11-27),
the website's phone bar and `/menu` (2026-12-01) and the Apps rename; its web tree named Platform
and Tools, and its OPEN items named `GuiPage::Cosmos`, `Trade` and `Recovery`, none of which exist.
**Again 2026-12-31:** Play is called Game, and opens the Game page (`/game` on the website): the worlds you can play in.
**Again 2026-12-20:** Play's block and the website's rows follow `navigation.json`: Play opens the
Avatar page (the Inventory, Crafting, Quests and Characters pages folded into it), at `/avatar` on the
website. **Again 2026-12-19:** Ship status is gone from `data/gui/navigation.json` and `src/gui/dispatch.rs`;
the tree below never listed it, and its Your home line no longer says "read only" (the machines'
controls have been on the page since 2026-11-29).
**Again 2026-12-26:** Play's, Dev's and Settings' blocks follow `navigation.json` and `SECTIONS` in
`src/gui/pages/settings.rs`: the Workshop and Colony pages, Developer mode, Settings' 16 sections and the Theme
page; and the website starts with the four corners on a computer.

> Built 2026-08-16 from a full survey of both surfaces (operator request:
> "create like a tree graph so we can easily see where everything connects...
> we're partially looking for mismatched names"). Companion to
> `docs/PAGES.md` (the page REGISTRY: what exists). This file maps how pages
> CONNECT and what each entry point is NAMED, because a button saying one
> thing and its page saying another is exactly how users get lost.

**The source of truth is the data file.** Both apps' menus are drawn from
[`data/gui/navigation.json`](../../data/gui/navigation.json): the desktop reads it
(`src/gui/navigation.rs`, drawn by `src/gui/pages/escape_menu.rs` and the Menu page
`src/gui/pages/menu/`), the website gets a generated copy in `web/shared/shell.js`
(`node scripts/gen-navigation.js`). When the trees below and that file disagree, the file is right
and this map is stale. The design: [navigation.md](../design/navigation.md) (the double menu) and
[navigation-redesign.md](../design/navigation-redesign.md) (the Menu page, breadcrumb and phone bar).
How the frame draws it: [gui-architecture.md](../design/gui-architecture.md).

## The native tree (the product; the website mirrors it)

Two rows since navigation rung 2 (2026-11-03). The PRIMARY row: Back and Forward, the ten
categories in the file's order (the operator's of 2026-12-11: Life, Stuff, Chat, Humanity, Apps,
Library, Game, Dev, Cheats, Settings) (each a page of its own), the Aa cycle, the notices bell and help.
The SECOND row: the items of the category of the page on screen, or of another category while the
pointer rests on its button (the preview, 200 ms; it goes 300 ms after the pointer leaves); what
does not fit goes under More. An item with no desktop page is not drawn. On a phone, and on a
computer by choice (the Menu page's "How buttons show"), one row instead: Back, Forward, the Menu
button and the breadcrumb.

```
HumanityOS (native top menu, from data/gui/navigation.json)
|
|- Life           -> Homes page ("Life" is a working name, the operator's to choose)
|   |- Profile           -> Profile page
|   |- Tasks             -> Tasks page
|   |- Maps              -> Maps page (Planet | Solar System | Galaxy | Night Sky)
|- Stuff          -> Stuff page (what you own and where it is kept, 2026-12-10)
|   |- Files             -> Files page
|   |- Wallet            -> Wallet page
|   |- Market            -> Market page (listings, the directory, trades; Trade joined it 2026-11-27)
|- Chat           -> Chat page
|   |  (in the page: the server's cog -> Server settings; the servers you run -> the Relay
|   |   Control page, "Servers you run", outside the rows until Servers is built)
|   |- Watch             -> Watch page
|   |- Studio            -> Studio page
|   |- Organisations     -> Orgs page
|- Humanity       -> Humanity page (the Mission Dashboard)
|   |- People            -> People page (2026-12-19: the Directory and the Identity page folded in)
|   |- Governance        -> Votes page
|   |- Laws              -> Laws page
|   |- Donate            -> Donate page
|   |  (Mission, Rules, Roadmap and Devlog since 2026-12-17; People since 2026-12-19)
|- Apps           -> Apps page
|   |- Notes | Calendar | Calculator | Music | Websites
|- Library        -> Library page
|   |- How-to            -> How-to page
|- Game           -> Game page (2026-12-31): the worlds you can play in, the one you were in last on top, and the
|   |                 button that takes you in. A press on Game never goes into the world (since 2026-11-11)
|   |- Avatar            -> Avatar page: you in the game (2026-12-20), your characters, Quests and the fleet, and
|   |                 Skills; the Inventory, Quests and Characters pages folded into it on 2026-12-19
|   |- Home              -> Your home page (your things; power, water and air; the machines' controls)
|   |- Workshop          -> Workshop page (making things, 2026-12-24: Your workshop | The colony's laboratory)
|   |- Colony            -> Colony page (the mothership and Earth)
|- Dev            -> Dev page (listed, with its pages but Bugs, while Settings > Look and language > Developer mode is on)
|   |- Bugs              -> Bug report page
|   |- Testing           -> Testing page
|   |- Performance | Planet Tuner | Claude | Journal | AI   (parts of the Dev page)
|- Cheats         -> Cheats page (every cheat in one place, 2026-12-11; desktop only, no row:
|                     the website's /menu lists it dimmed, opening /download)
|- Settings       -> Settings page, 16 sections:
|   |   Account | Basics | Notifications | Wallet | Audio | Music | Graphics | Gameplay
|   |   Controls | Privacy | Safety | Media | AI | Data | Updates | Credits
|   |- Server settings   -> Server Settings page
|   |- Theme             -> Theme page (how everything looks; Appearance, Animations and Widgets until 2026-12-23)
|- [Aa]           display-mode cycle (icons / text / both)

Outside the rows (each with its reason in the file's `outside`):
|- the world (page `none`): Start, Continue or Play on the Game page, or Enter in the character picker
|- the title screen (page `title`): shown at launch
|- Servers you run (Relay Control page): from the chat's sidebar
|- Menu (Menu page): the top bar's Menu button; every page in one list, Help and How buttons show last
```

## The website

The website draws from the same file, in three shapes, all written into `web/shared/shell.js` by
`scripts/gen-navigation.js`:

**Wider than 768 px, with nothing chosen: the four corners** (since 2026-12-19), as in the desktop app when a
person chooses them ([navigation-redesign.md](../design/navigation-redesign.md), 13.21).

**Wider than 768 px, by choice ("Two rows"): the old single row** (`today_row.web`, until navigation rung 5 draws
the desktop's two rows), in coloured groups:

```
united-humanity.us (web, wider than 768 px)
|
|- [Game (/game) | Apps]                  (the website's Avatar page is a read-only example; its banner's button is the download)
|- [Humanity]
|- [Chat]
|- [Watch | Files]
|- [Profile | Home (/home) | Stuff]       (the Life category says "Home" in this row)
|- [Onboarding | Tasks | Maps]            (Onboarding where the desktop's Quests were)
|- [Dev]
|- [Library | How-to]
|- [Settings]
```

**768 px and narrower, or by choice: the phone bar and /menu** (built 2026-12-01): one row with
Back, Forward (the browser's history), the Menu button and the breadcrumb (H, the parent, the
page). The Menu button opens `/menu`, every category as a chapter with its pages that have a
website address (`NAV_TREE`; Cheats, desktop only, as one dimmed row saying "In the desktop app"
that opens `/download`), then the Help chapter and How buttons show. The notices bell is not
in this bar: on the website it lives in the chat page's own header.

**The menu file's website addresses**, by category (an item without one is desktop-only or not
built): Humanity `/humanity` (`/mission`, `/people`, `/votes`, `/laws`, `/rules`, `/donate`,
`/roadmap`, `/devlog`; all on the desktop too since 2026-12-17, People since 2026-12-19); Game `/game` (`/avatar`, which was
`/inventory` until 2026-12-19 and `/play` until 2026-12-20, each gone with no redirect; `/your-home`, `/workshop`, `/colony`); Chat `/chat` (`/watch`, `/orgs`); Life `/home` (`/profile`, `/tasks`,
`/maps`); Stuff `/stuff` (`/files`, `/wallet`, `/market`); Apps `/apps` (`/notes`, `/calendar`,
`/calculator`, `/music`, `/websites`); Library `/library` (`/how-to`); Dev `/dev` (`/bugs`,
`/dev#claude`, and the website-only `/ops` and `/widgets`); Cheats none (desktop only: `/menu` lists
it dimmed with "In the desktop app", opening `/download`); Settings `/settings` (`/server-settings`, Server
settings; `/theme`). Outside the rows: `/menu`, `/`, `/accord`,
`/wallet-guide`, `/recovery`, `/hi`, `/join`, `/add`, `/privacy`, `/404`.

**The drawer** (`#mobile-hub-drawer`, the old row's overflow): still a hand-written list in
`shell.js` ("Main (mirrors the app)", "Community and trade", "Tools and system"), not drawn from
the file. See OPEN item 9.

**Footer:** the licence (LICENSING.md), GitHub, the Forgejo mirror, Privacy (`/privacy`), the
content policy (`/library#content-policy`) and Take the tour. Routes: every `web/pages/X.html` serves
at `/X`.

## Naming rule (adopted 2026-08-16)

**The nav button label is the page's name.** The page heading states that
same name; subtitles and section eyebrows carry any longer description. Web
tab titles are `<Name>, HumanityOS` with the SAME Name. When a page is
reachable from two surfaces, both use the native label (web mirrors native).
In the data file a label is a key in `data/i18n/en.json`, so a rename is one word there.

## FIXED in v0.1144.0 (the unambiguous wave)

| Where | Was | Now |
|---|---|---|
| native Tasks heading | "Task Board" | "Tasks" |
| native Files heading | "File Browser" | "Files" |
| native Trade heading | "P2P Trading" | "Trade" |
| native Quests page | no page title at all | "Quests" |
| native Relay Control rail | "MY RELAYS" | "MY SERVERS" (users know "servers") |
| native Market classifieds heading | "Marketplace" | "Classifieds" (matches the tab) |
| native Profile first open | no sidebar highlight (default section id "inventory" was not in the list) | defaults to "body" |
| native boot-page dropdown | offered both "Maps" and "Cosmos" (identical page) | "Maps" only |
| web /inventory tab title | "Gear, HumanityOS" | "Inventory, HumanityOS" |
| web /notes tab title | "Journal, HumanityOS" | "Notes, HumanityOS" |
| web /tasks headings | "All Quests" (+ Daily/Story/Side/Personal Quests) while a SIBLING nav entry is Quests | "All Tasks" family |
| web drawer label | "Watch live" | "Watch" (matches native) |
| web market section | "Marketplace" | "Classifieds" (matches native tab) |
| web tab-title format | 9 inverted ("HumanityOS, X") + 1 dash | all "X, HumanityOS" |
| deploy script | web/home/ flavors never reached the web root (SELF-HOSTING's documented cp had nothing to copy) | synced to /home/ |

## OPEN items

The 2026-08-16 list, re-checked 2026-12-11. Closed items are kept one line each as the record.

- **Closed:** 1 (Map / Maps / Cosmos: `GuiPage::Cosmos` merged into Maps in v0.1145), 2 (the
  Quests fork: Quests is the game's page, Tasks real life, the website's entry is Onboarding), 3
  (the web chat is titled Chat), 7 (Civilization: `GuiPage::Civilization` removed in v0.1147; the
  website's `/civilization` was folded into `/mission` and deleted on 2026-12-17), 12 (the eleven
  variants never shown: rung 2 put Calculator, Files, Bugs, Donate, Directory, Governance, Laws,
  Testing and Browser in the rows; `Trade` merged into Market and `Recovery` became a part of
  Settings > Account, so neither variant exists), 13 (Watch has `/watch`; Characters, Studio,
  Testing and the Dev parts are marked `desktop_only` in the file, which is the documentation).
- **4. Play / Studio / Download (web), superseded:** the file gives Play the website address
  `/download`, labelled "Download" (`today_row.web_label`), and Studio no website page
  (`desktop_only`). Whether the old `/studio` redirect still exists was not re-checked.
- **5. Untitled native pages** (Testing and Browser leading with taglines): not re-checked.
- **6. Heading diverges from label** (Governance "Civic Participation", Donate "Support
  HumanityOS"): not re-checked.
- **8. Directory or Identity:** closed 2026-12-19: People took the place of both, one name on the
  menu, the drawer and the page.
- **9. The drawer is still hand-written:** `#mobile-hub-drawer` in `shell.js` lists pages by hand
  and has drifted from the file: it has no Stuff, Music or Menu entry, and calls `/bugs` "Bug
  Reports" where the menu says "Bugs" (its "Bookmarks" for the Websites page and "Admin" for Server
  settings took the menu's names on 2026-12-11).
  Recommendation: draw it from `NAV_TREE` as `/menu` does, or remove it now that `/menu` exists.
- **10. Web orphans:** `/server-settings` is now Server settings' address and `/devlog`, `/mission`,
  `/rules`, `/roadmap` are planned items with website pages; `/wallet-guide` and `/recovery` are
  outside the rows with reasons. No `agents` page exists any more.
- **11. Icon collisions (native):** every entry names its own icon in the file, and the desktop
  draws one for each name (`widgets/icons.rs` `named`; commit 5770211f9). Whether any two still
  look alike was not re-checked.

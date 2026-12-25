# The Apps page: every app you have, ours and others', with details and this computer beside it

**Status (2026-12-24):** built; the list with its three columns is the page's first look since
2026-12-24 (section 2.1), the six coloured parts are its other look, the Grid. The Games library shipped in v0.1517.0 (2026-10-18) with its
library view in v0.1519.0, the Tools page like it in v0.1520.0, and the two became one Apps page
in v0.1523.0 (2026-10-19), mirrored on the website in v0.1523.1 (the website's Tools page became
`/apps` on 2026-10-20). Microsoft Store programs are found since v0.1526.0 (2026-10-20). Untried
on real installs: GOG (no copy on the operator's computer) and a real winget Install (test builds
compile it out). The readers work on Windows only.
**Code:** `src/gui/pages/apps.rs` and `src/gui/pages/apps/`, `src/games/` (the store readers, art,
launch), `src/software/` (Windows' records, its own list of apps, the Start menu, the Microsoft
Store, the matcher, winget), `src/this_computer/` (what this computer is and what is plugged in),
`src/gui/widgets/contents_list.rs` (the list); the website's `web/pages/apps.html` and `apps-app.js`.
**Data:** `data/external/catalog.json`, `data/external/start_menu.json`,
`data/external/this_computer.json`, `data/gui/humanityos_tools.json`; per person
`config.json` fields `apps_added`, `apps_view`, `apps_epic_covers`, `apps_how_open`.
**Related:** the dated findings
[2026-10-13-game-stores-and-a-games-library.md](../reference/findings/2026-10-13-game-stores-and-a-games-library.md),
[2026-10-19-games-page-art-stats-and-links.md](../reference/findings/2026-10-19-games-page-art-stats-and-links.md),
[2026-10-19-tools-page-install-launch-and-icons.md](../reference/findings/2026-10-19-tools-page-install-launch-and-icons.md)
(what may be done, and why); [ui-system.md](ui-system.md) (the `shelf` and `cover_tile`
widgets); [files-page.md](files-page.md) (the shared file picker).

## 1. What it is for

The operator, 2026-10-13: "A Games library: list and launch every installed game (Steam, Epic,
GOG, anything installed elsewhere)". Then, 2026-10-19: "What if we make the tools page like the
games page? Then what if through that interface users can install/launch/go to the website(s) for
the various non-game apps?", and the same day "Red section could be games. Green could be
humanityOS tools. Blue could be third party tools." and "what if help is C and services is M and
then we still have Y."

The operator, 2026-12-24: "Sounding more and more like we need to make our own operating system for
all devices. As long as people can use all their other apps easy (IE: Steam, Epic, Netflix, Amazon,
Discord, Claude Code, Firefox, whatever. We'll need to improve our app list GUI. Like we want not
yet installed apps on the bottom. HumanityOS' apps on top. And then installed apps in the middle.
We want it sorted alphabetically. We can do a like table of contents like list on the left half and
a details panel on the right side. Could add a third column for specs on the device, like my PC and
its connected peripherals and what not."

So one page lists what is installed on this computer and starts it on a click, offers free
programs to install with the person's agreement, opens HumanityOS's own tools, and points to
real-world help. The stores keep their own jobs (downloads, updates, licences); HumanityOS reads
their records and never writes them.

## 2. How it works

### 2.1 The list (2026-12-24)

Checked against the code 2026-12-24. The page opens as a list (`apps/contents.rs`), in three columns
whose widths a person drags (`widgets/panes.rs`, kept in `apps_view.columns`):

- **Left, one list** under headings that never leave it (`widgets/contents_list.rs`), A to Z under
  each: *HumanityOS* (our own apps, Project Universe before them all); *On this computer* (games, programs, what the person added, and
  every other app Windows lists); *Not installed yet* (the catalog's programs not found here); and
  *Websites, help and services*, last and folded at first, because a website is nothing to install.
  A heading scrolled past waits at the top edge, one still to come at the bottom edge: pressing it
  there goes to its rows, pressing it at its own place folds them. A row is its icon, its name and
  a small mark for its kind (game, program, website, added by you), with the kind in words on hover.
  **Each part has a color** (`Heading::tint`), on its heading and as a thin line down its rows, the
  rows themselves plain: cyan for HumanityOS, magenta for this computer, yellow for what is not
  installed yet, none for the websites. The operator, 2026-12-24: "We could do the RGB theme again
  with the sections or we could try CMY". Red, green and blue already say where a thing lives
  (private, public, servers), so a second meaning for them here would confuse. The words are always
  there, and `the_headings_colours_can_be_read_in_every_look` holds the contrast in dark and light.
- **Middle, the picked one's details**, the same as the Grid's (`game_detail.rs`,
  `entry_detail.rs`, `detail.rs`). Nothing picked: what to do, Add a program, and How this page works,
  folded.
- **The game's own details** (`apps/own_game.rs`). The operator, 2026-12-24: "Let's add Project
  Universe as the game into the HOS apps section. At the top of the list so it's always easy to
  find." Its entry in `data/gui/humanityos_tools.json` (`first`, `icon`, `picture`, `pages`) puts it
  above the A to Z with the helmet and gives it a big picture (`data/gui/pictures/`), Play, what it
  is, buttons to the avatar, the home and the maps, and About: the version and the size on disk.
  Time played is not there: nothing records it yet. On a computer that cannot draw the 3D world,
  and on the website and the phone, it says what Play needs.
- **Right, this computer** (`apps/computer.rs`, read by `src/this_computer/`): processor, memory,
  graphics card, drives, screens, system; then what is plugged in. When a program is picked whose
  maker says what it needs (`needs` in the catalog), each part says whether it is enough: memory by
  what the computer was sold with, room by the drive the system is on (a program that is here
  already is asked for none). It closes. **Read only, for the person sitting at it, never sent anywhere**, and the column says so.

**The keyboard**: the arrow keys move, Enter does what the details' main button does (starts a game or
a program, opens one of our pages; on one not installed it shows its licence first and installs
nothing), from the search box too. A double press starts it as well. **A search or a chip** opens every
heading it finds something under, folded or not, and leaves the others out. **A window too narrow**
for the columns, and a phone, shows one at a time with Back; this computer gives way first.

### 2.1b The Grid: six parts

`apps::draw` is reached through `GuiPage::Apps` (`src/gui/dispatch.rs`) and the navigation
category `apps` (`data/gui/navigation.json`). Each part sits under a band in its colour AND its
name (a colour is never the only way to tell them apart; `widgets/tint_section.rs`, theme tokens):

| Part | Colour | What it lists | Code |
|---|---|---|---|
| Games | red | Games installed from Steam, the Epic Games Store and GOG, each started through its store | `apps/games.rs`, `src/games/` |
| HumanityOS tools | green | The app's own pages a person uses (Maps, Tasks, Crafting, the Library...), each opening its page | `apps/own_tools.rs`, `data/gui/humanityos_tools.json` |
| Other programs | blue | The free programs of the external catalog: which are installed, Launch, Show in folder, Install through winget after a consent step | `apps/programs.rs`, `src/software/` |
| Help | cyan | Real-world help websites for urgent and protective needs (emergency, health, mental health, legal) | `apps/programs.rs`, catalog `service` entries with `section: "help"` |
| Services | magenta | Everyday help (water, food, housing, money, work, learning) | the same, `section: "services"` |
| Added by you | yellow | Any program the person added by its file, started as its own program; Rename and Remove | `apps/games.rs` (`add_added`), `src/games/other.rs` |

The toolbar (`apps/library.rs`) searches across the parts, sorts, shows a Grid or a List, narrows
to one part (a chip each) or to "Only what is on this computer"; the choices are kept in
`apps_view`. A click on a tile opens its details at the right, in the shelf's details panel
(`widgets/shelf.rs`): `apps/game_detail.rs` for a game or a thing added, `apps/entry_detail.rs` for
a catalog entry, `apps/detail.rs` choosing between them.

"How this page works" (2026-10-20) folds the parts' explanations, each Why word for word, behind
one toggle by the heading (`widgets/how_it_works.rs`), remembered in `apps_how_open`. Outside it
stays only what a person must see before acting: the other programs' safety line, Help's line (in
danger, call the local emergency number first), Epic's covers switch and the not-affiliated lines.

### 2.2 Reading what is installed

Nothing is read every frame. The stores and programs are read on worker threads when the page opens
and on Refresh.

**Games** (`src/games/mod.rs` `read`, with `Sources::this_computer` finding the real folders):

- `steam.rs`: Steam's folder from the registry (`HKCU\Software\Valve\Steam`, read only), its
  `libraryfolders.vdf` and each `appmanifest_<appid>.acf` (Valve's KeyValues text,
  `keyvalues.rs`). `steam_user.rs` reads the ONE signed-in account's play time, last played and
  screenshots; `achievements.rs` reads Steam's local achievement records (binary KeyValues,
  `binary_keyvalues.rs`); `workshop.rs` lists a game's Workshop mods by number.
- `epic.rs`: the Epic Games Launcher's `.item` manifests.
- `gog.rs`: each GOG game's `goggame-<id>.info`, found through GOG's registry key.

**Every other app** (`src/software/start_menu.rs`, 2026-12-24): Windows' own Apps folder
(`shell:AppsFolder`), the list its Start menu shows, so a person's own programs and Store apps are on
the page whether or not our catalog knows them. Uninstallers, manuals and web links in it are left
out by `data/external/start_menu.json`; a program the catalog found, and one of a store's games, is
shown once.

**This computer** (`src/this_computer/`): memory, cores, graphics card from `src/ai/hardware.rs`, the
one reader of them (Settings > AI uses it too); names, drives, screens and devices from Windows'
registry, display configuration and device list, or on Linux from /proc and /sys. **One thing is one
line** (`tidy`): a mouse with extra buttons is listed by the system as a keyboard too, so a thing is
what its first part is; a receiver for a keyboard and a mouse is both (`two_in_one` in the rules),
and nothing is left out for what something beside it is called.

**Other programs** (`src/software/mod.rs` `read`): `records.rs` reads Windows' installed-programs
list, App Paths and this person's Microsoft Store packages (every key opened read only);
`shortcuts.rs` reads the Start menu's shortcuts; `store.rs` the Store apps. `matcher.rs` then
decides, for each catalog entry, whether it is installed, in this order: a Windows record whose
name matches the entry's `detect.display_name`; else App Paths knows one of its programs; else
Steam has its `steam_appid` installed; else the person has a Store package of its `store_family`.
It then looks for the program to start (its install folder, the record's icon, App Paths, the
Start-menu shortcut). A program found installed but with no startable file is still listed as
installed.

### 2.3 Starting anything

`src/games/launch.rs` is THE one way the page starts or shows anything, and only on a click. A
`Launch` is one of: a store's own link (`Link`, only `steam://` and `com.epicgames.launcher://`,
`LINK_SCHEMES`), a program with its arguments (`Program`), a Start-menu shortcut (`Shortcut`, for a
program whose record names no file, such as DaVinci Resolve), a Microsoft Store app by its app id
(`StoreApp`, opened as `shell:AppsFolder\<app id>`), any app of Windows' own list by its id
(`StartApp`, the same way, and only an id that list holds at that moment, asked for by itself in about 3 ms), or `ShowInFolder`. A game is started through
its store's documented route (`steam://rungameid/<appid>`, Epic's `?action=launch` link, a GOG
game's primary program from its `.info`). **Test builds never start anything**: `launch` records
what it was asked, and the code that starts programs is not compiled into a test build.

### 2.4 Installing through winget

`src/software/install.rs` is the one place winget runs, on the page's worker thread:

1. `winget show` asks about the package (publisher, licence, any agreements). Reading is not
   installing.
2. The consent step in the entry's details shows the licence, the agreements, Microsoft's two lines
   exactly as winget prints them ("This application is licensed to you by its owner." and
   "Microsoft is not responsible for, nor does it grant any licenses to, third-party packages."),
   that Windows may ask permission, and that winget sends Microsoft usage data.
3. Only after "I agree, install": `winget install --id <id> --exact --source winget
   --accept-package-agreements --no-upgrade --disable-interactivity`, plus `--interactive` for a
   program whose licence is not a free-software licence (`install_interactive` in the catalog),
   so the maker's own installer and licence page appear. Never `--accept-source-agreements`,
   `--silent` or `--ignore-security-hash`, and never as administrator.
4. Each winget return code becomes a plain sentence (`failure_words`), with winget's own last words.

Without winget, the page says so (`install.rs` `winget_missing`, the words `apps_shelf.winget_missing`)
and Download opens the maker's page. An entry not in winget says why there is no Install
(`apps_shelf.not_in_winget`).

### 2.5 The art and the matching of pictures

`src/games/art.rs` follows the 2026-10-19 finding (judgement call 1): only pictures already on this
computer, read in place, shown to this person.

- **Steam**: the pictures Steam's client cached in `<Steam>\appcache\librarycache\<appid>\` (both
  layouts in use are read: flat files, or one folder per picture named by a hash).
- **Epic and GOG**: the icon Windows shows for the game's program, read from its resources (the
  program is opened as data, never run). Catalog programs get their icon the same way.
- **Nothing found**: a plain panel with the name (`widgets/cover_tile.rs`).
- **No store logos.**
- **Epic store covers, opt in** (`apps/covers.rs`, `src/games/epic_covers.rs`): the addresses the
  launcher's own catalog lists, fetched from Epic's picture servers only when the person turns on
  the switch ("Get covers for Epic games from Epic's servers (this tells Epic which of your games'
  pictures were looked up)"), off by default, kept in memory for the session and never written.

Pictures are never copied into a HumanityOS folder, uploaded, synced, or put on an in-world screen
other players could see.

### 2.6 The website's mirror

Checked against the code 2026-12-24. `web/pages/apps.html` with `apps-app.js` opens as the same list
in the same three columns, and has the same Grid. A web page cannot see what is installed or start it,
so *On this computer* says the desktop app lists it (with a link to `/download`), and what the app
calls *Not installed yet* is *Other programs* there, because the page does not know. Our own apps open
the website's page for each (or say "In the desktop app"); the rest reads the same
`data/external/catalog.json`.

*This computer* holds what a browser says: cores, memory, graphics card, screen, system and browser
(`web/shared/this-device.js`, which the chat's System Info window reads too). A browser never says
more than 8 GB of memory in some versions, so there the page never calls 8 GB too little. Nothing of
it is sent. Side by side the columns fill the window and scroll by themselves; on a phone one shows at
a time, with Back. The view is kept in the browser (`hos_apps_view`).

## 3. Data and modding

| File | Format | What it holds | Notes |
|---|---|---|---|
| `data/external/catalog.json` | JSON | Every external thing: free software (`kind: "software"`) and real-world help services (`kind: "service"`) | Add entries here, never in code. Software fields: `detect` (`display_name` regular expression, `exe` path or list, `shortcut` regular expression, `file` whole path for a program that leaves Windows no record, `start_in` the folder it starts in when not its own), `steam_appid`, `winget` (package id), `download`, `license_url`, `install_interactive`, `website_only` (why there is no Install, naming whose rule), `store_family`, `needs` (`memory_mb`, `video_memory_mb`, `cores`, `disk_mb`, only what the maker's own page says, and `from`, that page). Services carry a category whose `section` is `help` or `services`. Read by `src/software/catalog.rs` and the website |
| `data/external/start_menu.json` | JSON | What of Windows' own list of apps is left out: patterns for names, addresses, single ids, Windows' own tool folders | Read by `src/software/start_menu.rs`; a line taken out shows those again after Refresh |
| `data/external/this_computer.json` | JSON | What This computer leaves out: printers that print to no paper; and the words for a thing that is a keyboard and a mouse, and for a game controller | Read by `src/this_computer/mod.rs` |
| `data/gui/humanityos_tools.json` | JSON | The green part: `name`, `page` (the page id `dispatch.rs` `page_id` gives), `line` | Dev-only pages (Testing, Dev, the planet tuner) are deliberately not listed; a test in `own_tools.rs` holds the list to the entries |
| `config.json` `apps_added` | list | What the person added by hand | Saved with the settings; changed on this page (scanned by `tests/settings_persistence_lint.rs`) |
| `config.json` `apps_view`, `apps_epic_covers`, `apps_how_open` | | The toolbar's choices, the covers switch, the How toggle | The same |

A modder adds a program or a help service with one catalog entry; a detection that misses a real
install is fixed by its `detect` pattern, not by code.

## 4. Interfaces

- **Calls** `crate::games::launch` (every start), `crate::software::install::run` (every install),
  the file picker (`widgets/file_browser.rs`, "Add a program": `.exe` files on Windows, any file
  elsewhere), the Library (`apps/games.rs` `open_why` opens a finding in the Library).
- **Opens** HumanityOS's own pages by their page id (the green part).
- **Words**: the consent step quotes winget; the safety and help lines are on the page.

## 5. Rules that must stay true

- **Read the stores' records, never write them.** Every registry key is opened read only; no store
  sign-in, no SteamCMD, no store protocol reimplemented, nothing on a timer. The reason is the
  stores' terms: Steam's terms bar "non-human-controlled systems" from interacting with it "in any
  manner" (quoted in `src/games/mod.rs`; the finding has the source).
- **Start nothing without a click**, and only through `launch`. Test builds start nothing.
- **Install nothing without the consent step**, and only the exact package from winget's community
  source.
- **Pictures stay on this computer and on this person's screen.** Epic covers only when switched
  on, never saved.
- **Say what is declined and why** (CLAUDE.md, "Saying what we will not build"): each part's Why
  links its finding.

- **What this computer is stays on it.** The third column's reading is in no file, message or
  request; the pictures and tests of it use an invented computer (`this_computer::example`).

Tests: `src/gui/pages/apps/contents_tests.rs` (the list), `tests.rs`, `games_tests.rs`, `game_detail_tests.rs`, `programs_tests.rs`;
the readers' tests against store records written into a scratch folder by `src/games/fixtures.rs`;
a check on this real computer, `node scripts/lib-tests.js games::this_computer --ignored
--nocapture` (from PRIORITIES); the website's `scripts/tests/apps-web.test.js`. Snapshots:
`tests/snapshots/apps.png`, `apps_list.png` (and `_game`, `_narrow`, `_websites`), `apps_how.png`,
`apps_help.png`.

## 6. Limits and known gaps

- **Windows only.** The store readers, the program records and the Start menu are compiled for
  Windows (`#[cfg(windows)]`); on other systems they find nothing. I found no line on the page
  that tells a person on Linux or a phone why the parts are empty (CLAUDE.md asks that a missing
  capability be said on screen).
- **GOG is untried on a real install**, and **the real winget Install has never run** (PRIORITIES,
  "Next for Media": "the operator's first Install is the first real one").
- **No owned-but-not-installed games**, no Install or Update for games (the stores' job), Workshop
  mod names not fetched (they live on Steam's servers), and Epic and GOG store pages need an
  address their local records do not carry.
- **Not every installed program is found**: a program its maker put in no list of Windows' (one
  unpacked by hand, or used only from a command window) is not on the page until it is added.
- **On Linux only our own apps, this computer and the catalog are there**: its own list of apps is not
  read yet, and printers are not listed (the print service lets only an administrator read them).

## 7. What is next

The operator leans toward an operating system of our own if other apps stay easy to use (2026-12-24);
this page would be its list of apps. Beyond that no written plan extends the Apps page past the open items above (PRIORITIES, "Next for Media").
The findings say what any later step may do: descriptions or genres only from Wikidata, on a
press.

Suggestion (not a written plan): a line on non-Windows systems naming what the parts need and what
still works there (the catalog, Help, Services, HumanityOS tools).

## 8. Where to look

- `src/gui/pages/apps.rs`: the page and its parts.
- `src/gui/pages/apps/contents.rs`, `computer.rs`: the list, this computer.
- `src/this_computer/`: the reader of this computer.
- `src/gui/pages/apps/library.rs`: the toolbar, the parts, How this page works.
- `src/gui/pages/apps/games.rs`, `game_detail.rs`, `covers.rs`: games, their details, Epic covers.
- `src/gui/pages/apps/programs.rs`, `entry_detail.rs`, `own_tools.rs`: programs, help, services,
  the consent step, HumanityOS tools.
- `src/games/mod.rs`, `steam.rs`, `epic.rs`, `gog.rs`, `steam_user.rs`, `achievements.rs`,
  `workshop.rs`: the store readers.
- `src/games/art.rs`, `epic_covers.rs`, `links.rs`, `launch.rs`, `other.rs`: pictures, links,
  starting, things added.
- `src/software/records.rs`, `shortcuts.rs`, `store.rs`, `matcher.rs`, `catalog.rs`, `install.rs`:
  the other programs.
- `data/external/catalog.json`, `data/gui/humanityos_tools.json`: the data.
- `web/pages/apps.html`, `web/pages/apps-app.js`, `web/shared/this-device.js`: the website's page.

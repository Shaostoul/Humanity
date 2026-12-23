# The Apps page: your games, HumanityOS's tools, other programs and help, in six coloured parts

**Status (2026-12-11):** built. The Games library shipped in v0.1517.0 (2026-10-18) with its
library view in v0.1519.0, the Tools page like it in v0.1520.0, and the two became one Apps page
in v0.1523.0 (2026-10-19), mirrored on the website in v0.1523.1 (the website's Tools page became
`/apps` on 2026-10-20). Microsoft Store programs are found since v0.1526.0 (2026-10-20). Untried
on real installs: GOG (no copy on the operator's computer) and a real winget Install (test builds
compile it out). The readers work on Windows only.
**Code:** `src/gui/pages/apps.rs` and `src/gui/pages/apps/` (12 files), `src/games/` (15 files: the
store readers, art, launch), `src/software/` (7 files: Windows' records, the Start menu, the
Microsoft Store, the matcher, winget); the website's `web/pages/apps.html` and `apps-app.js`.
**Data:** `data/external/catalog.json`, `data/gui/humanityos_tools.json`; per person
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

So one page lists what is installed on this computer and starts it on a click, offers free
programs to install with the person's agreement, opens HumanityOS's own tools, and points to
real-world help. The stores keep their own jobs (downloads, updates, licences); HumanityOS reads
their records and never writes them.

## 2. How it works

### 2.1 The six parts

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
(`StoreApp`, opened as `shell:AppsFolder\<app id>`), or `ShowInFolder`. A game is started through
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

`web/pages/apps.html` with `apps-app.js` shows the same six parts in the same colours and the same
toolbar. A web page cannot see a computer's games or start programs, so Games says the desktop app
lists them (with a link to `/download`), Added by you says it is desktop only, the green part opens
the website's page for each tool (or says "In the desktop app"), and the blue, cyan and magenta
parts read the same `data/external/catalog.json`.

## 3. Data and modding

| File | Format | What it holds | Notes |
|---|---|---|---|
| `data/external/catalog.json` | JSON | Every external thing: free software (`kind: "software"`) and real-world help services (`kind: "service"`) | Add entries here, never in code. Software fields: `detect` (`display_name` regular expression, `exe` path or list, `shortcut` regular expression), `steam_appid`, `winget` (package id), `download`, `license_url`, `install_interactive`, `website_only` (why there is no Install, naming whose rule), `store_family`. Services carry a category whose `section` is `help` or `services`. Read by `src/software/catalog.rs` and the website |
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

Tests: `src/gui/pages/apps/tests.rs`, `games_tests.rs`, `game_detail_tests.rs`, `programs_tests.rs`;
the readers' tests against store records written into a scratch folder by `src/games/fixtures.rs`;
a check on this real computer, `node scripts/lib-tests.js games::this_computer --ignored
--nocapture` (from PRIORITIES); the website's `scripts/tests/apps-web.test.js`. Snapshots:
`tests/snapshots/apps.png`, `apps_list.png`, `apps_how.png`, `apps_help.png`.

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
- **Not every installed program is found**: Windows has no sure way to list them all, and the page
  says so on an entry it could not find.

## 7. What is next

No written plan extends the Apps page beyond the open items above (PRIORITIES, "Next for Media").
The findings say what any later step may do: descriptions or genres only from Wikidata, on a
press.

Suggestion (not a written plan): a line on non-Windows systems naming what the parts need and what
still works there (the catalog, Help, Services, HumanityOS tools).

## 8. Where to look

- `src/gui/pages/apps.rs`: the page and its parts.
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
- `web/pages/apps.html`, `web/pages/apps-app.js`: the website's page.

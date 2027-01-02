# The web shell: how the website's pages load and share one frame

**Status (2026-12-11):** built and live. The shared shell (`web/shared/shell.js`) draws every
page's menu, footer, help and warning strip; its menu block has been generated from
`data/gui/navigation.json` since navigation rung 1 (2026-11-03), and the phone's one-row bar and
the `/menu` page since 2026-12-01. No inline script since 2026-11-20 (the site's
Content-Security-Policy). The offline bundle `app/web/` is built but nothing reads it (section 6).
**Code:** `web/shared/shell.js`, `web/sw.js`, `web/shared/safe-markup.js`,
`web/shared/i18n.js`, `web/shared/i18n-en.js` (generated), `web/shared/theme.css` (partly
generated), `web/shared/icons.js`, `web/pages/*.html` and `*-app.js`, `web/chat/`.
**Generators:** `scripts/gen-navigation.js`, `scripts/gen-i18n.js`, `scripts/i18n-web.js`,
`scripts/gen-theme-css.js`, `scripts/bundle-web.js`,
`scripts/sync-web-root.sh`. **Data:** `data/gui/navigation.json`, `data/i18n/*.json`,
`data/gui/theme.ron`, `data/help/topics.json`, `data/keybindings/web.json`.
**Related:** [gui-architecture.md](gui-architecture.md) (the desktop's side),
[ui-system.md](ui-system.md) ("The web's markup: no inline script"),
[navigation-redesign.md](navigation-redesign.md) section 11 (the bar and /menu),
[words-i18n.md](words-i18n.md), [web-native-parity.md](web-native-parity.md),
[docs/ai/code-patterns.md](../ai/code-patterns.md) (the chat's script load order).

## 1. What it is for

The website (`web/`) is plain HTML and JavaScript served by nginx, with no build step and no
framework. It mirrors the native app, which is the product (CLAUDE.md, "Web MIRRORS native"). So
that its forty-odd pages look and behave as one site, every page loads one shared script,
`web/shared/shell.js`, which draws the parts every page has: the top menu, the phone's bar, the
footer, the help panel, the unfinished-software warning, the accessibility and language set-up,
and the service worker. This document says how a page is put together and which parts are
generated from data, so nobody hand-edits a block the next generator run overwrites.

## 2. How it works

### 2.1 A page's script order

A standalone page (`web/pages/<name>.html`, for example `calculator.html`) loads, in this order:

1. In `<head>`: `/shared/theme.css` (the tokens and shared classes), then
   `/shared/safe-markup.js`, the last thing in the head, so its `data-on-*` handler runner is
   ready before the body's markup (ui-system.md, "The web's markup").
2. At the top of `<body>`: `/shared/events.js` (the small event bus, `window.hos.on`),
   `/shared/words/en/<page>.js` (this page's own English words, `window.HOS_I18N_EN`;
   [words-i18n.md](words-i18n.md) 13), `/shared/i18n.js` (`i18n.t`),
   `/shared/icons.js` (`hosIcon`, which the menu needs), then `/shared/shell.js` with
   `data-active="<page>"`, then `/shared/defaults.js` (`HOS_DEFAULTS`, every setting's default),
   `/shared/theme-values.js` (`HosTheme`, which value of the theme is which variable; since 2026-12-23) and
   `/shared/settings.js` (applies the person's saved settings with it).
3. The page's own markup, then its script file `/pages/<name>-app.js`. Never a `<script>` block:
   the site's policy runs only script files from this site
   (`scripts/tests/inline-script-web.test.js`).

The chat (`web/chat/index.html`, nearly a hundred script tags) has its own load order, which is
load-bearing; read it off that file ([code-patterns.md](../ai/code-patterns.md), "Script load
order"). It starts the same way: the two word files open its `<body>`, after the head's preflight
that sends a visitor with no account to `/chat/read`.

**A page loads its words itself, before the scripts that ask for them.** The copies shell.js adds
when a page has none are scripts it inserts, which run whenever they arrive: on the chat page,
after all of its own scripts. Each page script's word helper gives the key while `i18n.js` is not
there, so what a page built then showed the key, and kept it (BUG-586, GitHub #56: the chat's
storage card read `storage_card.title` for good, and a returning person's panels showed their keys
while "Connecting…"). `scripts/tests/i18n-before-page-web.test.js` holds it for every page:
a script that calls `i18n.t`, `tn`, `hint`, `fill`, `html` or `apply` stands after
its own list of words then `/shared/i18n.js`, neither async nor deferred. Checked against the
code on 2026-12-20: the chat, Add, Dev, Maps, Files and Settings pages now load both at the top of
`<body>` (Files and Settings had them part way down, after scripts that ask for words). A shared script a page loads with `?v=<n>` has its bytes pinned in
`scripts/tests/fixtures/script-versions.json`; a changed script gets a new `?v=` on every page that
loads it (`scripts/tests/script-versions-web.test.js`).

### 2.2 What shell.js does when it runs

`shell.js` is one function that runs once (guarded by `window.__HOS_SHELL_INIT__`). Its parts, in
file order, each marked by a `// ──` comment:

- **Mirror notice:** on the GitHub Pages mirror (`*.github.io`) a line says live features need the
  primary site.
- **Error boundary:** `window.onerror` and unhandled rejections show one "Something went wrong"
  note instead of a blank page, its words by key (`error_banner.*`, in NAV_WORDS too, so it reads
  right before i18n.js loads). In dev mode it also names what failed: the error, and the file and
  line it came from (BUG-589, GitHub #52, where the note named nothing). Dev mode on the website is
  Show Expert Details in Settings (`hos_show_expert`) or a page served from a developer's own
  computer (localhost, 127.0.0.1, [::1], a `.localhost` or `.test` name). The first failure stays
  on the note; the console gets every one whole. Its lines sit between `// [error-banner]` markers,
  which scripts/tests/error-banner-web.test.js runs on their own.
- **Help topics:** fetches `/data/help/topics.json`; the help panel shows the topics the file's
  `pages` map lists for the current address (the same map the desktop reads).
- **Shared modules on every page:** loads `/shared/icons.js` if the page forgot,
  `/shared/accessibility.js`, `/shared/glossary.js`, `/shared/secret-field.js`, and, on a front page an
  operator wrote that does not load it, `/shared/i18n.js`, which then reads the whole list of words.
- **The space background** behind every page, the **active tab** (the script tag's
  `data-active`, else the address), and the injected CSS for the menu and footer.
- **The menu's generated block** (2.3) and the code that draws the old single row from it.
- **The phone's one-row bar** (Back, Forward, the Menu button, the breadcrumb) under 768 px or
  wherever the person chose it on `/menu`, built from the same generated data and exposed as
  `window.hosNav` for the Menu page.
- **Skip to the page** link (WCAG 2.4.1), the header's button presentation, the help button,
  setting descriptions following the hint mode, the footer, cards answering the keyboard.
- **The service worker's registration** (2.5).
- **The help panel** (the single tutorial entry point), the debug overlay, light and dark theme.
- **The update checker:** compares `CURRENT_VERSION` (written by `scripts/bump-version.js` on every
  version bump) with the newest release, at most every 30 minutes, and lights the download button.
- **The unfinished-software warning** (`wipStrip`, mirroring `src/gui/bottom_strip.rs`,
  [app-bottom-strip.md](app-bottom-strip.md)), the onboarding tour, and the keybinding dispatcher
  (shortcuts from `data/keybindings/web.json`, the person's rebinds in `localStorage`
  `hos_keybinds_v1`).

The error boundary checked against the code on 2026-12-20 (BUG-589).

### 2.3 The menu is generated: never edit its block by hand

`data/gui/navigation.json` is the one menu for both apps. The desktop reads it directly
(`src/gui/navigation.rs`). The website gets a written copy: `node scripts/gen-navigation.js`
rewrites the lines between `// BEGIN GENERATED NAVIGATION` and `// END GENERATED NAVIGATION` in
`shell.js`, with each entry's English words from `data/i18n/en.json`. A written copy rather than a
fetch, because the shell builds the menu the moment a page loads, before a fetch could answer (the
generator's header says so).

What it writes: the old single row (`today_row.web`: its groups' CSS classes, each tab's address,
icon, words and the key a page lights it by), and since 2026-12-01 the data the phone's bar and the
Menu page draw (`NAV_TREE`, every category's pages that have a website address; `NAV_OUTSIDE`;
`NAV_CRUMB` and `NAV_SEPARATORS`, the breadcrumb; `NAV_CHAPTERS`; `NAV_WORDS`, the bar's own words
needed before i18n.js loads: the keys in the generator's `BAR_KEYS`, which every key shell.js names in
script must be in unless its markup carries the English beside it, held by
`i18n-before-page-web.test.js` since 2026-12-20, BUG-586, when Back's and Forward's "nothing to go
back to" hints and the warning strip's mute menu were found showing their keys). It refuses a file the website cannot draw, naming the entry: an id
twice, a word key en.json lacks, an icon `icons.js` does not have, an address not starting with
`/`.

So to add, move or rename a menu entry: edit `data/gui/navigation.json` (and a word in en.json),
run `node scripts/gen-navigation.js`, and commit both. `scripts/tests/navigation-web.test.js`
fails while the block is out of date, and runs the real shell to check the row it draws.

### 2.4 Words and theme on the web

- **Words:** `web/shared/i18n-en.js` is generated from `data/i18n/en.json` by
  `node scripts/gen-i18n.js` (it also lists the languages, `window.HOS_I18N_LANGUAGES`). A static
  page keeps its English in its markup (`data-i18n="calculator.title"`), rewritten from en.json by
  `node scripts/i18n-web.js --html-write`; `just i18n` runs both. Another language is fetched from
  `/data/i18n/<code>.json`. Detail: [words-i18n.md](words-i18n.md).
- **Theme:** `web/shared/theme.css` holds an AUTO-GENERATED block of CSS variables written from
  `data/gui/theme.ron` by `node scripts/gen-theme-css.js`; the rest of the file (shared classes,
  the Noto Sans subsets) is hand-written. The light block is the ready-made light theme of
  `data/gui/looks/themes.json`, and which value is which variable is `web/shared/theme-values.js`, used by the
  generator and the pages alike. `just theme` runs it, and `just ship` runs `just theme` before every commit
  it makes. Never hand-edit the generated block. Every `z-index` is a step of the `--z-*` scale from theme.ron's `z_*` tokens
  (`scripts/tests/z-index-scale-web.test.js`).

### 2.5 The service worker

`web/sw.js`, served at `/sw.js`, is registered by the shell on `load` and by nothing else (not
inside the old Tauri desktop shell). It sits at the site root because a worker covers only the folder
its script is in unless the server widens that with a `Service-Worker-Allowed` header, which ours
does not send; `scripts/sync-web-root.sh` copies it there with the other root files. Until
2026-12-18 (BUG-545) it was `web/shared/sw.js` (moved), covering `/shared/`, where no page is: it answered
no page's requests and `navigator.serviceWorker.ready` never resolved, so the chat's Web Push
subscription and Settings' unsubscribe never completed, and the chat registered a `/sw.js` the
site answered with 404. Its rules, from the file:

- **Never intercepted:** page navigations (HTML changes with every deploy), other sites' files,
  `/ws`, `/api/` and `/uploads/`, and video, audio or any range request (they need 206 replies).
- **Everything else from this site: the network first, always.** Scripts, styles, pictures, fonts,
  icons, the manifest and data (the how-tos among them). The network's answer is used whenever there
  is one; the copy kept answers only when the network fails. This is CLAUDE.md's no-caches rule:
  while online the worker can never serve a stale file, so the copy is an offline ability, not an
  optimization. Pictures, fonts and icons were cache-first until BUG-545 (cleared only by a version
  bump); the worker covered no page then, so nobody met it. Nothing is stored when it installs.
- **The reuse switch.** The website's form of the Dev page's "turn off all reuse" switch is
  localStorage `humanity_no_reuse = "1"`. A worker cannot read localStorage, so the shell posts
  `{type: 'reuse', off}` to it on every page load. While the switch is on the worker deletes every
  copy and keeps nothing; it remembers the switch as an empty cache named `humanity-no-reuse`,
  because the browser stops an idle worker and starts it again for the next request.
- **Notifications:** shows a notice posted from a page and a WebPush from the relay, and routes a
  click (Reply, Mark Read) back to an open tab or opens the address.
- **"An unknown error occurred when fetching the script"** in the console is the browser saying it
  could not register the worker. Checked 2026-12-25 on the live /colony and /chat/read: the browser
  built into the Claude app says it on every page and runs no worker at all; Chrome registers it and
  says nothing. Nobody is kept on old files by it. Without a worker the browser asks the server about
  each file itself, and a visitor with any worker the site ever had (from `/sw.js` since 2026-02-11, from
  `/shared/sw.js` since 2026-03-13) was replayed coming back to today's site: today's page and scripts on
  the first visit, also when the new worker could not be fetched, because every one of them asked the
  network first.

`CACHE_NAME` (`humanity-v<n>`) is bumped by `scripts/bump-version.js` on every version bump, and
the `activate` step deletes every cache of another name (the switch's mark stays). Held by
`scripts/tests/sw-fresh-code-web.test.js` (no answer comes from the copy before the network is
asked, for every kind of file; the switch; the pass-throughs; BUG-331 and BUG-545),
`scripts/tests/one-service-worker-web.test.js` (one registration, at the root, copied there by the
deploy, told the switch) and `scripts/tests/inline-script-web.test.js` (other sites, BUG-326).
Checked against the code on 2026-12-18.

### 2.6 How the site reaches the server

`scripts/sync-web-root.sh` is the one definition of the live web root's layout, used by the deploy
workflow and the provisioning script: `web/chat/` to `/chat/` (with deletions), `web/shared/` to
`/shared/`, `assets/`, each `web/pages/*.html` flattened to the root and its `*.js` under
`/pages/`, the root files, and the TRACKED `data/*.json` files plus a few named CSVs (the Library's
catalog of things, the skills list) so pages can fetch them. It also deletes retired pages by name,
because the pages copy has no `--delete`. `scripts/tests/web-root-retired.test.js` fails while a
file that left `web/pages/` or `web/shared/` has no removal line: it reads git history and, since
BUG-547, what is deleted or renamed and not committed yet, so a run before the commit catches a move.

### 2.7 Adding a website page

1. Build the native page first ([gui-architecture.md](gui-architecture.md), "Adding a page").
2. Write `web/pages/<name>.html` with the script order of 2.1 and `data-active="<name>"`, and its
   code in `web/pages/<name>-app.js`. Words by key (`data-i18n`, `i18n.t`), hints by key
   (`data-i18n-tip`), handlers as `data-on-click`.
3. Give it its `web` address in its entry in `data/gui/navigation.json` and run
   `node scripts/gen-navigation.js`.
4. Register it in [PAGES.md](../PAGES.md) (the web heading's count is checked).
5. Its page meta lines are written by `scripts/gen-page-meta.js` from `data/site/page_meta.json`.

### 2.8 What is sent: the same scripts without their comments (2027-01-02)

Our comments are long on purpose, and they were nearly half of what a first visit loaded: the chat's scripts and
styles weigh 1,123 KB on the wire with them and 629 without, the front page's 163 and 104. So the repository keeps
every comment, and a server sends copies without them. `scripts/bare-web.js` makes the copies:

- **The same program.** It reads each script with the reader of JavaScript that node carries inside (acorn), drops
  what stands between two words, reads the copy again and compares word by word and line by line. A file where that
  fails goes as it is. So no name is shortened and nothing is rewritten: that would save a little more and need a
  tool of somebody else's in every deploy.
- **The same lines.** Every line keeps its number, so an error somebody reports names the line of our own file.
- **Licence notices stay**, and so does everything in `web/shared/vendor/`.
- **Styles too.** Comments in the pages' HTML stay, they weigh little.

They travel with the pages' own words (`light-website.tar.gz`, [words-i18n.md](words-i18n.md) section 13 says how it
reaches each server). `scripts/sync-web-root.sh` lays out our own files first and moves the copies over them at the
end, one at a time. Without them, or with half an archive, our own files are sent: slower, and the same program.

The website's tests see what is sent: `just rig-tests` makes the copies once and `scripts/phone-web.js` serves them
(`HOS_WEB_SENT`). A test started alone with `node --test` is served our own files, and so is whoever opens
`scripts/preview-server.js`.
To look at a copy: `node --expose-internals scripts/bare-web.js --out <folder>`; `--sizes` says what each page saves.

## 3. Data and modding

| File | What the website takes from it | How it gets there |
|---|---|---|
| `data/gui/navigation.json` | the menu, the phone bar, the Menu page | `gen-navigation.js` writes it into `shell.js` |
| `data/i18n/en.json` | every English word | `gen-i18n.js` writes `i18n-en.js`; `i18n-web.js --html-write` writes the markup |
| `data/i18n/<code>.json` | another language | fetched at run time from `/data/i18n/` |
| `data/gui/theme.ron` | every colour, size and layer step | `gen-theme-css.js` writes `theme.css`'s block |
| `data/help/topics.json` | help topics per address | fetched at run time |
| `data/keybindings/web.json` | page shortcuts | fetched at run time |
| `data/glossary.json` | the glossary cards | fetched by `glossary.js` |

A modder who changes a generated source must run its generator; the tests named in section 5
fail until they do. Files fetched at run time take effect on the next page load.

## 4. Interfaces

- `window.hosNav` (the menu data and the breadcrumb's path function), `window.hosHelp` (the help
  panel; `[data-help-id]` buttons open a topic), `window.i18n`, `window.hosIcon`, `window.hos`
  (events), `window.HOS_DEFAULTS`, `window.__HOS_WEB_VERSION`.
- The settings store: `localStorage` `humanity_settings`; the language `humanity_language`; the
  Menu's opener in `sessionStorage` `hos_menu_from`.
- The relay: `/api/` routes and the WebSocket at `/ws` (never through the service worker).

## 5. Rules that must stay true

- The menu block in `shell.js` equals what `gen-navigation.js` writes: `navigation-web.test.js`.
- `i18n-en.js` equals what `gen-i18n.js` writes, and no web file writes more words than its
  budget: `i18n-web.test.js`. A page's words load before the scripts that ask for them:
  `i18n-before-page-web.test.js`. Hints: `hints-web.test.js`. Glossary marks: `glossary-terms.test.js`.
  Accessible names and other static WCAG checks: `a11y-web.test.js`.
- No inline script, no `onclick`: `inline-script-web.test.js`; unescaped markup writes only go
  down: `inner-html-web.test.js`.
- Scripts are never served stale while online: `sw-fresh-code-web.test.js`.
- A `?v=` matches the pinned bytes: `script-versions-web.test.js`.
- What is sent is the same program as ours, in the same lines: `bare-web.test.js`; it reaches the servers and can
  hold up no deploy: `light-website-deploy.test.js`.
- Every `z-index` is a scale step: `z-index-scale-web.test.js`; text contrast: `contrast.test.js`.
- All of these are `scripts/tests/*.test.js` files, which `just rig-tests` runs (minus the few it
  lists as excluded in `scripts/rig-tests.js`); one alone: `node --test scripts/tests/<file>`.

## 6. Limits and known gaps

- **`app/web/` is generated and unused.** `scripts/bundle-web.js` (`just bundle-web`, run by `just
  ship`) copies `web/shared`, `web/chat`, `web/pages` and `assets/icons` into `app/web/` with a
  `manifest.json` of SHA-256 hashes, meant as an offline copy the desktop app could serve. Its own
  `app/web/README.md` says "nothing consumes it yet: the feature is half-built", and the native app
  no longer embeds a webview (the website's Tauri code is dead, below). Whether to finish or drop
  it is an open question for the operator in that README.
  Its `/index.html` is the homepage, as on the site, listed once (2026-12-18, BUG-546: a redirect to
  the chat was written over it and listed a second time; `scripts/tests/bundle-web-manifest.test.js`).
- **Dead Tauri code in shell.js:** the external-link fix, the webview tab system and the service
  worker's `__TAURI__` check date from a Tauri desktop shell; the desktop app is egui and never
  loads `shell.js`. The header comment's list of "valid active keys" is also out of date (pages
  pass their own key). Candidates for removal under the KISS rule; not removed here.
- **The website keeps its old single row above 768 px** until navigation rung 5 draws the desktop's
  two rows ([navigation.md](navigation.md)); the phone bar and `/menu` are the redesign's mirror.
- **`shell.js` is about 3,100 lines in one function.** Splitting it is not planned anywhere.
- The markdown renderer `web/shared/markdown.js` puts link targets into `href` without a scheme
  check; safe only for repo-committed documents ([markdown-reader.md](markdown-reader.md)).

## 7. What is next

Written plans: [navigation.md](navigation.md) rung 5 (the website's two rows and its own history)
and [navigation-redesign.md](navigation-redesign.md) section 11 (what the website mirrors next).
Suggestion, not a written plan: decide `app/web/` and remove the Tauri branches of `shell.js` in
one KISS pass.

## 8. Where to look

- `web/shared/shell.js`: the shell; the generated block between the `GENERATED NAVIGATION` lines.
- `web/sw.js`: the service worker, served at `/sw.js`.
- `web/shared/safe-markup.js`: the `data-on-*` runner, `hosOn`, `hosArg`, `hosEsc`.
- `web/shared/i18n.js`, `i18n-en.js` (generated), `glossary.js`, `icons.js`, `accessibility.js`.
- `web/shared/theme.css` (generated block), `settings.js`, `defaults.js`.
- `scripts/gen-navigation.js`, `gen-i18n.js`, `i18n-web.js`, `gen-theme-css.js`,
  `bundle-web.js`, `bare-web.js`, `pack-light-website.sh`, `sync-web-root.sh`, `bump-version.js`.
- `scripts/preview-server.js`: a local preview with the site's policy.
- Tests: `scripts/tests/navigation-web.test.js`, `sw-fresh-code-web.test.js`,
  `inline-script-web.test.js`, `script-versions-web.test.js`, `i18n-web.test.js`,
  `hints-web.test.js`, `glossary-terms.test.js`, `a11y-web.test.js`, `z-index-scale-web.test.js`.

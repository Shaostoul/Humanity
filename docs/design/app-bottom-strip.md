# The bottom of the app screen: an unfinished-software warning, the chat on every page, an Overview page

<!-- planned files: data/overview/demo_character.json data/overview/tiles.json -->

**Status (2026-10-30):** planned whole; **rung 1 built** (the warning, both apps, its Library
page); **its mute built 2026-11-02** (section 3.5, from his answer to decision 1); **the chat
footer, rungs 2 and 3, built 2026-11-15 on the desktop** (section 4.7), **replaced on 2026-12-18 by
the chat box on both apps** (section 4.8; docs/design/navigation-redesign.md 13.17); **with the four corners the
warning is a WIP badge at the top right instead, since 2026-12-14** (section 3.7). The Overview page waits for
the plan for the top menu (decision 5). Decisions for the operator are in section 7; nothing here is
decided for him except where his own words say so.

## 0. The operator's words (2026-10-30)

> What about an overview page? There could be a wide but short area anchored to the bottom of the
> current channel in chat. Maybe for the desktop app we can make the chat a footer that's anchored
> and collapsible/expandable to hide the chat on a give nonchat page. Then like a tightly packed
> overview of the default/demo/active character's stats, like nutrition, hydration, sleep, etc.
> Also, I feel we should slap an anchored warning somewhere on the menu pages not fps mode camera,
> that explains this software is wip and not to trust it with your life at the moment or whatever
> wording is appropriate. I want to make it obvious we can't be held liable for any harm prerelease
> software may cause. Until v1.0 I want to make it obvious it is still WIP. It could be anchored to
> the bottom of the screen. The footer chat would go above the WIP Warning visually. We could
> include a link on the wip warning to a page about more details about the warning and development.

It came up while deciding what united-humanity.us should open (the journal's open LANDING PAGE
question): the earlier proposal was a "Start here" page built round one search over the How-tos
and the Library; he is weighing an Overview page instead, or as well (section 5.5).

## 1. What exists today (read 2026-10-30)

- **The app frame.** `src/lib.rs` draws, each frame: the top menu (`pages/escape_menu.rs`) on
  every page but `None` (the first-person world) and `Title` (the title screen); then the page,
  through `gui/dispatch.rs`'s one table, which also adds the server strip (`pages/server_strip.rs`)
  under the menu on Media, Watch and Server Settings (Chat too until 2026-12-19, when its rooms
  list became where it names the server). In-world wall screens draw pages through
  the same table into their own textures (`gui/screen_surface.rs`), without the top menu.
- **The website's frame.** `web/shared/shell.js` on every page (41 of 42; `mission.html` is a
  forwarder): a fixed top menu with a spacer under it, a collapsible footer fixed to the bottom
  (`.site-footer`, folded by default, its toggle tab peeking above it), and the help button.
- **What the game tracks about a body** (`crates/humanity-systems/src/`, shown by the HUD, `pages/hud.rs`
  `vital_rows`): Food (`satiation`), Water (`hydration`), Energy (the sleep need: it drains over
  about sixteen waking hours and a night in a bed restores it, `systems/sleep.rs`), Air, Body
  temperature (`systems/body_heat.rs`), Shelter, Waste, Health (`player_health`), each wound and
  illness with what helps (`systems/wounds.rs`, `systems/illness.rs`), status effects; food also
  carries calories, protein, carbohydrate, fat, fibre and water per 100 g (`systems/food.rs`
  `NutritionProfile`). These reach the GUI as `GuiVitals` only while in the world: before it,
  `vital_rows` has nothing to say (`satiation_max` is 0).
- **The Real side** (`docs/design/two-realities.md`): Profile's Body & Measurements is the start of
  "Real Me"; the mandate is that every game system has a real mirror (vitals: real health metrics).
- **The first screen** is a setting (`page_to_config_str`: Humanity, Chat, Tasks, Maps, Notes,
  Calendar, Library; Humanity by default).
- **Nothing a person sees says the software comes as is.** The website's footer says "Public
  domain" and links CC0; the desktop app says nothing (finding 1 of the dated finding below).

## 2. The stack, bottom up

```
 +--------------------------------------------------------------+
 | top menu                                                     |
 | (server strip, on four pages)                                |
 |                                                              |
 |   the page                                                   |
 |                                                              |
 | (the page's own bottom panels: crafting queue, palette)      |
 |                                   +--------------------------+
 |                                   | the chat box, when open  |
 |                                   | (2026-12-18, section 4.8)|
 +--------------------------------------------------------------+
 | unfinished-software warning: one line            (rung 1)    |
 +--------------------------------------------------------------+
   the operating system's taskbar
```

- **One entry point**, `gui::bottom_strip::draw`, called once a frame by `lib.rs` after the top
  menu and before the page. egui stacks bottom panels in the order they are added, the first
  outermost, so it adds the warning first (and the update line); the page's own bottom panels
  come later and sit above it, and its side panels end where the strip begins. The chat box
  (`gui/chat_box.rs`, section 4.8) is not a panel: it stands on the strip at the window's right,
  over the page, on the footer's layer (`layers::Layer::Footer`). Until 2026-12-18 the chat footer
  was the strip's second panel, across the whole window.
- **Where it shows:** every page a person reads, the title screen included; never the
  first-person world (`GuiPage::None`); never an in-world screen (the dispatch table does not call
  it, so a monitor in the world stays part of the world).
- **The website** builds the same layers in `shell.js`: the warning fixed at `bottom: 0`, the
  footer standing on it (`bottom: var(--hos-wip-h)`), and a spacer as the page's last element so
  nothing is hidden under it (the chat page's message box included). The chat box stands on the
  warning the same way, over the footer (section 4.8). **The footer, opened, is room too**
  (2026-12-20): the website's own band of links (the licence, GitHub, the mirror, Privacy, the
  content policy; the app has none), folded until the person opens it with its tab. It is built
  folded, or open as it was left (`footer_collapsed`), never open and folded a moment later as it
  was, when on a phone its band (151 px at 412 wide) lay over the bottom of the page while the page
  loaded; while it is open its height is `--hos-foot-h` (0px folded), and the room every page keeps
  is `--hos-bottom-h`, the warning's (or the corners' bar's) height and the open footer's, which
  `shell.js` alone defines. The spacer is the shell's now, on every page, a finished site's too (it
  keeps the open footer's room there), `.hos-bottom-spacer`, its height `--hos-bottom-h`.
  **Every other element fixed or sticky at the bottom of the window stands on that room**
  (2026-10-30, the open footer added 2026-12-20): `bottom: var(--hos-bottom-h, 0px)`, or
  `calc(<its offset> + var(--hos-bottom-h, 0px))`, Settings' Save bar, the chat's phone drawers, the
  Tasks drawer, the dialogs' backdrops and the toasts among them; the one other answer is a layer
  over the whole window above the strip (a full-screen viewer, the phone menu), which hides the
  warning while it is open; only the footer and the chat box over it stand on the warning itself
  (`--hos-wip-h`). `scripts/tests/wip-strip-room-web.test.js` finds every such rule in
  web/ and fails on one that does neither. **A page box as tall as the window** (`height:
  calc(100vh - <the menu>)`: Settings, Accord, Calendar, Inventory, Maps, Notes, Profile, the Files
  panes) subtracts `var(--hos-bottom-h, 0px)` too (2026-10-31; the open footer 2026-12-20), or the
  spacer after it makes the whole window scroll by the strip's height over the page's own
  scrollbar, and an open footer covers its foot; the same test fails on one that does not. The
  footer's own test is `scripts/tests/site-footer-web.test.js`, and in a browser at 412 px
  `scripts/phone-web.js`'s COVER opens it on every page of the phone path and fails on a page whose
  end it covers (`docs/design/phone-tester-path.md`). Checked against the code 2026-12-20:
  `web/shared/shell.js` (`footerFold`, `bottomSpacer`, `--hos-bottom-h`). **The desktop's twin:** egui anchors a window to the
  whole screen, not to the room the bottom panels leave, so a window anchored to the bottom adds
  `bottom_strip::height(ctx)` to its offset (the first-minutes tour card, the toasts) and the
  themed dialogs are kept inside `bottom_strip::room_above(ctx)`; in the world, where the strip
  does not draw, both are the whole screen.
- **Budget, all layers:** nothing per frame when idle. Each layer lays out a few labels on frames
  the app already draws, reads no file, keeps no cache, and never asks for a repaint. The website
  builds static DOM once; it watches the strip's size and, for the mute (3.5), listens for a click
  on Mute, the address changing and the mute changing in another tab, with one timer for a mute's
  end.

## 3. The unfinished-software warning (rung 1, BUILT)

### 3.1 The words

From the dated finding, `docs/reference/findings/2026-10-30-wip-warning-and-liability.md`, which
read the licence, the UK, EU and Washington law from primary sources. Its short answer, which the
words follow: the licence (CC0 1.0 when it was read; since 2026-11-14 the code is under the AGPL,
whose section 16 does limit liability) already disclaimed warranties but had no liability limit; a
warning makes the risk obvious and warnings count in every law read; no warning makes anyone
immune, and several rules forbid excluding liability for death or injury from negligence.

- The line (`wip.line`): "Unfinished software: it can be wrong, break, or lose your work. Do not
  rely on it for health, safety, food or water. It comes as is, with no [[warranty]]." The word
  warranty is a glossary term (`data/glossary.json` `warranty`).
- The link (`wip.more`): "What this means", with its hint (`wip.more_hint`). It opens the Library
  on the details page, except during the desktop's first-run setup (the title screen before
  `onboarding_complete`), where the same page opens in a window over the setup, with Close
  (`wip.more_setup_hint`, `wip.details_close_hint`), from the copy of the Library already loaded:
  the Library page carries the top menu, and the link must not be a way into the app before the
  person has an identity (2026-10-30, the seams review). A browser was the other choice and was
  not taken: the setup may be offline, and a person new to computers should not be sent out of it.
- The version (`wip.version`): "Version {{version}}", the running version.

**Why not "we can't be held liable for any harm":** the finding shows that is untrue in places
(UCTA 1977 s.2(1), the Consumer Rights Act 2015 s.65, the EU Product Liability Directive Article 15,
the Consumer Protection Act 1987 s.7), and an untrue disclaimer can read as misleading. The
details page carries the limit that can honestly be claimed: "to the extent the law allows".

### 3.2 The details page

`docs/user/rights/unfinished_software.md`, in the Library's "Your Rights and Consent" shelf
(slug `unfinished-software`; `node scripts/build-library.js`), so the desktop Library and the
website's `/library#unfinished-software` show one document. It says what unfinished means here
(BUG-216 and the 48-of-60 species review as real examples; saves may not carry over before 1.0),
what not to rely on it for, what "as is, with no warranty" means with the licence's own words (the AGPL's section 15 since 2026-11-14), the
"to the extent the law allows" sentence and its honest limit, when the warning goes (1.0), how the
project is built, how to report a problem, and the emergency line.

**Grown into the in-depth page, 2026-11-02** (the operator, answering decision 1: "probably a link
to some doc in the library going into depth about the whole in development thing and why the
warning bar exists and everything else you think we should include"). The bar already linked a
Library document, so that document became the in-depth one rather than a second document beside
it with half the same words and a second link crowding a one-line bar. Its outline now: what
unfinished means here; what can go wrong (things break; saves and settings whose format can change
before 1.0; a server's world that may be reset; a server that may go away, with what goes with it);
what stays yours all the same (the account is a key on the person's own device, backed by the
recovery phrase; direct messages sealed, with the algorithm names from
`docs/reference/cryptography.md`; room messages NOT sealed; "these describe how it is built, they
are not promises"); what is not promised (as is, the licence's words, the "to the extent the law allows"
sentence, what not to rely on, the emergency line); why the warning is there (honesty, the
finding); muting it (where, how long, what it does and does not do); when it goes away; how to
report a problem; the roadmap and the road to 1.0. It stays inside the finding's limits: no word
claims the app or anyone in it is safe. Library markdown renders no `[[term]]` marks in either app,
so the page explains each word where it first uses it, and the glossary gained the two terms it
lacked (`public domain`, `aes-256-gcm`) for the Dictionary and the desktop reader's word lookup.

### 3.3 Look and behaviour

- One line, the full width, on `warning_bg` (a new theme token: dark amber, pale amber on the
  website's light theme) under a 1 px `warning` edge; the words in `text_primary`, the link in
  `warning`, the version in `text_muted`, the glossary word in `accent`. Every pair is held to
  WCAG AA in both themes by `scripts/tests/contrast.test.js` (seen red with a failing ground).
  Readable, not shouting: small text, no animation, no flashing.
- On a narrow window the words wrap; the warning is never cut short.
- **Until 1.0, decided by the version**, `bottom_strip::wip_shown` (desktop) and `hosWipShown`
  (website), one rule held to one list of versions by both apps' tests
  (`scripts/tests/fixtures/wip-versions.json`): every 0.x shows it, every pre-release of 1.0 shows
  it (`1.0.0-rc.1`), a version neither can read shows it, a release (`1.0.0`, `1.0.0+build`) hides
  it. No setting can leave it on or switch it off for good: a mute (3.5) chosen in the app hides
  it for a week at most, and never past a new version. A test fails on the day the version reaches 1.0
  (`the_running_version_shows_the_warning_until_one_point_oh`), so removing the warning is a decision.
- **Muted for a while, never dismissed** (2026-11-02, section 3.5).
- Accessibility: the website's strip is a `role="note"` region with a label (`wip.label`); its
  link is reachable by keyboard and carries its hint; the desktop link has its hint by key.

### 3.4 Built, and where

| Part | Desktop | Website |
|---|---|---|
| The strip | `src/gui/bottom_strip.rs`, called by `src/lib.rs` | `web/shared/shell.js` (`wipStrip`, CSS `.hos-wip-strip`) |
| Words | `data/i18n/en.json` `wip.*` | the same keys (English in the markup, `i18n.js` for others) |
| Colour | `data/gui/theme.ron` `warning_bg`, `theme.rs`, Settings editor row | `theme.css` `--warning-bg` (generated; light value in `gen-theme-css.js`) |
| Details | the Library, `unfinished-software` | `/library#unfinished-software` |
| Tests | `bottom_strip.rs` tests (version list, on every page and never in the world, the panel takes room, the link's page ships) | `scripts/tests/wip-strip-web.test.js` (7 tests, each seen red on a broken copy of web/), `contrast.test.js` (4 new pairs) |
| Pictures | `tests/snapshots/wip_strip.png`, `wip_strip_narrow.png`, `wip_strip_title.png`, `wip_details.png` | |
| The mute (3.5) | `src/gui/bottom_strip/mute.rs`, its tests `mute_tests.rs`; config.json `wip_mute`; the Settings row in `pages/settings/notifications.rs` | `shell.js` (`hosWipMuted`, `window.hosWipMute`), `pages/settings-app.js` `renderWipMuteRow`, `pages/library-app.js` (`hos-library-doc`); `scripts/tests/wip-mute-web.test.js` (8), `wip-strip-room-web.test.js` (the muted height) |
| Its choices and rule | `data/gui/wip_mute.json` (both read it); `scripts/tests/fixtures/wip-mute-cases.json` (both tests run it) | the same |
| Its pictures | `tests/snapshots/wip_strip_muted.png`, `wip_mute_menu.png`, `wip_strip_title_muted.png`, `wip_mute_settings.png` | |

### 3.5 The mute (BUILT 2026-11-02)

The operator's answer to decision 1 (section 7, his words exactly there): a mute for this session,
one day or one week, and a link to an in-depth Library page (3.2). The orchestrator's additions,
built as proposed and his to overrule: a mute ends early when a new version starts, it is kept on
this device only, and the title screen shows the bar whatever the mute (his answer 2).

- **The control.** Mute, beside What this means, opens a menu above the bar with the choices of
  `data/gui/wip_mute.json` (both apps read it; each choice is `session` or a number of `seconds`,
  with its words and hint by key; a choice that is neither, or both, is refused). Not offered
  during the desktop's first-run setup, which shows the bar anyway.
- **Muted, it takes no room.** Desktop: the panel is not added, so `height` is 0 and `room_above`
  is the whole screen. Website: the strip is `hidden` and `--hos-wip-h` is 0px, so every rule
  standing on it stands on the window's bottom (the room test holds this, red first with the old
  measuring).
- **When it ends**, one rule (`mute::muted`, `hosWipMuted`) held to one list of cases by both
  apps' tests: at its time; at the next launch for a session mute (the desktop never writes one to
  config.json, `mute::kept`; the website keeps it in sessionStorage, so a new tab shows the bar);
  and with a new version, whatever its length. A record either app cannot read is no mute.
- **Where it does not apply** (`mute::always_here`, the website's `alwaysHere`): the title screen
  (the website's mirror: the front page) and the warning's own Library page. There a mute in force
  reads Muted, and its menu says until when, with Show it again. The website's Library opens a
  document with pushState, which fires no event, so it announces `hos-library-doc` for the bar to
  follow the reader onto and off its page.
- **Kept on this device only**: desktop config.json `wip_mute` {`until`, `version`}, read leniently
  (a damaged record is no mute and never makes the whole file fail to load); website localStorage
  `hos_wip_mute` (a day or a week) and sessionStorage `hos_wip_mute` (this session), every read and
  write in try/catch, so a blocked storage just means the bar shows. It is a setting the person
  chose, not a cache (CLAUDE.md's no-caches rule). Never sent to a server.
- **Settings > Notifications > Muted** (both apps, beside the other mutes): "Unfinished-software
  warning", then muted until when with Show it again, or Showing on every page with Mute and the
  same choices (GUI-first: whatever the bar does, Settings can do and undo).
- **Budget:** a comparison per frame; the choices are read when a menu opens (the desktop once for
  the run, the website each time it opens); the website sets one timer for a mute's end.
- **A hand-edited config.json** can hold a longer mute than the app offers; it still ends with the
  next version, and Settings still shows it with Show it again.

### 3.6 The chat videos' dock shares the strip's layer (2026-11-06)

A playing chat video whose row leaves the view moves into a small box (docs/design/media-player.md,
"Rung 3: the anchored dock"; `src/gui/pages/chat/video_dock.rs`). The operator, on where it goes
when the person leaves the chat: "Let's have it follow around app. Like how we have the chat footer
on nonchat pages." So it is drawn in this layer (gui/layers.rs 30, the footer's) on every app page,
never in the first-person world and never on an in-world screen, at the right edge standing on the
strip (`room_above`): on the warning, and on the chat footer when it shows (since 2026-11-15 the
footer's height is part of `bottom_strip::height`, so it comes off the room the same way). On a page
it is placed clear of the page's own controls, or shown as a slim tab where it would cover them; on
the Chat page it sits at the side of the message list instead. The two stack: the footer across the
bottom, the dock above it at the right.

### 3.7 With the four corners, a WIP badge instead of the strip (operator, 2026-12-14)

Checked against the code 2026-12-14: `src/gui/bottom_strip.rs` (`draw_at`),
`src/gui/pages/menu/wip_badge.rs`.

The operator, on the four corners' first rung: "Then we can move the WIP notice to the settings
button. Have the text just be WIP and the background/border yellow. ... That way we can get rid of
the big yellow bar but, still have the WIP logo always present. Hovering/clicking on it could bring
up a popup with the exact warning and a button leading to the library page with full information
about the meaning of being WIP." (His whole message is in docs/design/navigation-redesign.md,
section 13.11.)

So on a computer whose top bar is the four corners, `draw_at` leaves the warning out on every page
the corners draw on, and the badge stands in for it: a yellow band with the letters WIP on the
slanted end of System's corner, whose hint is this warning's sentence and whose press opens it with
What this means, the same Library page. What stays as it was: the title screen shows the whole
strip every time the app opens; a phone, the two rows and the one-row bar show the strip on every
page; the update offer and the chat footer still stand at the bottom. The badge is not muted (a mute
gives back the strip's room, and the badge takes none of the page's), and it goes at version 1.0
with the strip (`wip_shown`).

## 4. The chat footer (rungs 2 and 3, BUILT 2026-11-15, desktop; REPLACED 2026-12-18)

Sections 4.1 to 4.7 are the footer as it was planned and built; section 4.8 is the chat box that
replaced it on 2026-12-18, on both apps.

### 4.1 What it is

The desktop app's chat, as a footer above the warning on every page except Chat itself: so a
person on the Inventory, the Library or the Maps page still sees the conversation and can answer
it, without leaving the page. In the operator's words, "anchored and collapsible/expandable to hide
the chat on a given nonchat page".

### 4.2 Three states

- **Off:** no footer. On the Chat page (the page is the chat), in the world, on in-world screens,
  when not signed in to any server, and when the person turns it off.
- **Folded** (the default when on, rung 2): one line, the warning's height. The current channel's
  name, its latest message as "name: words" cut to the line, the unread count when there is one, an
  unfold arrow, and Open in Chat.
- **Unfolded** (rung 3): a short, wide strip of the current channel, 220 points tall by default (about 180 in the first plan; raised at merge on 2026-11-15 so more than three lines of messages show),
  resizable from its top edge between about 120 px and 40% of the window: the last messages, newest
  at the bottom as on the Chat page, and the composer under them.

### 4.3 How it relates to the Chat page

One conversation, two views of it. The footer shows `chat_active_channel`, the same channel the
Chat page has open; picking another channel in the footer changes it for both. The draft is the
same (`chat_input`), so a sentence started in the footer is there on the Chat page. Sending is the
Chat page's own send path, so line limits, the send limiter, replies and the protected setup apply
unchanged. Unread counts and mentions come from the chat's notification work (being changed now)
and are read, never recomputed. Opening the Chat page hides the footer; leaving it brings the
footer back in the state it was in.

### 4.4 Code shape

`src/gui/bottom_strip/chat_footer.rs` (removed), drawn by `bottom_strip::draw` after the warning. The message
rows and the composer must be the Chat page's own, not a second copy: rung 2 extracts the row
renderer and the composer from `pages/chat.rs` (which is at its file-size budget) into
`pages/chat/rows.rs` and `pages/chat/composer.rs` that both call. That extraction is why it waits
for the notifications work to merge.

### 4.5 Settings, words, budget

- A Settings row, Chat footer: Off, Folded, Unfolded (`config.json`), and the unfolded height
  remembered; a keymap entry (data, not code) folds and unfolds it.
- Words by key (`chat_footer.*`), a hint on every control, theme tokens only.
- Folded: one line built from the newest message each frame (microseconds), no cache. Unfolded:
  only the visible rows are laid out, as the Chat page does.

### 4.6 The website

The website's chat is its own page, and a footer on every other page would open a relay
connection on every page. Native first (the operator said "for the desktop app"); the website only
if he wants it (decision 7.4), standing on the warning through `--hos-wip-h`. **Not built on the
website (2026-11-15):** his answer to decision 4 was "Let's do desktop only for now", so the
2026-11-15 job built the desktop app's footer only; a website footer is his call to reopen.

### 4.7 Built (2026-11-15), and where

The desktop app's footer, as planned above, with these choices made while building it (each his to
overrule):

- **Where it shows:** every page behind the top menu except Chat. Off on the title screen too: it
  has no top menu, holds the first-run setup, and is the game's own front; the footer starts on the
  pages behind the menu. "Signed in to a server" is a server the app connected to and was not
  disconnected from by hand (`connected_server_url`, not `ws_manually_disconnected`), not the
  socket's state of the moment, so a reconnect does not make the footer come and go.
- **The unread count** is how many other conversations carry the Chat page's unread mark (the dots
  in its channel list: the active server's rooms and DMs, and each other signed-in server's). The
  notification list's count is the bell's, already on every page in the header.
- **Unfolded** lays out the last 50 messages (`ROWS_SHOWN`); the Chat page has the rest. The strip
  stays between 120 points and 40% of the window; the height is kept when a drag of the edge ends,
  not when a smaller window clamps it. In the footer the composer may take up to 80% of the strip
  (60% on the Chat page), so its box is never pushed out of a strip at its lowest.
- **The footer's composer** is the Chat page's (`pages/chat/composer.rs`, `Place::Footer`): reply
  banner, typing line, who can read the channel, the line limit's counter, the box, @mentions,
  Send. It leaves out the Chat page's search, pins, help and Attach buttons, which open the Chat
  page's own panels: Open in Chat is beside it. The two keep their measurements apart and share
  the box (`chat_composer_input`), so the draft, its caret and a focus request follow the person.
- **The folded line's message** is the newest the rows would show (`rows::newest`, the same filter
  as the rows, blocked people left out) through `rows::preview`: what the protected setup withholds
  stays withheld, a file reads "(a file)", the formatting marks are taken out.
- **The key** is Alt+C, read from its row in `data/keymaps.ron` (`id: "chat_footer_fold"`, the F1
  list's Menu block), so changing the row changes the key; it folds and unfolds, and never turns
  an Off footer on (Settings does).

| Part | Where |
|---|---|
| The footer | `src/gui/bottom_strip/chat_footer.rs` (removed), drawn by `bottom_strip::draw_at` after the warning |
| The rows and the composer, one copy each | `src/gui/pages/chat/rows.rs`, `src/gui/pages/chat/composer.rs` (moved whole out of `chat.rs`, 4_366 lines to 2_744) |
| Setting | config.json `chat_footer` {`mode`, `height`}, read leniently; a Chat footer row in Settings (both removed 2026-12-18 with the footer, section 4.8) |
| Key | `data/keymaps.ron` (`id`), `pages/keymap.rs` `shortcut` |
| Words | `data/i18n/en.json` `chat_footer.*` (and the moved rows' and composer's words, `chat.*`) |
| Tests | `chat_footer_tests.rs` (drawn on a page and not on Chat, the title screen, in the world or signed out; folded is one line; unfolded's box on screen above the warning and with it muted; a typed line through the Chat page's send path; the same draft; Off takes no room; the key; windows stand on it; the unread count; the lenient read), `keymap.rs` (every shortcut row reads) |
| Pictures | `tests/snapshots/chat_footer_folded.png` (removed), `chat_footer_unfolded.png` (both removed with the footer) |

**Left for later:** a channel picker in the footer itself (today Open in Chat changes channel); the
Chat page's Attach, search and pins from the footer; the website (decision 4). All three came with
the chat box (4.8): its rooms list, the composer's tools, and the website's box.

### 4.8 Replaced by the chat box (2026-12-18, both apps)

The operator, 2026-12-18, of the Society page: "I'm not liking how the current chat line spans the
full width of the window." And: "we could just have a resizable box appear for the chat at the
bottom right. Like the button expands. The top left of the box remains the chat icon but when
expanded it collapses the chat window. This way the chat window can look the same in the society
window too and all other pages." So the footer, its Settings row (Off, Folded, Unfolded) and its
key went, and the chat on every page is the chat box, opened by the chat button (the bell's place
in the top menu). The whole design is docs/design/navigation-redesign.md 13.17; what it means for
this strip:

- **It is not a strip.** The box stands on the warning (and the update line) at the window's
  right, its bottom on `bottom_strip::room_above`, its top under the top menu, its size kept
  (config.json `chat_box` {`open`, `width`, `height`}). `bottom_strip::height` is the warning
  and the update line alone again; a window anchored to the bottom stands on them, not on the box.
- **What carried over from the footer:** the Chat page's own rows and composer (`Place::Box`, with
  the composer's tools now), one conversation and one draft shared with the Chat page, the unread
  count, Open in Chat, Alt+C (`data/keybinds.toml` `chat_box`), and "never on Chat, the title
  screen or in the world".
- **The website** has it too, standing on the warning through `--hos-wip-h` as section 2 asks: the
  Chat page itself in a frame (`/chat/?box=1`), so it is one chat, not a second.

| Part | Where |
|---|---|
| The box | `src/gui/chat_box.rs` (tests `chat_box_tests.rs`); web `web/shared/shell.js` ("The chat button and the chat box") |
| Its kept size | config.json `chat_box`, read leniently (`chat_box::read_kept`); web localStorage `hos_chat_box` |
| Pictures | `tests/snapshots/chat_box.png`, `chat_box_wide.png`, `corners_chat_box.png` |

Checked against the code 2026-12-18.

## 5. The Overview page (rungs 4 to 6, NOT BUILT)

### 5.1 What it is

One tightly packed screen of the active character's state, "like nutrition, hydration, sleep,
etc.": everything the game tracks about a body and a home, at a glance, each number with a plain
word beside it ("Water 48%: drink soon") and its hint, coloured by the HUD's own severity (success,
warning, danger), never colour alone.

### 5.2 What it shows (the Sim side)

Tiles, each one domain, all from values the app already has:

| Tile | From |
|---|---|
| Body: Food, Water, Energy (sleep), Air, temperature, Waste | `GuiVitals` through `hud::vital_rows` in Always mode |
| Health, wounds and illnesses, what helps | `player_health`, `GuiVitals::care` |
| Where you are: shelter, the air and what it feels like | `GuiVitals` (`shelter_note`, `air_c`, `feels_c`) |
| Home: power, water, air | the Home page's live values (`power_balance`, `water_days_autonomy`, `air_breathable`) |
| Today: the next quest step, tasks due, crops ready | quests, tasks, `GuiCrop` |
| What you ate today: calories and the macronutrients | `systems/food.rs` (needs a day's intake log: the first new data the page asks for) |

### 5.3 Whose character

- **Active:** the character of the last pairing played (Play repeats it,
  `docs/design/play-characters.md`), live in the world (the Esc menu over the world).
- **On the menu, before the world:** the vitals are not synced yet, so the page reads the active
  character's last saved state from its save once when opened, labelled "as of" its save time.
- **None yet:** a demo character from data (`data/overview/demo_character.json`), labelled
  Example on every tile, never mistaken for the person's own.

### 5.4 The Real side

On the app's side (your real life; there is no Real/Sim toggle, `two-realities.md`), the Overview is the person's own real tracking (Real Me: what
Profile's Body & Measurements holds, and later diet, sleep and fitness logs). It shows only what
the person entered; an empty tile says how to start ("Add your weight"). Real and Sim numbers are
never mixed on one screen.

### 5.5 The app's first screen, and the website's front door

- **App:** Overview added to the first-screen choices; whether it becomes the default is decision
  7.5.
- **Website:** it has no character, so the front door would show the demo character's Overview
  (static data, labelled Example) as "what HumanityOS keeps track of", with the tiles linking to
  the tools. The "Start here" idea fits on the same page: a one-line mission, then one search over
  the How-tos and the Library ("what can it do for me now"), then the Overview ("what it looks
  like"). Which leads is decision 7.6.

### 5.6 Data, not code (infinite of X)

The tiles are data, `data/overview/tiles.json` (id, side real or sim, a reader name, the words and
hint keys, the order), not a list in code. A reader name picks one of a small registry of
functions that read a value the app has, so a tile for an existing value is a row; a new kind of
value is a new reader.

### 5.7 Budget

It reads values already in `GuiState`; the saved state is read once when the page opens or the
active character changes; no file is read per frame; no cache is kept.

## 6. The rungs, in order

1. **The warning** (BUILT 2026-10-30): both apps, its words, its token, its Library page, its
   tests, its snapshots. Checks: `just lints`, `just test-lib`, the relay check,
   `node --test scripts/tests/`, `node scripts/check-doc-links.js`, the snapshots read by eye.
2. **The chat footer, folded** (BUILT 2026-11-15, section 4.7; replaced 2026-12-18 by the chat box, 4.8): extract the row renderer and
   composer from `chat.rs`; the folded line; Open in Chat; the Settings row. Checks: a headless test
   that sending from the footer goes through the Chat page's send path, a snapshot folded over the
   Inventory page.
3. **The chat footer, unfolded** (BUILT 2026-11-15; replaced with it): the strip, its resize, the composer, the
   keymap entry. Checks: the same draft on both views; a snapshot unfolded.
4. **The Overview, Sim side, live:** the tiles from `tiles.json`, the readers, the demo
   character; reachable from the menu. Checks: snapshots with the demo state, a test that every
   tile's reader exists.
5. **The Overview before the world, and the Real side:** the saved state read, "as of"; the Real
   tiles from Profile; the first-screen choice.
6. **The website's front door:** the demo Overview and the Start-here search on one page (after
   decision 7.6), mirrored from the desktop page.

Files rung 1 deliberately did not touch, because other work is changing them now: `homes.rs`,
`herd.rs`, `household.rs`, `quests.rs`, `onboarding.rs`, `tasks.rs`, `chat.rs`.

## 7. Decisions for the operator

**Answered 2026-11-02** (his words exactly):

- **1, dismissing the warning:** "We could have like a "mute for this session" button in the warning
  bar. What do you think about like mute for this session,  one day, one week? Oh, and probably a
  link to some doc in the library going into depth about the whole in development thing and why the
  warning bar exists and everything else you think we should include." So: a mute with three
  lengths (this session, one day, one week), and a Library document behind a link in the bar. The
  orchestrator's additions, his to overrule: a mute ends early when a new version starts (the
  unfinished state is per version), it is kept on this device only, and the title screen shows the
  bar whatever the mute (answer 2). **Built 2026-11-02** (section 3.5; the in-depth page, 3.2).
- **2, the title screen:** "It should stay on the title. I think it helps keep it honest."
- **3, a lawyer reading the wording:** "Whenever we get the money for it."
- **4, the chat footer:** "Let's do desktop only for now."
- **5, the Overview as the first screen:** "I feel like the Humanity page was kinda meant to be the
  overview but we're kinda missing the mark. Realistically we need to think about the top menu
  buttons/pages. I also think we need to work on the "game" buttons. Like play and characters. The
  characters page definitely needs work because, it looks confusing right now. The left and right
  bar areas are small so a lot of text is crammed vertically. We need to even things out." So the
  Overview is not a new page: the Humanity page becomes the overview, after a plan for the top
  menu, the Play and Characters buttons, and the Characters page (its side columns too narrow, its
  text crammed vertically).
- **6 and 7** (the website's front door, the demo character) are still open. Decision 6 now has a
  design and a prototype to choose from, [front-door.md](front-door.md) (2026-11-02): a title
  screen with the search and Start here and a row of update cards from #announcements (a signed
  release's card dressed its own way; no chat slice, the operator's answer the same day), which
  leaves the demo character off the front door (its section 6).

The decisions as they were put:

1. **Can the warning be dismissed?** Proposed: no. It is one thin line, and its point is that it is
   always there until 1.0. The alternative, if it gets in the way: fold it to a small "Unfinished"
   tab for the session, still a link, back at every launch, with no setting.
2. **The title screen carries it too** (built so; it is a menu page). Say if it should not.
3. **The wording:** the finding's; a lawyer should read it before 1.0 (the finding says what a
   lawyer would settle). Change any word and the tests hold both apps to the new one.
4. **The chat footer on the website** too, or the desktop app only (proposed: desktop only).
5. **The Overview as the app's default first screen**, in place of Humanity.
6. **The website's front door:** the Overview, the Start-here search, or both on one page, and
   which leads. Proposed: both, the search first.
7. **The demo character:** its name and look, and whether the website shows it at all.

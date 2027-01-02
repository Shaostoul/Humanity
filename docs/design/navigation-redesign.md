# Navigation redesign: the Menu button, the breadcrumb, the chat button and the notices

<!-- planned files: data/gui/breadcrumb_separators.json data/gui/vignettes.ron -->

**Status (2026-11-30): rungs 1, 2 and 3 BUILT in the native app** (the data and words, the Menu
page, the one-row top bar on a phone and by choice on a computer; section 11 says what was built and
what the website needs to mirror it). Rungs 4 to 7 are still plan. **Section 13, the four corners on a computer: rung 1 built on
2026-12-14 as a choice of the top bar (13.10), its sections and WIP badge the same day (13.11), then
white words, the bell's band, the page's tint and the lit word's colour cycle (13.12), then the tint
to the window's edges, every corner's border and the WIP letters along their slant (13.13), the
clock and a door into the world on the two left corners' bands (13.14), the rest planned (13.8), three questions for the operator still open (13.9). On 2026-12-18 the bell became the
chat button, opening the chat in a box on any page, and the notices became a place in the chat
(13.17), on both apps.** **What this document calls Settings > Appearance, Animations or
Widgets is the Theme page since 2026-12-23** ([theme-page.md](theme-page.md)). Section 10's questions 1 to 4 and
6 were decided on 2026-11-30 by the orchestrator on the operator's "we need to get that menu fixed"
(the doc's own recommendations), not in the operator's own words. First written 2026-11-23 from the
operator's words on his phone
(v0.1572.0, a OnePlus 9 Pro, 412 x 915 points). It extends, and in places replaces, the top menu of
`docs/design/navigation.md` (the double menu, the layers, Back and Forward) and builds on the bell
and list of `docs/design/notifications.md` (rung 1 and rung 2 part 1). The phone's Chat layout is
`docs/design/chat-layout.md` ("The phone layout"); the widgets and words rules are
`docs/design/ui-system.md`. Native egui first, the website mirrors it.

## The operator's words (2026-11-23, verbatim)

"Let's turn the main menu into a hamburger that's a table of contents like scrollable noncollapsible list. Like it takes up the full screen since mobile phone screen space is so limited and people with bad eyesight will be using it. We'll have like the hamburger icon followed by the text "menu" as a RGB channeling button then we can do the breadcrumb after with the H icon, parent page, sub page. Let's do a like right arrow, right bullet, or middle dot text character. between the H icon, parent, child. Then top right we'll have a notification bell icon that can pull up a full page notifications list. We'll have to build something like that for desktop too. We'll want a dedicated page for notifications and a simple popup of the most recent. Then clicking the notification should take the user to the relevant page. Or if it's a chat it loads the channel and sets the view to the reply so the user can read the full thing and previous/future conversation. We can also move that button that switches buttons from icon+text, icon only, text only to inside the hamburger as an extra chapter thing at the bottom with the 3 toggles listed with text. I guess the right term would be like radial buttons. That way the breadcrumbs can change to user preference. Also, the mobile shows the ? button at the top right that displays desktop shortcuts like F1. I can't do F1 on my phone. We can keep the forward/back page buttons at the top left most side. We can make their icon be the animated RGB like we want the menu button border and the dots between breadcrumbs. Also, when I log in on my phone and go to chat have it load the last channel or default to global. Right now it loads the server list which is kind of confusing since when I click on the global channel it doesn't load the channel text chat area. Right now I have to click to go to another channel, then click "Rooms", the click back to global for it to show. I have no way of closing the rooms list without switching channels."

The last three sentences (open the last channel, tap the selected room, close the rooms list) and
the "?" on a phone were fixed the same day (Part A, section 9). Everything else is this plan.

**Page audit (2026-11-24):** every page, how it is reached, the orphans and the merge list are in `docs/design/page-audit-2026-11-24.md`; build the Menu page from it.

## 1. What there is today (checked 2026-11-23)

| Piece | Where | Note |
|---|---|---|
| The double top menu: the primary row (categories, More, the button-display switch, the bell, "?") and the secondary row | `src/gui/pages/escape_menu.rs`, data in `data/gui/navigation.json` | 48 and 40 points; on a phone the two rows cost 88 points of 843 |
| Back and Forward | `docs/design/navigation.md` rung 2, `src/gui/history.rs` | already drawn at the left |
| The button-display switch ("Aa", Both, IconOnly, TextOnly) | `state.nav_display_mode`, `NavDisplayMode::next` (cycles), `nav.display_mode` words | one button that cycles; hard to know what the next press gives |
| The notices bell, its count and a small panel (since 2026-12-18 the chat button and the Notices in the chat, 13.17) | `src/gui/notice_panel.rs` (removed), `widgets/notice_bell.rs`; web twin in `web/chat/chat-notify.js` and the shell | notifications.md section 3, item 3; entries open their conversations |
| RGB cycle tokens | `theme.ron`: `animations_enabled`, `nav_separator_animation`, `nav_active_border_animation`, the `anim` codes (OFF, SOLID, RGB_CYCLE, PULSE) | the active tab's border and the row separator already cycle |
| The "?" help toggle | `src/gui/pages/keymap.rs` `draw_help_toggle` | its panel lists the desktop's keys; hidden on a phone since 2026-11-23 |

## 2. The top bar, left to right

`[Back][Forward]  [ ≡ Menu ]  (H) · Parent · Child ........................ [Bell]`

1. **Back and Forward** at the far left, as now. Their glyphs take the shared RGB treatment (3.3).
2. **The Menu button**: the hamburger icon followed by the word "Menu" (key `nav.menu`), a finger
   tall (the theme's `touch_target`), with the animated RGB border. It opens the Menu page (section 4).
   On the website it is the button that replaces the single row's wrapped links under 640 px.
3. **The breadcrumb**: the H (home) icon, the parent page, the child page, as buttons: tapping the
   H goes Home, the parent goes to the parent page's landing, the child is the current page (not a
   button, marked as current for screen readers). A page with no parent shows H and itself only;
   Home shows H alone. Where a page's parent is comes from `navigation.json` (the category the page
   sits under), never a second table.
4. **The separator**: the three characters he named, offered as a setting (Settings, Appearance,
   "Breadcrumb separator", three radio buttons with words), default **the middle dot**.
   Recommendation and why: the middle dot is the narrowest of the three and is read by screen
   readers as a pause, not as a word ("greater than", which the right arrow is read as on some
   readers); on 412 points the breadcrumb of three levels with "Home · Farming · Beds" must not
   wrap. The arrow reads best for people with low vision who want direction; the setting costs one
   key per choice and a string (data, not code: `data/gui/breadcrumb_separators.json`, so a fourth
   can be added without code, the infinite-of-X rule).
5. **The bell** at the top right (section 6), with its unseen count. The "?" is not in this row:
   help moves into the Menu (a chapter, "Help", holding the guidance for the current page, and on a
   desktop the key list).
6. **When the breadcrumb is too long** for the width: the middle levels shorten to an ellipsis
   button, in this order: parent first, then the child's text is cut with an ellipsis; the H is
   never dropped. The whole path is always in the Menu page's header and in the child's accessible name.

### 2.1 The one animated RGB treatment (3.3 of this plan, "the Pulse")

Back, Forward, the Menu border and the separators share ONE phase, so they breathe together
instead of beating against one another. Tokens (all in `theme.ron`, editable in Settings by
`theme_editor_coverage`): `nav_rgb_style` (the `anim` codes), `nav_rgb_speed`, `nav_rgb_saturation`,
`nav_rgb_static_color` (the fallback), so no literal colour lives in code.

**Fallbacks, in order of strength.** The system or the app's reduce-motion setting (`reduce_motion`,
and the OS's, where the platform tells us) or `animations_enabled = false` turn the cycle OFF: the
border is the static colour token, the separators are the muted text colour. No information is
carried by the colour alone (the Menu button has its icon and word; the current breadcrumb level is
the one that is not a button), so the static form loses nothing but decoration.

### 2.2 The per-frame budget of the animation

The cycle must not keep a phone redrawing at 60 or 120 frames a second. The approach:

- **Quantise the phase.** The colour is a function of `floor(time * steps_per_second)`, 8 steps a
  second at the default (a hue step of 1/48 of the wheel at 6 s per cycle is invisible as banding on
  a 2-point border). The frame asks egui for a repaint **after the next step** with
  `ctx.request_repaint_after(1/8 s)`, never `request_repaint()`. The idle phone then draws 8 frames
  a second while the bar is visible and nothing else changes, instead of 60.
- **Draw only what changes.** The animated pieces are a handful of strokes and glyph tints (about 12
  shapes); a frame that only advances the phase builds the same galleys (egui caches text layout), so
  its cost is the tessellation of those shapes, well under 0.1 ms. The budget stated in the design:
  at most 8 repaints per second from the bar, at most 0.2 ms each on the operator's phone; a test
  counts the repaint requests of an idle bar over a simulated 10 seconds (at most 80 plus the
  frames input caused) and fails over that.
- **Stops entirely** when the window is hidden, the screen is off, a full-screen page that covers the
  bar is open (the Menu page, the game's own view), on reduce-motion, and in the phone's battery-saver
  state where the platform reports it (Android `PowerManager.isPowerSaveMode`, read through the
  existing JNI bridge used by the visible-area code).
- **The website** does the same with a CSS custom-property hue animated by `@keyframes` on the
  compositor (a `filter` free, `background-position` free gradient on the border using a conic
  gradient clipped by `mask`), stepped with `animation-timing-function: steps(48)`, and
  `data-reduced-motion` on `<html>` (the person's choice, or the device's own while none is made) gives the
  static colour. No JavaScript timer runs.

## 3. Sizes, accessibility, words

- **Sizes.** At 412 x 915 the bar is one row of the theme's `touch_target` (48 points), the Menu
  button at least 96 points wide with its word; the secondary row of `navigation.md` is removed on a
  phone (its pages are in the Menu), which returns 40 points of height to the page. On the 65-inch
  TV at 2560 x 1440 four feet away the same bar scales with the app's text-size setting (the
  `Aa`/zoom setting, `docs/design/ui-system.md`, Tokens): the Menu and breadcrumb text use the body
  size, which the TV profile raises; the Menu page's text is the title size (about 1.4 x body),
  never below 20 points at the TV profile.
- **Screen-reader names.** The Menu button: "Menu, button, opens the list of every page". Each
  breadcrumb level: its page name, "Home" for the H, "current page" on the last. The bell: "Notifications, N unread".
  The separator is decorative and hidden from assistive technology (the breadcrumb is a list in
  order, the way a `nav aria-label="Breadcrumb"` with an `ol` is on the web; on native the same
  `WidgetInfo` labels).
- **Hints by key**, every control (the word-source rule): `nav.menu_hint`, `nav.breadcrumb_home_hint`,
  `nav.breadcrumb_parent_hint`, `nav.bell_hint`, and the preference radios'. Words by key with
  `scripts/i18n-add.js`.
- **Focus.** Tab order: Back, Forward, Menu, the breadcrumb levels, the bell. Opening the Menu moves
  focus to its first chapter heading; closing it returns focus to the Menu button (a11y walk test).

## 4. The Menu page: a table of contents

A full-screen page (a page of the app, `GuiPage::Menu`, with its own Back like any page; on the
website `/menu`), never a drawer or a popup: on a phone it takes the whole screen, as the operator
asked, for people with bad eyesight.

- **Content**: every page of `navigation.json`, grouped as **chapters** (the categories), each
  chapter a heading and its pages as large rows (a finger tall, the title size, the page's icon and
  name, one plain-language line under it from the page's hint key). **Scrollable, and nothing
  collapses**: no accordions, no hidden More (the operator: "noncollapsible"); the whole list is
  one scroll. A letter index is NOT added (a long list is short enough to scroll; revisit if the
  chapter count passes about 12).
- **Chapter order**: the order of the current primary row (so what people learned still holds),
  then **Settings**, **Help**, and last the chapter **How buttons show** (the display preference).
- **Help** holds the current page's guidance (what "?" opened) and, on a device with a keyboard,
  the key list; this is where the "?" went.
- **The last chapter, "How buttons show"** (the operator: "an extra chapter thing at the bottom with
  the 3 toggles listed with text ... radial buttons"): three radio buttons with words: "Icon and
  text", "Icon only", "Text only" (keys `nav.display_both`, `nav.display_icon`, `nav.display_text`),
  each with a one-line hint of what it changes ("Smaller buttons; every icon keeps its name for
  screen readers"). It sets `state.nav_display_mode` (the existing `NavDisplayMode`), which the
  breadcrumb, the Menu button and the pages' buttons follow: with Icon only the breadcrumb is the H
  and the pages' own icons (the page names stay in their accessible names), with Text only the words.
  The Menu button itself keeps its icon AND word in "Icon and text" and "Text only" (text), and
  shows the icon alone in "Icon only", with its accessible name unchanged.
- **Where the old header goes**: the current Aa button that cycles the mode leaves the primary row
  (the cycle is replaced by the three explicit choices); the secondary row's pages become the
  Menu's rows; the primary row's More disappears (nothing is hidden any more). On a desktop the
  two-row bar of `navigation.md` stays available as a setting ("Top bar: Menu and breadcrumb /
  the two rows"), default the Menu and breadcrumb on a phone and the two rows on a desktop until
  the operator says otherwise (question 2).

## 5. Rungs, in order

1. **The data and the words**: `navigation.json` gains each page's parent and icon (it has the
   category), `data/gui/breadcrumb_separators.json`, the tokens in `theme.ron`, the keys. A pure
   function `breadcrumb(page) -> Vec<Crumb>` with its tests (every page has a parent chain ending at
   Home; no page's chain loops).
2. **The Menu page** (native, then web): the chapters, big rows, the radio chapter, Help chapter,
   the display preference read by the existing bar.
3. **The top bar**: Back, Forward, Menu, breadcrumb, the bell moved to the right edge; the old
   two rows kept behind the setting; the phone shows the new bar.
4. **The RGB treatment** with the quantised phase, the repaint-count test, and the static fallbacks.
5. **The Notifications page and the popup** (section 6), native then web.
6. **Deep links into chat** (section 7).
7. **The sweep**: remove the Aa cycle button and the phone's secondary row; update `PAGES.md`,
   `FEATURES.md`; snapshots at 412 x 915 and 2560 x 1440.

Each rung is releasable on its own; rungs 2 and 3 are the phone's biggest win.

## 6. Notifications: a page and a popup

Builds on notifications.md rung 1 (the one decision, the list) and rung 2 part 1 (the in-app list,
the bell, entries that open their conversations). What changes: the list stops being only a panel
under the bell.

- **The popup**: tapping the bell opens a small popup (on a phone a sheet under the bar, never
  larger than about 60 percent of the height) with the most recent five entries (their kind icon,
  who and where, the age) and one row at the bottom, "See all notifications". Tapping an entry
  marks it seen and goes to its page (below).
- **The page**: a dedicated page, "Notifications" (`GuiPage::Notifications`, `/notifications`),
  both apps: every kept entry, newest first, grouped by day, filter chips (All, Messages,
  Mentions and replies, Calls, Everything else: the kinds as data, from
  `data/notifications/notifications.json`), "Mark all as seen", "Clear", and a link to Settings >
  Notifications. The Menu has it as a row under the first chapter.
- **Where an entry goes**: each kind names its destination as data (kind -> page and place):
  a DM opens that conversation; a room line, mention or reply opens the room at that message
  (section 7); a call goes to the call; a task to the task; a contact request to that person's card.
  The list entry keeps the destination the notification candidate carried (server, conversation,
  and, new, the message's address).
- **Privacy** (notifications.md section 6) is unchanged: a sealed DM's entry shows what the person's
  "what a notice shows" setting allows, and the list is kept on this device only.
- **Budget**: the page draws only the rows in view (a virtual list); the popup is five rows. The
  list is bounded (the kept count in notifications.md section 9).

## 7. Deep links into a chat message

The operator: "if it's a chat it loads the channel and sets the view to the reply so the user can
read the full thing and previous/future conversation."

- **How a message is addressed**: by the pair the app already uses to target a reaction, the
  sender's key and the message's timestamp in milliseconds, within a conversation. A link is the
  place `Chat { server, channel, message: Option<(sender_key, timestamp_ms)> }`. The existing
  `At::Chat` of `src/gui/history.rs` (Back and Forward) gains the optional message; the website's
  hash `#/chat/<server>/<channel>/<sender8>-<timestamp_ms>`. (The relay assigns no message id today,
  and adding one is a protocol change for later; the pair is unique enough per conversation because
  a sender cannot send two lines in the same millisecond.)
- **Opening**: switch to the server and the channel (the existing `open_place`), then scroll so the
  message is centred, and flash its row once with the accent (no motion if reduce-motion). The
  message list keeps its ordinary scroll afterwards, so reading before and after it is the
  ordinary conversation, not a cut-out.
- **Not in the loaded history** (the page holds a window of recent lines): the page asks the server
  for the history window around the timestamp (the relay's history request takes a `before` bound
  today; a `around` request is one small addition to the history route, rung 6), shows "Loading
  earlier messages" in place, then scrolls. If the server no longer holds it (aged out, deleted) or
  the person is not allowed to read that room any more, the channel opens at its newest line and a
  plain line says "That message is no longer there" (never a silent miss). A DM's message is found
  in the local encrypted store by its timestamp, no server involved.
- **On the phone** this is the conversation column of `chat/phone.rs`, so the rooms list is closed
  and the room shown, the way a tap on a room does since 2026-11-23.

## 8. The gates for each rung

`just verify`, `cargo check --features relay --no-default-features`, the web tests of the touched
files, snapshots at 412 x 915 and 2560 x 1440 (looked at), the a11y Tab walk test with the new bar,
the repaint-count test for the RGB, `theme_token_lint` and `theme_editor_coverage` for the new
tokens, the i18n and hint ratchets, `node scripts/check-doc-links.js` at 0.

## 9. Part A, built 2026-11-23 (the chat page on a phone)

Opening Chat shows a conversation (the last room this person had open on this server, else
`#global`); tapping a room, the one already selected included, opens it; the rooms list has a Close
button; the top bar's "?" is not drawn on a phone (the bell takes its place at the right edge) and
the redesign above moves help into the Menu. Why hidden rather than touch help: the panel it opens
is the desktop's key list, which has nothing a phone can use, and a second help surface would
duplicate the Help chapter planned here. The phone's own Back button closing the list is not wired
(Android delivers it to winit as a "go back" key; `src/engine/frame_keys.rs` is where it would be
handled; it needs a device to verify), so it is a question below.

## 10. Questions only the operator can answer

**Decided 2026-11-30 by the orchestrator**, on the operator's "we need to get that menu fixed"
(each the recommendation below; the operator may still change any of them, and each is one data
field or one setting to change): 1, the middle dot is the default separator and the right arrow and
right bullet are a choice (the list is data in `data/gui/navigation.json`); 2, a computer keeps the
two rows by default, the one-row bar is a choice there ("Top bar" in the Menu's last chapter and in
Settings > Appearance), and a phone shows the one-row bar by default; 3, the Menu is a page (Back
returns, it is in the history); 4, Android's own Back button closes the Menu and the chat's rooms
list (built at the key-handling level and tested there; **a phone must confirm it**, since winit's
mapping was read from its source and not seen on a device); 6, the last chat room is saved per
server, so a restart opens it. Question 5 is rung 6's and stays open.

1. **The separator**: middle dot, right arrow or right bullet as the default? Recommendation: the
   middle dot (narrowest, read as a pause), with the other two as a setting.
2. **The desktop**: should the desktop get the Menu button and breadcrumb too (one bar everywhere),
   or keep the two rows? Recommendation: keep the two rows on the desktop at first, ship the
   Menu and breadcrumb on the phone, and ask again after you have used it for a week; "native
   first, mirror" says one design, but the desktop's width is the reason the two rows work there.
3. **Is the Menu a page you go Back from, or does it cover the page you were on?** Recommendation:
   a page (Back returns to where you were, and it appears in history), since the operator wants it
   to take the whole screen.
4. **Should Android's own Back button close the rooms list and the Menu?** Recommendation: yes,
   when the build can be verified on the phone; it is the way phone people expect to leave a list.
5. **Message ids**: add a server-assigned message id to the protocol (a bigger change, stable
   links) or use the sender key plus millisecond time for now? Recommendation: the pair now;
   a real id when the protocol next changes (after v1.0, with its compatibility cost).
6. **The "last channel" across app restarts**: kept for this run today (and per server while the
   app is open); should it be saved in the settings so a restart returns to it? Recommendation:
   yes, a small per-server saved field (one string), as it is what he described ("load the last
   channel").

## 11. Built 2026-11-30 (rungs 1 to 3, native), and what the website needs to mirror it

**Built in the native app** (phone and computer; `src/gui/pages/menu/`):

- **Rung 1, the data and the words.** `data/gui/navigation.json` gained `breadcrumb` (`home`: the
  category whose page the H opens, `humanity`; `separators`: id, the character, its words' key and
  hint's key; `default_separator`: `middle_dot`) and `menu.chapters_after` (`help`, then
  `how_buttons_show`, each with a `kind` the code knows, `help` or `bar_choices`, and its words). The
  separators live in this file rather than the `breadcrumb_separators.json` section 2 named: the
  file is already built into the exe and read again on save, so a second loader was not needed.
  Relay Control and the Menu page are in `outside` with words of their own (the breadcrumb names
  them). A page's parent is the category it sits under, so no second table. `crumbs.rs` works the
  path out (`crumbs(menu, page, dev_section)`), tested over every page: it starts at Home, ends at
  the page, names no page twice, at most three levels.
- **Rung 2, the Menu page** (`GuiPage::Menu`, page id `menu`): section 4 as written. Rows are the
  whole width (of the page's one column, in the middle on the TV), at least a finger tall, the name at the
  theme's heading size (`font_size_heading`, 24.3 points, 1.47 times the body text: section 3's
  "about 1.4 x body"; the theme's `font_size_title` is 32.5, about twice, which section 3 did not
  mean). Items with no desktop picture show their words alone (icons.rs `named` gained the pictures
  it already had for 18 of the items' names). The Help chapter shows the "?" panel's guidance for
  the page under the Menu, the keys list on a computer only, and Report a problem. Focus: from the
  keyboard the first ROW takes the keyboard (egui headings are not focusable, so not the heading
  section 3 says), and it goes back to the Menu button on closing.
- **Rung 3, the one-row bar** (`bar.rs`): section 2 as written, the bell at slot 0 (no help button),
  `escape_menu::rows_height` one row while it shows, the two rows untouched behind the choice.
  Fitting: everything; else the parent becomes a "..." button that opens the Menu; else the "..."
  goes too (a step section 2 did not have: on the operator's 412 points the first snapshot read
  "H · ... · ...", the page's name cut to nothing); then the page's name is cut with an ellipsis;
  the H stays, as its icon alone wherever icons show. The Menu button is its natural width (about 89 points
  with its word), not section 3's "at least 96": on 412 points every point of the breadcrumb counts.
- **Android's Back button** (question 4) and **the last room per server** (question 6), as decided.

**The phone sweep** (`src/gui/phone_path_tests.rs`, docs/design/phone-tester-path.md): the Menu
page is a held scene (`page_menu`, no fault upright or sideways) and the bar itself adds no fault.
The 44 points the second row gave back put more of each page above the fold, so the sweep now sees
faults that were already there below it: run with the two rows (the same code, the rows chosen) every
page matched its budget, and with the bar (on main as merged 2026-11-30, after the Settings sections' own
fixes) 2 pages fell (Identity 3 to 2, Notes 3 to 2) and the rest that moved rose with their own faults
now in view: Calendar's 44 x 40 day cells 63 to 73, Calculator's function keys 9 to 16, Server
settings 5 to 9, Maps and Testing by one, Settings > Widgets 14 to 17, and eight Settings sections by
one each (most of them the long "This is a developer's build" line sideways), 237 to 266 in all. None
of the faults is the bar's or the Menu's. The budget was rewritten (`PHONE_PATH_RATCHET_WRITE=init`)
for this change of layout, recorded in the commit; the rises are those pages' own faults, now in view.

**Not built yet:** rung 4 (the animated, quantised RGB treatment: the Menu button's border is the
static accent, the separators the muted text colour; where to start: `bar.rs` `menu_button` and the
`Piece::Sep` arm, `escape_menu::arrow_button`, the four tokens of section 2.1 in `theme.ron` and
`theme.rs` with their Settings editor rows, `ctx.request_repaint_after` at the next step. One thing
to settle first: since 2026-11-20 a phone holds the menu's colour cycle still on purpose
(`escape_menu::menu_moves`: a phone draws only on change, and a cycle on every page was a battery
drain), while section 2.2 plans 8 frames a second on a phone; each of those is a whole egui frame,
not 12 shapes, so measure one on a cheap phone before choosing); the Aa button still cycles in the two rows
(rung 7 removes it); phones do not hide the desktop-only rows (page audit section 6: Characters,
Studio, Testing and the Dev parts still show, and say on their pages what a phone cannot do).

**Built on the website 2026-12-01** (items 1 to 5 below, with these choices):

- **The width is 768 px, not 640:** the width the website's menu already switched at, so the old
  row never shows where its tabs are hidden. The person's Top bar choice overrides it either way.
- **Data:** `scripts/gen-navigation.js` writes `NAV_TREE` (every category with a website address, its
  colour (its `nav_cat_*` token as theme.css's `--nav-cat-*`, the line under its Menu chapter; since
  2026-12-20), its page, then its items that have one; an item with no website page is left out, as the desktop draws
  only pages that exist), `NAV_OUTSIDE` (the Menu, Onboarding), `NAV_CRUMB`, `NAV_SEPARATORS`,
  `NAV_CHAPTERS` and `NAV_WORDS` (the bar's own words, needed before i18n.js loads) into
  `shell.js`, which exposes them and the path function as `window.hosNav`; the Menu page reads that,
  never a second copy. An entry's words are the website's (`today_row.web_label` and `web_icon`, the
  hint `<web_label>_hint` where en.json has it: Play is Download, with `nav.download_hint`), except
  where they are the path's own Home: the own-life category says Life, as on the phone app.
- **The bell is not in the website's bar.** docs/design/notifications.md put the website's bell in
  the chat page's own header because its notices come only from an open chat tab; a bell on every
  page could never fill. The "?" is hidden while the bar shows (help is the Menu's chapter).
- **Back and Forward** are the browser's history. Where the browser has the Navigation API
  (Chromium), an arrow with nothing to go to rests with `nav.back_none_hint`; Safari has no such
  API, so on an iPhone both stay live and the browser does nothing at the end.
- **The Menu page** remembers the page it was opened over in sessionStorage (`hos_menu_from`; the
  same-site referrer otherwise) for its "You are here", its Help and its Back (history back when it
  came from this site, else that page, else Home). A row chosen replaces the Menu in the history,
  as in the app. Help shows the topics' paragraphs as plain text (no markup from the file reaches
  the page); the keys list is not repeated there (the "?" panel on a computer has it).
- **The saved choices** (item 5) are in `humanity_settings` as `nav_display_mode` (`both`, `icon`,
  `text`; the Aa button writes it too, replacing its own `humanity_navmode`), `nav_separator`
  and `nav_top_bar` (`menu`, `rows`, absent for the screen's own).
- **Tests:** `scripts/tests/navigation-web.test.js` (the path over every page with an address, ported
  from `menu_tests.rs`; the bar's ARIA; the words rule), `just verify-phone-web` with `menu` held and
  `how_to` showing the bar with a parent, no fault upright or sideways.

**What the website needed** (written 2026-11-30 for the agent that built it; kept as the spec):

1. **The data shapes**, all in `data/gui/navigation.json`, which `scripts/gen-navigation.js` already
   reads: `breadcrumb.home` (a category id), `breadcrumb.default_separator` (an id),
   `breadcrumb.separators[]` = `{ id, text, label, hint }`; `menu.chapters_after[]` = `{ id, kind:
   "help" | "bar_choices", label, hint }`; the `outside` entries `menu` (`page: "menu"`, no `web` yet:
   give it `"web": "/menu"` when the page exists) and `relay_control` (now with `label` and `hint`).
   The generator should write the breadcrumb and the chapters into `shell.js` the way it writes
   `NAV_ROW`; a page's parent is the category whose `items` hold it.
2. **The path, the same function**: Home alone on Home; H and the page for a category's page; H,
   the category, the page for an item; H and the page for a page under Home's own category or
   outside the rows (`crumbs.rs` is the reference; port its test cases).
3. **The bar under 640 px** (and by the person's choice above it): `nav` with `aria-label` "Breadcrumb"
   holding an `ol`; Back, Forward, a `button` "Menu" (`aria-label` from `nav.menu_name`), the H link
   (`nav.breadcrumb_home`), the parent link, the current page with `aria-current="page"`, the
   separator in an `aria-hidden` span; the bell at the right edge; the "?" not drawn. The same
   fitting: the parent becomes a "..." button (`nav.breadcrumb_more`, hint `nav.breadcrumb_more_hint`)
   that opens `/menu`, then the current name ends in an ellipsis (`text-overflow: ellipsis`).
4. **`/menu`**, a full page (never a drawer): `menu.title`, a Back button (`nav.back`, hint
   `menu.back_hint`), `menu.you_are_here` with `{{path}}`, a chapter per category (its heading, its
   page, its items, each row a `--touch-target` tall link with the page's name and hint), then Help
   (`menu.help`, `menu.help_hint`, the page's topics from `data/help/topics.json`, `menu.help_none`,
   `help.report_problem`) and How buttons show (`menu.how_buttons_show`, `menu.how_buttons_show_hint`;
   radio groups `nav.display_mode` with `nav.display_both|icon|text` and their `_hint`s,
   `nav.breadcrumb_separator` with each separator's `label`/`hint` shown through
   `nav.separator_choice` (`{{name}} ({{text}})`), and `nav.top_bar` with `nav.top_bar_menu|rows` and
   their `_hint`s).
5. **The saved choices**: the website keeps them in its settings store under the same names as the
   app's config (`nav_display_mode`, `nav_separator`, `nav_top_bar`); the last room is the chat's own
   (`web/chat/`), kept per server, rooms only.

## 12. The big screen, the Life page and Stuff (operator, 2026-12-11; open)

The menu's order changed the same day (Life, Stuff, Chat, Humanity, Apps, Library, Play, Dev,
then a new Cheats, then Settings: `docs/design/navigation.md`, section 16.1). Asked what the Life
button's page should be (two pages were both headed "Your home"), he answered:

> Hmmm, this is the hardest part to design. Let's think about the pages we have, why we have them and what we could be missing or be redesigned to better fit together.

Asked whether Inventory (the game's) and Stuff (real possessions) needed clearer hints:

> Yeah, I feel like they should be merged into stuff. Then within the stuff pages is things with their quantities, attributions, dimensions, etc. Since I'm on a large TV I'm trying to think of what these pages will look like on my monitor. I can comfortably fit 4 columns of information. Typically I just do left and right half since those are quick snaps but, with well structured information, like through HumanityOS, we could cram a ton onto a single screen. I feel like if we're to think about it like cards, then the left card would be the character, 2nd card be the home i'm in with its stuff, third and fourth cards would be other stuff. I have a lot of space for a huge menu that'd display all of the links like the table of contents. I'll attack a screenshot so you can see how my monitor looks. From there you can see that I could probably see all of my personal stats, my home's stats, my community's stats, and chat all on 1 screen. We need to figure out how to redesign the whole menu. I also want to have a single page we can go to for the title page that shows all the pages big well structured organized buttons.

His screenshot showed his monitor (the 65-inch TV at 2560 x 1440) with the desktop snapped into
halves, the Claude app in the right half.

What it asks for, and where each part stands:

1. **Pages that fill a big screen with cards side by side**, four across on his screen: you, the
   home you are in with its stuff, then your community and chat, each card a summary that opens
   its full page. The same cards stack into one column on a phone. Open: which cards, and whether
   this is the Life button's own page (rung 7 of `docs/design/navigation.md`).
2. **A menu for a big screen that shows every page at once, like the table of contents.** The
   title screen (`src/gui/pages/title.rs`, 2026-12-10) and the Menu page (section 4) already list
   every page from `data/gui/navigation.json` in up to four columns. Open: whether the big-screen
   menu becomes that table of contents, and whether its entries grow into big buttons.
3. **Inventory merged into Stuff.** Open, because it meets `docs/design/two-realities.md`: the
   game is reached through Play and real life through the app's pages, and a Real/Sim switch was
   tried and removed (operator, 2026-07-16: "do NOT bring it back"); the double menu existed so real
   money and game money could not be confused. Put to him: one Stuff design (quantities, attributes,
   dimensions, where each thing is kept) drawn by one widget, used in both places, the real list
   under Stuff and the character's under Play.
4. **"Home plans"** for the homestead planner (`src/gui/pages/homes.rs`), so only the game's page
   is called "Your home": proposed, waiting on the Life page's design.

## 13. Three corners: real life, the game and the system (operator, 2026-12-11; rung 1 built 2026-12-14)

Asked what people need from one app that has become their everything, he first wrote:

> Okay, so, thinking of this from the perspective of 2 rows 4 columns. If life + stuff + chat + humanity is the top column and is related to real-life stuff, then the bottom row could be game related. Like character, inventory, quests, something. Hmmm, I'm not really sure where I was going with that. There's the real-life stuff and then the game stuff. However when people use the app they're either using it for one or the other. With chat working between either. However people are most likely to be using the app in game mode. Going on interdimensional adventures instead of checking on their home's water levels every 5 minutes. They might check once a day. We're really having to think of what life is going to be like afterwards. Let's say all other websites/apps go away. We have a globally adopted single everything in one app. What information is relevant to users? People living 10, 50, 100 years from now after all the chaos of today is made orderly.

The answer given: when life is orderly, real life needs a glance a day and an alert when something
needs you (the Background mode of the engagement modes, applied to the whole app), and the hours go
to people, learning, making and adventure. Then, looking at the title screen on his TV:

> I feel like we're getting close. What if there are 3 sections. Top left is the reality tab/bubble. Top right is the settings/dev/cheats/etc.
> Then bottom left in an expandable window is the fantasy bubble/tab/thing. Then chat is the center footer button. Then we have a center right expandable tab if we want. When life it expanded to full page use the fantasy bubble gets moved to the bottom right. That way the button is always there but, it's as out of the way as possible. The settings/dev/cheats/etc. stays top right. Fits the red/green/blue aesthetic as well. The top bar is always reality bar unless the settings is expanded. Then the go back button at the top right is still the reality button/icon. Thoughts?

On the next day, answering the note that the chat footer is off in the world:

> We can move chat to the bottom right as well. That way the notification button is right next to it. That way we can save the bottom middle for like the hotkeys for gameplay and other GUI game stuff we want to add.

> Well, it doesn't disappear. There's just a different chat in the 3D world that shows up at the bottom left. This would just upgrade everything to better work together and flow. As we could have the zones grow to fill the area with their color instead of just instant switching like we presently have.

### 13.1 The layout

| Place | What | Colour (proposed) | Folded | Opened |
|---|---|---|---|---|
| Top left | Real life | green (Life is green already) | a small bubble: "all fine", or what needs you | the top bar across the screen, the page under it |
| Top right | The system: Settings, Dev, Cheats, Server settings | red (the knobs that can break things) | a gear button | the top bar turns red; the top-right button shows the real-life icon, the way back |
| Bottom left | The game | blue (space, the universe) | one button in the bottom-right group, nearest the middle, while real life or the system fills the screen | a panel from the bottom left in the world: character, inventory, quests |
| Bottom edge, centre | The game's own controls: the hotkeys (the hotbar, there since v0.880) and game controls to come | none | shown only in the world | |
| Bottom right | Chat, with the notices bell beside it at the corner | none: they serve both | chat as one line; the bell with its count | chat unfolded; the notices list |
| Right edge, centre | Free; his "if we want" | | | |

The rule underneath: the realm you are in is opened, the one you are not in is one button, and no
button ever disappears. The two things that serve both realms (chat and notices) share the bottom
right; the bottom middle belongs to the game's controls. Today's ten categories already split
cleanly: real life is Life, Stuff, Humanity, Apps and Library; the game is Play (with Enter World);
the system is Dev, Cheats and Settings; Chat becomes the one chat at the bottom right.

**One chat, not two.** Today there are two: outside the world the chat footer
(`docs/design/app-bottom-strip.md`, section 4, desktop), which is Off in the world, and in the world
the HUD's own chat feed at the bottom left (`src/gui/pages/hud.rs`, since v0.771: read-only lines of
the active channel; typing opens `chat::draw_ingame_chat`). Both already follow the same channel
(`chat_active_channel`). The plan makes them one widget in one place, the bottom right, in the world
and out of it.

### 13.2 What to settle before building

1. **Which colour is which.** Red, green and blue already mean how private something is: the
   launcher (red offline, green open, blue closed) and the Files page (red private, green what you
   share, blue what everyone shares). Corners always carry an icon and a word, so colour is never
   the only sign (the tint-section rule), but one colour would mean two things.
2. **The game button changes corner.** A button that moves loses people who find things by place.
   Proposed: it slides along the bottom edge when it moves, so the eye follows it, and keeps its
   icon and colour.
3. **A phone.** Top corners are the hardest reach for a thumb, and on a phone real life is most of
   the use. Open: whether the phone keeps the same corners or puts real life's bar at the bottom.
4. **The website** has no game: its blue corner says the game is in the desktop app, as Cheats is
   dimmed there.
5. **Escape** in the world opens the system corner, as games do; the keys stay data
   (`data/keybinds.toml`, `data/keymaps.ron`). In a shared world, opening Settings never pauses the game.
6. **What happens to today's pieces:** Back, Forward, the Menu button and the breadcrumb (section 2)
   become real life's bar; the bell moves to the bottom right beside chat; the title screen shows
   the three realms as three coloured blocks with chat.
7. **The bottom right holds three while real life is open:** the game's button, chat and the bell.
   Five drafts, drawn for him on 2026-12-12 ("Draft the different ideas so we can see what they'd look
   like."), each in the world and with real life open: (1) in a row, the bell at the corner, the
   game's button moving from the bottom left to beside chat; (2) the game takes the bottom middle,
   the hotkeys in the world and its button outside it; (3) the game folds where it is, at the bottom
   left, so nothing moves but it sits on the page's left column; (4) one dock that never changes,
   the game, chat and the bell side by side in both views, with words beside the icons where there
   is room (the words rule); (5) the game as a tab on the free right edge. Recommended: (4), because
   nothing ever moves; then (2). Waiting on his choice.

### 13.3 Zones grow to fill, instead of switching at once

Opening a realm grows its coloured area out of its corner until it fills the space it opens into
(the whole screen for real life and the system, the panel's size for the game), its page fading in
as it lands; closing shrinks it back into its button. Today a page appears at once.

- **Time:** about a quarter of a second, eased, from a theme token (data, editable in Settings like
  every token), never a number in code.
- **Cost:** the app redraws at full rate only while a zone moves, then falls back to the idle rule
  of section 2.2. The world keeps drawing until the zone covers it, then the existing rule takes
  over: a frame a page covers only clears the screen (`src/engine/frame_world_passes.rs`).
- **Reduce motion,** or animations off: the switch is instant, as now.

### 13.4 The game's corners today, and what moves

The HUD gives each corner a job (`src/gui/pages/hud.rs`, the comment on the bottom-left stack):

| Corner | In the HUD today | With the three corners |
|---|---|---|
| Top left | the vitals stack: health, needs, the quest, the shared world | real life's bubble. The vitals are the character's, so proposed: they move down to the game's corner, the bottom left, where many games keep health |
| Top right | frame rate, clock, weather, power, altitude, the update notice | the system's gear; the readouts stay under it for now |
| Top centre | compass, the movement line, the notice banner | unchanged |
| Bottom centre | the hotbar | unchanged: this is his "hotkeys for gameplay" place |
| Bottom left | the chat feed, with the room card standing on it | the game's panel and the room card ("where am I"); the chat feed moves to the bottom right |
| Bottom right | the OpenStreetMap credit and the dev creature editor | chat and the bell. The map credit is a licence obligation and must stay visible with the map: it moves just above the chat |

### 13.5 Four coloured corners (operator, 2026-12-12)

He drew three pictures (1280 x 720): a white screen with a right-angled triangle in each corner (red
top left, green top right, blue bottom left and bottom right); a red bar across the top with a
green block at its right end and blue filling everything under it; and the whole screen red with
the green triangle top right and the blue one bottom right. With them:

> I was thinking something along the lines of this. The white area is what changes. The spots at the corners would stay consistent for what they're for. Instead of squares we could have the buttons at right angles at the corners icon in the very corner, text below the icon angled 45 degrees. Then I added the The red bar could shrink if green was selected and fill with a green bar. Blue will never go over red/green bar at top. Then the picture with the full red is if the life section is expanded. Maybe the bottom right blue triangle area should be cyan for chat and stuff. Since it's between green and blue. Then the bottom left triangle stays on bot red and blue background. Does that make sense? Sound intuitive?

What it settles:

| Corner | Colour | What |
|---|---|---|
| Top left | red | real life (Life, Stuff, Humanity, Apps, Library) |
| Top right | green | the system (Settings, Dev, Cheats, Server settings) |
| Bottom left | blue | the game; the triangle stays here on a red or a blue background, so it never moves (13.2, item 7: draft 3) |
| Bottom right | cyan | chat and notices (cyan is already Chat's colour on the menu, `nav_cat_chat`) |

- The buttons are right-angled triangles in the corners, the icon in the very corner. He proposed
  the label under the icon at 45 degrees.
- The middle (the white area) is what changes. The top bar is red, real life's, and blue never
  covers it. Choosing the system shrinks the red bar and fills it green.
- Real life opened fills the screen red.

Points raised with him (open):

1. **Labels at 45 degrees** are slower to read, blur at small sizes and leave little room for
   longer words in other languages. The alternative offered: the icon in the corner and a short
   level label just inside it.
2. **Red and green** look alike to people with red-green colour blindness, so the bar's change from
   red to green must also change its words, and the corner must show the way back. The four colours
   are theme tokens, so a colour-blind preset can swap them.
3. **Large areas take a faint tint,** the full colour only on the triangles and edges: a screen of
   bright red reads as an alarm and tires the eyes.
4. **Phones** have rounded corners and, on his OnePlus 9 Pro, the camera hole at the top left: the
   triangles sit inside the screen's safe area.
5. **In a window,** Windows' close button sits just above the green corner.
6. **The menu's own colours follow:** Life is green on the menu today and Settings grey.

### 13.6 Colours, a black background, effects, and phones (operator, 2026-12-12)

Answering 13.5's points, in three replies:

> What color schemes are best for 4 colors?

> I'd probably want my background fill to be black by default. I think that's why the starry skybox we have works as a background. It can be made exceptionally dim and still be understandable. Maybe like a vignette around the section avoiding the corners. I'm also open to 'settings' or whatever we rename it to, being gray. Then it would inherit the color of the sub system (ie, light red, light blue, light green) or whatever. We could even have cool effects for like border lines to be like lightning or fire or lava or a cotton rope or whatever visual effect we want. Then for ultra wide screens we may want to allow adjusting where the buttons are. We can run the text along the bottom/top instead of shot vertical sections. We could do customizable button shapes/animations/etc. for corners. What other ways are we not considering?

> I think for phones we should stick to a standard table of contents like menu. The simplicity will prevent the mobile experience from becoming overwhelming.

**Four colours that colour-blind people can tell apart.** Checked 2026-12-12 against the sources:

- Paul Tol's "bright" scheme (https://sronpersonalpages.nl/~pault/, the page moved there on
  31 March 2025; its scheme sections dated 16 August 2026) is "colour-blind safe, print-friendly but
  not good in grey", and holds his four hues: red `#EE6677`, green `#228833`, blue `#4477AA`,
  cyan `#66CCEE`, with grey `#BBBBBB` (and yellow `#CCBB44`, purple `#AA3377`). The same page
  has "vibrant" (`#EE7733`, `#0077BB`, `#33BBEE`, `#EE3377`, `#CC3311`, `#009988`, `#BBBBBB`,
  "equally colour-blind safe") and "high-contrast" (`#004488`, `#DDAA33`, `#BB5566`).
- Okabe and Ito, "Color Universal Design" (https://jfly.uni-koeln.de/color/, 2002, modified 2008):
  vermilion in place of red "since it is recognizable also to protanopes", bluish green, sky blue
  and blue; and "Avoid using red characters on dark background." On his black background the red
  corner's words are white, never red.
- The rule under both: the colours differ in lightness as well as hue, so they stay apart when hue
  is not seen.

Proposed default theme: Tol's bright, with the system corner grey (`#BBBBBB`): red real life, grey
system, blue game, cyan chat. A grey system corner also removes the red-and-green pair from the top
bar. Every colour stays a theme token, so a person can choose any other scheme.

**What he asked for, and where it lands:**

- A black background by default, dim enough that the starry backdrop still reads; the active realm's
  colour as a vignette around the page, kept out of the corners.
- The system corner grey, taking a light tint of the part it configures (read as: real life's
  settings light red, the game's light blue, chat's light cyan).
- Border effects as theme data (lightning, fire, lava, a cotton rope, more), off with reduce
  motion, drawn locally and within the bar's frame budget (section 2.2); today's `anim` codes
  (OFF, SOLID, RGB_CYCLE, PULSE) are where new styles join.
- On ultrawide screens, the corner buttons movable, and labels running along the top and bottom edge.
- Corner shapes, sizes and animations customisable: data a person can edit in Notepad.
- **Phones keep the table-of-contents Menu page** (section 4, built in rung 2); the corners are for
  big screens. Proposed: the phone's Menu groups its pages under the same four realms with the same
  colours, so both teach one map.

**Ways not yet considered, offered to him:**

1. A gamepad's four shoulder buttons as the four corners (left bumper top left, right bumper top
   right, left trigger bottom left, right trigger bottom right), and a key for each corner, both data.
2. Peek: resting the pointer on a corner shows a short summary without leaving the game (the
   desktop menu already previews a row on hover).
3. Each corner carries its own count: real-life alerts, the system's updates, the game's quest news,
   unread chat. Notices come sorted by realm before anything is opened.
4. Drag a corner toward the middle to split the screen: real life beside the game, the way he snaps
   windows into halves.
5. In the world the corners fade when idle and return when the mouse moves or a key is pressed.
6. A mirror layout for left-handed people, and any corner swappable.
7. For screen readers the corners are four named landmarks in a fixed order, and opening one says
   its name; each realm can have a short sound of its own.

### 13.7 The four names, and what each holds (operator, 2026-12-12)

He asked first whether "Settings" was the right name for the top-right corner ("While it does
contain settings it also contains other stuff. What would you rename the tree to?"), then:

> What if top left becomes core, top right becomes system? What would you change bottom left and bottom right to? Bottom right, society? Bottom left...? Aside from game?

Offered **Life · System · Play · Society** (your life, the machinery, the game, other people):
"Life" over "Core" because it says what is inside, and "core" also means a processor core; "Play"
because it is already the game's entry and verb, where "World" and "Universe" blur with the real
world; "Society" because Chat and most of today's Humanity category are you and other people. His
answer: "Agreed." Then: "I feel more like saying life is a bowl and all of the things it contains.
The four containers and their comprehensive contents." And: "Can you make sure the lists are
alphabetical. Non-alphabetical lists throw people off." (now principle 7 of
[ui-system.md](ui-system.md)).

Every page that exists on 2026-12-12, sorted into the four, groups and items A to Z ("planned" marks
what is not built yet). Checked against the code 2026-12-19: Ship status is no page now (Your
place holds Your home alone, `data/gui/navigation.json` `realms`):

| Life (red) | System (grey) | Play (green since 13.11; blue here) | Society (blue since 13.11; cyan here) |
|---|---|---|---|
| **Belongings:** Budget (planned), Files, Market, Wallet | **Cheats:** Fly, Spawn, Stock up, Travel | **Doing:** Crafting, Inventory, Quests | **Groups:** Directory, Organisations, People |
| **Learning:** How-to, Library | **Dev:** AI, Bugs, Claude, Journal, Ops, Performance, Planet tuner, Testing, Widget playground | **In the world:** Compass, Hotbar, Vitals, World chat | **HumanityOS itself:** Devlog, Donate, Mission, Roadmap |
| **Place:** Food and garden (planned), Home plans, Maps | **Server:** Server settings | **Start:** Characters, Servers, Worlds | **Rules:** Votes, Laws, Rules |
| **Tools:** Calculator, Music, Websites | **Settings:** Account and recovery phrase, AI downloads, Controls, Credits and licences, Data and synced folders, Graphics, Notifications, Play mode, Privacy, Sound and calls, Theme and widgets, Updates | **Your place:** Your home (Ship status folded into it, 2026-12-18) | **Share:** Studio, Watch |
| **You:** Body and health (planned), Calendar, Notes, Profile, Tasks | | | **Talk:** Chat, Notices |

What it changes in today's ten-entry menu: Apps folds into Life (its Notes, Calendar, Calculator,
Music and Websites), Stuff and the Library join Life, Chat and Humanity merge into Society, and Dev,
Cheats and Settings become System. The Settings page keeps its name inside System. Not yet built:
the menu still has its ten categories, and the rename of the top-right "Settings" category to
"System" is waiting on the corner layout.

Status: rung 1 of 13.8 built on 2026-12-14 (13.10); the rest is plan. A mock-up of the three
states (in the world, real life opened, the system opened) was drawn in the conversation on
2026-12-11, and redrawn on 2026-12-12 with chat at the bottom right and the zones growing.

### 13.8 The rung plan (2026-12-14)

Written from 13.1 to 13.7 before anything was built, the data shapes first (CLAUDE.md: plan the
whole feature, then build it in rungs).

**The data.** `data/gui/navigation.json`, the file the top menu already comes from (read once and
again when saved, a copy built into the exe, read by the website's generator), gains `realms`:

```json
"realms": {
  "label_style": "level",
  "list": [
    { "id": "life", "label": "realm.life", "hint": "realm.life_hint", "icon": "home",
      "colour": "realm_life", "corner": "top_left",
      "groups": [
        { "id": "belongings", "label": "realm.group_belongings", "items": ["files", "market", "stuff", "wallet"] }
      ] }
  ]
}
```

- A group's `items` are the ids of the file's own entries (the categories, their items and
  `outside`), so a page's words, hint, icon, desktop page and website address stay in one place and
  a realm only says where the page sits. Every category and every item is in exactly one group,
  none lost and none twice (the check that holds every page to one place grows to cover it); an
  `outside` entry may be in one.
- One exception while the ten categories still draw the two rows: an item may be
  `{ "id", "label", "hint" }` where the entry's words name its category rather than its page. Only
  the own-life category needs it: its button says Life, and its page, the homestead planner, is
  "Home plans" in 13.7 (section 12, item 4). It goes when the two rows go (rung 2).
- What 13.7 lists that is no entry yet joins when it becomes one: the planned pages (Budget, Body
  and health, Food and garden, Notices) and the parts of pages (Settings' sections, Cheats' four,
  the world's Compass, Hotbar, Vitals and World chat), once an entry can open them with `section`,
  as the Dev page's parts are opened today.
- Order: the realms in the operator's order (Life, System, Play, Society); groups and their pages A
  to Z in the language shown, sorted where they are drawn (ui-system.md principle 7), so the file's
  own order only helps a person reading it in Notepad.
- `label_style`: `level` (the icon in the corner, the word beside it) or `diagonal` (his
  45-degree words on a larger triangle). Question 1 below; one word in Notepad, read again on save.

**The colours and sizes**, theme tokens in `data/gui/theme.ron` with accessors in `theme.rs` and
rows in Settings > Appearance ("The four corners"): `realm_life` `#BB5566`, `realm_system`
`#767676`, `realm_play` `#228833`, `realm_society` `#4477AA` (the operator's red, grey, green and
blue of 2026-12-14, question 3 and 13.11, in shades that hold white words, 13.12), each with a brighter and a deeper shade beside it since 13.26
(`realm_life_bright`, `realm_life_deep` and so on), `realm_corner_size` (the diagonal style's triangle), and
`realm_area_alpha` and `realm_area_depth` (the page's tint, question 2, built early in 13.12). Rung
3 adds `realm_grow_ms` (13.3). A corner's icon and slanted word are white (`realm_ink`, since
13.15 a token of its own; it was `text_strong`, which a light theme makes black), and black on the bright shades (13.26); the WIP
badge, bright as it is, takes the dark ink, the one that reads on it.

**The choice.** The Top bar choice (the Menu's last chapter and Settings > Appearance) gains a
third, "Four corners", on a computer: `nav_top_bar: "Corners"` in config.json. A phone is never
offered it (13.6), and a saved one draws the one-row bar there.

**The rungs:**

1. **The map and the corners on a computer's pages, as a choice** (built 2026-12-14, 13.10): the
   data, tokens and words above; the four corners at the window's corners on every page but the
   world and the title screen; the one-row bar between Life and System, the line under it in the
   colour of the realm the page on screen belongs to (since 13.11, each corner's section with a
   slanted end instead); a bar along the bottom with Play at its left end and the bell and Society
   at its right; a corner opens its realm's table of contents, the
   Menu page holding that realm alone; the Menu page groups every page by realm while the corners
   are chosen.
2. **The answers, and the corners the computer's own:** questions 1 to 3 applied; Four corners the
   default on a computer; the two rows and the Aa cycle removed (section 5's sweep, for computers);
   the breadcrumb named by realm ("Life · Wallet"). (The plan to move the warning strip's words into
   the bottom bar's middle is replaced by 13.11's WIP badge, built: the strip is gone with the
   corners, and the bottom bar's middle stays free for the game's hotkeys.)
3. **The area's colour and the growing zones:** the black background, the realm's colour as a
   vignette (built early, 13.12: `realm_area_alpha` and `realm_area_depth`; its other designs are
   planned there), System taking a light tint of the part it configures, zones growing out of their
   corner (13.3).
4. **The world:** the corners in the world with 13.4's moves (the vitals to the bottom left, the
   chat feed to the bottom right beside the bell, the map credit just above chat), Escape opening
   System, the game's panel from the bottom left.
5. **One chat** at the bottom right, in the world and out of it (13.1, "One chat, not two").
6. **The title screen** as the four realms' blocks (built 2026-12-19, 13.20), and the big screen's
   four cards (section 12, open).
7. **Phones:** the Menu page grouped by the four realms in their colours (question 5).
8. **The website** (below; built 2026-12-17, 13.15).
9. **Making it yours:** corner shapes and border effects, corners movable on an ultrawide screen,
   words along the edges, a key and a gamepad button for each corner, a count on each corner, peek,
   a left-handed mirror (13.6's lists), each one data.

**The per-frame budget.** Rung 1 adds four corners (each one filled triangle, one icon of at most
eight strokes, one word whose layout egui keeps between frames) and one bottom panel, on frames the
app draws anyway. It reads no file per frame, animates nothing and never asks for a repaint, so an
idle app stays idle (section 2.2's rule). Budget: under 0.1 ms a frame, measured headless by a
test. Rung 3's growth redraws at full rate only while a zone moves (about a quarter of a second);
the vignette, built in 13.12 and taken to the window's edges in 13.13, is one mesh a frame (about 400
points and 500 triangles along the edges on the TV); rung 9's border effects and
13.12's other vignette designs state their own budget before they are built. The lit word's colour
cycle (13.12) asks for no frame: a computer draws every frame anyway (engine/redraw.rs), and the
corners never show on a phone, the one device that draws only on change.

**The website mirror** (rung 8, built 2026-12-17 as 13.15 says, where it differs from this plan:
Play's corner opens Play's realm like the others, and the door band opens /download):
`scripts/gen-navigation.js` writes the realms into `shell.js`
(`NAV_REALMS`: each realm's words, corner, colour token and groups, an entry left out where it has
no website address); `scripts/gen-theme-css.js` gives the four colours as CSS custom properties
(`--realm-life` and the rest); the shell draws the corners as four fixed elements at 768 pixels
wide and more when chosen (`nav_top_bar: "corners"` in `humanity_settings`), the Play corner saying
"In the desktop app" and opening /download (13.2, item 4); a realm's view is `/menu#life`; the same
sort with `Intl.Collator` in the page's language; no motion under `prefers-reduced-motion`. The
website's phones keep the Menu page.

### 13.9 Questions for the operator (2026-12-14)

1. **The corner words: level, or at 45 degrees?** Recommendation: level, the icon in the very
   corner and the word just beside it, inside the bar. Slanted words are slower to read, blur at
   small sizes, leave little room for longer words in other languages, and need a triangle big
   enough to cover a corner of the page. Both are built: `"label_style": "diagonal"` in
   `data/gui/navigation.json` shows the slanted ones (the file is read again when saved), and
   `realm_corner_size` in Settings > Appearance sets their triangle. `tests/snapshots/corners.png`
   and `corners_slanted.png` show the two side by side.
2. **ANSWERED 2026-12-14 (13.12): "We can also add a vignette to the interior window area of the
   color of the page".** Built the same day: a faint colour bleed from the page's edges in the
   realm's colour, the full colour only on the corners and their sections' edges, its strength and
   depth as sliders in Settings > Appearance (0 turns it off). The asked question was a faint tint
   or the full colour; the recommendation was the tint, because a screen of bright colour reads as
   an alarm and tires the eyes, and the black background keeps the starry backdrop readable.
3. **ANSWERED 2026-12-14 (13.11): "The play button should be green and the chat should be blue.
   Settings is gray."** Built the same day from Tol's bright scheme: red Life `#EE6677`, grey System
   `#BBBBBB`, green Play `#228833`, blue Society `#4477AA`; then, for white words (13.12), Life
   `#BB5566` (Tol's high-contrast red) and System `#767676`. The asked question was whether Paul
   Tol's bright colours with a grey System corner should be the default (rung 1 had shipped blue
   Play and cyan Society). Red and green now share no bar: red is at the top left and green at the
   bottom left, they differ in lightness, and each corner carries its icon and word. Each is a
   colour in Settings > Appearance.
4. **When do the corners become the computer's own, the two rows removed?** Recommendation: as
   soon as 1 to 3 are answered (rung 2).
5. **Should the phone's Menu page group its pages under the four realms, in their colours?**
   Recommendation: yes, so a phone and a computer teach one map (13.6).

### 13.10 Built: rung 1 (2026-12-14)

Checked against the code 2026-12-14: `src/gui/pages/menu/corners.rs`, `src/gui/navigation.rs`,
`src/gui/pages/menu/{mod,bar,prefs}.rs`, `src/gui/pages/escape_menu.rs`, `src/gui/notice_panel.rs` (removed),
`src/gui/bottom_strip.rs`, `data/gui/navigation.json`, `data/gui/theme.ron`.

Rung 1 of 13.8, built with the recommended answers to 13.9 so that each answer, when the operator
gives it, is one word in a data file or one colour in Settings:

- **The map is data.** `data/gui/navigation.json` holds `realms` as 13.8 drew it: `label_style`
  (`level`), then the four realms with their words, icons, colour tokens, corners and groups of the
  file's own entry ids (13.7's table: Life's Belongings, Learning, Place, Tools and You; System's
  Cheats, Dev, Server and Settings; Play's Doing, Start and Your place; Society's Groups, HumanityOS
  itself, Rules, Share and Talk). navigation.rs refuses the whole file, saying what is wrong, when a
  category or item is in no group or in two, two realms share a corner, a colour has no token, or an
  id is no entry; the file is read again when saved, and a refused save keeps the menu it had. The
  order in the file does not matter: groups and pages are sorted A to Z in the words shown.
- **The colours are tokens**: `realm_life`, `realm_system`, `realm_play`, `realm_society` (red,
  grey, green and blue since 13.11, in shades that hold white words since 13.12; rung 1 shipped blue
  Play and cyan Society) and
  `realm_corner_size` (the slanted corners' triangle), in
  `data/gui/theme.ron`, editable in Settings > Appearance ("The four corners").
- **A third choice of the top bar, "Four corners"**, a computer's only (a phone that has it saved
  shows its Menu bar). The one-row bar runs between the top two corners; a new bar along the bottom
  holds the bottom two, its middle free for the game's hotkeys later; the notices bell moves into it
  just inside Society's corner (since 13.12, on its own band at Society's slanted end), its list
  opening upward. Windows anchored to the bottom of the
  screen stand on the bottom bar (`bottom_strip::height` counts it).
- **A corner** is a triangle in its realm's colour with the realm's icon in the very corner and its
  word beside the slope (`level`), or the word at 45 degrees on a larger triangle that reaches over
  the page (`diagonal`, the operator's drawing; its click area is the triangle itself, in steps).
  Each is a keyboard stop with its hint, named "selected" for screen readers when lit.
- **A corner opens its realm's table of contents**: the Menu page holding that realm alone (no new
  page), a step From the page under it, so Back returns there; a corner pressed on a table of
  contents switches the realm in place. The Menu button lists every realm's groups the same way
  while the corners are chosen. The breadcrumb names the realm on its table of contents.
- **The realm you are in** has its corner in full colour, its word strong and underlined (since
  13.12 in the menu's colour cycle), and its section's edge in full colour and at the active width
  (13.11; rung 1 drew a line in its colour under the whole top bar); the other three are dimmed
  toward the bar's colour. Since 13.13 every section's edge is full and at the active width, and since
  13.26 no corner is dimmed: each has its three shades.

Not built yet, as 13.8 plans: the corners as the computer's default with the two rows and Aa removed
(rung 2), the area colours and growing zones (3), the world (4), one chat (5), the title screen (6),
the phone's Menu by realm (7), the website (8), customisation (9).

Cost: `corners_tests.rs` draws the corners headless at 2560 x 1440 and times them: fastest 0.29 to
0.41 ms a frame over three runs, median about 0.46, in an unoptimized test build beside other
compiles (egui itself is several times slower there). The release build was not measured, so
13.8's budget of 0.1 ms is not yet shown; the test guards against a blow-up (how: 13.16, item
10). An idle frame with the corners asks for no repaint, so an idle app stays idle.

Tests: `src/gui/pages/menu/corners_tests.rs`, eleven tests, each seen red once (what each saw is at
the test). Snapshots: `tests/snapshots/corners.png` (Notes under the level corners),
`corners_slanted.png` (the same with the words at 45 degrees) and `corners_realm.png` (Play's
table of contents), 2560 x 1440.

### 13.11 The corners' sections and the WIP badge (operator, 2026-12-14; built the same day)

The operator, on seeing rung 1, word for word:

> The play button should be green and the chat should be blue. Settings is gray. Looking good so
> far. What if we add a corner widget border. Like the top right now has a horizontal like that
> goes all the way across. What if we got rid of the full line and instead added slanted end caps
> to the life/play/etc. sections. Then we can move the WIP notice to the settings button. Have the
> text just be WIP and the background/border yellow. Have it like an extended yellow sliver on the
> left side of the system button. That way we can get rid of the big yellow bar but, still have the
> WIP logo always present. Hovering/clicking on it could bring up a popup with the exact warning
> and a button leading to the library page with full information about the meaning of being WIP.
> So like the life bottom border would go to the end of the dynamic size but, end after "Notes" and
> curve up in a 45 degree angle. The WIP notice would be that little 45 slant on system extended
> yellow with the letters WIP. That should make screenshots a lot more pleasant.

Checked against the code 2026-12-14: `src/gui/pages/menu/corners.rs` (`section`, `sliver`,
`paint_sections`, `top_right_start`), `src/gui/pages/menu/wip_badge.rs`,
`src/gui/pages/menu/bar.rs`, `src/gui/bottom_strip.rs` (`draw_at`), `data/gui/theme.ron`,
`src/gui/theme.rs`, `data/i18n/en.json` (`wip.badge`, `wip.badge_heading`).

What was built:

- **The colours** (question 3, answered): Play green `#228833` and Society blue `#4477AA`, both
  from Tol's bright scheme, as Life's red `#EE6677` and System's grey `#BBBBBB` were. Words on the
  full green and blue took the light ink (4.6 and 4.7 to 1); on red and grey, the dark. (13.12 made
  every corner's words white and darkened the red and grey to hold them.)
- **No line across the bars.** Both bars are the page's own colour (`bg_primary`). Each corner
  holds its part of a bar, its section: filled `bg_card`, edged in its realm's colour along the
  bar's inner side, and ended by a turn back to the window's edge at 45 degrees, so its side along
  the window is the bar's height longer than its inner side (`corners::section`). Life's section
  holds Back, Forward, the Menu button and the breadcrumb, and ends just after the breadcrumb's last
  word (5 points after it), so it grows and shrinks with the path. Society's held the bell (since
  13.12 the bell stands on a band of its own outside Society's slanted end). System's and Play's end
  at their corner's word. The lit realm's edge is its full colour at the theme's
  `nav_active_border_width`; the other three are dimmed like their corners, at `border_width`, so
  the edge's width says which realm you are in without colour too. (13.13 gave every edge the full
  colour and the active width, at the operator's word.)
- **The WIP badge** (`wip_badge.rs`): a yellow band (the theme's `warning`) along the outside of
  System's slanted end, its far side parallel to the slant (`corners::sliver`), with the letters WIP
  (`wip.badge`) in whichever ink stands out more on it (the dark: white on yellow is 1.7 to 1). Resting the pointer on it, or reaching it
  with Tab, shows the warning's exact sentence as its hint (`wip.badge_hint`, the sentence without
  its glossary mark, which a hover tip cannot be rested on, and that a press opens the rest).
  Pressing it opens, under it: "WIP: work
  in progress" (`wip.badge_heading`), the sentence with the glossary's card on "warranty", the
  version, and What this means. That button opens the Library's page on the warning
  (`unfinished-software`), as the strip's link does. Escape, a click outside, or the badge again
  closes it. It shows on every version before 1.0, as the strip does.
- **The strip gives way to it** on every page the corners draw on (`bottom_strip::draw_at`). The
  title screen keeps the whole strip, so the full sentence is still the first thing on screen every
  time the app opens. A phone and the other top bars keep the strip on every page. A mute does not
  hide the badge: a mute exists to give back the strip's room, and the badge takes none of the
  page's.

Why the warning may shrink here (a judgement call, for the record). The legal finding
(`docs/reference/findings/2026-10-30-wip-warning-and-liability.md`) weighs how conspicuous a
warning is. With the corners, the sentence shows in full on the title screen at every start, in the
badge's hint, and one press away, and the yellow badge stays on every page. The operator chose this
for cleaner screenshots; the two rows and phones keep the strip as it was.

The website mirrors it with the corners (rung 8): the sections as polygons (CSS `clip-path`) and
the badge in place of the strip while the corners are chosen.

Tests: five more in `corners_tests.rs`, each seen red once: the operator's colours, the sections'
45-degree ends, the bars holding sections and not a line across, the badge and its warning, and the
strip giving way. The three snapshots above were drawn again, and a fourth added:
`tests/snapshots/corners_wip.png`, Notes with the badge's warning open.

### 13.12 White words, the bell's band, the page's tint and the lit word's colours (operator, 2026-12-14; built the same day)

The operator, on reading 13.11's colours, word for word:

> Let's do white text on all text by default so they're all consistent looking. We can also add a
> vignette to the interior window area of the color of the page, IE: Life, system, etc. The active
> page text and/or icon could also do the animated RGB effect. We could do different vignette
> designs too. Like a simple color bleed coming from the edge ring. But we could have cooler effects
> like lightning, fire with and without smoke (using our particle system? Whatever our heart
> desires really and minds can imagine.

And on "Society's section holds the bell":

> Oh, the bell could be in a slanted sliver like the WIP badge. I'm not sure what color. Lighter
> cyan color that pairs with colorblindness?

Checked against the code 2026-12-14: `src/gui/pages/menu/corners.rs` (`ink`, `lit_word`,
`bell_band`, `band_rect`, `band_shape`, `bell_rect`, `vignette`, `vignette_mesh`),
`src/gui/notice_panel.rs` (removed), `src/gui/widgets/notice_bell.rs` (renamed) (`notice_bell_on`),
`src/gui/pages/menu/wip_badge.rs`, `src/gui/pages/escape_menu.rs` (`menu_time`, `channeling_color`),
`src/gui/pages/settings.rs` (the four corners' rows), `data/gui/theme.ron`, `src/gui/theme.rs`.

What was built:

- **White words and icons on every corner** (`corners::ink`, the theme's `text_strong`). White on
  rung 1's light red read at 3.1 to 1 and on its grey at 1.9, below the 4.5 to 1 words need, so the
  two were darkened: Life `#BB5566`, Tol's high-contrast red (4.6 to 1 under white), and System
  `#767676`, a mid grey (4.5). Green and blue already held white (4.6 and 4.7). The four stay red,
  grey, green and blue as the operator chose; each is a colour in Settings > Appearance, whose note
  now says white words sit on them. **The two bands keep dark ink**: white on the WIP badge's yellow
  is 1.7 to 1 and on the bell's light cyan 1.8, which nobody can read, so their letters and the
  bell take whichever of the light or dark ink stands out more (the dark, 11 to 1).
- **The lit realm's word cycles through the menu's colours**: the channeling colour the two rows'
  active button takes (`escape_menu::channeling_color`, the RGB cycle by default), lifted toward
  white whenever a hue is too dark to read on the section at 4.5 to 1 (`corners::readable`). The
  theme's "active border animation" (Off, Solid, RGB cycle, Pulse) and its animations switch decide
  it, as they do for the rows, so one switch stills both; Solid or animations off leave it white. In
  the slanted style the lit slope's edge takes the colour. The icon stays white on its triangle: a
  cycling colour on a coloured fill would pass through hues that cannot be read there.
- **The bell on a band of its own** (`corners::bell_band`): a band along the outside of Society's
  slanted end, its far side parallel to the slant, the same shape as the WIP badge's
  (`corners::sliver`), in a new token `realm_bell`, `#66CCEE`. That is Paul Tol's bright cyan, the
  colour his scheme pairs with the blue Society now has: his schemes are built to stay apart for
  the common kinds of colour blindness, and cyan and blue also differ strongly in lightness. The
  bell stands in the band's middle (`corners::bell_rect`), with no button face of its own: the band
  is its face, edged white while the pointer is on it or its list is open
  (`notice_bell::notice_bell_on`). Its hint now opens by the bell, at the bottom of the window,
  instead of under the top menu's rows. Society's section now ends at its corner's word, as Play's
  and System's do. The band's colour is a row in Settings > Appearance. (Since 13.17 the bell is
  the chat button on the same band, `corners::chat_band` and `chat_rect`, `chat_button::chat_button_on`,
  and the token `realm_chat`, "Chat button band"; since 13.26 the band is in Society's own colour.)
- **The page's tint** (`corners::vignette`; since 13.13 it reaches the window's edges and runs
  round the corners' shapes): a colour bleed from the edge ring, the operator's first
  design, in the colour of the realm you are in. The page between the two bars takes the realm's
  colour at `realm_area_alpha` (0.18) along its four edges, fading to nothing `realm_area_depth`
  (0.12) of its shorter side in. It is one mesh of eight points on the page's paint-only layer
  (`gui/layers.rs`): over the page, under its windows and popups, taking no clicks. It shows only
  while a realm is lit, so the Menu page listing every realm has none. Strength and depth are
  sliders in Settings > Appearance; strength 0 turns it off.

Cost: the tint is one mesh of eight points, the bell's band one polygon, the lit word's colour one
lookup a frame. None of it reads a file or asks for a frame. Graphics memory: none.

**The other vignette designs: planned, not built** ("one working before many": the bleed is the
one working first). Each design is data, so a new one is a file entry and not code:
`data/gui/vignettes.ron`, read again when saved, holding for each design its words (en.json keys),
what draws it, its strength and depth, and its stated cost. A chooser in Settings > Appearance and
on the Menu's last chapter appears once a second design exists. The designs the operator named:

| Design | How it is drawn | Budget a frame (computer) | Network |
|---|---|---|---|
| Colour bleed (built) | one egui mesh along the window's edges, cut round the corners (13.13) | under 0.05 ms | none |
| Lightning | short-lived branching bolts along the edge ring, a few dozen line segments for a tenth of a second at random intervals, a brief brightening of the bleed | 0.05 ms | none |
| Fire, no smoke | flame tongues rising from the bottom edge and up the sides, drawn by the game's GPU particles (`src/renderer/particles.rs` and `particle_pool.rs`, emitters defined in `data/particles.ron`) into a texture egui lays over the page | 0.3 ms GPU, a few MB of video memory | none |
| Fire with smoke | the same, with a smoke emitter rising and spreading under the top bar | 0.5 ms GPU | none |

The rules each design follows before it is built: it says on screen what it costs on this
computer (CLAUDE.md, graphics settings); a computer that cannot run the particle ones is told so
and offered the bleed; every moving design stops when animations are off, and the bleed is the
simplified mode of all of them (the dual-modes rule); all of it is cosmetic and local, never sent
over the network; the fire ones use the same flame and smoke look as the world's fire props
(`docs/design/fire-props-and-combustion.md`), never a separate flat imitation (realistic-first).

The website mirrors the colours and the bell's band with the corners (rung 8): the band as a CSS
`clip-path` polygon, the tint as four `linear-gradient` edges on the page's container, the lit
word's cycle as the CSS animation the rows' active button already has, and none of it under
`prefers-reduced-motion`.

Tests: two more in `corners_tests.rs`, and three changed, each seen red once: white ink on every
corner and dark ink on both bands in the shipped theme and the defaults (changed), the bell's band
cyan (in the colours test), the bell on its band at Society's slanted end (changed), Society's
section ending at its word (changed), the page's tint, and the lit word's colour cycle staying
readable. The four snapshots were drawn again.

### 13.13 The tint to the window's edges, every corner's border, the WIP letters turned (operator, 2026-12-15; built the same day)

The operator, on the snapshots drawn again for 13.12, word for word:

> Do you see how the vignette seems to hard stop along horizontal lines at the top and bottom of the
> page instead of going to the edge of the screen? Like that vignette should be into those black bar
> spots so the window looks fuller. The vignette should adjust to fit the corner widget shape/size.
> The corner widgets should all have active borders where the vignette runs along. In a couple shots
> the play button has no border just showing the text. We're getting close! Can we also rotate the
> wip text 45 degrees so it looks in line with its spot?

Checked against the code 2026-12-15: `src/gui/pages/menu/corners.rs` (`vignette`, `frame_shapes`,
`vignette_mesh`, `distance`, `polygon_distance`, `outside`, `clip`, `sections`, `edge`,
`paint_sections`, `draw`), `src/gui/pages/menu/bar.rs` (`draw` hands on where Life's section
ends), `src/gui/pages/escape_menu.rs` (`draw_nav_bar`), `src/gui/pages/menu/wip_badge.rs`
(`letters`, `width`, `slant`, `paint`).

What was built:

- **The tint reaches the window's edges and runs round the corners.** 13.12's tint covered only the
  page between the two bars, so it stopped in a straight line under the top bar and over the bottom
  one. It now starts from the window's four edges, in the bars between the sections too, and from
  the edges of everything the corners stand on (`corners::frame_shapes`): each corner's section,
  the WIP and bell bands, and each corner's triangle. Whichever of those is nearest sets a point's
  strength: `realm_area_alpha` at the edge, fading to nothing `realm_area_depth` of the window's
  shorter side in. So under Life's section the tint starts at the section's border, between the
  sections it starts at the window's top, and its inner edge follows the corners' shapes. It never
  lies on a section, a band or a triangle. It is drawn as a grid of cells along the window's edges,
  each half the depth across, and the cells that touch a corner's shape are cut round it exactly
  (`corners::outside`). It stays on the same layer (over the page and the bars, under the page's
  windows and popups, taking no clicks). In the slanted style it keeps off the large triangles
  over the page's corners too.
- **Every corner's border in its full colour, at the active width, lit or not.** 13.11 dimmed the
  unlit sections' edges toward the bar's colour, at the thin border width, which all but vanished
  on the black bar (Play's green most of all: "the play button has no border just showing the
  text"). The realm you are in is still plain without it: its triangle in full colour (the others'
  stay dimmed), its word underlined in the cycling colour, the tint, and "selected" for screen
  readers.
- **The WIP letters along the slant**: turned 45 degrees, reading down to the right along System's
  slanted end, in the middle of the band. The band is now just wide enough across for them (the
  letters' height and 4 points each side, which along the bar is that times the square root of two:
  about 38 points where it was 58), so the breadcrumb has a little more room. A longer word in
  another language is set smaller to fit the slant, which is only the bar's height tall.

Cost: one mesh of about 400 points and 500 triangles at the shipped depth on the TV (2560 by 1440),
its grid cells along the edges, a few dozen of them cut round the corners, one distance a grid point (a shape whose box is further than the nearest edge
is skipped; only the rows and columns near an edge are visited). Measured headless in the test
build, which is unoptimised and so many times slower than the app: the tint's mesh 0.31 ms on its
fastest of 200 frames (405 points, 508 triangles over Notes on the TV), the whole corners with it
0.88 ms (the test holds them under 0.75 and 1.5); the release build was not measured. Graphics
memory: none, and nothing asks for a frame.

The website (rung 8) draws the tint on the whole window, under the sections and bands, which are
opaque elements over it there, so no cutting is needed; the WIP letters turn with a CSS
`rotate(45deg)`.

Tests in `corners_tests.rs`, each seen red once: the tint reaching the window's edges and running
round every section and band (rewritten from 13.12's), the tint cut round a slanted corner's
triangle (new), every section's edge full and at the active width (changed), and the WIP letters
along the slant (added to the badge's test). The four snapshots were drawn again.

### 13.14 The clock on Life's end, the door into the world on Play's (operator, 2026-12-15; built the same day)

Asked what Life's and Play's slanted ends could hold beside System's WIP badge and Society's bell,
the operator answered, word for word:

> Let's do the clock on life. Form YYYY:MM:DD:HH:MM:SS
>
> Then for play I like the idea of the door for immediate entry on the sliver. Then play can bring
> up the pages/widgets for characters, worlds, and what not. That way there's an easy place to see
> and modify my character and to see my world. With the ability to edit the world's config. Even a
> save editor. We know people are going to want certain cheats/dev tools. We need to use them
> anyways for testing. So, let's just make sure we incorporate them natively. Like how we know
> people are going to add aimbot we're adding it natively in the form of a modifiable upgrade for
> characters. Akin how the video game Phantom Crash has an aimbot that can be upgraded and has
> different shapes.

The two bands are built here; Play's pages (characters, worlds and their settings, the save editor,
the cheats and the aim upgrade) are planned in [play-pages.md](play-pages.md).

Checked against the code 2026-12-15: `src/gui/pages/menu/clock.rs` (`words`, `width`, `band`,
`draw`, `paint`), `src/gui/pages/menu/door.rs` (`band`, `draw`, `paint`),
`src/gui/pages/menu/corners.rs` (`icon_band_width`, `bell_band`, `frame_shapes`,
`paint_sections`, `bottom_bar`), `src/gui/pages/menu/bar.rs` (`draw`: the breadcrumb's room and
the clock), `src/gui/pages/calendar.rs` (`show_today`), `src/gui/widgets/icons.rs` (`paint_door`),
`src/gui/theme.rs` and `src/gui/pages/settings.rs` (their two colours, gone since 13.26: each stands on
its corner's own).

What was built:

- **The clock**, on a light pink band (`realm_clock`, Tol's light pink #FFAABB, a lighter partner
  of Life's red) along the slanted end of Life's section, just after the breadcrumb, so it moves
  with the path's end. The words are the operator's form, `2026:12:15:14:03:09`: year, month, day,
  hour, minute and second with colons between them, each two figures but the year's four, on a
  24-hour clock. They come from the language file (`realm.clock_format`, its numbers by name), so
  another language may order them its own way, and they are in the time zone the app shows every
  time in (Settings > Appearance > Time zone: this computer's or UTC). They stand level: nineteen
  figures do not fit along a slant only the bar's height long, as the WIP letters do. The figure font
  (every figure as wide as the next) keeps the band's width still as the seconds turn; the band is
  as wide as the words and their height again (which a level line in a 45-degree band loses to the
  slant at its two ends), with 4 points each side: about 230 points on the TV. The breadcrumb's room
  is that much shorter. Pressing it opens the Calendar on today; resting on it, or reaching it with
  Tab, says so, and a screen reader reads the time.
- **The door into the world**, on a light pear band (`realm_door`, Tol's light pear #BBCC33, a
  lighter partner of Play's green) along the slanted end of Play's section, as wide as the bell's
  (`corners::icon_band_width`). The door (`icons::paint_door`: a doorway, its door swung open, an
  arrow going in) is drawn dark on it. One press goes straight into the world as the character
  played last and where (pages/avatar.rs `enter_world`, the way in Play's own Enter the world button
  takes); with nothing played yet the character picker opens first, as it does there. Play's corner
  keeps its job: it opens Play's pages.
- Both colours have their rows in Settings > Appearance under The four corners (the clock's under
  Life and System, the door's under Play and Society, beside the bell's), and the tint runs round
  both bands as it does round the other two.

Cost: two more bands, nineteen figures laid out again when the second changes (egui keeps a layout
while its words stay the same), a small painted door, two click areas. The clock asks for one frame
at the start of each second, so an app left alone on a page draws once a second while the corners
show (before 13.14 an idle page asked for none). The clock's width is measured on one fixed time
(every time is as wide in the figure font), so only its drawing reads the clock and the time zone.
Measured headless in the test build with nothing else compiling: the whole corners 1.08 ms on their
fastest of 200 frames (13.13's were about 0.9; beside other compiles 1.6, over the test's guard of
1.5), the tint's mesh 0.40 ms (426 points, 513 triangles); the release build was not measured.
Graphics memory: none.

The website (rung 8) mirrors both: the clock a `<time>` element on the same band, updated once a
second, the door a link that opens the download page there (a browser has no world to enter).

Tests in `corners_tests.rs`, each seen red once: the clock's form, band, place and press (new),
the door's band, ink and press, with Play's corner still opening Play's pages (new), the two bands'
colours and their ink (added to 13.11's and 12's), the tint running round both (changed: the left
slants hold bands now), and one frame a second when idle (changed from none). The four snapshots
were drawn again with the clock held to 2026-12-15 14:03:09 UTC.

### 13.15 The corners at 100%: an audit, its fixes, and the website (2026-12-17)

The operator, 2026-12-17: "Let's spin up a subagent to focus on the four corner menu. I really want
to get that working 100%." So every control in the two bars was SEEN, not inferred: its rect read
back at six window sizes (2560 x 1440, the TV, down to 640 x 480), a Tab walk from nothing held, the
pointer rested on each, and the GPU snapshots drawn at the TV, 1280 x 720, 800 x 600 and 150%, over
each realm, in a light theme, with the pointer on a corner and on the clock, and with the notices
open. What that found, and what changed:

1. **The keyboard reached the corners last.** Tab went Back, Menu, the path, the clock, the WIP
   badge, the door, and only then Life, System, Play and Society, then the bell: egui gives the
   keyboard in the order widgets are made, and the corners were made after both bars. Now Life is
   made first (`corners::draw_first`, before the bar) and the rest in reading order (`corners::draw`:
   System, the bottom bar with the door, Society), so Tab reads Life, Back, Menu, the path, the
   clock, the WIP badge, System, Play, the door, Society, the bell, then the page.
2. **A narrow window squeezed the path, then broke.** At 800 wide the clock left the page's own name
   12 points ("H · /"); at 640 it ran over the WIP badge and System's corner. The clock now gives way
   first: it shows only when the whole path fits beside it (`bar.rs` `path_width`), so it never
   costs the path a word, and it is drawn only where it fits before System's section
   (`clock::fits`). It shows on the TV, a full HD screen and 1280 wide. Below about 560 points the
   corners themselves no longer fit (no window minimum exists): an open question, below.
3. **The bell took presses on its own square alone**, 26 points of a band 64 wide and 48 tall, while
   the clock, the door and the WIP badge take theirs across their band. Now the band's middle takes
   the press (`notice_bell::notice_bell_on`, its `hit`), laid out from where its Area stands: first
   built at a rect of the screen's, the Area grew to 204 x 400 points as egui kept it on the screen,
   and Society's corner stopped taking the pointer at all.
4. **The corners' white was the theme's `text_strong`**, which a light theme makes black (2.6 to 1 on
   Society's blue). The corners' icons and slanted words now have their own token, `realm_ink`,
   white by default and a row in Settings > Appearance (The four corners); a light theme leaves it
   white, as 13.12 asks.
5. **`wip.badge_hint` sat outside the `wip` group** of en.json as a flat dotted key, which the
   website's word lookup could not find; it moved into the group.
6. **The website had no corners** (rung 8). Built, below.

Checked against the code 2026-12-17: `src/gui/pages/menu/corners.rs` (`draw_first`, `draw`,
`draw_corners`, `ink`, `frame_shapes`), `src/gui/pages/menu/bar.rs` (`draw`, `level_widths`,
`path_width`), `src/gui/pages/menu/clock.rs` (`fits`), `src/gui/pages/escape_menu.rs`
(`draw_nav_bar`), `src/gui/widgets/notice_bell.rs` (renamed) (`notice_bell_on`), `src/gui/notice_panel.rs` (removed)
(`draw`), `src/gui/theme.rs` (`realm_ink`), `src/gui/pages/settings.rs` (its row);
`web/shared/shell.js` (`navTopBar`, `navBarFill`, `navCornersTop`, `navCornersApply`,
`navClockBand`, `navWipBand`, the corners' CSS), `web/pages/menu-app.js` (`listPages`),
`scripts/gen-navigation.js` (`webRealms`), `scripts/gen-theme-css.js` (the realm properties).

**The website's corners (rung 8).** The website mirrors the desktop app's, from the same file:

- `scripts/gen-navigation.js` writes `NAV_REALMS` (each realm's words, corner, colour token and
  groups) and `NAV_REALM_STYLE` into `shell.js`'s generated block, with the bands' words in its
  word list; `scripts/gen-theme-css.js` gives the eight realm colours (`--realm-life` to
  `--realm-ink`), the tint's strength and depth, the corner size, the bar's height and the active
  border's width as CSS properties, the same in the light theme.
- The choice: Four corners joins Top bar on the Menu page, on a screen wider than 768 pixels (the
  phone width the website already uses), its choices A to Z; `nav_top_bar: "corners"` in
  `humanity_settings`. A phone with it saved draws the one-row Menu bar, as the desktop app's does.
- Life's section holds Back, Forward, the Menu button and the path, its slanted end just after the
  path's last word, then the clock band; System's section has the WIP badge on its end; a bar along
  the bottom holds Play with the door band and Society. The sections are clipped polygons in the
  realm's colour, the triangles in the corner ink, the unlit corners dimmed, the lit one's word
  cycling through the menu's colours with an underline (held still under reduced motion), and the page
  takes the lit realm's colour at the window's edges (four gradients, the same strength and depth).
- A corner opens `/menu#life` (and the rest): the Menu page holding that realm alone, its groups and
  pages A to Z in the language shown (`Intl.Collator`); `/menu` lists all four. The path's last word
  is the realm there, as in the app.
- The clock is a `<time>` on its band, ticking each second, in this computer's time or UTC as
  Settings' Time zone says; it opens the Calendar. The WIP badge opens the same popup as the app's
  (the sentence, the version, What this means), Escape or a click outside closing it.
- Download stands where the app has its door, its word on it (13.33; until 2026-12-28 a door that opened
  the same page). Play's pages that exist only in the app list there too and link to
  the download page, dimmed and saying In the desktop app, as the Menu page
  already did.
- No bell on the website's Society corner: the website's bell stays in the chat page's header, the
  only place its notices come from (notifications.md, "Where the bell sits").
- The site's own footer (GitHub, Mirror, Privacy, Content policy, Take the tour) stands on the bottom
  bar. Folded, it goes wholly below the window; unfolded, it rests on the bar. Its fold tab stands in
  the middle of the bar, folded and open (until 2026-12-23 it stood on the bar's top edge, over the
  words at the page's end). In the rows the opaque warning strip covers a folded footer, but the corners'
  bar is see-through between Play and Society, and there the folded footer's links showed, cut by
  the window's edge (seen live in a browser 2026-12-18, fixed the same day; `shell.js`, the
  `:root[data-topbar="corners"] .site-footer.collapsed` rules; corners-web.test.js, the folded
  footer test, red before). Checked against the code 2026-12-18.

Tests: `corners_tests.rs` `tab_reads_the_bars_left_to_right`, `nothing_in_the_bars_overlaps_at_any_width`
and `every_control_in_the_bars_answers_the_pointer` (new, each seen red on the code before its fix),
the bell's band press and the ink in light and dark themes (added to 13.12's); the website's
`scripts/tests/corners-web.test.js` (new: the choice and a phone, the realms from the file, the
corners' links, names and hints, the lit realm, the clock's words and the door's link; all five red
on the shell as it stood before). Snapshots added: `corners_small`, `corners_narrow`,
`corners_large`, `corners_light`, `corners_system`, `corners_play`, `corners_society`,
`corners_hover`, `corners_hover_clock`, `corners_bell` (now `corners_chat_box`, 13.17); a hover snapshot takes one more warm-up pass
(`ui_snapshots.rs` `render_page_png_pointer`), since a corner's Area is laid out unseen on its first.

Cost: no new per-frame work but one path measured twice (a handful of text widths egui has laid
out already); the website's corners are a dozen elements and CSS, the clock one text change a
second.

**Open, for the operator** (asked 2026-12-17 with the snapshots):

1. The unlit corners' words are grey (`text_secondary`) and the lit one's cycles; 13.12's "white
   text on all text by default" may mean white for all four.
2. The corner icons sit in the very tip, 18 points in a 48-point triangle: bigger, or as they are?
3. Rung 2 now: Four corners the computer's default, the two rows and the Aa cycle removed, the path
   named by realm.
4. A window narrower than about 560 points: the one-row Menu bar there, as on a phone?
5. Which of rungs 3 to 9 and Play's pages (play-pages.md) count as the corners at 100%.

### 13.16 His first look: the hover, the bell, the clock, and two proposals (2026-12-17)

The operator's problem first, in his words: "The problem I was experiencing is I don't see the four
corner menu on my desktop." His config held `"nav_top_bar": null`, which a computer reads as the two
rows (`prefs::top_bar`): the corners show only once Top bar > Four corners is chosen, in Settings >
Appearance or on the Menu page. Whether they become what a computer starts with is 13.15's open
question 3, his call. He switched them on and wrote, with screenshots:

> "First issue is we need to somehow improve the chat box at the bottom. Do you see how it spans the
> entire bottom? We shouldn't have it that way. The society button is technically the chat. What if
> we some how merge that chat area into the society button? I don't like how I have to click open in
> chat or show more. Also, it shows 1 unread but the notification icon isn't lit up. We're getting
> closer."

> "Also, the way the buttons highlight as I mouse over them is almost imperceptible. We need to make
> it more drastic so people with poor vision see it clearly."

> "Now that I think about it we need to update this corner too some how. The forward and back
> buttons, the menu button, the H icon. IT's all... weird. Kind of redundant with the menu button.
> Clicking the life button opens up the life menu. The other two menu texts are... extra? Clicking on
> life brings up the full menu. So we don't need the menu button that also brings up the same menu.
> When I click the menu button it doesn't have the red tint like when I click on life. How do you
> think we could best improve this?"

Built the same day:

7. **Whatever is under the pointer is plain to see, in the whole app.** Hover was `bg_tertiary`, a
   background his theme makes #010101, over buttons whose own face is #040404: under the pointer a
   button got DARKER. And the universal button set its own fill and stroke, which egui keeps whatever
   the pointer does, so its hover was a one-point growth. Now the hover has tokens of its own:
   `hover_fill` (a see-through white, 8%) laid over the control's own colour (`Theme::hover_over`),
   and an outline `hover_outline_width` (2 points) wide in `hover_outline` (white) round it
   (`Theme::hover_stroke`), each a row in Settings > Appearance. egui's own widgets take the fill
   and the outline's colour from `apply_to_egui`, at their resting stroke's width: egui takes a
   state's stroke width out of a button's margin, so with the hovered stroke at 2 points every
   button that sets its own stroke came out 2 points narrower and shorter under the pointer and
   sprang back while pressed (measured; the screen video's start-volume test caught it as a press
   landing 2 points off). The full-width outline is painted after layout, so it takes no room: the
   universal button and the short buttons side by side (`compact_button`, which until then did not
   change at all under the pointer) pick their fill from the response egui already holds for the id
   they are about to take and draw the outline from their own response; every hand-drawn hover that
   used `bg_tertiary` takes them (the bars' Back, Forward, Aa, More and Menu buttons, the path's
   levels, the Menu page's Back, the Library's tiles and rows, a chat attachment's box, the media
   buttons); a corner under the pointer gets the outline round its triangle and its word's cell, a
   band (the clock, the WIP badge, the door, the bell) round its band. On a coloured ground the
   outline takes a colour that stands out from it (`Theme::hover_stroke_on`: the hover outline where
   it reaches 3 to 1 there, else black or white): white was under 2 to 1 on the clock's light pink,
   seen in its snapshot, so the light bands are outlined in black, inside the band's edge (centred on
   it, half the line fell on the dark bar and the rest read as a hairline). The website: `--bg-hover` and
   `--bg-card-hover` are the hover fill (its alpha converted: the app mixes a see-through colour in
   linear light, a browser in sRGB, so the website takes 31% to look like the app's 8%; and the
   midnight and oled presets no longer set faint greys of their own), `--hover-outline` and
   `--hover-outline-width` new, and
   theme.css's hover rule outlines every button, select, tab, option and the bar's corners and path
   (inside the control's edge, before the focus ring, which wins); the light theme lays a
   see-through black and outlines in near-black. In the shipped theme a card under the pointer is
   2.7 to 1 from itself at rest (it was 0.97), the words on it 6.3 to 1, and the outline 21 to 1;
   on the defaults' lighter card the words still read at 4.6 to 1. The fill was first 22%: mixed in
   linear light that made the face #848484 and the words on it 3.1 to 1, too faint for the poor
   vision this is for (seen in the snapshots, measured at #818181); 12% still left the defaults'
   words at 4.0 to 1.
8. **The bell and the unread count agree.** They count different things on purpose: the bell counts
   notices, what calls for you (a message to you, a mention, a reply, a room set to every line), and
   the strip counted conversations with anything unread, and a room is at mentions unless set
   otherwise, so #local's ordinary line was unread without being a notice. Now, with no notice
   waiting and a conversation unread, the bell carries an accent dot where its count would stand,
   says so to a screen reader, and its panel says how many conversations are unread, with Open Chat
   (notifications.md, "Where the bell sits"). The website's bell does the same for the rooms its chat
   marks unread.
9. **The clock said 03:32 the next day at 7:32 in the evening.** Not a bug in 13.14: his Time zone
   setting is UTC (`"timestamp_zone": "utc"`), and the clock follows it, as the times beside messages
   do. But nothing on the clock said so, and a press opened the Calendar on this computer's date, a
   day before the one the clock read. Now in UTC the clock says so after the time (`realm.clock_utc`,
   both apps), and a press opens the Calendar on the day the clock shows (`calendar::show_day`).
10. **The cost guard failed under load** (1.571 ms in v0.1591.0's release run, 1.648 the day before;
   both passed alone). The bound is 4 ms now: a blow-up is several times the frame, while other
   sessions' compiles make a test build up to half again slower (alone, 1.08 ms). (Since 2026-12-22
   no bound in milliseconds: the corners are judged against forty plain buttons drawn on the same
   machine, about 3.4 times them today, failing at 7; the tint's mesh about 0.9 times, failing at
   2.5. BUG-680.)

**Proposed, not built: two mocks on his own screenshot**, sent 2026-12-17 for his answer:

- **The chat folded into Society.** With the corners, the strip across the bottom goes: the chat
  takes a band in Society's colour along the outside of the bell's band (the same slant), the room's
  name, its newest line and the unread count on it. One press opens a panel risen from the band: the
  room, the others to switch to, the last messages with a New line, a box to answer in, and the whole
  Chat page one link away. No Open in Chat, no Show more. Society's corner still opens Society's
  pages. A phone keeps its own bar and footer.
- **The top-left without the Menu button and the path.** With the corners, the corners are the menu:
  Life, Back and Forward (bigger, clearer faces), then the clock. The path duplicated what the lit
  corner, the tint and the Menu page's "You are here" already say, and its H a second home beside
  Life's house. The Menu page's other chapters move: its Help and its display choices (how buttons
  show, the separator, Top bar) into System's contents, System being how the app works. The other
  two bars and a phone keep their Menu button. Every page then takes its realm's tint however it was
  reached, which ends the Menu button's untinted Menu page.

Checked against the code 2026-12-17: `src/gui/theme.rs` (`hover_fill`, `hover_outline`,
`hover_outline_width`, `hover_over`, `hover_stroke`, `apply_to_egui`), `src/gui/widgets/button.rs`
(`show`), `src/gui/pages/menu/corners.rs` (`paint`, `band_shape`), `src/gui/pages/menu/bar.rs`
(`paint_button`, the Menu button), `src/gui/pages/escape_menu.rs`, `src/gui/widgets/notice_bell.rs` (renamed)
(`paint_dot`, `label_with`), `src/gui/notice_panel.rs` (removed) (`draw_panel`), `src/gui/pages/menu/clock.rs`
(`shown`, `utc`, `draw`), `src/gui/pages/calendar.rs` (`show_day`), `src/gui/widgets/button.rs`
(`compact_button`); `scripts/gen-theme-css.js`,
`web/shared/theme.css` (the hover rule), `web/shared/shell.js` (`navClockWords`, the bar's hover),
`web/chat/chat-notify.js` (`unreadChats`, `renderBell`), `web/chat/chat-ui.js` (`renderUnreadDots`).

Tests: `corners_tests.rs` `every_control_in_the_bars_is_plain_under_the_pointer` and
`the_hover_is_plain_in_the_shipped_theme_and_the_defaults` (new), the clock's test now holding its
UTC words and the day a press opens; `button.rs`
`a_button_under_the_pointer_takes_the_hover_fill_and_outline` and
`a_button_keeps_its_size_under_the_pointer` (the universal button's variants and the short
buttons, at rest, under the pointer; red at 2 points), and `notice_bell.rs`
`an_unread_conversation_puts_a_dot_on_the_bell` (new; `chat_button.rs`
`an_unread_conversation_puts_a_dot_on_the_button` since 13.17). Snapshots: `corners_hover_back` and
`corners_bell_dot` (new; `corners_chat_dot` since 13.17); every corners snapshot drawn again, the clock now reading UTC.

### 13.17 The bell opens the chat: the chat box, the Notices in the chat, the tint round the box (operator, 2026-12-18; built the same day)

His words, with screenshots of the Chat page (the bell's popup open over it) and of the Society page
(the chat footer's line across the window's bottom):

> "We need to work on the society tab. I think the bell should just open chat. Notifications can be
> a channel in the chat, like the scratch pad and what not. That way things are in predictable
> locations. Then we could just have a resizable box appear for the chat at the bottom right. Like
> the button expands. The top left of the box remains the chat icon but when expanded it collapses
> the chat window. This way the chat window can look the same in the society window too and all
> other pages. Then when you expand chat and are on the life page the vignette could change. The
> chat would have the blue facing inwards to the chat and the red of life would adjust to the edge
> of the expanded chat.
>
> I'm not liking how the current chat line spans the full width of the window."

It answers 13.16's first issue ("we need to somehow improve the chat box at the bottom. Do you see
how it spans the entire bottom?"). Built whole, native first, the website mirrored:

1. **The chat button, in the bell's place in every top bar.** In the two rows, the corner square
   left of the help button; at the end of the one-row bar; with the four corners, on the band along
   Society's slanted end (13.12's band; in Society's own colour since 13.26). The chat icon, the red pill of notices not opened yet (nothing, the
   number, then 99+), and with none the accent dot while a conversation is unread (13.16); a screen
   reader hears "Chat, 3 notices not opened yet, unread conversations: 2"
   (`widgets/chat_button.rs` `label_with`). Every press: on a page, open the box, or close it; on
   the Chat page, Back to where you were (the box is never on Chat, which is the chat); on a phone,
   the Chat page (no room for a box). Alt+C does the same (`data/keybinds.toml` `chat_box`, the F1
   list's row in `data/keymaps.ron`).
2. **The chat box** (`src/gui/chat_box.rs`): at the bottom right, standing on the bottom strip (the
   warning and the update line, or the corners' bottom bar), its top at most under the top menu,
   the footer's layer (`Layer::Footer`, 30), over the page and under its windows and popups. It
   opens 440 by 480 points, never smaller than 320 by 240 unless the window is, never wider than nine
   tenths of the window, resized from its top and left edges, and both its open state and its size
   are kept (config.json `chat_box`, read leniently). **Its top-left corner is the chat button
   again**, lit, and closes it, as he asked. Beside it: Open in Chat (the whole page, on the same
   conversation), how many conversations are unread, and the conversation's name. **One chat, not
   a second:** the Chat page's own rooms list, conversation, rows, composer (with its tools: Attach,
   search, pins, which the footer left out) and send path, the same open conversation and draft
   (`pages/chat.rs` `before`, `windows`; `pages/chat/conversation.rs` `draw_open`;
   `composer::Place::Box`), and the Chat
   page's windows (a call, the room's information) over it. At 600 points wide or more the rooms
   stand beside the conversation (a third of the box, 170 to 280 points); narrower, Rooms shows them
   in place of the conversation and a pick opens it, as a phone's Chat page does. When the box
   leaves the text box under 200 points beside its tools (search, pins, the help, Attach, Send:
   their width measured, `composer.rs` `BOX_TEXT_MIN`), the bar stacks as a phone's does: the text
   box across the width, Attach, the tools' menu and Send in a row under it. Escape does not
   close it: it is not a popup, and Escape keeps its job of closing what pops up; its corner and
   Alt+C close it.
3. **The Notices, a place in the chat** (`src/gui/pages/chat/notices.rs`): a row just under the
   scratch pad in the chat's list, its count in the same red pill, opening the list where a
   conversation would show (its Clear, its note that it is kept only until HumanityOS closes, each
   entry opening its conversation: in the box when opened from the box, on the page from the page).
   Its room id is `app:notices`, this device's, never a server's room, private like the scratch pad.
   The bell's popup panel is gone (`gui/notice_panel.rs`, removed), and with it the footer
   (`gui/bottom_strip/chat_footer.rs`, removed) and its Settings row; a tray click, a phone's notice
   and a desktop notice open through `notices::open_entry` (docs/design/notifications.md, section 3).
4. **The tint splits round the box** (`corners.rs` `vignette`, `tint`, `chat_colour`): with the
   corners and the box open, the box is one more shape the page's tint keeps off and runs along, so
   Life's red (on a Life page) fades out from the box's top and left edges as from the window's;
   inside the box the chat's own realm colour, Society's blue, faces inward from its edges, at the
   same strength, as deep as the box's shorter side times the theme's depth, over what is in it (as
   the page's tint lies over the page). The box is edged in that blue at the active border width.
   The tint is drawn after the box in the frame (`corners::tint`, called by `frame_ui_run.rs` once
   the box knows its place), so the two agree on where it is.
5. **The website** (`web/shared/shell.js`, "The chat button and the chat box"): the same button in
   the same three places, the same presses and Alt+C (`data/keybindings/web.json`, an `act` row,
   rebindable under Settings > Keybindings), the same box at the bottom right standing on the strip
   through `--hos-wip-h`, resized from its top and left edges, kept in the browser
   (`hos_chat_box`). In it is the Chat page itself (`/chat/?box=1` in a frame of the site), its top
   menu, strip, footer and buttons hidden, its header folded away as on a phone, its people list and
   (on a computer's width, as on the Chat page itself since 2026-12-19) its server strip gone. Closed, the box is only hidden, so its chat stays
   connected and tells the counts to the page around it (`chat-notify.js` `renderCounts`, a message
   to this site only). With the corners, the page's tint keeps off the box (a notch cut from it) and
   runs along its top and left edges, and Society's blue faces inward inside it. The Notices are
   the same place in the chat page's list (`chat-notify.js` `mountRow`, `openNotices`), and the
   chat page's header bell is gone.

**Decisions made while building (each his to overrule):**
- The box exists in the two rows and the one-row bar as well as the corners: the footer is gone
  everywhere, so every top bar needs the way to the chat.
- Society's blue inside the box shows only with the corners, where the tint is; the two rows have
  no realm tint to answer.
- The website's rooms stand beside the conversation at the chat page's own phone width (640 CSS
  pixels, the box's frame being the page's window), the desktop's at 600 points.
- **A website page has no chat connected until its box is opened in that tab** (a page is not the
  always-connected desktop app, and a chat on every page would open a connection per page), so its
  button shows no counts until then; once opened, closing only hides it.
- The Notices' row is under the scratch pad, both being this device's own places, above the
  conversations a server holds.

**Still open with him** (asked through the orchestrator): what the corners do on a narrow window;
whether the corners become what a computer starts with (13.15, question 3). (13.16's top left without
the Menu button and the path: built, 13.19.)

Checked against the code 2026-12-18: `src/gui/chat_box.rs` (`button`, `press`, `shows`, `place`,
`draw`, `read_kept`), `src/gui/widgets/chat_button.rs` (`chat_button`, `chat_button_on`,
`label_with`, `notices_label`, `paint_pill`), `src/gui/pages/chat/notices.rs`,
`src/gui/pages/chat.rs` (`before`, `windows`, `is_private_channel`),
`src/gui/pages/chat/conversation.rs` (`draw_open`: the Notices or the conversation, for all three),
`src/gui/pages/chat/phone.rs` (`clear_room_tapped`, `take_room_tapped`),
`src/gui/pages/chat/phone_header.rs` (`Open::Notices`), `src/gui/pages/menu/corners.rs` (`chat_band`,
`chat_rect`, `tint`, `vignette`, `chat_colour`), `src/gui/pages/escape_menu.rs` (`chat_button_rect`,
`chat_slot`, `CORNER_GAP`), `src/engine/frame_ui_run.rs`, `src/gui/bottom_strip.rs`, `src/config.rs`
(`chat_box`), `crates/humanity-core/src/input/bindings.rs` (`ChatBox`), `data/keybinds.toml`,
`data/keymaps.ron`; `web/shared/shell.js`, `web/chat/chat-notify.js`,
`web/chat/chat-ui.js`, `web/chat/layout.css`, `web/chat/phone.css`, `data/keybindings/web.json`.

Tests: `chat_box_tests.rs` (the button opens the box and its corner closes it; the key, and Back on
Chat; a phone opens Chat; the place; the edges resize and the size is kept; rooms beside or behind
Rooms; a line typed in the box goes through the Chat page's send path; the edge's colour; the unread
count; the lenient read), `notices_tests.rs` (never a server's room; the row under the scratch pad
opening the Notices; an entry opening in the box or on Chat), `corners_tests.rs`
`the_chat_button_stands_on_its_band_at_societys_end` and `the_tint_splits_round_the_chat_box`,
`layers_tests.rs` (the box on the footer's layer); `scripts/tests/chat-box-web.test.js` (new) and
`notify-list-web.test.js` 9 and 10. Snapshots: `chat_button`, `chat_notices`, `chat_box`,
`chat_box_wide`, `corners_chat_box`, `corners_chat_dot` (in place of `notification_bell`,
`notification_panel`, `chat_footer_folded`, `chat_footer_unfolded`, `corners_bell`,
`corners_bell_dot`).

### 13.18 A corner's pages as buttons, for a realm holding few (operator, 2026-12-18; built the same day)

> **Replaced in part by 13.22 (2026-12-21):** every realm's pages are buttons now, however many it
> holds, and a corner opens its realm's own page. Items 1, 2, 5, 6 and 8 below, and the "Checked
> against the code" and "Tests" lines, tell what stood until then; items 3, 4 and 7 still hold.

The operator, looking at Play's table of contents (Doing, Start, Your place): "I'm trying to think of
how we could possibly remove this directory page and instead maybe just have two to four buttons on
the play button. ... The Play directory feels excessive if we can get this down to 1-3 pages."

Play's pages are being cut down in their own lane (the plan of 2026-12-18: Play, the hub, taking in
Characters, Quests and the Worlds and Servers picker; Your home, taking in Ship status; Inventory;
since the evening of 2026-12-20, the operator's four: Avatar, Home, Colony and a Market, whose place the Workshop takes since
2026-12-24, item 6). This part is the corner's: what a press on a corner does once its realm holds few pages, and
where those pages stand.

1. **A number in the data, not code**: `realms.buttons_up_to` in `data/gui/navigation.json`, 4 as
   shipped. A realm holding two up to that many pages shows them as buttons after its corner (item
   2); more show none, so Life, Society and System show none until they shrink too. Each app counts the
   desktop's pages (a page not built yet is not one; since 2026-12-20 the website counts a page the
   desktop has and it does not as one, dimmed and opening the Download page, and leaves out a page
   neither app has built, so both apps hold the same pages: the website's Play had shown Worlds,
   which the desktop has not built, in place of the desktop's Your home), so a realm turns into
   buttons by itself when pages leave it. Play held seven when this was built; it holds two on each
   app today (Avatar and Your home, 2026-12-20; its list names Servers and Worlds too, built on
   neither app and so not counted), so they stand in its section. Avatar is the Play category's
   page (`GuiPage::Avatar`, /avatar, since 2026-12-20): Play's realm gives it its own words
   (`{ "id": "play", "label": "nav.avatar", "hint": "nav.avatar_hint" }`, as Life's does for Home
   plans), so the button after the word Play says Avatar, not Play a second time.
2. **In its section, after its corner** (2026-12-20, the operator on Play's corner in the morning:
   "The play button is weird. Let's have that green section just have all the buttons to pages
   there. Then the go into world being download is good but, it's flipped wrong."; and that evening:
   "The play button is a little bit different already so, we need to fix it anyways. Life is still a
   button that takes me to a list of other buttons. Play should probably still be a button, like
   life, system, and society. I feel like we're getting closer. I like that it goes home then
   ship."): with the words level (the shipped style), the realm's corner stays the same button as
   every corner, its triangle, icon and word, a press opening its table of contents as Life's does,
   and its pages stand as buttons after its word in the realm's section itself; the section reaches
   to the last button, and the band on its slanted end (Play's door) follows it. On a window too
   narrow for the names (a row with them wider than half the window, less the corner and the band)
   the icons stand alone, each still named for a screen reader and in its hint. A right-hand
   corner's row stands before it, the corner at the window's edge. The website's door had leaned the
   clock's way ("/") against Play's end ("\\"); it leans as the end does, as the desktop's always had
   (its band takes its section's slant, `corners.rs` `sliver`). For the morning of 2026-12-20 the
   pages stood in place of the word, the triangle only the realm's mark; that look is the one the
   evening's words fixed.
3. **With the words slanted, no row**: their triangle reaches over the page with no room in the bar
   for one, so the corner opens the table of contents alone, as every corner does. (From 2026-12-18
   to the evening of 2026-12-20 a press on a slanted corner holding few pages showed them in a list
   beside it, over the bottom bar for Play's and Society's, under the top bar for Life's and
   System's; it went with "Play should probably still be a button, like life".)
4. **The buttons**: in the file's order, the realm's own (the operator's for Play's, given the same
   evening: "Avatar · Home · Colony · Market", you, your home, your colony, then the market; until
   then A to Z), without group headings (two to four need none), each its icon (as "How buttons show"
   says; both, or the icons alone where the names do not fit) and its name, the bar's height, its
   hint where the pointer rests or the keyboard lands; the page on screen marked in the realm's
   colour and said "selected" to a screen reader. The table of contents keeps A to Z. On the
   website a desktop-only page says "In the desktop app" and opens the Download page, as on the Menu
   page.
5. **One page opens at once**: a corner with nothing to choose between goes straight to it, whatever
   `buttons_up_to` says, and shows no row (2026-12-19, for the operator's wish to have everything on
   the Play page, the Your home lane folding Play's other pages into it: a realm holding exactly one
   page opens it, with no table of contents and no single button; `realm_buttons.rs` `opens`,
   `shell.js` `navRealmOpens`, the tests with the number at 0).
6. **Each button comes with its page**: the row is the realm's group list in
   `data/gui/navigation.json`, so a page joins the row by being listed in the realm, and a page not
   built yet is not counted (item 1): there is never a button to a page that is not there. Play's
   four of the evening of 2026-12-20 (Avatar, today's Play page renamed; Home, Your home; Colony;
   and a Market of the game's trades, since 2026-12-24 the Workshop, the trades on Colony) join it as the Your home lane lands
   each page. The row shows only while the realm holds `buttons_up_to` pages or fewer (4 as
   shipped): the four fit; Play's list also names Servers and Worlds, built on neither app and so
   not counted, and if either is built while Play holds the four, it leaves Play's list (or the
   number rises), or the row gives way to the table of contents alone.
7. **The keyboard**: Tab goes from the corner along its pages in the file's order to the band after
   (Play's: from System's corner to Play's, its pages, then the door).
8. **The website** (`web/shared/shell.js`, "A realm's pages in its section" and "A corner's pages as
   buttons"): the same number, written in as `NAV_REALM_BUTTONS_UP_TO` by `scripts/gen-navigation.js`;
   the corner the same link to the realm's table of contents as every corner (a middle click or a
   new tab still opens it there), then each page a link in a group named for the realm, the names
   hidden by `navFitRows` where they do not fit.

**Decisions made while building (each his to overrule)**: four as the number (his "two to four");
the pages in one list, not grouped, in the file's order; the buttons after the corner rather than
across the bottom bar's free middle, which 13.1 keeps for the game's hotkeys in the world; Play's
hint ending "Opens everything in Play.", as Life's, System's and Society's end; the slanted words'
list beside the corner removed rather than kept beside a corner that now opens its table of
contents.

Checked against the code 2026-12-20 (evening): `src/gui/pages/menu/realm_buttons.rs` (`Opens`,
`opens`, `pages`, `holds_chapters`, `in_section`, `RowLook`, `row_look`, `row_width`, `row`,
`button_id`, `paint_button`), `src/gui/pages/menu/corners.rs` (`draw_corners`, `own_cell`, `row_of`,
`cell_of`, `row_cell`, `row_rect`, `row_room`, `Row`, `corner`, `paint_triangle`),
`src/gui/navigation.rs` (`Realms::buttons_up_to`, `desktop_realms`), `data/gui/navigation.json`
(Play's realm giving its first page Avatar's words);
`web/shared/shell.js` (`navRealmPages`, `navHoldsChapters`, `navRealmOpens`, `navInSection`,
`navCornerOrPages`, `navFitRows`, `navCornerEl`, the `.hos-corner-pages` and `.hos-band-door`
rules), `scripts/gen-navigation.js` (`webRealms`, `block`).

Tests: `corners_tests.rs` `a_realm_holding_few_pages_has_its_corner_then_its_pages_in_its_section`
and `a_corner_opens_its_table_of_contents_or_its_one_page` (both 2026-12-20, evening; the two tests
that press Play's corner for its table of contents hold the number at 0; the bars' Tab, pointer and
overlap tests take a realm's corner and then its page buttons where they stand in its section);
`scripts/tests/corners-web.test.js` 7 and 10, and its realms test (the website's pages are the
desktop's). No button after a corner says its corner's word again: `corners_tests.rs`
`groups_and_pages_read_a_to_z_in_the_words_shown` (which also parses the shipped file with Play's
first page named by its category and sees the repeat) and test 10's shipped part (seen red with
that file: "Play" after "Play"). Snapshots: `corners`, `corners_small`, `corners_narrow` and `corners_play_buttons`. All
of them, and the `corners_play_buttons` snapshot, give Play its own number of pages on the test's
thread (2026-12-19: realm_buttons.rs `play_holding` through navigation.rs `set_menu_here`; the
website test's `playHolding`, its second argument turning them round so no alphabet gives the
order): Play's own pages first, then Life's, so they still test a corner holding several whatever
Play's lane leaves in Play.

### 13.19 The top left says each thing once: Back and Forward beside Life (operator, 2026-12-18; built the same day)

The operator, on his screen of the four corners over the Menu page: "It also seems like the life menu
is still showing redundant buttons". It showed, left to right, Life's house and word, Back, Forward,
the orange Menu button, and the path "H · Menu", then the clock: Life's corner and the path's H both
said where you were, and the Menu button and the path's last word both said Menu. This was 13.16's
second proposal (the top left without the Menu button and the path, mocked on his screen of 7.png),
which the orchestrator read as his go-ahead.

1. **With the corners the top bar holds Back and Forward alone**, each half as wide again as it is
   tall, its arrow square in the middle (since 13.29 each a slanted band after the clock). No Menu button and no path: Life's section ends just after Forward, and the clock stands
   on its slanted end as before (it now fits down to narrower windows, the path's room being free).
2. **Where you are** is said once each way: the lit corner says the realm (and opens its pages), and
   the page names itself in its own heading. With the corners the Menu page draws no "You are here"
   line (2026-12-19): it is then a realm's table of contents, whose heading names the realm, and the
   line named the page it was opened over (the operator's screen of Play's corner read "You are here:
   Humanity · Chat" over Play's pages). No other page has such a line, and none gets one: "You are
   here: Life · Notes" over the Notes page would say the lit corner and the page's heading a second
   time, the repeat he pointed at. The two rows and the one-row bar keep the line on their Menu page,
   where it says where you were.
3. **The Menu's Help and How buttons show close System's table of contents** (the corners have no
   Menu button to reach the Menu page that lists every page). Data, not code: each chapter of
   `menu.chapters_after` in `data/gui/navigation.json` takes an optional `realm`, System's for both
   today; with the corners a realm's table of contents ends in the chapters the file gives it, and the
   Menu listing every page still holds them all. A realm holding one keeps its table of contents
   however few pages it holds (13.18's buttons would hide them). How buttons show is also in
   Settings > Appearance, as before. System's hint now says it holds them.
4. **The keyboard**: a table of contents closed while the keyboard was in it gives the keyboard back
   to the corner that opened it, where it went back to the Menu button before; the corner never takes
   it while the table of contents still shows (the Menu button had taken it back on every frame the
   bar stood over the Menu, so Tab into the Menu's rows jumped back to it). Tab now reads Life, Back,
   Forward (when there is somewhere to go), the clock, the WIP badge, System, Play, the door, Society
   and the chat button.
5. **The other top bars are unchanged**: the one-row bar (a phone's) and the two rows keep the Menu
   button and the path.
6. **Where the Menu page's pieces went**, with the corners (2026-12-19, the orchestrator's conditions:
   everything it held stays reachable, and each piece's place is written here):
   - **Every page**: in its realm's table of contents, which its corner opens. `src/gui/navigation.rs`
     `check_realms` refuses a file where a page is in no group or in two, so none is lost.
   - **Help** (guidance for the page you were on, the keys, Report a problem): the end of System's
     table of contents. Report a problem's page is also Bugs, in System's Dev group.
   - **How buttons show** (the button style, the separator, the top bar): the end of System's table
     of contents, and Settings > Appearance as before.
   - **The Menu page listing every page at once**: with the corners nothing on the desktop opens it.
     The Menu button and the path's "…" were its only ways in, and no key opens it (`data/keymaps.ron`
     describes none). Phones never show the corners (a phone with them saved draws the one-row bar
     and its Menu button, `prefs.rs` `top_bar`). A narrow computer window keeps the corners, every
     control showing down to 640 points wide (`nothing_in_the_bars_overlaps_at_any_width`), so each
     page stays a corner away. The website's /menu still lists every realm at its address.
   - **The words that pointed at the Menu**: the Menu's help topic (`data/help/topics.json` `menu`),
     the every-page guide (`docs/user/every-page.md`), the realm colours' note in Settings
     (`settings.theme_realm_note`) and the wall screen's hint (`screens.show_page_hint`) now say what
     the corners do; the getting-started and top-menu guides did with the first landing. No hint,
     help topic or Library guide tells a person on the corners to press Menu.

Checked against the code 2026-12-18, and 2026-12-19 for points 2 and 6 (`src/gui/pages/menu/mod.rs`
`list`, `web/pages/menu-app.js` `sayWhere`): `src/gui/pages/menu/bar.rs` (`draw`),
`src/gui/pages/escape_menu.rs` (`arrow_button`), `src/gui/pages/menu/mod.rs` (`list`),
`src/gui/pages/menu/corners.rs` (`draw_corners`), `src/gui/pages/menu/realm_buttons.rs` (`opens`),
`src/gui/navigation.rs` (`Chapter::realm`), `data/gui/navigation.json` (`menu.chapters_after`);
`web/shared/shell.js` (`navBarFill`, `navMenuAndPath`, `navRealmOpens`), `web/pages/menu-app.js`
(`showChapters`), `scripts/gen-navigation.js`.

Tests: `corners_tests.rs` `the_top_left_says_each_thing_once` (new; since 2026-12-19 also no "You are
here" line on a realm's table of contents, and the line on the two rows' and the one-row bar's Menu),
and the bar's own tests now
without the Menu button and the path (`tab_reads_the_bars_left_to_right`,
`nothing_in_the_bars_overlaps_at_any_width`, `the_bars_hold_sections_not_a_line_across`,
`the_clock_stands_after_forward_and_opens_the_calendar`); `scripts/tests/corners-web.test.js` 8 and
`scripts/tests/menu-chapters-web.test.js` (new; its third test the line). Every `corners*` snapshot shows the new top left;
`corners_system_contents` (new) shows System's table of contents ending with the two chapters.

### 13.20 The title screen as the four corners (operator, 2026-12-18; built 2026-12-19)

The operator, on his screen of the title menu (Enter World, then a chapter for each of the file's
categories: Life, Stuff, Chat, Humanity, Apps, Library, Play, Dev, Cheats, Settings, then Quit): "We
should make the title menu match the four corners menu". This is rung 6's first half (13.8: "the
title screen as the four realms' blocks"); the big screen's four cards (section 12) stay open.

1. **With the corners chosen, the title's chapters are the four realms** of the file's `realms`, the
   ones the corners and the Menu page draw (`src/gui/navigation.rs` resolves them once; the title
   keeps no list of its own). Each realm's heading, its colour bar beside it, opens what its corner
   opens: its own page since 13.22 (its table of contents until then, and with the words slanted:
   `realm_buttons.rs` `opens`); its groups follow A to Z under the
   Menu page's group headings (`menu::group_heading`, a thin line in the realm's colour), each with
   its pages A to Z (`corners::sorted`), each page its icon (as How buttons show says) and its name,
   its hint by key, greyed where it needs the 3D world and the world cannot run.
2. **In the corners' places where two columns fit**: Life top left, System top right, Play bottom
   left, Society bottom right (`Corner::ALL`'s order, each corner holding one realm), each row as tall
   as its taller realm, so the bottom two start level and the screen reads as a map of the corners.
   The file's `title_columns` still says how many columns of pages the width may hold: the two sides
   (`CORNER_SIDES`, the corners' two sides, not a setting) share them evenly, each realm's groups
   filling its side's share down one column, then the next (`corner_split`: the TV's four are two a
   realm, so the realms are half as tall as in one column each). One column in the same order where
   two do not fit.
3. **Enter World, Quit and the version stay where they are**, above and below the realms.
4. **The two rows and the one-row bar keep the categories**, as the Menu page does: the title
   matches the bar the person chose (one rule for both, `corners::on`). A phone never has the corners,
   so a phone's title keeps its one column of categories.
5. **The website** has no title screen: its front door (`docs/design/front-door.md`) is a different
   page by design, so there is nothing to mirror.
6. **It opens where it settles** (2026-12-19, the orchestrator: "so it opens where it settles"). In
   a window taller than it, the title stands in the middle by the height it measured on the pass
   before: egui lays out as it draws, so a block's height is known only once it has been drawn.
   Until this fix, the first frame after opening had no height, so the title stood at the top, then
   moved to the middle on the next frame. Now a pass with no height from the pass just before (the
   title just opened, or opened again from another page) lays the title out hidden and not
   pressable (egui's `set_invisible`) and asks for the next pass. A moment later that pass stands
   the title where it stays. The height is kept with the number of the pass it was measured on
   (egui's `cumulative_pass_nr`), so a height from before the title was away counts as none. It
   would stand the title where the old window size put it.
   Measured the same day: the first frame already had its full width and four columns. The jump was
   the centring alone, not the columns.
7. **Where the four realms do not fit at their usual spacing they stand closer together** (2026-12-25,
   BUG-759: with the text at 200% on the TV, Play and Society were off the bottom). `corners_height`
   works out how tall the title is at the theme's spacing; when that is more than the window has, the
   gaps between and inside the groups shrink and Quit goes beside Enter World. The words, the icons
   and their size stay the same. Where even that is not enough the title scrolls, as before.

Checked against the code 2026-12-19: `src/gui/pages/title.rs` (`draw_hub`, `realm_block`,
`by_corner`, `corner_split`, `toc_row`, `CORNER_SIDES`, the hidden first pass in `draw_hub`), `src/gui/pages/menu/mod.rs` (`group_heading`),
`src/gui/pages/menu/corners.rs` (`on`, `sorted`, `open_realm`, `colour`).

Tests: `src/gui/pages/title_toc_tests.rs` `with_the_corners_the_title_is_the_four_realms_in_their_corners`
(the columns shared by the sides; every realm's heading, groups and pages at the TV's width; the four
in the corners' places, the rows level;
a heading opens its realm's own page and a page its page; one column in the corners' order; no realm
without the corners), and `the_title_opens_where_it_settles`: the game's title in one place on every
frame it is painted, painted by the second, on opening and on opening again in a narrower window. Seen
red before the fix, it reported the first frame at the top and the rest 1035.5 points lower. With the pass
number left out, it reported a jump of 80 on opening again. Snapshot: `title_tv_corners` (new).

### 13.21 The website looks like the app: the corners its own, phones partly (operator, 2026-12-19; rung 1 built the same day)

The operator, with two screenshots side by side at 2560 x 1440 (the desktop's chat page in the four
corners, the website's chat page under the old two rows): "Can we bring the website more in line
with the desktop's appearance? Let's commit to the coloring on pages, even when using the mobile menu
so the four corners is at least partly on the web. The appearance between web and the app is getting
to be too much. The app is how the web should look with its widgets, styling, elements, etc."

**Why his website showed the old bar.** The corners are a choice (13.8, the Menu page's Top bar), and
a choice is kept on each device: the app keeps it in config.json, the website in that browser's
settings store (`humanity_settings.nav_top_bar`). He chose the corners in the app (the punch list's
row 8, 2026-12-17) and never in his browser, and with nothing chosen the website drew the two rows.

The whole sweep is planned in [web-native-parity.md](web-native-parity.md), "The website looks like
the app": rung 1 is the shell below, shared by every page; rung 2 the chat page; then the widgets and
the pages in order of use.

**Rung 1, the shell (built 2026-12-19):**

1. **The website's own is the four corners.** With nothing chosen, a computer's screen draws the
   corners (shell.js `navTopBar`). The choice stays: on the Menu page's How buttons show, and now in
   the website's Settings > Appearance too, where the app already had it (`web/shared/bar-choices.js`,
   the website's one copy of the app's `bar_choices`). The app's own with nothing chosen is still the
   two rows: not part of this.
2. **A phone shows the corners partly** (both apps). A phone keeps the one-row bar and the Menu page
   (13.6). With the corners (chosen, or the website's own) it now also shows the realms in their
   colours (`prefs.rs` `realms_on`; shell.js `navRealmsOn`):
   - **The Menu page** opens on the realm of the page under it, with the four realms above its list as
     buttons in the corners' order, two by two: Life top left, System top right, Play bottom left,
     Society bottom right (the data's corners); one below the other where a word has no room in half
     the width (large letters, 2027-01-02). Each button is in its realm's colour, its icon on the
     side its corner stands and its word in the corners' white ink. The realm listed is lit: full
     colour, a white outline, its word underlined. The others are dimmed, as unlit corners are. (Since
     13.26: the listed one in its bright shade, the others in their own colour.) A
     press lists that realm in place, as a corner does on a computer (`mod.rs` `realm_grid`;
     `menu-app.js`, which replaces the address's #part, so Back still returns to the page under the
     Menu). A phone keeps the Menu's header and its Back.
   - **The page's realm colour along the screen's edges**, under the bar, as strong and as deep as a
     computer's tint (`corners.rs` `phone_vignette`; shell.js keeps the tint and drops the
     corners' ground and bottom bar, `[data-realms]`).
   - **The line under the bar in the realm's colour**, where the two rows' animated line runs
     (`corners.rs` `line`, `escape_menu.rs` `separator`; shell.js `[data-realm-lit]`). The
     attack pulse still takes it over.
   - The choice is offered on a phone with a hint of its own (`nav.top_bar_corners_phone_hint`).
   The website shows all this on a phone with nothing chosen; the app on a phone (the Android build)
   shows it when the corners are chosen.
3. **The realm colours on every page.** A computer's tint already covered every page in a realm
   (13.12); a phone's now does too. A page in no realm (the Privacy page) takes none, on both.
4. **Across the phone's width the website builds its bar again.** It only marked it before, so a
   window narrowed past 768 px kept the corners' contents inside the phone's bar.
5. **With the corners on a computer the website's Menu page draws no header of its own** (its Back
   and its title): the corners' bar stands over it, its Back the Menu's, as in the app.

Checked against the code 2026-12-19: `src/gui/pages/menu/prefs.rs` (`realms_on`),
`src/gui/pages/menu/corners.rs` (`realms`, `phone_realms`, `line`, `note_drawn`, `tint`,
`phone_vignette`), `src/gui/pages/menu/mod.rs` (`open`, `list`, `realm_grid`, `bar_choices`),
`src/gui/pages/menu/bar.rs`, `src/gui/pages/escape_menu.rs` (`draw_nav_bar`, `separator`),
`web/shared/shell.js` (`navTopBar`, `navRealmsOn`, `navOpenMenu`, `navCornersApply`),
`web/pages/menu-app.js`, `web/shared/bar-choices.js`, `web/pages/settings.html`.

Tests: `src/gui/pages/menu/menu_tests.rs` `a_phone_with_the_corners_opens_the_menu_on_the_four_realms`
and `a_phone_with_the_corners_colours_every_page_by_its_realm`; `scripts/tests/corners-web.test.js`
test 9 and `scripts/tests/menu-chapters-web.test.js` test 4, each seen red before the change.
Snapshot: `menu_phone_realms` (new).


### 13.22 Every corner's pages in its spot, and a corner opens its own page (operator, 2026-12-21; built the same day)

**Since 2026-12-22 the buttons stand in a column from each corner, not in rows beside it (13.25)**: items 2
to 4 and 6 below are how it was for a day. Item 1 stands.

The operator: "Let's add all the buttons for the four corners menus to their respective spot.
Instead of clicking on life and going to a submenu, just go to the life page with its data and what
not. Life could be a combination of things, including profile."

This replaces 13.18's "a realm holding few pages" (items 1, 2, 5, 6 and 8 there): every realm's
pages stand as buttons in its own section, however many it holds, and a press on a corner opens
that realm's own page, never its table of contents. (Since the same evening the pages are 27 buttons,
not 45, and show as icons alone unless chosen otherwise: 13.23. Item 4's figures are for the 45 with
their names.)

1. **A corner opens its realm's own page** (the file's `page` for each realm, one of its own pages,
   checked: `navigation.rs` `check_realms`, `gen-navigation.js` `webRealms`). The four, each his to
   change in `data/gui/navigation.json`:
   - **Life: Profile.** "Life could be a combination of things, including profile": the Profile page
     is already that combination, one page with a part for each side of your life (who you are, your
     body, notes, network, interests, social, streaming, your wallet, your market and your
     organisations, its `section_nav`), so it is Life's page rather than a new page that would copy
     it (no duplicate pages, 2026-12-10).
   - **System: Settings**, where everything about the app and this computer is chosen.
   - **Play: Avatar**, the Play category's page (13.18 item 1).
   - **Society: Humanity**, the hub that already holds a card for each of Society's pages
     (`data/humanity/cards.json`).
   Each corner's hint says what it opens and that each of its pages has its own button beside it
   (`realm.life_corner_hint` and the other three, the file's `corner_hint`; the realm's own `hint`
   stays the words of its table of contents and of the phone's Menu, where a press lists the realm).
   With the words slanted, whose triangle leaves no room in the bar for buttons, a corner still opens
   its table of contents (or its one page), as 13.18 item 3 said. The title screen's four headings
   (13.20) open what their corners open: every page is listed under them there already.
2. **Every page of a realm is a button in its section, after its corner**, in the file's order, each
   its icon and name, its hint, the page on screen marked (13.18 item 4 still holds). The table of
   contents keeps every page A to Z, and the Menu button still lists every realm.
3. **Rows, then icons, then More** (the file's `realms.rows_up_to`, 2 as shipped): a corner's buttons
   take the fewest rows up to that number with their names, the first rows the fuller (sixteen in two
   rows of eight); where the names would need more rows than that, the icons alone, in the fewest
   rows; where even those would, every row is filled with icons and the last place is **More**, which
   opens the realm's table of contents (`nav.more`, its hint `realm.more_hint`). A realm whose table
   of contents ends in the Menu's chapters (System's: Help for the page you were on and How buttons
   show, 13.19) always ends in More, so they stay one press away. Each button keeps its name for a
   screen reader and in its hint whatever it shows. Each bar's two corners share its width: of every
   way both can stand together, the one that shows the most names in the fewest rows (each look
   counted down the list names in 1 row, names in 2, icons in 1, icons in 2; the least total, then
   the lower bar, then the better worse one); where no way fits, each its share by its count of
   buttons, then the other's remainder. The top bar's two leave the clock's room while they can
   (13.14); a page never loses its button to it. A table of contents closed with the keyboard in it
   gives the keyboard back to More.
4. **The bars grow by the row**: a corner's section, and the band on its slanted end, are as many
   rows tall as its buttons take, each row the bar's height, so the slant stays 45 degrees and as long
   as the section is tall; a bar is as tall as its taller section, and the page starts below it. The
   corner's triangle and word stay one row at the window's edge; the rows read top to bottom, a
   right-hand corner's ending at its corner. Back and Forward stand in the middle of Life's section's
   height. At 2560 x 1440 (his TV) Life's sixteen stand in two rows of eight with their names,
   System's (the app's twelve, the website's fourteen) and More in two rows, Play's four and Society's thirteen in one row each with
   their names, so the top bar is two rows tall and the bottom one; at 1920 x 1080 the top corners
   show their icons (Life's in one row, System's in two, so the clock keeps its room) and Society its
   names in two rows; at 1366 and 1280 wide every corner but Play's shows icons in two rows; at 1024 the
   top corners' More holds what does not fit. (Both measured 2026-12-21: the website in pictures at
   those sizes; the app by `every_page_is_a_button_in_its_corners_section`, which prints each
   corner's rows with `--nocapture`, at 2560, 1920, 1280, 1024, 800 and 640 wide. At 1280 and
   narrower the app's clock gives way to the buttons.) A top corner's hint opens under the whole bar, so it never covers the row
   beneath the button it is about.
5. **Phones are unchanged**: they never show the corners (13.6), and their Menu lists the four realms,
   a press listing one in place (13.21).
6. **The website** (`web/shared/shell.js`): the same, from the same file. `gen-navigation.js` writes
   `NAV_REALM_ROWS_UP_TO` and each realm's `page`, `cornerHint` and `cornerHintKey`; `navCornerEl`
   makes the corner a link to its own page; `navCornerOrPages` makes the buttons and More;
   `navLayoutCorners` measures them on the page and places them (`navCornerLooks`, `navCornerBlock`,
   `navShareBar`, the same arithmetic as the desktop's), setting each section's and band's
   `--hos-rows` and the bars' `--hos-top-rows` and `--hos-bottom-rows`; the sections' slants run
   on `--hos-sh`, their own height.

**Decisions made while building (each his to overrule)**: the four own pages above; two rows as the
most before the icons, so the bars take at most twice their height; More at the end of a row rather
than a corner that opens the table of contents; System's More always shown, for the chapters;
"Servers you run" given the network icon (it had none, so it showed as a blank square with the icons
alone); the slanted words keeping the table of contents.

Checked against the code 2026-12-21: `src/gui/pages/menu/realm_buttons.rs` (`own_page`, `opens`,
`hint`, `in_section`, `holds_chapters`, `looks`, `block`, `share`, `pair`, `widths`, `rows`,
`more_id`), `src/gui/pages/menu/corners.rs` (`layout`, `work_out`, `Placed`, `row_height`,
`top_height`, `bottom_height`, `section_height`, `draw_corners`, `corner`),
`src/gui/pages/menu/bar.rs` (`arrows_width`), `src/gui/pages/menu/clock.rs` (`fits`),
`src/gui/pages/escape_menu.rs` (`draw_nav_bar`), `src/gui/pages/title.rs` (`draw_hub`,
`realm_block`), `src/gui/navigation.rs` (`Realms::rows_up_to`, `Realm::page`,
`Realm::corner_hint`, `check_realms`), `data/gui/navigation.json`, `scripts/gen-navigation.js`
(`webRealms`), `web/shared/shell.js` (the functions item 6 names).

Tests: `corners_tests.rs` `the_corners_stand_in_the_corners_and_open_their_realms_own_page`,
`a_slanted_corner_opens_its_table_of_contents_or_its_one_page`,
`every_page_is_a_button_in_its_corners_section` (six window sizes),
`a_corners_buttons_take_the_fewest_rows_then_the_icons_alone_then_more`,
`a_bars_two_corners_share_its_width`, `plays_corner_has_its_pages_as_buttons_after_it`, and the bars'
Tab, pointer, hover and overlap tests over every button; `title_toc_tests.rs`
`with_the_corners_the_title_is_the_four_realms_in_their_corners`; `scripts/tests/corners-web.test.js`
(the website's, in the same numbers). Snapshots: `corners`, `corners_small`, `corners_narrow`,
`corners_play_buttons`, `corners_system_contents`.

### 13.23 Pages folded together, and icons alone (operator, 2026-12-21; the strip built the same day)

(With the four corners the strip of item 3 is tabs in the top bar since 2026-12-23, 13.28.)

Shown 13.22's two pictures, the TV's with every name and the smaller window's with icons, the
operator: "Oh, I actually like the one with the with small texture. Do you think we could condense
any of these pages?" Asked whether to fold the app's 45 corner buttons down to 27, by the list below:
"Fold them all".

1. **What folds into what** (the app's counts; More is System's own, as 13.22 item 3):

   | Corner | Was | Is | Folded |
   |---|---|---|---|
   | Life | 16 | 9 | Tasks, Calendar and Notes are one button, **Planner**; How-to in Library; Calculator, Music and Websites in Apps; Wallet in Profile |
   | System | 12 | 5 | AI, Claude, Journal, Performance, Planet Tuner, Testing (and the website's Widget Playground) in Dev; Servers you run and Server settings are one button, **Servers** (and the website's Ops) |
   | Play | 4 | 4 | already folded (the Avatar page, 2026-12-19) |
   | Society | 13 | 9 | Mission in Humanity; Devlog in Roadmap; Laws in Rules; Studio in Watch |

   No page is lost and none is a dev page cut: each is still there, one press further. Mission in
   Humanity undoes the split of 2026-12-17, which gave it a button of its own.
2. **The file says it** (`data/gui/navigation.json`): an item of a realm's group may be
   `{ id, label, hint, icon, parts }`, `parts` the ids of the entries folded into it. Each entry is
   still in exactly one place, as an item or as a part (`navigation.rs` `check_realms`,
   `gen-navigation.js` `webRealms`), and a part holds no parts. The button's own page is the first of
   its parts, by its entry's own words. An app that has not got the button's own page opens the first
   part it has: the website's Servers opens Server settings, as only the desktop looks after servers
   on this computer.
3. **The strip**: on any page folded together, a row under the top bar, the whole width, has a button
   for each of its pages: icon, name (the icons alone where the names do not fit), hint, the page on
   screen marked in the realm's colour. It is the way between them, so each page stays as it was. The
   corner marks the button they are folded into. On a phone, whose Menu
   lists the buttons alone, it shows too, a finger tall; there the names always stay and the strip
   slides sideways where they do not fit, the page on screen in view, since a finger cannot rest on an
   icon to read its hint. The two rows and the one-row bar have no strip: their menus still list
   every page. Nor does a page drawn on a screen in the world, whose buttons would move the person's
   own window.
4. **Icons alone are the corners' look**: "the one with the small texture" is read as the picture whose
   buttons are icons (said back to him, and not corrected). The corners' buttons have a choice of
   their own, `corner_display_mode`, the icons alone while nothing is chosen, so a person's choice for
   the other bars does not change it; **How buttons show** sets it while the corners are on, and
   "Icon and text" brings the names back. With 27 buttons as icons, both bars are one row tall on his
   TV and at 1920 wide. (Since 13.36 there is one choice for every bar, and each name stands under its icon.)
5. **An icon for each**: with no names, two pages of one corner may not share a picture. Organisations
   has a building (it had People's two heads), Home plans a house on a sheet (it had Your home's
   house), Servers a server (the website's `network` is two speech bubbles, Chat's sign), Planner the
   calendar.
6. **What the strip makes repeated goes**: the website's Dev page hides its own row of the same links
   while the strip shows, and the Profile page's side list no longer has Wallet.
7. **A phone held sideways, on the website** (2026-12-22; the app's phone has the one-row bar either
   way up): it is wide enough for the corners and 412 tall, where two rows above, two below and the
   strip took 232. On a screen under 500 tall each corner has one row (`navRowsUpTo`), every icon
   there is 44 wide, and with the keyboard up (under 260 tall) the bottom bar and the strip give way.
   (The same evening 13.25 gave a phone held sideways the phone's own bar instead.)

**Next, in this order** (each is a deeper blend than the strip, and the strip stays until it lands):
Studio as the "Go live" part of Watch, Laws as part of Rules, the Devlog's updates in the Roadmap,
Mission's words in Humanity. The Planner as ONE page of one kind of entry is the Organiser of
[tasks.md](tasks.md): its first mockup was not approved, so it needs a new one, with the month grid
and several views he asked for, before it is built. The strip is not that page: "How do you propose
combining it without just adding 3 tabs?" (2026-11-27) still stands.

Checked against the code 2026-12-21: `src/gui/pages/menu/parts_strip.rs` (`draw`, `parts_of`,
`here`), `src/gui/navigation.rs` (`NamedItem::parts`, `NavButton::parts`, `opens`, `check_realms`,
`desktop_realms`), `src/gui/dispatch.rs` (`draw_tool_page`), `src/gui/pages/menu/prefs.rs`
(`corner_display`), `src/gui/pages/menu/realm_buttons.rs` (`set_display`, `Widths::names`),
`src/gui/pages/menu/mod.rs` (`bar_choices`), `src/config.rs` (`corner_display_mode`),
`web/shared/shell.js` (`navPartsStrip`, `navButtonOfPath`, `navCornerDisplay`),
`web/shared/bar-choices.js`.

Tests: `parts_strip_tests.rs` (`the_operators_folds_lose_no_page`,
`the_strip_goes_between_the_pages_folded_together`, `the_strip_shows_only_where_the_realms_do`,
`how_buttons_show_sets_the_bar_in_force`), `corners_tests.rs` (the rules on a bad file, both looks at
six sizes), `scripts/tests/corners-web.test.js` (the website's strip and icons). Snapshots:
`corners` (Notes in the Planner), `corners_dev`, `corners_names`, `corners_phone`.

### 13.24 A language button (operator, 2026-12-22; built the same day)

The operator, looking at the website's top right corner on Settings:

> How is someone supposed to change the language on the web presently? We should add it to the
> settings bar to the right of the WIP bar and left of the lock.

Until now the only ways were Settings > App > Language and the first step of chat's first run, both
under words a person who needs them may not read.

- **Where**: with the four corners, left of the WIP badge on a darker yellow (13.28, 2026-12-23; until
  then the first icon in System's column, over the lock, and before 13.25 between the two in a row). With the
  two rows it stands left of the button style; with the one-row bar and on a phone, at the right end
  of the Menu page's header, left of the chat button, a tap away under the bar's Menu button.
- **What it shows**: since 2026-12-25 the language in use by its short name, "EN" (13.32); before it, two
  scripts side by side, the usual sign for a choice of language, which now stands at the top of its list.
  The list holds every language file by its own name in its own script (`i18n::languages`,
  `i18n.languages()`), the one in use marked, and nothing else to read. A new `data/i18n/<code>.json`
  is in it with no change to either.
- **A choice** does what the Settings row does and shows there too: it is kept, and the person stays
  on the page they were on (the website draws that page again; the app turns the words at once).
- **By keyboard**: Enter or Space opens it on the language in use, the arrows move, Enter chooses,
  Escape shuts it and goes back to the button.

Code: `src/gui/pages/menu/language_button.rs` (placed by `corners.rs`, `escape_menu.rs` and
`menu/mod.rs`), `src/gui/widgets/icons.rs` (`paint_translate`); `web/shared/shell.js`
(`navLanguageButton`, `navLanguageList`), `web/shared/icons.js` (`translate`), `web/pages/menu-app.js`.
Tests: `language_button_tests.rs`, `scripts/tests/corners-web.test.js`. Checked against the code
2026-12-25.

With the same words he asked for each icon's name to be spelled downwards from it. That was built and
shown to him, and 13.25 is what he chose instead; it never landed.

### 13.25 Icons down the sides, the name and what it does beside each (operator, 2026-12-22; built the same day)

The operator, of the corners as 13.22 to 13.24 left them:

> I'm not happy with the current menu. Let's change how it is. Same 4 corners. Icons go vertical from
> their corner icon with its label. Icons can be by themselves, mouse over shows horizontal text then
> description continue right. Easier on the eyes. The top remains the life button but, after that
> becomes the clock horizontally. Then extrapolate to all 4 corners.

This replaces 13.22's rows (its items 2 to 4 and 6) and where 13.19 and 13.23 (item 7) stood things.
What a corner opens, which pages it holds and in what order, the folds and their strip are unchanged.

1. **A column from each corner.** A realm's pages stand as icons down the window's side from a top
   corner, up it from a bottom one, the first in the file nearest the corner, so a column reads away
   from its corner. It is as wide as a bar is tall, joined to its corner's section, edged in the
   realm's colour and ended at 45 degrees as the sections are. The page on screen's icon is marked.
   System's ends with More, which holds the Menu's chapters (until 13.28 it began with the language
   button).
2. **The bars are one row tall and hold little.** Along the top: Life, the clock on its slant, Back and
   Forward, then at the other end the WIP badge and System (13.28 put more between them). Along the bottom: Play and the door, then the
   chat and Society. The page stands between the two columns and between the two bars.
3. **The name, then what it does, on one line.** Resting on an icon opens a line in the icon's own row
   at once: its name in bold, then its description, running into the page. On the left it runs right,
   as he asked. **On the right there is no room to its right, so it is mirrored**: the name stays next
   to the icon and the description stands to its left (his to change). What stands in a bar opens the
   same line past the bar's edge, between the columns, over neither. A press puts it away; the keyboard
   landing on an icon opens it too; with hints off it is the name alone.
4. **How tall an icon stands**: 44 points (with the names under them more on a large screen since 13.40), where the
   window has room for both of a side's columns; less on a lower window, both sides alike, down to 28
   (a finger's 44 on a touch screen, on the website); below that each column has its share by its count
   of icons and its last place is **More**, which opens the realm's table of contents. On his TV and at
   1080 tall every icon stands at 44.
5. **"How buttons show"** still sets the corners' buttons (13.23 item 4): icons alone unless chosen (since 13.36 each name
   under its icon unless chosen otherwise; what follows is "Text only").
   With the names chosen a column is as wide as its longest name; in the app only while the two
   columns take at most two fifths of the window, else the icons alone.
6. **Phones are unchanged, either way up**: the one-row bar and the Menu page. A phone held sideways on
   the website had the corners in one row each (13.23 item 7); 412 points hold no column a finger can
   press, so it now has the phone's bar, as the app's phone does. A tablet has the corners.
7. **With the words slanted** (`label_style` `diagonal`) there are no columns and a corner opens its
   table of contents, as before.

What it costs, for him to weigh: every page is narrower by two columns, 96 points in all, and taller by
nothing it had not already with one-row bars; and on the right side the eye reads the name first only
from the icon inwards.

Code: `src/gui/pages/menu/corners.rs` (`layout`, `column`, `side_bars`, `sides`, `hint_spot`),
`src/gui/pages/menu/realm_buttons.rs` (`columns`, `Holds`, `Slot`, `column`),
`src/gui/pages/menu/bar.rs`, `src/gui/widgets/hint.rs` (`hint_at`), `src/gui/navigation.rs`
(`Realms::icon_height`), `src/gui/bottom_strip.rs` (`room_above` between the columns);
`web/shared/shell.js` (`navColumn`, `navColumns`, `navLayoutCorners`, `cornerLine`, `navIsPhone`),
`scripts/gen-navigation.js`. Checked against the code 2026-12-22.

Tests: `corners_tests.rs`, `hint_tests.rs`, `language_button_tests.rs`;
`scripts/tests/corners-web.test.js` (what stands where, and the arithmetic in the app's own numbers),
`scripts/tests/corners-layout-web.test.js` (a browser: low windows, phones, tablets, and every icon's
line).

### 13.26 Three shades for each corner, and one drawing of each icon (operator, 2026-12-22; built 2026-12-23)

The operator, shown 13.25's columns, which stood on the bars' near-black:

> We could have the backgrounds be shaded differently. The corner triangle with the main icon is the
> brightest, then the date area is darker, then the vertical area is darker. That way it's not just
> black?

1. **Three shades a corner, from bright to dark**, theme values anyone can change
   (`data/gui/theme.ron`; Settings > Appearance > The four corners):

   | | the corner itself | the piece beside it | its word (its icons a step darker since 13.30) |
   |---|---|---|---|
   | token | `realm_<corner>_bright` | `realm_<corner>` | `realm_<corner>_deep` |
   | Life | `#FFAABB` | `#BB5566` | `#5E2B33` |
   | System | `#BBBBBB` | `#767676` | `#3B3B3B` |
   | Play | `#BBCC33` | `#228833` | `#11441A` |
   | Society | `#66CCEE` | `#4477AA` | `#223B55` |

   The middle one is the corner's colour of before (13.11) and is still what its edge, the tint and the
   headings are in. The bright ones are Tol's light partners, which the clock's, the door's and the
   chat button's pieces were in (13.12, 13.14: `realm_clock`, `realm_door`, `realm_chat`, gone now:
   the piece beside a corner is that corner's own middle shade). The deep one is the middle at half.
   The WIP badge stays the warning's yellow, and System has no piece of its own beside it.
2. **The order always holds.** Whatever a person picks, each shade is moved no more than it takes to stay
   1.8 to 1 brighter than the next, and an ink that could not be read on it turns black or white:
   words, and icons and names at rest, keep 4.5 to 1 (the main icon is black on the bright shade).
   The app does so as it draws (`RealmShades`), the website as its `theme.css` is written.
3. **What was told by the triangle's brightness is told by more.** The corner you are in was the one
   undimmed triangle; every triangle is bright now, so it is told by its word, underlined and in the
   menu's colour cycle, and by the tint, as before. The open page's button is filled in the middle shade
   with a bar of the bright one at the window's side; the button under the pointer is
   halfway between the word's shade and the open page's, and outlined; the keyboard's ring takes a colour that stands out on each shade.
4. **A phone's four buttons** are in the middle shade, the one listed in the bright shade.
5. **One drawing of each icon, for the app and the website.** Side by side, the website's were clear at
   the size the columns draw them and the app's own were not: a person was a ball in a bowl, the gear a
   lifebuoy, the server two dashes. Each icon is now a file, `data/gui/icons/<name>.svg`: the app draws
   it with resvg at the exact pixels it takes, tinted by the theme, and `scripts/gen-icons.js` writes
   the same files into the website's `web/shared/icons.js`. A file saved shows in the app at once. The
   app's own drawings stay in the code and stand in where a file is missing.

Code: `src/gui/theme/realm_shades.rs`, `src/gui/theme.rs` (`focus_stroke_on`),
`src/gui/pages/menu/corners.rs` (`shades`, `band_colour`), `src/gui/pages/menu/realm_buttons.rs`
(`Ground`, `face`), `src/gui/widgets/icons.rs` (`named`, `Icon`, `painted`),
`src/gui/widgets/icons/pictures.rs`; `web/shared/theme-values.js`, `scripts/gen-theme-css.js`,
`scripts/gen-icons.js`, `web/shared/shell.js` (`navPaintRealm`), `web/pages/menu.html`. Checked against
the code 2026-12-23.

Tests: `realm_shades_tests.rs`, `pictures_tests.rs`, `corners_tests.rs`
(`each_corner_is_painted_in_its_three_shades`); `scripts/tests/corner-shades-web.test.js`,
`scripts/tests/icons-web.test.js`.

### 13.27 The pop-up notices come out beside WIP (operator, 2026-12-23)

His words, 2026-12-23:

> "Oh, what if we have the notifications cascade off to the left of the WIP button?"

(The same evening 13.28 put the language button and the bell between the badge and the notices: read
"the bell" for "the WIP badge" below.)

Until then a notice ("Theme saved", "Your tomatoes are ready to pick") popped up at the bottom middle, over
the page, each newer one above the last. Between Back and Forward and the WIP badge the top bar is empty
on every window but a narrow one: 1,800 of his 2,560 points.

1. **The newest slides out from under the WIP badge** to the left along the top bar, in a fifth of a second,
   and pushes the older ones further left. As one goes, the rest close up toward the badge. Both ends lean
   as System's section does, so a row of them reads as more of the same bar. It covers nothing of the page.
2. **Each kind has its icon and its colour**: a check on green, an "i" on orange, a warning sign on red,
   dark shades with the words at 4.5 to 1 or more.
3. **A long one is still read whole.** One that does not fit on a line in what is left of the bar stands
   under it at the same end, wrapped; a short one said after it still takes its place in the bar.
4. **Reduce motion**: they are there at once and do not slide.
5. **Where there is no such bar** (the world, the title screen, the other menus, a phone) they stand at the
   bottom middle as before.
6. As before they take no click, stay 2.6 seconds (12 for a notice to read or an error), and the same words
   are never there twice.
7. **The website's are the same**, by one shared script (`web/shared/notices.js`, `hosNotice(words, kind)`),
   built 2026-12-23. They took the place of the browser's own boxes (`alert()`, 55 of them), which stop the
   page until they are pressed, and of the two lines Tasks and Profile had of their own.

He was sent a drawing of two ways the same day: this row, and steps going down from the badge, which cover the
page's top right.

Code: `src/gui/widgets/toasts.rs`; `src/gui/pages/menu/bar.rs` (`corners_bar` marks the room). Tests:
`src/gui/widgets/toasts_tests.rs`; pictures `toasts_beside_bell`, `toasts_beside_bell_long`. The website:
`web/shared/notices.js`, `scripts/tests/notices-web.test.js`.

### 13.28 The top bar holds the page's tabs, the bell and the language button (operator, 2026-12-23)

(Since 2026-12-25 a fourth band, the size, stands between the language and WIP, all four are as narrow as WIP with
their words along the slant, the bell has two numbers, and items 3 to 5 below are as 13.32 says.)

Two messages, each with a picture of the live website:

> Let's move the other pages to the top to the right of the back/forward arrows. Make sure to put a
> diagnol border between those. Then that top bar can be for sub pages of pages. Like how you have
> profile and wallet.

> We need to add the language selector to the left of the WIP button with a darker yellow background.
> Then to the left of that the notifcation bell with an even dark yellow background while there's a new
> notification. Black background while no new notification.

So, with the four corners, along the top from the left: Life, the clock, Back and Forward, **the page's
tabs**, the pop-up notices' room, **the bell**, **the language button**, the WIP badge, System.

1. **The tabs** are the pages folded together (13.23), the strip of its item 3 moved into the bar, so a page
   is a row taller. Each leans as the clock does and the lines between them, before the first and after the
   last are the realm's colour, at 45 degrees. The open page's has a bright foot; their grounds fade to the
   right (13.29; the realm's deep shade for a few hours before). A page that stands alone has none.
2. **Where they do not fit** before the bell they are icons alone, their names in the line that opens on
   them; where not even those fit, the strip under the bar is back, for that window. They never push the
   clock out: the room is measured without them, so the bar does not change from page to page. A phone
   keeps the strip, a finger tall.
3. **The two yellows** come from the warning's colour, not from tokens of their own: the language button is
   it taken down one step, the bell two (each 1.8 to 1 from the last, the measure of 13.26), so a theme that
   changes the badge changes all three. The icon on each is black or white, whichever reads better.
4. **The bell** is the deep yellow with a number while a notice waits that has not been opened, else the
   bar's own near-black, a thin line of the yellow keeping its shape. Pressed, it opens the chat at the
   Notices, in the box or, on the Chat page, in the page; pressed again it closes them, or goes back. This
   keeps his choice of 2026-12-18 ("I think the bell should just open chat. Notifications can be a channel
   in the chat", 13.17): no panel of its own came back.
5. **The number is said once.** With the corners it is the bell's; the chat button keeps its dot for a
   conversation unread. With the other top bars, and on a phone, the chat button has both, as before.
6. **The language button** left System's column, so it is not there twice. In the two rows and on the Menu
   page it stands where it stood.
7. **On the website** the chat of a page is not connected until the chat was opened in it, so the bell can
   only light once it was. A notice that comes while the box is closed waits on the bell (it was counted as
   seen when the box had been closed on the Notices). For a visitor, whose chat has no Notices, the bell
   opens and closes the box, and the page in it is alone there, without a top bar of its own.

Code: `src/gui/pages/menu/parts_strip.rs` (`draw_in_bar`, `tabs`, `tab`, `in_bar`),
`src/gui/pages/menu/bell.rs`, `src/gui/pages/menu/language_button.rs` (`At::Band`),
`src/gui/pages/menu/corners.rs` (`TopRightBands`, `paint_icon_band`), `src/gui/pages/menu/bar.rs`
(`corners_bar`), `src/gui/chat_box.rs` (`press_bell`, `notices_show`, `counted`),
`src/gui/theme/realm_shades.rs` (`warning_steps`); `web/shared/shell.js` (`navPartsPlace`,
`navCornersTop`, `chatPressBell`), `web/shared/theme-values.js` (`warningCss`), `web/chat/chat-notify.js`
(`noticesShown`). Checked against the code 2026-12-23.

Tests: `parts_strip_tests.rs`, `bell_tests.rs`, `language_button_tests.rs`, `corners_tests.rs`,
`realm_shades_tests.rs`; `scripts/tests/top-bar-web.test.js` (a browser), `corners-web.test.js`,
`corner-shades-web.test.js`, `chat-box-web.test.js`. Pictures: `corners_tabs`, `corners_tabs_dev`,
`corners_tabs_1280`, `corners_tabs_720`, `corners_tab_hint`, `corners_bell_hint`,
`toasts_beside_bell`.

### 13.29 The top left fades to the right (operator, 2026-12-23)

Of a picture of the bar's left end (Life, the clock, Back and Forward on black, Profile and Wallet):

> We should have this fade with red like the yellow of the top right corner.

There WIP, the language button and the bell are each a darker yellow than the one before (13.28). So from
Life's corner the red steps down to the right the same way, with nothing black between:

1. **The clock** keeps Life's own colour, the shade beside the corner (13.26).
2. **Back and Forward** are slanted bands like the clock's, joined to it and to each other, as wide as the
   bell's: Life's colour a fifth of the way to black, then two fifths. They are Life's on every page, so they
   do not change from one to the next. An arrow with nowhere to go sinks into its band and still says why.
3. **The tabs** follow Forward with no gap, in their own realm's colour, each a fifth darker than the one
   before, to four fifths at most: where there are more than two, they share that way in equal steps. The
   lines between them stay (13.28, his "diagnol border"), and the open one has its bright foot and the
   stronger ink. A page that stands alone ends at Forward.
4. **What is written** keeps the one ink that reads on Forward's band, the lightest ground a tab comes near,
   so it reads on every one; under the pointer a tab is lit above them all.

The yellows step 1.8 to 1 each; as many steps as here would be black after two, so these are smaller (1.4
to 1 with two tabs, still seen at a glance). Every number is a share of the realm's colour, so a theme that
changes it changes the whole run. The two rows and the phone's bar keep their square arrows.

Code: `src/gui/theme/realm_shades.rs` (`BACK`, `FORWARD`, `LAST`, `faded`, `tab`),
`src/gui/pages/menu/corners.rs` (`TopLeftBands`), `src/gui/pages/menu/bar.rs` (`arrow_band`),
`src/gui/pages/menu/parts_strip.rs` (`tab`); `web/shared/theme-values.js` (the same names),
`web/shared/shell.js` (`navTabFade`, `.hos-band-back`, `.hos-band-forward`, `.hos-bar-tabs`). Checked
against the code 2026-12-23.

Tests: `realm_shades_tests.rs` (`the_top_bar_fades_to_the_right_and_reads`), `corners_tests.rs`
(`the_top_left_fades_from_the_clock_to_the_last_tab`), `parts_strip_tests.rs`;
`scripts/tests/top-bar-web.test.js` (a browser), `corner-shades-web.test.js` (the two apps say the same
steps). Pictures: `corners_tabs`, `corners_tabs_dev`, `corners_hover_back`, `corners_tab_hint`.

### 13.30 A corner's icons stand on another shade than its word (operator, 2026-12-23)

Of a picture of Life's word and the column under it, one red since 13.26:

> I feel like the vertical section should be darker than the life button red.

And a few minutes later:

> The vertical steps don't have to be darker necessarily. Just different from the life button.

So the word reads as a button of its own and the column as what hangs from it. Drawn four ways on the real
page (as it was, a step darker, two steps darker, a step lighter), the step darker was chosen: the word
stands out, the icons read as well as before, and the open page's button, filled in the middle shade, is
marked more plainly (3.4 to 1 on the column). A step lighter comes near that fill, so the open page would
hardly show, and it makes the longest piece of the corner the loudest; two steps is nearly the page's black.

1. **The column is its corner's word two fifths of the way to black** (`RealmShades::column`), 1.4 to 1 from
   the word, the step from Back to Forward (13.29), in all four corners. The word keeps 13.26's deep shade.
2. **It follows the word's colour**; it is no colour of its own to choose, so the Theme page still has three a
   corner. A word of pure black has a column of pure black: the corner's edge runs between them and the page.
3. **An icon at rest** is in the ink that reads on the column; under the pointer a button is lit as the word
   is, and the open page's button and its bar are as they were (13.26).

Code: `src/gui/theme/realm_shades.rs` (`COLUMN`, `column`), `src/gui/pages/menu/corners.rs` (`column`),
`src/gui/pages/menu/realm_buttons.rs` (`face`); `web/shared/theme-values.js` (`COLUMN`),
`web/shared/shell.js` (`.hos-col`, `.hos-corner-page`). Checked against the code 2026-12-23.

Tests: `realm_shades_tests.rs` (`the_column_of_icons_stands_off_its_corners_word`), `corners_tests.rs`
(`each_corner_is_painted_in_its_shades`), `scripts/tests/corner-shades-web.test.js`. Pictures: `corners`,
`corners_tabs`, `corners_society`.

### 13.31 Developer mode off shortens every menu (2026-12-25, BUG-764)

Settings > Look and language > Developer mode has said since the two rows that turning it off gives a shorter menu.
Only the How-to page's list still asked it: the one row, the Menu page, the four corners and the title
screen, each drawn since, listed the Dev pages whatever it said.

1. **The file marks the developer's pages** (`developer` on a category or an item of
   `data/gui/navigation.json`): Dev, Testing, Performance, Planet Tuner, Claude, Journal and AI. A page
   added later gets the mark in the file, and no menu's code changes.
2. **One place asks the switch**: `navigation::menu()`, where every menu takes its pages. With it off the
   marked ones are left out, with no empty icon, group or category behind them.
3. **Bugs stays**, because people report problems there. In the rows it stands in Dev's place. **Cheats
   stays**: it has a switch of its own.
4. **Nothing is taken away.** A developer's page opens by its address, by a link and as the page the app
   starts on, and then has its corner, its tabs and its path (`Menu::whole`).
5. **On unless a person turns it off**, as before.
6. **The website** has no such switch and lists every page it has.

Code: `src/gui/navigation/developer.rs` (`show_developer`, `without`, `check`, and the tests),
`src/gui/navigation.rs` (`menu`, `Menu::whole`), `src/engine/frame_ui_run.rs` (told once a frame).
Checked against the code 2026-12-25.

### 13.32 Four slanted bands: the bell with two numbers, the language, the size, WIP (operator, 2026-12-25)

One evening's messages, each to a drawing of the corner:

> Let's add the UI scale button to the right of the language button at the to right to the left of wip.

> We can just show a percentage number or like scale 1.5x or something like that

> That works, what you showed

> Can we angle the percentage like WIP?

> Let's do the bell and language one too

Of the language's sign: "Let's go with the code like en". And of the bell:

> Then for the notification bell we can now have two numbers. One above and below which could symbolize
> different types of notifications? Real vs game? Or some other combo?

So, beside System, from the left: **the bell, the language, the size, WIP**.

1. **Four narrow bands, as wide as each other**, each as wide as a line of words lying along the slant needs
   (WIP's own measure, 13.13), and everything on them lies along it: the letters, the numbers and the bell
   itself, turned 45 degrees.
2. **Four yellows from the warning's color**: WIP the color itself, the size half a step darker, the language a
   step darker (as in 13.28), the bell the darkest while a notice waits and the bar's own near-black when none
   does, inside a line of the yellow between. The words on each are black or white, whichever reads better.
3. **The bell's two numbers.** Above it what comes from people and real life (direct messages, mentions,
   replies, contact requests, calls, organisations, tasks, reminders), in Life's pink; below it what comes from
   the game (Your home), in Play's green. Each is as light as it takes to read on both of the bell's grounds
   (4.5 to 1), and stands in the middle of what the slant leaves between the bell and the band's end, so its
   place tells them apart without the color. A zero is not drawn; past nine it says 9+.
   - **Which number a kind counts to is data**: `group` on its row in
     `data/notifications/notifications.json`, whose `groups` name the two, their color and their words. A new
     kind brings its own.
   - The hint and a screen reader say it in words: "Notices: 3 from people, 2 from the game". The Notices in
     the chat stand under the same two headings.
   - The chat button keeps its dot for a conversation unread (13.28). The other top bars and a phone keep one
     number on the chat button, the two together.
4. **The language** shows its short name, `meta.short` in its own file (EN, ES, 中文, FR, 日本語), else its code
   in capitals. Its name and hint say it whole, in the language's own word: "Language: English".
5. **The size** shows how large everything is, "150%", the setting of Settings > Look and language and the Theme page and
   no second one. A press opens a small panel under it: minus, the number, plus, and the sizes of `sizes` in
   `data/gui/navigation.json` (100, 125, 150 and 200%), each shown as "Aa" at its own size.
   - **A change is seen at once, and nothing in the panel moves**: where it stands and how large it is are
     worked out in pixels as it opens and kept until it closes, while everything round it grows or shrinks.
   - **The way back is always there**: at 200% on the smallest window the panel is whole on the window (as much
     smaller as that takes) and every control in it can be pressed; on a phone each is a finger wide. Escape
     or a press outside closes it.
   - In the two rows both stand left of the button style, on a phone and with the one-row bar in the Menu page's
     header, which puts its title under them where the words are too large for one row.
6. **The website's text size is this percent too**, 100 to 200 in tens, of the browser's own text size
   (`sizePercent`; until this day a number of pixels, 10 to 55, on the website alone: the question BUG-225 left
   open). The website's bars keep their height; its pages grow.

Code: `src/gui/pages/menu/word_button.rs`, `size_button.rs`, `language_button.rs`, `bell.rs`, `wip_badge.rs`,
`corners.rs` (`TopRightBands`, `paint_along`, `paint_word_band`), `src/gui/theme/realm_shades.rs`
(`warning_steps`, `number_on`), `src/gui/font_size.rs`, `src/notifications/data.rs` (`group_of`),
`src/notifications/list.rs` (`unseen_by_group`), `src/gui/pages/chat/notices.rs`; `web/shared/shell.js`
(`navWordButton`, `navLanguageButton`, `navSizeButton`, `navSizePlace`, `chatPaint`), `web/shared/theme-values.js`
(`warningSteps`, `numberOn`), `web/shared/settings.js` (the `hos-size` event), `web/shared/notify-rules.js`
(`groupOf`), `web/chat/chat-notify.js`. Checked against the code 2026-12-25.

Tests: `size_button_tests.rs`, `bell_tests.rs`, `language_button_tests.rs`, `corners_tests.rs`,
`realm_shades_tests.rs`, `notices_tests.rs`; `scripts/tests/size-button-web.test.js` and `top-bar-web.test.js` (a
browser), `corners-web.test.js`, `corner-shades-web.test.js`, `chat-box-web.test.js`, `notify-list-web.test.js`.
Pictures: `corners`, `corners_size`, `corners_size_200`, `corners_size_rows`, `corners_size_phone`,
`corners_size_phone_200`, `corners_bell_hint`, `corners_language`.

### 13.33 A question mark that shows every button's name, and Download beside Play (operator, 2026-12-28)

The operator: "We need a button somewhere that makes all the buttons have their tooltips. In desktop it's tab
but, on web that doesn't work. It cycles individually." Then: "Hmm, tab cycles on the desktop too. We can add
the button to the top right menu to the south as a darker gray section in the vertical area instead of
horizontal or should we just fill that horizontal one with all the quick selects people would want?" The
vertical one was picked: the bar keeps only what changes by itself (the bell, the language, WIP). In both apps:

1. **The question mark ends System's column**, after More, on a part of it a step darker, the column's slanted
   end with it. On a low window the pages give way first; More and the question mark stay.
2. **An icon in a column** shows its line (13.25) in its own row: the name in bold, then what it does, on two
   rows of words at most, "…" after them. A line goes a third of the way into the window, in a narrow one up to
   460 points, leaving 260 in the middle for the bars' names.
3. **An icon in a bar** shows its name alone, its small picture before it so it is plain whose it is: in the bar
   where that is free, in the icons' order, else in rows past the bar's edge.
4. **An icon on the page** shows its name alone, under it, over it or beside it; where many stand close
   together the names go in rows, a thin line to each. One with no free place has none; resting on it still
   names it.
   Since issue 210 (2026-12-28: "Mute room" nine times over Chat's rooms): a name several icons have shows once,
   at the first in sight with a place, after the names only one icon has; a name goes over empty page rather than
   over words where it can; and a button that shows only under the pointer (a room's bell, on the website) shows
   while its name does. An icon that a column's line lies over is named too where a place near is free, its thin
   line coming from under the column's.
5. **What shows its own word needs nothing**, and no name covers a button or another name.
6. **The buttons still work**, and a press anywhere takes the names away, as do the question mark again, Escape
   and going to another page. Nothing is kept. They show with hints off too: whoever presses it asks.
7. **The key is ?** (Shift and /): `show_names` in `data/keybinds.toml`, "show-names" in
   `data/keybindings/web.json`. While words are being typed it types. Tab still goes from button to button, for
   people without a mouse.
   One key does one thing (issue 212, 2026-12-28: on the website ? opened the names and the page's help): the help's
   key there is F1, as in the app, "page-help" in the same file. A key does what its button does, so opening one
   closes the other, and one Escape closes whatever is open.
8. **A phone and a narrow window (768 wide and under) have none**: the one-row bar and its Menu show their words.

**The website's door is Download** (the operator: "We should change that door to download with a text."): the
download icon and its word, as wide as the word needs. The app keeps its door: there it does go into the world.

Code: `src/gui/widgets/hint/every.rs`, `src/gui/widgets/hint.rs` (`paint_line`, `pictured`),
`src/gui/pages/menu/realm_buttons.rs` (`Slot::Names`), `src/gui/theme/realm_shades.rs` (`end`);
`web/shared/every-name.js` (loaded on the first press), `web/shared/shell.js` (`navColumn`, `navEveryName`).
Tests: `src/gui/pages/menu/corners_every_name_tests.rs`, `scripts/tests/corners-layout-web.test.js` 5.
Checked against the code 2026-12-28.

### 13.34 The question mark calls for the eye, and the sky goes on into the bars (operator, 2026-12-28; built the same day)

> Let's make the question mark for revealing all the button logos the animated rgb effect like the channeling.

> Maybe we should also include text below it? Like "help"?

> Those black bars shouldn't be there. That area should be space/stars.

Checked against the code 2026-12-28: `src/gui/pages/menu/realm_buttons.rs` (`Ground::Calling`, `face`, `under`), `src/gui/pages/menu/corners.rs`
(`column`, `lit_word`), `web/shared/shell.js` (`.hos-corner-names`, `.hos-corner-under`, `hosSpacePane`, `.hos-corners-ground`), `web/shared/ground.js`.

- **The moving colours:** the question mark's icon and a ring round it take the menu's channeling colour, the one the lit corner's word has, always
  readable on its part of the column. Under the pointer, the keyboard, or while the names show, it is a button like the others. With animations or
  the changing colours off, the ring stays and holds still.
- **"Help" under it** where the icons stand alone and a button is tall enough for both (about 40 points); lower, it is the icon alone. The word is the
  Menu's own (`menu.help`), so every language that had it has it here.
- **The website's bars** between the corners were filled with the page's black, because they cover what of the page has scrolled under them. They now
  hold a second pane of the same sky, on the same drift and scroll, so it goes on from the page with no seam. With the sky off, in the light theme or
  in high contrast they are the page's colour as before. The app has laid a chosen background under its bars since the Theme page's grounds.

### 13.35 Life is the sunflower ship, Play the helmet (operator, 2026-12-28)

The operator: "Can we set the life button to be a screenshot of the mothership straight on like the sunflower using max
graphics while facing the sun so it's brightly illuminated? Then we have that project universe R&D logo idea for an icon
for the game instead of the controller." In both apps:

1. **Life's corner shows a small picture in its own colours**, `data/gui/icons/sunflower-ship.webp`, cut round and as large
   as the triangle holds (28 points of its 48), in the very corner. It stands wherever Life's own icon does: the corner, the
   Menu page, a phone's Menu. It is a photograph from the game: the ship straight on in full
   sun, its solar sails open (2026-12-28; the first was cut from a drawing of the sails).
2. **Play's corner shows the seal** of the operator's Project Universe, `data/gui/icons/helmet-seal.webp`, a picture as
   large and as near the corner as Life's: a black disc in a thin orange ring, and the white helmet with its face, drawn
   for 28 points (thicker lines, a bolder face, one ring for the ear piece, no words, which are only noise so small). Its
   drawing is `assets/brand/project-universe/helmet-seal.svg`. The helmet in thin lines, tried first the same day, was
   too small to tell what it was; `helmet.svg` stays among the icons for a place that wants one colour. The Avatar page
   keeps the controller.
3. **Any icon can be a picture**: a `.webp` or `.png` in `data/gui/icons/` goes before a drawing of the same name, square,
   192 pixels or more, under about 40 KB. The app shows a new file at once; for the website run `node scripts/gen-icons.js`
   when a name or an ending is new. The site publishes the folder (`scripts/sync-web-root.sh`).

Code: `src/gui/widgets/icons/pictures.rs` (`is_picture`, `round_picture`), `src/gui/pages/menu/corners.rs` (`ROUND_SHARE`; `ROUND_ROOM` since 13.40),
`scripts/gen-icons.js` (`picture`), `web/shared/shell.js` (`navIcon`, `.hos-i-picture`). Tests:
`a_picture_is_shown_round_in_its_own_colours`, `scripts/tests/web-root-retired.test.js`. Checked against the code 2026-12-28.

### 13.36 Each name under its icon (operator, 2026-12-28)

The operator: "What would it look like to write the text title under the vertical gui button sections? Like profile button
icon with profile text below it", and on the picture of it: "Yes, make it normal". In both apps, in all four columns:

1. **Each icon has its name centred under it.** A column is as wide as its longest name asks, at least a bar's 48 and at most
   `realms.names_width` (84 as shipped; on the website it grows with the text size). The page starts where the column ends.
   Since 2026-12-31 both sides are as wide as the wider one: each had its own width before, so the page stood off the
   middle of the window as soon as one side's longest name was shorter ("Votes" in place of "Governance" moved it 5).
   A name too long for that is shown whole all the same, never with dots: one of several words on two rows, broken between
   words, where the button is tall enough for both (44; Spanish "Planos de casa"); else, and a single long word, on one row
   drawn a little smaller ("Organizaciones" at 10 points instead of 12). The button to Organisations says **Orgs** (the
   operator: "We could do Orgs for short?"), its hint the full word first; the page keeps its full title.
2. **On a lower window** the buttons stand less tall, all alike, down to 29 points (an icon of 15 over a name at 11 points);
   then the columns' slanted ends get shorter, from 48 down to 12. Where not even that leaves room for every page, all four
   columns show their icons alone, as in 13.25. No name is ever cut.

   | Window | What it shows |
   |---|---|
   | 948 tall and more (1920 x 1080, 2560 x 1440, half the TV at 1280 x 1290) | names, buttons 44 tall |
   | 1536 x 730 | names, buttons 31 tall |
   | 1366 x 650 | names, buttons 29 tall, slanted ends 26 |
   | 621 tall | names, the slanted ends at their shortest |
   | 620 tall and less | icons alone |
   | narrower than 1000 (`realms.names_from`: half of a 1920 screen) | icons alone, the room is the page's |

   On the website with the text twice as large, 1920 x 1080 has the names and 1536 x 730 the icons. On a touch screen every
   button keeps a finger's 44, which has room for its name, and the last place is More as before.
3. **One choice for every bar.** "Button style" (Icon and text, Icon only, Text only) sets the bars and the columns
   together, icon and text unless chosen (the operator: "Let's default to text+icons for me and new users"); the corners'
   own choice (13.23 item 4, `corner_display_mode`) is gone. Its hint says that a small window shows the pictures alone.
4. **The line beside a button** (under the pointer, and every line at once from the question mark) says only what the button
   does where its name stands on it. The question mark keeps its colours and "Help" under it, clear of its frame, and its
   line says its name.
5. **Phones are unchanged.**

Code: `src/gui/pages/menu/realm_buttons.rs` (`Show`, `named`, `named_least`, `under_width`, `word_under`, `two_rows`),
`src/gui/pages/menu/corners.rs` (`work_out`, `Layout::slant`), `src/gui/widgets/hint/every.rs` (`finish`), `web/shared/shell.js`
(`navNamed`, `navLayoutCorners`, `navUnderFit`), `web/shared/every-name.js`, `data/gui/navigation.json` (`names_width`). Tests:
`the_names_ask_for_lower_buttons_then_shorter_ends`, `each_name_stands_under_its_icon_whole`, `scripts/tests/corners-web.test.js`,
`scripts/tests/corners-layout-web.test.js` (8). Checked against the code 2026-12-28.

### 13.37 The 3D world gets ready in Play's corner (operator, 2026-12-29; built the same day)

"Can we make this preparing 3D world gui in the center of the screen part of the green menu at the bottom left?" While Play
waits for the 3D world, a band in Play's dark green stands after the door's along the bottom of the window
(`src/gui/pages/menu/prep_band.rs`): what is getting ready, a bar, the step under way in words, and "Stay on the pages". The
page behind it is no longer covered. The band is as wide as the longest step's words from the first step on, so its button
stands still; in a narrow window or with large text the title goes first, then the step's words are cut with an ellipsis.
Where the corners do not show, `src/engine/world_prep.rs` still draws its card in the middle.

### 13.38 The bottom right corner is the chat button (operator, 2026-12-24; built on main 2026-12-31)

> What if we make the only button on the bottom right the chat button? Then the single tooltip would fit
> cleanly. How much would that right vertical menu grow?

It does not grow: Society's corner opened Humanity, which has its icon in the column already.

1. **The corner says Chat**, with the chat's icon in its triangle, in Society's colours, and nothing stands on its
   slanted end. A press opens the chat box over the page and closes it again; on the Chat page it goes back. The
   key (Alt+C) presses it as before.
2. **It is lit while the box is open or the Chat page shows**, not for being on one of Society's pages: those are
   marked by their icon in the column and by the blue at the window's edges.
3. **A conversation unread puts the dot at its word.** The numbers of notices stay the bell's (13.32).
4. **Society keeps its name** where its pages are listed: the title screen (whose heading opens Humanity), a
   phone's Menu and the tables of contents. With the words set slanted there are no columns, so there the corner
   opens Society's table of contents, Chat in it.

It is one line of data/gui/navigation.json: `"chat_corner": true` on the realm.

Code: `src/gui/pages/menu/realm_buttons.rs` (`is_chat`), `src/gui/pages/menu/corners.rs` (`corner`, `word`, `Face`),
`src/gui/chat_box.rs` (`shown`, `button`), `src/gui/widgets/chat_button.rs` (`paint_dot`); `web/shared/shell.js`
(`chatButtonEl` 'corner', `navCornerParts`). The chat band of 13.12 and 13.17 is gone. Tests: `corners_tests.rs`
(`the_bottom_right_corner_is_the_chat_button`), `scripts/tests/chat-box-web.test.js`, `scripts/tests/corners-web.test.js`.

### 13.39 The title screen heads System's list (2026-12-31)

The operator could not find the way back to the title screen: it was in no menu, on purpose (section 3). It is now the first
row of System's table of contents, which **More** opens, above every group; on the website the same place has the front page.
It takes no icon in the column. In data/gui/navigation.json a realm's `first` names such pages: ids of `outside` entries,
each shown where it exists, and the realm's own `page` where its corner is that page's one button (13.42). Code: `src/gui/navigation.rs` (`Realm::first`), `src/gui/pages/menu/mod.rs`
(`realm_chapters`), `scripts/gen-navigation.js`, `web/pages/menu-app.js`. Test: `corners_tests.rs`
(`systems_list_opens_with_the_title_screen`).

### 13.40 The pages larger and evenly spread, and the round pictures whole (operator, 2026-12-29 and 31)

The operator, looking at the Game corner on the TV: "The game menu still needs work." The names were small for a screen 4
feet away, the pages crowded against the corner's bar under a tall empty slant, and the corner's picture was cut off at the
window's edge. In both apps, in all four columns:

1. **Larger on a large screen.** With the names shown a button stands 44 tall in a window about 1,300 points wide and grows
   with it (3 in 100 of the width) up to `realms.icon_height`, 60 as shipped, which the operator's TV gives; its icon, its name
   and the widest a column may be grow as much. At 1920 by 1080 the height allows 53. A smaller window looks as before, and
   so do the icons alone.
2. **Evenly spread.** The first page stands a seventh of a button off its corner's bar, as clear as the names are of the next
   icon, and a column's slanted end is 24 long instead of 48, so nothing is left empty above the last page. Buttons less than
   40 tall keep to the bar.
3. **Life's and Game's round pictures stand whole**, 4 points off the window's edges and the bar's inner side, in place of the
   corner's bright triangle. System and Chat keep the triangle with their icon.

Code: `src/gui/pages/menu/realm_buttons.rs` (`named`, `named_most`, `larger`), `src/gui/pages/menu/corners.rs` (`work_out`,
`is_round`, `ROUND_ROOM`), `web/shared/shell.js` (`navNamed`, `navLayoutCorners`, `--hos-air`). Tests, with the same numbers on
both sides: `corners_tests.rs`, `scripts/tests/corners-web.test.js`, `scripts/tests/corners-layout-web.test.js`.

### 13.41 A page with four corners of its own (operator, 2026-12-30)

"We could add a four corner like menu to this page too for separating areas of concern and making full use of our available
GUI state", of Edit look. A page that has the whole window to itself may stand its own four groups in the corners where the
app's four are away: `corners.rs` `PageCorner` and `page_corner`, the same button, colors, hint and keys as a realm's, lit while
its panel is open. Edit look is the first (docs/design/play-characters.md, "Edit look in four corners"); the website has no such
page. Tests: `src/gui/pages/showroom/edit_tests.rs`.

### 13.42 The Game corner opens the Game page (2026-12-31)

The operator, 2026-12-29: "Yeah, Play just takes me to the avatar page." The corner now opens the Game page, every place a
person can play in ([top-menu-and-game-pages.md](top-menu-and-game-pages.md) section 12), and its column holds Avatar, Home,
Workshop and Colony, Avatar nearest the corner. The page has no icon of its own there, because the corner says Game already
(13.18): a realm's `first` in data/gui/navigation.json names it, its `page`, so the table of contents opens with it and the
corner is lit on it. The Worlds and Servers pages planned for this row went: the Game page holds both. In the rows and on a phone
Game is the category and Avatar its first page. Code: `src/gui/navigation.rs` (`NavRealm::corner_page`), `web/shared/shell.js`
(`navCornerPage`), `scripts/gen-navigation.js`. Tests: `navigation_tests.rs`, `corners_tests.rs`, `scripts/tests/corners-web.test.js`.

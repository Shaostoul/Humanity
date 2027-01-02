# Chat layout: web view rebuilt to mirror native (sync backbone)

> **Status:** first written 2026-05-26 as the build spec for rebuilding the web chat view to mirror
> the native app 1:1. **Checked against the code 2026-12-11:** the rebuild stopped part way. The
> message row, the timestamp pill, its popup and the message menu became view modules in
> `web/chat/view/`; the rails, the modals, `view/constants.js` and `view/chat-view.css` never did
> (as [web-native-parity.md](web-native-parity.md) already records). The component map below now
> gives each native function's real file and line, and points at the web file that draws the same
> thing today; the planned same-named module is kept only where it exists. The phone layout and
> finding people (from "The phone layout" on) are current. **Checked against the code 2026-12-19:**
> the website's two rails, their headings, rows, counts, the member list, the header's buttons and
> the composer's buttons now draw as the desktop's (rung 2 of "The website looks like the app",
> [web-native-parity.md](web-native-parity.md), which lists each and what still differs).
>
> The original directive, as written: rebuild the web chat **view** from scratch to mirror the
> native app 1:1, **keep the proven JS engine**, and make ongoing sync *mechanical* (one web module
> per native draw-function, same names). Live chat is non-precious during the rebuild (no users),
> we can break + swap in place.

## Principle

**Native (egui, Rust) is canonical. The web view mirrors it.** They do NOT
share code, web is JS/DOM, native is Rust/egui. They stay consistent via:
the shared **relay + wire protocol**, the **crypto spec** (KAT-locked), the
shared **theme tokens** (`theme.ron` → `theme.css`), and *this map*.

Web stays **DOM-based** (never canvas): keeps screen-reader accessibility,
text selection, keyboard nav, and the rebuild is the moment to make those
*better* (semantic HTML + ARIA), serving the TIER 3 accessibility mandate.

## Engine ↔ View boundary (the clean line)

The web chat splits into two layers. Today they're tangled in `app.js`; the
rebuild draws the line cleanly.

- **Engine (KEEP, view-agnostic JS):** WebSocket client + protocol, state,
  Dilithium/Kyber crypto (`crypto.js`/`pq.js`), DM E2EE, **WebRTC** voice/
  video/streaming (`chat-voice*.js`), reactions/threads/search/pins data.
  The engine never touches the DOM directly after the rebuild.
- **View (REBUILD, `web/chat/view/*`):** pure rendering. Subscribes to
  engine events, calls engine actions. No protocol/crypto logic.
- **Boundary = the existing event bus** (`web/shared/events.js`,
  `hos.on/off/emit`). Engine emits (`chat:message`, `chat:peers`,
  `chat:channel`, `chat:reactions`…); view listens + renders. View calls
  engine actions (`engine.send`, `engine.react`, `engine.switchChannel`…).
  No WS handler ever calls a render function directly again.

## Native → web component map (1:1, same names)

The plan was that each native `draw_*` becomes a web `view/*` module of the matching name. As
built (checked 2026-12-11), only the message row and its pill, popup and menu did; for the rest the
"Web today" column names the older chat script that draws the same thing, where to start looking
rather than a 1:1 twin. Native paths are under `src/gui/`; web paths under `web/chat/`.

| Native fn (file:line) | Web today | Renders |
|---|---|---|
| `draw_left_panel` (`pages/chat/left_panel.rs:52`) | `chat-ui.js` (the rails and their locks) | left rail container |
| `draw_scratchpad_row` (`left_panel.rs:248`) | `chat-ui.js` | `# scratchpad` top row |
| `draw_dm_section` (`left_panel.rs:304`) | `chat-dms.js` (`renderDmList`) | DMs (red) |
| `draw_groups_section` (`left_panel.rs:602`) | `chat-groups-p2p.js` | Groups (green) |
| `draw_servers_section` (`left_panel.rs:894`) | `chat-ui.js` (`renderServerList`) | Servers (blue) → channels/voice |
| `draw_center_panel` (`pages/chat.rs:453`) | `chat-messages.js`, `index.html`'s layout | header + message list + composer |
| `message_row` (`widgets/row.rs:53`) | `view/messageRow.js` | one message row |
| `paint_avatar` (`widgets/row.rs:494`) | `view/messageRow.js` | 32px gutter avatar |
| `paint_timestamp_pill` (`pages/chat.rs:2186`) | `view/timestampPill.js`, `view/pillPopup.js` | `HH:MM Þ` + inline reactions, and its popup |
| the message menu | `view/messageMenu.js` | Copy, Quote / reply, Report, Block |
| `widgets::role_badge` (`widgets/role_badge.rs`) | `roleBadgeOf` in `chat-ui.js` (`.role-badge.role-*`, styled in `sidebar.css`) | role badges, the owner's too: a letter, and what it means under the pointer |
| `draw_right_panel` (`pages/chat/right_panel.rs:24`) | `index.html`'s `#right-sidebar` | right rail container |
| `draw_friends_section` (`right_panel.rs:210`) | `chat-people.js` (the People list: this server, then friends, then everyone else) | Friends (collapsible) |
| `draw_members_section` (`right_panel.rs`) | `chat-voice-rooms.js` (`renderUnifiedRightSidebar`, into `#peer-list`), from `chat-members.js` | Members (collapsible): the count is all of the server's, the rows a hundred at a time |
| `draw_user_row` (`right_panel.rs`) | `chat-voice-rooms.js` (`userRow`); clicks in `chat-ui.js` (`openMemberMenu`) | one friend/member row |
| `draw_panel_lock_button` (`pages/chat.rs:1685`) | `chat-ui.js` (`togglePanelLock`) | rail lock toggle |
| `pinned_text::draw` (`pages/chat/pinned_text.rs`) | `pinned-text.js` | the text pinned at a room's top (chat-channels.md section 8) |
| `draw_pins_modal` (`pages/chat/modals.rs:47`) | `chat-messages.js` / `chat-ui.js` | pinned messages |
| `search_dialog::draw` (`pages/chat/search_dialog.rs`) | `chat-local-search.js` + the search bar in `chat-ui.js` | message search: on this device, or a room on its server (2026-12-08) |
| `draw_user_modal` (`pages/chat/modals.rs:153`) | `chat-profile.js` (`showViewProfileCard`) | user profile/context |
| `draw_add_server_modal` (`modals.rs:495`) | `chat-ui.js` / `chat-social.js` | |
| `draw_edit_channel_modal` (`modals.rs:597`) | not located | |
| `draw_create_group_modal` (`modals.rs:781`) | `chat-groups-p2p.js` | |
| `draw_join_group_modal` (`modals.rs:925`) | `chat-groups-p2p.js` | |
| `draw_help_modal` (`modals.rs:1078`) | the shared help modal in `web/shared/shell.js` | |

Gone since the map was written: `draw_create_channel_modal` (deleted v0.848.0, channels are made in
Server Settings; docs/UI-AUDIT.md), `draw_unencrypted_dm_modal` (no such function now; an orphaned
doc comment remains in `pages/chat/modals.rs` near line 1199). `compute_pill_width`
(`pages/chat.rs:2115`) has no web twin: CSS sizes the pill.

## Each person's own color (built 2026-12-25)

The operator, with a picture of #global: "I feel like we should make the user names different color
from the text. Even the unverified/verified."

- **Whose color.** A hue from 0 to 359, worked out from the person's key by way of their id
  (`crates/humanity-protocol/src/did.rs` `hue_of`; website `web/shared/person-color.js`), because the
  id is all a server's list of members gives. So somebody has one color in the messages, the list and
  the desktop app; a new name keeps it; and somebody who takes a name that looks like another's has
  another color. It helps the eye and proves nothing: there are 360 of them. Until then the app took a
  picture's color from the name and the website from the key's first bytes, so the two disagreed.
- **Where.** On the picture and the name: messages, replies and the reply being written, threads,
  pins, direct messages, search results, the people list, the game's chat feed and Studio's. Verified or
  not makes no difference. A bot, the app's own lines and the server's keep the words' ink; somebody
  offline is as light and nearly gray; somebody blocked is muted. A line from another server comes
  under that server's key, so it goes by that and the name on it. A visitor on `/chat/read` is given
  no keys (`src/relay/chat_access.rs` `for_visitors`), so there a color goes by the name's letters and
  is not the one the chat itself shows.
- **How it is drawn is the theme's.** `person_strength` and `person_light` in `data/gui/theme.ron`, two
  sliders on the Theme page (Colors, People's names and pictures). A picture is exactly that light; a
  name starts there and goes lighter on a dark page, or darker on a light one, until every hue reads at
  WCAG's 4.5 to 1 on everything a name stands on (`src/gui/theme/people.rs`; website
  `web/shared/theme-values.js` `people`, which writes `--person-name-light`). OKLCH, so that no hue
  looks louder than another.
- **Held in step** by `scripts/tests/fixtures/person-colors-v1.json`, which both apps' tests read; each
  side also checks all 360 hues in every ready-made theme.
- **The badge of a role** (a verified person's V among them) stands after the name on a person's first
  line in the desktop app too, as in the people list and on the website. The small check beside the time
  is something else, the sent mark (`chat-data-saving.md` section 3).

Web MAY render richer visuals where the DOM beats egui (real identicons,
emoji pictures, inline video, link previews), but must NOT diverge in **structure,
order, or behavior**. egui's constraints define the shape.

## Sync rules

1. **Same names**, a native `draw_x` has exactly one `view/x` (or `x()`).
   Native changes → open the same-named web file. No searching.
2. **Tokens only**, colors/spacing/radii/fonts from `theme.css` vars
   (generated from `theme.ron`). No literals in the rebuilt CSS.
3. **Shared layout constants**, `view/constants.js` holds the few structural
   numbers native hardcodes (avatar 32px, userbox gap 8px, pill radius 9px)
   so they can't drift. Mirror of `row.rs` consts.
4. **One CSS file for the rebuilt view**, `view/chat-view.css`, organized in
   the same section order as this table. Retire the patched
   `messages.css`/`sidebar.css`/`style.css` as sections migrate.

(Checked 2026-12-11: rules 3 and 4 were never built. Neither `view/constants.js` nor
`view/chat-view.css` exists; the chat's styles are `base.css`, `layout.css`, `messages.css`,
`sidebar.css`, `modals.css`, `inputs.css`, `people.css`, `phone.css` and `voice.css` in `web/chat/`.)

## Build order (rebuild in place; break freely)

1. **Scaffold**, clean semantic `index.html` (header / leftRail / center /
   rightRail / composer landmarks + ARIA) + `view/constants.js` +
   `view/chat-view.css` skeleton + the event-bus boundary.
2. **Engine extraction**, draw the line in `app.js`: keep logic, route all
   rendering through emitted events; delete inline DOM-render calls.
3. **centerPanel + messageRow + timestampPill**, the main surface.
4. **leftRail** (scratchpad/DMs/groups/servers).
5. **rightRail** (friends/members).
6. **composer + header**.
7. **modals** (pins/search/user/…).
8. **Sweep**, delete the old patched view files + dead CSS; verify against
   native screenshot.

Each step is screenshot-verified by the operator (UI is judged on a real
build). Accessibility (ARIA roles, labels, keyboard, focus) is built in per
component, not bolted on after.

## The phone layout (planned 2026-11-23; built 2026-11-27)

The operator, 2026-11-23, on his OnePlus 9 Pro (412 x 915 points) with v0.1571.0: "the chat page
UI needs work ... the go live and open studio buttons could be hidden in the studio page instead
of also being in the chat page." The first cleanups shipped the same day (Go Live and Open Studio
left the page, the room's description stops before Copy link, every window fits the phone:
`chat/phone_tests.rs`, `widgets/window_fit.rs`). This section is the whole of the phone pass, so
the rungs below are pieces of one layout, not separate patches. Native egui first
(`chat/phone.rs` owns the phone's Chat), the website mirrors it under its phone width.

The top bar above these rows is itself being redesigned for phones (a Menu button, a breadcrumb,
the bell; planned 2026-11-23 in `docs/design/navigation-redesign.md`). Built 2026-11-23: Chat opens
on a conversation, the rooms list has Close and a tap on the selected room closes it, and no "?" on
a phone.

### What a phone showed on 2026-11-23, top to bottom

| Row | Height (points) | What |
|---|---|---|
| Status bar | about 24 | Android's (the visible area starts under it) |
| Primary menu row | 48 | the categories, More, the Aa switch, the bell, help |
| Secondary menu row | 40 | Chat's tabs and a second More |
| Server strip | about 36 | the server's name, Connected, Switch |
| Rooms back row | about 52 | the Rooms button (a 44-point touch target and its margin) |
| Room header | about 44 | `# room`, its description, Copy link |
| Messages | what is left | |
| Message box row | about 52 | the box, search, pins, help, Attach, Send |
| Warning strip | about 28 | the unfinished-software warning |
| Navigation bar | about 48 | Android's |

Above the messages that is about 220 points of the 843 the bars leave, a quarter, with the menu's
More twice (once in each row) and the message box sharing its row with five buttons.

### The target

1. **One compact header row** on a phone: the Rooms arrow, then the server and room as one line
   ("server / # room", cut short with an ellipsis), the room's description folded under it in the
   small style (one line, cut short, the whole of it in the room's information on a tap), and one
   menu button at the right holding Copy link, Switch server, the room's information and its
   notification setting. The server strip and the Rooms back row fold into it on a phone; a desktop
   keeps them as they are. (**Checked against the code 2027-01-01:** the app shows this one-column
   layout in a computer's window under 720 points wide too, `phone::one_column`.)
2. **No duplicate More.** On a phone the secondary row's More and the primary row's More are one:
   the primary row keeps its More, the secondary row shows only the tabs that fit and scrolls
   sideways for the rest (the egui ScrollArea the page's tab rows already use), or folds into the
   primary row's More when a page has one tab.
3. **The message box on its own full-width row.** The box takes the whole width, growing upward as
   today (`chat/composer.rs`); under it one row of Attach, one menu button (search, pins, the
   slash-command help) and Send. The menu's items keep their hints by key. The chat box on a
   computer's pages (2026-12-18, navigation-redesign.md 13.17) takes the same stacked bar when it
   leaves the box under 200 points beside its tools (`composer.rs` `BOX_TEXT_MIN`; checked against
   the code 2026-12-18).
4. **At most a fifth of the screen above the messages.** On the operator's phone that is 168 of
   843 points: the two menu rows (88) and the compact header (about 64 with its description line)
   come to about 152. A test lays the page out at 412 x 915 with the bars and holds the rows above
   the message list to a fifth of the visible height, and the message box row under the list to a
   tenth.
5. **The keyboard.** With the keyboard up (about 343 points on that phone) the menu rows stay, the
   header shrinks to its one line, and the list keeps at least four lines of messages above the
   box (`gui/visible_area.rs` already gives the page only the area above the keyboard).

### Rungs, each built, tested at 412 x 915 and seen in a snapshot

1. The compact header (server strip and Rooms row folded in on a phone), its menu.
2. The message box row and its menu.
3. One More.
4. The fifth-of-the-screen test over the whole page, with and without the keyboard.
5. The website: the same rows under its phone width (`web/chat/`, the chat's CSS media query at
   600 px), held by a web test of the same fraction.

What it costs: nothing per frame beyond today's (the rows are the same widgets, fewer of them); no
new data shapes (the menus list existing actions; a room's information is what the room already
carries); no network change.

### Built (2026-11-27)

The operator, 2026-11-27: "We still want to work on the phone since we need it to be usable to have
people test it for us." The navigation redesign (the top bar's Menu button and breadcrumb) is on
hold, so the top bar keeps its two rows and the rows below it changed, as the list above says.

| | Before | After |
|---|---|---|
| Rows above the messages, upright (843 points visible; measured from what egui drew) | 257 | 137 |
| The input bar under them | 166 (and 4 points past the right edge) | 83.5 |
| The website's rows above the messages (412 x 843 CSS pixels, headless Chrome) | 209 | 86 |

- **One header row** (`chat/phone_header.rs`): the Rooms arrow, "server / # room" after the server
  strip's connection dot, the description under it (one line, cut short; gone while the keyboard
  is up), and the room menu: Copy link, Switch server (the strip's own list,
  `server_strip::draw_folded`), About this room (the whole description, the server, who can read
  and post; a Commons room's holds its description and the servers that carry it, BUG-565), Mute room and Notify me about. A direct message's menu holds Report, Block and Mute
  conversation; a group's, Copy invite. A tap on the title opens About this room. The server strip
  is not drawn on a phone's Chat (`server_strip::shown_on`).
- **One More** (`pages/escape_menu.rs`): on a phone the second row shows its tabs from its left
  edge and slides sideways for any that do not fit; the primary row's More is the only one.
- **The box on its own row** (`chat/composer.rs`, `chat/composer_tools.rs`): the box takes the
  bar's whole width; one row under it holds Attach, the message tools (search, the pins, the
  commands' help, each with its hint) and Send, with who can read the room between them (the line
  that stands above the box on a desktop).
- **The keyboard**: upright, the menus stay, the header keeps its row without the description,
  and the list keeps 131.5 points of messages (four lines are about 114).
- **Turned (landscape)**: the same rows across the width. With the keyboard up the screen is too
  short for the menus, the header, the box, the warning and four lines together (about 188 points
  tall with a 200-point keyboard), so while the keyboard is up there the conversation takes the
  screen (`chat::typing_on_short_screen`: the app's frame leaves out the top menu and the bottom
  strip, the page its header, and the box shares one row with Attach, the tools and Send, the
  screen being wide) and they come back when the keyboard goes down. A fifth of a turned
  phone's 388 points is 78, less than the top menu's two rows alone (89), so a fifth cannot hold
  turned while those rows stay; the turned test holds four lines of messages and one header row
  instead. The navigation redesign's one-row top bar is what would bring a turned phone to a fifth.
- **The website** under 640 px (`web/chat/phone.css`, `web/chat/chat-phone.js`): the page's own
  header row and the server strip fold into the room bar (the same arrow, title, description and
  menu, the menu holding the room header's own buttons plus Switch server, About this room, the
  notification sounds, the people and the account); the box on its own row with Attach, the message
  tools (search, pins, the commands' help, the quick actions) and Send under it.
- Tests: `chat/phone_layout_tests.rs` (the whole page at the operator's phone size upright and
  turned, keyboard up and down, measured from what egui drew), `chat/phone_tests.rs`,
  `scripts/tests/chat-phone-web.test.js`; snapshots `chat_phone`, `chat_phone_rooms`,
  `chat_phone_menu`, `chat_phone_keyboard`, `chat_phone_landscape`, `chat_phone_landscape_keyboard`.

## Finding and adding people (built 2026-11-30)

Gap C6 of the village pilot (docs/design/mobile-pilot.md): people who meet face to face must find
each other and connect in one or two taps on a cheap phone, in both apps. Before, a phone's chat
showed no people at all, the only QR code moved your own identity to another device, a stranger's
card offered Follow (which their gate refuses on the safe default) before Send request, and a group
invited by a ticket to copy and paste.

- **People on a phone** (`chat/people.rs`; web `web/chat/chat-people.js`): a People button in the
  header row, between the title and the menu (`chat/phone_header.rs`; web `#room-bar-people`),
  opens a list in place of the conversation, as the Rooms arrow does. Who is here first (the open
  group's members, the open conversation's other person, or for a room whoever is online on this
  server now), then friends, then everyone else the server lists; each person once, yourself left
  out; a server that lists nobody says so. A search by name at the top (any case; eight or more
  hex characters match a key's start). Each row is a finger tall; a tap opens the person's card.
  On the website the list lies over the chat area, and on a short screen (a turned phone, or the
  keyboard up) it takes the whole screen so the search stays above the keyboard.
- **My code** (`people/my_code.rs`; web `openMyCode`): from the People list, the desktop's people
  column and the website's Account menu (where it replaced the JSON contact card, whose QR code was
  too dense for a phone's camera and which followed its sender without asking). A QR code and a
  link, `https://<this server>/add#<code>`, where the code is the person's did:hum identifier
  without its prefix (base58 of BLAKE3 of the Dilithium3 key's first 16 bytes, about 22
  characters). The whole key does not fit a QR code a phone reads (a test holds this); the server
  resolves the code (`/api/v2/did/did:hum:<code>`, any member). The code after `#` never reaches a
  server log. Format: `people/add_link.rs` and `web/shared/add-link.js`, held to one fixture
  (`scripts/tests/fixtures/add-link-v1.json`).
- **What it reveals, said plainly** beside the code: your name and public key (which the server
  already shows its members), never your messages; whoever opens it can only ask. **No "new link"
  button**: the code is the key's own, so a new one would need a code the server holds for each
  person (a table kept off the servers on purpose, and the link grants nothing to take back). What
  stops unwanted requests is Who can reach me (one button away, Settings > Safety) and Block.
- **The link opened**: a phone's camera app opens it. With the app installed, the app's link router
  opens the person's card on that server (`add_link::open_code`; the router entry is chatreach's).
  Without it, the website's `/add` page (`web/pages/add.html`, `add-app.js`) shows who it is and
  offers Add in the website chat (`/chat#add=<code>`, which opens the card) or Get the app. Both
  apps hold the key the server answers to the code before showing anyone.
- **Add on the card** (`people/card_actions.rs`; web `hosPeople.followHtml`/`wireCard`): for someone
  neither of you follows, Add sends the contact request (the request that carries only your name;
  asking counts as following them once the server took it), and the card then says Request sent.
  Nothing is sent until the tap, opened from a code or not. Follow back and Unfollow are as before.
  (The website card's Follow sent `{type:"follow"}`, which the relay stopped reading when follows
  left it on 2026-08-24: it did nothing.)
- **Invite to a group or room** on a friend's card: your groups and this server's rooms in a list.
  A group's invitation is its own 7-day ticket sent sealed in your conversation as
  `[[hum:group-invite:v1]]<ticket>`, drawn in both apps as the group's name and Join, never as the
  ticket (`people/group_invite.rs`; web `parseInvite`); Join joins on the receiver's tap. A room's
  is its link, which the app opens in place.
- Tests: `chat/people/tests.rs` (the search, each person once, the People button and the list at
  412 x 915, Add sending only on its tap on a recording client, the invitation's card),
  `people/add_link_tests.rs` (the fixture, the round trip, the QR size, the lookup holding the key
  to its code), `scripts/tests/add-link-web.test.js`, `scripts/tests/chat-people-web.test.js`. The
  phone sweeps: `chat_people` and `chat_my_code` in `src/gui/phone_path_tests.rs`, and
  `chat_people`, `chat_my_code` and `add_page` in `scripts/lib/phone-path.json`.

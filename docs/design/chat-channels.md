# The chat's channels: #global, #feedback, and #local as a channel row

**Status: built 2026-11-02** (sections 2 to 5), in three steps, each its own commit; a channel's own
longest line (section 3's last part) built 2026-12-21 (GitHub #85); the pinned texts, the keep times
and the ship's rooms (sections 8 to 10) built 2026-12-24. The chat access levels it
builds on are `docs/design/chat-access.md`.

## 1. Why, in the operator's words (2026-11-02)

> "What do you think about renaming #general chat to #global since were federating that channel.
> Then we can make a #feedback channel that people can talk in directly and I can say check that
> channel to you. Also, we presently have the #local channels hidden in that we have to click the
> server name to go to the local channel. We need to just make local visible like other channels
> are. I feel like they're too hard to find and add a layer of complexity that we don't need."

The last part reverses his own decision in field test 4 (v0.1135,
`docs/history/journal-archive-2026-08.md`), which made #local the server's name rather than a row
of its own. That decision's other half stays: a bridged room still lists once, under COMMONS.

## 2. #general becomes #global

**The channel every server has is #global** (`humanity_protocol::chat_access::MAIN_CHANNEL`; the
website's twin is `HosChatAccess.MAIN_CHANNEL` in `web/shared/chat-access.js`, both held to
`scripts/tests/fixtures/chat-access-v1.json`). It cannot be deleted or renamed, a line or a request
that names no channel is filed in it, and an app lands in it when the room it was in is gone.

**The live servers.** Their #general holds the operator's real history (on united-humanity.us,
read 2026-11-02: 149 lines, 5 of them from a linked server, 12 reactions, 2 pins). The relay renames it
at startup (`src/relay/storage/mod.rs`, in the chat access upgrade's one transaction, first, so the
steps after it name #global): only where there is a #general and no #global, so a server whose admin
made a #global of their own keeps both and nothing moves into theirs. What moves
(`storage/channels.rs` `move_channel_on`, shared with `/channel-edit`'s rename):

- the channel's row, with its read and post levels, its `anyone_since` stamp, its Federated tick
  and its place in the list;
- its lines, threads and lines from linked servers, AND each line's stored copy (`raw_json`), which
  names the channel too and is what the history is served from. Left as it was, the apps would file
  the whole history under a channel that no longer exists and show none of it. `/channel-edit`'s
  rename had the same gap and now shares the fix;
- the reactions and the pins;
- the search index, through its triggers; the triggers themselves named the old channel as the
  fallback for a line with none, so they are dropped and made again naming #global.

What a live database still says: the `messages.channel_id` and `reactions.channel` column defaults
keep the old word (SQLite cannot change a default in place, and rebuilding the messages table is not
worth it). Nothing reaches them: every insert names its channel, `store_message` (server notices)
included, which until now left it to the default.

Held by `src/relay/chat_access_tests.rs` `the_v0_1456_database_renames_general_to_global` (the
live servers' whole v0.1456 database, the chat access steps in the same open) and
`a_database_with_the_levels_renames_general_to_global_once` (a server that ran the chat access
code first), each seen red first.

**A room that is gone.** A desktop app or a browser whose last room was #general (the website keeps
it as `humanity_channel`) lands in #global once the server's channel list arrives, else in the first
room listed, as it does for any room an admin deleted (`chat.rs` `land_if_room_gone`, `app.js`
`landIfRoomGone`). There is no mapping from the old name anywhere: no name is carried over.

**The second live server, public.guide, follows releases, not main** (`docs/admin/SELF-HOSTING.md`,
`scripts/relay-follow-releases.sh`). Until the next release reaches it, it keeps #general, so the two
servers' main rooms do not link for that while: a federated line is stored only in a channel of the
same name on the receiving server. Nothing is built for the gap; it closes with the release.

**What kept the old name, on purpose.** Records stay as written: the history, CHANGELOG, the
announcements archive, the journal, dated findings (the chat access table of the live servers on
2026-11-02, `docs/design/front-door.md` section 4.1), field-test notes and BUGS.md entries, and
people's own words quoted. The moderation known-answer vector
(`crates/humanity-protocol/src/moderation.rs`, `scripts/mod-object-kat.mjs`) keeps its example
reason, "repeated harassment in #general after a warning": it is frozen bytes with a signature file,
not a name of the channel, and changing it would mean regenerating every hash for nothing. The
upgrade itself names #general: it is what it looks for.

## 3. #feedback

A channel on every server where people say what works, what does not and what they would like,
so feedback from every linked server gathers in one place and the people building HumanityOS can
read it without a key. **Anyone reads it; people with a name post** (Anyone / Members,
`docs/design/chat-access.md`), federated (only a channel anyone may read ever travels), no voice.
Its description, by key (`chat.channel_desc_feedback`): "Tell the people building HumanityOS what
works, what does not, and what you would like next. Anyone can read it, on every linked server."

A live server makes it at its next start (section 4: once per server, so one an admin deleted stays
deleted). Its anyone-since stamp is the moment it is made, so a visitor reads all of it.

**"Check that channel":** `just feedback [count]` (`scripts/feedback.js`) prints the newest lines of
#feedback on united-humanity.us (20 by default, at most 200), each with its time on this computer,
the poster's name (and the linked server a line came from) and the words, read through the public
`GET /api/messages` exactly as a visitor reads them. A server without a #feedback anyone can read
says so in words ("https://united-humanity.us has no #feedback that anyone can read yet. ..."),
which is what it says until this code is deployed there. `docs/ai/orchestrator.md` lists it.

**Long feedback: a channel's own longest line (GitHub #85, 2026-12-21).** A first-time visitor
wrote a 2,170-character review of the site and could not post it in #feedback: a person's role sets
the longest line they may send anywhere (an unverified name 280, Server Settings > Roles), and no
line past 2,000 went anywhere. Feedback is often several paragraphs, and the Bugs page already takes
reports up to 10,000 characters, so a channel may now have a longest line of its own:

- **Where a channel has one, it is the limit there, for everyone**: it replaces each poster's role
  limit and the server-wide 2,000 (`src/relay/handlers/chat_gate.rs`). The send limiter still
  applies, so a newcomer can post one long message, not a flood of them. 0 (every channel but
  #feedback by default) keeps each poster's role limit.
- **#feedback's is 10,000** (`max_chars` in `data/server/default_channels.json`, section 4). The
  most any channel may take is `humanity_protocol::chat_access::CHANNEL_LINE_CEILING`, 10,000, the
  admin's own limit, so a room never takes more than the server lets anyone send.
- **An admin sets it** in Server Settings > Channels ("Longest message" in the desktop app, the
  "Longest line" column on the website; 0 is as each person's role allows), or with the `channels.length` action (`data/admin/actions.json`); it is kept in the
  `channels` table's `max_chars` column.
- **The apps count against it.** The channel list names each room's (`max_chars` on each channel),
  so the composer's counter and red overflow use the room's own limit there and the person's role
  limit elsewhere (`src/gui/pages/chat/line_limit.rs` `room_limit`, `web/chat/chat-ui.js`
  `getMaxMsgLength`). A line past it is refused with `chat_refused` naming the limit and
  `channel_limit: true`, and the apps do not take that as the person's limit everywhere.
- **An edit is held to the limit a new line is** (`chat_gate.rs` `line_limit`, `edit_refused`, for
  the edit frame and `/edit`): the room's own, else the person's role limit and the server-wide one,
  counted in characters. Before, an edit took 1 to 2,000 bytes from anyone but an admin, so a long
  review in #feedback could not be edited, and a newcomer limited to 280 could edit a short line to
  2,000.
- **The live servers' #feedback**, made before the column existed, takes the file's 10,000 when the
  column comes, once (section 4), so the fix reaches them with the next deploy and nothing by hand.

Held by `src/relay/handlers/chat_gate_tests.rs` (the gate, edits and the live servers' database),
`src/gui/pages/chat/line_limit.rs`'s tests and `scripts/tests/line-limit-web.test.js` (the two
composers), and `scripts/tests/chat-access-web.test.js` 5 (the website's Channels table), each seen
red first.

## 4. The default channels are data

`data/server/default_channels.json` holds the channels every server makes for itself: id, name,
description (a word key in `data/i18n/en.json`), read level, post level, position, local only,
federated, voice, its longest line (`max_chars`, section 3; 0 or left out: each poster's role
limit), and when it is made. `src/relay/default_channels.rs` is the one place that makes
them (`make_missing`, at every start, from relay/mod.rs `run_relay`); before, #general was made in
`Storage::ensure_default_channel`, #announcements in a first-boot seed in relay/mod.rs (and again in
`scripts/seed-announcements.js`), #local in the guaranteed-local-room block beside it.

Each also has the word key of the text pinned at its top (`pinned`, section 8).

| Channel | Reads | Posts | Place | Federated | Voice | Longest line | Made |
|---|---|---|---:|---|---|---:|---|
| #announcements | Anyone | Moderators and admins | 2 | yes | no | by role | once |
| #local | Members | Members | 3 | never (local only) | yes | by role | always, while the guaranteed local room is on |
| #global | Anyone | Members | 10 | yes | yes | by role | always |
| #feedback | Anyone | Members | 11 | yes | no | 10,000 | once |
| #ama | Anyone | Members | 12 | yes | no | by role | asked |
| #help, #showcase | Anyone | Members | 13, 14 | yes | no | by role | once |
| #ship, #ring-1, #ring-2, #town-1 (section 10) | Anyone | Members | 30, 31, 32, 40 | no | yes | by role | once |

- **Always**: made at every start when missing. #global is the channel every server has; #local is
  made while Server Settings > Linked servers keeps the guaranteed local room on and no local-only
  channel is left (recreating it is the guarantee, v0.1132); a #local that became an ordinary
  channel while the guarantee was off is the local room again when it comes back on.
- **Once**: made the first time a server starts with it in the set, then recorded in `server_state`
  (`default_channel_made:<id>`), so a channel an admin deleted stays deleted (BUG-036). The old
  single `default_channels_seeded` record and the one-time "voice off on #announcements" correction
  went with the code that wrote them.
- **Asked**: never by itself; made by an admin under that name, it gets the file's settings and text
  (`settle_if_default`, 2026-12-24, section 10). So does any other default channel made again by hand.
- A channel already there keeps whatever its admin set (name, words, levels, place, voice); only one
  made here gets the file's. The one exception is the longest line, once: when the `max_chars`
  column comes (`src/relay/storage/mod.rs`, the chat access upgrade), each default channel already
  on the server takes the file's, since none could have been set before; an admin's choice after
  that is kept. #global's position is no longer forced back to 10 at every start.
- The description is stored as the server's words (English, from the en.json built into the
  program): a description is the server's own, edited in Server Settings, and the server build has
  no word lookup of its own. The rename (section 2) replaces the words #general was made with
  ("General discussion") with #global's, and leaves words an admin wrote.

**Compiled in, with `include_str!`.** The relay is built on GitHub and only the program is swapped
in on the VPS; the VPS checkout does follow main, and a server that follows releases checks the repo
out at the release, but a server run from the program alone would have no `data/` beside it. The
set is part of what a release does, so it travels inside the program, as `data/admin/actions.json`
does. `scripts/seed-announcements.js` (the re-seed after a wipe, relay stopped) reads the same row
and words.

Held by `src/relay/default_channels_tests.rs`: the file is whole, a new server makes the set, a live
server gains #feedback and keeps what its admin set, each seen red first.

## 5. #local is a channel row; a server's name folds its rooms

**#local is an ordinary row under its server**, in the desktop app and on the website: its name,
its level badge (Members: the person), its unread mark, its right-click (desktop) or bell (website)
to mute it, like every other room (`src/gui/pages/chat/left_panel.rs`, both the current server's
rows and a saved server's; `web/chat/chat-ui.js` `renderServerList`, which already listed every
room). Until now the desktop filtered it out of every list and opened it from a click on the server's
name. COMMONS is unchanged: a bridged room still lists once, there, and not under each server.

**A click on a server's name folds or opens its rooms** (as the triangle beside it does), on every
server, current or not, and switches nothing; a room row is what opens a room, and a saved server's
room row switches to that server and lands in it. Why: the name had two jobs, a header that folds and
a hidden door to a room, and the door was the "layer of complexity that we don't need" the operator
named. Every other heading in the sidebar (Direct Messages, Groups, Servers, COMMONS) folds on a
click, so a server's name now does what a heading does, and a room is always opened the same way.
The alternative, "open the server's first channel", keeps the name a door (to a different room each
time an admin reorders the list) and would still need the triangle to fold. A switch from the server
strip or a server's cog lands in the room that server was left in (until now: #local).

**Servers other than the current one start folded.** Every server lists at least #local now, so at
dozens of servers (the operator is on 36 Discord servers) the list would grow by several rows a
server. A server the person never folded or opened is folded unless it is the one the app is on; what
they choose is kept per server (`GuiState.chat.chat_server_folds`, saved as `server_folds` in the
config: renamed outright from `collapsed_servers`, whose saved folds are dropped). The website shows
one server's rooms (its own) and lists the others under Federation as one line each, with no rooms
under them, so it already follows the same rules; its server name folds the list
(`data-server-toggle`) and now carries the same hint by key as the desktop's
(`chat.server_row_hint`: "Shows or hides this server's channels.").

Held by `src/gui/pages/server_strip_tests.rs` `local_is_a_row_and_a_server_name_folds_its_rooms`
and `the_chat_rows_and_the_strip_switch_the_same_way` (desktop) and
`scripts/tests/chat-channels-web.test.js` (website), each seen red first; the picture is the
`chat_channels` snapshot (`src/gui/ui_snapshots.rs`, 2560 x 1440).

## 6. One room row for every server (BUG-242, 2026-11-03)

The operator, with two screenshots: "For some reason the formatting changes depending on the
active server. The active server everything is really tight. The inactive server channels are
loose." The desktop drew the active server's rooms in one block of `left_panel.rs` and every other
server's in another: the first as painted rows the theme's row height tall (15.9 points, shorter than
a line of the 16.4-point body text), the names 8 points from the panel's edge and pushed right by a
voice mark or an unread dot; the second as labels in a horizontal layout, indented 24 points, a line
of text (22 points) tall, with no ground of their own. Switching servers swapped which looked which.

**Now one drawer, `src/gui/pages/chat/channel_row.rs` `draw_room_row`, draws a room under any
server**, as `draw_server_row` has drawn every server's header since field tests 3 to 6. Its fixed
slots, left to right, every size a theme token:

- **the voice column**, `room_indent` wide (the small icon plus the row's padding and a small gap,
  25 points in the shipped theme): the mic, or the speaker while you are in the room's voice, for a
  room with voice; empty for one without. So every name starts at the same place, indented under its
  server's name, with or without voice. On the server the app is on the mic joins or leaves the
  voice; on another server it does what the rest of the row does, switches and lands in the room.
- **`# name`**, then its marks: the read level's badge, the eye (only moderators post), the
  node-graph (federated).
- **at fixed places from the right edge**: the unread dot, then the muted mark (Mute room, a bell
  with a slash, which rooms did not show before).

**Loose, not tight.** A row is a line of the body text tall, never less than the theme's row height:
what the other servers' rooms already were, the look the operator called loose, which reads better
and matches the tree under each server's name. The theme's row height alone is shorter than the text
it holds, which is what packed the active server's rooms together. The open room keeps its accent
wash and its bar (`row_accent_width`, a new token the DM and scratchpad rows use too).

**Every sidebar row, the same measure (BUG-243, 2026-11-04).** The rule is `channel_row.rs`
`text_row_height`, and every row of both chat sidebars takes it: the rooms, the DMs' name line, the
scratchpad, the Groups, the people in a room's voice, the Commons rooms and the member list. Before,
the scratchpad and the member list were the theme's bare row height, the voice roster 0.78 of it,
the Commons rooms 0.9 of it, and the Groups a server header's 24 points with a gap. Held by
`every_sidebar_row_is_a_line_of_body_text_tall` beside the room test, seen red first.

The website lists only its own server's rooms (section 5), so it never had the two paths; its rooms
had the other half of the defect, a mic in front of a voice room's name only, and now keep the
voice column too (`web/chat/chat-ui.js` `renderServerList`, `.ch-voice-slot` in `sidebar.css`).

Held by `src/gui/pages/chat/channel_row_tests.rs`
`a_room_row_is_the_same_under_the_active_server_and_another` (the same left edge with and without
voice, height and steps, at 100% and 200% size, whichever server is active) and the website's
`every room keeps the voice column, so a voice mark moves no name`
(`scripts/tests/chat-channels-web.test.js`), each seen red first; the pictures are the
`chat_rooms_home_active` and `chat_rooms_second_active` snapshots.

## 7. A link to a channel (2026-11-03)

The operator: "Can we make it so I can link people to specific channels like
https://united-humanity.us/chat#global or https://united-humanity.us/chat#fire-disciples", and
the same day: "I think we need to also fix the default channel to go to global".

**A channel's address is `https://<its server>/chat#<its id>`.** The rules are one file a side,
held to the same answers by `scripts/tests/fixtures/chat-links-v1.json`: `web/shared/chat-links.js`
(`HosChatLinks`) and `src/gui/pages/chat/channel_link.rs`. A link's word names the channel whose id
it is, else the one whose shown name it is, either in any case (an admin can rename what a channel
shows; public.guide shows id `general` as "global" until its next release). `#profile`, `#joined`
and anything holding `=` (`#dm=<key>`, a device link) are not channel words.

| Who follows the link | What happens |
|---|---|
| A person signed in on the website | The chat waits for the server's channel list, then opens the channel. The address keeps showing the channel open, and every switch replaces it (`history.replaceState`, `syncChatAddress` in `web/chat/app.js`, the one place navigation rung 5 turns into steps, `docs/design/navigation.md` 10.3). An edited address switches channel; a link in a message to this server's own chat switches in place. |
| A visitor with no key | `/chat` sends them to `/chat/read` with the hash kept. A channel anyone may read opens its tab. For any other, the read view asks `GET /api/messages`: 401 and its level says "#x is for people with a name on this server" (or verified people), with Choose a name to join in, which carries the channel through the welcome step to the chat (`sessionStorage` `hos_chat_link`, read once); 404 says there is no such channel. No tab opens and nothing is drawn in either case. |
| The desktop app, a link clicked anywhere in its window | A link to the server the app is on, or to a saved server, opens the channel on the Chat page (a saved server is switched to first, as its room row does; one being dialled keeps the link until its channel list comes, `GuiState.chat.chat_link_pending`). A link to a server not saved here opens the browser, as before: the app does not dial a server because a message pointed at it. In the world the channel changes and the app does not take the player out of it. |

**A link naming no channel there says so** ("There is no channel #x on this server.") and opens no
other channel in its place: the website's chat and the desktop app stay in the channel they were
in, the read view opens no tab.

**A direct message is never in the address** (navigation.md 10.1: the address is seen, shared in
screenshots and synced by browsers): a conversation, a group and the scratch pad leave the address
at `/chat`. `#dm=<key>` stays the explicit conversation link it was (the Market's Message Seller);
it opens the conversation and the key leaves the address at once. The desktop app opens it too.

**What a visitor learns of a members' channel.** `GET /api/channels` lists only the channels anyone
may read, and `GET /api/server-info`, which listed every channel id to anyone, now lists the same
ones. A visitor's read of a channel that is not open to everyone answers 401 with its level and
nothing else of it (not its id, not its words); one that does not exist answers 404 (before,
both answered 401 "for members", the missing-channel default). So a visitor learns whether the
name in the link they already hold is a channel here, and its level, and no other channel's
name. Every signed-in socket is sent the whole channel list regardless of rank
(`build_channel_list`), so this tells a visitor nothing a fresh key would not; whether a members'
channel's name should be kept from keys without a name is an open question (section 9).

**Copy link** is the first item of a room's right-click (every server's rooms, each with its own
server's address: the desktop's old "Copy Channel Link" always built
`https://united-humanity.us/chat/<name>`, which opens nothing) and sits at the end of the channel's
header, in both apps. It copies the address and says what was copied; on a server with no public
address (localhost, 127.x, a home network: `is_public_host`) it copies the same address and says
the link opens only on this computer or its home network.

**#global by default.** With no link and nothing saved, every entry point lands on #global
(`MAIN_CHANNEL`), else the first room listed: the website chat's first open, the read view (which
opened `channels[0]`, #announcements, until this change), the desktop's first open, a switch to a
server being dialled, and a room that is gone. A switch on the website (the server strip) is a
link to the other server's `/chat` with no channel, so it lands there the same way.

Held by `scripts/tests/chat-links-web.test.js` (seven tests), `src/relay/chat_access_tests.rs`
`a_visitor_holding_a_link_is_told_whether_the_channel_is_for_members_or_not_there` and
`src/gui/pages/chat/channel_link_tests.rs`, each seen red first.

## 8. The text pinned at a room's top (2026-12-24)

The operator, 2026-12-24: "We should also make sure all channels have the perfect pinned message
that defaults shown at the top of the channel. The channel messages appear south of the pinned
message originating from the bottom of the page next the text entry box."

Of the texts themselves, the same day: "Works for me. If you can ever think of ways of improve them.
Possibly adding widgets relevant to the channel, let me know. We want simple, clean, and if possible,
beautiful. We don't want everything to look like a sterile lab." So the texts stand as they are, and
the look comes next: a small widget of the room's own between its text and its messages. Not built.

- **What it is.** A few lines saying what the room is for and how to use it, above its messages: a
  row of the channel (`pinned_text`, at most 1,000 characters,
  `humanity_protocol::chat_access::PINNED_TEXT_CEILING`), not a message, so nobody has to post one
  first, it never scrolls away and the clean-up of old messages never reaches it. An admin writes it
  in Server Settings > Channels, in both apps (the desktop's `channel_update`, the website's
  `channels.pinned_text`); empty takes it away. Whoever may read the room, visitors included, may
  read it; everybody signed in is sent it with the channel list.
- **The default rooms come with one.** `pinned` in `data/server/default_channels.json` is a word key
  (`chat.room_text.<id>`). A server that already has the room gets it at its next start, and a text a
  release changes is changed there too, as long as the text on the server is still ours: the last one
  we wrote is kept in `server_state` (`default_pinned_text:<id>`), so an admin's own words stay, and
  so does a text an admin took away. The server keeps the English; an app that sees a text that is
  still ours shows it in the reader's language, with its glossary words
  (`src/relay/default_channels.rs` `pinned_key`; the website's `keyFor`).
- **#showcase says how to walk through a home** (2026-12-25): the button on a home's card, that it takes the app on a
  computer, and where to share your own (home-showcase.md).
- **A room without a text** shows its newest pinned message there, with who wrote it. The other
  pinned messages open from a button beside it, as from the pin beside the text box.
- **Folding.** A press folds it to one line, another opens it. That is kept on the device for this
  room and these words, so a new text is shown whole once more. A long text scrolls in a third of
  the room. In a window too short for both (a phone with its keyboard up) it is one line.
- **From the bottom.** A room with few messages shows them at the bottom of the list, next to the
  text box, and the empty room is above them (every conversation: rooms, direct messages, groups).
- **Where the code is.** The desktop: `src/gui/pages/chat/pinned_text.rs` and `from_the_bottom` in
  `chat/conversation.rs`. The website: `web/chat/pinned-text.js` (the chat, and the visitors'
  `/chat/read`), `web/chat/layout.css`. The old one-line bar "pinned, click to expand", which a phone
  did not show, went with it.

Held by `src/relay/default_channels_tests.rs`
`the_pinned_texts_reach_every_server_and_an_admins_words_stay`,
`src/gui/pages/chat/pinned_text_tests.rs`, `scripts/tests/pinned-text-web.test.js` and the Channels
table's own tests, each seen red.

## 9. How long each room keeps its messages (2026-12-24)

The operator, 2026-12-24, on the one year every room had: "This is configurable, correct? In server
settings? Some people might want shorter. Even minutes short."

- **Two times, one unit.** The server has a time of its own (`message_keep_minutes`, one year unless
  its owner says otherwise, BUG-469), and each room may have one (`channels.keep_minutes`), which then
  counts instead. Both are in minutes, from 1 to ten years; 0 is forever. A room without one (NULL)
  goes by the server's. #announcements comes with 0, because the front page and the Devlog read every
  release from there; that is an ordinary setting now, not a rule in the code, and an admin may change
  it. The rules both apps and the relay go by: `crates/humanity-protocol/src/keep_time.rs`.
- **Where it is set.** Server Settings > Channels, in the room: a number with
  minutes, hours or days, forever, or as the server (which says how long that is). The server's own
  time is under Server Settings in the desktop app and under the Channels table on the website. Before
  Save both say what a shorter time deletes at once. An AI sets either with `channels.keep`.
- **What goes, and when.** A message goes with its reactions, its uploaded files and its words in the
  log linked servers catch up from; a pinned one stays. Rooms that keep a day or less are cleaned every
  minute, all others every six hours, before the backup, and every room as soon as its time or the
  server's is changed (`src/relay/storage/keep_time.rs`, `src/relay/handlers/keep_time.rs`).
- **The screens follow.** The server says which lines went (`messages_expired`, the room and the time;
  no room named is every room without a time of its own) and both apps take them off. No app counts
  down by itself: a device's clock may be wrong. The line above the box you type in says how long the
  room keeps its messages.
- **What it cannot reach**, said in the setting's hint: a sealed backup made before the messages went
  still holds them until the backup is deleted, a linked server keeps its copies by its own time, and
  whoever read a message may have kept it.

Held by the tests in `crates/humanity-protocol/src/keep_time.rs`, `src/relay/storage/keep_time_tests.rs`,
`src/relay/admin/tests.rs`, `src/gui/widgets/keep_time_tests.rs`, `src/gui/pages/chat/keep_time_tests.rs`
and `scripts/tests/keep-time-web.test.js`, with one list of answers for all of them
(`scripts/tests/fixtures/keep-time-v1.json`).

## 10. The ship's rooms, and the heading they stand under (2026-12-24)

The operator, 2026-12-24: "Okay, let's start with orgzz/channels for all the towns. One for each ring.
One for each ship. We have global which refers to all, even Earth. We'll leave earth off the channel
list. We want to fill out the homeships. We should also add an AMA channel."

- **The rooms.** #ship, #ring-1, #ring-2 and #town-1 stand under the heading "The ship". Anyone reads
  them and people with a name post, as in #global. They are not federated: each server has a ship of
  its own, and its rooms are never mixed with another server's.
- **An id says which place it is, never what it is called** ("ring-1", as the ship's own parts are
  named). A vote may later rename the place, and an admin the room; its messages stay under the id. A
  town gets its row in `data/server/default_channels.json` on the day its centre stands on the ship:
  no room stands for a place nobody can go to.
- **#help and #showcase** come with every server and reach every linked one, as #feedback does.
- **#ama is made by an admin, never by itself** (`made: "asked"`): its text says that Shaostoul answers
  there, which is true only where he reads it. An admin makes it by its name in Server Settings >
  Channels, and it comes with its settings and its text, as any default channel made again by hand
  does.
- **A heading is a room's own setting**, some words of at most 40 letters (`channels.heading`), not a
  thing of its own: rooms with the same words stand together below the rooms without any, each heading
  where its first room is in the list. It is set in the room in Server Settings > Channels, on the
  website's Server settings page, and by an AI with `channels.heading`. One of ours is shown in the
  reader's language. Before, a table of categories could be filled by four chat commands and was shown
  nowhere; it is gone, and a category somebody made became its rooms' heading.
- **Where the code is.** The desktop: `src/gui/pages/chat/headings.rs`. The website:
  `web/shared/room-headings.js` (the chat, and the visitors' `/chat/read`).

**A room busier than anybody can read** (2027-01-01) sends everybody as many lines as one can follow and says how many more there were; who is named or
answered always gets theirs, and the room keeps all: [flood-defense.md](flood-defense.md) section 27.

**Not built: an organization for each place.** An organization would hold votes and members for a
ring or a town (`docs/design/organisations.md`); the room comes first, and who lives where is shown to nobody:
a place's page may give counts, never names.

Held by `src/relay/default_channels_tests.rs`, `src/relay/storage/keep_time_tests.rs`
`a_category_becomes_its_rooms_heading`, `src/relay/admin/tests.rs` `a_rooms_heading_is_set`,
`src/gui/pages/chat/headings_tests.rs`, `scripts/tests/chat-channels-web.test.js` and
`scripts/tests/chat-links-web.test.js`.

## 11. Open, for the operator

- **#feedback's levels.** Anyone reads it and people with a name post. Opening posting to people
  without a name would gather more but invites spam; keeping reading open is what lets
  `just feedback` read it without a key.
- **The order of the default rooms.** #announcements, #local, #global, #feedback, #ama, #help,
  #showcase, then the ship's: the live servers' order, with the newer ones after #global. An admin reorders them in Server Settings.
- **public.guide's #general.** It becomes #global when the next release reaches it; until then the
  two servers' main rooms do not link (section 2).
- **Members' channel names for a key with no name (section 7).** Every signed-in socket is sent the
  whole channel list, names and levels, whatever its rank. The recommendation is to leave it: a
  name costs nothing to choose, so hiding the list from a nameless key keeps nothing from anyone
  who wants it, and a name in the sidebar with its Members badge is how a newcomer learns the room
  is there to join. A channel whose very name is private wants a level of its own (a list only its
  readers see), not this.
- **A channel link from an unverified member (section 7).** Below Verified a link is drawn as plain
  words (`docs/design/chat-access.md` section 5), so a member's link to one of this server's own
  channels is not clickable. The recommendation: draw a link to this server's own chat as a link
  from anyone, since it opens nothing outside the app and is how people point each other at a room.

## 12. Not done here

- ~~The server cog's "Copy Invite Link" (chat/left_panel.rs) and Server Settings' invite link
  (server_settings.rs) still build `https://united-humanity.us/chat`, whichever server they are
  for: the same defect Copy link had, left for its own change.~~ Done 2026-11-04 (BUG-245): both
  show and copy the server's own chat address, `https://<the server>/chat`, through
  `channel_link.rs` `invite_address` and `copy_invite_link`, the rule Copy link uses (a server with
  no public address is copied all the same, and both say the link opens only on this computer or
  its home network). Server Settings' group branch, `https://united-humanity.us/chat/group/<id>`,
  went with it: no page of either app opens that address, and a group's invite is its ticket. The
  website lists only its own server and has no invite link to mirror.

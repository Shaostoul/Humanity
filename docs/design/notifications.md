# Notifications

Written 2026-10-30, when the operator answered the open question of 2026-07-01 ("a desktop
notification system, which 'Mute server' needs") with: "let's get it made."

This is the whole plan, built in rungs (CLAUDE.md, "Plan the whole feature, build it in rungs").
Rung 1 is built, and both parts of rung 2 (2026-10-31: the in-app list, the new mutes, levels,
kinds and exceptions; then the tray icon, closing into it, a click on a notice opening its
conversation, the in-world banner and the taskbar flash), and rung 3 (2026-11-01: task, call and
game-event notices, the always-allow list for quiet hours, and a sound per kind); section 11 says
what each part and later rung adds and what it needs. Read this before adding a kind of
notification, a control, or a platform.

## 1. What there was before (checked 2026-10-30)

| Piece | Where | State before rung 1 |
|---|---|---|
| Web Push (VAPID) | `web/shared/shell.js`, `web/sw.js`, `src/relay/storage/push.rs`, `src/relay/relay.rs` `send_push_notification` | Works. Sent for a DM and an @mention to a person with no open socket. Ignored the person's preferences entirely. (The server side. The website's own subscription could not complete until 2026-12-18, BUG-545: its service worker covered no page.) |
| Synced preferences | `notification_prefs` table (`src/relay/storage/notification_prefs.rs`): DM / mentions / tasks on or off, do-not-disturb start and end | Stored and returned. Read by nothing that decides anything. |
| Native ding | `src/engine/frame_ws_poll.rs`, `src/engine/mailbox.rs`, `src/engine/bg_connections.rs` | A sound for a DM (DM switch honoured) and for any line CONTAINING the person's name (no `@` needed), never quiet hours, never a toast. |
| Native Settings > Notifications | `src/gui/pages/settings.rs` | The three switches and two free-text time boxes ("22:00"), words written into the code. |
| Web browser notifications | `web/chat/chat-ui.js` `notifyNewMessage` | Fired for EVERY line in a background tab, with the first 100 characters of the message, a DM's included; ignored the synced switches, quiet hours and the Settings "Message Preview" switch. |
| Mute server | native server cog | Removed in v0.847 because there was nothing to mute (`chat/left_panel.rs`). The website never had one. |

Defects found on the way (BUG-218): the mention push carried the first 100 BYTES of the message
(`&content[..100]`), which panics the sender's socket task when byte 100 falls inside a letter, and
put public-room text into a notice by default; the web's quiet hours were stored as an hour ("22")
while the desktop wrote "22:00"; and four web Settings controls were read by nothing ("Message
Preview", "Notification Sound", the Do Not Disturb section's own quiet hours, and its two
exceptions).

## 2. What notifies: kinds are data

`data/notifications/notifications.json` lists every kind of notice (infinite-of-x: a new kind is a
row there plus the place that raises it). Each kind names:

- `id`; `built` (whether anything raises it yet, so Settings can say so honestly);
- `server_flag`: which synced switch turns it on or off (`dm`, `mentions`, `tasks`, or none);
- `scope`: `person` (a conversation with someone: never muted by a server or room mute; muting
  that conversation stops it), `room` (a server's room: server and room mutes apply, and the
  room's level), `game` (the simulation);
- `level` (a room kind, rung 2): the least a room must be set to for it to notify (nothing <
  mentions < all; a room is at mentions unless the person sets it otherwise). Every room kind
  needs at least mentions, so a room set to nothing never notifies (a lib test and the web test
  hold the file to it);
- `quiet_exception` (rung 2): the synced quiet-hours exception that lets the kind through quiet
  hours, `friends` (from a friend) or `mentions`; none when absent;
- `burst` (rung 3; true unless false): whether the five-second burst guard applies (a ring's is
  false); `sound` (rung 3): its default sound, an id among the file's `sounds`; `variants`
  (rung 3): another title for a candidate's variant (a task newly given to you: `assigned`);
- its words, as `data/i18n/` keys: the label, the hint, the title with the name, the title and
  body used when a notice shows nothing about the sender.

Scope `server` (rung 3) is a server's own record, a task on its board: the server's mute applies,
no room level and no conversation mute. Scope `device` (organisations rung 3f, 2026-12-14) is a
notice the device raises for the person from what it holds, a Calendar reminder: no server and no
conversation mute; only Mute everything and quiet hours stop it, and it never waits on the synced
switches (section 4, check 3). Beside the kinds, `game_events` (rung 3) lists what the
simulation raises, one row per event (section 11).

| Kind | Flag | Scope | Level | Quiet exception | Rung |
|---|---|---|---|---|---|
| `dm`: a private message | dm | person | | friends | 1 (built) |
| `mention`: `@your name` in a room | mentions | room | mentions | mentions | 1 (built) |
| `reply`: a reply to a line of yours | mentions | room | mentions | mentions | 2 (built) |
| `contact_request`: someone asks to reach you | dm | person | | | 2 (built) |
| `room_line`: any line in a room you set to every line | none | room | all | | 2 (built) |
| `org_line`: a line from someone else in an organisation's chat (conversation `org:<id>`) | none | person | | | organisations 3g (built 2026-12-14) |
| `org_news`: an organisation's announcement, or an event added, changed or called off, by someone else | none | person | | | organisations 3g (built 2026-12-14) |
| `task`: a task given to you or changed | tasks | server | | | 3 (built) |
| `call`: a call ringing | dm | person | | none: only the always-allow list (the operator: section 11) | 3 (built) |
| `game_event`: something in your home worth knowing (a crop ready, short of air) | none | game | | | 3 (built) |
| `event_reminder`: a Calendar event coming up (mine, or an organisation's I answered Going or Maybe to; `docs/design/organisations.md` 8c.4) | none | device | | | organisations 3f (built 2026-12-14) |

Every person kind (a DM, a contact request, a call) also comes through quiet hours from someone on
the always-allow list (rung 3, section 11): that list names a person, not a kind.

The two organisation kinds (docs/design/organisations.md, section 8c.4) are person-scoped with the
organisation's conversation `org:<id>` as theirs, so muting that conversation (the Groups row's
right-click) stops both, and the writer's own level on their card applies: `org_line` needs
Everything, as a DM does; `org_news` passes at Mentions and replies, as a call does. Only an
arrival on the live connection rings; what a mailbox page brings shows as unread instead.

`room_line` is its own kind because the data file's shape calls for one: "every line" is an
ordinary line, which has no synced switch (the mentions switch is about you being named, not
about a room you chose to follow), needs the room at `all`, and no quiet-hours exception lets it
through. A line that is both a mention and a reply is a mention; one that is neither is a
`room_line`.

The same file lists the room levels a room's right-click offers (`levels`: every line, mentions
and replies, nothing), the mute lengths (`mute_for`: 1 hour, 8 hours, until I unmute) and the
sounds a person can pick (`sounds`, each an id from `data/sounds.toml`). Adding a length or a
sound is a row.

## 3. Surfaces

1. **The operating system's notice** (the toast in the corner, kept in the notification centre).
   - Windows: the WinRT `ToastNotificationManager`, through the `windows` crate already in
     `Cargo.toml` (two features added, `UI_Notifications` and `Data_Xml_Dom`; no new crate). An
     unpackaged program must be known to Windows by an AppUserModelID, so the first notice writes
     `HKCU\Software\Classes\AppUserModelId\UnitedHumanity.HumanityOS` with `DisplayName` and
     `IconUri` (the per-user registration the Windows App SDK uses for unpackaged apps; nothing
     machine-wide, no shortcut). The notice is built as toast XML with every value escaped.
   - Linux: the freedesktop notification service, through `notify-send` (part of libnotify, on
     every mainstream desktop). The body is escaped because the service may read markup.
   - macOS: `osascript`'s `display notification`, with the words passed as arguments, never pasted
     into the script.
   - Why not `notify-rust` (MIT/Apache, maintained): it would bring a second copy of the `windows`
     crate at another version on Windows and `zbus` with its async stack on Linux, a large compile
     for what the crate already in the tree does. Why `notify-send` and not D-Bus directly: the
     `dbus` crate is in the lock file (through `keyring`), but no check compiles Linux in this
     repo before a release, and a call through `std::process` cannot break the Linux build. It is
     the same freedesktop service; rung 5 moves to D-Bus (and to the desktop portal, for Flatpak)
     once CI checks the native build on Linux.
   - Each notice runs on one worker thread fed by a bounded queue: the frame never waits for COM,
     D-Bus or a process, and a burst past the queue is dropped, not queued forever.
   - **A click on a notice opens its conversation (rung 2, part 2, built 2026-10-31)**, through the
     in-app list's own path (`gui/pages/chat/notices.rs` `open_entry`), and shows the window (from the
     tray too). Each notice carries a token that names nothing, this run's random id and a number
     (`notifications/clicks.rs`); the run keeps the last 64 numbers' conversations in memory. The
     operating system keeps a notice's payload (Windows in `wpndatabase.db`), so the token holds
     no key, address or name; a token from another run, or one past the kept 64, shows the window
     only. The test notice and the tray's own notice show the window.
     - Windows: **the notice activator**, a COM class the running app serves
       (`INotificationActivationCallback`, CLSID `{2A2508E1-B36C-451D-BC01-2114F1C9A751}`, registered
       with `CoRegisterClassObject` from the notice thread's multithreaded apartment), named by a
       `CustomActivator` value in the same per-user AppUserModelId key rung 1 writes: what the
       Windows App SDK writes for an unpackaged app. Windows calls it for a click in the corner
       AND in the notification centre (the in-process `Activated` event an unpackaged app can use
       instead fires only for the first). Why not `humanityos://` protocol activation: a protocol
       starts a SECOND copy of the exe for every click, which must find the running one and hand
       the click over, and its registration names an exe path that every worktree's and rig's
       build would overwrite. No `LocalServer32` is written beside it, so nothing names the exe and
       a click on a notice after the app has quit starts nothing (rung 5, with Reply on a notice).
     - Linux: `notify-send --action=default=Open --wait` when this `notify-send` has `--action`
       (libnotify 0.8, 2022, and later; read once from `--help`): it stays until the notice closes
       and prints `default` when clicked. At most three notices wait on a click at once (each holds
       one `notify-send` and one small thread); past that, and on an older libnotify, a notice
       shows without one. Rung 5's D-Bus moves this to the `ActionInvoked` signal.
     - macOS: `osascript` hands back no click. Rung 5's `UNUserNotificationCenter` brings one.
     - The website: the browser notice's `onclick` focuses the tab and opens the DM or the room
       (`chat-ui.js` `notifyNewMessage`, through `chat-notify.js` `openEntry`).
     - Only a person's launch answers clicks: an instance a script started (a rig) never serves
       the activator, so it never takes a click on the person's own notice (engine/notice_clicks.rs).
2. **The sound**, played by the app's own mixer (`pending_sfx`, the sound catalog), so the choice
   of sound, the volume and quiet hours are ours. The OS notice is silent (`<audio silent>`) so
   the two never double.
3. **The in-app list** (rung 2, part 1, built 2026-10-31; a place in the chat since 2026-12-18):
   the Notices, a place in the chat's list just under the scratch pad, with the count of unseen
   notices on its row and on the chat button (with the four corners on the bell, below), showing the last 100 (kind, who, where, when; never
   the text unless the person's setting shows text), each opening its conversation; the same list
   on the website. Until 2026-12-18 a bell in the header opened them in a small panel; the
   operator then: "I think the bell should just open chat. Notifications can be a channel in the
   chat, like the scratch pad and what not. That way things are in predictable locations." The
   bell became the chat button (docs/design/navigation-redesign.md 13.17), which opens the chat in
   a box on any page, and the panel became the Notices. Since 2026-12-23 the four corners have a bell
   again, beside the language button (13.28, the operator: "an even dark yellow background while there's
   a new notification. Black background while no new notification"): it has the count and opens the chat
   at the Notices, in the box or on the Chat page. No panel came back.
   - **Two counts since 2026-12-25** (13.32; the operator: "we can now have two numbers. One above and below
     which could symbolize different types of notifications? Real vs game?"): above the bell what comes from
     people and real life, below it what comes from the game. A kind's `group` in
     `data/notifications/notifications.json` says which, and the Notices stand under the same two headings,
     newest first in each. The chat button and the icon beside the clock keep one count, both together.
   - **What goes in it:** whatever THE rule lets through. The rule answers a third thing beside
     the notice and the sound, `list`, true exactly when it answers `notify`: also with the
     window in front (the focused-window case of 4.9), and also with desktop notices and the
     sound both off, because the list is the one surface that never interrupts. (Rung 1's
     `nothing_on` reason went with this: there is always the list.)
   - **What a check stops is not listed, `on_screen` and `too_soon` included,** reasoned from the
     person's view: a line you are looking at needs no entry, and a burst of lines is one entry
     (the burst guard's five seconds holds the second line back, and the list goes further:
     a later notice for a conversation whose entry is not seen yet folds into that entry, its
     sender and time the latest, so an hour of chatting with the Notices not shown is one entry,
     not one every five seconds). A muted or quiet-hours notice is not listed either: a mute and quiet
     hours stop notices, and the list holds notices; the unread dots still show.
   - **Seen means the Notices were shown;** while they show, a new entry is seen as it arrives.
     The count is of unseen entries, kept as entries come and go, so the row and the chat button
     read it in constant time each frame.
   - **Where they are:** a place in the chat's list, just under the scratch pad, in the Chat page
     and in the chat box alike (`gui/pages/chat/notices.rs` `draw_row` and `draw`; the room id
     `app:notices` is this device's, never a server's room, and private like the scratch pad). The
     list shows where a conversation would, with its Clear and the note that it is kept only until
     HumanityOS closes. On the website the same place in the chat page's list
     (`web/chat/chat-notify.js` `mountRow`, `openNotices`; `.unified-notices-row`,
     `.notices-view` in `web/chat/layout.css`): opening a room, a conversation, a group or an
     organisation's chat closes it. The website's notices come only from an open chat (the Chat
     page, or the chat box on another page), and the list is that page's memory.
   - **The chat button counts them** (`widgets/chat_button.rs`; on the website `web/shared/shell.js`,
     told by `chat-notify.js` `renderCounts`): its red pill is the notices not opened yet, and
     **with no notice waiting but a conversation unread, an accent dot stands where the count
     would** (2026-12-17, the operator: "it shows 1 unread but the notification icon isn't lit
     up"), and it says so to a screen reader (`chat_button::label_with`). The number still counts
     notices alone: a room is at mentions unless set otherwise, so its ordinary lines are unread
     without notifying. The dot counts the conversations the Chat page marks unread
     (`gui/chat_box.rs` `unread_count`); the website's the rooms its chat page marks unread
     (chat-ui.js `markUnread`) and the direct messages its DM list marks (chat-dms.js
     `dmConversations`), in `chat-notify.js` `unreadChats`. A website page whose chat box was
     never opened has no chat connected, so its button shows no counts until it is. Checked against
     the code 2026-12-18.
   - **Kept in memory for the run (the tab, on the website), never written to disk.** What was
     said is kept only when the person's "What a notice shows" setting shows the message when it
     arrives; otherwise who, where and when. Rung 4 moves it to the encrypted local store beside
     the DMs.
   - **Opening an entry** opens its conversation: on the desktop it switches to the entry's
     server when that is another one this device keeps, then the DM, the room or the shared
     room's Commons view, on the Chat page; on the website, the DM or the room (a tab is one
     server).
4. **In the world** (rung 2, part 2, built 2026-10-31): a short banner at the top of the screen
   while playing, because a toast may sit behind a full-screen game and a window in front gets no
   toast at all; and the taskbar flash (`winit::Window::request_user_attention`, Informational: the
   button lights until the window is in front) as a cue that needs no sound.
   - **Both go through THE rule:** only a notice it let through, and the cues follow from where
     the window is (`notifications/clicks.rs` `cues`, pure): the banner with the window in front
     and the HUD showing (the world, not a page, the showroom or the build editor); the flash
     with the window behind; neither while the window is hidden (no taskbar button, and the toast
     is the cue). Checked against the code 2026-12-16: since base service piece 1e the desktop game
     never hides, so "hidden" is now a phone app off the screen (`engine/app_lifecycle.rs`) or the
     connection-only start (`engine/connection_only.rs`); `src/notifications/clicks.rs`'s comment
     still describes closing into the tray. The rule itself and its web twin are unchanged.
   - **The banner** (`widgets/notice_banner.rs`) is painted in the HUD's non-interactive layer
     under the compass, six seconds, fading over its last, in theme tokens. Its words are the
     notice's (`decide::words`): the title always, the message only when "What a notice shows"
     shows it (never its "Open HumanityOS to read it", which would be odd on HumanityOS's own
     screen). A newer notice replaces it.
   - **Never on a broadcast window** (the critic's review of part 2, 2026-10-31): Studio's Go
     Live sends what the window paints (`ipc::pump_live_broadcast` captures the frame after the
     GUI is drawn), so a banner would show every viewer who wrote to the person, and with "who
     and the message", what. `clicks::Window::broadcasting` (the publisher running, or the
     Studio's live flag) stops a new banner, and the HUD stops one already up when the broadcast
     begins. What else of the notices could be in such a picture, checked the same day: the OS
     toast and the taskbar flash are outside the window, so never in it; the chat button in a
     page's header shows a number with no names (the page itself is the person's choice to show, as the
     Chat page is); the notice panel shows names only when the person opens it, the same choice as
     opening Chat. Those stay.
   - **The flash** only for a person's launch: a rig's background window never lights the
     operator's taskbar.
5. **The website**: the browser's Notification API while a chat tab is open in the background, and
   Web Push from the server when no tab is open (`web/sw.js` shows it; Reply and Mark Read already
   exist there; the worker has been in charge of the pages since 2026-12-18, BUG-545).

## 4. The rule: one decision, two twins

`src/notifications/decide.rs` (desktop) and `web/shared/notify-rules.js` (website) answer the same
question the same way, and both are held to the shared cases in
`scripts/tests/fixtures/notify-cases.json` (a Rust lib test and a Node test read the same file).
The checks, in order, each with the reason it reports:

1. `own_message`: the person's own line or DM (from this device or another of theirs). Never.
2. `unknown_kind`: a kind not in the data file.
3. `not_loaded`: the synced switches have not arrived from the server yet, so quiet hours are
   unknown. Nothing fires until they do (asked for at every sign-in on the desktop, and by the
   website's chat once its socket is accepted, so this lasts one round trip). The browser's own
   copy never counts as loaded: it may be old, or only the defaults (2026-10-30). So the server
   must always answer: the switches belong to its Chat feature, not to Push (2026-10-31,
   `relay/features.rs`). Under Push, a server whose owner turned Push off never answered, and
   neither app ever notified there (the seams pass found it). Push still decides whether that
   server SENDS a Web Push.
   Except scope `device` (organisations rung 3f, 2026-12-14): a Calendar reminder comes from no
   server, so a server out of reach must not silence it; it goes past this check, and quiet hours
   apply once the switches are known. Each app's reminder look waits a minute at the start of a
   run for the switches, unless they are already here (`src/engine/reminders.rs`,
   `web/chat/chat-reminders.js`).
4. `kind_off`: the kind's synced switch is off. Then (rung 3) for a game event, `event_off`: the
   person turned that event off on this device, or it is off by default and not turned on; an
   event the file lacks is `unknown_kind`.
5. `all_muted`: everything is muted (Settings > Notifications > Mute everything, and the tray's
   Mute from rung 2's part 2), DMs included. Then `person_muted` (rung 2): a person kind (a DM, a
   contact request) in a conversation muted until later or until unmuted; or `server_muted`,
   `room_muted`: a room kind, from a server or a room muted so.
   - A conversation's mute is keyed by its Chat id, `dm:<their key>`, on every server: it is the
     same person whichever server carried their message. It never mutes a mention of you in a
     room (the room is the conversation there), and a server's mute never mutes a person.
6. `room_level` (rung 2): a room kind in a room set below the kind's `level`: an ordinary line in
   a room at mentions (every room's level until the person changes it), or anything in a room set
   to nothing. A room's level is the room's mute key, `<server>|<room>`, on this device.
7. `quiet_hours`: now (the device's own clock) is inside the quiet hours, unless the kind's
   quiet-hours exception is on (rung 2): `friends` lets a DM from a friend through, `mentions` a
   mention or a reply. A window that ends before it starts runs past midnight; a window whose ends
   are equal is empty. An exception lifts quiet hours only: a mute still holds (mutes are checked
   first), and so do the checks after it. Rung 3: a person kind (a DM, a contact request, a call)
   from someone on the always-allow list (`Candidate::from_allowed`, decided on the device) comes
   through too; nothing else lets a call through (the operator's decision, section 11).
8. `on_screen`: the window has focus AND that conversation is the one showing (the Chat page or the
   in-world chat panel, on the same server; a shared room's Commons view counts).
9. `too_soon`: a notice for the same conversation went out under 5 seconds ago (a burst of lines
   is one notice, and a flood of mentions cannot turn the computer into a siren). On the desktop
   the conversation is keyed by its server and its id (`decide::burst_key`, the in-app list's
   folding too), except a Commons room, one room carried by two or more of my linked servers
   (`chat::in_commons`, from `commons_carriers`): it is `commons:<room>`, because each carrier
   delivers its own copy of a line said there, and one mention bridged between united-humanity.us
   and public.guide was two notices, two sounds and a bell count of 2 (the critic's review of part
   2, 2026-10-31). The website's twin keys by the conversation alone: a tab is one server, which
   never receives a second carrier's copy, so it needs neither.
    Rung 3: a kind whose `burst` is false (a call) skips this check, and keeps no time for it.
10. Otherwise it notifies: the OS notice when desktop notices are on AND the window is not focused
    (a focused window gets the sound and the in-app list), the sound when sound is on and the
    kind's sound is not set to None (rung 3), and the in-app list always (rung 2, section 3:
    `list`).

**A friend** (the friends exception) is someone you follow who follows you: the client-held store's
`DmStore::is_friend` (the website's `hosDmStore.isFriendPeer`), whose follows travel as sealed
control DMs with the friendship passes (the house pattern: client-held, statelessly verified). The
device decides it when the DM arrives, on the store of the server it came through (the desktop
keeps the active server's follows on GuiState and each parked server's on its link); the server
never knows it (section 7).

What is a mention: `@` and the person's name, any case, not followed by a letter, digit, `_` or
`-` (so `@Al` is not `@Alice`). The relay's push uses `@(\w+)`; the client's test is the stricter
of the two.

What reaches the decision at all: only LIVE messages (`chat`, `federated_chat` since rung 2,
`dm_new`), never history or a mailbox page, so opening the app never replays old notices. Blocked
people never reach it (they are screened before a message is stored), and a room the protected
setup hides never notifies. Where each kind is raised (rung 2):

- **A reply:** a live `chat` line whose `reply_to.from` (the replied-to line's author, which the
  sender's client sets and the relay passes on) is the person's own key, from someone else. The
  desktop's background links did not read `reply_to` at all before; they do now
  (`engine/bg_connections.rs`). That `from` is the sender's claim, so a sender can make any line
  "a reply to you", which is no more than they could do by writing your name.
- **A contact request:** a live `dm_new` (or, on the website, a direct device-to-device DM) that
  newly lists its sender under Requests: a contact request whose pass checks out, or a DM the
  person's own "who can reach me" setting refused (both are listed there the same way). The
  desktop compares the Requests list before and after the DM is taken in (`engine/mailbox.rs`
  `on_new`, `engine/bg_connections.rs` `bg_dm_new`); the website passes `live` through
  `ingestContactRequest` and `reachScreenDm` (`web/chat/chat-privacy.js`). One found in a mailbox
  page (`dm_batch`) is listed, never notified; the website notified those until rung 2.
- **A shared room's line (`federated_chat`):** a mention, or every line in a room set to it,
  read as a local line (`engine/notify.rs` `federated_line`, `web/chat/chat-ui.js`). The frame
  carries the author's key (`from_key`, since 2026-10-22), so a line of the person's own said on
  the other server is theirs and a blocked author's is dropped. A frame older than five minutes is
  not offered: a link that catches up re-sends its numbered lines live
  (`relay/handlers/federation_log.rs`), and those are history in all but the frame they ride.

## 5. The controls

| Control | Lives | Default | Desktop | Website | Rung |
|---|---|---|---|---|---|
| Direct messages / Mentions / Task updates | server (synced) | on | Settings > Notifications; the DM cog | Settings > Notifications; the DM cog | 1 |
| Quiet hours (from, to, by the hour) | server (synced) | off | Settings > Notifications | Settings > Notifications | 1 |
| Desktop notices on or off | this device | on | Settings | the browser's permission | 1 |
| What a notice shows: nothing / who it is from / who and the message | this device | who it is from | Settings | Settings | 1 |
| Sound on or off, and which sound | this device | on, "Message" | Settings, with a Play button | the chat's sound menu | 1 |
| Show a test notice | this device | | Settings | | 1 |
| Mute everything: 1 hour, 8 hours, until I unmute | this device | | Settings; the tray's right-click (rung 2, part 2) | Settings > Notifications > Muted | 1 desktop, 2 part 1 web (built), 2 part 2 tray |
| Mute a server: 1 hour, 8 hours, until I unmute | this device | | its cog, a saved server's right-click | the server's bell | 1 |
| Mute a room | this device | | the room's right-click (a parked server's rooms too, since rung 2) | the room's bell, or its right-click | 1 desktop, 2 part 1 web (built) |
| Muted list, with Unmute | this device | | Settings | Settings | 1 desktop, 2 part 1 web (built) |
| Mute a conversation (a person) | this device | | the DM's right-click | the DM's bell, or its right-click | 2 part 1 (built) |
| Per-room level: every line / mentions / nothing | this device | mentions | the room's right-click; the rooms set otherwise listed in Settings > Muted, with Back to mentions | same | 2 part 1 (built) |
| Quiet-hours exceptions: friends' DMs, mentions | server (synced) | off | Settings, under quiet hours | Settings, under quiet hours (the unread DnD section and the "Notification Sound" switch removed) | 2 part 1 (built) |
| The in-app list: the Notices, counted on the chat button, with the four corners on the bell (a bell and its panel until 2026-12-18) | (memory only) | | the chat's list, on the Chat page and in the chat box | the chat page's list, and in the chat box | 2 part 1 (built) |
| Per-kind sound, or None | this device | the kind's own (data) | Settings > Notifications > Sounds, with Play | Settings > Notifications > Sounds, with Play (the chat's sound menu keeps on or off) | 3 (built) |
| Game events, per event | this device | per event in data | Settings, "Your home" | n/a (the website has no game) | 3 (built) |
| The always-allow list (calls and messages through quiet hours) | my devices (notes to myself), never a server | nobody | a DM's right-click; Settings lists it with Remove | a DM's bell or right-click; Settings lists it with Remove | 3 (built) |
| Notifications from one person: everything / only calls, mentions and replies / nothing (each kind's `person_level`, the candidate's `from_level`; checked right after the mutes) | this device, by identity (rung 2 of docs/design/per-person-controls.md: notes to myself) | everything | their profile card, "Your settings for <name>" (the always-allow switch is there too) | their profile card | per-person controls rung 1 (built 2026-11-03) |
| Show HumanityOS in the notification area (the tray) | this device | on | Settings | n/a | 2 part 2 (built) |
| Keep HumanityOS running in the background (after the game closes, beside the clock; needs the tray) | this device | off (closing the game ends HumanityOS) | Settings | n/a | base service piece 1e (built 2026-12-15; replaced 2 part 2's "Closing the window keeps HumanityOS running in the tray") |
| Stay connected while HumanityOS is closed (phone only: a foreground service, Android rung A4 in docs/design/platforms.md; shown in place of the two tray rows on a phone) | this device | off | Settings | n/a: a web page cannot hold a connection while closed; the website's notices come from Web Push | built 2026-11-20 |
| Show a line on the locked screen (phone only: off, a phone with a screen lock (a PIN, pattern or password) shows nothing of a notice while locked, `VISIBILITY_SECRET`, and a swipe-only lock shows it whole either way; on, `VISIBILITY_PRIVATE` with "Something new arrived" as the public version, which Android shows only where the phone's own "hide sensitive content" setting is on, as the hint says) | this device | on (since 2026-12-01, the operator: "For the tech illiterate default off might be bad") | Settings | n/a: the browser and the operating system decide what a locked screen shows of a Web Push notice | built 2026-11-20 |

On the website the DM rows and room rows had no menu at all, so rung 2 gives each the server row's
bell (shown on hover and focus, and always while muted, keyboard-reachable as a button with its
hint), opening the same menu a right-click on the row opens. The desktop marks a muted conversation
with the server row's muted bell at the end of its row.

### The tray (notification area) icon, rung 2 (part 2); the base service's since piece 1e

The operator, 2026-10-30: "Can we add the ability for HOS to run in the taskbar? Then we could add
to the right click menu a button for mute that opens to the available options."

**Built 2026-10-31 in the game; moved into the base service 2026-12-15** (docs/design/base-service.md,
rung 1 piece 1e: `src/base/tray.rs` makes the icon and takes its clicks, the pure look and menu are in
`src/notifications/tray.rs`). Checked against the code 2026-12-15. The game makes no icon and never
hides: its close button quits it, saved, and HumanityOS stays beside the clock only as the base
service, when the person chose "Keep HumanityOS running in the background". That switch replaced
"Closing the window keeps HumanityOS running in the tray" (the operator's "Yes" to retiring it,
base-service.md section 10), and with it went the game's hidden window: leaving the world and every
call as it hid, its slow tick, and the once-a-run "still running" notice (git history before
2026-12-15 holds them; BUG-220 tells why a hidden window had to close the microphone). What follows
is what runs now and why.

- **The crate: `tray-icon`** (tauri-apps, MIT OR Apache-2.0; 0.28.0 with `muda` 0.22.2 since the
  crate updates of 2026-12-06, `Cargo.lock`; what follows was checked on 0.26.1, 2026-10-31,
  `rust-version` 1.90, the tree builds with 1.99.1; menus through its sibling `muda` 0.21.2, same
  licence), default features off and `ksni` on (`Cargo.toml`). On Windows it uses `windows-sys`
  0.60/0.61, both already in `Cargo.lock`, so Windows builds only `tray-icon`, `muda` and
  `keyboard-types` new. On Linux the `ksni` feature (a StatusNotifierItem over D-Bus, pure Rust:
  `ksni` 0.3.7 and `zbus` 5) replaces its default `libappindicator`, which needs GTK 3 and the
  ayatana libraries installed on the Linux release runner. On macOS it uses `objc2`, already here
  through winit. `Cargo.lock` gained 37 packages (most of them `zbus` and its async stack, built on
  Linux only), every one MIT, Apache-2.0 or either, and `ksni` under the Unlicense (public
  domain). This PC cannot compile for Linux, so the release workflow (`build-desktop.yml`, run by
  hand on main at 22983c236, 2026-10-31, run 41232495715) is the check: the native release build
  passed on Linux x64, macOS arm64 and x64 and Windows x64. Compiled, not run: the tray, the
  `notify-send --action` click and the macOS paths have not been tried on those systems. The base service makes the icon on its event loop's thread once the loop has started (macOS's rule;
  `Tray::follow`, from `about_to_wait`). Its menu and click events go through handlers
  (`MenuEvent::set_event_handler`, `TrayIconEvent::set_event_handler`) that send each one to the
  base service's loop as an event (`BaseEvent::Tray`), which wakes it: the base service sleeps
  between events. The pointer passing over the icon is not sent. No `with_guid`: Windows binds an
  icon's GUID to the exe's path unless the exe is signed, and the person's exe moves with every
  version, which makes the icon fail to appear.
- **Who gets an icon:** a person's base service (a double-click, `just play`, the sign-in start),
  while "Show HumanityOS in the notification area" is on. A base service a script started (a rig, a
  boot check) gets none, so agents' boots never pile icons into the operator's tray (a force-closed
  process leaves its icon behind until the pointer passes over it). A rig that tests the tray sets
  `HUMANITY_TRAY=1` and ends gracefully, so the icon goes with it. Clicks on the game's own notices
  are a separate matter, served by the game (`engine/notice_clicks.rs`) until piece 1f moves the
  notices: the notice activator is ONE class id for every copy of the app (`REGCLS_MULTIPLEUSE`), so
  a rig serving it beside the operator's own game could be handed his clicks, and a script's game
  serves them only with `HUMANITY_NOTICE_CLICKS=1` (`notice_clicks::serves_clicks`; the critic's
  review of part 2, 2026-10-31); `just verify-tray` never sets it (docs/ai/game-boots.md).
- **A left click on the icon** is Play (a double-click too); the right click is the menu.
- **The menu**, every word by key: Play Project Universe (Show Project Universe while it runs); Open
  Chat; Unlock your identity or Lock your identity, as it is; Mute everything, opening to the same
  choices as Mute server (For 1 hour, For 8 hours, Until I unmute; and Unmute, with "Muted until
  14:00" as a line that cannot be clicked, while muted); Quit HumanityOS. Each line runs the base
  service's own handler for the matching pipe request (`src/base/mod.rs` `tray_line`), so the tray
  adds no path of its own; a rig reaches the same lines with `HumanityOS --tray <line id>` (`state`
  only reads), which prints the tray as it is after.
- **What the tray's Mute mutes: everything** (the whole app's notices, DMs included), as distinct
  from one server's Mute. It is the same state as Settings > Notifications > Mute everything, written
  through the base service's settings writer, so the game and every tool window take the change.
- **After the game stopped unexpectedly** (piece 1e, step 4, 2026-12-15): a game that ends with any
  exit code but 0 crashed, as the base service sees it (it started the game and waits on its
  process). While the icon is seen the base service stays, whatever the background setting, and the
  menu begins with "Project Universe stopped unexpectedly" (a line that cannot be clicked, and the
  tooltip's second line), Play reading "Start Project Universe again", and "Open the crash log"
  (game-crash.log in the text editor when this run added to it, else the run's game.log). After two
  crashes in a row with no good end between, it also offers "Start with the simplest settings" (the
  game started with `--simplest`: `engine/low_impact.rs` lays the unlisted `simplest` preset over
  that run, never saved, the person's frame rate and window kept; the lowest drawing settings, boxes
  for furniture and the smallest garment textures) and "Report this crash" (the Bugs page in a
  window of its own, `src/base/tool_window.rs` `BUGS_PAGE`, its title saying what happened, the
  category Crash and the Send my log panel open; nothing goes until the person sends it), and, for a
  version an update put in place that has never ended well, "Go back to the version before" (2026-12-23,
  [updater.md](updater.md): it asks first). Not called
  "safe mode": that word names Settings' blocking-and-safe-mode feature. Where no icon shows, the base
  service logs that nothing could offer it and ends with the game. A crash counted only as two in a
  row, not "while starting": the first frame is no sign of a good start, since a pages-first start
  draws the Boot page before the world and its graphics, which is where a setting breaks it.
- **Quit HumanityOS** asks the game, on its line to the base service, to save and close
  (`FromBase::Quit`: the same save as its close button, `engine/quit.rs` `save_before_exit`), and the
  base service ends once it has.
- **Closing the game quits the game.** With "Keep HumanityOS running in the background" on (off by
  default) and the icon SEEN, a base service started for the game stays after it, with Stay
  connected's duty (src/base/links.rs); otherwise it ends with the game (`end_if_done`). Seen means
  made AND, on Linux, a tray host registered with the StatusNotifierWatcher (`icon_can_be_seen`,
  asked through `busctl`, else `gdbus`, else `dbus-send`; none of them, or no watcher, is no host):
  tray-icon's `ksni` path assumes a host (`assume_sni_available(true)`, still so in 0.28.0), so the icon counts
  as made on a desktop with no tray at all, and a base service nothing shows would run unseen.
- **Closed by another program, the game quits, saved** (Windows): a WM_CLOSE POSTED to the app
  (taskkill without `/F`, an installer) is told apart by winit's message hook
  (`engine/event_loop.rs` `note_message`), because a person's close button and Alt+F4 SEND theirs
  straight to the window procedure, and logged as such. Agents close the operator's game that way so
  it saves (CLAUDE.md, "The operator's machine"). A close posted to winit's own message window (the
  only one `taskkill` finds while the window is hidden, as a hidden rig boot's is) counts too, and is
  kept from that window's procedure, which would destroy it: the second rig run of 2026-10-31 found a
  hidden game outliving `taskkill` until it was forced 15 s later.
- **The icon shows state:** a dot in the unread colour (`danger`, the chat button's count) at its
  top-right for notices not opened yet (the in-app list's unseen count), and the picture dimmed
  and grey with a bell and a slash at its bottom-right while everything is muted, both drawn by
  `notifications::tray::picture` (pure, tested) in theme tokens over the app icon at 32 pixels,
  only when the look changes. The tooltip says the same in words: "HumanityOS", "Muted until
  14:00", "Notices: 3 not opened yet" (the Notices row's own words, `chat_button::notices_label`), and "Your identity is locked" while it
  is (piece 1e), cut to Windows' 127 units. The same
  picture goes to Linux's tray. Not built, recorded for later: on macOS a short title beside the
  menu-bar icon (the count); and Windows' overlay badge on the taskbar button
  (`ITaskbarList3::SetOverlayIcon`), which needs `HICON` from the windows crate's
  `Win32_UI_WindowsAndMessaging`, its largest module and one the tree does not build yet, for what
  the tray icon already shows.
- **Linux desktops with no tray** (GNOME without its AppIndicator extension) show no icon: the
  desktop's rule. Settings says so on Linux, and there the base service does not stay in the
  background whatever the switch says (above).

## 6. Privacy (safe by default; the operator, 2026-10-09: "Security is definitely something we need to get right. We must protect the users.")

- **A notice shows who it is from, never what was said, unless the person turns that on.** A notice
  is seen by anyone near the screen, lands in screenshots and screen shares, and is KEPT by the
  operating system (Windows keeps them in its notification database, `wpndatabase.db`). The
  setting's own words say so. "Nothing" (only that something arrived) is one click away.
- **A DM's text exists only on the device.** DMs are sealed-sender: the server never sees the
  sender or the text, the app decrypts, and the notice is built on the device after that. The
  Web Push for a DM stays the generic "New message" with no sender, because the push service
  (Google, Mozilla, Apple) handles it.
- **A file's key never reaches a notice:** a file marker (whose text holds the key that opens the
  file) is shown as "Photo" or the file's name (`chat/reply.rs preview_of`), as the DM list does.
- **The mention push no longer carries the text** (it carried the first 100 bytes until rung 1).
- **The in-app list keeps what was said only by the person's choice** (rung 2): an entry holds
  the message only when "What a notice shows" shows it at the time it arrives, and it is drawn
  with the setting as it is now, so choosing "Only that something arrived" hides who at once.
  It is never written to disk; closing the app (or the tab) empties it.
- **A contact request's notice says who, never what:** its words are a claimed name and a pass,
  and the name shown is the member list's for the signed key, never the one it claims.
- **A notice cannot be made into something else:** every value is escaped for the toast XML (a
  name cannot add a button or a link) and for Linux's markup; control characters go; the title and
  body are cut to 80 and 240 characters. macOS gets the words as arguments.
- **The notification centre holds little:** a Windows notice expires on restart and replaces the
  previous one for the same conversation (its tag is a hash of the server and the conversation,
  not the name), and its click token names nothing (section 3, item 1).
- **What is written to the computer:** on Windows, the one per-user registration above, the first
  time a notice is shown (`HKCU\Software\Classes\AppUserModelId\UnitedHumanity.HumanityOS`:
  `DisplayName`, `IconUri`, and since rung 2 part 2, for a person's launch, `CustomActivator`, the
  notice activator's class id), and a copy of the app icon beside the person's data folder.
  Nothing else: no protocol registration, no `LocalServer32`, no shortcut. The tray icon itself
  writes nothing (Windows keeps its own record of icons it has seen, under its notification-area
  settings, as it does for every program with one).

## 7. Where each setting lives, and why

- **Synced (the server's `notification_prefs` row)**: the three switches, quiet hours, and (rung 2)
  the two quiet-hours exceptions. The server's Web Push must honour them (it now does for the
  switches), and a person expects the same quiet hours on every device. The desktop asks for them
  at every sign-in and sends a change to EVERY server it is signed in to, so each one's pushes
  agree.
- **The exceptions' columns (rung 2, 2026-10-31):** `quiet_friends INTEGER NOT NULL DEFAULT 0` and
  `quiet_mentions INTEGER NOT NULL DEFAULT 0`, in the CREATE TABLE for a fresh database and added
  to a live one by guarded ALTERs right after it (`storage/mod.rs`; nothing in the schema batch
  names them, BUG-046; a pre-migration-shape test, `opens_a_pre_rung_2_database_and_migrates_it`).
  On the wire `update_notification_prefs` carries either as an optional boolean (absent: kept),
  and `notification_prefs_data` always carries both; a client reads a missing or malformed one as
  OFF, because an exception lets more through quiet hours.
- **What the server can and cannot know, for the exceptions.** The devices apply them (the
  desktop, and the website's open chat tab), through THE rule. For its own Web Push the server
  knows when a push is a mention, so the mentions exception is one it can apply. It can NEVER apply
  the friends exception to a DM: DMs are sealed-sender, so the server does not know who sent one,
  and the design keeps it that way rather than tell it (that would hand every server the
  person's social graph, which the 2026-08-24 follows removal took back). So the server's answer
  is written down in code, `NotifPrefs::push_comes_through_quiet_hours`: a mention with the
  mentions exception on, yes; a DM, never, whatever the friends exception says. Today the server
  applies no quiet hours to a push at all, because it does not know the person's clock (rung 4
  gives it that and reads this answer), so a push the switches allow comes at any hour; the
  website's Settings says so under quiet hours.
- **A change names only what it changes (2026-10-30).** `update_notification_prefs` carries the
  switches that changed; every one it leaves out keeps its stored value, and quiet hours sent as
  null are cleared (storage/notification_prefs.rs `NotifPrefsChange`). The server answers every
  connection of that person with the whole stored set. No client writes before the server has
  answered it: the desktop's controls wait (`synced_frame` is `None` until then), the website's DM
  cog says it is still asking, and the website's Settings page, which has no socket, queues just
  the switch that changed (`hos_notify_pending`) for the chat to send. Before this, the server
  replaced all five values, a missing switch counting as on, so one click on the website's DM
  cog in a browser that never opened Settings wiped the person's quiet hours and turned mentions
  back on, on every device.
- **This device** (the desktop's `config.json` `notifications`; the browser's localStorage):
  desktop notices, what a notice shows, the sound, mutes, and (rung 2) each room's level. What a
  notice may show depends on the screen (a shared family computer, a phone), and a sound is the
  device's. Mutes are kept locally in rung 1; rung 4 tells each server about its own mutes only,
  so its pushes stop too (a server learns that it was muted, nothing about other servers).
  - The desktop: `notifications.mutes.people` (`dm:<key>` -> until) and
    `notifications.room_levels` (`<server>|<room>` -> `all` | `nothing`; mentions is no entry),
    both `#[serde(default)]`, so a `config.json` from before them loads with none.
  - The website: `hos_notify_mutes` gains `people`; `hos_notify_levels` holds the levels; and
    `hos_notify_names` keeps a muted conversation's name beside its mute, for the Settings page's
    Muted list (that page has no DM list of its own), removed with the mute.
  - Rung 3: each kind's sound (`config.json` `notifications.sounds`, the website's
    `hos_notify_sounds`) and each game event's switch (`notifications.events`), only what differs
    from the data file's default; they are the screen's and the speakers'.
- **The always-allow list (rung 3): the person's, on their own devices, never on a server.** It
  names who may wake them, a social edge the server must not hold (the 2026-08-24 follows removal
  took the last one back), so it is not a `notification_prefs` column: it travels as notes to
  oneself (section 11) and is kept by identity in `config.json` `notifications.quiet_allow` (and
  `quiet_allow_unsent`, the notes waiting for a connection) and in the website's
  `hos_quiet_allow` (`hos_quiet_allow_unsent`, `hos_quiet_allow_names` for the Settings page's
  list).

## 8. Accessibility

- Never sound alone: every notice is also a toast (read aloud by Narrator, Orca and VoiceOver) or,
  focused, the unread dot; rung 2 adds the in-app list (built: the Notices' row and the chat button say its count to
  a screen reader, "Notices: 3 not opened yet") and the taskbar flash (part 2) for people who cannot hear
  it.
- Every control has its plain-language hint by key (`notifications.*_hint`) and is reachable by
  keyboard; the mute lengths are menu items, not a slider. The tray's menu is the operating
  system's own (keyboard and screen readers as every tray menu), its tooltip says its state in
  words, and the taskbar flash (built) is the cue for a person who cannot hear the sound.
- No flashing: the web title alternates every 2 seconds, well under three flashes a second.
- The test notice lets a person check what they will get, without waiting for a message.

## 9. Budgets

- **Per frame, idle: nothing new but constant-time reads.** The decision runs only when a live
  message arrives, inside the socket pump that already handles it. The per-frame work is two
  `Option::take` checks (a test notice asked for, a sound preview asked for) and, since rung 2, the
  chat button (the header's bell until 2026-12-18; with the four corners the bell beside WIP): it reads the list's unseen count (a counter kept
  as entries come and go, never a walk of the list) and paints a few shapes and at most three
  characters. The Notices, while they show, lay out their entries (at most 100, in a scroll area). The worker thread sleeps on its queue.
- **Per live room line (rung 2):** every live line of a listed room now becomes a candidate (a
  mention, a reply, or an ordinary line), because "every line" is the person's choice per room and
  the rule is the only place that knows it. A line in a room at the default level stops at
  `room_level`, the sixth check, after a few comparisons and one map lookup; the candidate's
  build is a handful of short strings. No new work per frame, and none per DM.
- **Per notice:** one pure decision, one string build, one queue send, and one entry in the list
  (a fold is a scan of at most 100 entries). The toast itself costs the worker a COM call
  (Windows) or a process start (Linux, macOS), never the frame.
- **The tray (rung 2, part 2; the base service's since piece 1e):** the base service runs no
  frames: it sleeps until an event wakes it (a menu or icon click, a pipe request, a connection, a
  mute running out), and on each wake brings the icon up to date in constant time when nothing
  changed (`src/base/tray.rs` `Tray::follow`, from `src/base/mod.rs`). The picture, tooltip and menu
  are rebuilt only when the look or the language changes (a 32-pixel picture, under a millisecond);
  the app icon is read once, when the icon is made. The game's own share, per frame, is the
  notices' clicks and the dev request check (`engine/notice_clicks.rs` `pump`); in the world the
  banner adds one card's layout while it shows. Checked against the code 2026-12-16.
- **Hidden:** since piece 1e the desktop game no longer hides into the tray (its close button quits
  it). A phone app off the screen still draws no frame and does no GPU work, reading its sockets four
  times a second (`engine/event_loop.rs` `TICK`).
- **Rung 3, per frame:** one lock of the game-event list (as the sound list already has) and a
  look at the folder only when it holds something (at most 16 kinds), and one comparison for a
  ringing call. Per game event: one push onto that list, at a transition, never every tick. On the
  relay, per task change: the rows the handler already reads (one more read before an enum edit
  or move), one name lookup, a send per recipient's socket, and a push only for a recipient with
  none open. Network: one `task_notice` per recipient per change; game events never leave the
  device.
- **Network: no new polling, no new routes.** One `get_notification_prefs` per sign-in (before:
  one when a popup first opened), one `update_notification_prefs` per change to each connected
  server. The relay adds one primary-key read of `notification_prefs` per push it would send.
  Rung 2 adds two booleans to the two existing messages and nothing else.

## 10. What the platforms decide (PLATFORM HOLDERS' RULES)

- A browser shows notifications only after the person allows them, and only while it runs; an
  iPhone delivers Web Push only to a site added to the home screen (Apple's rule). The website
  says so where notifications are turned on.
- macOS attributes an `osascript` notice to Script Editor. A notice under HumanityOS's own name
  needs a signed app bundle (Apple's rule for `UNUserNotificationCenter`), which arrives with the
  signed macOS build (rung 5).
- Windows' Focus Assist (Do not disturb) silences our notices like everyone's, which is right.
- Android (2026-11-20) stops an app that is not on the screen; staying connected needs a
  foreground service, and Android requires it to show a notification for as long as it runs
  (Google's rule). Android 13 and later show no notices until the person allows them; the phone's
  Settings asks when staying connected is turned on and says so when they are blocked.
- Android (2026-12-04, BUG-462) tells an app about a restart only after the phone's first unlock
  (BOOT_COMPLETED; Google's rule: the app's folder cannot be read before it). Staying connected
  then comes back by itself when the identity opens without the person; with a passphrase or a
  Quick PIN it needs the app opened once, and Settings says both under the switch
  (`notifications.battery_restart`).

## 11. The rungs

**Rung 1 (2026-10-30, built):**
- The kinds, mute lengths and sounds as data (`data/notifications/notifications.json`).
- THE decision as a pure function on both apps, with the shared cases.
- The desktop: OS notices for DMs (the active server and every saved server signed in) and
  mentions (the same), on Windows, Linux and macOS; the sound through the same decision; the
  synced switches asked for at every sign-in and sent to every connected server.
- Mute server (1 hour, 8 hours, until I unmute) from the active server's cog and a saved
  server's right-click, a muted mark on the server row; Mute room from a room's right-click.
- Settings > Notifications, rebuilt from keys: this device (desktop notices, what a notice shows,
  sound and which, Play, Show a test notification), what notifies you (the synced switches,
  quiet hours by the hour), Mute everything, and the muted list with Unmute.
- The website: notices only for DMs and mentions, honouring the synced switches, quiet hours,
  mutes and what a notice shows; Mute server on the server row; "A notice shows" in Settings
  (the unread "Message Preview" removed); the DM cog flips the synced DM switch as the desktop's
  does, from what the server holds and sending only that switch; quiet hours written as "22:00".
- The relay: a push only when the person's switch for it is on; the mention push without the text.

**Rung 2** is built in two parts. Part 2 needs the game booted to verify each piece, so it is a
separate increment.

*Part 1 (2026-10-31, built):*
- The in-app list (section 3, item 3): the bell, its count and the panel on both apps (since
  2026-12-18 the Notices in the chat, counted on the chat button); the rule's
  `list` answer; entries opening their conversations.
- Mute a conversation (a DM's right-click on the desktop; a DM's bell or right-click on the
  website), with the new reason `person_muted` in both twins and in the shared cases.
- The website's Mute room (a room's bell or right-click), Mute everything and the Muted list with
  Unmute in Settings.
- The per-room level (every line, mentions and replies, nothing; mentions by default) from a
  room's right-click on both apps, a parked server's rooms included on the desktop, with the new
  kind `room_line` and the new reason `room_level`; the rooms set otherwise are listed in the
  Muted card with Back to mentions.
- The reply and contact-request kinds, and Commons (`federated_chat`) lines, raised from live
  messages only (section 4, last part).
- The quiet-hours exceptions (synced; section 7 for the columns and what the server can and
  cannot know), in Settings on both apps. On the website they replace the unread Do Not Disturb
  section (presence, status, its own quiet hours and exceptions, none of which anything read) and
  the "Notification Sound" switch, removed outright.
- On the way: the desktop's parked-server mention candidates now carry the server's normalised
  address, as the mutes name it (they carried the saved address as typed, so a server saved with
  a trailing slash never matched its own Mute server).

*Part 2 (2026-10-31, built):*
- The tray icon ("The tray", after section 5), with its Mute everything menu (Settings' own mute),
  Open and Quit, the icon's muted and unread looks and its tooltip; none for a script's instance.
- The close-to-tray choice (off by default): the world left and saved, no frame while hidden, the
  sockets read four times a second through the frame's own network pump (moved out of `lib.rs`
  into `engine/frame_net.rs` for it), the once-a-run notice, and a close from another program
  always quitting.
- A click on an operating-system notice opens its conversation: Windows through the notice
  activator (a COM class, section 3 item 1, and why not `humanityos://`), Linux through
  `notify-send`'s default action, the website through the browser notice's `onclick`.
- The in-world banner and the taskbar flash, through the rule's answer and `clicks::cues`.
- Two leftovers of part 1: the bell's panel left open on entering the world was still open on
  return (the page check ran only while the header was drawn; `notice_panel::keep_to_header` ran
  every frame since; both went with the panel, 2026-12-18, the Notices being a place in the chat), and the burst guard's time was keyed by the conversation without its server
  (two servers' "general" rooms shared one five seconds; `decide::burst_key`, which the Windows
  notice's tag now hashes too).
- For a rig, the dev IPC's `debug/notice_request.json` (`debug/tray_request.json` until piece 1e,
  2026-12-15) does what each click does (the window's close, a click on a notice by its token, a
  made-up notice, a sandbox setting) and reports the window and the notices in
  `debug/notice_done.json` (engine/notice_clicks.rs); the tray's own lines are the base service's,
  `HumanityOS --tray <line id>`.
- The critic's review of the merged part 2 (2026-10-31), each fixed in its own commit: closing
  into the tray leaves every call and voice room and closes the microphone; no banner on a
  broadcast window; a Commons room keyed once whichever carrier brings its line; no hiding where
  the window cannot hide (Wayland) or the icon cannot be seen (Linux with no tray host); a
  script's instance serves notice clicks only with `HUMANITY_TRAY_CLICKS=1` (`HUMANITY_NOTICE_CLICKS=1` since piece 1e); the "still running"
  notice's rule against mutes and quiet hours decided and written down; and the hidden-window
  chain under a committed rig, `just verify-tray` (scripts/verify-tray.js, judged by
  scripts/lib/tray-judge.js, its test breaking each link).

*Still later, recorded:* Windows' taskbar overlay badge (section 5, "The tray"), macOS's menu-bar
count, a click on a notice after the app has quit starting it (rung 5, with Reply), Linux's click
through D-Bus (rung 5), and staying in a call while in the tray (section 5, "The tray": the voice
pump in the hidden tick and an "in a call" tray state, both needed together).

**Rung 3 (planned and built 2026-11-01):** task, call and game-event kinds (the relay sends task
events; the tasks switch finally does something; game events per event, from data, raised by the
simulation's systems through the existing `sfx_events`-style channel); per-kind sound. The whole
rung, decided before it was built (the call's quiet hours re-decided by the operator the same day),
and built as written except where *As built* says:

*Task: a task given to you, or a task of yours changed.*
- **What the relay sends.** Every path that changes a board task (the chat's `task_create`,
  `task_update` and `task_move`, the raw `task_update` the website's Tasks page sends, the bot
  API's `POST` and `PATCH /api/tasks`) ends in one function, `relay/handlers/task_notice.rs`,
  given the task as it was and as it is. Its pure core, `task_notice::change`, answers `assigned`
  when the task's assignee is newly someone (set, or changed to another name; compared trimmed and
  without case) and `changed` when the task keeps its assignee and its title, description, status
  or priority changed. A comment, a delete and a move between projects are not notices in this
  rung. The assignee is a name, the board's own field (a person types it), so the recipients are
  the keys registered under that name on this server (`keys_for_name`, the registry the mention
  push uses), never the person who made the change.
- **On the wire:** `task_notice` to each recipient's own sockets (`target`, filtered in the send
  loop like `notification_prefs_data`): the task's id and title, `change`, its status, and who
  changed it (their name and key). Not signed: the board is this server's own record, and the
  client already takes the task list from the same socket unsigned, so a signature would prove only
  that the server sent it, which the socket already does. A signed actor would need the change
  messages themselves signed by the actor's client, which they are not (a later rung, if tasks
  ever federate). No table is added: the notice is worked out from the `project_tasks` row before
  and after the change (CLAUDE.md, "The removed tables stay removed").
- **The relay's Web Push** for a recipient with no socket open, when their `tasks` switch is on
  (`PushKind::Task`, the switch that until now did nothing): "A task was given to you" or "A task
  of yours changed", "Open HumanityOS to see it.", tagged per task, opening `/tasks`. Neither the
  task's title nor who changed it: the push services carry it.
- **Found on the way: the raw task handlers had no role check.** The chat's enum handlers ask for
  a moderator or admin to create, edit or move a task, but `task_create`, `task_update` and
  `task_comment` are matched as raw messages first, so those checks never ran and anyone signed in
  could create a task or edit any task (title, status, priority, assignee). With this rung every
  such edit would also ping its assignee, so the hole would become a way to page anyone. The raw
  handlers now ask for exactly what the enum handlers do (create, edit, move: a moderator or
  admin; a comment: verified, donor, moderator or admin). BUG-221.
- **On the devices:** the desktop (the active server's socket, and each saved server's
  background link) and the website's chat tab turn a `task_notice` into a `task` candidate: its
  conversation `task:<id>` on that server, its sender who changed it, its text the task's title
  (shown only with "who and the message"), mine when the change was mine (another of my devices).
  A new scope, `server`: a server's mute stops it (a task board is a server's), no room level
  applies, and a conversation mute does not (the conversation is the task). No quiet-hours
  exception: a task can wait for the morning. A click, or opening its entry, goes to the Tasks
  page on that server (the desktop switches server as a chat entry does) with the task open; the
  website opens `/tasks?task=<id>`.

*Call: a call ringing (the rung-2 table's "rung 3 decides").*
- **Raised where the ring is taken,** only when it rings: the desktop's `call_relay::on_ring` once
  the ring passed "who can reach me" and the person is idle; the website's `voice_call` ring when
  idle and not ignored. A busy ring stays the missed-call line it is, with no notice.
- **Quiet hours: the operator decided it (2026-11-01, verbatim):** "I like the default being calls
  don't go through on quiet hours unless I specifically add users to the always allow list. We
  should include that information in the quiet hours gui element thing." So a call does NOT come
  through quiet hours, and no kind-wide exception lets one through (the `friends` exception stays
  what it was, friends' direct messages only); the one way through is **the always-allow list**,
  people the person adds themselves, nobody by default (below). (This replaces the plan's first
  answer, written the same morning before the operator's: a friend's call with the friends
  exception on.) What the rule holds back is the notice and the sound, never the call: with the
  window open the ringing screen still shows, so a person at the screen can answer at any hour.
- **The always-allow list** ("Always allow during quiet hours"): people, by their identity key,
  whose calls AND direct messages come through quiet hours. Both, not calls alone, because the
  list names a person rather than a kind: someone trusted enough to ring at 3 in the morning is
  trusted to write then, and "always allow" read as "except their messages" would surprise. It
  covers the person kinds (their DMs, their calls, a contact request from them); a mention of you
  by them in a room stays the room's (the mentions exception covers it), and a mute still holds
  (mutes are checked first, as with every exception).
  - **Client-held, never on a server.** Who may wake you is a social edge as sensitive as a
    friendship, so no server stores or learns the list (CLAUDE.md, "The removed tables stay
    removed"). It travels between the person's own devices the house way, as notes to oneself, the
    way the block list and the choice for each friend do: a sealed DM from me to me whose text is
    exactly `[[hum:quiet-allow:v1]]<key>/on` or `/off` (`CTL_QUIET_ALLOW`, both twins, one test
    vector), sent to my own mailbox on every server I am connected to, kept for the next
    connection when none is. The note's signed time decides: per person the newest note wins
    (`notifications::allow`), so a note delivered again, or two devices' changes arriving out of
    order, settle the same on every device. Kept on the desktop in `config.json`
    `notifications.quiet_allow`, by identity (beside the mutes, which name conversations the same
    way; rung 4's encrypted local store takes both), on the website in `hos_quiet_allow`.
  - **How a person adds someone:** the conversation's own menu, "Always allow during quiet hours"
    (the desktop's DM right-click, the website's DM bell or right-click), the same place Mute
    conversation is; Settings lists everyone on it under quiet hours, each with Remove.
  - **Said in the quiet-hours control itself** (the operator's second sentence): the switch's own
    hint is "Between these hours nothing notifies you and calls do not ring, except what you let
    through below.", and under it, always shown: "Calls and notices wait until quiet hours end,
    except from the people on your always-allow list. To add someone, open their conversation's
    menu in Chat and choose Always allow during quiet hours." Below the hours come, as one list of
    what may still come through: the people always allowed (calls and messages, each with Remove),
    then "Friends' messages come through" (its hint says their calls still wait and points to the
    list), then "Mentions and replies come through".
- **Mutes:** Mute everything stops a call's notice and its ring; muting the conversation with
  that person stops their calls' notices too (scope `person`, conversation `dm:<their key>`). The
  ringing screen still shows.
- **Its words:** "{{name}} is calling"; with "only that something arrived", "Someone is calling";
  the body is always "Open HumanityOS to answer or decline it." (a call has no message to show).
- **A click answers nothing.** It shows the window (from the tray too) and opens the DM with the
  caller, where the ringing screen is drawn over the page with Accept and Decline. Nothing is sent
  until the person presses one.
- **No double ring.** The desktop's ringing screen made no sound at all, so the notice's sound is
  the ring. On the website the ring's own chime, and the service worker's separate "Incoming call"
  notice (which ignored quiet hours, mutes and what a notice shows), are replaced by the rule's
  answer. In the world there is no banner for a call (the ringing screen is already over the world);
  the taskbar flash stays.
- **The ring repeats** while the call rings: the kind's sound every 3 seconds, for at most 45 (the
  caller gives up at 30; the rest covers a hang-up that never arrives). One comparison a frame.
- **Withdrawn when the ring ends,** however it ends (answered, declined, the caller's hang-up or
  give-up, a block, the window closing into the tray): the desktop watches for the ring to go and
  then stops the sound and withdraws the operating system's notice (a call has no banner). Windows
  removes it from the screen and the notification centre (`ToastNotificationHistory`, by its tag
  and group); Linux's `notify-send` cannot close a notice it showed, so a call's notice expires by
  itself after the ring's 45 seconds (rung 5's D-Bus closes it); macOS's `osascript` cannot
  withdraw one (rung 5). The website closes its browser notice on every way out of ringing.
- **The burst guard is not for rings:** a kind's `burst` (data; true unless set) says whether the
  five seconds apply. A call's is false: a ring is one event per call, so a DM two seconds before
  it must not hold it back, and its repeats are the engine's, not new notices.

*Game events, per event, from data.*
- **The rows:** `game_events` in `data/notifications/notifications.json` (infinite-of-x: a new
  event is a row plus the line of the system that raises it): its id, `built`, `on` (its default
  on this device), `every_secs` (the fold's interval), the page a click opens, and its words by key
  (a title; a body, one and many, with `{{n}}` and `{{where}}`, "your home" when an event has no
  place).
- **The channel:** `systems::push_game_event(data, id, where)`, beside `push_sfx_event`: a
  DataStore list the engine drains each frame (`engine/notify.rs`), a no-op where it is not
  registered (the relay, a lib test). Nothing is networked: an event is this device's.
- **The starting set, each raised by real code at a transition:** `crop_ripe` (the farming tick, a
  crop's stage reaching its last, ripe one; `where` its grow area), `water_low` (the plumbing tick,
  the home's tanks falling under a tenth of their capacity, once per crossing), `short_of_air`
  (the body's tick, the player's body only, `hypoxia` or `suffocation` newly on: blood oxygen under
  half, in vacuum or air that cannot be breathed), `hungry` and `thirsty` (the same tick, newly on;
  off by default, since the HUD shows them). The home's carbon dioxide and its power are not in it: no harm limit for the home's air
  is in the data yet, and the fleet supply is unlimited in early development, so nothing could
  honestly say either was running out.
- **Folding and the rate (section 9):** `notifications::game::Folder`, pure. The first event of a
  kind opens a two-second gather; at its end ONE notice carries the count and the first place
  ("12 crops are ripe, the first in Tower 1"); after it nothing more of that kind for `every_secs`,
  and what arrives meanwhile is counted into the next one. A farm of 2,000 crops ripening in one
  tick is one notice. At most 16 kinds wait at once.
- **The rule:** a new reason, `event_off`, after `kind_off`: an event the person turned off on this
  device, or one off by default and not turned on. An event the file does not have is
  `unknown_kind`. Scope `game`: no server, room or conversation mute applies, Mute everything does,
  and quiet hours hold (no exception: a ripe crop at 3 in the morning can wait).
- **Words:** "only that something arrived" says "Something in your home needs you"; otherwise the
  event's own title and body. There is no sender, and nothing private in them.
- **Settings:** a card "Your home" with a switch per event (`config.json` `notifications.events`,
  only what differs from the default). The website has no game, so its Settings lists none.
- **A click, or opening its entry,** opens the event's page (`opens`, a page id), or the world.

*Per-kind sound.*
- Each kind's `sound` in the data file, an id among the file's `sounds` (each an entry in
  `data/sounds.toml`, files already in `assets/audio/ui/`). Settings > Notifications > Sounds: a row
  per built kind, choosing one of them or "None", with Play, on both apps. The desktop keeps the
  choices in `config.json` `notifications.sounds` (only what differs from the default); rung 1's
  single sound choice (`sound_id`) is replaced outright. The website keeps them in
  `hos_notify_sounds` and plays the same files (from `/assets/`), falling back to its synthesized
  chime where the browser cannot play one; the chat's sound menu keeps "Play a sound" and its list
  of synthesized sounds goes, pointing to Settings instead.
- **In the rule:** `sound` is false when the kind's sound is "None" (both twins, shared cases). The
  "Play a sound" switch stays the master.
- No sound was downloaded or added: the three in the file (Message, Alert, Bright) plus the two
  quieter interface sounds already shipped (`sfx.menu_open` as "Soft", `sfx.inventory_pickup` as
  "Pop") are the choices.

*Budgets (section 9).* Per frame: one lock of the game-event list (as the sound list already is),
a look at the folder only when it holds something, one comparison for a ringing call. Per task
change on the relay: the before and after rows the handler already reads, one name lookup, a send
per recipient's socket, a push only for one with no socket. Network: one `task_notice` per
recipient per change, no polling, no new route.

*As built (2026-11-01), where it differs from or adds to the plan above:*
- There is no banner for a call at all, so the ring's end has none to drop.
- The raw `task_create` dropped the assignee and project the website's form sends (every task made
  there was given to nobody, in the default project): it keeps them now, since "given to you at its
  creation" is the commonest task notice.
- `relay/relay.rs` was at its file-size budget, so the Web Push send moved out unchanged into its
  child module `relay/push_send.rs` (the budget lowered to 6,340, `tests/file_size_ratchet.rs`).
- The website's two service-worker notices in `chat-voice-calls.js` went: the ring's (it ignored
  quiet hours, the mutes and what a notice shows) and a `private` frame's (the relay sends those as
  `system`, so it never fired). A busy ring there is a missed-call line and no notice, as on the
  desktop.
- The desktop's Tasks page does not follow the board's live changes, so a click on a task notice
  asks the server for the task list afresh and opens the task once it is there (`task_open_id`).
- Where the desktop raises each: the task notice from the active server's socket
  (`frame_ws_poll.rs`) and every saved server's link (`bg_connections.rs`); the call from the ring
  (`call_relay::on_ring` returns whether it rang); the game events drained in `engine/notify.rs`
  `pump` (frame and hidden tick alike), the ring's repeat and withdrawal in `pump_ringing`.

*Tests* (each test's comment says how it was seen red, where it was): the new shared cases (a task
through a muted server, a call held by quiet hours even from a friend with the friends exception
on, a call and a DM through them from someone on the always-allow list, a mention from that person
still held, a call two seconds after a DM, an event off by default and turned on, a kind whose
sound is None), on both twins; `task_notice::change` and the recipients; the relay's push decision
for tasks (`PushKind::Task`); the raw handlers' role check; the folder (2,000 events, one notice;
the interval; the cap); the call notice withdrawn on answer, decline and end; the raisers (short
of air once, for the player only; water low once per crossing); the per-kind sound and event
switches round-tripping through `config.json`.

**Rung 4:** sync: each server told its own mutes, so its Web Push honours them; quiet hours for
pushes (the device's UTC offset kept with the preferences, or the service worker checking its own
copy); what a push shows, synced, default nothing; the in-app list kept in the encrypted local
store; one set of preferences across all of a person's servers (written to each, newest wins).

**Rung 5:** Linux through D-Bus and the desktop portal; macOS through `UNUserNotificationCenter`
in the signed bundle; Reply and Mark read on desktop notices, as `sw.js` has on the web; Windows
notices grouped per conversation in the notification centre.

## 12. Gates

- `cargo test --lib notifications` (through `just test-lib notifications`): the shared cases, quiet
  hours, mutes, mention matching, toast XML and argument escaping, the data file's keys all in
  `en.json`, the settings round trip through `config.json`; since rung 2 the list (folds, unseen,
  the cap, text only by choice), conversation mutes and room levels, the Notices' count, the room-
  line, federated, DM-friend and contact-request candidates (`engine/notify.rs`), and the
  exceptions' parse (`engine/ipc_parse.rs`, off unless the server says on).
- `node --test scripts/tests/notify-rules-web.test.js`: the website's twin on the same cases.
- `node --test scripts/tests/notify-list-web.test.js` (rung 2): the chat's glue to the rule (the
  list, the exceptions, the mutes and levels, the kinds, live-only contact requests and Commons
  lines) and Settings' exceptions and Muted list.
- `src/relay/storage/notification_prefs.rs` tests: a push only when its switch is on; the
  exceptions kept by a change that leaves them out, and never a DM through quiet hours on the
  server's side; a pre-rung-2 database migrating. `relay/handlers/msg_handlers_notif_prefs_tests.rs`:
  the exceptions on the wire.
- Snapshots: `just snapshot notification_settings` (now with the exceptions and a muted
  conversation and room level), `just snapshot chat_muted_server`, and since rung 2
  `just snapshot notification_bell` and `just snapshot notification_panel` (the bell and its
  panel, replaced 2026-12-18 by `just snapshot chat_button`, the chat button with a count, and
  `just snapshot chat_notices`, the Notices open on the Chat page); since part 2 `just snapshot notice_banner`
  (the in-world banner under the compass), and `notification_settings` shows the tray switch and
  "Keep HumanityOS running in the background".
- A real notice cannot be snapshotted: Settings > Notifications > Show a test notification is how
  a person (and the operator) checks one, and a failure is logged to `game.log` with Windows'
  error code.
- Rung 2, part 2: the tray's menu, tooltip and picture, a notice's click token and what it opens,
  the cues, the launch attribute's escaping and Linux's action arguments
  (`notifications/tests.rs`); the burst guard across servers
  (`engine/notify.rs`); the panel shut off the header (the panel removed 2026-12-18); every way out of the
  frame loop saving, the tray's Quit included (`engine/quit.rs`); the website's notice click
  (`notify-list-web.test.js`, test 8). A real tray, a real click and a real flash cannot be
  driven by a test: since piece 1e (2026-12-15) `just verify-tray` launches the base service and the
  game with `HUMANITY_TRAY=1`, drives the tray with `HumanityOS --tray <line>` and the game through
  `debug/notice_request.json`, reading the tray's answers, `base.log` and `game.log`; a person checks
  them by hand (Settings > Notifications, then right-click the icon beside the clock, click a
  notice).
- Rung 3 (2026-11-01): the shared cases grew to 98 (tasks, calls, the always-allow list, game
  events, a kind's sound); `notifications::allow` (the note's bytes, the newest note winning),
  `notifications::game` (2,000 events one notice, the interval, the cap), the settings round trip
  with sounds, events and the list, the data file's sounds and event words (`notifications/tests.rs`);
  `engine/quiet_allow.rs` (only my own note writes the list); `engine/notify.rs`
  `a_ringing_call_rings_again_and_ends_however_the_ring_ends` (the ring repeats and its notice is
  withdrawn when answered, declined, hung up, replaced or timed out) and
  `a_folded_game_notice_says_how_many_and_where`; the raisers, `systems/food.rs`
  `going_short_of_air_is_one_game_event_for_the_player` and `systems/plumbing.rs`
  `water_running_low_is_one_game_event_per_crossing`; the relay's
  `handlers/task_notice_tests.rs` (what a change means, who is told, the board's role check,
  BUG-221) and `storage/notification_prefs.rs` (`a_task_push_needs_the_tasks_switch`);
  `node --test scripts/tests/notify-rung3-web.test.js` (the website's glue: the list and its notes,
  a ring and its withdrawal, a task notice, a kind's sound).
- `just verify-tray` (since the critic's review, 2026-10-31; rewritten for the base service's tray
  2026-12-15): two plain launches, each a base service and a game, judged link by link (the menu,
  Mute everything from it, the close button saving and quitting the game, the base service staying
  or ending as chosen, the tray's Play and Quit, `taskkill`; scripts/lib/tray-judge.js; `node --test
  scripts/tests/tray-judge.test.js`, in `just rig-tests`, breaks each link alone).
- What the rigs showed on 2026-10-31, before piece 1e moved the tray (four boots of the release exe with `HUMANITY_TRAY=1`, game.log
  and `tray_done.json` read): the icon made and the activator served; a made-up mention through
  THE rule stopped at `not_loaded` (no server in the sandbox), and past it with `force` it made a
  real toast, the dot and "Notices: 1 not opened yet"; the per-user registration gained
  `CustomActivator`; another process calling the activator by its CLSID with that notice's token
  (as Windows does on a click, with no `LocalServer32` registered) opened Chat on the
  conversation; closing from the world saved it, put the title screen in front, hid the window (no
  frame for 15 s, no CPU used in 5 s, the reconnect countdown still running), and showed the
  "still running" notice once; Mute for 1 hour from the menu wrote `everything` in `config.json`
  and turned the menu into "Muted until 11:09" and Unmute; the icon brought the window back
  (frames again); Quit while hidden saved and shut down cleanly; `taskkill` without `/F`
  (`game_close`) closed it gracefully both hidden and shown with closing-to-tray on. The two
  findings (a background launch's window stayed on screen; `taskkill` did not reach a hidden
  window) were fixed and re-run. A script's launch (the runtime gate) logs "tray: none for this
  instance". The banner is `just snapshot notice_banner`.

## 13. Reaching a closed phone, a tap that opens the conversation, a link that joins a server (2026-11-30)

The village pilot's gaps C1 and C10 (docs/design/mobile-pilot.md): in a village using the phone app
for chat, a message must reach a person whose app is closed, a tap on its notice must open that
conversation, and joining the village server must not mean typing its address.

**What was built.**

1. **The first run offers staying connected, once** (`src/gui/pages/title_stay.rs`). On a phone,
   right after the person chose a server on the server step (with no server, nothing could
   arrive), a step between the identity step and the ready step asks "Get messages while
   HumanityOS is closed?" with what it does and costs in plain words (a small connection stays
   open, a little battery, a notice in the bar while on; messages come from their own server, not
   through Google or anyone else) and Turn on or Not now. It stays OFF unless they press Turn on,
   which asks Android to allow notifications and starts the service at once, while the app is on
   the screen (Android 12 and later refuse it from the background). Settings, Notifications keeps
   the switch. The step is numbered 4 so everything that names the ready step 3 is unchanged.
2. **A tap on a message notice opens its conversation.** The notice carries its place (server,
   conversation, room; `notifications::clicks::Place`) on its PendingIntent to a small activity of
   the app's own, `Arrive` (android/java/), which keeps it for the app, brings the app forward and
   finishes in onCreate. It has to be an activity of its own: the app is Android's NativeActivity,
   launched singleTask, so an intent sent to it while it runs goes to `onNewIntent`, which
   NativeActivity ignores and the app cannot override. `src/links/mod.rs` takes what arrived (on
   focus regained, else once a second: a JNI call) and opens it through the Notices' own path
   (`gui/pages/chat/notices.rs` `open_entry`), which opens only a server already saved here; a tap that
   started the app waits until the passphrase is typed. Unlike the desktop's token (section 3,
   item 1), the phone's notice names the conversation, because it must still open after Android
   ended the run that posted it. Android keeps a PendingIntent's extras in its own memory, shows
   them to no other app (a notification listener sees the notice, never the intent inside it) and
   writes none of it to disk. **The website already did this** for its own notices (chat-notify.js
   `openEntry` on a click); a Web Push notice opens the chat page only, on purpose: the relay's
   push for a direct message names no conversation, since its words pass through the push
   services (section 6).
3. **Battery savers.** Under the switch, while it is on: a plain line saying many phones stop
   background apps to save battery, what to choose in the battery list ("Not optimized",
   "Unrestricted"), and that Xiaomi, OPPO, vivo, realme and Huawei phones also have a per-app
   Autostart or background setting; whether Android's own optimisation already leaves the app
   alone (`PowerManager.isIgnoringBatteryOptimizations`, no permission needed); and "Open the
   battery list", which opens `ACTION_IGNORE_BATTERY_OPTIMIZATION_SETTINGS`, the list, which needs
   no permission (named in the manifest's `<queries>` so Android 11 and later let the app see it).
   Never `ACTION_REQUEST_IGNORE_BATTERY_OPTIMIZATIONS`: its permission is one app stores restrict.
   A maker's own saver cannot be read by any app, so the words name where it usually is.
4. **iPhone on the website.** On the chat page only, in a browser on iOS that is not the Home
   Screen app, a small card: "Add HumanityOS to your Home Screen to get message notifications",
   the two steps, and that this is Apple's rule; "Got it" hides it for good in that browser
   (chat-notify.js `showIosHomeCard`).
5. **A link that joins a server** (gap C10). A village admin shares `https://<their server>/join`
   (web/pages/join.html, served by any server that serves the website; the page itself tells the
   admin to share its address). The page names the server and its address and offers one button
   per way in: **Open in the HumanityOS app** (Android), **Get the HumanityOS app** (the Download
   page), **Use the website chat** (the server's /chat), with a line for iPhones. The app's button
   hands the app `humanityos://join?server=<address>&name=<name>` through Chrome's intent form,
   whose fallback is the Download page when the app is not on the phone. In the app the link goes
   through a ROUTER driven by data (data/links/kinds.json: each kind's path and parameters, each
   parameter's shape checked before any handler sees it; src/links/mod.rs `handle` maps a kind to
   its code), and the join kind only ASKS: "Join <name>?" with the server's address (the name
   comes from the link, and anyone can write any name), and that joining shows the server the
   person's public key and their name. Nothing connects without their yes; Not now forgets it.
   During the first run, Join fills the server step instead. The manifest claims the whole
   `humanityos` scheme once, through an exported alias of `Arrive` (`OpenLink`), so the next kind
   ("add this person") is a row in the data file and an arm in `handle`, with no manifest change.
   `Arrive` reads a notice's extras only when it came through its own private door, never through
   the link alias, so a link cannot pretend to be a notice.
6. **A person's add link** (chatpeople's My code, `https://<server>/add#<code>`) is the router's
   second kind: the data row's `web` form reads the website link at /add, /add/ or /add.html (the
   origin is the server, the code after `#`), and `humanityos://add?server=..&code=..` the same.
   Opening it (src/links/add.rs): on the server the app is on, or a saved one (switched to first, as
   a channel link does), the Chat page opens and `add_link::open_code` opens the person's card, where
   Add sends a request only when tapped; on a server not saved here the join question comes first
   and the add waits for it (Not now forgets both). No https intent filter: as for the join link,
   the website's /add page is where a phone without a verified App Link starts.
7. **A group invitation never shows its ticket on the website's notices** (chat-notify.js
   `shownText`): with "who and the message", a notice and the list say "Invitation to <group>", as
   the app's notice does (chatpeople's `group_invite::preview`).

**The route for links, and why: a custom scheme opened from a website page, not an https App
Link.** An App Link (`https://<host>/join` opening the app directly) saves one tap, but Android
verifies it per host named in the APK's manifest at build time, against a file on that host
(`/.well-known/assetlinks.json`) holding the release signing certificate's fingerprint, and on
most phones through Google's verifier. A village server has its own address, which the APK cannot
name in advance, so every join link would have to go through united-humanity.us; a test-signed
build never verifies; a phone without Google's services may not verify at all, and an unverified
link quietly opens the browser. The custom scheme needs no verification file and no fingerprint,
works from every server's own address, and the page it starts from is needed anyway for everyone
without the app (iPhones, the website chat). Its costs: one more tap (the page, then its button),
and another app could claim the same scheme; that app would get only a public server address, and
the join still needs the person's yes in our app. Messenger's and Facebook's in-app browsers may
not open either kind of link, so the page always shows the address, the website chat and the
download as well. App Links remain the upgrade once a release's certificate fingerprint is
published and the link is on our own host: the router reads a link by its kind and parameters, so
only the manifest and that file would change.

**What only a phone can prove** (nothing on this PC can build the APK: no Android SDK or Java here,
and no Android Rust target; the Java compiles on GitHub's runner, `android/build-apk.sh`):

- that `Arrive` comes up and finishes without a flash, and brings the app forward warm, in the
  background and from cold (the process started for it), and that the tapped conversation opens;
- that an alias's component name reaches `getIntent()` as the alias (the private-door check);
- that Chrome's intent link opens the app, and falls back to the Download page without it;
- that the battery list opens on each maker's phone, and how long the service lives with the
  screen off on a cheap phone (gap C1 (e));
- that the iPhone card shows in Safari and not in the Home Screen app.

The tests that hold the rest: `src/links/tests.rs` (the router, the join link never connecting
without the yes, a notice's extras reaching its conversation),
`src/gui/pages/title_stay_tests.rs` (the offer shown once, off unless chosen),
`crates/humanity-core/src/platform/android_java.rs` (the notice's PendingIntent and `Arrive`'s
doors, the battery list), `tests/android_manifest_lint.rs` (the private activity, the one link
filter, `<queries>`), `scripts/tests/chat-reach-web.test.js` (the iPhone card, the join page's link
against the data file), and the phone path sweep (`first_run_stay_connected`, `join_link_ask`,
`join_link_ask_first_run`, held at no fault).

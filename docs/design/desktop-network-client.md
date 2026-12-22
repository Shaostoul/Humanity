# The desktop's network side: sockets, requests, peer links and what happens offline

**Status (2026-12-11):** built and in daily use. The chat socket client since the native app's
first chat (its honest link states and reconnect ladder since the 2026-08-13 outage); one socket
per saved server (multi-connection stage 3); WebRTC on str0m (`src/net/webrtc.rs`, in git since
2026-05-29), relay-only for calls since 2026-10-09; device-to-device files since 2026-10-11; the
HTTP client on ureq 3 since
2026-12-06; synced folders since 2026-12-10. One way to reach a server since 2026-12-14: the
unused second client `src/net/client.rs` (removed) was removed and `tests/server_link_lint.rs` keeps every
message socket in `WsClient` (base-service prep A, seam 3). This document is the map; each
subsystem's own design doc holds its depth.
**Code:** `src/net/` (79 files, the `humanity-net` crate's folder, compiled under
`feature = "native"`), driven by `src/engine/frame_net.rs`, `frame_ws_poll.rs`, `bg_connections.rs`,
`net_route.rs` and the pages under `src/gui/`.
**Data:** `data/net/call_connection.json`, `data/safety/file_risks.json`,
`data/chat/voice_messages.json`, `data/gui/safety_presets.json` (each read by one `src/net/`
module; section 3).
**Related:** [the humanity-net crate card](../crates/humanity-net.md) (rules, tests, open work),
[calls-and-voice-rooms.md](calls-and-voice-rooms.md), [files-server.md](files-server.md),
[chat-data-saving.md](chat-data-saving.md) (the outbox), [synced-folders.md](synced-folders.md),
[blocking-and-safe-mode.md](blocking-and-safe-mode.md) (reach, block, reports, the protected
setup), [p2p-groups.md](p2p-groups.md), [key-cards.md](key-cards.md),
[flood-defense.md](flood-defense.md) (the sign-in puzzle), [streaming.md](streaming.md) (live
video), [credentials-and-trust.md](credentials-and-trust.md).

## 1. What it is for

Everything the desktop app (and the Android app, which is the same Rust) says to a server or to
another person's device goes through `src/net/`: the chat socket, signed HTTP requests, sealed
direct messages and their history on the device, P2P groups, calls, device-to-device files, live
video, the shared game world's state, and the rules that decide who may reach whom. Most of the
rules are pure functions with no socket and no GUI, so they are unit tested headless; the sockets
and threads are in a few files, and the glue to the app's state is in `src/engine/`.

The website (`web/chat/`, `web/shared/`) is this code's twin: the same frames, the same checks, the
same words (CLAUDE.md, "Web MIRRORS native").

## 2. How it works

### 2.1 Four ways out

| Channel | Code | Thread model |
|---|---|---|
| The chat WebSocket, one per server | `src/net/ws_client.rs` (`WsClient`) | one `std::thread` per socket (tungstenite, nonblocking, a 5 ms idle sleep), `mpsc` channels both ways |
| HTTP (REST, uploads, downloads) | `src/net/http.rs` (`get`, `post`, `put`, `head`, `config`, `idle_agent`) | a short-lived `std::thread` per job, its answer on an `mpsc` receiver kept in `GuiState` and polled each frame; a few calls block the GUI thread (section 6) |
| WebRTC (calls, voice rooms, P2P data channels) | `src/net/webrtc.rs` (`WebrtcManager`, `WebrtcHandle`) | one manager thread owning one UDP socket, driven sans-IO through str0m; commands in, `WebrtcEvent`s out |
| Device-to-device files | `src/net/file_link.rs` | one thread and socket per pair of people, through the call forwarder only |

Others with their own thread: the voice session (`src/net/voice.rs`, plus cpal's audio
callbacks), the live publisher and viewer (`live.rs` to `/live/pub`, `live_viewer.rs` from
`/ws/live/sub`, binary WebSockets), the sign-in puzzle solver (`puzzle_solve.rs`), and the live
Earth weather fetch (`live_weather.rs`, NASA GIBS). No async runtime runs on the app's hot path:
egui's immediate-mode loop polls every queue once a frame.

Every TLS connection the app makes (the chat socket, ureq, the call stream on port 443) uses rustls
with one provider; which key exchange it offers is in
[cryptography.md](../reference/cryptography.md), row "Transport". `WsClient` writes the agreed group
to game.log on every connection.

### 2.2 Signing in on the chat socket

1. `WsClient::connect_with_key_card` spawns `run_connection`, which opens `wss://<server>/ws` and
   sends `identify` (`identify_frame`: the Dilithium3 public key, the display name, and the key
   card this app signed, so others can check the key they seal to; `sign_up_again` only from the
   Connect that follows an erased account, BUG-135).
2. The relay answers with a challenge. `answer_challenge` sends the signed `identify_response`
   (`src/net/identity.rs` signs; the algorithm is cryptography.md's "Sign-in" row). A busy server
   first sets a proof-of-work puzzle, solved on its own thread and sent with the response
   (`pump_puzzle`, [flood-defense.md](flood-defense.md)).
3. The relay's first `peer_list` on the socket means it accepted the sign-in (`is_peer_list`).
   Until then every frame the app sends waits in `before_sign_in`, in order, up to 256
   (`BEFORE_SIGN_IN_MAX`, oldest dropped first), because the relay silently drops every frame but
   the sign-in on an unbound socket (BUG-446). The person's own `peer_list` entry also carries the
   session's upload token (`src/net/upload_auth.rs`).

The link state is honest (`LinkState`: `Connecting`, `Connected`, `Dropped`): only the network
thread's `__CONNECTED__` sentinel proves Connected, only a failure or close proves Dropped. A fresh
socket is neither, so nothing fires on a socket that never opened (the 2026-08-13 freeze).

Between reads the network thread waits on its outgoing queue (`IDLE_FIRST` 5 ms, doubling while the
link stays quiet to `IDLE_MOST` 100 ms), so a message to send leaves the moment it is queued and an
idle link wakes ten times a second, not 200 (base service rung 1 piece 1d, 2026-12-15). Whatever the
thread hands over also calls the waker its process set (`set_waker`, `wake`): the base service sleeps
until then; the game reads every frame anyway.

### 2.3 Every frame

`src/engine/frame_net.rs` `pump` runs once a frame, from the drawn frame in `src/lib.rs` and from
the hidden window's slow tick (`src/engine/event_loop.rs`, a phone's while it is in the background),
so a hidden window reads and reconnects like a shown one. Since base service rung 1 piece 1d (2026-12-15) every step
but the WebRTC manager works on the page state alone, and the base service runs the same steps on
its wakes (`src/base/links.rs`, docs/design/base-service.md). Checked against the code 2026-12-15.

1. **Auto-connect** when `GuiState::may_auto_connect` allows it (`src/gui/connections.rs`: an
   unlocked identity, onboarding done, no manual Disconnect, no pending backoff, never a server
   this identity erased its account on). A locked identity never connects: it could not derive its
   sealing key and would register a keyless name.
2. **The message pump**, `frame_net::poll_relay_messages`: first the jobs that ride the connections
   (`GuiState::keep_connections`: the server's settings, the own profile, the paced passes and
   organisation mail, synced folders, Calendar notes, the offline outbox, device-to-device files,
   key cards), then `WsClient::poll_messages` drains the socket and the router
   (`frame_ws_poll::on_frame`, on the page state) routes each frame by its `type` (chat lines,
   `dm_new` and `dm_batch` to `src/engine/mailbox.rs`, presence, roles, voice rooms, `resync`, and
   so on). What a frame asks beyond the page state comes back as `Deferred` work: a notice (the
   game's act, `engine/notify_act.rs`), game traffic (a frame prefixed `__game__:`, to
   `engine::net_route`, section 2.5, never to chat), an erased account. A dead socket arms the
   reconnect timer.
3. **Reconnect** with backoff (`backoff_reconnect_runs`): 0.75 s doubling to a 60 s cap
   (`RECONNECT_DELAY_INITIAL_SECS`), reset only by a real sign-in, so an outage reaches the cap in
   eight attempts. A rate-limit answer sets the delay to 65 s.
4. **The WebRTC manager**: started once the socket is connected and the key is known; its outbound
   `webrtc_signal` frames go to the socket and its events (`ChannelOpen`, `Frame`,
   `VoiceConnected`, `VoiceFrame`, `Closed`, `RelayReady`, `RelayUnavailable`) to the app.
5. **The chat history pump** (`gui/pages/chat/room_history.rs` `pump`): once per connection, the open
   room's newest lines, reactions and pins are read on a worker thread, signed as the member
   reading (`src/net/chat_read.rs`; a channel not open to Anyone is served only so). Scrolled to
   the top of the room, the page before is read the same way (`read_back`, a hundred lines with
   their reactions) and drawn above, the reader's place kept, until the server says it is the
   room's first post (BUG-552); the room's lines read back are spared the 200-line bound of
   `chat_messages` while it is open (`room_history::trim`). Checked against the code 2026-12-18.
6. **Background servers** (`bg_connections::pump_background_connections`, section 2.4).

### 2.4 Several servers at once

The active server lives in `GuiState`'s `ws_client`, `ws_status` and `chat_*` fields
(`src/gui/mod.rs:727`). Every other saved server is a `ServerConnection` in
`GuiState.chat.connections`, each with its own `WsClient`. The background pump dials saved servers
that have no socket, answers their challenges, stores incoming chat, federated chat and DMs in
per-connection buffers (so switching back shows a current picture), marks unread, and redials with
the same backoff. It is deliberately a compact router: admin state, tasks, listings, trades and
voice are active-server concerns, dropped in the background and refetched after a switch.

### 2.5 The shared world

Game traffic rides the same chat socket as `__game__:`-prefixed frames. `net_route` maps the
relay's `game_*` types onto `NetMessage` (`src/net/protocol.rs`: `Join`, `Welcome`,
`PlayerJoined`, `PlayerLeft`, `PlayerLook`, positions, NPC updates) and tries the fleet ledger,
shared building and the save slot before `NetSyncSystem` (`src/net/sync.rs`). Other players are
drawn by snapshot interpolation a fixed 150 ms in the past (`INTERP_DELAY_S`); our own position
goes out through `PositionSender`, stamped with a steady clock and real velocity, built in
`net_route::position_update_json`. The relay holds a dropped player's place for
`reconnect_grace_secs` (default 90, server-config.json), which the first rungs of the reconnect
ladder land well inside.

### 2.6 Direct messages, P2P groups and other signed traffic

- **Direct messages** are sealed on the device to the recipient's checked key card
  (`dm_pq.rs`, `key_pins.rs`), put in their mailbox with `dm_put`, fetched with `dm_fetch` (a fresh
  `ref` per fetch, `mailbox_fetch.rs`), opened, kept in the encrypted on-device history
  (`dm_store.rs`) and purged from the relay. Mail to myself waits a random 20 s to 2 min so my copy
  never lands beside the recipient's (`self_mail.rs`, BUG-259); background puts are paced under the
  relay's limit (`put_pacer.rs`) and counted only when `dm_put_ok` names their `ref`
  (`put_answers.rs`). The algorithms are cryptography.md's "DM E2EE" row.
- **P2P groups** go over HTTP as signed objects: `src/net/api_v2.rs` signs `group_v1`,
  `group_invite_v1`, `group_join_v1`, epoch keys and messages and POSTs them to `/api/v2/objects`,
  byte-identical to the website's `web/shared/pq-object.js` (held by `just group-kat`). Reads are
  signed requests for the purpose `p2p_group_read`. The design is [p2p-groups.md](p2p-groups.md).
- **Signed REST requests**: `identity::pq_sign_request` signs each identity-keyed request for one
  server (its audience) at a fresh millisecond (`next_request_timestamp`), because the relay takes
  each signature once.
- **Uploads and file reads**: the chat's attach step (`src/gui/pages/chat/attach_send.rs`) and the
  Files page (`src/gui/pages/files/`) post through `net::http`; reads of a members-only room's
  `/uploads/` carry the session's token in `X-Upload-Token`, only to the server it came from
  (`upload_auth.rs`, BUG-282). The server half is [files-server.md](files-server.md).

### 2.7 Peer links: calls and files

Calls and voice rooms get forwarder credentials over the socket and connect relay-only unless the
person chose Direct: [calls-and-voice-rooms.md](calls-and-voice-rooms.md). A big file goes device
to device: the sender mints a file pass, the offer travels as a sealed note, the receiver dials the
sender with a `dc_offer` carrying the pass, both get credentials scoped to that one transfer, and
the bytes go over a `file:<id>` data channel, hashed in pieces and resumable
(`file_offer.rs`, `file_transfer.rs`, `file_link.rs`, `part_file.rs`; glue
`src/engine/file_transfer.rs`). A file written a piece at a time gets its real name only when
complete (`part_file.rs`). Every transfer goes through the forwarder: the direct path for friends
is not built (`webrtc::DIRECT_CONNECTIONS` is false).

### 2.8 Synced folders and reports

- **Synced folders** (rung 1, 2026-12-10): a change travels as a sealed note to myself
  (`[[hum:files:v1]]`), merged by version vectors; the rules are `src/net/synced_folders.rs`, the
  folders and sockets `src/engine/synced_folders.rs`. Design: [synced-folders.md](synced-folders.md).
- **Reports** (step D, 2026-10-09): `src/net/report.rs` builds the signed `report_v2` frame with its
  evidence; the glue is `src/engine/report.rs`, the dialog `src/gui/pages/chat/report_dialog.rs`.
  Design: [blocking-and-safe-mode.md](blocking-and-safe-mode.md) 10e.

### 2.9 Offline and reconnecting

- **A dropped socket** shows in the status line and arms the backoff (2.3). Nothing is sent on a
  socket that is not signed in: frames wait in `before_sign_in`.
- **A server that asks this app to slow down** is obeyed (BUG-612 and BUG-613, 2026-12-21). When a read
  of a channel or a private group is refused with a wait (`Retry-After`), `src/net/read_wait.rs` holds
  every such read of that server until it is over, because asking sooner makes the wait longer for
  every device behind the address. Meanwhile an open group keeps what it showed, and a channel that
  could not be read says so at its top, with Try again, and loads by itself when the wait is over.
- **What was written offline** waits in the outbox, in the order written, once each. A direct
  message is sealed at Send and its two sealed `dm_put`s wait in the DM store, surviving a
  restart; a room line is not sealed and waits only while the app runs. Full rules, including the
  relay's pace and the refusal reasons: [chat-data-saving.md](chat-data-saving.md), section 4.
- **On reconnect** the mailbox is fetched again and only this connection's own pages move the read
  position; a live `dm_new` moves it only when it is the very next number, else the app fetches
  again (BUG-466). Mail to myself left waiting by an earlier client of the same server goes out on
  the new one.
- **A `resync` frame** (the relay's socket fell behind its broadcast and skipped frames) makes the
  app read the mailbox, the open room and the server's board again (`frame_ws_poll.rs:935`).
- **Closing** a client sends what was queued, then closes the socket at once (BUG-462), and hands
  undelivered mail to myself to the next client.

## 3. Data and modding

| File | Read by | What a modder can change | Reload |
|---|---|---|---|
| `data/net/call_connection.json` | `call_connection.rs` | the call-mode words and the opt-in public STUN list | restart (read once) |
| `data/safety/file_risks.json` | `file_risk.rs` | what a received file type is said to be before it opens | restart (read once) |
| `data/chat/voice_messages.json` | `voice_note.rs` | voice message rules and bitrate levels | see [voice-messages.md](voice-messages.md) |
| `data/gui/safety_presets.json` | `protected.rs` | the protected setup's preset | see blocking-and-safe-mode.md 10h |

The saved settings this side reads are in the desktop's config.json (`AppConfig`): the server
addresses, `call_connection`, the voice devices and filter. The protected setup has its own file
beside config.json (`protected_store.rs`), so damage to config.json cannot turn it off.

## 4. Interfaces

- **The GUI and engine call in** through `GuiState` fields: `ws_client` (`send`, `send_now`,
  `poll_messages`, `is_connected`), `connections`, `webrtc` (`WebrtcHandle`), plus per-job `mpsc`
  receivers. About 300 references to `ws_client` sit under `src/gui/` and `src/engine/`; the crate
  card's generated table lists the most-used items (`file_risk::file_type`, `dm_pq::DmInner`,
  `dm_store::DmStore`, `ws_client::WsClient`, `identity::pq_sign_request`, `webrtc::WebrtcEvent`).
- **It calls** only `humanity-core` and `humanity-protocol` (the layer ratchet in `just lints`).
- **On the wire**: the relay's `RelayMessage` frames (`src/relay/relay.rs`), the REST routes
  under `/api/` and `/api/v2/`, `/uploads/`, `/live/pub` and `/ws/live/sub`, STUN and TURN to the
  call forwarder.

## 5. Rules that must stay true

The crate card's Rules section is canonical; in short:

- Seal only to a key card checked and pinned here (`key_pins.rs`), never a key from a server list.
- Nothing secret reaches a log (BUG-179).
- This person's address goes only where they chose: calls Private by default, no third party asked
  by default (BUG-171, BUG-173).
- No receive with a timeout each turn: nonblocking sockets and a short idle sleep (BUG-201).
- Nothing is sent before sign-in (BUG-446); a dead socket is never treated as live (`LinkState`).
- Every HTTP request starts from `net::http` (`tests/http_client_lint.rs`).
- A rule changed here changes in the website in the same work, with its `-web` test.
- Tests bind 127.0.0.1. The lib tests: `just test-lib --crate humanity-engine net:: --skip
  engine::frame_net:: --skip gui::pages::settings::recovery_net::` (301 tests); the website's twins
  and `just verify-browser-webrtc` are listed in the crate card.

## 6. Limits and known gaps

- **Some P2P group calls block the GUI thread**: `refresh_p2p_groups`, invite, join, leave and
  disband in `src/gui/pages/chat/p2p_groups.rs` call `api_v2` synchronously (their comments say
  "promote to a background tokio task if it ever feels janky"); loads and message posts run on
  threads.
- **A room line written offline is lost if the app closes** before it reconnects (by design: no
  unsealed message is written to disk).
- **The background router is compact**: admin, tasks, trades and voice frames for a parked server
  are dropped and refetched after a switch, and reply context on background lines is not parsed.
- **The direct device-to-device path for files is not built**; every transfer uses the forwarder.
- **P2P groups still use the relay** for transport and discovery (phases 3 to 5 open).
- **CI does not build the native feature set**, so the two-app WebRTC harness runs only in
  `just verify`.

## 7. What is next

Written plans: P2P groups phases 3 to 5 and the device mesh (PRIORITIES TIER 2 items 5 and 10,
[p2p-groups.md](p2p-groups.md), [device-mesh.md](device-mesh.md)); signing the call setup with the
identity key and the voice tail (TIER 2 items 6 and 7, [calls-and-voice-rooms.md](calls-and-voice-rooms.md));
rung 3 of the crate split, which cuts `net` out with the relay and the renderer
([crate-split.md](crate-split.md)). Suggestion (mine): move the blocking P2P group calls onto
worker threads like the rest.

## 8. Where to look

- `src/net/ws_client.rs`: the chat socket, sign-in gate, reconnect constant, self-mail hold.
- `src/net/http.rs`: the one HTTP client and its TLS; `tests/http_client_lint.rs`.
- `src/net/identity.rs`: the identity, signed requests, the request clock.
- `src/net/api_v2.rs`: signed objects for P2P groups.
- `src/net/sync.rs`, `src/net/protocol.rs`: the shared world's state (its frames arrive on the chat
  socket and `src/engine/net_route.rs` queues them).
- `src/net/webrtc.rs`, `call_relay.rs`, `call_connection.rs`, `turn_stream.rs`, `voice.rs`: calls.
- `src/net/file_offer.rs`, `file_transfer.rs`, `file_link.rs`, `part_file.rs`: big files.
- `src/net/dm_pq.rs`, `dm_store.rs`, `mailbox_fetch.rs`, `self_mail.rs`, `put_pacer.rs`,
  `put_answers.rs`, `key_pins.rs`: direct messages.
- `src/net/reach.rs`, `block_list.rs`, `report.rs`, `warnings.rs`, `protected.rs`: chat safety.
- `src/net/synced_folders.rs`, `upload_auth.rs`, `chat_read.rs`, `live.rs`, `live_viewer.rs`.
- `src/engine/frame_net.rs` (the per-frame pump), `frame_ws_poll.rs` (the message router),
  `bg_connections.rs` (parked servers), `net_route.rs` (game traffic, chat history),
  `mailbox.rs`, `call_relay.rs`, `file_transfer.rs`, `synced_folders.rs` (glue).
- Tests: `src/net/*_tests.rs`, `src/engine/*_tests.rs`, `scripts/tests/*-web.test.js`.

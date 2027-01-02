# Calls and voice rooms: how a call connects, through the server, and how its sound is made

**Status (2026-12-11):** built. The server's own STUN responder and call forwarder since 2026-10-09
(step E of [blocking-and-safe-mode.md](blocking-and-safe-mode.md), section 10f); each person's
Private / Direct choice since 2026-10-22 (10p); TURN over TCP, reached as TURN over TLS on port 443,
since 2026-12-08 (live on united-humanity.us since 2026-12-09); call audio rung 1 (echo cancelling,
a no-AI default noise filter) 2026-12-02 and rung 2 (lost-packet repair) 2026-12-04. The call port
(UDP 3478) is open on both live servers since 2026-11-20 ([call-forwarder.md](../admin/call-forwarder.md)).
Planned: an adaptive jitter buffer, level control and more (section 7). Nothing is dormant.
**Code:** `src/relay/call_forwarder.rs`, `call_credentials.rs`, `call_stream.rs`, `stun_wire.rs`,
`turn.rs`; the voice handlers in `src/relay/handlers/msg_handlers.rs`; the desktop's
`src/net/call_relay.rs`, `call_connection.rs`, `turn_stream.rs`, `webrtc.rs`, `voice.rs`, glued by
`src/engine/call_relay.rs`; the website's `web/chat/chat-voice-rooms.js`, `chat-voice-calls.js`,
`chat-voice-webrtc.js`, `web/shared/call-connection.js`.
**Data:** `data/net/call_connection.json`; a role's `max_forwarded_mb_per_day` (relay database).
**Related:** [call-forwarder.md](../admin/call-forwarder.md) (the operator's runbook: settings,
ports, nginx), [blocking-and-safe-mode.md](blocking-and-safe-mode.md) 7.3, 7.4, 10f, 10p (the
privacy design), [the call-audio research](../reference/research/2026-12-02-call-audio-quality/README.md),
[the calls-over-443 research](../reference/research/2026-12-08-calls-over-443/README.md),
[loudness.md](loudness.md), [desktop-network-client.md](desktop-network-client.md),
[native_voice.md](../network/native_voice.md) (older; its file table predates the forwarder),
[voice-messages.md](voice-messages.md) (recorded notes, not calls).

## 1. What it is for

Two kinds of live voice, in both apps:

- **A 1:1 call** between two people (ring, accept, reject, hang up).
- **A voice room**: voice switched on for a text channel (`voice_enabled`), where everyone in the
  room hears everyone else. A room is a full mesh: one WebRTC connection from each person to each
  other person, no mixing server. Whoever may read the channel may be in it
  (`handlers/voice_access.rs`; [chat-access.md](chat-access.md) section 8), and both apps hang up on
  whoever has been off the room's list for 15 seconds (`chat-voice-rooms.js`,
  `src/engine/voice_roster.rs`).

The design goal is address privacy. WebRTC normally shows each person's network address (roughly
where they are, and their internet provider) to everyone they talk to, and asking a public STUN
server (a service that tells a device its own public address) shows it to that service as well. So
by default the relay answers STUN itself and carries every call through itself: the people in a
call see only the server's address. Someone who prefers a direct connection can choose it, for
their own address only.

## 2. How it works

### 2.1 Ringing and joining (the signed-in chat socket)

Signalling rides the chat WebSocket (the relay's `RelayMessage` enum in `src/relay/relay.rs`):

- `voice_call` (`action`: `ring`, `accept`, `reject`, `hangup`, and `resume`, section 2.5) for 1:1 calls, handled by
  `handle_voice_call` (`src/relay/handlers/msg_handlers.rs:692`). A ring passes only when the
  callee's "who can reach me" setting lets it through (`reach::call_may_pass`,
  `src/relay/handlers/reach.rs`); a refused or hidden callee's caller hears nothing (it rings out),
  so a ring cannot probe whether someone is online. A ring that is let through opens a "call" the
  relay remembers, and only that call's signals pass afterwards.
- `voice_room` (`action`: `create`, `join`, `leave`, `list`) for rooms, handled by
  `handle_voice_room` (`msg_handlers.rs:807`). Only admins and mods create or rename a room; a name
  is 1 to 48 characters with no control characters (BUG-331). The roster lives in memory only,
  `RelayState::voice_rooms` (room id = the text channel's id, `VoiceRoom` at `relay.rs:2741`), and
  the joining socket holds the person's voice seat, so closing that socket takes them out of voice
  even while another socket of theirs stays open (`leave_voice_room`,
  `src/relay/handlers/broadcast.rs:470`).
- `webrtc_signal` (1:1) and `voice_room_signal` (rooms) carry the offers, answers and ICE
  candidates to one named person; the relay overwrites `from` with the signed-in key.

### 2.2 Credentials for the forwarder

Before connecting, each app asks over the same signed-in socket:

```text
{"type":"call_credentials","room":"<voice room id>"}
{"type":"call_credentials","call":"<the other person's key>"}
```

`call_credentials::handle` (`src/relay/call_credentials.rs:481`) answers only someone in that
room's live roster or in an open call with that person, at most 20 issues a minute per person
(`ISSUES_PER_MINUTE`). The answer lists `turn:<host>:3478?transport=udp`, `stun:<host>:3478` and,
on a server set up for it, `turns:<tls host>:443?transport=tcp`, plus a username and credential
valid for an hour (`CREDENTIAL_TTL_SECS`). Anyone else gets `{"refused":true}` at once and a
private notice, so the client stops waiting.

The username is `{expiry}:{scope}-{nonce}`: the scope is a keyed hash of the room (or of the two
call keys, sorted), so a username says nothing about which room it is for. The credential is a MAC
of the username under a secret made when the relay starts and never written anywhere: every
credential dies with the process. The algorithms (the MAC, the keyed hashes, the stateless nonce)
are in [cryptography.md](../reference/cryptography.md), row "Call address privacy".

`GET /api/turn-credentials` (`src/relay/turn.rs`) is the only unauthenticated call route: it lists
the relay's own `stun:` entry and nothing else, never TURN and never Google, and an empty list when
the forwarder is not listening.

### 2.3 The forwarder (one UDP port)

`src/relay/call_forwarder.rs` is the protocol with no socket: `Forwarder::handle` takes one
datagram and returns the datagrams to send, so the tests drive it exactly; `serve_with_streams`
feeds it from the socket and sweeps expired allocations every 5 seconds. It speaks STUN Binding
(RFC 5389) and the TURN subset WebRTC uses (RFC 5766: Allocate, Refresh, CreatePermission,
ChannelBind, Send and Data indications, ChannelData). Nothing else is answered.

Why this is not the 2026-08-07 incident again (then, coturn with a static password from the public
repo was used to flood third parties, [INCIDENT-PLAYBOOK.md](../INCIDENT-PLAYBOOK.md)):

- **Relayed addresses are virtual**: the public IP and a unique port from 49152 to 65535 that is
  never bound.
- **Data passes only between live allocations of the same scope** (room, call or file transfer). A
  permission is for the exact relayed address, IP and port, stricter than the RFC.
- **Every packet goes to one of two places**: the source of the request it answers (rate limited
  per source IP and in total, never much larger than the request), or the client address of a live
  allocation in the same scope.

The limits, all constants at the top of the file: 2,000 allocations in total, 32 per credential
(two each for 16 people, since a browser makes one over UDP and one over TLS), 64 per source IP, 64
peers per allocation, 8,192 bytes a packet (`MAX_DATA`), 1.25 MB/s per allocation with a 2.5 MB
burst, unanswered replies at 20 a second per source IP and 1,000 a second in total. An allocation
is refreshed with the credential it was made with past the credential's hour, up to 12 hours
(`MAX_ALLOCATION_AGE`), so a long call never drops for a fresh credential.

The forwarder also carries device-to-device big files (see [files-server.md](files-server.md),
section 2.6): those credentials carry a keyed person tag and the role's
`max_forwarded_mb_per_day`, and the forwarder counts each tag's bytes per UTC day in memory. Calls'
and rooms' credentials carry no tag and are never counted.

### 2.4 TURN over TLS on port 443 (networks that block UDP)

Some networks let only web traffic out. `src/relay/call_stream.rs` (2026-12-08) is a TURN-over-TCP
listener on 127.0.0.1 only. nginx owns port 443, reads the name each TLS connection asks for
without ending it, sends the forwarder's own name (`TURN_TLS_HOST`) to a stream server that ends the
TLS with the site's certificate, and passes plain TURN here with the caller's real address in a
PROXY protocol header, believed only from a local connection (`trusts_proxy_from`). Messages are
framed as RFC 8656 section 12.5 says and go through the same `Forwarder`, so a TLS caller and a UDP
caller in one call reach each other under the same rules. An allocation ends with its connection.
Limits: 4,000 connections, 64 per caller address, closed after two minutes idle.

### 2.5 The desktop's side

- **`src/engine/call_relay.rs`** runs every frame (`pump`): it works out which call or room the app
  is in (`wanted_scope`), asks for that one's credentials once, gives up after
  `CREDENTIALS_WAIT` (8 s), hands the reply to the WebRTC manager, and passes the person's
  connection mode down every frame.
- **`src/net/call_relay.rs`** is the protocol and a small state machine (`CallScope`,
  `CallRelayUi`), with no socket or GUI, so each rule is unit tested. A reply without a usable UDP
  `turn:` address counts as a refusal. When credentials never come, the call says
  `NOT_SET_UP_LINE`; when the forwarder stops answering mid-call, `LOST_LINE`. In the Private mode
  nothing falls back to a direct connection.
- **`src/net/webrtc.rs`** (the WebRTC manager, on its own thread, built on the sans-IO str0m crate)
  holds the TURN client (`mod turn`) over its one nonblocking UDP socket. In a voice connection the
  relayed address is the only candidate offered, unless the person chose Direct (`voice_plan`).
  When UDP gets no answer for `STREAM_AFTER` (3 s) and the server offered `turns:`, it opens the
  stream route (`src/net/turn_stream.rs`: TCP plus TLS on a helper thread, then nonblocking on the
  call loop) and carries every TURN message down it. The events it reports up are `RelayReady`
  (with `over_stream`, which the call bar words) and `RelayUnavailable`.
- **A voice room's connection that worked and was lost is made again** (2026-12-22,
  `src/engine/voice_roster.rs` `on_closed` and `dial_the_lost`; the website's `redialRoomPeer`),
  while both people are still in the room: the smaller key of the two dials after 2 seconds, the
  other after 8 if that did not reach it. A connection that has heard nothing for 10 seconds is lost
  (`LOST_AFTER`, `src/net/webrtc.rs`; str0m by itself takes about 21, a browser about 10). The one
  dialled may not have noticed yet, so a connection that has heard nothing for 7 seconds
  (`QUIET_FOR`) gives way to a new offer from the same person. One still heard from does not, so a
  person's second device never takes the first one's place. When both dialled at once, the smaller
  key's offer stands. It is one try for each loss: a new connection that never comes up is not
  dialled again.
- **A one-to-one call's connection that worked and was lost is made again the same way** (2026-12-22,
  `src/engine/call_again.rs`; the website's `callConnectionLost`). The call stays up, the call bar
  says it is connecting again, the microphone and its mute stay as they are, and the two go on trying
  for 30 seconds (`GIVE_UP`, `CALL_GIVE_UP_MS`). Then the call ends, in words, and the other side is
  told. A call that never connected ends at once. Silence alone is no sign
  of a lost connection, since a muted person sends none; a connection that works always hears the
  other side's checks, every 3 seconds or so, and those are what the two apps go by.
- **A call outlives the chat connection too** (2026-12-22): a restart of the server, or a phone that
  changes networks. The sound has its own connection, so a call that has been connected goes on, and
  on the next chat connection each side says `voice_call` `resume`. A server that restarted knows no
  calls. It opens this one again when both have said so within a minute, whatever their settings (each
  has said they are in it), and tells both in the same word (`resume_call`,
  `src/relay/handlers/reach.rs`). One person's word alone opens nothing, reaches nobody and gets no
  answer. Until the server's word neither app dials or asks for credentials, because nothing would
  reach the other side; then a connection lost meanwhile is made again as above, at once by the smaller
  key, with new credentials (the restarted server's forwarder takes none of the old ones). A ring, and a
  call still making its first connection, end with the chat connection. Hanging up while it is away
  tells the other side nothing: they see the connection lost, for up to 30 seconds.
- **The call bar** (`src/gui/pages/chat/call_relay_bar.rs`) keeps the line; the room UI is
  `src/gui/pages/chat/voice_room.rs`; the choice in Settings is `src/gui/pages/settings/calls.rs`.

### 2.6 Private or Direct (each person's choice)

`src/net/call_connection.rs` and its web twin `web/shared/call-connection.js`, one setting in both
apps (desktop Settings > Privacy, the web chat's Settings > Safety):

| Mode (saved id) | What this device offers | Who sees its address |
|---|---|---|
| Private (`private`, the default) | the server's relayed address only | nobody in the call |
| Direct (`direct`) | its host address and the server-reflexive one from the server's own STUN, beside the relay | people in the call who also chose Direct |
| Direct, also asking a public service (`direct_public_stun`) | as Direct, and a public STUN server the person picked is asked too | as Direct, plus that service |

A choice covers only the chooser's own address: a Private person and a Direct person connect
through the relay. An unknown saved value reads as Private, and the protected setup always forces
Private (`effective`). The media is end-to-end encrypted by WebRTC (DTLS-SRTP) in every mode; see
cryptography.md for what that does and does not cover today.

### 2.7 The sound (desktop)

`src/net/voice.rs`, on a voice-session thread of its own, with cpal for the microphone and speaker
and libopus (as the pure-Rust `unsafe-libopus`) for the codec, mono 48 kHz in 20 ms frames:

1. **Capture chain**, in this order: echo cancelling (sonora's AEC3, its own setting, not on
   Android, where the phone cancels echo), then the noise filter the person chose
   (`VoiceFilterMode`: Off; Light, our own high-pass and gate; NoiseSuppression, WebRTC's
   classical suppressor through sonora and the desktop's default; Rnnoise, the one AI choice), then
   the person's gain, then the transmit gate (push to talk or voice activity), then Opus with
   in-band forward error correction at an expected 10% loss (`EXPECTED_LOSS_PERCENT`). sonora's gain
   controller, the one part with a neural voice detector, is never constructed.
2. **Send**: `drain_voice_send` hands encoded frames to the WebRTC manager
   (`src/engine/frame_hud_voice.rs:118`).
3. **Receive**: each `WebrtcEvent::VoiceFrame` carries the RTP sequence number and media time;
   `frame_net.rs:266` hands it to `push_remote_opus`. A gap is rebuilt from the next packet's FEC
   copy, else by Opus concealment, never played as silence (rung 2).
4. **Playback**: peers are mixed and released through a small jitter buffer: after the speaker
   ran dry, audio waits for 60 ms (`PLAY_PREBUFFER`) or 120 ms (`PLAY_MAX_WAIT`) and fades in over
   about 2 ms.

The research note behind rungs 1 and 2, with the comparison of every option and the AI / no-AI
labels, is [2026-12-02-call-audio-quality](../reference/research/2026-12-02-call-audio-quality/README.md).
Levelling each remote voice toward a common loudness is rung 3 of [loudness.md](loudness.md), not
built. The website uses the browser's own audio processing.

## 3. Data and modding

- **`data/net/call_connection.json`** (JSON, version 1): the heading, intro and per-mode words both
  apps show (`heading`, `intro`, `protected_line`, `direct_without_server`, `public_stun_label`,
  `modes`), and `public_stun`, the opt-in list of public STUN services (`id`, `name`, `url`; today
  Google's and Cloudflare's). A public server's host appears nowhere in either app's code, only
  here. The desktop reads it once per run (a `OnceLock` in `call_connection.rs`): edit it and
  restart. A modder may reword it or add a service; nothing on the list is asked unless a person
  picks the third mode and that entry.
- **The person's saved choice**: desktop `AppConfig` field `call_connection`, the website's
  `localStorage` key `hos_call_connection`. Voice filter and echo settings are in the desktop's
  config.json through `VoiceFilterMode` (names are the saved values; changed outright on
  2026-12-02, no migration).
- **Role limit** `max_forwarded_mb_per_day` (relay roles, `src/relay/storage/roles.rs:103`;
  default 2048, Admin 0 = no limit, clamped to 1,000,000): only file transfers count against it.
- **Relay settings** (environment, read at start): `TURN_BIND`, `TURN_PORT` (3478),
  `TURN_PUBLIC_HOST` (or `TURN_SERVER_HOST`), `TURN_TLS_HOST`, `TURN_TLS_PORT` (443),
  `TURN_TCP_PORT`. The table with defaults is in [call-forwarder.md](../admin/call-forwarder.md).
  The forwarder starts only when the server's `voice` feature is on (`src/relay/mod.rs:1036`), and
  a server bound to every interface that was never told its public name starts no forwarder at all
  (`NO_PUBLIC_HOST`, BUG-322).

## 4. Interfaces

| Direction | What |
|---|---|
| App to relay (WebSocket) | `voice_call`, `voice_room`, `webrtc_signal`, `voice_room_signal`, `call_credentials` |
| Relay to app (WebSocket) | `voice_room_update`, `voice_channel_list`, the forwarded signals, `call_credentials` replies, `private` notices |
| HTTP | `GET /api/turn-credentials` (feature `voice`, `src/relay/features.rs:256`) |
| UDP 3478 | STUN and TURN, `Forwarder` |
| TCP 443 to nginx, then 127.0.0.1 | TURN over TLS, `call_stream.rs` |
| Desktop internals | `WebrtcHandle` commands (`UseRelay`, `EndRelay`), `WebrtcEvent::{VoiceConnected, VoiceFrame, RelayReady, RelayUnavailable}`, `net::voice::{start_voice_session, drain_voice_send, push_remote_opus}` |

## 5. Rules that must stay true

- **Nothing is sent to an address a client names.** Relayed addresses are virtual; data passes only
  inside one scope. Pinned by `src/relay/call_forwarder_tests.rs` and `call_forwarder_net_tests.rs`.
- **Credentials only over the signed-in socket, only to someone in that room or call**, and they
  die with the process. `src/relay/call_credentials_tests.rs`.
- **No third party is asked by default.** `/api/turn-credentials` offers only the relay's own STUN
  (`only_our_own_stun_entry_is_offered` in `turn.rs`, seen red with Google's entry put back).
- **Private never falls back to a direct path**, and a choice covers only the chooser's address.
  `webrtc_call_mode_tests.rs` (a Private and a Direct app through the test forwarder; two Direct
  apps with no relay), `calls-through-server.test.js` for the website.
- **A connection never waits on a receive with a timeout each turn** (BUG-201): nonblocking sockets
  and a short idle sleep, the stream route included.
- **Every default is no AI** (CLAUDE.md, "AI is optional"; the operator's 2026-12-02 exception keeps
  RNNoise as a labelled choice). `VoiceFilterMode::uses_ai` drives the Settings words.
- **The website is the twin**: a rule changed in `src/net/call_connection.rs` or `call_relay.rs`
  changes in `web/shared/call-connection.js` and `web/chat/chat-voice-*.js` in the same work.
- Tests: `stun_wire_tests.rs` (RFC 5769 vectors), `call_stream_tests.rs`,
  `src/net/turn_stream_tests.rs`, `webrtc_call_cycles_tests.rs`, `voice_session_tests.rs` (it holds
  `TEST_SESSION_TURN` while its sessions are live, so a voice message recorded in another test waits
  instead of being refused, BUG-562),
  `scripts/tests/calls-over-443.test.js`, `call-cycles-web.test.js`, `call-sound-web.test.js`, `voice-rejoin.test.js`,
  `server-voice-web.test.js`, and `just verify-browser-webrtc` (the website's call scripts in a
  headless Chromium through the relay's own forwarder on 127.0.0.1).

## 6. Limits and known gaps

- **The call setup is not signed with the identity key**, so a server that altered the SDP would
  not be caught (PRIORITIES TIER 2 item 6, design 7.4 step 4).
- **The media encryption is classical**: DTLS (str0m, dimpl) stays classical until dimpl releases
  its DTLS 1.3 hybrid (cryptography.md, "Transport").
- **TURN over TLS is live on united-humanity.us only** (since 2026-12-09); public.guide gets it
  with its next release and the operator's nginx steps. Over TCP one lost segment holds back the
  packets behind it, so sound may lag more; about 30% more bandwidth (computed, not measured).
- **Playback uses a fixed 60 ms prebuffer**, not an adaptive jitter buffer (rung 3), and no remote
  voice is levelled (loudness.md rung 3). No call over a real lossy link had been measured when
  rung 2 shipped (the research note, "Still open from rung 2").
- **No per-peer volume, mute or squelch UI** and no graceful relay restart (PRIORITIES TIER 2 item
  7). A relay restart ends every allocation, because the credential secret dies with it.
- **A voice room is a full mesh** with no size cap of its own: the forwarder's 32 allocations per
  credential are what bound it, at about 16 people.
- **The forwarder's day count of forwarded bytes lives in memory**: a restart starts the day again
  (deliberately in the person's favour).
- **coturn is still allowlisted in code.** `src/relay/services.rs:56` still lists
  `("voice", "coturn.service", "Voice/Video relay (coturn)")`, `scripts/sudoers.d/humanity-relay-services`
  still grants `systemctl start coturn.service`, and the native Server Settings page still sends
  `service_control` for the allowlisted services (`send_service_control`,
  `src/gui/pages/server_settings.rs:2593`), although
  [INCIDENT-PLAYBOOK.md](../INCIDENT-PLAYBOOK.md) records coturn as banned from the server since
  the 2026-08-07 incident and calls no longer use it. [services-toggles.md](services-toggles.md)
  still describes that toggle. Whether to remove it is the operator's decision.
- **The CI does not build the native feature set**, so the two-app call harness
  (`relay_only_rig_tests`, `call_mode_tests`) runs only in `just verify`.

## 7. What is next

Written plans only:

- **Call audio rungs 3 to 7**, from the research note's recommendation table: an adaptive jitter
  buffer (`neteq`, a Rust port of WebRTC's NetEq, rung 3); level control (rung 4); Android without
  double processing (rung 5, partly done in rung 1); AI noise suppression as an optional download
  (DeepFilterNet3, rung 6); DTX, comfort noise and a loopback echo reference (rung 7). Adopting a
  new crate needs the operator's yes.
- **Remote voices levelled** per person toward the speech target: [loudness.md](loudness.md) rung 3.
- **The voice tail** (PRIORITIES TIER 2 item 7): per-peer volume, mute and squelch, the web
  transmit-mode UI, graceful relay restart, the harness in CI.
- **Privacy** (TIER 2 item 6): signing the call setup with the identity key. The same item still
  lists "voice over the WebSocket for networks that block UDP"; TURN over TLS on 443 (2026-12-08)
  now covers most of that need.
- **P2P groups get voice** when their transport lands (`handle_voice_room` refuses a `group:` room
  until then; [p2p-groups.md](p2p-groups.md)).

## 8. Where to look

- `src/relay/call_forwarder.rs`: STUN and the TURN subset, the limits, `Settings`, `start` (called
  from `src/relay/mod.rs:1037`).
- `src/relay/call_credentials.rs`: the `call_credentials` request, the username and MAC, the
  file-transfer meter.
- `src/relay/call_stream.rs`: TURN over TCP behind nginx's TLS; `scripts/nginx/humanity-stream.conf`.
- `src/relay/stun_wire.rs`: the STUN codec. `src/relay/turn.rs`: `/api/turn-credentials`.
- `src/relay/handlers/msg_handlers.rs`: `handle_voice_call` (:692), `handle_voice_room` (:807),
  `handle_voice_room_signal` (:950); `src/relay/handlers/reach.rs`: who may ring whom.
- `src/net/call_relay.rs`, `src/net/call_connection.rs`, `src/net/turn_stream.rs`: the desktop's
  protocol, mode and stream route; `src/engine/call_relay.rs`: the per-frame glue.
- `src/net/webrtc.rs`: the WebRTC manager, `mod turn`, `voice_plan`, `WebrtcEvent`.
- `src/net/voice.rs`: capture, cleaning, Opus, loss repair, playback.
- `web/chat/chat-voice-rooms.js` (`requestCallCredentials`, `relayOnlyRtcConfig`),
  `chat-voice-calls.js`, `chat-voice-webrtc.js`, `web/shared/call-connection.js`.
- Tests: section 5. Runbook: [call-forwarder.md](../admin/call-forwarder.md).

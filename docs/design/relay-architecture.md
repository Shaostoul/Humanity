# The relay: how the server carries a message, end to end

**Status (2026-12-11):** built and live on both project servers. The WebSocket relay and its SQLite
store have run since the first releases; the server moved into the one program (`src/relay/`) in
v0.90.0; the feature switches since 2026-08-12; the admin action registry, continuous backup,
per-address limits and the trusted-proxy rule since 2026-10-22; signed requests that name their
server since 2026-11-20/21; the relay is built on GitHub rather than on the server since 2026-10-30.
Planned: the relay cut out into its own crate (rung 3 of the crate split). Dormant: federation with
third-party servers (Phase 4; only the operator's two servers federate).
**Code:** `src/relay/` (entry `src/relay/mod.rs`, the socket loop `src/relay/relay.rs`, handlers in
`src/relay/handlers/`, storage in `src/relay/storage/`). **Data:** `data/server-config.json`,
`data/admin/actions.json`, `data/server/default_channels.json`, `data/safety/report_reasons.json`.
**Related:** [relay-request-checks.md](relay-request-checks.md) (how a request is trusted),
[storage.md](../ai/storage.md) (the schema), [the crate card](../crates/humanity-relay.md),
[SELF-HOSTING.md](../admin/SELF-HOSTING.md) (running one), [in-app-ops.md](in-app-ops.md),
[continuous-backup.md](../admin/continuous-backup.md), [flood-defense.md](flood-defense.md),
[chat-access.md](chat-access.md), [server_federation.md](../network/server_federation.md),
[calls-and-voice-rooms.md](calls-and-voice-rooms.md).
**Checked against the code 2026-12-11 (fact-checked):** a peer server's socket checks `federation`
itself (two more places than the client doors); `RelayMessage` has 170 variants; account export is
always on over HTTP, not the socket; the start's housekeeping order; the three `data/` folders that
never restart the relay; the PRIORITIES citations name their block.
**Checked against the code 2026-12-20 (BUG-614):** `RelayState` keeps no list of recent messages:
the database is a message's one copy, every client reads a room from it (`load_channel_page`), and
data/server-config.json has no `max_history`.

## 1. What it is for

The relay is the server half of HumanityOS. One program, `HumanityOS`, is both the desktop app and
the server; run with `--headless` it is only the server. People's apps (the desktop app and the
website) connect to it to chat in channels, leave sealed direct messages for each other, read
history, upload files, join voice rooms and walk in the shared game world. Other relays connect to
it to share federated channels. It keeps everything in one SQLite database file.

It is a relay, not a home server: nobody signs up with it. A person is their key (a Dilithium3
public key derived from their recovery phrase), proves it to each server they connect to, and the
server stores only what it must. Private messages reach it already sealed, and it cannot read them.

## 2. How it works

### 2.1 The pieces

```
desktop app (src/net/ws_client.rs)        website (web/chat/app.js)
          \                                  /
           wss://<server>/ws  and  https://<server>/api/...
                         |
                  nginx (TLS, X-Real-IP, Host)          another relay (federation)
                         |                                   |
        axum router: build_router (src/relay/mod.rs:1398) ---+
          |  whole-router layers: CORS > security headers > per-address limits
          |  (ip_limit::edge) > the Host for signatures (audience::scope_host) > feature_gate
          |
          +-- /ws ---------> ws_handler (mod.rs:1814) -> handle_connection (relay.rs:2909)
          |                    sign-in, then a receive task and a send task per socket
          +-- /api/* ------> one handler function per route (api.rs, files.rs, chat_access.rs, ...)
          +-- /uploads, / -> static files
                         |
          RelayState (relay.rs:158): Storage (SQLite), one broadcast channel, in-memory maps
                         |
          background tasks: expiry, backups, federation dialling, the game world, owner checks
```

`RelayState` is the one shared object every socket and route holds (`Arc<RelayState>`). It owns the
database (`db: Storage`), the broadcast channel every socket listens to (`broadcast_tx`), the list
of signed-in people (`peers`), and the in-memory limits and memories (rate limits, the replay
memory, the flood defense, who may reach whom). Everything in memory is rebuilt at start; only the
database and a few key files outlive a restart.

### 2.2 Start

`run_relay` (src/relay/mod.rs:782) is the whole start, and both `HumanityOS --headless`
(src/program.rs:223) and the desktop's Host a node page (src/gui/pages/host_node.rs, on a thread of its
own) call it. In order:

1. Logging (`RUST_LOG`, default `info`), then `validate_environment`: `DATABASE_PATH` (default
   `data/relay.db`), `PORT` (default 3210), `BIND_ADDRESS` (default every interface; a dev relay
   sets `127.0.0.1`), warnings for a missing or short `API_SECRET`.
2. `Storage::open_resilient`: checks the file read-only, then runs the schema upgrade as one
   transaction; only a damaged file is replaced by the newest healthy backup
   ([storage.md](../ai/storage.md), "The open at start").
3. Continuous backup starts following the write-ahead log before anything else writes;
   `owner_only::tighten` makes the database, its keys and private folders readable by the relay's
   account alone.
4. Housekeeping: the backup key made if missing, the expiry pass, `HUMANITY_OWNER_ADMIN_KEY` and
   then `ADMIN_KEYS` granted admin, unfinished uploads settled, the server's own Dilithium3
   key made or loaded, the default channels made.
5. `RelayState::new` reads `data/server-config.json` (limits, feature switches), loads recent
   history, and builds the broadcast channel. The relay's own names for signatures are read
   (`audience::from_env`), an interrupted owner handover is finished, and an owner claim code is
   minted when the server has no owner.
6. The background tasks start (section 2.7), then the listener binds and `serve_on` serves the
   router on it, and on the owner's door and the onion door when they are set. On Ctrl-C or
   SIGTERM it finishes any hide in flight, saves the game world (when the game is on) and closes
   the continuous backup's generation.

### 2.3 One chat message, end to end

**Connecting.** The desktop app opens `wss://<server>/ws` from a background thread
(src/net/ws_client.rs; frames are polled once a frame by src/engine/frame_ws_poll.rs, and other
servers' sockets by src/engine/bg_connections.rs). The website opens `wss://<location.host>/ws`
(web/chat/app.js:1238 `openSocket`). nginx terminates TLS and passes the upgrade to
`127.0.0.1:3210` with `Host` and `X-Real-IP` set (scripts/nginx/humanity.conf).

**The upgrade** (`ws_handler`, mod.rs:1814). The edge layer has already decided the client's
address and checked its per-address allowance ([relay-request-checks.md](relay-request-checks.md),
sections 2.6 and 2.7). A browser's `Origin` must be on the origin allowlist. Frames and messages are
capped at 128 KB. The socket is handed to `handle_connection` with the client's address and its
`Arrival` (the `Host` it was opened to).

**Signing in** (relay.rs:2909 to about 3580). The flood defense gives the socket a slot
([flood-defense.md](flood-defense.md)). The client sends `identify` with its public key and name;
the relay answers `identify_challenge` with a fresh 32-byte nonce (and, under attack, a puzzle);
the client signs `hum/identify/v2\n{audience}\n{nonce}\n{key}` with its Dilithium3 key and sends
`identify_response`; `audience::verify_identify` checks it. Bots (`bot_*` keys) sign in with
`API_SECRET` instead. Then the erased-account check, the per-address cap on new identities
(handlers/sign_ups.rs), the name checks, the ban check, and registration in `peers`. The socket is
sent the peer list, the user list, its own profile, the channel list, #global's reactions and pins,
the voice channels, its reach settings and its line limit, and everyone else is told it arrived
(unless the person hides their presence). The socket must finish within 30 seconds (less in the
flood defense's proving pool).

**Sending.** The desktop builds `{"type":"chat","from","from_name","content","timestamp","channel"}`
plus `pq_signature`, a Dilithium3 signature over `content\ntimestamp`
(src/gui/pages/chat.rs:1351 `send_composed_content`, signing with
`net::identity::pq_sign_chat`). The website builds the same frame in `sendMessage`
(web/chat/app.js:2187). A line written while offline waits in an outbox and goes in turn.

**Receiving** (the receive task, relay.rs:3906). For every frame:

1. A kicked key's loop stops.
2. The key's message allowance for its tier (flood.rs `take_message`): over it, the frame is
   dropped and the person told once.
3. **The feature guard** (relay.rs:3940): the frame's `type` is looked up in
   `features::ws_message_feature`; a type whose feature the owner switched off is refused with a
   private notice (section 3.2).
4. Some types are dispatched as raw JSON straight to a handler (`sync_save`, `task_*`, `trade_*`,
   `game_*`, reports, the owner's messages and more). The rest are parsed into `RelayMessage`
   (relay.rs:670: 170 variants, 169 of them message types on the wire; `GameTo` is the relay's
   own, `#[serde(skip)]`, never sent or read as is) and matched.
5. **The `chat` arm** (relay.rs:4104), in order: the display name from `peers`; the mute check;
   a key a linked server banned from a shared room; `chat_gate::refused` (a new account's
   60-second wait, the role's length limit, the send limiter, the server's length limit);
   slash commands (a line starting `/` runs as a command and is never broadcast); a line that
   begins with a signing domain (`hum/<name>/v<n>` and a newline) is refused; `chat_access::post_refused`
   (who may post in the channel); then the `pq_signature` is verified off the async executor
   (relay.rs:5198; absent or wrong is refused, except for bots).
6. The relay builds a fresh `RelayMessage::Chat` whose `from` is the SOCKET's proven key, never
   the frame's own `from`, stores it (`store_message_in_channel`, src/relay/storage/channels.rs:306)
   and puts the row id on it as `message_id`.
7. It sends it into the broadcast channel (relay.rs:5287), calls the webhook if one is set, sends a
   Web Push to each @mentioned person who is offline and wants it, and, for a federated channel,
   hands the line to the linked servers (`forward_to_federation`, handlers/federation.rs:81),
   awaited so an edit sent right after it is numbered after it (BUG-249).

**Delivering** (the send task, relay.rs:3589). Every socket has its own receiver on the one
broadcast channel and its own task that loops over it. For each message it skips what this socket
must not get: a typing indicator from itself, a channel line its key may not read
(`chat_access::may_see`), presence-hidden people in a peer list, and every unicast message not
addressed to it (section 2.4). What is left is serialized to JSON and written to the socket. The
sender's own sockets get the line too (multi-device), and each app marks its own copy sent when it
comes back (frame_ws_poll.rs:210 on the desktop; web/chat/app.js `case 'chat'` on the website). A
socket that falls more than `broadcast_capacity` messages behind skips to the present and is sent
`resync` (relay.rs `recv_skipping_lag`), so it fetches its mailbox and history again rather than
being disconnected, and asks who is in view in the shared world (`game_view_again`). How far behind the
slowest one is and how often one skipped in the last hour: `queue_watch.rs`, shown to the owner under System health.

**Reading history** is not on the socket: an app reads a channel with `POST /api/messages`, a
signed request (src/net/chat_read.rs; src/relay/chat_access.rs), or `GET` for a channel open to
anyone ([chat-access.md](chat-access.md)), a page at a time: the newest, the lines `after` a row
id, or those `before` one, each answer naming the `before` of the page ahead of it (`older`), so
a channel is read back to its first post (BUG-552).

**Closing.** When either task ends the other is aborted; the socket gives up its game and voice
seats and its upload token, and the person's departure is announced only if no other socket of
theirs is still open (handlers/live_conns.rs). A teardown touches only state carrying its own
connection id, so a dying old socket cannot evict a newer one: whose it is is looked at under the
same lock that takes it away (`take_off_the_list`, BUG-765; a look before it left a gap).

**One list at a time.** Who is here (`peers`), the statuses, the voice rooms and the shared world each have a lock of their own. Whoever
needs two reads the first, lets it go, and then asks for the next (BUG-795). The world's lock may be held while a socket's seat is looked up (`live_conns`), never the other way round.

### 2.4 Broadcast and unicast

There is one `tokio::sync::broadcast` channel, and a message meant for one person still goes
through it: the message carries the recipient (`to`, `target`, `sender`), and every socket's send
task drops it unless it names that socket's key (`RelayMessage::Private`, `DmNew`, `DmBatch`,
`ProfileData` with a target, `CallCredentials`, `ChatRefused`: about fifty types in all). The house
pattern, in [code-patterns.md](../ai/code-patterns.md) "Key patterns", is a `target:
Option<String>` field and a `continue` in the send loop. A message with no target where one is
required (a `DmNew`) goes to nobody.

### 2.5 Direct messages take another path

A private message is never a `chat` frame. The sender's app seals it to the recipient's checked key
card and sends `dm_put` with the envelope; `handle_dm_put` (handlers/msg_handlers.rs:446) checks
who may reach the recipient and the DM limits, stores the envelope in `dm_mailbox` with no sender
column (storage/dms.rs), answers the sender (`dm_put_ok` or `dm_put_refused`) and tells the
recipient's sockets `dm_new`. Each device pages its own mailbox with `dm_fetch`, opens the
envelopes locally and clears them with `dm_purge`. The algorithms are the DM rows of
[cryptography.md](../reference/cryptography.md); the table is in [storage.md](../ai/storage.md).

### 2.6 The REST routes beside the socket

`build_router` (src/relay/mod.rs:1398) is one chain of `.route(path, method(handler))` calls, 146 of
them on 2026-12-11, grouped by comments. It is the only complete list of routes: grep it before
deciding a route does not exist. The handlers live by subject: `api.rs` (the bot API, tasks, bugs,
members, the vault, the data folder, account export), `api_market.rs`, `api_v2_*.rs` (signed
objects, P2P groups, DIDs, credentials, governance, recovery), `files*.rs` and `resumable.rs` (the
Files page and uploads), `chat_access.rs` (history, pins, reactions), `push_routes.rs`,
`front_door.rs`, `admin/` and `backup_stream/` (admin panels), `handlers/held.rs` and
`handlers/owner.rs`. A route that takes a big body sets its own `DefaultBodyLimit`.

Five layers wrap the whole router; the last one added is the outermost, so a request meets them in
this order: CORS (the origin allowlist), `security_headers`, `ip_limit::edge` (the client's
address, per-address limits), `audience::scope_host` (the `Host` a signature must name),
`feature_gate` (a switched-off feature answers 403), then the handler. The owner's door wraps all of
it once more with `Extension(Door::Owner)`, which no client can set.

A route that acts for a person checks a signed request first:
`signed_request::check(&state, key, timestamp, sig, &purpose, "route_tag").await?`
([relay-request-checks.md](relay-request-checks.md), sections 2.1 and 2.2). The bot routes (`POST
/api/send`, the task writes) take `Authorization: Bearer <API_SECRET>` instead.

**Adding a route:** the step-by-step guide is [adding-a-relay-route.md](../dev/adding-a-relay-route.md).
In short: the `.route(...)` line in `build_router`, the handler beside its subject, a row in
`features::ROUTE_FEATURES` when a switchable feature owns it, the right class in `ip_limit::Class::of`
(the test `every_route_has_a_class_and_no_api_route_is_static` reads `build_router`), and
`signed_request::check` with a fixed tag when it acts for a person.

### 2.7 Background work

Started in `run_relay`, each a `tokio::spawn` loop:

| Task | Every | Where |
|---|---|---|
| Owner checks (handovers past their window, waiting hides) | 60 s | handlers/owner.rs `minute_pass` |
| Continuous backup shipper (idle while backup is off) | about 10 s | backup_stream/ |
| Federation: dial the trusted peers (only with `federation` on) | once, 5 s after start | handlers/federation.rs `start_federation_connections` |
| Call forwarder and STUN on one UDP port (only with `voice` on) | always listening | call_forwarder.rs |
| Game world tick, 30 s world save, ambient chatter, time sync (only with `game` on) | 50 ms, 30 s, 45 s, 5 s | mod.rs, handlers/game_state.rs |
| Scheduled re-votes | hourly | governance_revotes.rs |
| Expiry pass, then a sealed `VACUUM INTO` snapshot in `data/backups/`, newest 5 kept | 6 h | mod.rs, storage/expiry.rs, storage/backup_crypto.rs |

### 2.8 Other relays

A peer relay opens `/ws` like a person but sends `federation_hello` first; `handle_connection`
hands the whole socket to `run_inbound_peer` (handlers/federation.rs:513), which checks the peer's
server-key signature and trust tier. Outbound links are dialled by `start_federation_connections`.
A line in a federated channel travels as a numbered log with catch-up (handlers/federation_log.rs),
and each peer has a per-kind allowance (handlers/federation_flow.rs). The design and its state are
[server_federation.md](../network/server_federation.md) and
[federation-activation.md](federation-activation.md).

### 2.9 Headless mode and the server build

`HumanityOS --headless` runs `run_relay` on a tokio runtime and nothing else (src/program.rs:223). The
`relay` Cargo feature is the server alone; `native` (the desktop, the default) includes `relay`, so
the desktop links the whole server and its Host a node page runs the same `run_relay`. The servers
run a relay-only build, `cargo build --release --features relay --no-default-features`, which
leaves out the window, audio and GUI libraries. Since 2026-10-30 GitHub builds it
(`.github/workflows/deploy.yml`, on Ubuntu 22.04 so its glibc runs on Debian 12), and the server
only swaps the finished program in and restarts the relay when Rust or `data/` changed (except
`data/library/`, `data/coordination/` and `data/performance/`, which never restart it). Every push
of Rust must also pass `cargo check --features relay --no-default-features`
([release.md](../ai/release.md)).

## 3. Data and modding

### 3.1 The data files

| File | Format | Read | What it holds |
|---|---|---|---|
| `data/server-config.json` | JSON | once at start (restart to change) | `server_name`, `server_description`, `owner_key`, `max_connections` (default 500), `broadcast_capacity` (default 256), `reconnect_grace_secs` (a dropped player keeps their place, default 90), `features` (3.2), `funding` |
| `data/admin/actions.json` | JSON | compiled in (`include_str!`) | the admin action registry (section 4.2) |
| `data/admin/ops_registry.json` | JSON | read by the apps | the Admin map: every owner task, in the app or not |
| `data/server/default_channels.json` | JSON | compiled in | the channels every server makes (#global, #local, #announcements, #feedback) |
| `data/safety/report_reasons.json` | JSON | once at start | the reasons a report may give |

The two compiled-in files are deliberate: the server swaps in a program built elsewhere, so what it
runs is what its build says. Settings an admin changes in the app (roles, retention, channels,
the flood defense's limits) live in the database, not in files. Everything the relay reads from the
environment (`PORT`, `BIND_ADDRESS`, `ALLOWED_ORIGINS`, `TRUSTED_PROXIES`, `PUBLIC_HOSTS`,
`API_SECRET`, `ADMIN_KEYS` and the rest) is listed in [SELF-HOSTING.md](../admin/SELF-HOSTING.md),
"Configuration".

### 3.2 The server feature switches (src/relay/features.rs)

An owner chooses what their server offers with the `features` block of `data/server-config.json`:
`chat`, `game`, `market`, `vault_backup`, `uploads`, `tasks`, `voice`, `live_video`, `federation`,
`push`. Every switch defaults to on: a missing block, a missing key or a value that is not a boolean
means on, so a typo never turns something off (`Features::from_config`). A switched-off feature is
refused, not hidden. The HTTP gate and the socket guard cover clients; a peer server's socket never
passes the socket guard, so it checks `federation` itself:

- **HTTP:** `feature_gate` (mod.rs:163) asks `route_feature(path)`, which matches the table
  `ROUTE_FEATURES` (features.rs:214) by path segment, longest prefix first, and answers 403 with
  `{"error":"feature_disabled","feature":...}`.
- **The socket:** the guard at relay.rs:3940 asks `ws_message_feature(type)` (features.rs:297) and
  answers a private notice. The socket itself is never refused.
- **A peer server's socket:** a peer's `federation_hello` is taken before sign-in (relay.rs:3025)
  and never reaches the socket guard, so with `federation` off `run_inbound_peer` closes the socket
  at the hello (handlers/federation.rs:526), and `federation_log::ingest` drops every frame a linked
  server sends, whichever side dialled (handlers/federation_log.rs:368).

Some things can never be switched off, so an owner cannot lock themselves out and a person keeps
their own protections: `/health`, `/api/server-info`, members, profiles, key cards and account
export (`POST /api/account/export`, kept out of `ROUTE_FEATURES` on purpose since it moved off the
socket on 2026-09-06) over HTTP; over the socket the list `WS_ALWAYS_ON` (features.rs:437), each
with its reason (sign-in, the owner's own administration, devices, privacy, reach, reports, account
erase, key cards).
Turning `game` off also stops the simulation loops; `voice` off never opens the call forwarder's
UDP port; `federation` off never dials peers. The live switches are published on
`/api/server-info` as `features`. A feature name is a Rust enum, not data, on purpose: a name means
something only when code enforces it. Admin's view: [SELF-HOSTING.md](../admin/SELF-HOSTING.md),
"Choosing what your server hosts".

### 3.3 Where the data lives on disk

On a server the working folder is the checkout (`/opt/Humanity`). Beside `data/relay.db` (and its
`-wal` and `-shm`): `backup.key` (seals every backup), `erased-accounts.key` (the erased-account
fingerprints), `vapid_private.key` (Web Push), `held/` (hide and keep's sealed packages, NOT in the
database's backups), `uploads/` (public files), the private folders (`media-members`,
`uploads-resume`, `media-waiting`, `backup-stream`, `backup-host`), `backups/` (the 6-hourly sealed
snapshots) and, while the server has no owner, `owner-claim-code.txt`. The checkout's own
`backups/` holds "Back up now" copies and the server's 30-minute snapshots. The server's
federation key is a row in the database. Moving a server carries `relay.db`, `backup.key`,
`erased-accounts.key` and `held/` together. The schema, the removed tables and the upgrade rules:
[storage.md](../ai/storage.md).

## 4. Interfaces

### 4.1 Who talks to it

- **The desktop app:** the socket (src/net/ws_client.rs, polled by src/engine/frame_ws_poll.rs),
  background sockets to other servers (src/engine/bg_connections.rs), signed REST calls
  (src/net/http.rs, src/net/chat_read.rs, src/net/identity.rs `pq_sign_request`), and the Host a
  node page, which runs a relay in-process (src/gui/pages/host_node.rs).
- **The website:** the socket (web/chat/app.js, web/shared/relay-session.js), signed REST calls
  (web/chat/pq.js, web/shared/pq-relay-auth.js).
- **Other relays:** `/ws` with `federation_hello`, `GET /api/federation/servers` (the peer
  directory), `/api/backup-host/*` for continuous backup kept for another server.
- **Bots and hooks:** `POST /api/send` and the task routes with `API_SECRET`, and a bot sign-in on
  the socket; `POST /api/github-webhook` with `WEBHOOK_SECRET`.
- **Monitoring:** `GET /health` answers `"status":"ok"` with the message count and connected
  sockets, or 503 `"degraded"` when the database cannot be read (mod.rs `health_report`).

### 4.2 The admin action registry

Every action a server's admins and moderators can take is an entry in `data/admin/actions.json`
(id, label, role, inputs, danger level, how it runs), compiled into the relay
(src/relay/admin/mod.rs). `GET /api/admin/actions` lists it to anyone; `POST
/api/admin/actions/run` runs one, signed over `admin_action\n{id}\n{BLAKE3 of the inputs}`, used
once, then checked for role, confirm word and inputs, and written to the admin log. Both apps
render the registry (the Alert channels and Federation panels run on it). The design, the Admin map
(`ops_registry.json`) and the remaining CLI debt: [in-app-ops.md](in-app-ops.md).

### 4.3 Continuous backup

The relay follows its own write-ahead log every few seconds, seals the new pages under a key
derived from `data/backup.key`, and ships them in order to a folder, an S3-compatible bucket or
another HumanityOS server, with periodic snapshots and a restore drill that never touches the live
file. A server loses at most about a minute of data. Controlled from Server Settings > Backups and
the website's Backups panel (`POST /api/admin/backups`); `HumanityOS --restore-backup` and
`--backup-drill` work with no relay running. Runbook: [continuous-backup.md](../admin/continuous-backup.md).

## 5. Rules that must stay true

- **One door per plane for the feature switches.** For clients a feature is enforced only by
  `feature_gate` and the socket guard, never per handler; a peer server's socket checks
  `federation` itself, at the hello and in `federation_log::ingest` (section 3.2). Every inbound
  socket type is classified or named in
  `WS_ALWAYS_ON`: `every_inbound_ws_type_is_classified_or_explicitly_always_on`, and the HTTP side
  through a real socket in `a_disabled_feature_refuses_at_the_api_and_an_enabled_one_still_serves`
  (features.rs tests).
- **A line's sender is the socket's proven key**, never a field the client wrote, and a human line
  without a valid `pq_signature` is refused (relay.rs:5198).
- **Every route has a per-address class**, and nothing under `/api/` is static
  (`every_route_has_a_class_and_no_api_route_is_static`, src/relay/ip_limit_tests.rs).
- **A socket that falls behind skips, it is not dropped** (`recv_skipping_lag`, tests in
  src/relay/relay_wire_tests.rs).
- **The relay listens on `BIND_ADDRESS`** (`run_relay_listens_on_the_bind_address_setting`,
  mod.rs); a dev relay binds 127.0.0.1.
- **`/health` never reports a broken database as ok** (`an_unreadable_database_is_degraded_not_ok`).
- **The schema rules:** no ALTER-added column in the main schema batch
  ([schema_alter_order_lint.rs](../../tests/schema_alter_order_lint.rs)), account export and erase
  name only real tables ([account_sql_lint.rs](../../tests/account_sql_lint.rs)), and the removed
  tables stay removed ([storage.md](../ai/storage.md), "Removed tables").
- **Every admin action is in the registry**
  ([admin_action_coverage.rs](../../tests/admin_action_coverage.rs)).
- **relay.rs and msg_handlers.rs have line budgets** (tests/file_size_ratchet.rs): new socket work
  goes in a handler file, not the loop.
- **The relay build compiles on its own:** `cargo check --features relay --no-default-features`
  before every push of Rust; `just verify-relay` runs the relay's test battery.

## 6. Limits and known gaps

- **The feature switches have no in-app control.** They are a hand edit of
  `data/server-config.json` and a restart, and the Admin map (`data/admin/ops_registry.json`) has
  no entry for them, against the GUI-first rule. No code under `src/gui/` or `web/` reads the
  `features` object from `/api/server-info` either; apps learn of a switch when they are refused.
- **Every message passes every socket.** Unicast frames ride the one broadcast channel and each
  socket's task drops what is not its own, so the work per message grows with the number of
  connected sockets. Fine at today's size; an observation for MMO scale, not a measured problem.
- **Receivers trust the relay's signature check.** The relay verifies a line's `pq_signature` and
  does not pass it on (the `Chat` variant carries no person's signature), so another app cannot
  check a line itself.
- **Some files are found by the working folder, others beside the database.**
  `data/server-config.json`, `data/vapid_private.key` and `data/owner-claim-code.txt` are read
  relative to the process's working folder, while `backup.key`, `erased-accounts.key` and `held/`
  sit beside `DATABASE_PATH`. With the default path they are the same folder.
- **Memory is per run by design.** Rate limits, the replay memory, reach counts and the flood
  defense's state start empty after a restart (the no-caches rule).
- **Federation has only ever linked the operator's two servers.** Phase 4 (vetted third-party
  peers) is not built ([federation-activation.md](federation-activation.md)).
- **`scripts/tests/relay-follow.test.js` is flaky under load** ([PRIORITIES.md](../PRIORITIES.md),
  the "NOW (2026-10-24)" block, item 8, "Smaller leftovers from the wave").

## 7. What is next

Written plans:

- **Rung 3 of the crate split:** the relay becomes its own crate, and its storage
  (`src/relay/storage/`, about a third of the server) a `humanity-storage` crate
  ([crate-split.md](crate-split.md), "Order of work").
- **The in-app ops console's remaining slices:** the relay-to-system bridge (designed, not built),
  the Backups panel's actions through the run endpoint, the MCP server's admin tools
  ([in-app-ops.md](in-app-ops.md); [PRIORITIES.md](../PRIORITIES.md), the "NOW (2026-10-24)"
  block, item 8, "Smaller leftovers from the wave").
- **Federation Phase 4**, vetted third-party peers ([federation-activation.md](federation-activation.md)).
- **Link previews** through the outbound guard, chat-access rung 3 ([chat-access.md](chat-access.md)).

Suggestions (this writer's, not decided): give the feature switches a Server Settings control and
an Admin map entry; let the apps read `features` from `/api/server-info` to hide what a server does
not offer.

## 8. Where to look

- `src/program.rs:223`: `--headless`.
- `src/relay/mod.rs`: `run_relay` (:782), `build_router` (:1398, every route), `feature_gate`
  (:163), `ws_handler` (:1814), `health`.
- `src/relay/relay.rs`: `RelayState` (:158), `RelayMessage` (:670), `handle_connection` (:2909),
  the send task (:3589), the receive task (:3906), the chat arm (:4104).
- `src/relay/handlers/`: one file per subject (`msg_handlers.rs` the largest; `chat_gate.rs`,
  `broadcast.rs`, `live_conns.rs`, `sign_ups.rs`, `federation*.rs`, `owner.rs`, `reach.rs`, ...).
- `src/relay/storage/mod.rs`: `Storage`, the schema and its upgrade; `pool.rs`: the read pool
  beside the one writer; one file per table family.
- `src/relay/features.rs`: the switches, both maps, `WS_ALWAYS_ON`, and their tests.
- `src/relay/admin/`, `src/relay/backup_stream/`: the registry and continuous backup.
- Tests: `just verify-relay` (the relay's lib tests in its own build),
  `cargo test --features relay --no-default-features --test federation_two_relays`,
  `just verify-second-player` (a real throwaway relay), and the rest in the
  [crate card](../crates/humanity-relay.md), "How to test it".

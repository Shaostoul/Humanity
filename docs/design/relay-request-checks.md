# Relay request checks: how the server decides a request is genuine and within limits

**Status (2026-12-11):** built. Signed requests under their own domain line since 2026-11-20;
the audience (the server's address in every signature), the bounded replay memory and the
canonical key since 2026-11-21, with three review rounds the same day; the owner's door since
2026-11-21; one place that decides the client's address, and per-address limits on every route,
since 2026-10-22; the onion door (an address per Tor circuit) since 2026-11-29; the guard on the
server's own outgoing requests since 2026-11-06; an unset origin list naming only the server's own
site since 2026-11-20. Nothing here is planned-but-unbuilt; the known residuals are in section 6.
**Code:** `src/relay/signed_request.rs`, `src/relay/audience.rs`, `src/relay/replay_memory.rs`,
`src/relay/client_addr.rs`, `src/relay/ip_limit.rs`, `src/relay/origins.rs`,
`src/relay/outbound.rs`, `crates/humanity-protocol/src/signed_request.rs`. **Data:** none (settings
are environment variables; the shared test fixture is `scripts/tests/fixtures/signed-request-v2.json`).
**Related:** [relay-architecture.md](relay-architecture.md) (where these checks sit in the flow),
[cryptography.md](../reference/cryptography.md) ("Signed requests", "Sign-in": the canonical,
much longer record, with every review round), [flood-defense.md](flood-defense.md) (sign-in under
attack), [code-patterns.md](../ai/code-patterns.md) ("Signed requests", for writing one),
[SELF-HOSTING.md](../admin/SELF-HOSTING.md) (the settings).
**Checked against the code 2026-12-20 (BUG-593, section 2.7):** a member's signed read of a
conversation is its own class, `chat_read` (`ip_limit.rs` `chat_read`), no longer a write.
**Checked against the code 2026-12-11 (fact-checked):** every signed route takes its fields in a
JSON body since BUG-518's fix; `body_hash` lives in the protocol crate; the per-address table
counts address-and-class entries.

## 1. What it is for

Every request that reaches the relay, over HTTP or the WebSocket, has to answer four questions
before it changes anything or reads anything private:

1. **Who is asking?** The person proves they hold a key by signing the request with it.
2. **Was it meant for this server?** The signature names the server's address, so a request sent
   to one server is worthless at another.
3. **Is it new?** A signature is good for a few minutes and only once.
4. **Where does it come from, and how much is it asking?** The client's address, decided in one
   place that cannot be fooled by a header, limits how many requests it may make.

Two related guards point the other way: which browser pages may call the relay at all (the origin
allowlist), and where the relay itself may send a request when someone hands it an address (the
outbound guard). No password is involved, and apart from the per-socket upload token (2.8) the
server holds no session: a person is their key, and each request carries its own proof.

## 2. How it works

### 2.1 Signed requests: what is signed

A person's app signs a request with their Dilithium3 key (the identity key derived from their
recovery phrase; the algorithm names are those of [cryptography.md](../reference/cryptography.md))
over these bytes, one item per line (`request_preimage`,
crates/humanity-protocol/src/signed_request.rs:69):

```
hum/request/v2
{audience}      the address the app sent the request to, e.g. united-humanity.us or 127.0.0.1:3210
{purpose}       what the request does and to what
{timestamp}     Unix milliseconds
```

The **purpose** names the action and its target, so a signature for one thing is no good for
another: `delete_upload\n{filename}`, `chat_read\nmessages\n{channel}`,
`admin_action\n{action id}\n{BLAKE3 of the inputs}`, or for a request with a body
`vault_sync\nPUT\n{BLAKE3 of the body}` (`body_hash` in crates/humanity-protocol/src/signed_request.rs,
re-exported by src/relay/signed_request.rs; `method_purpose` in src/relay/api.rs). A purpose names a
body by its hash, never the body itself, and may be at most 2,048 bytes.

The request carries `key` (the public key, 3,904 lowercase hex characters), `timestamp` and `sig`,
ALWAYS in a JSON body, never the query string: a key and signature are about 10 KB, past nginx's
default `large_client_header_buffers` (four buffers of 8 KB), which scripts/nginx/humanity.conf never
raises, so nginx refuses such an address with 414 before the relay sees it. A route with nothing else
to say takes `api::SignedBody` (src/relay/api.rs). A read is a POST (`POST /api/vault/sync`
`vault_sync_read`, `POST /api/me/system` `system_profile_read`, `POST /api/admin/stats`, the Files
routes), and a delete is a DELETE with a body (`DELETE /api/trade/orders/{id}` `cancel_trade_order`,
`DELETE /api/listings/{id}/reviews/{review_id}` `delete_listing_review`, src/relay/api_market.rs;
`DELETE /api/vault/sync`). Until 2026-12-11 the first four of those took the fields in the query
string and could not work behind nginx (BUG-518); the query forms were removed outright, the unused
GET form of `/api/admin/stats` with them. tests/signed_query_lint.rs refuses a relay handler that
hands `Query<...>` fields to `signed_request::check`, and scripts/tests/signed-in-body-web.test.js a
website page that puts `sig=` in an address.

The signers are `pq_sign_request` and `next_request_timestamp` on the desktop (src/net/identity.rs) and `pqSignRequest`, `pqAudience` and `getPqSignedAuth` on the website
(web/chat/pq.js, web/shared/pq-relay-auth.js). Each request gets its own millisecond, because the
relay takes a signature once.

**Why a domain line first.** Until 2026-11-20 a request was signed over `purpose\ntimestamp`,
exactly the shape of a chat line (`text\ntimestamp`), and chat signatures are broadcast to the
room. Posting the chat line `account_export` handed everyone a working credential for
`POST /api/account/export`. Now every request starts `hum/request/v2`, and a chat line that begins
with a signing domain (`hum/<name>/v<n>` then a newline) is never signed by the apps and is refused
by the relay (`starts_with_signing_domain`), so no chat signature can equal a request's bytes.

### 2.2 The check, in order

A route calls `signed_request::check(&state, key, timestamp, sig, &purpose, "route_tag")`
(src/relay/signed_request.rs:264) before it makes any role, ownership or rate decision from the key
(the live video publisher's first frame on `/ws/live/pub` uses `check_for` with that socket's
arrival, src/relay/live.rs). No route builds the signed bytes itself. `check_at` (:292) runs, cheapest first:

1. A key and a signature at all, else `unsigned`.
2. The key in its one form (lowercase hex of a Dilithium3 key) and a purpose of at most 2,048 bytes,
   else `malformed`.
3. The time at most 5 minutes old and at most 30 seconds ahead of the relay's clock, else `clock`.
4. The audience (2.3) and the signature together: the signature is verified off the async executor
   whatever the audience, and a refusal of either gets the same words, code and status, so a prober
   cannot learn which names the server answers to from the answer or from the time it took.
5. The time is not older than this run's start (2.4), else `before_start`.
6. The replay memory has never seen this request (2.4), else `replay`.

Each refusal (`SignedRefusal`) has a code a client chooses its words by, the relay's own words, and
a status: 400 for `clock` and `malformed`, 401 for the rest (409 for a replay on the routes that
always answered so, `plain_replay_conflict`).

### 2.3 The audience: was it meant for this server?

Round 2 (2026-11-21) found that a request named no server: any server a person sent a request to
could replay it at another server inside the five minutes (the desktop signs a history read for
every channel a server lists), and a server could pass another server's sign-in challenge through
to the person's app and become the person there. Now every signature names its server, the way a
passkey is bound to its site.

The app takes the audience only from the address IT opened, never from anything the server says:
`audience_of(url)` on the desktop reads the URL twice (by hand and with the WHATWG URL parser the
HTTP client sends with) and signs nothing when the two disagree; the website uses `location.host`.
The relay takes the audience a request claims from its `Host` header (`audience::scope_host`; nginx
passes it with its port, `proxy_set_header Host $http_host`) and `OwnNames::admit` asks, in order:

1. Is it the address this request or socket was actually sent to?
2. Is it one of this relay's own names? These are read once at start (`OwnNames::from_settings`):
   `PUBLIC_HOSTS`, every `https://` origin in `ALLOWED_ORIGINS`, and `TURN_PUBLIC_HOST` (else
   `TURN_SERVER_HOST`) when it is a domain name. Loopback names count only behind the dev and test
   switch `HUMANITY_DEV_LOOPBACK_NAMES=1`, never from the bind address alone, because a public relay
   behind nginx or Tor listens on loopback too.
3. May this client use that name from where it is? A loopback name only from a loopback client; a
   local-network name (a private address, or a `.local`, `.lan`, `.home.arpa`, `.internal` or
   one-word name) only from a client on that network; the shared carrier range 100.64.0.0/10 is its
   own network unless the owner sets `ON_TAILNET=1`. The client's address here is the connection's
   own, never a header's, and a connection through any proxy is never local (2.6).

**The owner's door.** A relay given `OWNER_PORT` also listens on 127.0.0.1 at that port, which is
how its owner's own app reaches it. The names `127.0.0.1`, `localhost` and `[::1]` at that port are
taken only through that door, from a connection with no forwarding header, and only for the owner's
key (`HUMANITY_OWNER_ADMIN_KEY`, `OwnNames::admit_signer`). The door also keeps its own per-address
counts (`audience::door_key`), so a visitor forwarded from the same computer cannot spend the
owner's allowance.

Every refusal of an audience, a port, a reach, the door or a signature is the one sentence
`REFUSED_AS_REACHED` (audience.rs:300): "This server cannot take this signature: it was not made
for this server as you reached it, or it does not match what was sent. ..." The details go to the
server's log.

### 2.4 Refusing a repeated request

**The replay memory** (src/relay/replay_memory.rs). After the cheap checks and the signature pass,
`ReplayMemory::first_use` records a fixed 16-byte entry: the first half of a SHA-256 over the key
in lowercase, the route's fixed tag, the time and the purpose. The tag is a `&'static str` written
in the code, so request text never names an entry. A second request with the same entry is refused.
The memory holds at most 200,000 entries (about 13 MB), forgets the oldest first, and forgets any
entry older than 6 minutes (longer than the 5 minutes a request may be old plus the 30 seconds it
may be ahead, so an entry outlives the request it guards).

**Requests from before a restart.** The replay memory is not kept across runs (the no-caches rule),
so a request signed before the relay last started is refused instead (`StartedAt`,
signed_request.rs:191). The start is taken from the relay's own clock readings, never a request's
time, only ever raised, and a forward jump of the clock counts for good only after the clock has
held it for an hour, so one bad time-server answer cannot lock everyone out. A device whose clock
is behind is told so in words, with the number of seconds.

### 2.5 The sign-in and chat lines on the socket

A socket does not sign each frame as a request. It signs in once: the relay sends a fresh 32-byte
nonce in `identify_challenge`, and the app signs `hum/identify/v2\n{audience}\n{nonce}\n{key}`
(`identify_preimage`), where the audience must be exactly the `Host` the socket was opened to
(`audience::verify_identify`, called from relay.rs at `identify_response`). An app signs only a
nonce of the relay's shape (`is_identify_nonce`). After that, everything on the socket (slash
commands included) runs as that proven key. Each chat line also carries its own Dilithium3
signature over `content\ntimestamp`, checked on arrival
([relay-architecture.md](relay-architecture.md), section 2.3). Under load a newcomer's sign-in also
needs a small proof of work; the sign-in allowances, the room kept for known members and the
puzzle are [flood-defense.md](flood-defense.md).

### 2.6 The client's address behind nginx

The relay normally sits behind nginx on the same machine, so every connection it sees comes from
127.0.0.1, and the visitor's address arrives in a header nginx writes (`X-Real-IP`, or
`X-Forwarded-For`). A header is only text: a client that reaches the relay directly can write any
`X-Real-IP` it likes, and nginx passes a client's own `X-Forwarded-For` through and only appends to
it. Until 2026-10-22 the socket's limits read the first `X-Forwarded-For` entry, the one the client
writes, so a script could be a new address on every connection.

The rule (src/relay/client_addr.rs): a header naming the client is believed only when the
connection itself comes from a **trusted proxy** (loopback by default; `TRUSTED_PROXIES` lists
addresses or networks, or `none`). From a trusted proxy: `X-Real-IP` when it holds an address that
is not itself a proxy, else the right-most `X-Forwarded-For` entry that is not a proxy, else the
proxy's own address. From anyone else: the connection's own address, and every header is ignored.

This is decided in ONE place, `ip_limit::edge`, for every request before any route sees it. The
edge then rewrites the headers (removes `X-Forwarded-For`, sets `X-Real-IP` to the decided address)
so every reader after it, such as the socket's sign-in limits in `ws_handler` and the Files page's
counts, reads one header that can be believed. For **reach** (whether a client is on this computer
or this network, 2.3) the edge keeps a separate answer, `DirectPeer`: the connection's own address,
and none at all when any forwarding header is present or the connection came from a proxy on
another machine. A header never makes a client local.

Addresses are counted in **buckets**: an IPv4 address as itself, an IPv6 address as its /64 (one
home is usually given a whole /64), no address as one shared `unknown` bucket, which is the
strictest. A request through the **onion door** (`ONION_PORT`, src/relay/onion.rs) is counted by
the address Tor gives its circuit (range `fc00:dead:beef:4dad::/96`, whole address), reads no
header and is never local; at the relay's main port an address in that range counts as unknown, so
only the onion listener can produce one.

### 2.7 Per-address limits

`ip_limit::edge` (src/relay/ip_limit.rs) sorts every request into a class
(`Class::of(method, path)`, which has no "unlimited" answer) and takes one request from that
address's allowance for the class:

| Class | What | At once | Then a minute |
|---|---|---:|---:|
| `bot` | `POST /api/send`, the GitHub webhook, task and project writes (shared-secret routes) | 20 | 60 |
| `costly` | search, skills search, the Wallet's questions to Solana (`/api/v2/solana/read`), a zk proof check, a release signature, trust scores, proposal tallies | 20 | 60 |
| `write` | any other POST, PUT, PATCH or DELETE under `/api/` | 30 | 120 |
| `chat_read` | a member's signed read of a conversation, a POST only because a key and a signature are too long for an address: `/api/messages`, `/api/pins`, `/api/reactions`, `/api/v2/groups`, a group's `members`, `messages`, `epoch` and `epochs`, `/api/v2/objects/{id}` | 120 | 600 |
| `upload` | uploads, resumable pieces, another server's backup pieces | 60 | 600 |
| `read` | any other read under `/api/`, `/files/<id>`, `/health` | 240 | 1,200 |
| `socket` | opening `/ws` or `/ws/live/` | 60 | 120 |
| `static` | `/uploads/` and the web pages | 600 | 3,000 |

Until 2026-12-20 the signed reads were writes, so one home's desktop app, reading an open group's
log every 2 seconds, spent the writes' allowance for every device behind that address, and the
website's rooms read as empty (BUG-593, BUG-590). Their own class keeps reads from starving posts,
and posts from starving reads.

An allowance is a bucket that refills at the steady rate up to its burst. A request that finds it
empty gets 429 with `Retry-After`, and the address is held for the next step of the Fibonacci
sequence the chat limiter uses (1, 1, 2, 3, 5, 8, 13, 21 seconds): asking during the hold moves it
one step further, waiting as told does not, and a minute with no refusal starts it again.

The table is bounded: at most 50,000 entries, one per address and class, so an address busy in
three classes takes three; when full it drops entries quiet for two minutes (at most once a second), and a newcomer that still does not fit shares one overflow bucket per
class with everyone else who did not fit, so a flood of addresses is limited together, never not at
all. Requests that resolve to a trusted proxy's own address (a nginx location missing its
`X-Real-IP` line, or a bot on the same machine) share one bucket at ten times the allowance, so the
site stays usable while that line is fixed. The admin stats (`/api/admin/stats`) report the
entries tracked and held and the refusals by class.

Other limits live with their own subjects: the sign-in allowance per address and per key, and the
message allowance per key by tier ([flood-defense.md](flood-defense.md)); at most 5 new identities
an hour from one address (handlers/sign_ups.rs); chat's send limiter (handlers/chat_rate.rs) and
the DM limits (handlers/dm_rate.rs).

### 2.8 The other credentials

- **The shared bot secret.** `POST /api/send` and the task and project writes take
  `Authorization: Bearer <API_SECRET>`, compared in constant time (`check_api_auth`,
  src/relay/api.rs:41); a bot (`bot_*` key) signs in on the socket with the same secret instead of
  a Dilithium3 signature. The relay warns at start when the secret is missing or shorter than 32
  characters.
- **The upload token.** Each signed-in socket is given its own token (on its own entry in the peer
  list). Uploads and members-only files take it (`token`, or the `X-Upload-Token` header); it ends
  when that socket closes. A ten-minute ticket for one members-only file lets a player stream it
  without putting the token in an address (src/relay/files_ticket.rs).
- **Server to server.** Federation is signed by the server's own Dilithium3 key, and a peer must
  be raised to trust tier 2 before it is dialled or its hello accepted
  ([server_federation.md](../network/server_federation.md)). Continuous backup kept on another
  server is signed by a separate Dilithium3 backup sending key, over the operation, the object's
  name, a hash of the body and the time (src/relay/backup_stream/peer.rs and host.rs; the
  "Continuous backup" row of [cryptography.md](../reference/cryptography.md)). Neither is ever a
  person's key, and both keep their own message shapes.

### 2.9 Which browser pages may call the relay

`ALLOWED_ORIGINS` (comma-separated `https://` origins) builds three gates from one list
(src/relay/mod.rs `allowed_origins`): the WebSocket's `Origin` check, the CORS allow list, and the
Content-Security-Policy's `connect-src`. Unset, it names only this server's own site
(`origins::own_site`, from `TURN_PUBLIC_HOST`) and, for the socket, a page this server itself served
over https (BUG-329: until 2026-11-20 an unset list meant united-humanity.us's addresses). The
desktop app's origins and the relay's own loopback addresses on its port are always allowed. A
client with no `Origin` (the desktop app, a bot) is not refused by this check; it still has to sign
in.

### 2.10 Requests the server itself sends

When someone hands the server an address and it then sends a request there, the server could be
made to reach itself, its own network or a cloud's metadata service (server-side request forgery).
Until 2026-11-06 a Web Push endpoint was any address a signed-in person gave (BUG-255). Now
**`OutboundGuard`** (src/relay/outbound.rs) is the one place for such requests: Web Push
(push_routes.rs, push_send.rs) and link previews (handlers/utils.rs `fetch_link_preview`, not yet
called). An address is used only when it is https (or http where the caller allows it), at most
2,048 printable characters, with no user name or password, and its host is a NAME, not an IP
address however written, not `localhost`, and every address that name has is public (`is_public`:
not loopback, private, link-local, unique-local, carrier, multicast, documentation or reserved; a
name with one public and one private address is refused whole). The name is looked up by the guard's
own resolver as it connects, so the address checked is the address used; the client follows no
redirect by itself and uses no proxy, and `OutboundGuard::get` follows redirects itself, checking
each. Its test seams exist only in test builds.

## 3. Data and modding

No data file drives these checks; the numbers (windows, allowances, table sizes) are constants in
the files named above. A server's owner sets them through environment variables, read at start
(details in [SELF-HOSTING.md](../admin/SELF-HOSTING.md), "Configuration"):

| Setting | What it decides |
|---|---|
| `PUBLIC_HOSTS` | extra names the relay answers to (an onion address, an IP and port, a second domain) |
| `ALLOWED_ORIGINS` | the websites whose pages may call it, and (their `https://` ones) more names |
| `TURN_PUBLIC_HOST` / `TURN_SERVER_HOST` | the server's public name, used for both |
| `TRUSTED_PROXIES` | which connections may name a client in a header (default loopback; `none`) |
| `OWNER_PORT`, `HUMANITY_OWNER_ADMIN_KEY` | the owner's door and the one key it takes |
| `ONION_PORT` | the onion door, one address per Tor circuit |
| `ON_TAILNET=1` | the 100.64.0.0/10 range is this server's Tailscale network |
| `HUMANITY_DEV_LOOPBACK_NAMES=1` | dev and test only: loopback names count |
| `API_SECRET` | the bot routes' shared secret |

Anyone writing a client must sign exactly as the fixture `scripts/tests/fixtures/signed-request-v2.json`
shows; the Rust crate's tests and `scripts/tests/signed-request-web.test.js` both hold to it.

## 4. Interfaces

- **Called by:** every route that acts for a person (account export, bugs, the vault, the system
  profile, admin stats and actions, the data folder, the Backups panel, the Files page, recovery,
  channel and group reads, push, the market's reviews and orders, the live publisher's first
  frame); `verify_identify` from the socket's sign-in; `ip_limit::edge` and the origin layers wrap
  the whole router ([relay-architecture.md](relay-architecture.md), section 2.6).
- **Answers:** a `SignedRefusal` as each route's own shape; 429 with `Retry-After` from the edge;
  403 "Origin not allowed" on the socket.
- **Calls:** `humanity_protocol::pq_crypto::verify_dilithium` (on a blocking thread), the replay
  memory and `StartedAt` in `RelayState`.
- **The clients' halves:** src/net/identity.rs (`pq_sign_request`, `identify_response`,
  `next_request_timestamp`), web/chat/pq.js (`pqRequestPreimage`, `pqSignRequest`, `pqAudience`,
  `pqIdentifyResponse`), web/shared/pq-relay-auth.js (`getPqSignedAuth`).

## 5. Rules that must stay true

- **A request is signed under its own domain line, never in a chat line's shape**, and a chat line
  starting with a signing domain is refused. Held by src/relay/signed_request_tests.rs (every route
  family: a chat signature refused, the request signed for another server refused, the real request
  accepted, the same again refused) and src/net/identity.rs `requests_are_signed_apart_from_chat`.
- **Every signature names its server, and the relay checks it against the address it was reached
  by.** Held by src/relay/audience_tests.rs (two relays: a request and a sign-in for A refused by B;
  a server passing another's challenge through gets nothing; the loopback, LAN, tailnet and door
  cases; one sentence for every refusal; a bad signature and an unknown name answered alike).
- **One request, one use; nothing from before a restart.** replay_memory.rs tests
  (`a_key_in_another_case_gets_no_fresh_slot`, `a_flood_is_bounded_and_forgets_the_oldest_first`)
  and audience_tests.rs `a_request_from_before_a_restart_is_refused_whatever_the_server_clock_did`.
- **A header names a client only from a trusted proxy, and never makes a client local.** client_addr.rs
  tests; audience_tests.rs `a_forwarded_client_or_a_written_address_is_never_on_the_local_network`.
- **Every route has a class; a spoofed header buys nothing.** src/relay/ip_limit_tests.rs
  (`every_route_has_a_class_and_no_api_route_is_static`,
  `api_send_is_limited_per_address_and_a_spoofed_header_is_ignored`,
  `the_table_is_bounded_and_newcomers_share_one_bucket`).
- **The server sends to a handed address only through `OutboundGuard`**, never the shared
  `http_client`. src/relay/outbound_tests.rs; the rule is also in the
  [crate card](../crates/humanity-relay.md).
- **Change a signature's bytes and you update [cryptography.md](../reference/cryptography.md) in the
  same commit** (CLAUDE.md, Cryptography).
- **A signed request's fields ride in a JSON body, never the address** (BUG-518). Held by
  tests/signed_query_lint.rs (relay handlers; it follows the fields within one function only, so a
  handler passing a query to a helper that checks it needs a reviewer's eye),
  scripts/tests/signed-in-body-web.test.js (website pages) and the body forms' rows in
  src/relay/signed_request_tests.rs.

## 6. Limits and known gaps

- **The server a request is meant for can use it, once.** The audience stops a request travelling
  to another server; it does not stop the right server using what it received.
- **Over plain http the audience means only "whoever answers for that name".** Only https (or an
  onion address, whose name is its key) binds the name to the server. On a local network without
  TLS, anyone who can answer for the address (a guest's laptop, a spoofed router) is that address.
- **A flood of more than 200,000 valid requests inside 6 minutes** pushes the oldest entries out
  early, so a pushed-out request could be used once more by whoever holds a copy, which since the
  audience is only that server itself.
- **A clock residual:** a server whose clock was slow at the start and never set right can, when its
  clock reaches the time, take once a request captured before its restart. Closing it would let any
  stranger lock the server out; [cryptography.md](../reference/cryptography.md) records the trade.
- **An onion address can be tied to its clearnet name** by comparing the `server_did` in
  `identify_challenge` and `/health`, which answer the same through every name. A server that must
  not be tied to its onion runs the onion on a relay of its own.
- **The per-address allowances are compiled-in constants** (`Class::allowance`), not a data file or
  a setting, so changing them needs a rebuild, against the "moddable with a text editor" rule.
- **The outbound guard covers addresses members hand the server.** Addresses the server's own
  admins set (federation peers, alert channels, continuous-backup destinations, `WEBHOOK_URL`) go
  through ordinary clients (handlers/federation.rs, admin/alerts.rs, backup_stream/peer.rs and
  s3.rs), on the view that a server's admins are trusted with its own outgoing connections.

## 7. What is next

Written plans:

- **The "Where does this go?" link check** must go through `OutboundGuard`
  ([outbox-and-inbox.md](outbox-and-inbox.md); the rule is in outbound.rs).
- **Link previews** are switched on by chat-access rung 3, through the same guard
  ([chat-access.md](chat-access.md)).

Suggestions (this writer's, not decided): move the per-address allowances into a data file or a
Server Settings section beside the flood defense's own limits; decide whether admin-set addresses
should pass the outbound guard's shape check too.

## 8. Where to look

- `crates/humanity-protocol/src/signed_request.rs`: the bytes (`request_preimage`,
  `identify_preimage`, `audience_of`, `canonical_audience`, `body_hash`,
  `starts_with_signing_domain`), shared by the relay and the desktop.
- `src/relay/signed_request.rs`: `check`, `check_for`, `check_at`, `SignedRefusal`, `StartedAt`.
- `src/relay/audience.rs`: `OwnNames`, `admit`, `admit_signer`, `verify_identify`, `scope_host`,
  `door_key`, `REFUSED_AS_REACHED`.
- `src/relay/replay_memory.rs`: `ReplayMemory`, `CAPACITY`, `WINDOW`.
- `src/relay/client_addr.rs`: `client_ip`, `direct_peer`, `decide`, `rewrite`, `bucket`, `TrustedProxies`.
- `src/relay/ip_limit.rs`: `edge`, `Class`, `IpLimits`, `too_many`.
- `src/relay/origins.rs` and `allowed_origins` in `src/relay/mod.rs`: the origin allowlist.
- `src/relay/outbound.rs`: `OutboundGuard`, `url_shape`, `is_public`.
- Tests: `signed_request_tests.rs`, `audience_tests.rs`, `ip_limit_tests.rs`, `outbound_tests.rs`,
  `origins_tests.rs` (all in `src/relay/`), the tests inside `replay_memory.rs` and `client_addr.rs`,
  `src/gui/pages/host_node_owner_tests.rs` (the owner's door from the app), and
  `scripts/tests/signed-request-web.test.js`. Run the relay's with `just verify-relay`.

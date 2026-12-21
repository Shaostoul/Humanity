# Adding a relay route or socket message: a worked walkthrough

The **relay** is the server half of HumanityOS (`src/relay/`, built into the same exe, run as
`HumanityOS --headless` on a server). Apps reach it two ways: **REST routes** (an HTTP request such
as `GET /api/server-operator`, answered once) and **socket messages** (JSON frames over the one
WebSocket an app keeps open at `/ws`, each with a `"type"`). How a message travels end to end, the
layers around every route and the background work are in
[relay-architecture.md](../design/relay-architecture.md); how a request is trusted is in
[relay-request-checks.md](../design/relay-request-checks.md); the database schema and its rules are
in [storage.md](../ai/storage.md). This guide is the step-by-step for adding one route or message.

**Checked against the code 2026-12-11.**

## The model to open beside this guide

**Commit `a917b8b7d`** (2026-11-30), "Each server says who runs it". It adds a public read-only
route, a new column on an existing table (so it shows the ALTER rule), an owner-only write through
the admin action registry, a desktop caller, a website caller and tests seen red. Where it falls
short of a full example, this guide names the nearest real one: the system profile routes for a
person signing a request, and the key cards (commit `e15466f87`, 2026-10-24) for a socket message.

| What | Where |
|---|---|
| The route's line | `src/relay/mod.rs:1507`, inside `build_router` (:1398) |
| The handler | `src/relay/server_operator.rs` (`served(db)` and `get_server_operator`) |
| Its test, through the handler | `src/relay/server_operator_tests.rs` |
| The stored record | `src/relay/storage/server_operator.rs` (`get_server_operator`, `set_server_operator`, the old-database test) |
| The column | `src/relay/storage/mod.rs:1467` (CREATE TABLE) and the guarded ALTER list (about :1618-1641) |
| The owner-only write | `src/relay/admin/operator.rs` (`operator.set`); `data/admin/actions.json:427` |
| The desktop caller | `src/gui/pages/server_settings/operator.rs` (`fetch`, about :93) |
| The website caller | `web/shared/server-operator.js` (`ROUTE` :25, `fetch` :49), `web/pages/privacy-app.js` |
| A person's signed route | `src/relay/api.rs` `system_profile_put/get/delete` (about :1890-1932), routed as `/api/me/system` |
| A socket message | `src/relay/handlers/key_cards.rs`; its arm at `src/relay/relay.rs:3997` |

## Step 0. Check it does not already exist

`src/relay/mod.rs` `build_router` is the only complete list of routes (146 `.route(` calls on
2026-12-11): `grep -n '\.route(' src/relay/mod.rs`. Socket message types are the arms of the
`match raw.get("type")` in the receive task, `src/relay/relay.rs:3953` onwards. Grep
`docs/FEATURES.md` for the subject too.

## Step 1. A route, or a socket message?

- **A route** when the caller has no socket (a website page standing alone, a desktop worker
  thread), when anyone may read it signed in or not (the model), or when the body is large (an
  upload).
- **A socket message** when a signed-in app already holds the socket and the answer goes back to it
  or out to others in real time.
- **Both** is fine: the key cards answer `key_card_request` on the socket and
  `GET /api/key-card/{key}` for "pages and threads with no socket".

## Step 2. Decide what the server may keep

Before any table, read the privacy rules in [storage.md](../ai/storage.md):

- **The removed tables stay removed:** `direct_messages`, `listing_messages`, `groups`,
  `group_members`, `group_messages`, `follows`, `guilds`, `guild_members`, `guild_invites`. A lib
  test (`src/relay/storage/orgs_guard_tests.rs`, its `REMOVED` list) fails if a fresh database has
  any of them, and `tests/guilds_retired_lint.rs` holds the guild retirement.
- **No server-side social graph.** If a feature seems to need one (who follows whom, who is in a
  group), the house answer is the certificate pattern: a pass the person's own app holds, checked
  statelessly by whoever is shown it.
- **Keys, not names**, and anything keyed by a person is in that person's account export and erase
  (`src/relay/storage/account.rs`). `tests/account_sql_lint.rs` fails when export or erase names a
  table that does not exist, because a missing table there looked exactly like "nothing found".
- **Log lines name nobody** at a routine event (`tests/relay_log_privacy_lint.rs`).

## Step 3. Storage

The relay keeps one SQLite file, `data/relay.db`. `Storage::open` (`src/relay/storage/mod.rs`)
builds and upgrades its schema at every start, inside ONE transaction: a step that fails undoes
every step before it, so a step must not open a transaction of its own (`BEGIN`), nor run what
SQLite refuses inside one (`VACUUM`, `PRAGMA journal_mode`).

**A new column on an existing table** goes in two places, as the model's `operator` column does:

1. in the table's `CREATE TABLE IF NOT EXISTS` (for a fresh database):
   `operator TEXT NOT NULL DEFAULT '',`
2. in the guarded ALTER list further down (for a database that already exists, which is what every
   live server has):
   `("operator", "ALTER TABLE server_settings ADD COLUMN operator TEXT NOT NULL DEFAULT '';"),`
   The loop probes `SELECT <column> FROM <table> LIMIT 0` and runs the ALTER only when the probe
   fails.

**The ALTER rule (BUG-046):** nothing in `Storage::open` may name an ALTER-added column before its
ALTER has run: no index, trigger, view, `INSERT`, `UPDATE` or `DELETE` over it in the main schema
batch. On a fresh database the CREATE makes the column, so every test passes; on the live database
the table already exists without it, the batch aborts and the relay dies at startup. It happened
twice with every test green. `tests/schema_alter_order_lint.rs` (in `just lints` and CI) fails on
it. An index over the new column goes after the ALTER block.

**A new table** goes in a batch of its own with every index over its own CREATE TABLE columns, so a
live database from before it simply gains it (the comment above `fleet_ledger` in `storage/mod.rs`
says so).

**The methods** live in a file for the subject, `src/relay/storage/<subject>.rs`, as another
`impl super::Storage { .. }` block (Rust allows several), using `self.with_conn(|conn| ..)`. Declare
it with `pub mod <subject>;` in `storage/mod.rs`. The model's two methods are
`get_server_operator` and `set_server_operator` (one `SELECT`, one `UPDATE`).

**Test the live shape, not only a fresh one.** The model's
`a_database_from_before_the_column_opens_and_gains_it` opens a database, drops the new column with
`ALTER TABLE server_settings DROP COLUMN operator`, opens it again and reads the record. Its doc
comment records the red run: "Seen red 2026-11-30 with the column left out of the ALTER list". The
older pattern for a reshaped table is `opens_a_pre_v0675_database_and_migrates_it` in
`src/relay/storage/uploads.rs`.

Update the schema block in [storage.md](../ai/storage.md) in the same change, marking an
ALTER-added column `(alter)`.

**Trap: never open a running relay's `relay.db` with the `sqlite3` tool**, not even for a count. On
2026-11-22 a read-only query deleted the live write-ahead log and every write failed for 25 minutes
(storage.md says what to do instead).

## Step 4. The handler

Handlers live by subject (relay-architecture.md section 2.6 lists the files): socket handlers and
several routes in `src/relay/handlers/`, the bot API and account routes in `src/relay/api.rs`, the
market in `api_market.rs`, signed objects in `api_v2_*.rs`, and a subject of its own in a file of
its own (the model's `src/relay/server_operator.rs`).

The model's handler is two functions:

```rust
/// What the route answers, read from `db`.
pub fn served(db: &Storage) -> Value { /* read the record, add what the page needs, json!({..}) */ }

/// `GET /api/server-operator`.
pub async fn get_server_operator(State(state): State<Arc<RelayState>>) -> Json<Value> {
    Json(served(&state.db))
}
```

Keeping the work in a plain function of the database lets a test check the answer without HTTP.
Answer refusals in words a person can act on (`(StatusCode, String)` or a JSON `{"error": ..}`),
and cap any size a client controls (the system profile refuses a body over 64 KB).

## Step 5. Register the route, then place it in the three tables that read the router

1. **The route line**, in `build_router` beside its subject, with a comment saying what it is for
   and the date:
   `.route("/api/server-operator", get(server_operator::get_server_operator))`.
   A new file is declared in `src/relay/mod.rs` (`pub mod server_operator;` and, for its test file,
   `#[cfg(test)] mod server_operator_tests;`). A route that takes a big body adds its own
   `.layer(axum::extract::DefaultBodyLimit::max(..))`, as the upload routes do.
2. **Its rate class**, `src/relay/ip_limit.rs` `Class::of`: a `GET` under `/api/` is `Read` and
   anything else under `/api/` is `Write` without any edit. A route whose every request costs real
   work for anyone who calls it (a signature check, a search) belongs in the `costly` list there.
   A member's signed READ (a POST only because the key and signature are too long for an address)
   belongs in `chat_read` there, so reads and writes do not spend each other's allowance.
   The test `every_route_has_a_class_and_no_api_route_is_static` (`ip_limit_tests.rs`) reads every
   `.route(` in `build_router`.
3. **Its feature switch**, `src/relay/features.rs` `ROUTE_FEATURES`: a row when a feature an owner
   can switch off owns the route (a switched-off feature answers 403). A route with no row is always
   served, which is right for the floor every server provides (`/api/server-info`,
   `/api/key-card/*`; the model's route has no row either).
4. **An admin route** (`/api/admin/..`) also needs its entry in `data/admin/actions.json`
   (`tests/admin_action_coverage.rs`). Better, as the model does: make an admin change an action in
   that registry (`operator.set`, run by `src/relay/admin/operator.rs`), so both apps and an AI find
   it under "Every admin action" with no new route at all (CLAUDE.md, GUI-first).

## Step 6. A route that acts for a person: the signed request

The model's route is public, so it checks nothing. A route that reads or changes one person's data
proves the caller holds that person's key with a signed request. The body (or query) carries `key`,
`timestamp` and `sig`, and the handler's first line is the one shared check:

```rust
crate::relay::signed_request::check(&state, &body.key, body.timestamp, &body.sig,
    &method_purpose("system_profile", "PUT", Some(body.profile.as_bytes())), "system_profile").await?;
```

- The **purpose** names exactly what the request acts on, so a signature for one thing is no use for
  another: `api::method_purpose(name, method, body)` folds in the method and a hash of any body.
- The **tag** is a fixed `&'static str`, the route's own name, never request text.
- **Never build the signed bytes yourself.** The check holds the audience (this server's own name),
  the freshness window, the signature and the used-once memory. The algorithms are in
  [cryptography.md](../reference/cryptography.md); the shape is in
  [code-patterns.md](../ai/code-patterns.md), "Signed requests".
- `?` turns a refusal into `(StatusCode, String)`; a route with another answer shape maps
  `SignedRefusal` itself.
- **Add the route's line** to the `Route { family, method, path, purpose, .. }` table in
  `src/relay/signed_request_tests.rs`: a chat signature refused, the same request signed for another
  server refused, the real request accepted, the same request again refused.

## Step 7. A socket message instead

**Client to server.** Add an arm to the receive task's match in `src/relay/relay.rs`, beside its
subject:

```rust
Some("key_card_request") => { crate::relay::handlers::key_cards::handle_request(&state_clone, &my_key_for_recv, &raw); continue; }
```

`my_key_for_recv` is the key the socket's sign-in proved; the handler acts as that person. A message
type that belongs to a switchable feature gets its line in `features.rs` `ws_message_feature`
(about :297), the single door every inbound type passes.

**Server to client.** Add a variant to `pub enum RelayMessage` (`relay.rs:670`) with
`#[serde(rename = "<type>")]`, and send it with `state.broadcast_tx.send(..)`, as
`RelayMessage::KeyCards { to, cards, missing }` (`relay.rs:1504`) is sent by `handle_request`.

**Trap: an answer for one person must be routed.** Every socket's send task receives every message
on `broadcast_tx`. A variant meant for one person must be added to the filter in the send task
(`relay.rs:3649`, the `ReportReceived | Reports | HeldItems | .. | KeyCards` list, which skips the
socket unless `to` is its own key), or it reaches every connected socket. The comment on the
`dm_put` answer just above it says what that costs: "unrouted, every socket would be told each time
anyone's private message was stored or refused."

## Step 8. The callers: desktop and website

- **Desktop, a route:** never on the frame thread. The model's `fetch` spawns a thread, calls
  `crate::net::http::get(&format!("{base}/api/server-operator")).within(Duration::from_secs(15)).call()`,
  and sends the result back over a channel the page polls. Only `crate::net::http` may start a
  request (`tests/http_client_lint.rs`: it sets the TLS provider and the certificate roots). A
  signed request takes `crate::net::identity::next_request_timestamp()` and
  `pq_sign_request(seed, &server_url, &purpose, ts)`.
- **Answer an older server in words.** The desktop app can be newer than the server it talks to: the
  model turns a 404 into `t("server_operator.old_server")`, not a bare error.
- **Desktop, a socket message:** the app reads socket frames in two places, the server you are on
  (`src/engine/frame_ws_poll.rs`, `Some("key_cards")` at :737) and every other server it keeps open
  (`src/engine/bg_connections.rs`, :848). A new type handled in one and not the other works on one
  server only.
- **Website, a route:** `fetch('/api/<route>', ..)` from the page (`web/shared/server-operator.js`).
  A signed request uses `getPqSignedAuth(purpose)` from `web/shared/pq-relay-auth.js`, which returns
  `{ key, timestamp, sig }`. A socket message is a `case '<type>':` in `web/chat/app.js` (key cards
  at :1578).
- Every word either app shows comes from `data/i18n/en.json` by key (`node scripts/i18n-add.js`).
  Native comes first and the website mirrors it (CLAUDE.md, "Dual-UI parity"); when one side
  deliberately has no caller, say why in the design doc.

## Step 9. Test and verify

- **Through the handler:** `let st = Arc::new(RelayState::new(Storage::open_temp("my_route")));`
  then call the handler function with `State(st.clone())`, as
  `only_the_owner_changes_it_and_the_route_serves_exactly_what_is_stored` does: a fresh server's
  answer, refusals for the wrong caller, the right caller's change, and the answer field for field.
- **See every test fail first,** and write the failure into its doc comment ("Seen red 2026-11-30
  twice: with `needed_rank("owner")` answering 3 ..."). A check that has never been red has not been
  shown to work.

```bash
just test-lib server_operator       # relay tests run in the desktop lib run too: `native` includes `relay`
just verify-relay                   # the whole server battery in the server's own feature set (~200 s)
just verify-relay-compiles          # the server build and its tests compile, warnings counted (budget 0)
just lints                          # schema_alter_order, account_sql, relay_log_privacy, admin_action_coverage
```

`cargo check --features relay --no-default-features` is a quicker, partial form of the second-to-last
line (it skips the crates' tests, so run the full one before pushing);
CI deploys exactly that feature set, so code under `src/relay/` must never reach native-only code
(egui, the renderer, the engine). A relay run by hand binds loopback:
`BIND_ADDRESS=127.0.0.1 HumanityOS --headless`, never 0.0.0.0 (a firewall prompt each time).

## Step 10. The docs to update in the same change

- `docs/FEATURES.md` (with the route and file paths) and the feature's design doc.
- [storage.md](../ai/storage.md) for a new table or column.
- [relay-architecture.md](../design/relay-architecture.md) only when the flow itself changes; its
  route list deliberately defers to `build_router`.
- `docs/admin/` when a server's owner or admin must know (the model added
  `docs/admin/breach-plan.md` and a section of `SELF-HOSTING.md`).

## Traps, in one place

- **An index over an ALTER-added column in the main batch** kills the live relay at startup while
  every test passes (BUG-046).
- **A `BEGIN` inside `Storage::open`** fails: it already runs inside one transaction.
- **A one-person answer left out of the send task's filter** goes to every socket.
- **A socket type handled in `frame_ws_poll.rs` only** is ignored for the servers in the background.
- **A table keyed by a person, missing from export and erase,** breaks the promise that a person can
  download and delete what the server holds about them.
- **A signed route with a request-text tag, or a hand-built preimage,** defeats the used-once memory
  and the audience check. Use `signed_request::check` with a fixed tag.
- **A new social edge on the server** re-creates what the privacy hardening removed; use the
  certificate pattern.

# humanity-relay

**Checked against the code 2026-12-11:** the removed tables now include the guild tables (retired
2026-11-15); moving a server carries `data/held/` too; the federation web mirror (Phase 1) and
the `/api/send` per-address limit (`src/relay/ip_limit.rs`, 2026-10-22) are built, so both left
Open work. How the relay works end to end: [relay-architecture.md](../design/relay-architecture.md);
how it trusts a request: [relay-request-checks.md](../design/relay-request-checks.md).

## What it is for

The server: the relay the VPS runs as `HumanityOS --headless`. It holds the WebSocket and HTTP
handlers (`relay/handlers`, `relay/api.rs` and its siblings), the SQLite storage
(`relay/storage`), federation between servers, the admin action registry (`relay/admin`),
continuous backup (`relay/backup_stream`), the file store, and the How-to data model (`how_to`). The
deploy builds this crate and what it uses on GitHub with no GPU or GUI code in it
(`--features relay --no-default-features`), so it is also the crate whose size decides how long a
deploy takes.

## At a glance (generated)

<!-- generated: crate-cards.js; `just code-map` and `just brief` rewrite this block from scripts/crate-layers.json and the code, so never edit it by hand -->
- **Owns** (from `scripts/crate-layers.json`; paths under `src/`), by the gate each compiles under:
  - `feature = "relay"`: `relay/`, `how_to/`
- **Size:** 168,686 lines in 403 files, 42,736 of them in 134 test files.
- **Line budgets** (`tests/file_size_ratchet.rs`, in `just lints`; lines now of the budget, closest first): `relay/handlers/profile.rs` 636 of 650, `relay/files.rs` 1,610 of 1,650, `relay/relay.rs` 5,581 of 5,802, `relay/api.rs` 3,229 of 3,383, `relay/handlers/msg_handlers.rs` 4,175 of 4,660, `relay/api_market.rs` 479 of 800.
- **Gates inside its files** (`#[cfg]` attributes in non-test code, by the feature they name): `native` 6, `relay` 5, `mesh` 1.
- **May use** (the plan): core, protocol, ship, systems; through those, also terrain. **Uses today** (references in non-test code): protocol 239, core 109, ship 98, systems 56.
- **May be used by** (the plan): gui, engine, base, app, big-part. **Used today by:** gui 128, engine 4.
- **Wrong-way references:** 0 in code; 0 in test code. `node scripts/check-crate-layers.js` fails on any that appears.
- **Its lib tests:** 1,699 tests, and this runs exactly them, checked against every test's name (a libtest filter matches anywhere in a test's name, so each `--skip` drops another crate's module whose name holds a filter):
- **Size:** 167,761 lines in 398 files, 42,341 of them in 132 test files.
- **Line budgets** (`tests/file_size_ratchet.rs`, in `just lints`; lines now of the budget, closest first): `relay/handlers/profile.rs` 636 of 650, `relay/files.rs` 1,610 of 1,650, `relay/relay.rs` 5,579 of 5,802, `relay/api.rs` 3,223 of 3,383, `relay/handlers/msg_handlers.rs` 4,172 of 4,660, `relay/api_market.rs` 479 of 800.
- **Size:** 167,919 lines in 399 files, 42,365 of them in 132 test files.
- **Line budgets** (`tests/file_size_ratchet.rs`, in `just lints`; lines now of the budget, closest first): `relay/handlers/profile.rs` 636 of 650, `relay/files.rs` 1,610 of 1,650, `relay/relay.rs` 5,576 of 5,802, `relay/api.rs` 3,223 of 3,383, `relay/handlers/msg_handlers.rs` 4,172 of 4,660, `relay/api_market.rs` 479 of 800.
- **Size:** 168,134 lines in 400 files, 42,365 of them in 132 test files.
- **Line budgets** (`tests/file_size_ratchet.rs`, in `just lints`; lines now of the budget, closest first): `relay/handlers/profile.rs` 636 of 650, `relay/files.rs` 1,610 of 1,650, `relay/relay.rs` 5,599 of 5,802, `relay/api.rs` 3,223 of 3,383, `relay/handlers/msg_handlers.rs` 4,172 of 4,660, `relay/api_market.rs` 479 of 800.
- **Gates inside its files** (`#[cfg]` attributes in non-test code, by the feature they name): `native` 6, `relay` 5, `mesh` 1.
- **May use** (the plan): core, protocol, ship, systems; through those, also terrain. **Uses today** (references in non-test code): protocol 236, core 107, ship 97, systems 56.
- **May be used by** (the plan): gui, engine, base, app, big-part. **Used today by:** gui 128, engine 4.
- **Wrong-way references:** 0 in code; 0 in test code. `node scripts/check-crate-layers.js` fails on any that appears.
- **Its lib tests:** 1,685 tests, and this runs exactly them, checked against every test's name (a libtest filter matches anywhere in a test's name, so each `--skip` drops another crate's module whose name holds a filter):
- **Its lib tests:** 1,689 tests, and this runs exactly them, checked against every test's name (a libtest filter matches anywhere in a test's name, so each `--skip` drops another crate's module whose name holds a filter):
- **Its lib tests:** 1,692 tests, and this runs exactly them, checked against every test's name (a libtest filter matches anywhere in a test's name, so each `--skip` drops another crate's module whose name holds a filter):

```
just test-lib --crate humanity-engine relay:: how_to:: --skip engine::call_relay:: --skip gui::crossing_tests::how_to:: --skip gui::pages::how_to:: --skip net::call_relay::
```

**Interface: the items other crates reference, most first** (non-test code; a `use a::{x, y}` group counts once, as `a`; an item is a path up to its first capitalised name):

| Item | References | From |
|---|---:|---|
| `relay::storage::RoleDef` | 8 | gui 8 |
| `how_to::model::Hazard` | 7 | gui 7 |
| `relay::storage::GameplayRules` | 6 | gui 5, engine 1 |
| `relay::storage::ServerSettings` | 5 | gui 5 |
| `how_to::model::Audience` | 4 | gui 4 |
| `how_to::library` | 3 | gui 3 |
| `how_to::runs::Run` | 3 | gui 3 |
| `relay::admin::Registry` | 3 | gui 3 |
| `how_to::library::Library` | 2 | gui 2 |
| `how_to::library::Loaded` | 2 | gui 2 |
| `how_to::model` | 2 | gui 2 |
| `how_to::view` | 2 | gui 2 |
| `how_to::view::View` | 2 | gui 2 |
| `relay::admin::find` | 2 | gui 2 |
| `relay::handlers::live_conns::is_placeholder_name` | 2 | gui 2 |

And 70 more items, 79 references (`node scripts/crate-cards.js --interface humanity-relay` lists them all).
<!-- end generated -->

## Rules

- **The removed tables stay removed:** `direct_messages`, `listing_messages`,
  `groups`/`group_members`/`group_messages`, `follows`, and `guilds`/`guild_members`/`guild_invites`
  (guilds retired into organisations, which keep nothing on the relay, 2026-11-15). A feature that seems to need a
  server-side social edge uses the certificate pattern (client-held, statelessly verified). Source:
  [CLAUDE.md](../../CLAUDE.md), "The removed tables stay removed", and
  [storage.md](../ai/storage.md), "Removed tables".
- **Never reference an ALTER-added column from the main schema batch** in
  `src/relay/storage/mod.rs`: on the live database the relay dies at startup while every fresh-DB
  test passes (BUG-046). Source: [storage.md](../ai/storage.md), "ALTER-added columns", held by
  [schema_alter_order_lint.rs](../../tests/schema_alter_order_lint.rs).
- **Account export and erase name only tables that exist.** Source:
  [account_sql_lint.rs](../../tests/account_sql_lint.rs).
- **Every admin action is in the registry** (`data/admin/actions.json`, which both apps and an AI
  read), or named as a member command with its reason; nothing an admin does needs a shell. Source:
  [admin_action_coverage.rs](../../tests/admin_action_coverage.rs),
  [in-app-ops.md](../design/in-app-ops.md) and [CLAUDE.md](../../CLAUDE.md), "GUI-first
  configurability".
- **The server learns only what it must.** The DM mailbox has no sender column and keeps the day
  of arrival only; a privacy finding is work now. Source:
  [cryptography.md](../reference/cryptography.md) ("DM metadata") and [CLAUDE.md](../../CLAUDE.md),
  "Nobody is using the platform yet".
- **A dev relay binds loopback:** `BIND_ADDRESS=127.0.0.1` for a relay run by hand, 127.0.0.1 in
  tests; never change firewall settings to quiet a prompt. Source: [CLAUDE.md](../../CLAUDE.md), "No
  Windows Firewall prompts from dev work".
- **The server build is the one CI deploys:** `just verify-relay-compiles` before every push of
  Rust, and `just verify-relay` after changing anything here. A push to main deploys
  ([release.md](../ai/release.md)). Source: [CLAUDE.md](../../CLAUDE.md), Known gotchas and Quick
  orientation.
- **Moving a server carries its keys and its held copies:** `data/backup.key`,
  `data/erased-accounts.key` and `data/held/` (hide and keep's sealed copies, which are not in
  `relay.db`'s backups) go with `relay.db`. Source: [CLAUDE.md](../../CLAUDE.md), Cryptography, and
  [storage.md](../ai/storage.md), "Moving a server".
- **The server never sends a request to an address someone else handed it through the shared
  `http_client`.** Web Push endpoints, link previews and anything new (the planned link check) go
  through `outbound::OutboundGuard`: public names only, checked by the guarded client's own
  resolver as it connects, redirects followed by `OutboundGuard::get` with each hop checked, no
  proxy (an IP-literal host skips any resolver, so it is refused before reqwest sees it). Its test
  seam is `#[cfg(test)]` only. Source: [outbound.rs](../../src/relay/outbound.rs), BUG-255 in
  [BUGS.md](../BUGS.md).

## How to test it

- **Its lib tests:** the `just test-lib` line in At a glance, and in the server's own feature set
  `just verify-relay` (about 200 s, every lib test the relay build compiles).
- **Two relays federating, in one process on real loopback sockets:**
  `cargo test --features relay --no-default-features --test federation_two_relays`
  ([federation_two_relays.rs](../../tests/federation_two_relays.rs); no recipe runs it, but GitHub's
  Verify does on every push: run it here after a change to federation).
- **Against a real throwaway relay** (a copy of the release exe on a free loopback port with its
  own database): `just verify-second-player` (about 20 s), and the game-booting family
  `just verify-copresence`, `just verify-shared-build`, `just verify-starts`,
  `just verify-household`.
- **`just lints`:** the ALTER-order, account-SQL and admin-coverage lints above.
- **Node tests in `just rig-tests`:** [throwaway-relay.test.js](../../scripts/tests/throwaway-relay.test.js)
  (loopback only), [second-player.test.js](../../scripts/tests/second-player.test.js),
  [relay-follow.test.js](../../scripts/tests/relay-follow.test.js),
  [backup-rotate.test.js](../../scripts/tests/backup-rotate.test.js),
  [backups-admin-web.test.js](../../scripts/tests/backups-admin-web.test.js),
  [admin-erase-web.test.js](../../scripts/tests/admin-erase-web.test.js).
- The cross-language known-answer tests (`just vote-kat`, `just mod-kat`, ...) pair the website's
  encoders with the relay's: see [humanity-protocol](humanity-protocol.md).

## Open work

- **The in-app ops console's remaining slices:** the relay-to-system bridge (fail2ban, relay
  restart, secrets; designed, not built: it installs a sudoers rule and a root helper on the live
  servers), the socket admin messages in the coverage lint, the Backups panel's actions through the
  registry. Source: [PRIORITIES.md](../PRIORITIES.md), TIER 2 item 3, and TIER 0 NOW item 8.
- **Federation activation, Phase 4: vetted third-party peers.** Phases 1 to 3 are built: the web
  mirror of Phase 1 is the Server settings page's Federation panel (`web/pages/server-settings.html`, running the
  registry's `federation.*` actions through `web/pages/server-settings-console.js`), Phase 2's per-peer
  allowance for every kind of frame is `src/relay/handlers/federation_flow.rs` (2026-10-22), and
  Phase 3's two-relay test is automated (`handlers/federation_phase3_tests.rs`); the operator's
  two servers have federated since October 2026. Source:
  [federation-activation.md](../design/federation-activation.md) (PRIORITIES TIER 2 item 4 still
  lists Phases 1 to 3 as open).
- **`relay-follow.test.js` is flaky under load.** Source: TIER 0 NOW item 8.
- **Rung 3 cuts relay** with net and the renderer, and measures the server build on GitHub; its
  test code's wrong-way references (At a glance) move first. Source:
  [crate-split.md](../design/crate-split.md), "Order of work".

## Requests from other crates

This crate's mailbox. A session working in another crate that needs something here (an item made
`pub`, a function moved down, a behaviour changed) adds one line; the session that does the work
deletes it in the same commit, so the commit keeps the record. One line per request, in this form
(`node scripts/crate-cards.js --check` holds it):

`- 2026-11-02, from humanity-gui (the Garden page session): what is needed. Why: the reason.`

None yet.

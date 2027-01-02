# Storage: the relay's database and the desktop's data folder

**Who reads this:** anyone touching `src/relay/storage/`, a table, a schema migration, save files,
config, or anything under the desktop's data folder. Read `docs/design/storage-architecture.md`
first for the design.

Moved from `CLAUDE.md` on 2026-10-23 with the wording unchanged. The code is the canonical schema
(`src/relay/storage/mod.rs`); the block below is a map, verified on the date it carries.

**Checked against the code 2026-12-11:** `profiles` listed `streaming_url` and `streaming_live`,
which exist nowhere in the code; its real columns are now listed, and the `user_uploads`,
`project_tasks`, `notification_prefs` and `server_members` rows gained the columns they were
missing. What moves with a server now includes `data/held/`. `dms/` holds one file per identity and
server, not one per conversation. How the whole relay works:
[relay-architecture.md](../design/relay-architecture.md).

## Storage schema (key tables)

```sql
-- VERIFIED AGAINST src/relay/storage/mod.rs 2026-09-20; the profiles, user_uploads,
-- project_tasks, notification_prefs and server_members rows re-checked 2026-12-11.
-- Columns added by the ALTER migration block are marked (alter); see the BUG-046
-- gotcha before you write an index over one.
messages       (id, msg_type, from_key, from_name, content, timestamp, signature, raw_json,
                channel_id (alter), reply_to_from (alter), reply_to_timestamp (alter), origin_server (alter))
channels       (id, name, description, created_by, created_at,
                local_only (alter), position (alter), heading (alter), federated (alter),
                voice_enabled (alter), anyone_since (alter), read_level (alter), post_level (alter),
                max_chars (alter), pinned_text (alter), keep_minutes (alter: NULL as the server, 0 forever);
                category_id and its table channel_categories became heading, 2026-12-24;
                read_only was moved into post_level and dropped, 2026-11-02, in one transaction:
                docs/design/chat-access.md)
profiles       (name, bio, socials, avatar_url (alter), banner_url (alter), pronouns (alter), location (alter),
                website (alter), privacy (alter), accepts_files (alter), socials_for_friends (alter))
               -- privacy: a JSON map of per-field choices; accepts_files: "nobody", "friends" (default) or "anyone";
               -- socials_for_friends: links shown only to a holder of the person's friendship pass, never in a copy
               -- for other servers (docs/design/stream-live-status.md)
project_tasks  (id, title, description, status, priority, assignee, created_by, created_at, updated_at, position,
                labels, project (alter))   -- NOT `tasks`
task_comments  (id, task_id, author_key, author_name, content, created_at)
vault_blobs    (public_key, blob, updated_at)
key_rotations  (old_key, new_key, sig_by_old, sig_by_new, rotated_at)   -- INERT: the route and handler were deleted in Inc5b; the table was left in place rather than churn positional SQL
user_uploads   (id, public_key, filename, uploaded_at, shared (alter), original_name (alter), size_bytes (alter),
                poster_bytes (alter), room (alter))   -- NOT `uploads`; corrected 2026-11-06. poster_bytes: a video's poster picture,
                kept beside it as <filename>.poster.jpg (docs/design/media-player.md, "Rung 2: the poster picture");
                room: the room a chat file was posted in (BUG-282)
signed_profiles (public_key, name, bio, avatar_url, banner_url, socials, pronouns, location, website, timestamp, signature)
               -- the copy other servers keep (BUG-191, verified 2026-10-12): only what anyone may see, signed by the
               -- person's own app; one row per key, the latest wins; an empty name is a withdrawal; unsigned rows dropped at start
projects       (id, name, description, owner_key, visibility, color, icon, created_at)
listing_images (id, listing_id, url, position, created_at)
listing_reviews (id, listing_id, reviewer_key, rating, comment, created_at)
notification_prefs (public_key, dm_enabled, mentions_enabled, tasks_enabled, dnd_start, dnd_end, quiet_friends, quiet_mentions)
server_members (public_key, name, role, joined_at, last_seen, hide_presence, did_fp (alter))
dm_mailbox     (id, to_key, content, received_day)  -- sealed-sender DMs; NO sender column by design; WITHOUT ROWID, PRIMARY KEY (to_key, id),
               -- id per mailbox = (received_day << 20) + its place in that mailbox's day, so rows are kept by mailbox, not by arrival
               -- (BUG-259, 2026-11-06, storage/dms.rs); a cleared mailbox keeps one empty marker row (content '') holding its last number
fed_removed    (origin, author, stamp, channel (alter))  -- a linked server's post whose copy was removed here (BUG-580, 2026-12-20,
               -- storage/federation_log.rs): written by the trigger fed_copy_removed on every delete of a federated_chat row,
               -- so filling in a shared room's history (handlers/federation_history.rs) never copies it again; the origin's
               -- delete or erase takes the trace away, and the expiry sweep takes those older than their room keeps (channel, 2026-12-24, storage/keep_time.rs); WITHOUT ROWID
key_cards      (public_key, kyber_public, signed_at, signature)  -- each person's key card (2026-10-22, storage/key_cards.rs): their own signed Kyber key, one row, WITHOUT ROWID; exported and erased; replaced registered_names.kyber_public (cleared at start)
server_books   (author_key, published_at, object)  -- a server's books (2026-12-22, storage/server_books.rs, docs/design/money-page.md): the newest signed version its owner published, whole; WITHOUT ROWID; never in signed_objects; served by GET /api/server-books only while its writer is the owner; exported with the owner's data. Took the place of server_settings.funding_figures, a column older databases keep unread
server_settings.giving  -- what the Donate page says giving goes to, where the owner changed it (2027-01-01, storage/giving.rs, docs/design/funding.md): one column of JSON, {steps, wishes}, each only if changed; NULL = the shipped lists; served by GET /api/giving
erased_accounts (fingerprint, erased_day, ttl_days)  -- BUG-135: keyed BLAKE3 of the key (secret in data/erased-accounts.key), the day and the window promised; WITHOUT ROWID; culled by storage/expiry.rs
block_lists    (public_key, data, version)  -- each person's block list for all their devices (2026-12-24, storage/block_lists.rs + handlers/block_lists.rs, blocking-and-safe-mode.md 10d): sealed under a key from the recovery phrase, base64; kept only over the version its sender read; exported and erased
reach_settings (public_key, kind, audience)  -- "who can reach me" (step B, storage/reach.rs + handlers/reach.rs): one audience per kind (message, voice_message, call, give, name); no row = the safe default; WITHOUT ROWID; exported and erased
friend_cert_revocations (issuer_fingerprint, serial, revoked_day)  -- withdrawn friendship passes (v2, 2026-10-09); keyed BLAKE3 of the issuer's key (the erased-accounts secret, domain hum/withdrawn-pass/v1); WITHOUT ROWID; kept for good, account erase included; at most 4,096 per issuer; a withdrawal is its key's, whatever names the key holds (2026-11-29, the fifth review: only devices holding a pass's key ever know it, so no name scope; the third and fourth reviews' name-scoped rows and written_by column were removed before they shipped)
name_release_holds (name, public_key, until_ms)  -- the keys an admin's /name-release took a name from, which cannot register it again before until_ms (a day; storage/channels.rs release_name, 2026-11-29); WITHOUT ROWID; expired rows go at the next registration; exported and erased
reports_v2     (id, reporter_key, target_key, context, reason, note, evidence, evidence_signed, evidence_hash,
                report_ts, report_sig, created_at, state, decision, decision_note, decided_by, decided_at)
               -- reports the admins can check (step D, 2026-10-09, storage/reports.rs + handlers/reports.rs): keys, never names;
               -- evidence items carry `checked`; open ones kept, decided ones culled 90 days after decided_at (storage/expiry.rs);
               -- in the reporter's export; their erase blanks the reporter (and the DM evidence's `to` and signatures), the report stays.
               -- a report with a held item (below) is kept while the item is.
               -- REPLACED the old name-and-reason `reports` table, which is dropped at start.
asks_in        (public_key, found, at)  -- who asks to be let into a shared world for verified people only, and where they say they found the server (2026-12-31,
               -- storage/asks_in.rs, relay/world_asks.rs). Seen by admins. Gone once let in, taken off the list, banned or erased, and after `asks_kept_days`; in the export.
game_home_guests (world_id, plot_id, owner_did, who)   -- whose home is open to 'friends' or 'everybody'; no row: nobody. Counts only while owner_did holds plot_id (home_guests.rs, 2026-12-25)
game_houses (world_id, owner_did, plot_id, boxes)        -- where that person's own house stands on their plot, as their app said it (JSON boxes, metres): the line strangers are held at. Goes with the plot by a trigger (home_guests.rs, 2026-12-31)
game_home_copies (world_id, owner_did, copy)           -- the copy of a home that visitors are shown (home_copies.rs, 2026-12-25): open to 'everybody', zlib of a HomeCopy the
               -- server read and wrote anew, without its name; otherwise sealed to those who may come in (home_seal.rs), which it cannot read. Exported as its size, erased. Deleted when `who` changes and at the app's word; trigger game_home_copies_go deletes it with the game_plots row
game_plots     (world_id, plot_id, owner_did, assigned_at, last_here_day (alter))
               -- who holds which home of the ship (storage/plots.rs). last_here_day: the day the holder was last here, in days
               -- since 1970, for homes_away.rs (2026-12-24); 0 = not known, never "long ago"; read by nothing else, sent to nobody
world_pieces   (piece_id, world_id, frame, blueprint_id, pos_x.., rot_x.., scale_x.., owner_did, placed_at, state_json, packed_for (alter))
               -- what is built on the ship (storage/world_pieces.rs). packed_for: whose home it stood on when that home went to
               -- somebody else; such a row stands nowhere: a query for what STANDS says packed_for IS NULL
homes_let_go   (world_id, owner_did, kind, days)  -- whose home went while they were away (or whose plot left the ship: kind "", days 0), until they have one again; WITHOUT ROWID; exported and erased
held_items     (id, package, report_id, author_key, stamp, channel, file_count, parts, sealed_bytes, sealed_to, card_at,
                name_hashes, held_by, held_at, delete_after, legal_hold_until, exported_count)
               -- hide and keep (2026-11-20, storage/held.rs): one row per hidden post, its sealed package in data/held/<package>/;
               -- nothing readable about the content (names only as keyed hashes); deleted a year on unless a legal hold runs;
               -- NOT in any export and NOT touched by an erase (kept for its year, 18 U.S.C. 2258A(h)).
held_actions   (id, object_id, action, target, signer_key, reason, until_ms, signed_at, received_at, object)
               -- hide and keep's signed actions (storage/moderation_held.rs), the signed object as it arrived; never deleted;
               -- admins only (the public sees counts); never in signed_objects.
               -- data/held/ is NOT in relay.db's backups: moving a server carries data/held/ with relay.db, or the
               -- held copies are lost (a package with no row is reported by the expiry pass, never deleted).
```

## Removed tables (privacy hardening, do NOT re-add)

**Removed (privacy hardening, do NOT re-add):** `direct_messages` (the DM
social graph, 2026-08-23), `listing_messages` (plaintext buyer-seller threads,
broadcast to everyone, 2026-08-23), `groups`/`group_members`/`group_messages`
(plaintext legacy groups, 2026-08-23), `follows` (the last server-side
social graph, 2026-08-24), and `guilds`/`guild_members`/`guild_invites` (a
member list in the clear, dropped at start when guilds retired into
organisations, 2026-11-15; organisations live on members' devices,
docs/design/organisations.md), and `trades`/`trade_orders`/`trade_history` (who traded with
whom in the game, dropped at start since 2026-12-24, when money left the game: docs/design/ship-stores.md), and
`streams`/`stream_chat` (the old screen sharing's record of who streamed and when, and what was said beside it,
dropped at start since 2026-12-25 on the operator's word; a live stream, `src/relay/live.rs`, keeps nothing). Marketplace contact rides sealed-sender DMs; groups
are the E2EE P2P signed-object system; following/friendship are client-side
(sealed control DMs + client-held Dilithium friendship certificates verified
statelessly). If a feature seems to need a server-side social edge, the
certificate pattern (client-held, statelessly verified) is the house answer.

## Never open a running relay's database with the sqlite3 tool (2026-11-22)

The relay keeps `data/relay.db` in WAL mode: recent writes live in `relay.db-wal`, shared state in
`relay.db-shm`. On 2026-11-22 the orchestrator checked a value on both live servers with
`sqlite3 /opt/Humanity/data/relay.db "SELECT count(*) ..."` over ssh as root. When that tool closed it
removed `relay.db-wal` and `relay.db-shm` while the relay still held them open, so the relay kept
writing to files nobody could see, then failed every write with `ERROR r2d2: disk I/O error` (about
190 a server in 25 minutes; one chat line was refused and never stored). Recovery, for the next
time: copy the deleted files out of `/proc/<relay pid>/fd/` (they show as `(deleted)`) and the main
file into a recovery folder, then `systemctl restart humanity-relay` (a clean shutdown checkpoints
the log into the main file); check a COPY with `PRAGMA integrity_check` and compare its message count
with the saved log replayed onto the pre-restart copy (both servers matched exactly: nothing
committed was lost), then delete the recovery copies (they hold user data).

The rule: read live server state through the relay (its API, the admin routes, Server Settings), or
copy `relay.db` and its `-wal` to a temp folder and query the copy. Never point `sqlite3` at the live
file, read-only or not.

Two guards hold it (the operator, 2026-11-22: "Can we add another protection ... to prevent
deletion?"): the agents' tool guard (`scripts/hooks/tool-guard.js` `checkLiveDb`) refuses any command
that runs `sqlite3` on a `relay.db` outside a temp, scratchpad or recovery folder; and every server
installs `scripts/vps/sqlite3-guard` as `/usr/local/bin/sqlite3` (scripts/server-files.txt), ahead of
the real tool, which opens the live database read-only (`file:...?mode=ro`, the BUG-215 fix the backup
script already uses), so even a person typing `sqlite3 relay.db` cannot delete its log files.

## ALTER-added columns (BUG-046)

- **SQLite: never reference an ALTER-added column from the main schema batch in `src/relay/storage/mod.rs`.** The batch runs BEFORE the ALTER block, so on the LIVE database an index, trigger or view over the new column aborts it and the relay dies at startup, while every fresh-DB test passes (BUG-046 in `docs/BUGS.md`). Such indexes go AFTER the ALTER block, and any change to an existing table's shape needs a pre-migration-shape `Storage::open` test (pattern: `opens_a_pre_v0675_database_and_migrates_it` in `src/relay/storage/uploads.rs`). Enforced since 2026-10-19 by `tests/schema_alter_order_lint.rs` (in `just lints` and CI): nothing in `Storage::open` may name table.column before the ALTER that adds it (indexes, triggers, views, INSERT, UPDATE, DELETE).

## The open at start, and the upgrade's one transaction (BUG-230, 2026-11-03)

- **The start tells a damaged file from a failed upgrade.** `Storage::open_resilient` (the relay's
  start, `run_relay`) first CHECKS the file read-only (`PRAGMA quick_check`, nothing written), then
  calls `Storage::open`, the upgrade. Only the check can call a file damaged (SQLITE_NOTADB,
  SQLITE_CORRUPT, or quick_check listing damage), and only a damaged file goes to recovery: the
  newest backup that passes the check AND holds a relay schema is copied beside it as
  `relay.db.restoring`, checked, and renamed over it, the damaged file kept as
  `relay.db.corrupt-<time>`. A file the check could not read (permissions, a lock, the disk) and an
  upgrade step that fails both stop the start with nothing moved. The words for each case:
  `src/relay/storage/start.rs` (`OpenFailure`); what the operator does: docs/INCIDENT-PLAYBOOK.md,
  "The relay will not start after an update".
- **`Storage::open` is ONE transaction** (`UpgradeTransaction`, start.rs). A step that fails undoes
  every step before it, so the file is left byte for byte as it was and the release before still
  opens it; the error (`UpgradeFailed`) names the step by its line, which `?` records through
  `#[track_caller]`. So a new step needs no transaction of its own and must not open one (a
  `BEGIN` inside it fails: SQLite has no nested BEGIN; a SAVEPOINT works if a step truly needs
  one), and must not run what SQLite refuses inside a transaction (`PRAGMA journal_mode`, `VACUUM`,
  `PRAGMA wal_checkpoint`: a step that drops a table sets `scrub_wal`, and the checkpoint runs
  after the commit). While the upgrade runs, a commit hook refuses every commit but its own, so a
  step whose error is ignored cannot end the transaction early and let the steps after it commit
  one by one. The test for an upgrade failing on a live shape, through the real start:
  `a_healthy_file_whose_upgrade_fails_is_left_as_it_was` (storage/mod.rs `resilient_open_tests`).

## Several `impl Storage` blocks

**Multiple `impl Storage` blocks** across `src/relay/storage/*.rs` -- Rust allows this within one crate

## Moving a server: what travels

- **What must travel with a moved server:** `data/backup.key`, `data/erased-accounts.key` and
  `data/held/` beside `relay.db`. `data/held/` holds hide and keep's sealed packages, which are not
  in `relay.db`'s backups: without it every held copy is lost (see `held_actions` above).

The rows for both keys, and what is lost without each, are in `docs/reference/cryptography.md`
("Backups at rest", "Erased-account fingerprint"); the admin's view is in
`docs/admin/SELF-HOSTING.md`.

## The desktop's data folder (local-first storage)

**Local-first storage** (native binary):
OS-standard data dir (`%APPDATA%\HumanityOS\` on Windows) with:
- `config.json`: preferences only (`src/config.rs`). Since 2026-12-01 a settings save cannot write any identity field (they are `skip_serializing`); there is no `identity/` or `settings/` folder
- `identity.json`: THE IDENTITY, in its own file (2026-12-01, after BUG-443; `src/config/identity_file.rs`): the vault `encrypted_private_key` + `key_salt` + `key_iterations` (AES-256-GCM over the 32-byte identity seed, PBKDF2 600k), `public_key_hex`, `auto_unlock_mode`, and the Quick PIN's `pin_encrypted_seed` + `pin_salt`. The Dilithium3 chat identity, the Kyber keys and the wallet's Ed25519 key are re-derived from the seed, never stored. Written whole (`atomic_write`) and ONLY by an identity action: the passphrase window's Encrypt (a made or restored identity), an unlock (the silent PBKDF2 upgrade, the derived public key), a passphrase change, choosing how it unlocks, a PIN change, the start screen's Restore my identity
- `identity.kept-<n>.json`: the newest three identities an identity action replaced with ANOTHER identity (another public key) or emptied, each the replaced file whole; a passphrase change keeps none (the old passphrase's vault must not stay). `config.identity-kept.json`: the old config.json a settings save dropped identity fields from while identity.json did not hold them (BUG-443's guard, `src/config/identity_kept.rs`). When the app starts with no identity and a kept copy is there, the first screen offers it back with its date: Restore my identity (then the passphrase unlocks it) or Start fresh (`src/gui/widgets/identity_restore.rs`)
- THE ONE-TIME MOVE, an ACTIVE MIGRATION to remove at v1.0 (like the PBKDF2 100k-to-600k one): on load, when identity.json is missing and config.json still holds the identity, it is written to identity.json and read back; the next settings save drops the old fields (`identity_file::lay_over`). An exe built before 2026-12-01 does not read identity.json, so it shows no identity; nothing is lost
- `HUMANITY_DATA_DIR=<dir>` moves the whole folder (config.json, identity.json, every store under `storage::os_root`, and `dms/`): a second profile, and every dev launcher's sandbox. spawnGame, the headless sim, the throwaway relays and `just launch-bg` set it (`scripts/tests/launcher-sandbox.test.js` fails on a launcher that does not); `just play` and `just launch` are the operator's own and use his real folder. A test build answers its own stand-in folder before any of this (`storage::test_stand_in_root`)
- `dms/`: the encrypted direct-message history (`src/net/dm_store.rs`): one `.dmstore` per identity and server, every conversation inside it, named by the first 24 hex of BLAKE3 of `identity + "\n" + server address` so the file name holds neither (`DmStore::load`)
- `saves/`: game saves. Your own home is `saves/offline_home.json` (the picker lists the top level only)
- `saves/servers/<server hash>-<identity>.json`: one save per server and identity (ship homes increment 6, `src/engine/save_slot.rs`, `persistence::slot_path`): the first 16 hex of BLAKE3 of the server's address, then the first 16 hex of the public key, so no file name holds an address. Made fresh from the start chosen there; an erased account's is renamed `<name>.erased-<yyyy-mm-dd>.json`, never deleted
- `orgs/`: the organisations each identity belongs to (2026-11-14, `src/gui/orgs_store.rs`, docs/design/organisations.md): one file per identity, `<24 hex of BLAKE3("orgs\n" + identity)>.orgs`, AES-256-GCM under a key from the seed; inside, each organisation's signed log as the text a person carries. A file that does not open is renamed `.unreadable-<secs>`, never written over. No server holds an organisation (the relay refuses `org_` objects)
- `profile/`: the Profile page's sections kept on the device only, Body & Measurements, Private Notes and the Interests tags (2026-11-28, BUG-427, `src/gui/private_profile.rs`): one file per identity, `<24 hex of BLAKE3("profile-private\n" + identity)>.private`, AES-256-GCM under BLAKE3 `derive_key("hum/profile-private/v1", seed)`; inside, JSON `{"v":1,"notes","body","interests"}`. Read when a private section first draws with the identity unlocked, written when its words change; locked, nothing is read or written. A file that does not open is renamed `.unreadable-<secs>`, never written over. Never sent anywhere (the bio, pronouns, location and website are the profile on the server instead: `src/gui/pages/own_profile.rs`)
- `stuff/`: the Stuff page's list of what you own and where each thing is kept (2026-12-10, `src/gui/stuff_store.rs` on `crates/humanity-core/src/sealed_file.rs`, docs/design/stuff.md): one file per identity, `<24 hex of BLAKE3("stuff\n" + identity)>.stuff`, AES-256-GCM under BLAKE3 `derive_key("hum/stuff/v1", seed)`; inside, JSON `{"v":1,"items":[...]}`. Read when a private key is unlocked, never written while locked; a file that does not open is renamed `.unreadable-<secs>`, never written over. Never sent; the website keeps its own list in IndexedDB `humanity_stuff`
- `earnings/`: the Earnings page's list of what you earned, paid and sold (2027-01-01, `src/gui/earnings_store.rs`, docs/design/earnings.md): kept as `stuff/` is, one file per identity, `<24 hex of BLAKE3("earnings\n" + identity)>.earnings`, under BLAKE3 `derive_key("hum/earnings/v1", seed)`; inside, JSON `{"v":1,"items":[...]}`. The files kept with its entries (statements, receipts) lie in `earnings/proofs/`, one `<24 hex of BLAKE3("earnings-proof\n" + identity + "\n" + id)>.proof` each, under the same key. Never sent; the website keeps its own list in IndexedDB `humanity_earnings`
- `notes/`: the desktop Notes page's notes (kept since 2026-10-24, encrypted since 2026-12-17, BUG-533, `src/gui/notes_store.rs` on `crates/humanity-core/src/sealed_file.rs`): one file per identity, `<24 hex of BLAKE3("notes\n" + identity)>.notes`, AES-256-GCM under BLAKE3 `derive_key("hum/notes/v1", seed)`; inside, JSON `{"v":1,"notes":[...]}`. Read when the Notes page first draws with the identity unlocked, written on the frame they change; locked, nothing is read or written and the page says so. A file that does not open is renamed `.unreadable-<secs>`, never written over. Never sent. Until then they were kept in plain text in `personal.json` beside config.json, which is no longer read or written (no migration: an old one is left as it was)
- `books/`: a server owner's books before they publish them (2026-12-22, `src/gui/server_books.rs` on `crates/humanity-core/src/sealed_file.rs`, docs/design/money-page.md): one file per identity, `<hash>.books`, AES-256-GCM under BLAKE3 `derive_key("hum/server-books/v1", seed)`. Read when the editor first draws with the identity unlocked, written when a line changes. A file that does not open is renamed `.unreadable-<secs>`, never written over. After publishing it holds the published version, so the owner of a second server that is not linked finds it waiting there
- `synced/`: synced folders (2026-12-10, `src/net/synced_folders.rs`, `src/engine/synced_folders.rs`, docs/design/synced-folders.md): one sealed state file per identity, `<24 hex of BLAKE3("synced-folders\n" + identity)>.state`, and `kept/<folder id>/<ms>/`, the copy of a file a change from another device replaced or removed, kept 30 days
- `calendar/`: my own Calendar events, live and deleted (2026-12-10, organisations rung 3a, `src/gui/calendar_mine.rs` on `crates/humanity-core/src/sealed_file.rs`, docs/design/organisations.md section 8c): one file per identity, `<24 hex of BLAKE3("calendar-mine\n" + identity)>.mine`, AES-256-GCM under BLAKE3 `derive_key("hum/calendar-mine/v1", seed)`; inside, JSON `{"v":1,"events":[...]}`, the records of `humanity_protocol::calendar` (the website seals the same text in IndexedDB `humanity_dms` / `meta`). Read when a private key is unlocked, never written while locked; a file that does not open is renamed `.unreadable-<secs>`, never written over. Never sent (rung 3b will carry it to my own devices as sealed notes). The calendar part of the old `personal.json` is gone, no migration, and the notes followed on 2026-12-17 (`notes/`)
- `cache/`: offline messages, avatars, manifests
- `backups/saves/<slot>/`: snapshots of each game save (2026-10-03, `crates/humanity-systems/src/persistence.rs`): before `save_world` overwrites a save it keeps the previous version as `<slot>_<UTC time>.json`, at most one every 15 min (`SNAPSHOT_SPACING_SECS`), newest 10 kept (`SNAPSHOTS_KEPT`); every save and snapshot is written to a `.tmp` and renamed, so a crash mid-write never tears one. See and restore them in Settings > Data > Save snapshots (a restore keeps what it replaced as a snapshot and reloads the home into the running game)

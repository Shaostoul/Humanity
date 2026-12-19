# Direct messages: sealed mail in the recipient's mailbox, kept on their own devices

**Status (2026-12-11):** built and live. Sealed-sender v2 since 2026-08-23 (it replaced the relay's
`direct_messages` table, which was dropped on purpose that day), size padding since 2026-08-24, "who
can reach me" since 2026-10-09, the send limiter and the answer to each put since 2026-10-10, key
cards since 2026-10-22, the mailbox kept by mailbox with the sender's own copy sent later since
2026-11-06 (live 2026-11-07), the outbox since 2026-11-30, the page-size cap and the live-row rule
since 2026-12-08 (BUG-465, BUG-466). **Planned, not built:** forward secrecy and disappearing
messages ([dm-forward-secrecy.md](dm-forward-secrecy.md); its conformance step and the key schedule
crate are built but nothing seals with them yet), and keeping your own copies off the server
([unpairable-dms.md](unpairable-dms.md)). **Dormant:** `crates/humanity-dm`, called by nothing.
**Code:** relay `src/relay/relay.rs` (the messages), `src/relay/handlers/msg_handlers.rs` (the
handlers), `src/relay/storage/dms.rs` (the mailbox); desktop `src/net/dm_pq.rs`,
`src/net/dm_store.rs`, `src/engine/dm.rs`; website `web/chat/crypto.js`, `web/chat/chat-dm-store.js`.
**Data:** two server settings (`dm_mailbox_ttl_days`, `org_mail_ttl_days`); no data file.
**Related:** [key-cards.md](key-cards.md), [blocking-and-safe-mode.md](blocking-and-safe-mode.md)
(who may write to you, and the protocol details of 10l to 10o),
[accounts-on-a-server.md](accounts-on-a-server.md), [voice-messages.md](voice-messages.md),
[organisations.md](organisations.md), the "DM E2EE", "DM metadata" and "DM size padding" rows of
[cryptography.md](../reference/cryptography.md).
**Checked against the code 2026-12-13:** both apps read a DM by one strict reader (BUG-517, section 2.4 step 3).

**Checked against the code 2026-12-11 (fact-checked):** the relay keeps mail for the mailbox window
or until a purge, never deleting it on fetch; admins and the owner skip the send limiter; `DmPut`'s
line; the stale note about the cryptography table's padding row removed (it lists six buckets).

## 1. What it is for

A direct message (DM) is a private message from one person to another. The goal is that the server
carrying it learns as little as possible: it cannot read the message, it does not keep who sent it,
and it holds the message for the mailbox window (30 days by default) or until the person clears
their mailbox. Everything a person
keeps long term (their conversations) lives on their own devices, encrypted.

The same channel carries the app's own private notes between people and between a person's own
devices: follow and unfollow notices, friendship passes, block notes, the choice per friend, household
permits, file offers, task notes, organisation changes, synced-folder changes. Each is an ordinary
sealed DM whose text starts with a marker (`[[hum:follow]]`, `[[hum:friend-cert]]`,
`[[hum:task:v1]]`, `[[hum:org:v1]]` and the others listed as `CTL_*` in `src/net/dm_pq.rs`), so the
server cannot tell a note from a message.

## 2. How it works

### 2.1 Words used here

- **Mailbox**: the rows the relay keeps for one public key (`dm_mailbox`, one row per sealed
  envelope). Every device signed in with that key shares it.
- **Envelope**: the sealed form of one message, JSON `{v:2, ek_ct_b64, nonce_b64, ct_b64}`. Only the
  holder of the recipient's private key can open it.
- **Inner payload**: what is inside the envelope, JSON `{v:2, from, to, ts, text, sig}` plus padding.
  `sig` is the sender's Dilithium3 / ML-DSA-65 signature over `hum/dm/v2\nfrom\nto\nts\ntext`, so the
  sender's identity travels inside the seal and is checked by the recipient, not vouched for by the
  server.
- **Key card**: a person's Kyber768 / ML-KEM-768 key signed by their own identity key. Every app seals
  only to a key from a card it checked and pinned itself ([key-cards.md](key-cards.md)).

### 2.2 Sending one message

1. The sender's app reads the recipient's Kyber768 key from a checked, pinned key card (desktop
   `GuiState.identity.peer_kyber_keys`, filled only by `src/engine/key_cards.rs`; website `hosKeyCards.ensure`
   in `web/chat/chat-key-cards.js`). No card, no message: the app says why and keeps the draft. There
   is no unencrypted fallback anywhere.
2. It builds the inner payload, signs it and pads it to the next size bucket (section 3), so the
   length of the sealed text does not reveal the length of the message.
3. It seals the same inner payload twice: once to the recipient's key, once to the sender's own key.
   The sealing is Kyber768 / ML-KEM-768 encapsulation, BLAKE3 `derive_key("hum/dm-aes/v1")` over the
   shared secret, then AES-256-GCM (desktop `dm_pq::seal_v2`; website `pqBuildDmPuts`).
4. It sends two `dm_put` frames over its signed-in WebSocket: the recipient's copy
   (`{"type":"dm_put","to":<recipient key>,"content":<envelope>}`, with the recipient's friendship
   pass as `friend_cert` when it holds one, `"voice_message": true` for a recorded voice message, and
   a `ref`), and the sender's own copy addressed to their own key. Since 2026-11-06 the own copy
   leaves a random 20 s to 2 min after the other (`src/net/self_mail.rs`, `web/shared/self-mail.js`),
   so the two never land side by side in the relay's write log or its backups.
5. A message written while offline is sealed at once and waits, sealed, in the encrypted DM store
   (the outbox: `src/gui/pages/chat/outbox.rs`, `web/chat/chat-outbox.js`, 2026-11-30). It goes when
   the connection returns. "Sending..." becomes the sent mark when the relay answers `dm_put_ok`.

Desktop entry points: `src/gui/pages/chat.rs` `build_dm_puts` (a message) and `src/engine/dm.rs`
`control_puts` (a note). Website: `web/chat/crypto.js` `pqBuildDmPuts`.

### 2.3 What the relay does with a put

`RelayMessage::DmPut` (`src/relay/relay.rs:1314`) is handled by `handle_dm_put` and `deposit_dm`
(`src/relay/handlers/msg_handlers.rs:446`), in this order:

1. **Shape.** Refused if empty, over `DM_ENVELOPE_MAX` (131,072 bytes), or not a v2 envelope
   (`is_v2_envelope`): the relay cannot read the envelope, but it refuses anything that is not one.
2. **Sender.** Bots (`bot_` keys) cannot send DMs; a muted person cannot.
3. **Reach.** For a copy to someone else, the recipient's own choice of who may write to them
   (`reach::dm_gate`, `src/relay/handlers/reach.rs`): their audience (`nobody`, `chosen`, `friends`,
   `groups`, `anyone`; messages from friends by default), checked with the friendship pass the sender
   presents. The relay keeps no friends list: the pass is the proof. A stranger may send a contact
   request (5 a day) or, where the audience allows it, a "knock" (20 a day); a report about a P2P
   group may reach its creator (3 a day). No role gets past a person's choice (an admin or moderator
   it lets in spends no knock). Your own copy is always allowed. The full
   rules: [blocking-and-safe-mode.md](blocking-and-safe-mode.md) section 10c.
4. **Rate.** A burst of 8 sends per sender that refills at one a second (one every 5 s for an account
   under 10 minutes old that is not trusted), counted only on the copy to someone else
   (`src/relay/handlers/dm_rate.rs`). In memory only. Admins and the owner are not rate-limited at
   all (`dm_rate::allow` returns at once for an admin role); moderators, verified and donor accounts
   skip the new-account rule.
5. **Store.** `Storage::mailbox_put_door` (`src/relay/storage/dms.rs`) writes one row: a number, the
   recipient key, the envelope, and the day it arrived.
6. **Deliver.** `DmNew` goes to every socket signed in as the recipient, at once. An offline recipient
   whose DM notices are on gets a Web Push notice that says only "You have a new encrypted message."
   (no name, no preview, since the push services carry it).
7. **Answer.** A put to someone else that carried a `ref` is answered to the sender alone:
   `dm_put_ok`, or `dm_put_refused` with `rate`, `reach`, `size` or `other`
   (`src/relay/handlers/dm_answer.rs`). The app counts a friendship pass as given only on `dm_put_ok`.

### 2.4 Fetching and keeping

1. On each connection the app sends `dm_fetch {after_id, ref}`: everything in its mailbox after the
   last number it saw (its read position, kept in the DM store). The `ref` is fresh and random.
2. The relay answers with `dm_batch` pages (at most 200 envelopes and about 1 MiB a page, BUG-465),
   `done: false` while more remain. Every device of the person receives every page; a device acts
   only on pages carrying its own `ref` (`src/net/mailbox_fetch.rs`, `web/chat/app.js`
   `handleDmBatch`).
3. Each envelope is opened with the person's own Kyber768 key, and the inner signature is checked
   against the `from` key it names (`dm_pq::parse_verify_inner`, `pqOpenDmEnvelope`). A bad signature
   is dropped, never shown. Both apps read the envelope and the inner part by one strict reader
   (BUG-517, 2026-12-13; desktop `dm_pq::open_v2_word` and `read_inner`, website
   `web/shared/strict-json.js` `dmEnvelope` and `dmVerify`, held together by
   `scripts/tests/fixtures/dm-inner-strict-v1.json`): the strict JSON rule (no key named twice, whole
   numbers written as whole numbers up to 2^53 - 1, Unicode); the envelope exactly its four fields,
   each base64 in its one spelling, a 12-byte nonce; the plaintext UTF-8 read fatally, a leading
   byte-order mark kept; the inner part exactly `v`, `from`, `to`, `ts`, `text`, `sig`, with `pad`
   (spaces only, outside the signature; a direct-channel DM has none) and `cert` (a friendship pass,
   self-authenticating) the only optional ones; `from` and `to` lowercase hex, `ts` a whole number,
   `sig` base64 in its one spelling; nothing filled in for a missing field. Until then a `ts` written
   `1.0` read as 0 on the desktop and 1 on the website, so a signature checked in one app only. A message arriving twice (a live copy and a fetched one, or a replay) is
   kept once, by the hash of its signature (`DmInner::dedupe_key`).
4. Messages go into the local DM store, the only archive: desktop `src/net/dm_store.rs`, one
   AES-256-GCM file per identity and server under `<data folder>/dms/`, keyed by BLAKE3
   `derive_key("hum/dm-store/v1", seed)`; website `web/chat/chat-dm-store.js`, encrypted IndexedDB.
5. A live `dm_new` moves the read position only when it is the very next number; a gap means the
   socket fell behind and skipped rows, so the app fetches again from its read position
   (BUG-466, `MailboxFetch::live`). A `resync` frame from the relay means the same.

The server keeps mail for `dm_mailbox_ttl_days` (30 by default), then the expiry pass deletes it
(`Storage::mailbox_expire`, run by `src/relay/storage/expiry.rs`). A person can also clear their whole
mailbox now with `dm_purge` ("Delete my server mailbox (hold)" in the desktop chat's DM settings,
`src/gui/pages/chat/left_panel.rs`; the website's in `web/chat/chat-dms.js`). Messages already on
their devices stay.

### 2.5 What the server can and cannot see

**Never kept, never readable:** the words, the sender (no sender column exists:
`mailbox_schema_has_no_sender_column`), any friends list, who asked whom for contact, the order mail
arrived in across mailboxes.

**Kept in the database, for the mailbox window:** per row, the recipient key, the envelope (one of a
few padded sizes), the day it arrived, and its number among that mailbox's own mail that day. Since
2026-11-06 the table is `WITHOUT ROWID` with `PRIMARY KEY (to_key, id)` and `id` built from the day
(`DAY_SHIFT`), so neither the file order nor the numbers pair a message with its sender's own copy
(BUG-259). A note that came through the organisation door also keeps the door word, the pass serial
and its last day (`door`, `door_serial`, `door_until`).

**Seen at the moment of sending, not stored:** which signed-in key is sending to which key (the put
arrives on the sender's connection), the friendship pass presented, the `voice_message` and
`contact_request` flags. Limits are counted in memory per sender.

**What remains, said plainly in `src/relay/storage/dms.rs` and
[how_your_privacy_is_built.md](../outreach/how_your_privacy_is_built.md):** the write-ahead log and
the continuous backup keep page-write order, so on a very quiet server someone holding them might
still guess a pair; backups taken before the fix keep the old order until they are deleted. A live
watcher of the server sees who sends to whom as it happens. Ending the pairing for good is planned in
[unpairable-dms.md](unpairable-dms.md).

### 2.6 The table that was removed

Until 2026-08-23 the relay kept `direct_messages`, which stored the sender's key and name, the
recipient's key and the time in the clear beside each message: a complete record of who talked to
whom. The upgrade drops it outright (`src/relay/storage/mod.rs`, the "v2 sealed-sender DMs" migration),
with `secure_delete` zeroing the freed pages, and its rows were deliberately not moved anywhere.
CLAUDE.md lists it among the removed tables that stay removed. The follows table went the same way on
2026-08-24: following is now sealed notes between the two apps, and friendship a pass the person
holds (`src/relay/storage/social.rs` says so and stays empty).

## 3. Data and modding

- **`dm_mailbox_ttl_days`** (server setting, days, default 30, 1 to 365): how long mail waits in a
  mailbox. Set in Server Settings by an admin (`src/gui/pages/server_settings.rs`); stored in the
  `server_settings` table; takes effect at the next expiry pass.
- **`org_mail_ttl_days`** (server setting, days, default 7, 1 to 365): how long a note through the
  organisation door waits (a note marked as carrying a pass waits `dm_mailbox_ttl_days`).
- **Constants in code, not data:** `DM_ENVELOPE_MAX` 131,072 bytes, `DM_FETCH_PAGE` 200 rows,
  `DM_BATCH_BYTES` 1 MiB (msg_handlers.rs); `DM_BURST` 8 and one a second (dm_rate.rs);
  `DM_KNOCKS_PER_DAY` 20, `CONTACT_REQUESTS_PER_DAY` 5, `GROUP_REPORTS_PER_DAY` 3 (reach.rs);
  `DM_PAD_BUCKETS` 256, 1,024, 4,096, 16,384, 32,768 and 65,536 bytes (dm_pq.rs; the 65,536 bucket
  since 2026-12-09, for organisation notes); `SELF_MAIL_DELAY_MIN_MS` 20,000 and
  `SELF_MAIL_DELAY_MAX_MS` 120,000 (self_mail.rs).
- **What a modder can change safely:** the two settings. The padding buckets, the domains and the
  envelope shape must match on both apps and the rigs (five copies of the bucket list are read by
  `scripts/tests/reach-web.test.js`); changing one side alone breaks every DM between them.

## 4. Interfaces

**WebSocket frames** (the inbound ones belong to the server's Chat feature, `src/relay/features.rs`
`ws_message_feature`, so an owner who switches Chat off switches DMs off too):

| Frame | Direction | Purpose |
|---|---|---|
| `dm_put` | app to relay | deposit one envelope (`to`, `content`, optional `friend_cert`, `contact_request`, `group_report`, `voice_message`, `ref`, `file_pass`, organisation door fields) |
| `dm_put_ok`, `dm_put_refused` | relay to the sender | the answer to a put that carried a `ref` |
| `dm_new` | relay to the recipient's sockets | one envelope, live |
| `dm_fetch` | app to relay | page the mailbox after `after_id`, with a `ref` |
| `dm_batch` | relay to the person's sockets | a page: `messages`, `done`, `ref`, the door's day figures |
| `dm_purge`, `dm_purged` | both | clear the whole mailbox; the count cleared |
| `resync` | relay to one socket | it fell behind; fetch again |

**Who calls it:** the Chat page in both apps, the friendship-pass sweep (`engine/dm.rs`
`sweep_friend_passes`, paced by `src/net/put_pacer.rs`), Block, Tasks of my own, synced folders and
organisation delivery (notes to oneself through `engine::block::note_put_text`), voice messages, file
offers, reports. **What it calls:** key cards, the reach gate, Web Push (`docs/design/notifications.md`).
Encrypted attachments ride inside the seal as a `[[hum:file:v1]]` marker; the file itself is uploaded
encrypted (cryptography.md, "Encrypted attachments").

**Across servers:** a mailbox lives on one relay, and federation does not carry DMs. A DM goes through
the server the sender's app is on, into the recipient's mailbox there; a person signed in to two
servers has a mailbox on each, and each app keeps one DM store per server.

## 5. Rules that must stay true

- **No plaintext path.** The relay stores only v2 envelopes; both apps fail closed when they cannot
  seal (desktop `build_dm_puts` errors, website `pqBuildDmPuts` returns null).
- **No sender on the server.** No column for one. Pinned by `mailbox_schema_has_no_sender_column`
  and `opens_a_legacy_db_and_drops_the_dm_graph` (`src/relay/storage/dms.rs`).
- **No pairing by order.** `the_stored_rows_do_not_pair_a_message_with_its_self_copy`,
  `numbers_keep_rising_after_the_mailbox_is_cleared`; the delay held by
  `scripts/tests/self-mail-web.test.js` to the desktop's limits.
- **Seal only to a checked card** (key-cards.md; `scripts/tests/key-card-web.test.js`).
- **The sender is the inner signature.** Never show an unverified `from`
  (`dm_pq::parse_verify_inner`).
- **Both apps make the same bytes.** `src/net/dm_pq_cross_tests.rs`, `src/net/dm_pq_kat_tests.rs`,
  `scripts/tests/dm-v2-kat.test.js`, `scripts/tests/sealed-dm.test.js`; padding
  `v2_padding_hides_message_length` and `scripts/tests/dm-padding-web.test.js`.
- **A person purges only their own mailbox**: `mailbox_purge_own_queue_only`.
- **Answers and limits**: `src/relay/handlers/dm_answer_tests.rs`, `dm_rate_tests.rs`, `reach_tests.rs`.
- **Never re-add `direct_messages` or `follows`** (CLAUDE.md, "The removed tables stay removed").

## 6. Limits and known gaps

- **No forward secrecy.** Every envelope is sealed to the one Kyber768 key the recovery phrase always
  re-derives. Whoever copies envelopes from a server and later learns the phrase can open them. The
  fix is planned ([dm-forward-secrecy.md](dm-forward-secrecy.md)).
- **No disappearing messages.** Planned in the same change (dm-forward-secrecy.md section 9).
- **The sender's own copy goes through the server**, so the server still learns, at send time, who
  writes to whom; BUG-259's follow-up is [unpairable-dms.md](unpairable-dms.md) (nothing built).
- **A device linked with a link code has a key of its own**, so it has its own mailbox and does not
  receive mail sent to the person's main key. Devices that share the recovery phrase share one
  mailbox ([accounts-on-a-server.md](accounts-on-a-server.md), "Devices").
- **The first key card is trusted on first sight**, and a server can withhold a card (never forge one):
  key-cards.md, "Known limits".
- **Message length shows in coarse steps** (the buckets), and an organisation note is the only kind
  that reaches the 65,536 bucket, so its size marks it.
- **Tuning numbers are Rust constants**, not a data file a person can edit (see section 7).

## 7. What is next

Written plans, in order of the reset ([PRIORITIES.md](../PRIORITIES.md), "THE RESET'S ORDER"): X-Wing
for DMs, KEM keys by index in the key card, then forward secrecy with disappearing messages
([dm-forward-secrecy.md](dm-forward-secrecy.md), ten rungs; rung 2's key schedule is
`crates/humanity-dm`). Unpairable DMs: [unpairable-dms.md](unpairable-dms.md).

*Suggestion (not a written plan):* move the reach budgets and the send limiter's numbers into a server
data file beside `data/server/`, under CLAUDE.md's "Moddable with a text editor" rule.

## 8. Where to look

- `src/relay/relay.rs`: `DmPut` (:1314), `DmPutOk`, `DmPutRefused`, `DmFetch`, `DmPurge`, `DmNew`,
  `DmBatch`, `DmPurged`, and their routing to one key's sockets.
- `src/relay/handlers/msg_handlers.rs`: `handle_dm_put` (:446), `deposit_dm`, `handle_dm_fetch` (:602),
  `handle_dm_purge` (:645).
- `src/relay/handlers/reach.rs`, `dm_rate.rs`, `dm_answer.rs`, `door.rs`, `friend_passes.rs`.
- `src/relay/storage/dms.rs`: the mailbox and its tests; `storage/mod.rs`: the schema and migrations.
- `src/net/dm_pq.rs`: the seal, the inner payload, the markers, the buckets.
- `src/net/dm_store.rs`, `mailbox_fetch.rs`, `self_mail.rs`, `put_pacer.rs`, `put_answers.rs`.
- `src/engine/dm.rs` (ingest and notes), `src/engine/mailbox.rs` (fetch and live rows),
  `src/engine/key_cards.rs`, `src/gui/pages/chat.rs` `build_dm_puts`, `src/gui/pages/chat/outbox.rs`.
- `web/chat/crypto.js` (`pqBuildDmPuts`, `pqOpenDmEnvelope`), `web/chat/app.js` (`sendDmFetch`,
  `handleDmBatch`), `web/chat/chat-dm-store.js`, `web/chat/chat-outbox.js`,
  `web/chat/chat-key-cards.js`, `web/shared/self-mail.js`.
- Tests: the files named in section 5, plus `src/engine/crossing_tests/put_answer_parity.rs`.

## Earlier documents this replaces

Deleted 2026-12-19 in the docs condense pass (CLAUDE.md, Keep It Stupid Simple); each can still be
read from git at the commit named, for example `git show 1e9c3e1c5:docs/network/social_graph.md`.

- `network/social_graph.md` (at 1e9c3e1c5): the first follows, friends and direct-message model; its `follows` table, `Dm {from, to}` message and `handle_dm` were removed on 2026-08-23 and 2026-08-24.

Its principles are not all restated in this doc, so they are kept here word for word as the first statement of the idea:

> - **Identity is portable.** Your Dilithium3 keypair (derived from your BIP39 seed) is yours. It works on any server. (An Ed25519 key derived from the same seed backs the optional Solana wallet only — see CLAUDE.md's Cryptography table.)
> - **Your social graph is yours.** Follow lists are stored client-side, not controlled by any server.
> - **Mutual consent for DMs.** Both parties must follow each other (friends) before direct messaging.
> - **Servers are meeting places, not gatekeepers.** You discover people on servers; your relationships transcend them.
> - **Privacy by default.** Follow lists are not broadcast. Only you know who you follow unless you choose to share.

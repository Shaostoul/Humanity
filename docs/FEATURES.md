# HumanityOS Features Directory

Complete inventory of every feature, where it lives, and what it does. Sections are added as
features ship; the newest are from December 2026 (v0.159x). For what is built against what is
planned, one line per area, see [STATUS.md](STATUS.md).

> **Paths (2026-12-18):** every backticked path in this file names a file that exists, or is
> marked (removed), (planned) and the like: `node scripts/check-doc-paths.js` enforces it since
> 2026-12-16, when the dead paths this note used to list were fixed. A path written without
> backticks is not checked, so still confirm it exists before acting on it. Retired features keep
> their sections, marked retired, with where their job went.

## How to Read This

Each feature lists:
- **What it does** (one line)
- **Web** (browser files, if any)
- **Native** (desktop Rust files, if any) -- all paths relative to repo root under `src/`
- **Server** (backend files, if any) -- relay code lives in `src/relay/`
- **Data** (config/data files, if any)

> **Architecture note (v0.90.0):** The `server/` and `native/` directories no longer exist.
> Everything is a single binary from `src/`. Server relay code is at `src/relay/`.
> Game/renderer/GUI code is at `src/renderer/`, `src/gui/`, `crates/humanity-systems/src/`, etc.
> Run `HumanityOS --headless` for server-only mode (VPS, Raspberry Pi).

---

## Civilization Trust Layer (v0.98.0 – v0.109.0)

### Post-Quantum Crypto Core
ML-DSA-65 (Dilithium3) + ML-KEM-768 (Kyber768) + Argon2id + BLAKE3.
- Native: `crates/humanity-protocol/src/pq_crypto.rs`, `crates/humanity-protocol/src/kdf.rs`, `crates/humanity-protocol/src/encoding.rs` (canonical encoding), `crates/humanity-protocol/src/object.rs`
- Tests: 14 PQ + 7 KDF + 5 object roundtrip
- Cargo deps: `ml-dsa = 0.1.0-rc.8`, `ml-kem = 0.3.0-rc.2` (with `getrandom` feature), `argon2 = 0.6.0-rc.8`

### Signed-Object Substrate
Generic SQLite-backed table that every higher-level domain (VCs, governance, recovery, AI status, disputes) projects from. Auto-indexes derived domains on insert.
- Storage: `src/relay/storage/signed_objects.rs`
- API: `POST/GET/LIST/COUNT /api/v2/objects` in `src/relay/api_v2_objects.rs`
- Schema registry: `data/identity/schemas.ron`

### DID Resolver
`did:hum:<base58(BLAKE3(pubkey)[..16])>` format. Short enough for QR codes.
- Core: `crates/humanity-protocol/src/did.rs` (parse, format, fingerprint, hex conversion)
- Storage: `src/relay/storage/dids.rs` (resolve to current pubkey + activity metadata)
- API: `GET /api/v2/did/{did}` in `src/relay/api_v2_did.rs`

### Verifiable Credentials
W3C-style VCs over the signed-object substrate. 12 indexed schemas. Issuer-auth-checked revocation, subject-auth-checked withdrawal.
- Storage: `src/relay/storage/credentials.rs`
- API: `GET /api/v2/credentials`, `GET /api/v2/credentials/{vc_object_id}` in `src/relay/api_v2_credentials.rs`

### Multi-Layer Trust Score
0..1 normalized total + 6 transparent sub-scores. Sybil-farm-resistant via graph entropy.
- Storage: `src/relay/storage/trust_score.rs`
- API: `GET /api/v2/trust/{did}` in `src/relay/api_v2_trust.rs`
- Weights: `data/identity/trust_weights.ron`

### Governance
9 proposal types, 5 local-scope, 4 civilization-scope. Vote weight = trust score capped at 0.95.
- Storage: `src/relay/storage/governance.rs`
- API: `/api/v2/proposals`, `/api/v2/proposals/{id}`, `/api/v2/proposals/{id}/tally`, `/api/v2/proposal-types` in `src/relay/api_v2_governance.rs`
- Types: `data/governance/proposal_types.ron`, served whole by `/api/v2/proposal-types` (GitHub issue 15, 2026-12-17): both apps' New proposal forms list the kinds the server serves, each by its words (`governance.type_<id>`, else the server's own description), its scope its own (no separate Scope choice) and its voting window starting at the kind's default. A kind a server owner adds to the file shows in both forms with no rebuild.

### Native Governance page: live feed + signed voting + proposal form (v0.660)
The native Governance page went from static instructional text to fully live: background
fetch joins GET /api/v2/proposals with each proposal object's CBOR payload (title/body) and
its weighted tally; proposals render as expandable rows (OPEN/CLOSED chip, scope, voting
window, tally bars for yes/no/abstain weights); voting and proposal creation build
`vote_v1`/`proposal_v1` signed objects with the SAME in-crate `ObjectBuilder` +
`DilithiumKeypair` the relay verifies with (zero cross-language canonicalization risk) and
POST them as the signed object's JSON form (`object_to_json`, object.rs). Hardened by adversarial review pre-commit:
proposals from a previously-connected server are cleared before rendering (a vote must
never reference server A's proposal while POSTing to server B); the feed and vote buttons
gate on `server_connected`; an in-flight fetch aimed at an old server is replaced, not
awaited; a consecutive-failure circuit breaker bounds the per-proposal join against a
hung server; vote-success wording is honest about the server keeping the FIRST vote per
identity (INSERT OR IGNORE, votes are final); session vote-tracking resets on identity
switch. 7 regression tests, including a full round-trip through the real relay storage and
a wire-struct deserialization lock. Web voting became real on 2026-07-01 (d70cf340c:
Dilithium3-signed vote_v1 from the browser, locked byte for byte to the relay by `just vote-kat`),
and proposing from the web on 2026-09-06 (6966e3bf0).
- Native: `src/gui/pages/governance.rs` (fetch/build/post/draw + tests), `src/gui/mod.rs` (`governance_*` GuiState fields; `apply_pq_identity` clears per-identity vote tracking)
- Snapshot: `src/gui/ui_snapshots.rs::snapshot_governance` (state-injected feed render)

### Laws (location-aware rules and rights) (v0.496, chips v0.661)
Nested jurisdiction tree (Humanity -> Earth -> country -> state -> county -> locality); pick where you live and see the rules that apply, broadest first. Two kinds: HumanityOS base set (our framework, from the Humanity Accord) and real laws (plain-language summaries with a source, not legal advice). Condense, do not ingest. v0.661: the data file's own `categories` list (loaded since v0.496 but never surfaced) renders as clickable filter chips (Rights, Privacy, Work and money, ...), and the BASE/REAL kind badge is a real bordered chip instead of bare text.
- Native: `src/gui/pages/laws.rs` (`GuiPage::Laws`, reached from the Humanity hub "Laws" section; `kind_chip` + category chip row), loader `src/gui/laws.rs`
- Data: `data/laws/laws.json` (jurisdictions + rules + categories; read the first time it is needed and kept for the run, `gui::laws::install`, so an edit needs a restart: `docs/design/hot-reload.md`)
- Design: `docs/design/laws.md`. Web mirror is a follow-up.

### How-to (step-by-step procedures, with runs) (increment 1, 2026-10-23)
One procedure per data file: what it achieves and for whom, its hazard in words and an icon, what you need, the steps to tick off (timers that run while the app is closed, Yes/No checks that point at their problem or back at a step, values to write down with last time's beside them, choices that show and hide later steps, pages to open, commands to copy), how to tell it worked, what goes wrong and what to do, and its sources with the date each was read. Short and Full views (Short never drops a serious or lethal safety line: a checker gate and a second lock in the view rule); the Stop and call someone if box first; a person's dated review required before a lethal how-to can show as checked. Runs are the person's own, on their device, keyed by step id so an edited how-to keeps them. Six how-tos shipped (Change a furnace filter, Boil water to make it safe to drink, Test the seals on home-canned jars, Mix oral rehydration solution from a packet, Back up your recovery phrase, Restore a save snapshot), each sourced from primary sources and dated, and reviewed twice by AI on 2026-10-24 (the review bound to the words by its hash): the two HumanityOS ones verified, the four lethal ones sourced until a person has read them; 48 planned ones shown dimmed in the tree.
- Native: `src/gui/pages/how_to.rs` + `how_to/` (`GuiPage::HowTo`, page id `how_to`; nav button beside Library; Apps tile; rail, list and view in `widgets::panes`; words from `data/how_to/words.json` via `how_to/words.rs`)
- Model, checker, hash, loader, runs: `src/how_to/` (compiled into the relay too); runs in `%APPDATA%/HumanityOS/how_to/runs/`
- Checker twin and build: `web/shared/how-to-logic.js`, `scripts/build-how-to.js` (in `just lints` and `just validate-data`); every gate shown red by `tests/fixtures/how_to/broken.json` in both checkers
- Data: `data/how_to/categories.json` (the starting tree, 11 branches), `data/how_to/<top>/<id>.json`, `planned.json`, `words.json`, generated `index.json`; shape `schemas/how_to.toml`
- Web mirror: `web/pages/how-to.html` + `how-to-app.js` (IndexedDB runs, `/how-to#<id>/<step>` deep links); parity pairs in `tests/page_parity_lint.rs`
- Snapshot: `src/gui/ui_snapshots.rs::snapshot_how_to`. Design: `docs/design/how-to.md`

### AI-as-Citizen
Mandatory `subject_class_v1` declaration + `controlled_by_v1` operator binding. AI excluded from governance voting per Accord.
- Storage: `src/relay/storage/ai_status.rs`
- API: `GET /api/v2/ai-status/{did}` in `src/relay/api_v2_ai.rs`

### Social Key Recovery
Shamir-shared seed via guardians. Server stores opaque ciphertext only. BUILT 2026-10-21 on
both apps (the "Recovery through trusted people" bullet below); until that day it was half
built, with the server's two lookups and no screen to choose trusted people or split the phrase.
- Native: `src/gui/pages/settings/recovery.rs`, Settings > Account > "Recovery through
  trusted people", right after Security (2026-10-20; it was the Platform tab's Recovery page,
  whose two lookups set flags nothing read). An account is named by its `did:hum:` id
  (`account_id`, the server's own `did_for_pubkey`), your own when the field is empty.
- Web: `web/pages/recovery.html`, linked from the website's Settings > Security.
- Storage: `src/relay/storage/recovery.rs`
- Recovery through trusted people (built 2026-10-21, docs/design/recovery-through-trusted-people.md): choose 2 to 10 friends and how many must help; pieces of the recovery phrase sealed to each, posted as `recovery_share_v1` (the server never learns who they are); a new device asks with a one-time key and a 16-character code read aloud; trusted people check it is really them and send their piece sealed to that key; the account is restored from the rebuilt phrase. Desktop: Settings > Account (`src/gui/pages/settings/recovery.rs`, `recovery_net.rs`); website: /recovery (`web/pages/recovery-app.js`, `web/shared/recovery.js`). API in `src/relay/api_v2_recovery.rs`: `GET /api/v2/recovery/setup/{account}`, `POST .../withdraw`, `POST .../ask`, `GET .../ask/{code}`, `GET .../asks`, `POST .../answer`, `POST .../close`, `POST .../not-me`
- Key cards (built 2026-10-22, docs/design/key-cards.md): each person's Kyber768 key signed by their own Dilithium3 identity, sent with every sign-in (`identify.key_card`), kept one per person (`key_cards`), served with `key_card_request`/`key_cards` and `GET /api/key-card/{key}`, passed between linked servers as `key_card_gossip`. Every seal to a person on both apps uses only a key from a card the app checked and pinned; a newer card with another key is a change shown in the conversation with "Accept the new key", and nothing is sealed to them until it is accepted. Card: `crates/humanity-protocol/src/key_card.rs`, `web/shared/key-card.js`; relay: `src/relay/handlers/key_cards.rs`, `src/relay/storage/key_cards.rs`; desktop: `src/engine/key_cards.rs`, `src/net/key_pins.rs`, `src/gui/pages/chat/key_change.rs`; website: `web/chat/chat-key-cards.js` (pins in `chat-dm-store.js`)

### Federation v2
Generic signed-object gossip + per-issuer continuous trust + dispute objects + multi-hop with cycle-breaking via dedup.
- Handler: `src/relay/handlers/federation.rs` (`SignedObjectGossip`, `gossip_signed_object`)
- Storage: `src/relay/storage/issuer_trust.rs`
- Wire format: `RelayMessage::SignedObjectGossip` in `src/relay/relay.rs`

---

## Communication

### Chat (Text Messaging)
Real-time text chat with channels, threads, and message history.
- Web: `web/chat/app.js`, `web/chat/chat-messages.js`
- **An organisation's chat (2026-12-14, organisations rung 3g):** a row per organisation in the Groups list
  (`web/chat/chat-orgs.js`), its conversation under `org:<id>`, sealed to each member, never a server room;
  see Organisations.
- Server: `src/relay/relay.rs` (WebSocket routing), `src/relay/storage/messages.rs`
- **A channel read back to its first post (2026-12-18, BUG-552):** scrolled to the top of a room, the
  desktop app and the website read the page before (a hundred lines), draw it above and keep the
  reader's place, until the top says this is the start of the channel; it says so while a page is on
  its way, and when one could not be read, with Try again. The visitor's read view has Show older
  messages. The relay's `before` page and `older` cursor (`Storage::load_channel_page`,
  docs/design/chat-access.md section 8); `src/gui/pages/chat/room_history.rs` `read_back`,
  `web/chat/chat-room-history.js` `roomReadBack`, `web/chat/read.js` `loadOlder`.
- **A room that could not be read says why (website, 2026-12-20, BUG-590):** when the newest messages of
  a room do not come, the top of the room says so instead of showing an empty room. After "too many
  requests" it says how long the wait is and reads the room again by itself; after anything else it
  offers Try again. Switching rooms quickly shows the room opened last, with only its messages and
  pins, and a post copied from a linked server stands under that server's name. `web/chat/app.js`
  `loadHistory` and `loadRoomReads`, `web/chat/chat-room-history.js`; test
  `scripts/tests/room-read-back-web.test.js`.
- **Who can read and who can post (2026-11-02, docs/design/chat-access.md):** each channel has a
  read level (Anyone, Members, Verified) and a post level (Members, Verified, Moderators and admins),
  enforced by the relay (`src/relay/chat_access.rs`, rules shared in
  `crates/humanity-protocol/src/chat_access.rs`, web twin `web/shared/chat-access.js`): history,
  pins and reactions of a channel not open to Anyone only through a member's signed POST, the
  socket's lines only to those who may read them, one link and no attachment below Verified,
  @everyone and @here for moderators and admins, only Anyone channels federated. A visitor reads an
  Anyone channel's posts since it opened, names only. Set in Server Settings > Channels (desktop)
  and the Server settings page's Channels panel (web, registry `channels.access`); the line above the box
  you type in and a badge beside each channel's name say who can read and post, in both apps; an
  unverified poster's links are drawn as plain words. The website's read-only view for a visitor
  without a name: `/chat/read` (`web/chat/read.html`).
- **The channels every server has (2026-11-02, docs/design/chat-channels.md):** #general renamed
  #global (`humanity_protocol::chat_access::MAIN_CHANNEL`; the live servers' history, reactions,
  pins, threads and search index moved by the relay's upgrade, `storage/channels.rs`
  `move_channel_on`), #feedback (anyone reads, people with a name post, federated), #announcements
  and #local, made from one data file (`data/server/default_channels.json`, compiled into the relay,
  `src/relay/default_channels.rs`). #local is an ordinary row under its server in both apps; a
  server's name folds its rooms; a room that is gone lands the app in #global. `just feedback`
  prints the newest #feedback lines from united-humanity.us (`scripts/feedback.js`).
- **One room row for every server (2026-11-03, BUG-242, docs/design/chat-channels.md section 6):**
  the desktop draws a room under the active server and under every other one with one drawer,
  `src/gui/pages/chat/channel_row.rs` `draw_room_row`: the voice column (mic or speaker, or empty),
  `# name` and its level badge, eye and node-graph, then the unread dot and the muted mark at fixed
  places on the right; a line of the body text tall. The website's rooms keep the same voice column
  (`web/chat/chat-ui.js` `.ch-voice-slot`).
- **Links to chat channels (2026-11-03, docs/design/chat-channels.md section 7):** `https://<server>/chat#<channel>`
  opens that channel (its id, else its shown name, any case; `web/shared/chat-links.js` and
  `src/gui/pages/chat/channel_link.rs`, one fixture). The website's address always shows the channel
  open (a DM, a group or the scratch pad never), an edited address switches channel, and a link in a
  message to this server's chat opens in place. A visitor's link keeps its channel to `/chat/read`,
  which opens it or says it is for members (or verified people) or not there (the relay's 401 or
  404). Copy link on every room's right-click and in the channel header, in both apps, copies the
  room's address on its own server. The desktop opens a link to its own or a saved server's
  channel in the app instead of the browser. With no link and nothing saved, every entry point
  lands on #global.
- **How much of a message the DM list shows (2026-11-03, desktop):** Names only, Name and one line
  (the default) or Name and two lines, in Settings > Privacy and the DMs header's cog; the levels are
  data (`data/gui/dm_preview.json`), the choice is `config.json` `dm_preview_lines`
  (`src/gui/pages/chat/dm_rows.rs`). The website's DM list shows names only.
- **Is my line posted? (2026-10-24):** my own room line reads "Sending...", then is posted, or
  "Not sent" with why (too long for my limit, too fast, a new account's wait) and Edit and send
  again; "Not confirmed by the server yet" after 20 s. The relay names each refusal to its sender
  (`chat_refused`, `src/relay/handlers/chat_gate.rs`, the checks a line meets). Web
  `web/chat/app.js` `markLineSending`; desktop `src/gui/pages/chat/line_limit.rs`.
- **Chat that respects prepaid data (2026-11-30, `docs/design/chat-data-saving.md`):** pictures go
  at phone size (longest side 1600, JPEG quality 80, hidden details gone, "Send the original" to
  send it as picked); "Pictures on mobile data: Load them / Tap to load" (default Tap: on a metered
  connection each picture shows its name, size and Load); a quiet sent mark on each message of
  mine the server has (a DM's `dm_put_ok`, a room line's echo); an outbox: a message written
  offline reads "Waiting to send" and goes when the connection returns, in order, once (a DM kept
  only sealed, across restarts; a room line in memory). Desktop `src/gui/pages/chat/attach_shrink.rs`,
  `attach_mobile_data.rs`, `outbox.rs`; web `web/chat/chat-data-saving.js`, `chat-outbox.js`.
- **Voice messages (2026-12-08, `docs/design/voice-messages.md`; the village pilot's C4):** in a
  direct message or a group, hold Voice to record and let go to send, slide away to cancel, or tap
  once to record without holding (Send and Cancel; Enter or Space on the button too); the length of
  the longest, a level meter, and "too short", "too big", "no microphone" and "waiting for the file
  before it" in words. ONE format both apps record and play, Ogg Opus (mono, 12 kbit/s "Smaller" or
  16 kbit/s "Clearer", Settings > Files in messages; about 95 or 125 KB a minute), sealed exactly as
  any private file (the marker carries `"voice":{"ms":N}`). The player row: Play or Pause, a bar to
  jump along, the length, the sender; nothing fetched until Play. The `voice_message` row in "Who
  can reach me" (default Friends), held by the relay (the `dm_put`'s flag) and by the recipient's
  app. On a phone the microphone card asks first. No transcription, nothing that needs a model. The
  rules are data (`data/chat/voice_messages.json`). Desktop `src/net/ogg_opus.rs`,
  `src/net/voice_note.rs`, `src/gui/pages/chat/voice_note.rs`, `attach_send.rs` `run_voice`; relay
  `src/relay/handlers/reach.rs` (`Kind::VoiceMessage`); web `web/shared/ogg-opus.js`,
  `web/chat/chat-voice-notes.js`. Format scan:
  `docs/reference/research/2026-12-08-voice-message-encoding/`.
- **Times in this computer's time or UTC (2026-10-24):** Settings > Timestamp format (five, from
  17:42 to milliseconds) and Time zone (this computer's time, the default, or UTC) in both apps,
  under the same config strings and words. The offset comes from the system for each time shown,
  daylight saving included (Windows `SystemTimeToTzSpecificLocalTime`, `localtime_r` elsewhere; no
  time library). In UTC a time says so; the expanded pill names its offset ("(UTC-07:00)"). Desktop
  `src/gui/pages/chat/timestamps.rs` (also the Files page's dates); web `web/chat/view/timestampPill.js`
  `formatStamp`, `web/pages/settings.html` Chat > Messages.
- **The profile bio's limit shows the same way (2026-10-24):** in both apps the bio is a soft limit:
  what is past the server's 280 characters shows in red on dark red with its count, and Save says to
  shorten it, where `char_limit` / `maxlength` (and the website's save, a second time) cut a
  longer paste without a word. The universal widget: `src/gui/widgets/over_limit.rs`, web
  `web/shared/over-limit.js` and `.css`.
- **Characters past the limit in red on dark red (2026-10-24):** both message boxes colour every
  character past my line limit (theme tokens `danger` on `danger_bg`), with a "312 / 280"
  counter near it, in rooms only (a DM, a group and the scratch pad are not measured). The limit
  is the relay's own word: `my_limits` on sign-in and whenever my role or its definition changes
  (`src/relay/handlers/broadcast.rs` `send_line_limit`), kept per server on the desktop. Web
  `web/chat/chat-ui.js` `showOverLimit`; desktop `line_limit.rs` `layouter`.
- **A channel's own longest line (GitHub #85, 2026-12-21):** a room may take longer lines than a
  person's role allows, for everyone posting there: #feedback takes 10,000 characters, so a
  first-time visitor can send several paragraphs of feedback. Server Settings > Channels' Longest
  line column in both apps (registry `channels.length`); the composers count against the room's own
  limit there. `docs/design/chat-channels.md` section 3.

- **Your name on a server, seen and changed (GitHub #87 and #89, 2026-12-21):** the server holds the
  name and tells every app of yours (`my_name`), so a device with an old name saved undoes nothing.
  In a room the empty message box says it ("Post as Ada in #general") in both apps, and the
  website's account button at the top of Chat shows it. Settings > Account changes it at once in
  both apps, and so does `/nick NAME` typed in a room: letters of any one alphabet, digits, `-`
  and `_`, up to 24, a space becoming a dash; up to five changes a day. The old name stays yours, your old messages show the new
  one, and a name somebody else has is refused with the reason and nothing changed. The desktop asks
  every server it is on and shows each one's answer. Relay `src/relay/handlers/names.rs`,
  `src/relay/storage/names.rs`; desktop `src/gui/pages/own_name.rs`; web `web/chat/chat-my-name.js`,
  `web/pages/settings-account.js`. `docs/design/accounts-on-a-server.md` 2.7.
- **Names in any alphabet (2026-12-22):** a name may be written in Chinese, Arabic, Hindi, Russian or any
  other script, in one alphabet at a time (Japanese kanji with kana and the like count as one), so 小明,
  محمد and Ада are names as Ada is. A name that could be taken for one somebody else has here is refused,
  saying whose (a Cyrillic "Соре" beside "Cope", "B0b" beside "Bob", and by an accent "José" beside
  "Jose"; two people who held such names already keep them), and so is the app's or the
  server's own name in any language it speaks. Capitals are matched in every alphabet, wherever a person
  is found by name. An `@name` is read one way by both apps, the server's push messages included, which
  never reached anyone with a `-` in their name before, and works beside words written with no spaces
  ("@小明你好"). In the game a character keeps its own name unless it passes for somebody else's. One rule,
  `crates/humanity-protocol/src/names.rs`, its website twin `web/shared/names.js`, one table of cases
  `scripts/tests/fixtures/names-v1.json`. `docs/design/names.md`.
- **Typed commands, one list (GitHub #91, 2026-12-21):** `data/chat_commands.json` holds every command
  once, and the desktop's help window, the website's help window, Settings and quick actions, and the
  server's `/help` are all drawn from it. In a room a command goes to the server, which answers you
  alone, and no message is drawn; one that does not exist is not sent; in a direct message, a group or
  an organisation's chat a command is stopped and stays in the box. `/help` opens the help
  window anywhere. A path (`/home/me`) is words.
  `crates/humanity-core/src/chat_commands.rs`, `src/gui/pages/chat/typed_commands.rs`,
  `web/shared/chat-commands.js`; a test compares the list with what the relay answers.
- **Replace Identity on the website (GitHub #88, 2026-12-21):** Settings > Account, the desktop's
  "Generate New Identity": a warning, the current recovery phrase one press away and a five-second hold
  first, then a new key and its recovery phrase. The same place shows this account's public key.

### Direct Messages (E2E Encrypted)
Private 1-on-1 conversations encrypted with pure Kyber768 / ML-KEM-768 →
BLAKE3-KDF → AES-256-GCM in the sealed-sender v2 envelope (the sender is inside
the seal, signed with Dilithium3; one copy to the recipient's mailbox, one to
the sender's own; the relay stores opaque ciphertext only). The old ECDH P-256
path was deleted (web v0.263.4, native v0.264.0); the algorithms are in the
canonical table, `docs/reference/cryptography.md`.
- Web: `web/chat/chat-dms.js`, `web/chat/crypto.js` (`pqBuildDmPuts`/`pqOpenDmEnvelope`), `web/chat/pq.js` (`pqDmSeal`/`pqDmOpen`)
- Native: `src/net/dm_pq.rs`
- Server: `src/relay/storage/dms.rs` (zero-knowledge, never decrypts)
- Conformance (2026-11-29, rung 0 of `docs/design/dm-forward-secrecy.md`): the envelope pinned byte
  for byte on both apps from fixed randomness, `scripts/tests/fixtures/dm-v2-kat.json`
  (`src/net/dm_pq_kat_tests.rs`, `scripts/tests/dm-v2-kat.test.js`), beside the cross tests that
  open each app's envelope in the other (`dm-envelope-v2.json`)
- Forward secrecy, building (DM sessions v3, `docs/design/dm-forward-secrecy.md`): the key schedule
  (2026-11-29, rung 2 increment 1, NOT wired: DMs are still v2) in `crates/humanity-dm/src/key_schedule.rs`,
  vectors `scripts/tests/fixtures/dm-v3/key-schedule-v1.json`, rebuilt independently by
  `scripts/tests/dm3-key-schedule.test.js`

### Voice Channels
Group voice chat rooms with join/leave sounds. Voice is per-channel: the voice
room IS the text channel, keyed by the channel's own string id (the relay
validates the channel's `voice_enabled` flag, not a separate voice_channels
table), so clicking a channel's mic joins THAT channel. Web and native join by
the same channel id and are interoperable.
- Web: `web/chat/chat-voice-rooms.js` (the 2,663-line `web/chat/chat-voice.js` (removed) went in v0.705.1)
- Server: `src/relay/handlers/msg_handlers.rs` (voice_room join/leave + roster), `src/relay/handlers/broadcast.rs` (voice_room_signal relay)

**P2P group voice** (native, v0.642.0): native's group-channel voice icon was
previously a `// TODO` no-op. Now wired to the same `voice_room` protocol,
using the group channel's synthetic `"group:<id>"` id as the room_id. The
relay's join handler special-cases this prefix and gates it on real GROUP
MEMBERSHIP (`Storage::is_group_member`) rather than the `channels` table's
`voice_enabled` flag (which has no row for a group room at all) -- verified
live against a local relay: a member joins silently, a non-member gets
"You are not a member of this group." **Known follow-up**: group voice rooms
don't yet appear in the `voice_channel_list` broadcast
(`build_voice_channel_list_msg`, `src/relay/handlers/broadcast.rs`, only
enumerates the `channels` table) -- join/leave and the underlying
`VoiceRoomSignal` audio signaling both work correctly (your own client's
`voice_joined` state and the existing-participant dial-in both work), but the
roster list won't show OTHER participants in a group voice room yet. Real
fix: extend that function to also report ad-hoc `state.voice_rooms` entries
with no backing `channels` row.

### Native Voice (Live Audio, Pure-Rust)
Full live voice on the desktop app: captures mic → DSP → Opus encode → sends to
each connected peer; receives peers' Opus → per-peer decode → mix → playback.
Native↔web is audible both ways. Pure-Rust stack (no C toolchain): cpal (WASAPI)
capture/playback, unsafe-libopus encode/decode, rtrb ring buffers, str0m WebRTC
media. Mic test loopback with a live level meter accepts any device sample
format (i16/u16/f32) and any rate (streaming linear resampler to/from 48 kHz).
Input stack (call audio rung 1, 2026-12-02): ECHO CANCELLING on the desktop
(WebRTC's AEC3 through the pure-Rust `sonora` crate, no AI, on by default, a
Settings toggle; the far-end reference is the call mix handed to the speaker and
the delay comes from the speaker ring's fill plus cpal's stream timestamps; Android
uses the phone's own canceller instead); then the noise FILTER, each choice
labelled "No AI" or "AI": Off / Light (85 Hz biquad high-pass + noise gate) /
Standard noise removal (WebRTC's Wiener-filter suppressor + high-pass via sonora,
no AI, the default) / RNNoise (the one AI choice, the pure-Rust nnnoiseless
crate, built in, never the default); then mic gain 0–200% (clip-protected,
applied after the cleaner); TRANSMIT modes Open mic / Push-to-talk /
Voice-activated / Push-to-mute (bindable push key via raw winit input + VAD
threshold). Defaults: Standard noise removal (Light on Android) + echo
cancelling + Push-to-talk on CapsLock. LOSS REPAIR (call audio rung 2,
2026-12-03, no AI, no new crate): the encoder sends Opus in-band FEC with an
expected loss of 10 % (`EXPECTED_LOSS_PERCENT`; DTX off); `VoiceFrame` carries
each packet's RTP sequence number and media time; per peer a `PeerReceiver`
follows the numbering (wrap-safe) and fills a lost packet from the next packet's
FEC copy, a longer hole or a packet not arriving in time with Opus concealment
(at most 5 frames, about 100 ms; a longer hole stays silent and the decoder
restarts), and drops late or repeated packets. Browsers send FEC by default, so
web-to-app calls are repaired too. One log line per session counts what was
repaired. The Opus crate is built from `vendor/unsafe-libopus/` (the published
0.2.0 concealed SILK and hybrid frames at full scale; `vendor/README.md`). Plan
and measurements:
`docs/reference/research/2026-12-02-call-audio-quality/README.md`. WebRTC audio
is strictly opt-in (a connection only negotiates an audio m-line when asked), so
the P2P data mesh is unchanged. The voice-room JOIN registers with the relay
(`{type:voice_room, action:join, room_id}`) and signaling rides the web's
`voice_room_signal` protocol (newcomer-offers / incumbents-wait glare rule).
- Native: `src/net/voice.rs` (capture/DSP/encode/decode/mix/playback, `run_voice_session`), `src/net/webrtc.rs` (str0m bidirectional Opus media + voice signaling), `src/gui/pages/settings.rs` (`draw_audio_content` mic test + input controls), `src/lib.rs` (winit push-key input + signaling routing)
- Config: `src/config.rs` (`voice_filter_mode`, `voice_echo_cancel`, `voice_transmit_mode`, mic gain / VAD threshold persisted to `AppConfig`, the push key is the keymap's `push_to_talk` in the key files; the `VoiceFilterMode` + `VoiceTransmitMode` enums live in `src/net/voice.rs`)
- Server: `src/relay/handlers/msg_handlers.rs` (per-channel voice_room, `VoiceChannelData.id` is a String channel id), `src/relay/handlers/broadcast.rs` (voice_room_signal relay)

### Voice/Video Calls
1-on-1 WebRTC calls with camera support.
- Web: `web/chat/chat-voice-calls.js`, `web/chat/chat-voice-webrtc.js`
- **Checked against a real browser (2026-11-07):** `just verify-browser-webrtc` runs the website's own
  call and file scripts in a headless Chromium against the desktop app's own `WebrtcManager` and
  `FileLink`, through the relay's own forwarder on 127.0.0.1: a call each way (sound measured at both
  ends) and a file each way (the far end's bytes checked). Run before a release that touched WebRTC
  or anything under it. Test: `src/gui/crossing_tests/webrtc_browser.rs`; browser: `scripts/browser-webrtc.js`,
  `scripts/browser-webrtc/`; how-to: `docs/ai/builds.md`, "The check against a real browser".

### Screen Sharing / Streaming
Share your screen or stream to a channel. Go Live (the Studio) and these older messages ask the
same two settings, both on until an admin turns one off: the server-wide switch
(`video_streaming_enabled`) and each role's `can_stream` (2026-12-23, BUG-702). No app sends
the older messages any more. Verified end-to-end
live against a local relay (2026-07-01 overnight-loop priority #2 sweep):
start/stop, viewer join/leave, and stream chat send + persistence all work
correctly. Found and fixed a real bug in the process (v0.645.0): the
persisted `viewer_peak` was fed the LIVE viewer count at leave/stop time,
which is only ever highest right at a join and decreases from there -- by
the time a stream actually ends (viewers have often already left), the
recorded peak was frequently 0 or far below the true maximum. `ActiveStream`
now tracks a `peak_viewers` high-water mark, updated on every join, used
instead of the live count when persisting. 4 regression tests
(`src/relay/handlers/msg_handlers.rs::stream_tests`), proven to actually
catch the bug via a revert-and-retest.
- Web: `web/chat/chat-voice-streaming.js`
- Server: `src/relay/storage/streams.rs`, `src/relay/handlers/msg_handlers.rs` (`handle_stream_start/stop/viewer_join/viewer_leave/chat`)

### Video Player Core (native, in-world screens rung 5, 2026-09-16)
A purpose-built player core, no VLC and no ffmpeg at runtime: opens a
WebM/Matroska file, or an MP4 holding AV1 (since 2026-11-03, BUG-228; any other format is
decoded as it plays by the machine's own ffmpeg, nothing converted ahead or kept, since 2026-11-13: `src/media/stream.rs`), decodes AV1 video to RGBA frames and Opus audio to PCM
on background threads, keeps a monotonic audio-led playback clock, and offers
play / pause / seek-to-start / poll-the-due-frame. Refuses any other codec by
name (H.264, H.265, AAC, VP8/VP9 and Vorbis are not decoded; other formats
are decoded by the machine's own ffmpeg as they play). The display is the in-world screen surface
(next entry). Measured on the dev
machine in release mode, RGBA conversion included: 1080p AV1 decodes at
28 fps on one thread and 69 fps with rav1d's threads (the fixture, 320x180,
at 1154 and 1802 fps). Design, licence audit and numbers:
`docs/design/media-player.md`.
- Native: `src/media/mod.rs` (`VideoPlayer`, clock, bounded frame queue, decode thread, `attach_audio_with` + `AudioAttach` (looping, the initial mix), `set_audio_mix`, `audio_position_s`, `audio_state`), `src/media/video.rs` (`Av1Decoder` over rav1d, YUV to RGBA), `src/media/audio.rs` (`OpusTrack`, a kira streaming `Decoder`), `crates/humanity-core/src/audio/mod.rs` (`play_stream` at an absolute amplitude and pan, `master_volume`, `sfx_volume`)
- Data: `tests/fixtures/media/*.webm` and `sliding-bar-av1-*.mp4` (synthetic fixtures from `scripts/make-media-fixtures.sh`)
- Tests: `src/media/tests.rs` (demux, decode, pixels, samples, clock, seek, thread join, ignored fps benchmark; AV1 in MP4 with Opus and with AAC, plain words), `src/media/mp4_tests.rs` (the MP4 reader)

**AV1 in an MP4 plays through our own decoder (2026-11-03, BUG-228).** The form video sites hand
AV1 out in. `src/media/mp4.rs` reads the MP4 container through `mp4-atom` (MIT OR Apache-2.0),
every box decoded to a type, and builds each track's sample list itself, every count checked
against the file's length (a stranger's file cannot make it allocate without limit); fragmented
MP4 too. AV1 goes to rav1d, Opus to our decoder (its priming cut where the edit list says), AAC and
any other sound to the computer's own decoder (`system::probe_sound`, then `SystemAudio`), or the
picture plays silent and says so. A file nothing plays is named in plain words, its container and
codecs ("an MP4 file with H.265 video and AAC sound", `media::kind::FileKind`,
`MediaError::Unplayable`), never a reader's own message. The legal reading:
`docs/reference/findings/2026-11-03-mp4-container.md`.

### Video on in-world screens (native, in-world screens rung 5 integration, 2026-09-16)
"Movies on displays": a placed screen whose source is `video:<path>` plays a
WebM clip through the player above, on loop, with its sound placed in the
world at the screen, and a click on the screen toggles pause. The path is
resolved against the data dir then the repo root (the GLB model rule); the
player opens on the screen's first frame (a screen nobody looks at spawns no
decode thread); each framed tick takes the frame the player's own clock says
is due and writes it into the surface at the clip's native size, letterboxed
to the display's aspect over black bars, never stretched. The sound is the
clip's Opus track through kira as a looping stream, volume from distance
(the same 50 m linear law as one-shot spatial sounds) and stereo pan from
the screen's bearing, updated every frame for every video screen whether or
not it is on screen, under the master and sfx sliders. Paused shows a
one-line "Paused at X s of Y s" page and resumes on the kept last frame; a
missing file or an unsupported codec shows an error page naming the path
and the codec. Removing the screen stops and joins the decoder and stops the
sound. New seam on the provider trait: `ScreenWorld` + `world_update`, the
per-frame world context (screen centre, listener, audio manager); provider
`status()` fields now really do merge into `debug/screen_done.json`. Not in
this rung: synchronised playback between players (needs the relay clock), a
seek bar, subtitles, a file picker, true 3D spatial audio (no kira spatial
scene in the engine yet). Design: `docs/design/in-world-screens.md`, "Video
sources". Proven to fail (2026-09-16): two of the tests earned it on real
bugs during the build (the compose test caught the previous frame's pixels
showing through the bars when two layouts shared a canvas size, since the
bars were painted only on reallocation; the loop test caught the frame
taken just before a wrap being stamped with the next loop's number, since
the wrap check ran after the poll), and two on staged breaks: with
`on_button` toggling on release too the pause test failed at "a release
must not toggle back", and with the error page reduced to the bare word
"error" both error-page tests failed at "the page must name the path" and
"the page names the codec", each quoting the text read back from the drawn
shapes.
**A video disc in the drive (2026-09-18).** Press Open, pick the disc from the picker's quick row ("Disc (F:)", shown only while a disc is in), and press **Play disc**: the folder goes to `src/media/dvd.rs`, which finds `VIDEO_TS`, picks the main title (the biggest title set, `_0` menu excluded, parts in order) and hands the whole title to ffmpeg as ONE film through its `concat:` protocol, decoded as it plays like any other file ffmpeg plays (nothing converted ahead or kept, since 2026-11-13). A COPY-PROTECTED commercial disc does not play and never will: HumanityOS does not break disc protection, so a disc whose packets are marked scrambled, or whose files cannot be read, gets one plain sentence saying so (and a disc conversion that fails later gets the same sentence), never a black screen or a bare decoder error. A `.iso` is refused with what to do instead. What plays: a disc you burned, a camcorder disc, an unprotected video disc, or the video files on a data disc.
- Native: `src/engine/screens/video.rs` (`VideoProvider`, `resolve_media_path`, `letterbox_layout`, `compose_letterbox`, `audio_placement`), `src/media/dvd.rs` (`find_video_ts`, `main_title`, `disc_read`, `begin_disc_ingest`, `disc_roots`), `src/media/ffmpeg.rs` (`concat_input`, `begin_ingest`), `src/media/stream.rs` (`StreamSource`, `PipeAudio`), `src/gui/widgets/file_browser.rs` (`folder_offer`, disc drives in `quick_roots`), `src/engine/screens.rs` (`provider_for` arm, `world_update` loop in `frame_surfaces`), `src/gui/screen_surface.rs` (`ScreenWorld`, `ScreenProvider::world_update`, `ScreenSurface::world_update`), `src/engine/ipc.rs` (provider status merge)
- Web: none by design (the screens live inside the native 3D world).
- Data: `data/media/demo_colour_bar.webm` + `data/media/README.md` (provenance), `data/machines/home.ron` (`wall_screen_5` in the workshop, `video:media/demo_colour_bar.webm`), `data/media/ingest.json` (the picker's extensions, now with the disc ones: vob, m2v, vro; never iso), `tests/fixtures/media/VIDEO_TS/` (a synthetic unencrypted disc, `scripts/make-media-fixtures.sh`)
- Tests: `src/engine/screens/video.rs` (scheme, path rule, pause toggle, error pages read back from the drawn text, frames + loop over the shipped clip, letterbox layout and compose, placement law; after the 2026-09-17 review: mix composition and epsilon gate, the sound link attaches once at the first mix, the stream starts at the placed mix not full volume, the attach waits for both the player and a device, a playing clip drops queued input, a clip paused on its last frame does not rewind, notices lay out at the def's px, the demo clip is byte-identical to the fixture; plus an ignored device test of the real attach), `src/gui/screen_surface.rs` (the event drop empties the queue and the next run sees none), `src/media/tests.rs` (the ignored looping-audio device test: the loop region wraps and the sound stays playing through two passes, with a one-shot control that stops)

### Reactions
Emoji reactions on messages.
- Web: `web/chat/chat-ui.js` (reaction picker)
- Server: `src/relay/storage/reactions.rs`

### Emoji pictures, hosted ourselves (2026-11-20)
Every emoji in the website's chat (messages, reactions, names) is drawn as a picture from our own
copy of OpenMoji's 4,495 colour SVGs (CC BY-SA 4.0, the operator's choice), so no visitor's browser
asks another site for one; Twemoji and its CDN pictures are gone. Joined sequences, skin tones,
flags, keycaps and tag flags match whether typed with or without U+FE0F; a sequence with no picture
shows its parts. The sets are data: a volunteer-drawn HumanityOS set will go ahead of OpenMoji,
replacing one emoji at a time. The desktop app (`docs/design/emoji.md`) draws the same pictures
since 2026-11-20 in chat message bodies, reaction pills and the reaction buttons (the quick row and
the ∞ panel, whose foot carries OpenMoji's credit as the website's does): the matcher (rung 1),
resvg rasterising each SVG at the line's pixel size into a texture kept in memory only and obeying
the "Turn off all reuse" switch (rung 2), pictures in a line of text (rung 3), and the pack shipped in
every download (rung 4). An emoji with no picture, or a build without the pack, is drawn by a font
(since 2026-12-05 the bundled OpenMoji Black, below). **The outline on a dark theme (2026-11-20):** a faint light edge round every emoji
picture so OpenMoji's black lines still show on dark grounds, a theme setting in both apps from one
source (`emoji_outline` and `emoji_outline_width` in `data/gui/theme.ron`, editable in Settings >
Appearance > Theme colors, "Emoji outline"; the website's `--emoji-outline` and
`--emoji-outline-width`, off in its light theme). The desktop draws it into each picture
(`src/gui/widgets/emoji/outline.rs`, no cost per frame, part of a kept picture's key); the website
applies the same three steps as an SVG filter (`emoji.js` `applyOutline`, `web/chat/base.css`).
**Drawn ahead, gradually (2026-11-20):** after start-up a worker draws the reaction panel's pictures
one at a time with a rest after each, and each frame uploads at most a few, so the ∞ panel's first
opening draws nothing on the frame (`src/gui/widgets/emoji/warm.rs`, called from
`engine::frame_ui_run`; budget and measurements in `docs/design/emoji.md`).
**Pictures in text boxes (2026-12-05, rung 5):** emoji typed into the desktop and phone app's text
boxes (the phone keyboard's included) show as the same pictures while typing: the chat composer, the
in-game chat, editing a message, names (yours, a character's, a channel's, a server's, an
organisation's), notes, tasks, events, proposals, listings, reviews, trade notes, file titles and
descriptions, the profile's fields, bug reports and the AI chat. The box's text, cursor, selection,
typing, Undo, Copy and Cut are unchanged; password boxes never use it. Names drawn in the chat's
sidebar (rooms, conversations, groups, servers, voice rooms' people) and a reply's quote show
pictures too. `src/gui/widgets/emoji/text_box.rs` (`one_line`, `lines`, `in_font`, `layout`, `show`,
`show_sized`, `paint`) and `inline::text` (`painter.text` with pictures); the list of boxes and why
the others are left plain in `docs/design/emoji.md` rung 5.
**No emoji is a box (2026-12-05):** the desktop and phone app compile in OpenMoji Black, OpenMoji's
one-colour font of the same drawings (`data/fonts/OpenMoji-black-glyf.ttf`, its licence file beside
it), after egui's own faces and before the system fonts (`src/gui/fonts/mod.rs`). An emoji typed in its
text look (U+26F0, U+270D and 72 more), or any emoji while the pictures are missing, draws as its
line drawing instead of an empty box, on Android too, whose own emoji font egui cannot read.
`docs/reference/findings/2026-12-05-emoji-fallback-font.md`.
Tests: `src/gui/widgets/emoji/text_box_tests.rs`, `pages/chat/emoji_tests.rs`
`the_composer_draws_typed_emoji_as_pictures`, the `chat_emoji` snapshot's draft.
**Names in labels, and marks drawn as nothing (2026-12-05):** names the app draws as labels show
their emoji as the same pictures: the chat's member and friends lists, a person's profile card,
call and report dialogs, group and server menus, the in-game chat's room switcher and names, the
bottom strip's conversation, organisations and their members, blocked and reported people, banned
and muted people, the market directory's providers, the stream chat. `src/gui/widgets/emoji/label.rs`
(`Label`, `label`, `selectable_label`: egui's label and selectable label, same options and sense;
a shortened name cuts before a whole emoji and keeps its "…"). U+FE0E, a U+FE0F outside a picture
and stray flag tags take no room and draw nothing wherever text goes through `inline::layout`
(`inline::drawn_as_nothing`), with or without the pack, so the phone shows no empty box after a
character typed with its text look; the text keeps them (cursor, Copy). What is wired and what is
left plain: `docs/design/emoji.md` "Names in labels". Tests: `src/gui/widgets/emoji/label_tests.rs`,
`text_box_tests.rs` `a_selector_in_a_box_draws_nothing_and_the_cursor_counts_it`,
`pages/chat/emoji_tests.rs` `the_member_list_draws_pictures_and_what_fifty_cost`.
- Web: `web/shared/emoji.js` (`window.hosEmoji.parse`, `applyOutline`), loaded by `web/chat/index.html`
- Native (2026-11-20): `src/gui/widgets/emoji/mod.rs` (the matcher, `pieces`, `EmojiIndex`),
  `src/gui/widgets/emoji/inline.rs` (placeholders and pictures: `EmojiPictures`, `install`, `layout`,
  `paint`), `src/gui/widgets/emoji/props.rs` (Unicode's emoji properties, generated by
  `scripts/gen-emoji-props.js` from Node's Unicode 17.0); used by `widgets::row::message_row` and
  `pages::chat` `paint_timestamp_pill` / `compute_pill_width`; `src/gui/widgets/emoji/pack.rs`
  (rung 2: `rasterise`, `PackPictures`, `install_pack`, called by `gui::install_fonts` for every
  egui context, a watcher of `assets/emoji/`), `src/gui/widgets/emoji/button.rs` (the reaction
  button and `credit`, used by `pages::chat::rows`). Rung 2's choice:
  `docs/reference/findings/2026-11-20-svg-rasteriser.md` (resvg 0.50, 14 crates; 0.51 since 2026-12-07 adds filtra's four, Apache-2.0 OR MIT)
- Data: `assets/emoji/openmoji/` (+ `LICENSE.md`, `SOURCE.md`), `assets/emoji/sets.json`,
  `assets/emoji/index.json` (generated: `scripts/gen-emoji-index.js`); a new OpenMoji release:
  `scripts/vendor-openmoji.js` (checks every picture, `scripts/lib/emoji-pack.js`)
- Shipped: `assets/emoji` in `scripts/lib/release-files.js` `ROOTS` (the desktop and phone downloads)
- Credit: OpenMoji's requested attribution at the foot of the chat's ∞ reaction panel, on the website
  (`web/chat/view/pillPopup.js`) and the desktop (`widgets::emoji::button::credit`), words
  `emoji.credit`, 2026-11-20; resvg's notices in `THIRD-PARTY-NOTICES.txt`; `data/credits.ron` (`openmoji`),
  `LICENSES.md`, `LICENSING.md`, `CREDITS.md`; finding
  `docs/reference/findings/2026-11-20-openmoji.md`
- Tests: `scripts/tests/emoji-web.test.js` (cases shared with the desktop in
  `scripts/tests/fixtures/emoji-v1.json`); `src/gui/widgets/emoji/tests.rs` (the same fixture, Unicode
  17.0 emoji, pictures on their placeholders, wrapping, nothing changes without a picture),
  `src/gui/pages/chat/emoji_tests.rs` (reaction pills, Copy text, the ∞ panel's pictures and credit),
  `src/gui/widgets/emoji/pack_tests.rs` (drawn pixels in the file's colours, the whole pack draws, the
  reuse switch, a missing picture, the reaction button), `scripts/tests/emoji-props.test.js`
  (props.rs matches Node's Unicode data); GPU snapshot `just snapshot chat_emoji`

### Pins
Pin important messages to a channel.
- Server: `src/relay/storage/pins.rs`

### Message Search
Full-text search across channels.
- Server: `src/relay/api.rs` (`GET /api/search`)

Search inside private conversations, on the device only (2026-12-08, gap C12 of
`docs/design/mobile-pilot.md`). The chat's Search button opens one search (a dialog in the app, the
search bar on the website) with three choices: "This
conversation", "All my private conversations" (every direct message kept on this device, the scratch pad, and the
group that is open) and, in a room only, "This room, on its server" (the old server search, sent only
when its button is pressed). The private tabs read the device's own decrypted store (native
`src/net/dm_store.rs`, web `hosDmStore`) and send nothing: a test runs the search with every way
out made to throw, and a source scan holds that only the room button names the socket. Results show
the conversation, the sender, the time and the found words washed in the accent in their context
(native widget `src/gui/widgets/marked_text.rs`, web class `.hos-mark`); choosing one opens the
conversation scrolled to that message and outlines it for 2 seconds. Matching is a normalised
substring match on letter edges, the same in both apps (`crates/humanity-core/src/text_find.rs`,
`web/shared/text-find.js`, both held to `tests/fixtures/text-find-cases.json`): case and accents
ignored unless "Match accents exactly" is ticked, Thai, Chinese and Japanese found without spaces, a match
never splitting a letter from its marks, every word of the query required. A blocked person's words,
a file's address and key and a control message are never found; a file is found by its name. The
search runs a few milliseconds a frame (native) or a slice per timer turn (web) and keeps the newest
200 results; its results are reused only while the question and the store's version hold, and
never with "turn off all reuse" (Dev page, `HUMANITY_NO_REUSE=1`; web `humanity_no_reuse`). A locked
key is said, never searched. Native `src/gui/pages/chat/local_search.rs` and `search_dialog.rs`,
tests `local_search_tests.rs`; web `web/chat/chat-local-search.js`, tests
`scripts/tests/local-search-web.test.js` and `text-find-web.test.js`.

### File Upload
Upload images and files to chat (10MB limit).
- Server: `src/relay/api.rs` (`POST /api/upload`), `src/relay/storage/uploads.rs`

### Shared-File Library (v0.675)
Public library of real, useful files (3D-printable parts, models, designs) shared by
people on the server. Uploads sent with `share=1` are publicly listed via
`GET /api/uploads` (search + limit params) and EXEMPT from the per-user media FIFO,
so a shared .blend never vanishes because its uploader later posted chat photos.
Chat auto-shares only 3D/model formats (`.blend .stl .obj .gltf .glb`) -- attaching
one signals intent to publish; photos and other chat media stay unlisted/private.
Original filename is preserved for display (stored name is timestamp-mangled).
Removal (v0.709): signed `POST /api/uploads/delete` — the uploader can remove their
own file; an admin can remove any (Dilithium-signed "delete_upload" request).
- Server: `src/relay/api.rs` (`GET /api/uploads`, `share` query param on upload, `POST /api/uploads/delete`), `src/relay/storage/uploads.rs` (`list_shared_uploads`, `delete_shared_upload`, FIFO exemption + tests), schema `user_uploads` (+`shared`, `original_name`, `size_bytes`)
- Web: the Files page's shared place, `web/pages/files-shared.js` (browse/search/download; `web/pages/shared-files.html` (removed) 2026-10-20), `web/chat/chat-messages.js` (auto-share on attach)
- Native (v0.710): the Files page's "Shared files" place since 2026-10-19 (the developer's Files page's top half until then): list (auto-load + Refresh), Upload via the in-app file browser (share=1), Remove (own files, or any as admin), Put on the Files page; a file chosen shows in the middle as the chat shows a public file. `src/gui/pages/files/shared_files.rs`. Web: the Shared files place, `web/pages/files-shared.js` (the Shared Files page until then). Since 2026-11-03 its green twin "Your shared files" is the same place with only the rows shared with your key (`shared_files.rs` `draw_list_mine`, `rows_of`; web `createSharedPlace({ mine })`, ids `sfm-*`).

### Files Page, formerly the Media Page (relay 2026-10-11, native page increment 2 and round 2 2026-10-11)
**One Files page (2026-10-19).** The operator: "What do you think about changing the name of media
to files", then "What's the real difference between these two? Why would we not want to merge
them? ... If we just start at the root HumanityOS folder for file browsing then we automatically
have 'data' files and we even have mods at the top too", and "I'd rather sync the names now while
no one is using HOS". So the Media page and the developer's Files page are one page, Files, with
PLACES at the top of its left pane (`src/gui/pages/files/places.rs`; web `files-places.js`). **In the
launcher's red, green and blue since 2026-11-03** (operator: "R for private, B for servers";
docs/design/files-showcase.md, last section): RED "Private, on this computer" (the HumanityOS folder,
Your folders; desktop only, the website says so in one line), GREEN "What you share" (Yours on
<server>: the list with the person filter set to you, `files.rs` `list_filters`, no shelf or
filters; Your shared files), BLUE "What everyone shares" (the rest, below), each group's heading and
picked row in the launcher's `danger`, `success`, `info` (`places.rs` `Group::color`); every place has
its hint by key (`files.places.*`); stacked panes draw them a line per group
(`widgets::section_nav_wrapped`); the page still opens on Shared on <server>. Shared
on <server> (the Media list, item and details below), Shared files (the server's public library),
Admin (admins), the HumanityOS folder (`files/app_folder.rs`: the app's own folder, the one holding
data/, assets/ and mods/, or for a copy installed to the person's folder its data folder, never their own files (`app_folder_for`, 2026-10-20), as a tree read folder by folder; a text file read and edited in the
middle; Save keeps `<name>.bak` beside it and Put back the previous version restores it; the web's
is The server's data folder instead, the server's data/ through `/api/data-files`, for the server's admins only, BUG-206, `files-folder.js`) and Your folders (desktop
only). The words say Files: the heading "Files on {host}", Add to Files, Put on the Files page,
Remove from Files, "On the Files page since", "File space (MB)". The names followed: `GuiPage::Files`
(page id `files`), `src/gui/pages/files.rs` + `files/`, `FilesState`, the relay's
`src/relay/files*.rs` and `storage/files*.rs` with its `/api/files/*` routes (an item's own files at
`/api/files/item-files/*`; the data-file routes moved to `/api/data-files`), `/files/<id>` item
pages, `web/pages/files.html` + `files-*.js`, `data/files/` (kinds, labels, licences), config.json
`files_layout`, `files_folders`, `files_unfinished_uploads`. Not renamed: the SQLite tables and
columns (`media_items` and the rest, kept on the live server) and the JSON fields both apps and the
relay exchange, and the playback engine `src/media/`. `tests/terminology_lint.rs` fails on the old
action words as quoted text. The entries below keep the words they were written with; their file paths were brought up to the renamed files on 2026-12-16 (scripts/check-doc-paths.js).

**Library guides open in the Library; How this page works (desktop, 2026-10-20).** In the HumanityOS
folder, a file in `data/library/` that the Library catalogs (`app_folder::guide_of`, the slug worked
out by the one `loaders::library_slug_of_file`) gets "Open in the Library": a button in the details,
a line with a link over its text in the middle, and a double-click on it in the tree (the tree
widget's leaves now report `double_clicked`); all three go through `app_folder::open_in_library`,
which opens the Library page with that guide in its reader (`library::show_doc`; the operator chose
on 2026-10-19 to keep the Library a separate reading room and connect the two). Its text can still be
edited there. And the page's explanations are folded behind one small "How this page works" toggle by
the heading (`files/how.rs`, `widgets/how_it_works.rs`, closed until opened, config.json
`files_how_open`): the page's own line and each place's (Shared files', the HumanityOS folder's, Your
folders'), word for word; outside it stay Shared files' line beside Upload a file (they are public)
and the HumanityOS folder's caution beside the file. Snapshots `files_how`, `files_app_folder_guide`.
The website has the same fold on its Apps and Files pages since 2026-10-20 (`web/shared/how-it-works.js`
+ `.css`; localStorage `hos_apps_how_open`, `hos_files_how_open`; the toggle's words read from the Rust
by `scripts/tests/apps-web.test.js` and `files-web-places.test.js`).

**Website mirror (v0.1522.0):** `web/pages/files-panes.js` and `media-sound.js` give the website
the same three panes (side by side or stacked by the same rule, the split in localStorage
`humanity_media_layout`), edit in place with the coloured parts and border and the same
leave-with-changes questions (plus the browser's own before-unload), a sound's waveform from
decodeAudioData with seek and an AnalyserNode spectrum (nothing of a sound fetched before Play
here), and the Gallery; chat's framed item window holds the item and its details. Tests:
`scripts/tests/files-web-panes.test.js` (in `just rig-tests`).

**Three panes, edit in place, sounds with a waveform (desktop, 2026-10-19; design
`docs/design/files-showcase.md` "The three panes"):** the Media tab is a list, the item to fit and its
details, side by side on a wide window and stacked top, middle, bottom on a tall or narrow one
(`src/gui/pages/files/panes.rs`, the widget `src/gui/widgets/panes.rs`: resizable, the split and the
view kept in config.json `media_layout`, a double-click on a handle puts two panes back). Left
(`media/list.rs`): the uploads, the featured shelf, the filters (they wrap in a narrow pane:
`filters.rs` `wrap_before`) and every item as a row, the one shown highlighted, a file's row drawn
with its type (a song's note). Middle (`media/viewer.rs`): a picture fitted (a press or View full size
opens the viewer), a video in the shared player, a model's cover with View in 3D (the viewer fills the
pane), a sound's waveform and spectrum, any other file a large card with Download. Right
(`media/item_view.rs` `draw_details`): everything about the item and its buttons, the day it was put
on the page. Edit no longer opens a window: the right pane becomes the form (`media/edit.rs`
`draw_in_place`) in its red, green and blue parts with the nav bar's moving border round the pane,
Save and Cancel always at its foot; Save returns to the details once answered; Cancel, another item,
closing the window or leaving the page with changes ask first (`item_view::Discard`,
`draw_leave_question`). The Gallery (the old full-width tiles with their buttons) is the other view;
a press on a tile shows that item in the panes. A card in chat opens the same two parts in one
window over the chat (`item_view::draw_window`). Sounds: `src/gui/widgets/sound_view.rs` (fetch,
play through the mixer as a stream, Play, Pause, Start again, Mute, the time) and
`src/gui/widgets/waveform.rs` (the peaks and a 24-band spectrum read once on a worker by symphonia,
the decoders kira carries, in a fixed amount of memory; a press on the waveform goes there; nothing
read or decoded while it draws). A sound is any item whose own file the file-type list calls one
(`data/safety/file_risks.json`). Tests: `media/panes_tests.rs`, the widgets' own, the updated
`item_tests.rs` (`edit_is_in_place_and_opens_every_time`), fixture
`tests/fixtures/media/two-tones-440-then-2000.wav`. Snapshots: `media_three_pane`,
`media_three_pane_tall`, `media_sound`, `media_edit_in_place`, `media_item_window` (`media` is the
Gallery). The website's Media page is unchanged (still one column with its item window).

**3D model viewer (v0.1508.0, docs/design/model-viewer.md):** View in 3D on an item's .glb or .stl
files, both apps. Desktop `src/gui/model_view/` (loader with bounds checks and limits, camera, an egui
paint callback drawing PBR into its own MSAA picture; pipelines registered in `lib.rs`), web
`web/shared/model-view.js` (WebGL 2). Not shown where the protected setup hides the person's pictures
(web `media-item.js` `hiddenBy`, which also made the website's Media page follow the setup at all).

**Model inspector (2026-11-14, rung 1 of docs/design/model-inspector.md):** Inspect beside Close the
3D view, both apps: the report in plain words (wrong scale, pivot, a catalog box the fitted model does
not fit or lies across, collision shapes off the model, missing textures, an empty with no name, of no
convention, pointing the wrong way, tilted or the wrong size, a model the game will draw differently
from what you see), the node tree with every empty selectable, the origin's axes with up and front, each
empty's axes, the bounds, the catalog box and the collision shapes (physics.ron hulls and meshes named
as collision) drawn over the model. Conventions as data: `data/models/inspect_conventions.json`.
Desktop `src/gui/model_view/inspect.rs` (the inspection, the game's own fit pinned to
`fit_for_machine` by a test) and `inspect_view.rs` (overlay and panel); the HumanityOS folder now opens
`.glb`, `.gltf` (its outside files read from beside it, never above its folder) and `.stl` in the 3D
view (a `.gltf` keeps Read its text). Web `web/shared/model-inspect.js` with the Inspect mode in
`model-view.js`. Command line: `node scripts/inspect-model.js <file>` (the report as JSON) and
`--catalog` (every catalog row's box against its fitted model, and models referenced but missing).
Theme tokens `axis_x`, `axis_y`, `axis_z`, `inspect_bounds`, `inspect_box`, `inspect_collision`.

**Furniture boxes match their models (2026-11-15, the model inspector's rung 2 data half):** every
catalog row's box (`data/machines/*.ron`) is its fitted model's footprint at a real height, each row's
data comment saying where the size comes from (a queen bed's length, a wardrobe's hanger depth, a
dining chair's seat height). `MachineDef::model_yaw` turns a model inside its box (the bed's 270), read
by the fit and draw (`GltfCpuMesh::fit_for_machine`), the interaction anchors
(`PlacedMachine::anchor_yaw_deg`), the inspector on both apps and the command line. The catalog check
fails on a row off its model unless `data/models/catalog_fit_exceptions.json` lists it with a reason
(`every_catalog_box_fits_its_fitted_model`; `--catalog` exits 1). A piece whose model is in a download
pack not installed says so on its walk-up card, with the pack, its size and Settings > Graphics >
Furniture models (`model_packs.card_not_installed`). Wall-backed furniture stands against the room's
skirting, not into it (`furniture_fit_tests`, the skirting resolved as the trim bake resolves it), unless
its model clears it (`MachineDef::clears_skirting`, the desk on legs, held to the model's geometry by
`a_row_that_clears_the_skirting_has_room_for_it`).

**Round 5 (2026-10-12, v0.1491.0 to v0.1493.0; plan `docs/design/media-round-5-plan.md`):**
- Relay: an item edited in place, files and a cover added and removed (`src/relay/files_edit.rs`, signed, the edit over its JSON exactly as sent); members-only moves every file; removing an item removes them all; downloads and views counted once a person a UTC day (`src/relay/files_counts.rs`, X-Real-IP, a key for members-only); `/media/<id>` served by the relay with Open Graph tags (`src/relay/files_page.rs`, routed by nginx); a licence per item (`data/files/licences.json`, `src/relay/files_licences.rs`); a keep undone only by the same or a higher role.
- Native: "Media on {host}", Media and Admin tabs (the Media settings moved out of Server Settings, `media/admin.rs`), Sort, scroll paging, the shelf per category (`media/filters.rs`), the item's page (`media/item_view.rs`), Edit with the licence and its warnings, files and cover (`media/edit.rs`), counted downloads (`media/open.rs`), the hosting paragraph beside Add to Media; the server strip on the server pages (`src/gui/pages/server_strip.rs`, `GuiState::switch_to_server`).
- Web: "Media on {host}", the Admin tab, Sort, scroll paging, the shelf per category, `/media/<id>` addresses (`web/pages/files-app.js`); the server strip (`web/shared/server-strip.js`). The website's item page and editor (lane 2A) is next.
The pictures, videos, 3D models and files people on a server chose to show (design: `docs/design/files-showcase.md`). Nothing is on it unless its uploader put it there, nothing from a private conversation can be, and an item can be members only (only a file uploaded for Media; a file already public in a chat or Shared Files goes on as public only). Categories are the server's (admins set them, members suggest); content labels (Spoiler, Flashing lights, Graphic) hide an item until clicked; Picks (yours) and Featured (the admins'); its own storage budget, each person's share, and a meter with prune lists. Every write is Dilithium-signed with a purpose that names its target.
- Server: `src/relay/files.rs` (routes under `/api/media`, signed purposes, the members' file route `GET /api/media/file/{id}?token=`), `src/relay/storage/files.rs` (tables `media_items`, `media_categories`, `media_category_suggestions`, `media_picks`), `POST /api/upload?media=1`, server settings `media_visibility`, `media_budget_mb`, `media_per_person_mb`
- Native: the Media page beside Watch, `src/gui/pages/files.rs` (state for one server and one identity, jobs off the frame, `poll_upload` every frame from src/lib.rs, the page, a 409 to an action on a tile reloads and says so), `media/api.rs` (requests, signing, answers; every action names the item's file, `filename`; the members' file fetched with the token in an `X-Upload-Token` header; `/api/media/mine` for the share; `featured=1`; picks by signed POST and `picked_by_me`; Keep on the server), `media/tiles.rs` (filters, tiles, what a tile shows: protected setup, label, click-to-load for non-friends, too large to show in place, the picture; Kept badge; Pick, Remove, Feature, Keep, Report with the `media` context), `media/add.rs` (Add to Media with the server's own share count and an over-share upload stopped before it starts, Put on Media, a waiting upload's publish, the category shown is the category sent, Suggest a category), `media/resumable.rs` (the upload in pieces: hash, start, pieces, Pause and Resume, resume after a dropped connection, the 429 allowance waited out, Retry after no room at the finish, `done` when the answer was lost; the unfinished upload kept in config.json `media_unfinished_upload`), `media/uploading.rs` (the page's side: progress bar, Cancel stops the upload and the publish, the person's waiting uploads with Put it on Media and Remove, Carry on after a restart), `media/open.rs` (public picture to the image viewer; card with Download for everything else, a picture inside; video in `crate::media::VideoPlayer` without sound for now; no whole-transfer timeout; Play here's temporary copy deleted on close, at exit and at the next start; Download named by the uploader's own file name), `media/kinds.rs`; Put on Media on your own Shared Files rows (`src/gui/pages/files.rs`, its list forgotten on a server switch); Server Settings > ADMIN > Media (now `src/gui/pages/files/admin.rs`: unsaved category edits kept until Save or Discard, the changed-underneath note, the kept line on the meter, Keep in the prune lists); Server Settings > Roles' upload limits per role (`src/gui/pages/server_settings/role_limits.rs`: Media file, private file, private held, a day, an hour, sent with every role save); the Reports page shows a reported Media item with Open the item (`src/gui/pages/server_settings/reports.rs`); the chat's private-file limit from the server (`src/gui/pages/chat/attach_send.rs` `Limits`, `private_limit_mb`) and a private file's Save streamed and decrypted a megabyte at a time (`src/gui/pages/chat/attach_view.rs` `save_file`, `src/net/dm_file_stream.rs`); no upload token in any error words (`src/gui/widgets/image_cache.rs` `hide_token`)
- Data: `data/files/labels.json` (the content labels, read by the relay from data/files/ since 2026-10-20: until then it read data/media/ and served its built-in copy), `data/files/kinds.json` (the kinds' names and marks)
- Tests: `src/relay/files_tests.rs`, `src/relay/storage/files_tests.rs`, `src/gui/pages/files/api_tests.rs` (each signed purpose with its target and the item's file, accepted by the relay's own check and body types), `src/gui/pages/files/page_tests.rs` (the page's states), `src/gui/pages/files/resumable_tests.rs` (the upload in pieces against a simulated relay), `src/gui/pages/files/open_tests.rs` (the transfers on loopback), `src/gui/pages/files/admin_tests.rs` (the admin section), `src/gui/pages/server_settings/role_limits.rs`, `src/net/dm_file_stream.rs` (the streamed decrypt against the one-shot one)

### The Readable Web (native + web, 2026-09-16)
Open a real website INSIDE HumanityOS with no browser engine and no JavaScript: the
page is fetched over HTTPS on a background thread (10 s timeout, 4 MB cap on the page
itself, http(s) only, the scheme gate re-run on every redirect hop, no cookies; images
go through the chat image cache, 16 MB each, and are requested only as they scroll
into view), parsed with
html5ever into a readable document (headings, paragraphs, links, images, lists,
tables, code, quotes; scripts/styles/forms/nav/footer/aside dropped, main/article
kept), and drawn in egui with clickable links, back/forward, an editable URL row and
an "Open in browser" escape hatch. OFF by default (`AppConfig.readable_web`, Settings
> Privacy, independent of the privacy tier); off = Websites-page cards open the OS
browser as before. The websites database records per site whether its pages may
legally be shown in-app (`embed.status`, evidence fields enforced by the checker)
and any affiliate tag with its mandatory disclosure. Design: `docs/design/readable-web.md`.
- Native: `src/web_reader/` (mod.rs model + limits, dom.rs arena TreeSink, parse.rs readability + blocks, fetch.rs gate + capped fetch), `src/gui/widgets/web_view.rs` (the view), `src/gui/pages/websites.rs` (cards + view), `src/gui/pages/settings.rs` (Privacy toggle), `src/config.rs` (`readable_web`)
- Web: `web/pages/websites.html` (mirror: same cards from the same file, opens in a new window)
- Data: `data/web/sites.json` (schema `schemas/web_sites.toml`), `data/web/readability.json` (schema `schemas/web_readability.toml`)
- Checks: `scripts/check-web-sites.js` (preflight), `tests/page_parity_lint.rs` (both clients read `data/web/sites.json`), fixtures `tests/fixtures/web/`
- Cargo deps: `html5ever = =0.40.1` (native-only), `url` (now native too)

### The Readable Web on a Wall + the screens rig (native, in-world screens rung 6 integration, 2026-09-16)
A `web:<url>` screen source puts the readable web view on an in-world display:
one `WebViewState` per screen (own history, own fetch, own status line),
navigated to its url ONCE on the first frame drawn while in-app web reading is
on, drawn every framed tick, links clickable by the look ray. While
`readable_web` is off the wall draws a notice naming the exact switch
(Settings > Privacy) and never touches the view, so nothing is fetched. The
dev IPC gained `find` (where is the drawn text "Home", answered from the
frame's shapes: exact, then prefix, then substring), `link` (click the Nth link
the provider drew, through the normal hover, press and release on three
frames), `wait_ready` (bounded by `WAIT_READY_LIMIT`), `uv` on every pointer
verb and the provider's status fields on every done file (a web screen's
`url`, `title`, `status` and the `links` it drew); the station camera request
parks facing a named screen (`{"station":"home","screen":"wall_screen_6"}`).
`just verify-screens` boots the release exe in its own rig, writes
`readable_web: true` before boot, enters the world, and PROVES with no human
that a click on the inventory wall toggles the Home header, a click on the web
wall's first same-host link navigates to a new page on our own site (no other
site is ever fetched), the tasks wall drew a page, and no panic occurred;
`--dry-verdict` and `--self-test` judge manifests without booting (the red
fixture is the verdict proven able to fail). Design:
`docs/design/in-world-screens.md` ("Web sources", "The screens rig") and
`docs/design/readable-web.md` ("On a wall").
- Native: `src/engine/screens/web.rs` (`WebProvider`), `src/engine/screens.rs` (`provider_for`, `link_uv`, `wait_ready_outcome`, `WAIT_READY_LIMIT`), `src/gui/screen_surface.rs` (`LoadState`, `FoundText`, `find_text_in_shapes`, `ScreenCore::find_text`), `src/engine/ipc.rs` (the verbs, `screen_done_base`, the screen camera pose), `src/gui/widgets/web_view.rs` (`show_sites_button`, `fetch_in_flight`, `history_len`)
- Web: none by design (the screens are surfaces inside the native 3D world).
- Data: `data/machines/home.ron` (`wall_screen_6`, `web:https://united-humanity.us`, the great room's east wall, in its screens den)
- Tooling: `scripts/verify-screens.js` (`just verify-screens`; `--dry-verdict`, `--self-test`, wired into `just preflight`), `scripts/lib/png.js` (dependency-free PNG decode/encode/diff/colour stats), `tests/fixtures/screens/{green,red}/`

### Apps Page (the Games Library and the Tools Page as one page, 2026-10-19)

A desktop page, "Apps", beside Play and Characters in the nav (`GuiPage::Apps`, page id "apps"; the Games
library of v0.1517.0 and the Tools page of v0.1063 made one, and `GuiPage::Games`/`GuiPage::Tools` are gone).
The operator, 2026-10-19: "What do you think about changing the name of ... games to apps. Then merge tools with
games/apps. Like an offline recommended list that also tracks installs, launches, and what not. Red section could
be games. Green could be humanityOS tools. Blue could be third party tools." and, the same day, "What do you think
extending the RGB style to CMY for beyond 3 options. In this case what if help is C and services is M and then we
still have Y." What may be done follows three dated findings, each opened from its Why in the Library ("Research
Findings"): `docs/reference/findings/2026-10-13-game-stores-and-a-games-library.md`,
`2026-10-19-games-page-art-stats-and-links.md` and `2026-10-19-tools-page-install-launch-and-icons.md`.

- **Six parts, each under a band in its colour and its name** (never the colour alone, for colour-blind people):
  RED Games, GREEN HumanityOS tools, BLUE Other programs, CYAN Help, MAGENTA Services, YELLOW Added by you. Red,
  green and blue are the chat sidebar's section tints (`dm_bg`, `group_bg`, `server_bg`) with the nav's group
  colours for their edges; cyan, magenta and yellow are new theme tokens (`section_cyan_bg`/`section_cyan` and their
  magenta and yellow kin, editable in Settings > Appearance, mirrored in `web/shared/theme.css`;
  `widgets::tint_section::Tint` grew the three).
- **One toolbar** across the parts: search (every word, case aside), sort (Name; Recently played, Most played, Size
  for the games; Installed first for the programs; Category for the programs, Help and Services; only the sorts that
  order a part shown are offered), Grid or List, a chip per part with its count (and All), and "Only what is on this
  computer". Kept in config.json as `apps_view` (with each catalog part's category), `apps_added` and
  `apps_epic_covers`, guarded by `tests/settings_persistence_lint.rs`. Nothing migrated from the old fields.
- **Short tiles** (the operator: "the app tiles are too big. The titles are stated twice"): a name is drawn once, on
  the plain cover when there is no picture, else in one small line under the picture (tiles in a part with pictures
  keep that line's room so a row's buttons line up); one line of where it is from and one fact; a small main button
  with one more fact at its right (achievements, an installed version, a download size, a website). Tiles are 168
  px at the least, so more fit to a row (`widgets/shelf.rs`, `widgets/cover_tile.rs`).
- **RED, Games** (`apps/games.rs`; readers `src/games/`): Steam (registry `SteamPath`, `libraryfolders.vdf`, each
  `appmanifest_<appid>.acf`), the Epic Games Store (`%ProgramData%\Epic\EpicGamesLauncher\Data\Manifests\*.item`; DLC
  and Unreal Engine left out) and GOG (registry `GOG.com\Games\<id>`, then `goggame-<id>.info`), read only (KEY_READ)
  on a worker when the page opens and on Refresh. Play, only on a click, through ONE launcher (`src/games/launch.rs`;
  a test build records instead): `steam://rungameid/<appid>`, Epic's documented `?action=launch` link, a GOG game's
  own primary program. "Open in Steam" and "Open in the Epic Games Store" instead of Install or Update (none for GOG).
  A pill per store found. Being installed, folder gone or program gone say so in Play's place. Pictures: Steam's own
  client's cached pictures read in place (never copied or sent), an Epic or GOG game's program icon, else a plain
  panel. **Epic covers, opt-in**: the launcher's own catalog (`Data\Catalog\catcache.bin`, base64 of JSON, read
  only, `src/games/epic_covers.rs`) gives the addresses of each installed Epic game's box art; only when the person
  turns on "Get covers for Epic games from Epic's servers (this tells Epic which of your games' pictures were looked
  up)" (off by default) are those pictures fetched, from `cdn1.epicgames.com` only, no redirect followed, on a
  worker, through the one recorded `fetch`, decoded into memory for the session and never written anywhere
  (`apps/covers.rs`). Details (`apps/game_detail.rs`): numbers (played, last played, size, last updated, version,
  folder), achievements (binary KeyValues, `binary_keyvalues.rs`), the person's screenshots (shown large), Workshop
  mods by number, links (Steam store page and community hub in Steam; on the web the Steam store, PCGamingWiki,
  SteamDB, only on `games::links::WEB_HOSTS`). ONE Steam account's records; GOG GALAXY's database never read. Said on
  the screen: the stores keep downloads and updates (a platform holder's rule), no store logos (a platform holder's
  rule), nothing leaves the computer except a web link opened or Epic's covers turned on, "HumanityOS is not
  affiliated with Valve, Epic Games or GOG."
- **GREEN, HumanityOS tools** (`apps/own_tools.rs`): the app's own pages a person uses (Maps, Tasks, Inventory,
  Crafting, Quests, Home, Library, Notes, Calendar, Calculator, Chat, Studio, Watch, Media, Market, Wallet,
  Websites), as DATA in `data/gui/humanityos_tools.json` (name, page id, one line; dev-only pages left out), loaded
  at startup; each tile shows its page's nav icon (`widgets::icons::nav_icon`) and Open goes to its page.
- **BLUE, Other programs** (`apps/programs.rs`; readers `src/software/`): the catalog's 40 free programs. Which are
  installed: Windows' installed-programs list (Uninstall keys, both hives, both views) and App Paths
  (`software/records.rs`), **the Start menu's shortcuts** for a program whose record names no program file
  (`software/shortcuts.rs`: the two Start-menu folders listed by name, a matching shortcut read with Windows' own
  IShellLinkW, loaded read-only, never saved or resolved; its program, arguments and folder; a shortcut naming no
  program is opened itself through `Launch::Shortcut`; DaVinci Resolve, `detect.shortcut` in the catalog), and
  Steam's records (Blender from Steam), and (2026-10-20) **this person's Microsoft Store apps** (`software/store.rs`:
  Windows' `PackageManager`, asked only to find the current user's packages of the families the catalog's
  `store_family` names, read only; windows crate features `ApplicationModel`, `ApplicationModel_Core`,
  `Management_Deployment`; a Store copy launches by its own app id, `shell:AppsFolder\<family>!<app>`, through
  `Launch::StoreApp`, says it came from the Microsoft Store, and has no Show in folder or Download page; 11 programs
  name their makers' own Store packages, researched 2026-10-20 from the Store's own manifest API). Matched by DATA
  (`detect.display_name`, `detect.exe`, `detect.shortcut`, `steam_appid`, `store_family`). Says "Installed" or "Not
  found on this computer", never "not installed". Launch through the one launcher; Show in folder; **Install on the
  tile** (2026-10-20: a program not found that winget has and that is not website only has Install as its tile's
  and its List row's main button, its Download and Website staying in its details; pressing it opens its details
  with the consent step showing, having only asked `winget show`; while another program's install is under way the
  tiles keep Download); Install through winget after a consent step in the details (the package, publisher,
  licence and agreements, Microsoft's two lines exactly, Windows' permission prompt, winget's usage data, what "I
  agree, install" means; `--accept-package-agreements` for that one package, `--interactive` for a program whose
  licence is not free software, never `--accept-source-agreements`; one at a time; return codes in plain words;
  then it looks again). Website only, saying whose rule (DaVinci Resolve, Aseprite, Ardour, Vectr, Boxy SVG). **A
  copy Steam installed** gets Open in Steam, its store page and community hub in Steam and its store page on the web
  (`games::links::steam_program_links`), beside its maker's website (no Download page: Steam keeps it up to date).
  Said on the screen: the safety line and not affiliated with the makers; where programs come from (with its Why)
  and how what is installed is found, no logos, are in "How this page works".
- **How this page works** (2026-10-20, `widgets/how_it_works.rs`, `apps/library.rs` `how_it_works`): one small toggle
  by the heading folds the parts' explanations, word for word with their Whys (the stores' terms, covers and logos,
  nothing done by itself, where the programs come from, how what is installed is found, Services' line); closed
  until opened, kept in config.json `apps_how_open`. Outside it stays only what must be seen before acting: the
  programs' safety line, Help's line (call the emergency number first), Epic's covers switch, and the two short
  not-affiliated lines.
- **CYAN, Help, and MAGENTA, Services**: the catalog's real-world help websites ("service"), split by each
  category's `section` in `data/external/catalog.json`: Help for urgent and protective needs (Emergency, Health,
  Mental Health, Legal), Services for everyday ones (Water, Energy, Food, Housing, Money and Benefits, Employment,
  Skills and Repair, Education, Technology). Each opens its own website on a click.
- **YELLOW, Added by you**: "Add a program" (the app's file picker, programs) adds any game or program by its own
  program, named by its file name; Launch starts it in its own folder; Rename; Remove takes it off the list only.
- Tests: `src/gui/pages/apps/tests.rs` (the six parts, a name once and short tiles, Epic covers only when turned on,
  a fetched cover kept small, HumanityOS tools opening their pages, How this page works folded), `games_tests.rs`,
  `game_detail_tests.rs`, `programs_tests.rs` (incl. Blender's Steam links, Resolve from its shortcut, Help and
  Services split by the data, Install on the tile running nothing but `winget show`, a Store copy launched by its
  app id), `src/software/store.rs` (only an app id handed to Explorer; the ignored `print_this_persons_store_apps`),
  `library.rs` (columns, sorts offered, every part its own colour), `own_tools.rs`, `src/games/epic_covers.rs`,
  `src/software/shortcuts.rs` and `matcher.rs` (real `.lnk` fixtures written with IShellLinkW). The ignored
  `games::this_computer` and `software::this_computer` print what this computer has (Resolve's launch path,
  Fortnite's cover addresses).
- Snapshots: `apps` (the Grid, every part, a game's details), `apps_list` (the List, each catalog part narrowed to
  one category, Krita's consent step), `apps_help` (the Help part, a service's details), `apps_how` (How this page
  works open).
- Files: `src/gui/pages/apps.rs` and `apps/` (`games.rs`, `own_tools.rs`, `programs.rs`, `library.rs` toolbar,
  parts, tiles and lists, `covers.rs`, `detail.rs`, `game_detail.rs`, `entry_detail.rs`); `src/games/` (`mod.rs`,
  `keyvalues.rs`, `binary_keyvalues.rs`, `steam.rs`, `steam_user.rs`, `achievements.rs`, `workshop.rs`, `art.rs`,
  `epic_covers.rs`, `links.rs`, `epic.rs`, `gog.rs`, `other.rs`, `launch.rs`, `registry.rs`, `fixtures.rs`);
  `src/software/` (`catalog.rs`, `records.rs`, `shortcuts.rs`, `store.rs`, `matcher.rs`, `install.rs`);
  `src/gui/widgets/shelf.rs`, `cover_tile.rs`, `tint_section.rs`, `how_it_works.rs`; nav item in
  `src/gui/pages/escape_menu.rs`, icon `widgets::icons::paint_apps`.
- Data: `data/external/catalog.json` (also read by the website's Apps page, which ignores the desktop-only fields),
  `data/gui/humanityos_tools.json` (also read by the website's Apps page); both pairs guarded by
  `tests/page_parity_lint.rs`.
- Web: `web/pages/apps.html` + `apps-app.js` (2026-10-20: the website's Tools page made its Apps page, every name
  with it: `/apps`, `hos_apps_view`, the nav's Apps beside Play with a four-squares icon in `web/shared/icons.js`).
  The same six parts in the same order under bands in their colours and names; RED Games and YELLOW Added by you are
  one line each saying the desktop app does them, with a link to /download; GREEN HumanityOS tools open the
  website's page for each (`TOOL_PAGES`; Quests and Studio say "In the desktop app"); BLUE, CYAN and MAGENTA show
  the catalog split by each category's `section`. One toolbar (search, Sort by Name or Category, Grid or List, a chip
  per part with its count), short tiles (the name once), the details panel. Tests:
  `scripts/tests/apps-web.test.js` (reads the app's parts, words, sorts and lines out of `apps.rs`, `apps/library.rs`,
  `apps/programs.rs` and `apps/games.rs`). Desktop only for the rest: a website cannot read or start what is
  installed on the computer it runs on.

### In-App File Browser (native, v0.708)
Universal file-picker widget (NOT the OS dialog — the all-in-one direction): quick
roots (Home/Downloads/Documents/Desktop/Game data/App folder), dirs-first ci-alpha
listing, extension filtering (incl. compound `.tar.gz`), max-size guard. Feeds chat
attach (v0.708) and the Files page shared-uploads manager (v0.710). Since v0.1503.0 every picker has
the person's own Favorites row (Add to favorites / Remove from favorites beside the path) and opens
in the folder the last file was picked from, both kept on this computer in `file_picker.json` beside
`config.json` (never synced).
Since v0.1504.0 a picker can take several files (`FilePickerState::multiple`, a tick per file,
Choose all here, Clear): Add to Media makes one item of them (the rest added once it is up,
`resumable::MoreFile`), Edit's Add a file adds each, chat attach and the Files page send them one
at a time through the one-file step (chat only to the conversation they were chosen in); the website
mirrors Add to Media, Edit and chat.
Since v0.1509.0 the picker opens over a dimmed screen (a click on it cancels, `BACKDROP_ALPHA`, its
window pinned above with `set_sublayer`) and its three parts are tinted like the chat sidebar, darker
(`SECTION_SHADE`): Places in the DMs' red, Favorites in the groups' green, This folder in the servers'
blue (`section`). Snapshot: `tests/snapshots/file_picker.png`.

### Where your files live, and switching it (native, v0.707 and v0.742; 2026-12-09)
The first-boot chooser picks per-user (the OS folder) or portable (beside the exe, `portable.txt`)
before anything is written (`crates/humanity-core/src/storage.rs`). Settings > Data > Storage shows
the mode and every path with Open, and "Switch to portable storage" / "Switch to per-user storage"
copies every file of the person's to the other place, copy first, commit last (the marker written or
removed only after the last copy), originals kept as a backup: the identity and every store beside
config.json (`PERSON_FILES`, `PERSON_FILE_PREFIXES`, `PERSON_DIRS`, BUG-480), and the data, saves,
logs, backups, cache and AI model folders. Since 2026-12-09 the copy runs on a worker thread with a
spinner and a progress line ("Copying your files: 953.7 MB of 3814.7 MB", `storage::SwitchProgress`) and
the restart prompt waits for it (`src/gui/pages/settings/storage_switch.rs`, BUG-489); every SQLite
database it copies goes through SQLite's own online backup, so a database being written copies whole
(BUG-488); and the switch waits while the app's own node runs (Relays, Host a node on this PC), whose
default database follows the settings folder (BUG-490).

### Files posted in chat, and what kind of file it is (v0.1509.0)
**Public files get a card (the "video attach" bug, BUG-203).** A file posted into a public channel is
sent as its address; both apps now show it as a card: its name (the server's time prefix taken off,
`%20` read as a space; the shared cases in `scripts/tests/fixtures/file-card-names.json`), its size
(a HEAD asked of the message's own server only, never another website before a click), Download, and
once saved, Show in folder. Sounds and videos keep their player on the website, and one the browser
cannot play says so instead of an empty player; on the desktop a video says it plays in the
computer's own player (the app's own plays WebM only: patents), and a .glb or .stl on the server gets
View in 3D in its own window. The kinds: every one a server takes that is not a picture drawn in
place (sounds, videos, documents, archives, HEIC/HEIF/AVIF, 3D models; `FILE_LINK_EXTS` and the
web's `FILE_LINK_EXTS`, kept in step). The relay now stores `<ms>_<words of the name>.<ext>`
(`upload_rules::safe_stem`), not the name with its dots and spaces squeezed out.
**What kind of file it is (from a suggestion in the project's Discord).** Not an antivirus: under a
file someone was sent, a line says when it is a program, a script, an archive, a document that can
carry macros, a shortcut, a web page or a Blender file, and to scan it or trust its sender first;
once saved, its first bytes are read too, and a file named like a picture, video, sound, PDF, text
file or 3D model whose bytes are a program, a script or an archive is called out as disguised (in
the danger colour). On public file cards, private files in DMs and P2P groups (the only check those
get: they are encrypted before upload), device-to-device files (by name at the Accept question,
then by bytes), and the Media item page's file rows. Cards offer Show in folder, never Open.
**Every file shows its type, always (v0.1510.0).** For people new to technology and people who read
little: a badge before every file's name, with a drawing, a word ("Video", "Archive", "Program") and
the file's ending, coloured by how much care it needs (green to look at, amber for care, red for
programs, scripts, shortcuts and anything disguised, grey when the type is not known). The drawings
are shapes in the list itself (`icons`), so both apps draw the same ones. On the chat's public,
private and device-to-device files, the Media item page and its Edit window, Add to Media, "Send a
file", the Files page and the file picker's list; from what is inside once a file is saved here.
Native `src/gui/widgets/file_badge.rs` (`show`, `paint_icon`, `level_color`) over
`file_risk::file_type` / `file_type_saved`; web `HosFileRisk.fileType` / `badgeHtml` / `fillBadges`.
**Drag and drop, and the upload window that posts in chat (v0.1511.0).** Files dragged from the
computer's file manager onto the window: while they hover, a dimmed overlay says what letting go
will do (with each file's badge); let go, they go where it said. By default the upload window opens:
Add to Media with every control. Over a channel of the chat it opens with "Also post in chat" ticked
for that channel (a tick on the left, then the channel, current first, then favourites, then the
rest, and Add to favorites, greyed out while unticked); when the item is published its title,
description and file are posted there through the chat's own send (a members-only item's page
instead of its file; not posted, and said so, when the chat is on another server or not
connected). Over a direct message, a group or the scratch pad: that conversation's private,
encrypted Attach, never a public upload. Over Shared Files: Shared Files. Over an item's Edit
window: that item. Over an open file picker: its choice. Folders are left out and named. The
Upload button wears the nav bar's animated border. Native `src/gui/drop_files.rs` (`Level`,
`register`, `refuse`, `take_for_picker`, `finish`), `media/add.rs` (`upload_dropped`,
`post_choices`, `draw_post_row`, `post_text`, `post_published`), `chat/public_files.rs`
(`post_in`), `widgets/tint_section.rs` (`rgb_border`); the upload record keeps `post_to`, so a
post survives a restart mid-upload. Web: `web/shared/drop-overlay.js`, the Media page, the item
editor, Shared Files (which gained its own Upload a file) and the chat.
**A Media item posted in chat is a card (v0.1512.0).** Add to Media's "Also post in chat" posts the
item's own address (`{server}/media/{id}`); both apps show a message holding one (of the server the
message came through) as a card, the address taken out of its words. It starts as one line (a
triangle to open it out, its type's badge, its title, "N files, SIZE", Open) and opens out to its
cover or picture (under the Media page's picture rules), who put it there, its description and every
file with its type and size, so people know what they are downloading. The title, the picture and
Open bring up the item's full window over the chat, with a Download per file. Native
`src/gui/pages/files/chat_card.rs` (`item_links`, `views`, `draw_all`, `apply`, `Job::Card`),
`media::draw_item_window`; web `web/chat/chat-files-card.js` (the Media page's item view framed over
the chat). Media sizes now read as the website's do: KB and bytes for small files, never "0 MB".
Snapshot: `tests/snapshots/chat_media_card.png`. With the protected setup on, a card's picture is
left out when the person who posted the link is not a friend, whoever put the item there. Only a
whole address is taken out of the words (a line without one keeps its spacing), and a stranger's DM
keeps its Media link held like any other link until the person presses Open.
**A file's name cannot hide what it is (v0.1512.0).** Both apps show and judge a file name with its
direction marks taken out (a right-to-left override made `photo<RLO>gnp.exe` read "photoexe.png",
and a mark after ".exe" hid the ending from the check), `src/net/file_risk.rs` `plain_name` and
`web/shared/file-risk.js` `plainName`, held to the shared `plain_names` in
`scripts/tests/fixtures/file-risk-cases.json`; the relay refuses a new name holding one. A saved
name past 80 letters is shortened before its ending, never through it, and Media shows each file's
real name (Download saves the safe one).
**MP4 plays in the desktop app, with sound, through Windows's own decoders (v0.1513.0).** An ordinary
MP4 (H.264 video, AAC sound; also whatever else Windows can decode, VP9 or MPEG-2 for example) plays
on the Media page, in an item's window over the chat and on in-world screens, with no ffmpeg and no
conversion. `src/media/system.rs` asks Windows Media Foundation (Source Reader, colour conversion to
RGB, float sound for kira); our own AV1/Opus path still plays WebM first. Media Foundation's five
functions are LOADED AT RUN TIME (`LoadLibraryW`), never linked, so the app still starts on a Windows
"N" edition, which then says "This copy of Windows has no video decoders. Microsoft's free Media
Feature Pack adds them." (H.265 without Microsoft's extension gets its own sentence; both are the
platform finding's words, and a screen still converts with the person's ffmpeg). Windows does not
apply an MP4's edit list as the file means it (the fixture's first picture comes stamped 0.133 s), so
each stream is counted from Windows's first time set to the start the MP4 declares for it (its edit
list's leading empty edits, `declared_starts`), with silence before a sound that starts later. The
decoder's real row layout is read after the first picture (an 854-wide H.264 picture drew skewed
before). A file whose sound Windows cannot decode (Opus in an MP4, DTS) is converted with sound on a
screen when ffmpeg is there, else plays silent, and the Media page says so (`sound_lost`). The Media
page's video now has sound (it played silent), with
Mute; the engine hands it the mixer each frame (`media::sync_sound`). A new player shows its first
picture at once, paused or not. Tests: `src/media/system_tests.rs` on
`tests/fixtures/media/moving-box-h264-aac.mp4`, two needing a sound device run by hand.
**Your folders (v0.1516.0).** A tab on the desktop Media page, beside Media (and Admin for admins):
"Add a folder" (the app's folder picker) points HumanityOS at folders on this computer, such as a
drive of pictures and videos; each is a row with its name, path and Remove (forgets it here, the
disk untouched), kept in config.json as `media_folders` and so across a restart; a folder not there
right now (a drive unplugged) says so and is not opened. The folder opened shows in the file
picker's own List, Details and Pictures views with the across slider, every entry with its type's
badge and pictures previewed; sub-folders open in place and Up never goes above the folder added.
A click ticks a file ("2 chosen", Clear; the second click of a double-click on a folder is ignored),
and Put on Media hands the ticked files to Add to Media exactly as a drop does (the first is the
item, the rest added to it) on the Media tab: nothing leaves the computer until Upload is pressed
there. A file this computer already put on a server's Media page is marked "On united-humanity.us
as Dusk" ("On Media" with no title), a link that opens the item, from a private record on this
computer only (`media_from_here.json` beside config.json, at most 5,000 rows, written when an
upload's publish or add finishes, from the file it was picked from: `Unfinished::origin`), and only
while the file's size and date are unchanged. Desktop only (operator, 2026-10-13: no website
version, so every browser behaves the same). Native `src/gui/pages/files/your_folders.rs` (the tab),
`src/gui/pages/files/from_here.rs` (the record), `src/gui/widgets/file_views.rs` (`Look::notes`,
`Act::Note`: links beside files in all three views); tests `src/gui/pages/files/your_folders_tests.rs`;
snapshot `media_your_folders`.
**Video previews in the file picker (v0.1515.0).** The Pictures view previews a video by one of its
frames (a tenth of the way in, at most 5 s, past a fade from black) where Windows decodes it
(`media::system::still_of`, `widgets/thumbnails.rs` `is_previewable`), on the same preview workers
as pictures.
**Play here for a video posted in chat (v0.1514.0).** A video card in a desktop chat room has Play
here (WebM always, an MP4 where Windows decodes it; never a file on another website before Download):
it plays in its own window with Pause, Start again, Mute, its sound and Close, its temporary copy
going with the window. The player is one widget for the Media page and the chat,
`src/gui/widgets/video_view.rs` (`VideoView`); the chat window is `chat/public_files.rs`
`draw_video_window`, its sound `sync_video_sound`. The "WebM only, because of patents" line now shows
only where the computer has no decoders to ask. The website plays a posted video in the page.
Since 2026-11-03 (BUG-228) Play here takes the in-world screens' road, `ffmpeg::begin_ingest_as`
on the fetch's worker: played as it is, or played through the person's ffmpeg as it goes (since
2026-11-13; nothing converted ahead or written), or refused in plain words
naming the file by its posted name and what will play it. Offered for MP4 on every computer; the
patent line is gone.
**Videos play inside their chat message (2026-11-06).** The operator: "Can we make the videos show in
chat and playable in chat?" A video on the message's own server is a player in its card: the picture
(a black box with a drawn Play mark until first played, its last picture after), a seek bar, Play or
Pause, the time, Mute, the volume and Full window (the old window, kept as the bigger view of the
same player). Nothing is fetched or decoded until Play; one video plays at a time; a row off the
screen drops its player (decoder, sound, temporary copy; the video PLAYING goes into the dock
instead, rung 3, below) and keeps a small still and its place
(at most 24, none with reuse turned off); a file nothing here plays says so in the row in BUG-228's
words beside Download. `src/gui/pages/chat/inline_video.rs` (`ChatVideos`, `draw_in_card`,
`draw_video_window`, `end_frame`), drawn from `chat/public_files.rs` `draw_card`; the controls'
bar `widgets/video_view.rs` `track_bar`; a wall screen showing the chat keeps a set of its own
(`gui/screen_surface.rs` `ScreenTextures`, `ChatVideos::on_a_wall_screen`: no Full window there,
and its sound heard from the screen, `engine::screens::place_page_sound`, BUG-258); Full window's
body held to `widgets::dialog::body_room`, Close laid out first (BUG-258). Website: `<video controls playsinline preload="none">`
inline in the card, one playing at a time and a playing one scrolled out of view moved into the
dock (rung 3, below; `web/chat/app.js` `fileMediaOnePlaying`). Design: `docs/design/media-player.md`, "Videos inside
chat messages". Tests: `gui::pages::chat::inline_video::tests`, `private-files-web.test.js` ("plays
inline"). Snapshots: `tests/snapshots/chat_video_still.png`, `chat_video_playing.png`, `chat_video_window_short.png`.
**A posted video's poster picture (2026-11-06, rung 2).** The app that posts a video in a public room
makes one small JPEG of it (about a second in, at most 640 px on its longest side, aimed under 96 KB)
and sends it in the same upload as a `poster` part before the file: desktop
`src/gui/pages/chat/video_poster.rs` (`make_poster`, through the app's own player; called from
`attach_send.rs` `run`, sent by `upload_with_poster`, framed by `attach_body.rs`
`Multipart::with_poster`), website `web/shared/video-poster.js` (`make`, the browser's `<video>` and
a canvas; called from `web/chat/chat-messages.js` `uploadImage`). Never for a private conversation's
file. The relay (`src/relay/poster.rs` `check_poster`, `api.rs` `upload_file_in`) refuses a poster
that is not a JPEG, over 640 px a side or 128 KB, a second one, one with a non-video or an
`encrypted=1` file; cleans it with the picture strip; keeps it as `<stored name>.poster.jpg` beside
the video (`storage/files.rs` `poster_name`), its size in `user_uploads.poster_bytes` (counted in the
room, the day's allowance and the Media share); moves it with its file (`Folders::move_to`: a
members-only item's poster leaves the public address) and deletes it on every road the file leaves
by (`Folders::delete`, `files.rs` `delete_pruned`, Shared File removal) plus a deleted message's own
chat files (`handlers/federation_log.rs` `delete_own_message_in`, `storage/uploads.rs`
`forget_chat_files_of_deleted_message`); the expiry pass sweeps a lone one. Before Play the desktop row
fetches it once on a worker and draws it under the Play mark (`inline_video.rs`
`ChatVideos::want_poster`, at most 48 kept, only on-screen rows with reuse turned off); the website
card carries `data-file-poster` and sets `poster=` once the card is near the screen
(`app.js` `filePosterWatch`). A video from before keeps the black box. Design: media-player.md,
"Rung 2: the poster picture". Tests: `relay::poster::tests`, `gui::pages::chat::video_poster::tests`,
`inline_video::tests` ("poster"), `attach_send` tests, `video-poster-web.test.js`,
`private-files-web.test.js` ("poster:"); addresses shared in
`scripts/tests/fixtures/video-poster-addresses.json`. Snapshot: `tests/snapshots/chat_video_poster.png`.
**The chat videos' dock (2026-11-06, rung 3).** The operator: "When we scroll them off page can we add
like an anchored picture-in-picture mode that's stuck to the side of the chat it's at?" A PLAYING
video whose row leaves the view (a scroll, a channel or server switched, the chat page left) moves
into a small box, the same player, nothing fetched again: on the Chat page at the message list's top
right under the channel header (never over the header or the message box), on every other app page
at the right edge standing on the bottom strip, clear of the page's controls (egui's record of the
frame before) or as the slim tab; never in the first-person world (the video pauses, the dock
returns with the next page) and never on a wall screen. It says where the video came from ("From
#global on <server>"), with Minimize (a slim tab, "Video playing"; it plays on, its picture not made
an image), Close (paused, the row keeps its still), the picture, Play or Pause, the time, Mute and Go
to message (the Chat page at its channel, the row scrolled into view). Scrolling the row back returns
it inline; starting another video closes the dock; one chat video at a time across the app screen and
every wall screen (a thread-local claim, `ChatVideos::yield_if_elsewhere`, and
`engine::screens::chat_videos_one_at_a_time` every frame). Width 40% of the room, 240 to 420 points;
a picture under 72 points starts it as the tab. Desktop: `src/gui/pages/chat/video_dock.rs`
(`draw_video_dock`, `free_spot`, `page_controls`), `inline_video.rs` (`Dock`, `dock_moves`,
`close_dock`), `widgets/video_view.rs` `poll_with`; layer 30 (`gui/layers.rs`). Website:
`web/shared/video-dock.js` (the `<video>` element itself moved into the box, a line in its card;
Float it where the browser has its own picture-in-picture), wired in `web/chat/app.js`
(`fileDockTake`, `fileVideoDock`), styled in `web/chat/messages.css`. Design: media-player.md,
"Rung 3: the anchored dock". Tests: `gui::pages::chat::video_dock::tests`,
`video-dock-web.test.js`, `private-files-web.test.js` ("plays inline"). Snapshots:
`tests/snapshots/chat_video_dock.png`, `chat_video_dock_minimized.png`, `chat_video_dock_other_page.png`.
**Media card follow-ups (v0.1513.0).** The desktop card names a content label before the Media page has
loaded ("Labelled: Flashing lights."); the desktop takes only a link to a picture as a picture (a bare
"render.png" in a non-friend's message no longer withholds its card) and removes it word by word;
sizes round an exact half up on both apps, held to `scripts/tests/fixtures/size-words-cases.json`.
Website: the thread panel shows cards; an item opened from a card in its framed window signs through
the chat that opened it when it has no key of its own (`upload-window.js` `sign`, Media purposes only;
made for a key locked with a passphrase, which since 2026-12-22 the item window opens itself, BUG-621); cards no longer on the page are let go.
**Rename a file, and choose a picture already on an item as its cover (v0.1512.0).** In an item's
Edit window every file has Rename (the item's own file too): a box holding the name without its
ending, the ending shown fixed after it, so a rename can never turn a model into something else.
Picture files on the item (png, jpg, gif, webp) have "Use as cover" for the uploader; the cover
there before becomes one of its files, nothing is deleted. Relay `POST /api/media/files/rename`
(purpose `media_file_rename:{id}:{file}:{BLAKE3 of the name}`; uploader or admin; the stored file's
ending is put back by `shown_name_for`) and `POST /api/media/files/cover` (`media_file_cover:{id}:{file}`,
uploader only) in `src/relay/files_edit.rs`, storage `rename_media_file` / `cover_from_file` in
`src/relay/storage/files_items.rs`; native `src/gui/pages/files/edit.rs` (`draw_files`), web
`web/pages/files-edit.js`.
**Remove any file of an item, its main file too (BUG-250, 2026-11-06).** In Edit the item's main
file ("name, main file, size") has Remove while the item has another file: the relay makes the next
file the item's own (its card, preview and page chosen from it), and a main file that came from a
chat or Shared files goes back there with its file kept; the only file has no Remove and says why
(remove the item instead, or add the new file first). Relay `POST /api/files/item-files/remove` with
file 0 (`src/relay/storage/files_items.rs` `detach_media_file`, `ONLY_FILE`); native
`src/gui/pages/files/edit.rs` `draw_files` and `item_view.rs` `remove_question`; web
`web/pages/files-edit.js`. Words `files.edit.*`.
**The file picker's views (v0.1511.0).** List (a badge per row, folders with a folder drawing),
Details (type, name, size, date changed; a click on a heading sorts, a second reverses; folders
first) and Pictures (1 to 8 across with a slider: a picture's own preview, read and shrunk on
worker threads, only what is on screen; any other file its type drawn large; one across shows one
at a time at full width). Remembered on this computer. `src/gui/widgets/file_views.rs`,
`widgets/thumbnails.rs`. Snapshot: `tests/snapshots/file_picker_pictures.png`.
The windows where people attach (the picker, Add to Media, Edit, "Send a file") are in tinted parts:
`src/gui/widgets/tint_section.rs` (`Tint::Red/Green/Blue`, the sidebar's `dm_bg`/`group_bg`/
`server_bg` at `SHADE`); web class `tint-section`.
- Data: `data/safety/file_risks.json` (kinds, endings, first bytes, the words; read from the data
  folder first), shared cases `scripts/tests/fixtures/file-risk-cases.json`.
- Native: `src/net/file_risk.rs` (`assess`, `assess_file`, `assess_saved`), `src/gui/widgets/file_caution.rs`
  (`show`, `show_in_folder`), `src/gui/pages/chat/public_files.rs` (`Card`, `draw_all`,
  `save_public`, `draw_model_window`), `attach_view.rs` (`caution`), `chat/transfer_rows.rs`,
  `media/item_view.rs` + `media/open.rs` (`saved_cautions`), `ImageCache::request_size`.
- Web: `web/shared/file-risk.js` (`HosFileRisk`), `web/chat/app.js` (`fileCardHtml`, `fillFileCards`,
  `fileCautionFill`, `fileMediaTrouble`), `chat-dms.js` (`privateFileCaution`), `chat-file-transfer.js`
  (`ftCaution`), `web/pages/files-item.js` (`riskOf`), `web/shared/protected.js` (a card hidden whole).
- Tests: `src/gui/pages/chat/public_files_tests.rs`, `src/net/file_risk.rs`, `upload_rules_tests.rs`
  (`the_stored_name_keeps_its_words_and_its_extension`), `scripts/tests/file-risk-web.test.js`,
  `private-files-web.test.js`, `file-transfer-chat-web.test.js`, `media-web-item.test.js`,
  `protected-web.test.js`. Snapshot: `tests/snapshots/chat_public_files.png`.
- Native: `src/gui/widgets/file_browser.rs` (`FilePickerState`, `file_picker_modal`), `src/gui/widgets/file_picker_memory.rs` (`PickerMemory`, `with`), chat attach wiring in `src/gui/pages/chat.rs` (`ATTACH_EXTS`) and `src/gui/pages/chat/attach_send.rs` (`upload_flagged`)

### Unread Indicators (native, v0.715–v0.719)
Sidebar-wide unread story, matching the web client's renderUnreadDots:
DM rows show a decrypted last-message preview line + unread dot (v0.715; own sends
show "You: …"; opening clears); group headers (v0.717) and channel rows (v0.718)
get the same dot, preserved across group_list/channel_list rebuilds; the Chat nav
tab paints a theme.danger() dot whenever ANY dm/group/channel is unread, visible
from every page (v0.719). P2P-group unread waits for native P2P push (closed P2P
groups only poll their list — no message event exists to flag).
NOTE: the WEB DM sidebar stays name-only visually (original call: operator
2026-05-27). Since the sealed-sender cutover (2026-08-23) BOTH clients build
their DM lists from the local decrypted history store, so the old
"web can't decrypt at list time" reason is gone; the web look is now just a
layout choice.
- Native: `src/lib.rs` (dm_new/dm_batch/chat WS handlers), `src/engine/dm.rs` (store glue), `src/gui/pages/chat.rs` (row painters), `src/gui/pages/escape_menu.rs` (nav dot)

### Privacy Tiers + Presence Privacy (both clients, 2026-08-23)
Every user chooses how visible to be, once, at first connect; the DEFAULT is
maximum privacy (Private, Balanced, Open; a fourth, "Spotlight", promised to show a
live stream to viewers and was taken out until that is built, BUG-238). Tiers are data (`data/gui/privacy_tiers.json`, their words keys in en.json), presets over two
real switches: server-enforced presence hiding (never online, no last_seen
WRITTEN, no join/leave/typing signals; new members join hidden until they
choose) and the public member-directory listing (profile privacy JSON). Both
individually overridable in Settings > Privacy in both apps (the website since 2026-11-03,
BUG-237: the level cards, both switches, and its own signed-in connection that tells this server
the presence choice at once; the chat tells each server it connects to). Settings > Privacy says (since
2026-11-03, BUG-235) what each switch hides and what none of them hides: the
name, key and role in a server's people list, the profile on that server, and
channel posts, in the same words in both apps (`privacy.*` keys). Web additionally nudges an
unwrapped seed into the passphrase-protection flow after the chooser. (Its old "relay my calls"
switch is gone: calls go through the server by default, chosen under Settings > Safety > Calls and
voice rooms, docs/user/privacy.md.)
- Native: `src/gui/pages/privacy.rs` (modal + Settings section), relay `privacy_update`
- Web: `web/shared/privacy-tiers.js` (the levels, what each sets, how a choice is kept), `web/chat/chat-privacy.js` (the first-connect chooser, the presence choice told on every connect), `web/pages/settings-privacy.js` (Settings > Privacy); tests `scripts/tests/privacy-web.test.js`
- Server: `src/relay/storage/members.rs` (hide_presence), roster masking in `handlers/broadcast.rs`
- Who sees a field kept for friends, in one key both apps show (BUG-239, 2026-11-03): `privacy.kept_for_friends` (the holder of a friendship pass from you, on that server: every mutual follow, and each person you send a contact request), in both apps' Settings > Privacy and under the website's Profile locks; `profile.network_seen_by` on both Network Profiles; glossary entry "friendship pass"

### Account Export + Erase (both clients, 2026-08-23)
Self-service data sovereignty: download everything the server stores about you
(JSON), or erase it all (typed-name confirmation; messages, uploads + files on
disk, profile, mailbox, vault, listings, membership; the follows graph was removed the next day). Admins must hand
off the admin role first. Works regardless of server feature toggles.
- Native: Settings -> Account -> "Your data"; export lands in `%APPDATA%/HumanityOS/exports/`
- Web: identity block buttons (`web/chat/chat-privacy.js`)
- Server: `src/relay/storage/account.rs`
- After an erase (BUG-135, 2026-10-04): the server remembers for up to a set number of days
  that the account was erased (a one-way keyed fingerprint of the key, the day, and the
  window promised then; default 30 days, at most 100,000 entries, both in Server Settings,
  a longer window never stretching earlier entries), so the account's other devices are told
  and not signed up again by themselves; Connect (native) or Enter (web) under the erase
  note signs up again. One expiry pass culls it with the DM mailbox and message retention
  (start, every 6 h, after a settings change). `src/relay/storage/erased_accounts.rs`,
  `src/relay/storage/expiry.rs`, `src/relay/handlers/sign_ups.rs`

### Upload Metadata Stripping (server, 2026-08-23)
Every uploaded JPEG/PNG/WebP/GIF is stripped of EXIF/XMP/IPTC/text metadata before
the bytes touch disk, losslessly (whole-segment removal, no re-encode), so a
phone photo never publishes GPS coordinates or a camera serial.
- Server: `crates/humanity-protocol/src/strip_metadata.rs`, hooked in `api.rs::upload_file`
- **Could not be cleaned: refused, or sent on the person's signed choice (2026-11-06, BUG-260).**
  A picture whose structure does not walk is refused with 422, the upload routes' one "could not
  be cleaned" code (`upload_rules.rs` `CANNOT_CLEAN`, `PICTURE_UNREADABLE`; videos and HEIC/AVIF
  photos already were), never stored with what it carries (it used to be stored as it came). Both
  apps ask "Send it anyway, or don't send?", "Don't send" first (the chat's attach step for a file
  their own clean could not check, and a question on the server's 422; words `upload_keep.*`).
  `keep_metadata=1` is honoured only with the uploader's own Dilithium3 signature over the file's
  BLAKE3 (`KeepChoice`, the single request's `keep` part, the resumable start's `keep` field), so
  an upload token alone never keeps a file's details. Web: `web/shared/upload-clean.js`
  (`decide`, `keepChoice`, `keepAnswers`, `askSendAnyway`), `web/chat/chat-messages.js`
  (`uploadPrepared`); desktop: `src/gui/pages/chat/attach_step.rs` (`verdict`, `keep_answers`,
  `draw_server_ask`), `attach_send.rs` (`KeepSigner`).
- **Every picture strip is an allow-list (2026-11-30, BUG-442).** Only what a decoder needs to draw
  the pixels stays, read to the file's real end: JPEG keeps SOI, DQT, SOFn, DHT, DAC, DRI, DNL, SOS
  and the scan data to the real EOI, a plain JFIF header and Adobe's header (trailers after EOI, every
  other APPn and comments go); PNG keeps IHDR, PLTE, IDAT, IEND, tRNS, gAMA, cHRM, sRGB, sBIT, pHYs
  and the animation chunks; WebP keeps VP8, VP8L, VP8X (flags cleared), ALPH, ANIM, ANMF. Colour
  profiles go in every format (privacy over slightly truer colour). Both languages are held to one
  fixture of hostile pictures, `tests/fixtures/strip/`. Pictures from other people or the network
  decode through one limited reader, `crates/humanity-protocol/src/picture_decode.rs` (JPEG, PNG,
  WebP, GIF; 64 MiB and 16384 pixels a side; a PNG's iCCP and text chunks stripped before decoding).
- **GIF cleaned too (2026-11-07, BUG-263).** Comment blocks, every application block but looping
  (NETSCAPE2.0, ANIMEXTS1.0; the colour profile ICCRGBG1 012 goes too since 2026-11-30), extension
  blocks the standard does not define (XMP lives in an application block) and bytes after the
  trailer go; the frames, their timing and the plain-text blocks stay byte for byte. A GIF that does
  not walk is refused like any picture (the person may sign Send anyway). The rule every format
  follows is written at the top of `strip_metadata.rs`: only what a decoder needs stays (an
  allow-list since 2026-11-30). The same walk in the relay's strip (`walk_gif`), the desktop's own clean
  (`src/net/file_clean.rs`), the website's (`web/shared/strip-metadata.js` `walkGif`, held to the
  Rust byte for byte by `scripts/tests/strip-metadata.test.js`) and both describes (the attach
  step names a GIF's comment and the place in its XMP).
- **The Files page asks too (2026-11-07, BUG-264).** Add to Files, Shared Files and an item's Edit,
  in both apps, ask "Send it anyway, or don't send?" for a file the clean could not check, with the
  chat's own pieces: the words by key, "Don't send" first and holding the focus (desktop
  `widgets::Button::take_focus`), "Send anyway" sending it exactly as picked with the signed
  choice. Until then they refused it and pointed at the switch. Desktop: `files/add.rs`
  (`Form::anyway`), `files/shared_upload_step.rs`, `files/uploading.rs` (`draw_keep_ask`, after a
  resumable upload from an item's Edit stops with `Event::Unchecked`); web:
  `web/pages/files-add.js` (`startAttach` for an item's Edit), `web/pages/shared-files-upload.js`.
- **And when the server could not clean it (2026-11-07, BUG-275).** A file the app sent cleaned, or
  for the server to clean (the website's HEIC and AVIF photos), that the server still refuses at the
  finish with 422 (`CANNOT_CLEAN`; it stores nothing) gets the chat's question in its own window on
  Add to Files, an item's Edit and Shared Files, in both apps; "Send anyway" uploads the file exactly
  as picked (never the cleaned copy) with the signed choice, to the same place. Desktop:
  `files/resumable.rs` `Event::CannotClean`, `files/uploading.rs` (the question about the record's
  `origin`), `files/shared_files.rs` (`shared_sent`, `shared_ask`), and the one window every such
  question draws (`chat/attach_step.rs` `keep_ask_window`); web: `files-upload.js` (`cannotClean`),
  `files-add.js` (`askAfterServer`, `asPicked`), `shared-files-upload.js` (`send`'s `picked`). Under
  the protected setup the server's words stay, in the chat too since BUG-276.
- **Videos lose when they were filmed; WebM, TIFF, DNG and camera raw files are cleaned or asked
  about (both apps, the relay, 2026-12-08, BUG-470 to BUG-473).** An MP4, MOV or 3GP has the
  creation and modification times in `mvhd`, each `tkhd` and each `mdhd` set to zero where they
  stand, and its `prft` neutralised. A WebM or Matroska loses DateUTC, Title, the file names and
  Tags (Void elements of the same size), and its programs' names are blanked; one with no Segment,
  or cut part way, counts as not checked (asked about; the relay refuses it for a public place). A
  TIFF or DNG loses its GPS IFD, dates, serial numbers, owner, text tags, XMP and IPTC, and its make,
  model and maker's notes (a DNG keeps UniqueCameraModel); a maker's raw file built on TIFF keeps
  those three (it cannot be shown without them) and is asked about, as is any other raw format (not
  read); a BMP goes as it is. On the website a HEIC or AVIF for a room or Files is asked about
  before it leaves ("Send anyway" sends it for the server to clean, never keeping its details); under
  the protected setup it is not sent. So is a video too large to read in the browser (a WebM over
  64 MB, an MP4 with a box over 256 MB), with its own question, since the relay's strip reads both in
  place at any size (2026-12-09, BUG-478: it went up with its details kept). Every format is cleaned
  in place, nothing moving. Strips:
  `crates/humanity-protocol/src/strip_video_metadata.rs`, `strip_tiff_metadata.rs` (new), ported to
  `web/shared/strip-metadata.js`; wiring: `src/net/file_clean.rs` (`clean_matroska`,
  `clean_tiff`), `web/shared/upload-clean.js` (`cleanFile`, `decide`), `src/relay/upload_rules.rs`
  (`finish_file_as`); both describes name the new kinds.

### The relay's log names nobody (server, 2026-12-08, BUG-474)
A sign-in, a disconnect, a member joining, a device being linked, a call or a game join is logged
as what happened, with no key, key prefix, name or internet address. A refusal for too many
identify attempts or new identities from one place carries a short tag of the address (`a-` and 8
hex digits, a keyed BLAKE3 under a key made at random in memory and replaced daily), never the
address. A server's key (a federation peer) may be named; a line that must name a person says why
in a `// log-names-person:` comment (one: the game's move correction). The system log itself is kept 14
days (a journald drop-in `scripts/provision-vps.sh` installs and checks, 2026-12-09).
- Server: `src/relay/client_addr.rs` (`tag_for_log`); the rule held by `tests/relay_log_privacy_lint.rs` (in `just lints`); the 14 days by `scripts/tests/provision-identity.test.js`

### Encrypted Backups (server, 2026-08-23)
Both backup layers sealed at rest (in-process 6h AES-256-GCM `.db.enc`; VPS
30-min script openssl `.db.aes`); machine-local key `data/backup.key` lives
OUTSIDE the backups dir, so traveling backup copies are ciphertext. Crash
recovery decrypts transparently and scans both backup directories.
- Server: `src/relay/storage/backup_crypto.rs`, `scripts/humanity-backup-db.sh`, `scripts/decrypt-backup.sh`

### Server files kept current, and checked (servers, 2026-11-06, BUG-252)
Every file a server runs from outside its checkout (the backup script in /usr/local/bin, the
timers' units, the release follower) is listed with its role and mode, and installed from the
running release's own copy by rename, with a line naming each one replaced: by the deploy on every
push (united-humanity.us) and by the release follower after each update and every hour (any node
that follows releases). `just brief`'s SCRIPTS row compares each server's installed copies with
the repo's over a read-only ssh call. The deploy and the disk guard also clear the build leftovers
in target/, keeping the relay's program and the deploy's markers.
- Servers: `scripts/server-files.txt`, `scripts/install-server-files.sh`, `scripts/check-server-files.js` (`just server-files`), `scripts/relay-follow-releases.sh`, `scripts/clear-build-cache.sh`, `.github/workflows/deploy.yml`

### Saved Servers: add / switch / forget (native, v0.712–v0.714)
Add Server accepts a bare host (assumes https, v0.714); clicking one of a saved server's
rooms switches to it and lands there (reconnects with the same identity; a new connection
lands on #global; v0.712–713), and its name folds or opens its rooms (2026-11-02,
docs/design/chat-channels.md section 5: servers other than the current one start folded);
a small "x" forgets the bookmark. The active server shows "(current)".
- Native: `src/gui/pages/chat.rs` (saved-servers loop + `draw_add_server_modal`)

### System Health Panel (native, v0.720)
Server Settings → admin tab → "System health": read-only live snapshot of the
connected server via its public `/health` + `/api/stats` — status, deployed build
(git commit; a stale deploy is visible in-app), humanized uptime, messages stored,
connected peers. Worker-thread fetch + Refresh. In-app ops slice 1 native parity
(`docs/design/in-app-ops.md`).
- Native: `src/gui/pages/server_settings.rs` (`draw_system_health_admin`), `src/gui/mod.rs` (`SystemHealth`)

### Admin action registry, alert channels, federation panel, admin log (both, 2026-10-22)
Every action a server's admins and moderators can take, as data in
`data/admin/actions.json` (id, label, description, role, inputs, danger level, how
it runs), built into the relay and served at `GET /api/admin/actions`; one signed
route runs any action marked `"run": "here"`, `POST /api/admin/actions/run`
(Dilithium3 over `admin_action\n<id>\n<BLAKE3 of the inputs>`, fresh and used
once; role, confirm word for destructive ones, inputs checked against the entry).
24 run there: alert channels (list, add, change, on or off, remove, test send),
federation (list, add by address or key, trust, pause, resume, re-check key,
remove, connect, federate a channel), member moderation (kick, mute, unmute, ban,
unban, mod, unmod) and the admin log; every other admin chat command and route is
listed. Both apps draw Alert channels, Federation, "Every admin action" (from the
server's own list) and the Admin log from it. Pausing a peer keeps it and its
trust while federation stops. The admin log names the admin by a keyed fingerprint
and never holds a token, an address or the member an action was about. Since 2026-12-17
(BUG-535) it also holds the same moderation done by a typed chat command or the profile's
buttons, and the typed role and name commands. A mute stops posting, changing old lines, reactions,
comments, reviews, calls, voice rooms and live streams, never reading or writing to the server's
admins and moderators (`src/relay/handlers/mute.rs`, BUG-676 and BUG-699), and a mute or a ban ends a
stream already going and takes the person's offers out of the market for as long as it lasts
(Market Directory, below). Coverage:
`tests/admin_action_coverage.rs` (every /api/admin route and chat command is
registered or a named member command) and the runner-table test. The design and
what is left: `docs/design/in-app-ops.md` ("The action registry").
- Server: `src/relay/admin/` (`mod.rs`, `alerts.rs`, `federation.rs`, `members.rs`, `tests.rs`), `src/relay/storage/admin_log.rs`, `src/relay/storage/federation_pause.rs`
- Native: `src/gui/pages/server_settings/` (`admin_api.rs`, `alerts.rs`, `federation.rs`, `all_actions.rs`), `src/gui/state_types/admin_console.rs`
- Web: `web/shared/admin-actions.js`, `web/pages/server-settings-console.js`, `web/pages/server-settings.html`; test `scripts/tests/admin-actions-web.test.js`

### Threads
Reply threads on messages.
- Server: `src/relay/storage/messages.rs` (thread_parent_id, reply_count)

---

## Identity and Security

### The website's script policy: no inline script (web, 2026-11-20)
The site's Content-Security-Policy runs only this site's script files (`script-src 'self'`: no
inline script, no eval, no outside host), so an injected script or onclick never runs. Pages keep
their code in files and their handlers as `data-on-*`, run by a small parsed call language; data
enters a handler through `hosArg`/`hosNum`, text enters markup through `hosEsc`. How:
`docs/design/ui-system.md`, "The web's markup: no inline script".
- Web: `web/shared/safe-markup.js` (data-on runtime that runs only the handlers a page wrote: static ones recorded as the parser builds the page, script-built ones through `hosOn.attr` tokens, BUG-331; hosArg, hosNum, hosEsc, hosOn helpers)
- Policy: `scripts/nginx/humanity.conf` (the site), `src/relay/mod.rs` `csp_value` (a self-hosted relay); `scripts/preview-server.js` sends it in the preview
- Checks: `scripts/tests/inline-script-web.test.js` (no inline script, no data-on-* written by a script, handlers parse, data only through hosArg/hosNum, safe-markup.js first, no handler at a browser name, the policy itself), `scripts/tests/safe-markup-trust-web.test.js` (injected markup runs nothing), `scripts/tests/inner-html-web.test.js` (unescaped markup writes, a per-file ratchet; every page escape helper escapes all five characters)

### Dilithium3 / ML-DSA-65 Identity
Post-quantum cryptographic keypair (Dilithium3 / ML-DSA-65, FIPS 204) IS your identity, derived deterministically from the BIP39 24-word seed. No sign-up, no passwords stored on any server. (Ed25519 survives only as the Solana wallet, its key derived from the seed under its own label since 2026-11-19, and in the hybrid release signature; see the canonical crypto table in `docs/reference/cryptography.md`.)
- Web: `web/chat/crypto.js` (key derivation), `web/shared/pq-identity.js` (Dilithium signing)
- Server: `src/relay/relay.rs` (signature verification), `crates/humanity-protocol/src/pq_crypto.rs`

### A passphrase on the website's key (web, 2026-12-22, BUG-621)
Chat's account menu, Protect Key, sets a passphrase. From then on the browser keeps the key only
sealed with it: the sealed copy is written, read back and opened before the readable one goes. The
first page that needs the key asks for the passphrase, once a visit; the site's other tabs get the key
from the open one, and Not now leaves the page as a visitor's. It locks again when the last tab closes,
after the time chosen in Settings, Security (Auto-Lock Timer), and with Lock now in the Protect Key
window; never during a call. Nobody can open it without the passphrase: the recovery phrase brings the
account back. An account with no passphrase is still kept readable, and Settings says so. The desktop
app's own: "The base service holds the identity, and locks it", below.
- Web: `web/shared/key-store.js` (every page that uses the key loads it), `web/chat/chat-profile.js`
- Design: `docs/design/client_side_identity_keys.md`, "In a browser"
- Tests: `scripts/tests/identity-unlock-web.test.js`

### BIP39 Recovery Phrase
Since v0.1506.0 the 24 words, and the device-link code that carries the same key, start covered
wherever they appear (first run, Settings, the chat, the settings page, the device-link window) and
show only on a 3-second hold of "Hold to show the words" / "Hold to show the code" (v0.1507.0, the
app's hold-to-confirm button; a click does nothing), under a line about streaming and onlookers; they
cover themselves again on switching windows or tabs and each time their screen opens. Covered words
are never drawn. Native `src/gui/widgets/phrase_cover.rs`, web `web/shared/phrase-cover.js`.
While the phrase is typed to restore an identity (first run, Settings), the typed words are numbered
under the box with a count, and a word not on the recovery phrase's list is named by its number
(2026-11-22, `src/gui/widgets/phrase_typed.rs`). Passphrase, PIN and token boxes carry a Show / Hide
eye that hides again when the window closes or the app is left (2026-11-22, native
`src/gui/widgets/secret_field.rs`, web `web/shared/secret-field.js` on every `input[type=password]`).
24-word backup phrase for identity recovery.
- Web: `web/chat/crypto.js` (mnemonic generation/restoration)

What a lost phone keeps and loses, said where the words are shown (2026-12-08, gap C11 (a) and (b)
of `docs/design/mobile-pilot.md`): the first run's recovery phrase step in both apps (native
`src/gui/pages/title.rs` `draw_step_identity`, web `web/chat/chat-onboarding.js` step 1,
keys `onboarding.lost_device` and `lost_device_web`) says the 24 words bring back the account and
the direct messages the server still holds (its `dm_mailbox_ttl_days`, 30 by default), that older
ones lived only on the device, and that deleting the app's data (an uninstall on a phone, clearing a
browser's data for the site) deletes the key. The same is in the Library's "Unfinished software"
and "How your privacy is built". On the website, when the browser will not promise to keep the
site's data (`navigator.storage.persist()` says no, or cannot be asked), a card above the chat's
messages says what that means and what to do, with "Got it" remembered in this browser
(`web/chat/chat-storage-card.js`, shown by `crypto.js` `requestPersistentStorage`; tests
`scripts/tests/storage-card-web.test.js`).

### Key Rotation (REMOVED)
Removed with the post-quantum cutover (Inc5b, v0.265.0): the Ed25519 dual-signed rotation handler is
gone, and keys derive from the recovery phrase, so "rotation" means restoring from a new phrase. The
relay still compiles `src/relay/storage/key_rotation.rs` and keeps the inert `key_rotations` table,
which erasure and export still sweep (`src/relay/storage/account.rs`); both are dead code (checked
2026-12-11, `docs/design/identity.md`).

### Signed Profiles
Profiles are cryptographically signed objects. Any server can cache and serve them.
- Server: `src/relay/storage/signed_profiles.rs`

### Vault Sync
Encrypted cloud backup of settings/keys (AES-256-GCM + PBKDF2-SHA-256 at 600,000 iterations, both web and native).
- Web: `web/chat/crypto.js` (encryption), `web/chat/chat-profile.js` (sync UI)
- Server: `src/relay/storage/vault_sync.rs`

### Rate Limiting
Fibonacci backoff per public key to prevent spam.
- Server: `src/relay/relay.rs`, `src/relay/handlers/chat_rate.rs`
- Flood defense (2026-11-27, docs/design/flood-defense.md): doors by role on the socket. Before sign-in a per-address allowance every claim pays (30 a minute, then a puzzle; a known member's verified sign-in gives its token back) and 8 sockets opening at once (past it the address's own oldest is closed, never a refusal: an address can be a whole onion service, Tor exit or school, revised 2026-11-28 after the review's third round); after the proof allowances by tier (new, member = an account here 30+ days, verified, mod, admin; the owner always no limit) counted by KEY (sign-ins and messages a minute); 20% of the slots kept for known members: past the open share a socket may open into a small proving pool (25 of 500, its oldest closed to make room without a word, two per address past which the address's own oldest goes, a mark adding only a puzzle) with 10 s to prove a known key (60 once asked a puzzle), and a member's verified sign-in at capacity closes the oldest socket that has not signed in (which then cannot sign in), so no unsigned socket can take a member's place; sockets in all at most max_connections + pool + door + peers, LimitNOFILE=65536 in the relay's unit (scripts/systemd-dropins/humanity-relay-open-files.conf); before sign-in every reply and close has a 3 s limit (a socket closed to make room really ends) and a backstop on the live socket count refuses new sockets past the counted ceiling plus half max_connections, never the owner's door; a puzzle never keeps a socket past 90 s; a poisoned lock is recovered, so the owner's door always gets through; under attack (auto at 300 sign-in claims a minute or the open share 90% full, or held on/off) newcomers' challenges carry a BLAKE3 puzzle in 8 parts (1 to 16 bits as set, bound to the challenge's nonce, 60 s; one cap the apps read too, solvers that give up), checked before the Dilithium3 signature; a spent address allowance asks for the puzzle instead of refusing; a failed signature for a known key puts the address under watch (puzzle, never lockout); a key's shape is checked before any state and the tables keep 16-byte digests. Every limit and the attack switch in Server Settings > ADMIN > Flood defense (native) and the Server settings page (web), on the registry's `flood.status`/`flood.attack`/`flood.limits`/`flood.allowance`. Clients solve off the UI thread with a plain notice and Cancel. `src/relay/flood.rs`, `src/relay/admin/flood.rs`, `crates/humanity-protocol/src/puzzle.rs`, `src/net/puzzle_solve.rs`, `src/gui/puzzle_card.rs`, `src/gui/pages/server_settings/flood.rs`, `web/shared/puzzle.js`, `web/shared/puzzle-worker.js`, `web/shared/puzzle.css`, `web/pages/server-settings-console.js` (renderFlood). Replaced `RelayState::identify_rate`; the never-built per-message stamp design (docs/reference/proof_of_work_stamps.md) removed. Algorithm scan: docs/reference/research/2026-11-27-proof-of-work/
- The onion door (2026-11-29, docs/design/flood-defense.md section 5, docs/admin/tor-onion-service.md): with `ONION_PORT` set the relay also listens on 127.0.0.1 (only) for Tor's onion service, taking only connections that begin with the PROXY protocol v1 line Tor writes under `HiddenServiceExportCircuitID haproxy` (read strictly: 107 bytes, exact format, 5 s, TCP6 from fc00:dead:beef:4dad::/96, at most 256 waiting); each Tor circuit then counts as its own address in every per-address limit (the edge, the flood defense, new accounts an hour) at an ordinary address's allowance, never the trusted proxy's tenfold, never "this computer" for reach, no header believed; the main port never reads a PROXY line and an address in Tor's range there counts as none; Files views and downloads and the copyright form's three a day count the whole onion as one person; the new-account table holds at most 50,000 addresses as 16-byte key digests and, full, drops its least recently active address (never a shared count that would lock newcomers out), the drops shown in `flood.status` (`new_accounts`). `src/relay/onion.rs`, `src/relay/client_addr.rs` (`decide`, `bucket`), `scripts/tor-onion-setup.sh` (refuses a port the relay uses before changing anything, backs up the torrc, rewrites only its own three lines in place, checks it, sets ONION_PORT; `scripts/tests/tor-onion-setup.test.js`).
- Per-address limits on every HTTP route (2026-10-22): one edge layer decides the client's address (headers believed only from a trusted proxy, `TRUSTED_PROXIES`, loopback by default) and takes each request from that address's allowance for the route's class (bot, costly, write, upload, read, socket, static); 429 with `Retry-After`, Fibonacci holds for an address that keeps asking; a bounded table. `src/relay/client_addr.rs`, `src/relay/ip_limit.rs`; summary in the admin stats (`ip_limits`)

---

## Push Notifications

### Push Subscribe/Unsubscribe
Web Push API with VAPID keys.
- Web: `web/shared/shell.js` (registers the service worker `/sw.js`, the only registration, and tells it the reuse switch; until 2026-12-18 the worker sat in `/shared/`, covered no page, and the website's subscription never completed: BUG-545), `web/chat/chat-ui.js` (subscribes with the server's key, signed over the endpoint and keys; a refusal shown in plain words, `notifications.push_refused_*`), `web/pages/settings-app.js` (`unsubscribeFromPush`, signed), `web/sw.js` (shows the notice)
- Server: `src/relay/storage/push.rs`, `src/relay/api.rs` (`/api/vapid-public-key`), `src/relay/push_routes.rs` (subscribe and unsubscribe, signed over the endpoint, unsubscribe by the owner only), `src/relay/outbound.rs` (where a push may go: https to a public name, checked at subscribe and at every send through the guarded client's own resolver, BUG-255; the same guard serves link previews), `src/relay/push_send.rs` (the send), `src/relay/web_push.rs` (our own RFC 8291 encryption and RFC 8292 VAPID token on p256, since 2026-11-06; the key is `data/vapid_private.key`)

### Notification Preferences
Per-user DM/mention/task switches, quiet hours and (since 2026-10-31) the two quiet-hours
exceptions, synced to the server (each server the person is signed in to), and honoured by the
server's Web Push since 2026-10-30 (`Storage::wants_push`).
- Web: `web/pages/settings-app.js` (the switches + quiet hours, written "22:00"); the chat's DM cog
  flips the synced DM switch (`web/chat/chat-ui.js` `openDmSettings`)
- Native: Settings > Notifications, `src/gui/pages/settings/notifications.rs` (the whole set, every
  word by key; changes sent to every connected server by `send_synced`); the chat's DM cog
- Server: `src/relay/storage/notification_prefs.rs`

### Desktop and browser notifications (2026-10-30, rung 1 of `docs/design/notifications.md`)
A notice from the operating system (Windows toast, Linux freedesktop, macOS) and a sound, for a
DM or an `@mention`, by ONE rule with a web twin held to shared cases: never for my own messages,
a switch turned off, a muted server or room, everything muted, quiet hours, or the conversation
already on screen; 5-second burst guard. A notice says who it is from, never what was said,
unless the person chooses "Who it is from and the message".
- The rule: `src/notifications/decide.rs` / `web/shared/notify-rules.js`; cases
  `scripts/tests/fixtures/notify-cases.json`; kinds, mute lengths, sounds as data
  `data/notifications/notifications.json`
- The OS notice: `src/notifications/toast.rs` (WinRT `ToastNotificationManager` through the
  `windows` crate, `notify-send`, `osascript`; one worker thread)
- Where messages reach it: `src/engine/notify.rs` (from `engine/mailbox.rs`,
  `engine/bg_connections.rs`, `engine/frame_ws_poll.rs`)
- This device's choices (`config.json` `notifications`): `src/notifications/settings.rs`
- Settings > Notifications: desktop notices, what a notice shows, sound + which + Play, Show a
  test notification, the synced switches, quiet hours, Mute everything, the muted list
- Web: `web/chat/chat-notify.js` (the chat's use of the rule); Settings > Notifications "A notice
  shows" (`notif-show`)

### Mute server, Mute room, Mute conversation, Mute everything (2026-10-30; rung 2 part 1 2026-10-31)
1 hour, 8 hours or until unmuted (lengths in `data/notifications/notifications.json`). Kept on the
device; a server's mute never silences a DM; a conversation's mute (`dm:<key>`, on every server)
stops that person's DMs and contact requests, never a mention of you in a room.
- Native: the active server's cog menu, a saved server's right-click, a room's right-click (a
  parked server's rooms too), a DM's right-click (`src/gui/pages/chat/mute_menu.rs`); the
  bell-with-a-slash mark on a muted server's row and a muted DM's row; Settings > Notifications >
  Muted (Mute everything, every server, room and conversation with Unmute, and the rooms set to
  every line or nothing with Back to mentions)
- Web: the bell on the server's row, and on each room's and DM's row (or a right-click on the row),
  in the chat sidebar (`web/chat/chat-notify.js`); Settings > Notifications > Muted with Mute
  everything and Unmute (`web/pages/settings-app.js` `renderMutedList`)
- Planned (rung 2 part 2): the tray icon's Mute everything menu

### Room levels: every line, mentions and replies, nothing (rung 2 part 1, 2026-10-31)
How much a room notifies, per room on this device, mentions and replies by default; "every line"
is the `room_line` kind (`data/notifications/notifications.json` `level`, `levels`).
- Native: a room's right-click (`mute_menu::level_items`); `config.json`
  `notifications.room_levels`
- Web: a room's bell or right-click; `localStorage` `hos_notify_levels`

### The in-app list: the Notices, a place in the chat (rung 2 part 1, 2026-10-31; a place in the chat 2026-12-18)
The last 100 notices the rule let through (also with the window in front, and with desktop notices
and sound off), each opening its conversation; a burst folds into one entry; seen when the Notices
show; memory only, never written to disk; the message kept only when "What a notice shows" shows
it. THE NOTICES ARE A PLACE IN THE CHAT (2026-12-18, the operator: "Notifications can be a channel
in the chat, like the scratch pad and what not. That way things are in predictable locations."):
a row just under the scratch pad in the chat's list, with the count of unseen ones, on the Chat
page and in the chat box; the list shows where a conversation would, with Clear. The count of
unseen ones is also the chat button's red pill (the bell's place until 2026-12-18), and with no
notice waiting but a conversation unread, its accent dot (2026-12-17, navigation-redesign.md 13.16).
- Native: `src/gui/pages/chat/notices.rs` (`draw_row`, `draw`, `open_entry`; the room id
  `app:notices`, this device's own), the count on `src/gui/widgets/chat_button.rs`; the list
  `src/notifications/list.rs`; snapshot `chat_notices`
- Web: the same place in the chat page's list (`web/chat/chat-notify.js` `mountRow`,
  `openNotices`; `.unified-notices-row`, `.notices-view` in `web/chat/layout.css`), the counts
  told to the chat button (`renderCounts`); `scripts/tests/notify-list-web.test.js` 9 and 10

### More kinds: replies, contact requests, Commons lines (rung 2 part 1, 2026-10-31)
A reply to a line of yours (`reply_to.from`), a contact request newly listed under Requests by a
live DM (never a mailbox page), and a shared room's line from a linked server (`federated_chat`,
live only, its author's `from_key` checked for blocks and for my own), through the same rule.
- Native: `src/engine/notify.rs` (`room_line`, `federated_line`, `contact_request`), raised from
  `engine/frame_ws_poll.rs`, `engine/bg_connections.rs`, `engine/mailbox.rs`
- Web: `web/chat/chat-ui.js` `notifyNewMessage` and its `handleMessage` wrapper;
  `web/chat/chat-privacy.js` (`live` through `ingestContactRequest` / `reachScreenDm`)

### Quiet-hours exceptions (rung 2 part 1, 2026-10-31)
A friend's DM (you follow each other) and mentions or replies may come through quiet hours, both
off by default, synced on the person's server (`notification_prefs.quiet_friends`,
`quiet_mentions`). The server can never apply the friends exception to a DM push (sealed sender):
`NotifPrefs::push_comes_through_quiet_hours`.
- Native: Settings > Notifications, under quiet hours (`src/gui/pages/settings/notifications.rs`)
- Web: Settings > Notifications, under quiet hours (replaced the unread Do Not Disturb section and
  the "Notification Sound" switch, both removed)
- Server: `src/relay/storage/notification_prefs.rs`, the guarded ALTERs in `storage/mod.rs`

### The tray icon, the base service's, and running in the background (rung 2 part 2, 2026-10-31; base service piece 1e, 2026-12-15)
The HumanityOS icon in the notification area (Settings > Notifications, "Show HumanityOS in the
notification area", on by default), made by the base service since piece 1e: a left click is Play;
its right-click menu has Play Project Universe (Show Project Universe while it runs), Open Chat,
Lock or Unlock your identity, Mute everything (the data file's lengths, Settings' own Mute
everything; while muted, the "Muted until 14:00" line and Unmute) and Quit HumanityOS (the game
saves and closes first). Its picture gets a dot for notices not opened yet and a bell with a slash
while muted; its tooltip says both, and when the identity is locked. The game's close button quits
the game; "Keep HumanityOS running in the background" (off by default, needs the icon) keeps the
base service beside the clock after it, with Stay connected's duty. A close from another program
(taskkill) quits the game, saved. When the game stops unexpectedly (any exit code but 0) the icon
stays and says so, offering Start Project Universe again and Open the crash log; after two crashes in
a row, also Go back to the version before (after an update that never worked here), Start with the
simplest settings (`--simplest`: the lowest graphics for that run only, never saved) and Report this
crash (the Bugs page in a window of its own, Send my log open). No icon for a base service a script started (`HUMANITY_TRAY=1` asks for one). Until 2026-12-15 the game
itself hid in the tray ("Closing the window keeps HumanityOS running in the tray"), retired with the
base service.
- Native: `src/base/tray.rs` (the icon, its clicks; `tray-icon` 0.28), `src/base/mod.rs` (`tray_line`,
  the menu lines through the pipe requests' own handlers; `end_if_done`, staying in the background;
  `game_ended` and `crash_log`, a crashed game), `src/base/tool_window.rs` (`BUGS_PAGE`),
  `src/engine/low_impact.rs` (`simplest`, the simplest settings' run),
  `src/notifications/tray.rs` (the look, tooltip, menu and picture, pure), `src/engine/notice_clicks.rs`
  (the game's clicks on its own notices), `src/engine/event_loop.rs` (the loop's wake-up and the
  outside-close hook); Settings in `src/gui/pages/settings/notifications.rs`
- Dev: `HumanityOS --tray <line id>` (a menu line, `state` to read; one JSON line back);
  `debug/notice_request.json` / `notice_done.json` (the window's close, a notice's click, a made-up
  notice, a sandbox setting); `just verify-tray` (two plain launches judged link by link, two
  crashes included)
- Tests: `after_a_crash_the_tray_offers_to_start_again_and_after_two_more` (notifications/tests.rs),
  `the_simplest_settings_lay_the_preset_and_keep_the_persons_frames_and_window` (low_impact.rs),
  `a_crash_log_is_this_runs_when_written_since_it_started` (base/tests.rs)

### One launch, two programs: the base service starts the game (base service rung 1 piece 1a, 2026-12-15)
A plain launch of HumanityOS (a double-click, the Start menu, `just play`) is a short program that
asks the person's base service to start the game, starting the base service first when none runs,
and ends. The base service (`HumanityOS --background`) starts the game as a program of its own
(`HumanityOS --play`), passing on how the launch was made (a person's double-click comes forward, a
script's launch stays behind) and the launch's priority, while it drops to below normal itself. The
game connects back over the local pipe as it starts, so a second launch brings the running game
forward instead of opening a second one. A base service a plain launch started ends when the game
ends; after an update a launch stops an old base service with no game running and starts its own,
or brings forward the old one's running game. When the base service cannot take the game, the
launch runs it in its own process, as before, so a launch always opens it. The game's logs are now
`game.log`, `game.prev.log` and `game-crash.log`, beside the base service's `base.log`. Rigs start
the game directly with `--play` in their sandbox. The game still holds its key and connections
(the design's pieces 1b to 1f move them).
- Native: `src/main.rs` (the plain launch and `--play`), `src/base/cli.rs` `play`, `src/base/mod.rs`
  (`spawn_game`, the game's slot and line, `not_allowed`, below-normal priority),
  `src/engine/base_line.rs` (the game's side), `src/engine/launch_focus.rs` (`HUMANITY_LAUNCH_SHOW`),
  `crates/humanity-protocol/src/pipe.rs` (Play, the line, the stable subset across versions),
  `src/net/local_pipe.rs` (`check_peer`, `Client::reach`)
- Dev: `node scripts/measure-footprint.js --launch` (the proof: launch, second launch, close);
  `scripts/lib/machine-guard.js` `isBaseRun` (the base service is no game);
  `scripts/lib/game-launch.js` adds `--play`
- Design: `docs/design/base-service.md`, section 8, rung 1

### One writer of config.json: the base service (base service rung 1 piece 1b, 2026-12-15)
While the base service runs, it alone writes the person's settings file, so two programs never undo
each other's changes. A settings save in the game, or in one of the base service's tool windows,
sends only what changed since that program last knew the file, as a merge patch (RFC 7396); the
base service applies each change to the file as it is on disk (a Notepad edit, a key no version
knows and the other program's changes all stay), one at a time and in order, and passes it on to
the game and every other window, which take it as their start would (the Settings page's own apply
follows), keeping their own unsaved changes and a mute of this session. A game the base service
did not start sends its settings too. Since piece 1f step 1 (2026-12-16) every desktop game has a
base service: a game started by `--play` (a rig, `just launch-bg`) that finds none starts one for
itself, and starts another if one goes away, sending it the whole of its settings; only a game for
which none can be started, and the phone, which runs none, write the file themselves.
The protected setup's own file stays the game's to write; a tool window now loads it, so the
Chat window keeps to the lock.
- Native: `crates/humanity-core/src/merge_patch.rs` (RFC 7396 apply and diff), `src/config.rs`
  (the store's patches, `route_settings_saves`, `take_settings`, `write_settings_patch`, the apply
  split into `apply_settings` and `apply_start_up`), `src/base/settings.rs` (the one writer),
  `src/base/mod.rs` (`ToBase::Settings`, passing changes on), `src/base/tool_window.rs`,
  `src/engine/base_line.rs` (the game's sender and taking changes),
  `crates/humanity-protocol/src/pipe.rs` (`Settings`, `Saved`, `SettingsChanged`)
- Dev: `node scripts/measure-footprint.js --launch` (the game's setting written by the base service);
  `tests/settings_persistence_lint.rs` (only the base service applies a patch)
- Design: `docs/design/base-service.md`, section 8, rung 1, "1b, built"

### The base service holds the identity, and locks it (base service rung 1 piece 1c, 2026-12-15)
The base service keeps the person's identity unlocked the way they chose it unlocks, and is the only
place that holds it: "Remember on this device" opens it without asking; Quick PIN and Always ask leave
it locked until the person types theirs into its unlock window, a small window of the app's own PIN and
passphrase forms that closes once it is done. Its tool windows take a copy of the one it holds instead
of opening the key store again, and the Chat window's own Unlock opens the same forms in the window and
unlocks every window at once. A lock drops every copy, so the key is wiped from memory: on request, or
by itself after the time the person chose in Settings, Account ("Keep my identity unlocked": until I
sign out or restart the computer, the default, or for a number of minutes after I unlock it), counted
on the wall clock so a computer that slept past it locks within a minute of waking. Until piece 1f the
game holds a key of its own, outside this lock. A phone runs no base service and shows no such row.
- Native: `src/base/unlock.rs` (the holder, the person's choice, the form, the lock-after time),
  `src/base/mod.rs` (`BaseApp::unlock`, `hold`, `lock`, `after_window`, the lock-after check),
  `src/base/tool_window.rs` (a window's copy, the unlock window, the forms over a page),
  `src/config.rs` (`open_identity`, `apply_held`, `lock_after_minutes`), `src/gui/pages/settings.rs`
  ("Keep my identity unlocked"), `crates/humanity-protocol/src/pipe.rs` (`Unlock`, `Lock`, `Unlocked`)
- Dev: `HumanityOS --unlock` and `--lock` (`src/base/cli.rs`); `node scripts/measure-footprint.js
  --launch` (lock, unlock with the same identity, a one-minute lock-after time set in the game);
  `--base-selftest` (locked, the pipe check signs nothing)
- Design: `docs/design/base-service.md`, section 8, rung 1, "1c, built"

### The base service keeps the servers connected and notifies (base service rung 1 piece 1d, 2026-12-15)
With "Stay connected while HumanityOS is closed" on (Settings, Notifications: the phone's own switch,
now on a desktop too, off by default), HumanityOS keeps running quietly after it is closed, with the
person's servers connected, and direct messages and mentions still arrive as the operating system's
notices, with their sound on the Notifications volume. The same rule decides as in the game (the
person's own switches from their server, quiet hours, mutes, the burst guard), and a click on a notice
opens the Chat window on that conversation. The Chat window draws those same connections whenever it
is open. Only one program keeps the connections at a time: the base service lets them go the moment it
starts the game (or a game it did not start says it runs), and connects again when that game ends.
Each connection wakes the program only when something arrives (no 5 ms polling any more, in the game
too: an idle link wakes ten times a second instead of 200), so the base service sleeps between
messages, checking at most every 15 seconds. A base service a script started (a rig) shows and plays
nothing: it logs each notice by kind. Calls ring only while the game is open until piece 1g.
- Native: `src/base/links.rs` (the connections on a page state of their own),
  `src/base/notices.rs` (the rule, the notice, the sound device opened and closed),
  `src/base/mod.rs` (`links_wanted`, `follow_links`, `run_links`, `clicked`, `other_game`),
  `src/base/tool_window.rs` (the Chat window draws the connections; its own state never dials),
  `src/gui/connections.rs` (`auto_connect`, `backoff_tick`, `keep_connections`,
  `next_connection_due`), `src/net/ws_client.rs` (`set_waker`, `wake`, the wait on the outgoing queue),
  `src/engine/notify_act.rs` (the game's own act, split from `engine/notify.rs`),
  `src/gui/pages/settings/notifications.rs` (the desktop's Stay connected row)
- Proof: `node scripts/measure-footprint.js --connections` (a throwaway relay, a scripted second
  person's mention and contact request, the game taking the connections over and giving them back):
  measured 2026-12-15, 28 MB and no processor while connected and idle, each notice within seconds,
  the connections run 21 times a minute while busy and never on a tick
- Design: `docs/design/base-service.md`, section 8, rung 1, "1d in steps" and "1d, built"

### A click on a notice opens its conversation; the in-world banner and the taskbar flash (rung 2 part 2, 2026-10-31)
A click on the operating system's notice opens its conversation (and the window) through the
in-app list's own path. Each notice carries a token naming nothing (this run's id and a number,
`src/notifications/clicks.rs`). In the world with the window in front, a short banner under the
compass shows the notice's own words; with the window behind, the taskbar button flashes.
- Native: Windows through the notice activator, a COM class the running app serves
  (`src/notifications/toast.rs` `win_activate`, `CustomActivator` in the per-user AppUserModelId
  key); Linux through `notify-send --action`; macOS not yet (rung 5). The banner
  `src/gui/widgets/notice_banner.rs` (drawn in `pages/hud.rs`); the cues `clicks::cues`; both from
  `src/engine/notify.rs` `act_on`
- Web: the browser notice's `onclick` focuses the tab and opens the DM or room
  (`web/chat/chat-ui.js`, `chat-notify.js` `openEntry`)

### Task, call and game-event notices; a sound per kind (rung 3, 2026-11-01)
A task given to you or one of yours changed (the relay's `task_notice` to the assignee's keys,
never the person who changed it; a Web Push behind the `tasks` switch, which until then did
nothing), a call ringing (its sound repeating while it rings, withdrawn when the ring ends however
it ends; no banner, the ringing screen is the call's own), and game events per event from data
(crops ripe, water low, short of air, hungry, thirsty), folded so a farm of 2,000 crops ripening
at once is one notice. Each kind's sound, or None, in Settings > Notifications > Sounds; each game
event on or off in "Your home".
- Relay: `src/relay/handlers/task_notice.rs` (`change`, `recipients`, `after_change`, from every
  task path: raw and enum handlers, the bot API), `RelayMessage::TaskNotice`, `PushKind::Task`
  (`storage/notification_prefs.rs`), the Web Push send in `src/relay/push_send.rs`
- Native: `src/engine/notify.rs` (`task`, `call`, `game`, `pump_ringing`, `pump_game_events`),
  `src/notifications/game.rs` (the fold), `src/notifications/toast.rs` (`withdraw`, Windows'
  `ToastNotificationHistory`; Linux a call's notice lasts its ring), `systems::push_game_event`
  (raised by `systems/farming/mod.rs`, `systems/plumbing.rs`, `systems/food.rs`), a click on a
  task notice opening it on the Tasks page (`GuiState.tools.task_open_id`)
- Web: `web/chat/chat-notify.js` (`onTaskNotice`, `ring` / `ringEnded`, `playSound` from
  `/assets/audio/ui/`), `web/chat/chat-voice-calls.js` (the ring through the rule, its old
  service-worker notice removed), Settings > Notifications > Sounds (`web/pages/settings-app.js`
  `renderSoundRows`, `hos_notify_sounds`), `/tasks?task=<id>` (`web/pages/tasks-app.js`)

### The always-allow list for quiet hours (rung 3, 2026-11-01)
The operator, 2026-11-01: "I like the default being calls don't go through on quiet hours unless I
specifically add users to the always allow list." People added from a conversation's menu ("Always
allow during quiet hours"), nobody by default, whose calls and messages come through quiet hours;
said in the quiet-hours control itself; listed in Settings with Remove. Never on a server: it
travels between the person's devices as notes to oneself (`[[hum:quiet-allow:v1]]<key>/on|off`),
the newest note per person winning.
- Native: `src/notifications/allow.rs` (the list and the note, pure), `src/engine/quiet_allow.rs`
  (send, flush, screen), the DM right-click (`gui/pages/chat/mute_menu.rs`), Settings
  (`gui/pages/settings/notifications.rs` `draw_allow_list`)
- Web: `web/chat/chat-notify.js` (`allowed`, `setAllowed`, `screenAllowNote`, the DM bell's
  menu), `web/shared/notify-rules.js` (`allowNoteText`, `allowNoteParse`, `allowApply`), Settings
  (`web/pages/settings-app.js` `renderAllowList`)

### Per-person controls: "Your settings for <name>" on a profile card (rung 1, 2026-11-03)
The operator, 2026-11-03: "We need to add the various controls users can use on other users to the
profile page. Like we need to set file sharing limits, allowed to call during quiet hours, etc."
Design and the whole list (with its later rungs): docs/design/per-person-controls.md. On another
person's card, below their actions and above Report and Block, apart from Moderation and Admin:
Notifications from them (Everything / Only calls, mentions and replies / Nothing; THE rule's
`from_level`, both twins, the shared cases), Calls and messages come through quiet hours (the
always-allow list), Files from them (Use my setting / Always ask / Up to a size without asking /
Never; the file's plan and a big file's question), a friend's Message, Call and Trade ticks (the
"People I choose" choice), and their conversation's mute with Unmute. Each an override of a global
setting, safe by default, enforced on the person's own device, kept by identity on this device,
never told to a server or to the person. Also BUG-244: the card never shows an empty name.
- Native: `src/net/person_controls.rs` (the record, `file_verdict`, the lines), `AppConfig::person_controls`,
  `src/notifications/decide.rs` (`Candidate::from_level`, `Why::PersonLevel`; the data file's
  `person_level` and `person_levels`), `src/engine/notify.rs` (`person_level`), the file's plan
  (`src/gui/pages/chat/attach_view.rs` `Show::Refused`), the offer's question (`src/net/file_offer.rs`
  `question`, `Question::Refused`; `chat/transfer_rows.rs`), the section (`src/gui/pages/chat/person_controls.rs`),
  the card (`chat/modals.rs` `open_profile`, `card_name`, now a scrolling dialog)
- Web: `web/shared/person-controls.js` (`HosPersonControls`, localStorage `hos_person_controls`),
  `web/shared/notify-rules.js`, `web/chat/chat-notify.js` (`personLevel`), `web/chat/chat-dms.js`
  (`privateFilePersonVerdict`), `web/chat/chat-file-transfer.js` (`refusedPerson`), the card's section
  (`web/chat/chat-profile.js` `personControlsHtml`, `wirePersonControls`, `profileCardName`)
- Tests: `scripts/tests/fixtures/person-controls-cases.json` (both twins), `notify-cases.json` (15 new
  cases), `src/net/person_controls_tests.rs`, `src/gui/pages/chat/person_controls_tests.rs` (drawn
  and clicked headless), `src/engine/notify.rs` `every_candidate_from_a_person_carries_their_level_from_the_card`,
  `scripts/tests/person-controls-web.test.js`; snapshots `user_profile_modal`, `user_profile_modal_narrow`

### Notification Actions
Reply and Mark Read buttons on push notifications.
- Web: `web/sw.js` (the service worker, served at `/sw.js`; every file from this site network first, the copy only offline, nothing kept while the reuse switch is on: BUG-545)

---

## Task Board

The kinds of task (docs/design/tasks.md, 2026-11-02): **My tasks**, kept on the person's own
devices and synced between them sealed (below), and **this server's board**, the server's own
shared list (these entries). The Tasks page shows them side by side, one at a time, never merged.

### Tasks of my own (Mine), both apps (2026-11-02, fixes BUG-217)
A person's own tasks, kept on each of their devices encrypted with a key from the recovery phrase
(desktop: `<data>/tasks/<hash>.mine`, AES-256-GCM, written crash-safely; website: one record in
the chat's own IndexedDB, AES-256-GCM), and carried between their devices as sealed notes to
themselves in their own mailbox (`[[hum:task:v1]]`, the block list's own way): a server sees
padded sealed self-mail by day, never that it is a task. The merge is per task, the later change
winning in any order. New task, Add to my tasks (one click on a suggested card), move, priority
and Delete; the board's list never replaces them. A task note from anyone else is dropped, and
neither chat ever shows one as a message. Saved tasks that do not open are kept aside (the
desktop renames the file to `<name>.unreadable-<seconds>`, the website copies the record to its own
key), never written over, and the page says so. The website needs the identity Chat keeps in the
browser (one locked with a passphrase is asked for there as in Chat). Each page's kind
switch says who can see what it shows.
- Native: `src/gui/mine_tasks.rs` (records, merge, notes, file), `src/engine/mine_tasks.rs`
  (add, change, delete, flush, the arrival rule), `src/gui/pages/tasks.rs` (the switch,
  `take_board_list`, `add_chain_task`)
- Web: `web/shared/mine-tasks.js`, `web/pages/tasks-app.js` (`openMine`, `mineAdd`,
  `renderMineBoard`, the page's own mailbox read), `web/shared/pq-relay-auth.js`
  (`getPqTasksKey`, `getPqDmKeys`)
- Tests: `src/engine/mine_tasks_tests.rs`, `src/gui/mine_tasks_tests.rs`,
  `src/gui/pages/tasks_click_tests.rs`, `scripts/tests/tasks-mine-web.test.js`, both held to
  `scripts/tests/fixtures/task-note-v1.json`

### Task CRUD
Create, read, update, delete tasks on the server's board with title, description, status,
priority, assignee (moderators and admins change it, verified people, donors, moderators and
admins comment: BUG-221). The desktop shows the board read-only for now (rung 5 of the plan).
- Web: `web/pages/tasks.html`, `web/pages/tasks-app.js`
- Server: `src/relay/storage/board.rs`

### Task Comments
Threaded comments on tasks.
- Server: `src/relay/storage/board.rs`

### Project Grouping
Tasks grouped by project with color/icon pickers.
- Web: `web/pages/tasks-app.js` (project modal)
- Server: `src/relay/storage/projects.rs`

---

## Stuff: what you own, and where it is

### Your stuff, both apps (2026-12-10, docs/design/stuff.md rung 1)
The operator, reworking the menu for people with low tech skills, asked whether "Stuff" and "Things" could be two pages; the answer kept Stuff (what you have) and dropped Things (a near-synonym with no page of its own), and he chose: "Yes, use Stuff". The **Stuff page** is your real possessions, the real side of the game's Inventory (docs/design/two-realities.md): add a thing by name, then its name, how many (fewer, the number, more), where it is kept (the places already used as one-tap picks), whether it lasts or runs out, who has it if you lent it, and notes; Done, or Delete after "Delete <name>? This cannot be undone." Things are grouped by where they are kept, "No place yet" last; a search reads every word (the borrower too); the filters are All, Lasts, Runs out and Lent out, with how many are shown. One column, so a phone held upright and the TV show the same page. Kept **encrypted on the device, never sent**: a list of what someone owns and where it is kept is a map for a thief. Desktop `<data folder>/stuff/<hash>.stuff` under BLAKE3 `derive_key("hum/stuff/v1", seed)`; the website in IndexedDB `humanity_stuff` under HKDF-SHA-256 info `hum/stuff-web/v1`; locked, nothing is read or written and the page says so; a file or record that does not open is set aside, never written over, and the page says so; a write that fails is said, tried once per change. Each app keeps its own list until rung 2 carries changes between a person's devices as sealed notes to themselves. **The Stuff category** (the ninth, between Life and Apps, cardboard tan `nav_cat_stuff`, a box icon): its page is this list, its row Files (from Chat's), Wallet and Market (from Life's).
- Native: `src/gui/pages/stuff.rs` (`draw`, `draw_list`, `draw_item`, `draw_fields`), `src/gui/stuff_store.rs` (`Item`, `Keep`, `sync`, `save_if_changed`), `crates/humanity-core/src/sealed_file.rs` (the rule every private store shares: `path_in`, `key`, `seal`, `open`, `read_json`, `write`)
- Web: `web/pages/stuff.html`, `web/pages/stuff-app.js`, `web/shared/stuff-store.js` (`openStore`, `clamped`, `groups`, `body`), `web/shared/pq-relay-auth.js` (`getPqStuffKey`)
- Menu: `data/gui/navigation.json` (category `stuff`), `data/gui/theme.ron` (`nav_cat_stuff`), `src/gui/widgets/icons.rs` (`box`)
- Data: `data/i18n/en.json` (`stuff.*`, `nav.stuff*`)
- Tests: `src/gui/stuff_store_tests.rs` (what is added comes back after a restart and the file is encrypted, locked nothing moves, a file another seed sealed is kept aside, another identity reads its own file, a failed write is tried once per change, clamping, places), `crates/humanity-core/src/sealed_file_tests.rs`, `src/gui/navigation_tests.rs` (nine categories, Stuff's row), `scripts/tests/stuff-web.test.js`; snapshots `stuff`, `stuff_phone`

## Marketplace

### Listings
Create and browse marketplace listings.
- Web: `web/pages/market.html`, `web/pages/market-app.js`
- Server: `src/relay/storage/marketplace.rs`

### Native Market Sync (v0.752)
The native Market page speaks the same WS listing protocol as web:
`listing_browse` on view, broadcast-synced list (`listing_new` / `listing_updated` /
`listing_deleted`), Publish via `listing_create` (client-minted id, the broadcast
round-trip is the confirm), Delete on own listings. `GuiListing` mirrors the relay's
`ListingData`; the wire contract is pinned by a frame round-trip test.
- Native: `src/gui/pages/market.rs`, `src/gui/mod.rs` (`GuiListing::from_relay_json`),
  lib.rs WS dispatch arms (`listing_list` / `listing_new` / `listing_updated` / `listing_deleted`)

### Listing Images
Image upload with drag-and-drop galleries (max 5 per listing).
- Server: `src/relay/storage/marketplace.rs`

### Full-Text Search (FTS5)
Search listings by keyword with SQLite FTS5.
- Server: `src/relay/storage/marketplace.rs`

### Reviews and Ratings
Star ratings and text reviews on listings.
- Server: `src/relay/storage/reviews.rs`

### Seller Profiles
Clickable seller names with aggregate ratings and listing count.
- Server: `src/relay/storage/members.rs`

### Buyer-Seller Messaging
"Message Seller" opens a sealed-sender end-to-end encrypted DM with the seller,
prefilled with the listing reference (2026-08-23; replaced the old server-stored
plaintext listing threads, which were also broadcast to every connected client;
the listing_messages table is dropped by migration). The relay stores no
marketplace correspondence.
- Native: `src/gui/pages/market.rs` (Contact card -> `chat::open_dm_conversation`)

### P2P Trading: both people confirm (on Play's Market since 2026-12-20)
Direct player-to-player item exchange with dual confirmation. Not escrow: the server holds nobody's
items (each player's backpack lives in their own game). What guards a trade is that it happens only
when both people confirm, a changed offer clears both confirmations (`update_trade_items`), and the
desktop game will not let you confirm items you no longer carry, withdrawing a confirmation whose
items have left the backpack (`market_trades::tick`). It is on Play's Market (see Play's Market
below), a page of its own until 2026-11-27 and part of Life's Market until 2026-12-20: your trades in
progress, Trade with someone, the trade box, and the finished trades in your trade history, with the
sell orders (`/api/trade/*`) beneath, in both apps. A listing on Life's Market has no Make an offer
any more: its buyer messages the seller. Buying from a sell order only RECORDS the sale (no items and no money move), and the page says so and how to get
the items, a trade with the seller (`market.orders.sale_recorded`; 2026-11-28, BUG-421). The web
page now signs in through `/shared/relay-session.js` for listings and trades alike (BUG-411).
- Native: `src/gui/pages/market_trades.rs` (the band, the open trade, and the relay flow: `tick`,
  `route_trade_frame`, `settle_completed`), `src/gui/pages/game_market.rs`, `game_market/orders.rs`
- Web: `web/pages/game-market.html`, `web/pages/market-trades.js`, `web/shared/market-session.js`
- Server: `src/relay/storage/trading.rs`, `src/relay/relay.rs`
- Tests: `scripts/tests/market-trades-web.test.js`, `src/gui/pages/market_trades_tests.rs`,
  `tests/market_merge_lint.rs` (nothing routes to a Trade page again)

---

## Social

### Organisations: members, roles, invitations, a private directory, a signed audit log (both, rung 1, 2026-11-14)
A group that runs itself, its membership proven by signed entries its members hold, never by a
server table. An `org_v1` founding and an append-only log of `org_entry_v1` changes (invite,
withdraw, accept, remove, leave, assign, role_set, role_drop, listing, settings), each signed with
its maker's Dilithium3 key; every app folds the log the same way (rank: you act only below your own
role; a role grants exactly its permissions). Roles as data: owner, admin, member and custom roles
(`data/orgs/roles.json`, with every permission, the later rungs' ones carried but not yet
enforced). Invitations work only when the invitee signs their acceptance; an invitation carries only
its proof chain, never a private member list. The directory has a level for the list (members,
organisers, anyone) and for each member (named to members, or to organisers only); the record of
changes is for members. Kept encrypted on each member's device (desktop file, browser storage);
the relay refuses `org_` objects. **Rung 2 (2026-11-15):** every change reaches every member, and
your own other devices, as a sealed-sender v2 DM (`[[hum:org:v1]]`) sealed to their checked key card,
queued and kept until sent, at the server's pace, through their "who can reach me" (a member it
cannot reach is named on the page, with Share the latest as the fallback); an invitation reaches the
invitee the same way, and the inviter's app sends a new member the whole log. Entries name what they
follow (`prev`): one that arrives early waits (held), and a removal, demotion or handover voids what
the person it took a role from signed unseen (checkpoints). The owner hands the organisation on
(`transfer`, accepted by the named member with `accept_transfer`; both signatures). Guilds retired into
Organisations. Every action is in the admin action registry as `orgs.*`, `"run": "device"`. The
whole plan and its nine rungs: `docs/design/organisations.md`. **Rung 0, the organisation door
(2026-12-09):** joining (a box on the accept card, ticked by default) gives every member a signed
organisation pass, so that organisation's change notes reach you whatever your message setting, and
nothing else does: the relay checks the pass (`org_pass` on `dm_put`), lets the note in free of the
budget yet still muted and paced, marks it `"door":"org"`, keeps it 7 days and caps each sender's
door bytes a day (`org_mail_ttl_days`, `door_day_mib` in Server Settings); every app takes door mail
into the organisation layer only (never chat, never the board), and only from the organisation the
pass was given for. Me > Updates from members turns the door off for the whole organisation, one
member, or a former member who can still send; a removal writes a removal row at your server
(`cert_revoke` with `org` and a tag), and both apps reconcile their rows (`cert_list`,
`cert_restore`) across your devices. The website's copy moved to IndexedDB, kept as bytes, with
`navigator.storage.persist()` asked. Design: `docs/reference/research/2026-12-08-org-round8/design.md`,
section 3 (v16). **The round-eight review fixes (2026-12-09, BUG-491 to BUG-501):** notes are packed
by bytes with the passes they carry, so no frame passes the relay's limit (at most about 97.5 KB;
what does not fit waits for the next note, and a note left unanswered goes again); the switches and
removal rows hold on the ordinary message path too, and a refused door note never goes round by it;
passes routed to a waiting delivery ride on it; both apps store one sealed record per object,
appended once, and save the small changing state once per batch after a 2-second quiet spell;
"all" is its own switch; a switch row that ran out is written again; the gate drops members who
left and, before joining, anyone but the inviter, a member or the forwarder; the relay states
`door_day_mib` in every `dm_batch` and the reserve is a quarter of it (at most 64 MiB); the relay's
budget map evicts its smallest spender. The pass fixture also holds the pass as the website's
hedged signer made it, and each app's check accepts the other's. **The v16 delivery review's fixes
(2026-12-10, BUG-502 to BUG-514, design v17):** a newcomer's passes are forwarded by the inviter
only until a member holding the pass has answered, then by those members in turn on each resend, so
the inviter going offline mid-join no longer strands it; a refusal other than size puts forwarded
passes back; the relay states the door bytes a key spent today (`door_spent` in `dm_batch` and
`dm_put_ok`) and both apps reckon the reserve from it; only the device that signed the invitation
streams a join (another of the inviter's devices only after a day with nothing signed), held in the
outbox as one stream item per newcomer; notes are packed in linear time (1,000 waiting passes in
milliseconds) and a join is chunked by bytes; the desktop saves its store once per quiet spell
rather than after every send; turning off "all" writes each member's row marked as from "all"; a pass on its last day still
counts; a voided acceptance keeps only the removals after it; the ordinary path drops a non-member;
the relay's budget map is keyed by a 32-byte hash of the sender and evicts its smallest tenth in
one pass; the website names each record by its object id and lets one tab keep the organisations
(a Web Lock; another tab offers "Use this tab"); and the Members page has "Send my pass again" and,
on a restored device, which members it cannot reach yet and until when.
**Rung 3c, the fold learns events and announcements (2026-12-10):** two more changes, `event`
(needs `calendar.edit`) and `announce` (needs `announce.post`), both enforced by the fold in both
apps from rung 3. An event carries an id, a title (1 to 120 characters), either a day (with an
optional last day) or a start and end time, an optional repeat (daily, weekly, monthly, yearly,
until a day or forever), a place (200), details (2,000), a colour and a cancelled mark; the first
entry with an id creates it, each later one replaces every field, and a cancelled event is kept and
marked. An announcement (id, text up to 4,000) is edited or withdrawn by a later one with its id.
A field over its limit is refused as `over_limit`; an unreadable event is refused as malformed. A
removed admin's event the remover had not seen is voided by the checkpoint like any other change.
Settings shows "Changes used: N of 10,000" to every member in both apps. Registry: `orgs.event`,
`orgs.announce`. Events show in the Calendar from rung 3d; this rung keeps them in the record only.
**Rung 3d, organisations' events in the one Calendar (2026-12-10):** both apps' Calendar shows the events of
every organisation I belong to beside my own, ticked to show or hide; an organiser (`calendar.edit`) adds,
edits and calls one off from the Calendar, signed and sent to every member; everyone else reads it. An
organisation's page has a Coming up card (next three events) opening the Calendar on that day (the website by
`/calendar#org=<id>&day=YYYY-MM-DD`, a fragment). The event rules are one set in
`humanity_protocol::calendar` and `calendar-event.js`, which `org.rs` and `org-log.js` now use (no format
changed). See the Calendar entries.
**Rung 3e, answers (2026-12-13):** every member answers each occurrence of an organisation's event Going, Maybe
or Can't go on its card in the Calendar of both apps (changeable; the larger `at` wins). An answer is a light
item, `rsvp`, in the organisation's sealed note (no signed entry, no change of the 10,000), sent to every other
member and my own mailbox, taken only from a current member or my own key, read strictly and alike in both apps
(one bad answer refuses the note's list). The card counts the answers and, on asking, names who answered as the
directory lets me see them (a member listed for organisers only is counted, shown as "a member"). A member's
answers to coming occurrences ride on the note that carries their pass to a newcomer, with no extra note; a
delivery of answers alone waits in the door's reserve. Registry: `orgs.answer`.
**Rung 3g, the organisation's chat and announcements in the one Chat (2026-12-14):** every organisation I
belong to has a row in the Chat's Groups list of both apps (an unread dot; right-click for mute, Open the
organisation and how much the chat downloads a day), opening its conversation under `org:<id>` with the
ordinary rows, replies and composer. A line is a light item, `say`, in the organisation's sealed note (no
signed entry), sealed to every other member and my own mailbox, taken only from a current member or my own
key, read strictly and alike in both apps; a switched-off member's line is dropped on either path; a newcomer
gets no earlier lines and the top of the conversation says so; a blocked person's lines are hidden and ring
nothing. Someone with `announce.post` ticks "Post as an announcement" to sign an `announce` entry instead: the
newest stands in a strip at the top of the conversation, every one is a card in its timeline marked
Announcement, and the organisation's page shows a Latest announcement card. Notices: `org_line` and
`org_news`. Lines are kept one record per line on the device; files are not carried in this chat yet. The
invitation's accept box now says members may send the app "updates, events and group chat (never private
messages)". Registry: `orgs.say`.
- Chat (rung 3g): `crates/humanity-protocol/src/org_chat.rs` (+ `org_chat_tests.rs`: `Line`, `read_list`, `Chat`, `take`, `writer`), web twin `web/shared/org-chat.js` (test `scripts/tests/org-chat-web.test.js`); kept one record per line in `<stem>.<hash>.say` (desktop, sealed, `src/gui/orgs_store_chat.rs`) and `s:<org tag>:<line tag>` records (website, the Chat section of `web/shared/org-engine.js`: `sayLine`, `chatLines`, `unread`, `markSeen`, `linesWaiting`); the conversation `src/gui/pages/chat/org_chat.rs` and `web/chat/chat-orgs.js`; notices `src/engine/org_chat.rs` (two apps end to end in `src/engine/org_chat_tests.rs`); Latest announcement `src/gui/pages/orgs_latest.rs` and `drawLatest` in `web/pages/orgs-app.js`; the note fixture's `say` part (eight notes, 26 strict reads)
- Answers (rung 3e): `crates/humanity-protocol/src/org_answers.rs` (+ `org_answers_tests.rs`: `Rsvp`, `read_list`, `Book`, `take`, `first_open`, `coming`, `tally`), web twin `web/shared/org-answers.js` (test `scripts/tests/org-answers-web.test.js`); kept in `<hash>.answers` (desktop, sealed, `src/gui/orgs_store.rs`) and the `answers` part (website, `web/shared/org-engine.js` `answer`, `answerBook`); the note fixture `scripts/tests/fixtures/org-note-v1.json` `answers` (eight notes, sixteen strict reads)
- Door (rung 0): pass `crates/humanity-protocol/src/pq_crypto.rs` (`build_org_pass`, `verify_org_pass`, `org_pass_serial`, `org_pass_tag`; fixture `scripts/tests/fixtures/org-pass-v1.json`, with `web_pass_text`); relay `src/relay/handlers/door.rs` (+ `door_tests.rs`: `DoorBudget`, `spent_today`, `evict_smallest_tenth`), rows `src/relay/storage/org_rows.rs` (+ `org_rows_tests.rs`), door marks `src/relay/storage/dms.rs`; desktop rules `src/gui/org_door.rs` (+ `org_door_tests.rs`: `gate`, `ordinary_gate`, `keeping_entries`, `turned_lost`, `in_reserve`, `forwarder`, `streams_join`, `set_switch`, `unreached_until`), engine `src/engine/org_door.rs` (`send_pass_again`, `spent_at_relay`), delivery `src/engine/org_mail.rs` (+ `org_mail_tests.rs`: the frame test, the join end to end with the inviter going offline after the first member's answer, the store writes during a join), packing `src/gui/org_mail.rs` (`pack_step`, `pack_notes`, `on_refused`, `join_stream`, `NOTE_BYTES_MAX`, `FRAME_MAX`), pacing `src/net/put_pacer.rs` (`room`), controls `src/gui/pages/orgs_door.rs` (`send_again`, `draw_unreached`), store `src/gui/orgs_store.rs` (one record per object, `.door`); web `web/shared/org-door.js`, `web/shared/org-mail.js` (`packStep`, `onRefused`, `joinStream`), `web/shared/org-store.js` (`recordsToSave`, `recordName` by object id, `holdWriter`, `getRange`), the Door and Delivery sections of `web/shared/org-engine.js`; tests `scripts/tests/org-door-web.test.js`, `scripts/tests/org-mail-web.test.js`
- Rules: `crates/humanity-protocol/src/org.rs` (+ `org_tests.rs`; rung 3c: `OrgEvent`, `event_problem`, `announce_problem`, `is_date`, `OrgState::changes_used`), web twin `web/shared/org-log.js` (`eventProblem`, `announceProblem`, `isDate`, `changesUsed`); frozen cross-language log `scripts/tests/fixtures/org-log-v1.json` (`scripts/gen-org-fixture.mjs`), tests `scripts/tests/org-log-web.test.js`
- Native: `src/gui/pages/orgs.rs` (+ `orgs_tests.rs`), `src/gui/orgs_store.rs`; Chat > Organisations
- Delivery (rung 2): `src/gui/org_mail.rs` (+ `org_mail_tests.rs`, the rules), `src/engine/org_mail.rs` (+ `org_mail_tests.rs`, two apps end to end), web `web/shared/org-mail.js` and the Delivery section of `web/shared/org-engine.js`; marker `CTL_ORG` in `src/net/dm_pq.rs` and `web/chat/crypto.js`; cross-language note fixture `scripts/tests/fixtures/org-note-v1.json` (`scripts/gen-org-note-fixture.mjs`), test `scripts/tests/org-mail-web.test.js`
- Web: `web/pages/orgs.html`, `web/pages/orgs-app.js` (draws the page), `getPqOrgsKey` in `web/shared/pq-relay-auth.js`
- Shared engine (rung 3w, 2026-12-10): `web/shared/org-engine.js` (`window.HosOrgEngine`: the kept copy, the writer lock, delivery and the door, moved out of `orgs-app.js` for the Organisations, Calendar and Chat pages; it uses a page's own relay session when given one; the tab holding the lock writes the state record and sends, and any other tab signs, handing its entry over through a handoff record, so the change is sent once); test `scripts/tests/org-engine-web.test.js`
- Server: the refusal in `src/relay/storage/signed_objects.rs` (`is_organisation_object`), `src/relay/storage/orgs_guard_tests.rs`; registry `data/admin/actions.json` (`orgs.*`)

### Guild System (retired into Organisations, 2026-11-15)
Guilds retired into Organisations on 2026-11-15: see the Organisations entry above and
`docs/design/organisations.md` ("Decided"). A guild's member list sat in the clear on one server, the
shape the privacy hardening removed everywhere else; an organisation's lives on its members' devices.
The Guilds pages (native and web), the guild REST routes and the three guild tables are gone: the
relay drops `guilds`, `guild_members` and `guild_invites` at start, `/guilds` redirects to `/orgs`
(`scripts/nginx/humanity.conf`), and the place Guilds held in Profile's section list and the web
drawer leads to Organisations. Pinned by `tests/guilds_retired_lint.rs` and
`src/relay/storage/orgs_guard_tests.rs`.

### Reputation System
Points, levels, and leaderboard for community standing.
- Server: `src/relay/storage/reputation.rs`

### Safety: who can reach me, Block, reports, warnings, protected setup (dual UI, v0.1465 to v0.1478)
Design: `docs/design/blocking-and-safe-mode.md` (steps A to G, sections 10b to 10h). Settings >
Safety on both clients. **Who can reach me** (v0.1467): one audience per kind (messages, calls,
trades: Nobody, People I choose, Friends, Friends and people in my groups, Anyone), safe by
default, enforced by the relay for everyone, admins included; strangers can send a contact
request that shows only their name. Since 2026-12-20 it goes by itself (operator: "it seems silly
to have this extra step"): when someone's gate refuses your Follow or a message you wrote, the
request is sent once per person with nothing to press (never to someone not taking requests), and
the notice in the conversation, with no button, says so and that the message stays here marked
Not sent (`src/engine/reach.rs` `ask_by_itself`, web `chat-privacy.js` `reachAskIfWanted`; 10c
"Changed 2026-12-20"). **People I choose** (v0.1472): a Message, Call and Trade tick
per friend, carried in the friendship pass (v2, never expires, withdrawn on Unfollow or Block).
**Block** (v0.1468): hides everything from that person, withdraws the pass, they are not told,
synced to your own devices. **Reports the admins can check** (v0.1469): signed reports with the
reported person's own signed DMs as evidence, never a file; Reports page for admins and
moderators; kept 90 days. **Help outside this server** (v0.1472): for a child or someone in
danger, the report dialog shows the emergency number and child-report body for a country the
person picks (`data/safety/outside_help.json`, from two dated findings; for Hong Kong, Macao, mainland
China, Singapore and Taiwan the numbers, and INHOPE's list of hotlines). **The content policy**
(2026-11-20): `docs/legal/content-policy.md`, in the Library as "What Is Not Allowed, and How to
Report It" (what is never allowed, child sexual abuse material first; how to report in the app or
straight to the CyberTipline; what an operator does on a report; what sealed DMs mean), from the
dated finding `docs/reference/findings/2026-11-20-csam-reporting.md`; linked last in Settings >
Safety on both clients (native `src/gui/pages/safety_content_policy.rs`, web
`web/chat/chat-privacy.js` `contentPolicySafetyHtml`), the site footer (`web/shared/shell.js`) and
the rules page. **What is protected, and what is not** (2026-12-08, gap F3 of
docs/design/mobile-pilot.md): `docs/user/what_is_protected.md`, first on the Library's Your Privacy
shelf, in plain words for people new to technology (what is sealed and what is not, what a server
writes down and for how long, the photo details not yet taken out, the recovery phrase is the account and opens old sealed messages, a shared phone, who sees a bug report's sender,
and what nobody can protect, each limit named a law or a platform holder's rule); linked first in
Settings > Safety on both clients (native `src/gui/pages/safety_what_is_protected.rs`, web
`web/chat/chat-privacy.js` `protectedPageSafetyHtml`) and from the first run's welcome step (native
in a window over the setup, `src/gui/bottom_strip.rs` `open_library_doc`; web a new tab). Tests
`safety_what_is_protected_tests.rs`, `scripts/tests/what-is-protected-web.test.js`. **Hide and keep, both apps** (2026-11-20, rung 5): on an open report about a post,
"Hide and keep" beside the other decisions with the decider's signed action, or the relay's reason
it cannot keep a copy and what to do today (native `src/gui/pages/server_settings/reports.rs`,
web `web/chat/chat-held.js`); **Held copies** for admins (native Server Settings > Moderator,
`src/gui/pages/server_settings/held.rs`; web `/held` and the Reports view's button): count, dates,
sizes and the signed log, no contents and no view button; the owner's Legal hold, Destroy now
(asks first), Export (opened on the owner's device straight into one .zip, `src/net/held.rs`,
`web/shared/held-seal.js`) and Restore (opened on the device, sent back in pieces, checked by the
relay against its sealed restore plan, `src/relay/storage/held_restore.rs`,
`src/relay/handlers/held_restore.rs`). **Hide and keep, the relay side** (2026-11-20,
`docs/design/hide-and-keep.md` rungs 1 to 4): a report's `hide_and_keep` decision takes the post,
its pinned copy and its files out of every view (and off linked servers), and keeps its words and
files sealed to the server owner's key card (`crates/humanity-protocol/src/held_seal.rs`, the
"Held copies" row of `docs/reference/cryptography.md`) in `data/held/`, refused without an owner's
checked card; deleted after a year unless the owner places a legal hold, or at once on destroy now;
every action a signed `mod_action_v1` recorded for all admins (`src/relay/storage/held.rs`,
`src/relay/storage/moderation_held.rs`, `src/relay/handlers/held.rs`); the owner's export fetches
only ciphertext (`GET /api/held/{id}/{part}`); public counts at `GET /api/held-count`. **The
server's owner, set in the app** (2026-11-20, `docs/design/hide-and-keep.md` Built): while no key
holds the role the relay prints a one-time claim code to its log and writes
`data/owner-claim-code.txt` (never sent to a client; the data-file routes refuse it even to admins);
**Claim ownership** takes it (desktop: Server Settings > Overview, `src/gui/pages/server_settings/owner.rs`;
website: the chat line, `/claim` alone and the palette's "Claim ownership", `web/chat/chat-owner.js`;
`/claim <code>` in chat on both, sent to the server alone), always compared in constant time, the
right code never locked out by wrong guesses (counted per key and logged), the claimer's key card
required (`src/relay/handlers/owner.rs`, `src/relay/storage/owner.rs`). For the owner,
**Ownership** (the desktop app only: Server Settings > Moderator under Held copies; the website's
Held copies shows who the owner and the successor are and the owner log, read only, and says in
words why owner changes happen in the desktop app: the page comes from the server it would be
checking, the seventh review's M2): **Hand over ownership** and **Name or Remove a successor**, each signed
(`owner_handover`, `owner_successor`, `owner_successor_remove`), the person picked told apart by
their key (a name an honest relay could not list shown as a refused name, and neither handed the
role nor named successor; EVERY handover and naming confirmed by four of the person's fingerprint
groups at positions drawn at random each time, read out by the person FROM THEIR OWN SCREEN, which
the owner types: the owner's page shows only the positions, a mismatch is a warning that refuses
the key on that server (until the desktop app restarts; 24 hours in every browser tab), whoever the
person, no friend or pinned card exempt, the 2026-11-21 third to sixth reviews; every person's own
fingerprint ONLY in Settings > Account in both apps and the website chat's Account and Identity
menu, from the device's own key at startup, with the words that it is shown only there,
`src/gui/pages/settings/own_fingerprint.rs`, web `own-fingerprint.js`; a check prompt drawn only
once its signed action verifies and its signer is the owner the member list shows, and every line
the relay writes into the chat marked as the server's, the sixth review's H1; core `key_card::fingerprint`, `confirm_positions`, `judge_at`,
`names::check`, web `key-card.js` and `names.js`), the owner's device
RE-WRAPPING every held copy for the new recipients' checked key cards, headers alone, never a body
(held seal format v4, key commitment; `src/net/owner.rs` and `src/engine/owner.rs`, core
`held_seal::rewrap_header`; web `rewrapHeader`), the relay taking only a header with the old
commitment and copying every body byte for byte, then waiting for every recipient's own device to
check its own slot of each new header and sign an acceptance bound to the change's round (**Check
and accept**, the desktop app only: Server Settings > Overview; the website draws a line saying the
desktop app does the check, with none of the frame's text, `web/chat/chat-owner.js`;
`src/relay/handlers/owner_accept.rs`, core `held_seal::check_header`) before swapping roles and
folders in one step or none, rollback and carry-out excluding each other
(`src/relay/storage/owner_handover.rs`); every held part route proves its caller by a signature
with its own domain line, in both apps (desktop `src/net/held.rs` `Caller`, website
`web/chat/chat-held.js` `callerHeaders`). A post hidden while a change runs leaves every view at
once, and its sealed copy waits until the change is carried out or rolled back, then is sealed to
the recipients then (`data/held/.waiting-*`, `Storage::held_seal_waiting_in`, the moderator told so
in words; written note first, finished after a stop, idempotent by hide id, sealed at the latest
`WAITING_CAP_MS` after the hide, and counted for every admin in Held copies). Export and Restore
refuse a copy that is not the item chosen, a sibling post of one report included: each item shows
its post's author and time (`held_seal::manifest_is`, `Chosen`).
Held copies are sealed to the owner and the named
successor, who has no powers until they hold the role (no route serves them a copy's bytes);
every admin sees the successor and the owner log. Nobody can kick, ban, mute, demote, game-ban or
erase the owner, nor verify, unverify, mark as donor or release the owner's name
(`refuse_if_owner`, `src/relay/handlers/role_commands.rs`, and the one guarded role write
`write_role_in` under `set_role` and the link redeem). The owner counts as an admin
in every role check (BUG-332's sweep: relay helpers `is_admin_role`/`is_staff_role`, the website's
`web/shared/roles.js`, the desktop's `src/net/roles.rs`, held by `tests/role_gate_lint.rs`). **Calls through the
server** (v0.1470): our own STUN and a room-scoped forwarder on UDP 3478, so nobody in a call sees
another's address. **Calls over TLS on port 443** (2026-12-08, for networks that block UDP or let only web traffic out): the same forwarder also takes TURN over TCP on 127.0.0.1 (`src/relay/call_stream.rs`), reached as TURN over TLS on 443 through nginx's front door, which shares the port with the website by the TLS hello's name (`scripts/nginx/humanity-stream.conf`; `HUMANITY_TURN_TLS_DOMAIN` in provision-vps.sh; relay `TURN_TLS_HOST`); the desktop and phone app open it after 3 s of silence over UDP (`src/net/turn_stream.rs`, rustls, ALPN `stun.turn`), browsers use their own TURN client; both apps say when a call goes over it (`calls.route_tls_line`) and name the network, not the server, when nothing gets through (`calls.unreachable_line`) (native `src/net/call_relay.rs`, `src/gui/pages/chat/call_relay_bar.rs`; web `web/shared/call-connection.js` `routeOfStats`, `web/chat/chat-voice-rooms.js` `noteCallRoute`; docs/reference/research/2026-12-08-calls-over-443/; not live until the operator applies docs/admin/call-forwarder.md "Calls over TLS on port 443"). **How my calls connect** (10p, 2026-10-22): a per-person choice in Settings >
Privacy (desktop) and Settings > Safety (web), words from `data/net/call_connection.json`: Private
(the default, relay only), Direct (this device's own addresses too, found with the server's own
STUN), or Direct also asking a public service the person picks; each choice covers only that
person's address, so Private and Direct people still connect through the relay, and the protected
setup is always Private (native `src/net/call_connection.rs`, `src/net/webrtc.rs` `voice_plan`,
`src/gui/pages/settings/calls.rs`; web `web/shared/call-connection.js`,
`web/chat/chat-voice-rooms.js` `callRtcConfig`). **Warnings on messages and the recovery-phrase guard** (v0.1471): warnings
from `data/safety/warnings.json` checked on the device only; a send holding 4 or more of your
own recovery phrase's words in a row is stopped. **An admin erases another person's data** (v0.1474): admins and the owner only, with the person's name typed to confirm, the same steps as erasing your own account; the erased person is told an admin did it (native `src/net/admin_erase.rs`, `src/gui/pages/server_settings/admin_erase.rs`; web `web/shared/admin-erase.js`; relay `src/relay/handlers/account_erase.rs`). **A report about a group reaches its creator** (v0.1475): a sealed DM the creator's app checks against its own copy of the group, with Remove (which changes the group key first), Block and Dismiss (native `src/net/group_report.rs`, `src/engine/group_report.rs`, `src/net/group_remove.rs`, `src/gui/pages/safety_group_reports.rs`; web `web/shared/group-report.js`; relay the `group_report` exception in `src/relay/handlers/reach.rs`). **Files in private conversations are encrypted** (v0.1476): picked, pasted or dropped files in a DM or a P2P group, on both clients, shown inline under the click-to-load rule (native `src/gui/pages/chat/attach_send.rs`, `attach_view.rs`; web `web/chat/chat-messages.js` `sendAttachment`, `chat-dms.js` `privateFileHtml`); Pin, Edit and React are offered and accepted only in a server's own rooms (BUG-178). **A pass counts once the server took it** (v0.1478, spec 10l): every friendship pass put carries a `ref`, the relay answers `dm_put_ok` or `dm_put_refused` to the sender alone, and only `dm_put_ok` records the pass (relay `src/relay/handlers/dm_answer.rs`; native `src/net/put_answers.rs`, `src/engine/put_answer.rs`; web `web/chat/chat-social.js` `holdPassPut`, `settlePassPut`).
- Native: `src/gui/pages/safety.rs`, `src/net/reach.rs`, `src/engine/reach.rs`,
  `src/engine/block.rs`, `src/engine/report.rs`, `src/net/report.rs`,
  `src/gui/pages/chat/report_dialog.rs`, `src/net/outside_help.rs`, `src/net/warnings.rs`,
  `src/gui/pages/chat/warnings.rs`, `src/net/dm_store.rs` (passes, ticks, block list)
- Web: `web/shared/reach.js`, `web/shared/block.js`, `web/shared/report.js`,
  `web/shared/warnings.js`, `web/shared/friend-pass.js`, `web/chat/chat-privacy.js` (Safety),
  `web/chat/chat-social.js`, `web/chat/chat-reports.js`, `web/chat/chat-warnings.js`
- Server: `src/relay/handlers/reach.rs`, `src/relay/handlers/friend_passes.rs`,
  `src/relay/handlers/reports.rs`, `src/relay/call_forwarder.rs`, `src/relay/call_credentials.rs`, `src/relay/call_stream.rs`
- Data: `data/safety/` (warnings, report reasons, outside help), `data/gui/safety_presets.json`
  (the protected setup, step G, v0.1473: a PIN lock on this device's safety settings, a review of who can already reach it, public rooms and non-friends' pictures hidden, never synced; native `src/net/protected.rs`, `src/engine/protected.rs`, `src/gui/pages/safety_protected.rs`; web `web/shared/protected.js`, `web/chat/chat-protected.js`)

---

## Wallet and Funding

### Solana Wallet
The wallet's Ed25519 key is derived from the identity seed under its own label (`hum/ed25519-wallet/v1`, since 2026-11-19; before, the seed itself was the wallet key). The website shows the address, balances and history, and sends SOL, USDC and NFTs on a server whose owner turned payments on (`wallet_payments`, off at first; BUG-636, 2026-12-22): it asks its own server, which asks Solana. The desktop page shows the address and says sending is on the website's Wallet page (it cannot send yet, BUG-541). Design: docs/design/wallet.md.
- Web: `web/shared/wallet.js` (`walletKeyFromSeed`), `web/pages/wallet.html`, `web/pages/wallet-app.js`
- Native: `src/net/identity.rs` (`wallet_address`), `src/gui/pages/wallet.rs`, Settings > Wallet
- Relay: `src/relay/api_v2_solana.rs` (`/api/v2/solana/read` and `/pay`)

### Coin checker (2026-12-22)
In the Wallet, "Check a coin": paste any Solana coin's address and read, in plain words, who can make more of it,
freeze it, rename it, take it back, charge a fee on every transfer or stop them all, who gets its creator fee and who
can change that, how many there are, which accounts hold the most, and what it trades for with the money really behind
that price. It opens on an example (HOS, with the notice of who earns from it), and what is shown is read again about
once a minute. Facts with what each does not rule out: no score, no link to trade, the same for everybody, and "not known" for whatever could not be read. It needs
no wallet and no unlocking. The largest accounts show only on a server whose owner named a Solana server of their
own (`SOLANA_RPC_URL`). Design: docs/design/wallet.md, "Checking a coin".
- Reading: `crates/humanity-protocol/src/coin_facts.rs` and `coin_facts/`; launch sites, pools, the example, where dollar figures come from and who here earns from a coin: `data/coins/known_programs.json`
- Relay: `src/relay/coin_check.rs` (`/api/v2/solana/read`, `coin`)
- Native: `src/gui/pages/coin_check.rs`, `src/gui/widgets/coin_facts.rs`
- Web: `web/shared/coin-facts.js`, `web/shared/coin-facts.css`, `web/pages/wallet.html`

### Token Swaps (not offered)
Jupiter's terms rule it out (docs/reference/findings/2026-12-22-jupiter-trades.md); the Swap tab says so.

### Staking (shown, not built)
The website's Wallet page lists a wallet's stakes and the validators. Staking and unstaking from it are
not built, and the page says so (2026-12-22, BUG-619).
- Web: `web/shared/wallet.js`

### NFT Support
Lists the NFTs a wallet holds by name (Metaplex) and sends one. Their pictures are on other sites, which the
page does not contact.
- Web: `web/shared/wallet.js`

### Donation Page
Leads with the ways to give (`data/donate/routes.json`): today the maintainer on
Patreon (who receives it personally, not tax-deductible), the card saying so in one
sentence with a badge. The nonprofit Sponsor-a-Can's card was taken out for now on 2026-12-22. Then more direct links, the server's funding goal (no "raised so far": nothing
tracks it) and any addresses it lists, endorsed charities, and the FAQ. Entries with
no link or address are not shown. Native and web read the same four data files.
- Web: `web/pages/donate.html`, `web/pages/donate-app.js`
- Native: `src/gui/pages/donate.rs`
- Data: `data/donate/routes.json`, `methods.json`, `charities.json`, `faq.json`; `data/server-config.json` (funding goal + addresses array)
- Tests: `tests/page_parity_lint.rs` (both sides read all four files: it matches the read calls, the native loader, the startup line and the web fetch, not just a mention of the path), `src/gui/pages/donate.rs` tests (each route's sentence agrees with its tax flag, no route listed twice, never the viewer's own wallet, and, drawn headlessly, no card for a route with no link and no FAQ heading over an empty FAQ)

### Wallet Guide
Step-by-step beginner guide for all wallet operations (receive, send, buy, sell, tokens, backup, glossary).
- Web: `web/pages/wallet-guide.html`, `web/pages/wallet-guide-app.js`
- Access: "?" help icon on wallet page tab bar

### Admin Donation Address Management
Admin settings UI for adding, editing, removing, and reordering the addresses for tips shown on the Donate page.
- Native: `src/gui/pages/settings.rs` (Donation Addresses section)

---

## Civilization Dashboard

### Live Community Stats
Aggregated population, infrastructure, economy, resources, social, activity metrics. Shown on the Mission
page's Where we stand on both apps (see Mission, under Web Tools and Utilities); the website's own
/civilization page was folded into /mission on 2026-12-17, as the desktop's was in v0.1147.
- Server: `src/relay/storage/civilization.rs`, `src/relay/api.rs` (`GET /api/civilization`)
- The population's role counts are the roles the relay enforces (`user_roles`, read as the member directory reads it; BUG-564, 2026-12-19); neither app draws them yet.

---

## Web Tools and Utilities

### The front door (the website's front page, 2026-11-02)
A title screen with tools in it, adopted by the operator on 2026-11-02 ("Let's do it"), in place of the
seven-screen picture-book page: the mission in a line, what HumanityOS is (the tools and the game), one
search box that reads plain words, one question, "What brought you here?", its seven choices shown at once
(no button in front of them since 2026-12-22), eight buttons to the in-depth areas under
"Or go straight to", and one row of update cards (as many as fit at 220 px, at most nine; a swipe row on a
phone). Each choice has one first thing to open (Grow food has a second, for someone whose plant looks sick) and its quest chain
sharing the ticks of the Tasks page's suggested cards. The standard 1,100 px column. No chat on the page (the operator:
"Let's exclude it from the front page"); the Chat button opens the chat. The welcome step for a
visitor the chat sent here (`?welcome=1`) is part of it, and follows only a `?return=` of this site
(BUG-227).
- A signed release's card is dressed its own way: the theme's verified colour on its band, a faint wash,
  and a "Signed" mark with its hint (the operator: "when I sign its widget dressing is slightly
  different"). The server decides "signed" by checking the release's signatures itself.
- Web: `web/pages/index.html`, `web/pages/index-app.js`; the rules and the card: `web/shared/front-door.js`,
  `web/shared/update-card.css`
- Data (rows, not code): `data/front_door/config.json` (the card rule's numbers), `destinations.json` (the
  buttons, each with the desktop page it opens), `goals.json` (the choices), `search_words.json` (words
  that mean the same: "diarrhea" finds the guide that says "diarrhoea"; and since 2026-12-22 every plant's name
  from `data/plants.csv` finds the guides for a plant, so "my basil is dying" finds Watering and Irrigation)
- One matching for every guide search, on the website and in the desktop app, its Library and its How-to
  page: `web/shared/plain-words.js`, `crates/humanity-core/src/plain_words.rs`; the examples both must find:
  `tests/fixtures/plain-search-cases.json`; a guide's own words for what it answers: `search` in
  `data/library/catalog.json` (2026-12-22). Chinese has its own rows for a sick plant and its own examples
  (`plain-search-cases.zh.json`), and words that a person is in danger decide the answer alone in both languages (`alone`)
- Server: `GET /api/front-door`, `GET /api/releases` (the Devlog), `POST /api/release-signature`
  (`src/relay/front_door.rs`, table `release_signatures` in `src/relay/storage/front_door.rs`); the check
  is `crates/humanity-protocol/src/release_signature.rs`, the desktop updater's own; `just sign-release`
  sends each signed pair, `just send-release-signatures` retries or backfills
- Tests: `scripts/tests/front-door-web.test.js`, `src/relay/front_door_tests.rs`,
  `crates/humanity-protocol/src/release_signature_tests.rs`
- Not yet: the desktop's Humanity overview sharing the buttons and the card (design rung 5)
- Design: `docs/design/front-door.md`

### Devlog (every release, one card each)
The update cards a page at a time from this server's `GET /api/releases`, signed releases marked as on the
front door. Since 2026-11-02 it never asks GitHub's API from the visitor's browser (which sent every
visitor's address to GitHub); each card's Release notes link opens that release's notes on GitHub.
On both apps since 2026-12-17: the desktop's Devlog page draws the same card (its own widget) from the
connected server, and both read the Follow line from one file.
- Desktop: `src/gui/pages/devlog.rs` (in the Humanity row), the card `src/gui/widgets/update_card.rs`
- Web: `web/pages/devlog.html`, `web/pages/devlog-app.js`
- Data: `data/devlog/follow.json` (where to follow the releases; `tests/page_parity_lint.rs` holds both apps to it)
- Tests: `src/gui/pages/devlog_tests.rs`, `src/gui/widgets/update_card.rs` (its tests), `scripts/tests/front-door-web.test.js` (11, 11b)

### Roadmap (where HumanityOS is going, by theme)
`data/roadmap.json`, written from docs/ROADMAP.md by `scripts/roadmap-to-json.js` (the list the maintainers
build from): the newest three update cards at the top with Every update (the Devlog), how much is done, a
filter by status, the Right now queue, each theme with its progress (its header folds it) and Recently
shipped. On both apps since 2026-12-17: the desktop's Roadmap page reads the same file, re-read when it
changes on disk, and the website's page took its words from en.json (`roadmap.*`), which it had written in
English in its script until then.
- Desktop: `src/gui/pages/roadmap.rs` (in the Humanity row)
- Web: `web/pages/roadmap.html`, `web/pages/roadmap-app.js`
- Data: `data/roadmap.json` (`tests/page_parity_lint.rs` holds both apps to it)
- Tests: `src/gui/pages/roadmap_tests.rs`, `scripts/tests/front-door-web.test.js` (11c)

### Mission (why HumanityOS exists, and where the work stands)
The Mission Dashboard: the mission in a line and its two scopes (for you, for all of us), Start here, why
it exists, early days, the five things the mission ends, three folds (why it is built this way, what it
protects, built for every situation), how we get there, Where we stand in the connected server's live
numbers (`GET /api/civilization`: members, online, messages, channels, projects, listings, trades, tasks
done, and the activity lines; Refresh asks again), and Be part of it. The essay Humanity's Mission and the
Humanity Accord open in the Library; this page holds no copy. Its own page on both apps since 2026-12-17
(the desktop's Humanity page until then; the website's /mission forwarded to the essay, and its
/civilization showed the numbers, both taken in).
- Desktop: `src/gui/pages/mission.rs` (in the Humanity row)
- Web: `web/pages/mission.html`, `web/pages/mission-app.js`
- Tests: `src/gui/pages/mission_tests.rs`, `scripts/tests/mission-web.test.js` (the two pages' words in the same order, the same tiles from the same answer)

### Rules (this server's rules, takedowns and appeals)
The rules, who moderates and what each power does (the table of powers, from the enforcing code), the
ladder and bans, how to report, takedowns (the log and the copyright form), legal notices (who receives
them, from the server's own record), appeals (including a route while banned), what is not built yet, and
how the rules change. One file for both apps since 2026-12-17: the desktop draws it, and the website's page
is the same file written as plain HTML (a rules page must read with JavaScript off).
- Desktop: `src/gui/pages/rules.rs` (in the Humanity row; the takedown log and form open on the Files page)
- Web: `web/pages/rules.html` (its words written by `node scripts/gen-rules-html.js`)
- Data: `data/rules/page.json`, its words `rules.*` in `data/i18n/en.json`
- Tests: `src/gui/pages/rules_tests.rs`, `scripts/tests/rules-web.test.js`

### People (who is on this server, who looks after it, who builds HumanityOS)
The people on the connected server, in five parts: its counts (in the directory, connected, in the world;
`GET /api/server-info`); who looks after it (who runs it, from `GET /api/server-operator`, and the admins
and moderators who chose to be listed, `GET /api/members?staff=true`, with their real roles, and one press
to Rules for what each can do); the member directory (`GET /api/members`: only members who chose to be
listed, searchable by name; a name opens the chat's person card on the desktop, and each row's Look up
fills the box below); Look someone up (your own DID, then a DID's key, trust score, AI status and
credentials from the four `/api/v2` questions); and who builds HumanityOS (the contributions log from
`data/contributions.json`, Credits and Thanks in the Library). Its own page on both apps since 2026-12-19:
it took in the Identity page (desktop) and `/identity` (website), the Humanity row's Directory, and
Settings > Credits' contributions log (the licences stay there).
- Desktop: `src/gui/pages/people.rs`, `people/look_up.rs`, `people/credits.rs` (in the Humanity row)
- Web: `web/pages/people.html`, `web/pages/people-app.js`
- Server: `src/relay/api.rs` (`get_members`, `?staff=true`), `src/relay/storage/members.rs`
  (`get_listed_staff`; every directory row's role read from `user_roles`, the roles the server enforces)
- Tests: `src/gui/pages/people_tests.rs`, `scripts/tests/people-web.test.js` (the same words in the same
  order, the same answers drawn the same way), `src/relay/storage/members.rs` and
  `src/relay/handlers/profile_tests.rs` (the roles and the staff list)

### The Humanity page (the row's hub)
What the H opens: one card per page of the Humanity row (Mission, Governance, Laws, Rules, People,
Donate, the Roadmap, the Devlog, the Humanity Accord), each saying what its page is for and opening it.
The same cards on both apps from one file since 2026-12-17; a page added to the row is one more card in
the file (a test fails while a page of the row has none).
- Desktop: `src/gui/pages/humanity.rs`
- Web: `web/pages/humanity.html`, `web/pages/humanity-app.js`
- Data: `data/humanity/cards.json` (`tests/page_parity_lint.rs` holds both apps to it)
- Tests: `src/gui/pages/humanity_tests.rs`, `scripts/tests/mission-web.test.js` (4)

### robots.txt and the sitemap (2026-11-02)
Search engines kept off the server's API, the uploads, the release binaries and a person's own pages,
and pointed at the public pages; every `/api/` answer, uploaded file and Files item page also carries
`X-Robots-Tag: noindex` (`src/relay/mod.rs` `keep_out_of_search`). AI training crawlers are treated like
any other until the operator decides (the comment in robots.txt says where the line goes).
- Web: `web/robots.txt`, `web/sitemap.xml` (written by `node scripts/gen-sitemap.js` from
  `data/site/public_pages.json`), placed at the web root by `scripts/sync-web-root.sh`
- Test: `scripts/tests/robots-web.test.js`

### Descriptions and share previews on every page (2026-11-07)
Every website page people can reach carries a one-sentence description and a share preview (og:
title, description, url, image, type; twitter:card), written into each page's `<head>` because
crawlers and social sites do not run scripts. One generator writes them from data; nothing is
hand-copied. Design: `docs/design/privacy-notice.md` section 6.
- Web: `scripts/gen-page-meta.js` from `data/site/page_meta.json` and `data/i18n/en.json`
  (`page_meta.*`, `page_titles.*`); the shared picture `web/shared/social/og-banner.png`
- Test: `scripts/tests/page-meta-web.test.js`

### The 404 page (2026-11-07)
Our own page for an address that is not here, in plain words with a way on, in place of nginx's
default page; nginx no longer names its version (BUG-277; the live server needs the operator's
commands in BUG-277). The desktop app has no addresses, so no 404.
- Web: `web/pages/404.html`; `scripts/nginx/humanity.conf` (`error_page 404`, `server_tokens off`)
- Test: `scripts/tests/not-found-web.test.js`

### The privacy policy (2026-11-07)
What the server keeps about a visitor or a member, why, for how long, who can see it and how to
erase it, true to an inventory read from the code, with the known gaps named (BUG-278 to BUG-284).
The law behind it: `docs/reference/findings/2026-11-07-privacy-notice.md`.
- Native: the Library's "Your Privacy" shelf ("Privacy: What This Server Keeps About You",
  `docs/outreach/privacy_policy.md` copied to `data/library/privacy_policy.md`)
- Web: `/privacy` (`web/pages/privacy.html`, `privacy-app.js`) drawing the same file; linked from
  every page's footer (`web/shared/shell.js`) and the front door; in the sitemap
- Evidence: `docs/design/privacy-notice.md`

### Who runs this server, and the privacy page's own section (2026-11-30)
Each server says who runs it: its OWNER (only the owner, not an admin) fills in who is responsible
(a person's or a group's name), one address for privacy questions and legal notices, the country its
computer is in, and the regulators people may complain to (picked by country from
`data/server/regulators.json`: the Philippines' National Privacy Commission, Singapore's PDPC). The
privacy page opens with that server's section: the eight items of the Philippines' Data Privacy Act,
Section 16(b), as they apply to this software, with the server's own numbers (private-message
mailbox days, room retention, the erased-account record, reports), what a court order can and cannot
reach, and each regulator's notes (the Philippines: SIM registration, and the unsettled six-month
log question). Unfilled, it says "This server's operator has not said who they are yet", never a
blank. The rules page gets rule 8 (the RA 11930 terms line: no sharing, streaming or live-streaming
of child sexual abuse material) and where legal notices go. The law: the four
`docs/reference/findings/2026-11-30-*.md` findings.
- Relay: `src/relay/storage/server_operator.rs` (the record, the regulators file, stored as
  `server_settings.operator`), `src/relay/admin/operator.rs` (the registry action `operator.set`,
  role `owner`), `src/relay/server_operator.rs` (`GET /api/server-operator`, public); tests
  `src/relay/server_operator_tests.rs`
- Native: Server Settings > Overview > Who runs this server
  (`src/gui/pages/server_settings/operator.rs`): the notice for everyone, the form for the owner;
  phone scenes in `src/gui/phone_path_tests.rs`
- Web: `web/shared/server-operator.js` on `/privacy` and `/rules`; the form is `operator.set` in the
  admin page's Every admin action; test `scripts/tests/server-operator-web.test.js`
- Owner docs: `docs/admin/SELF-HOSTING.md` ("Say who runs your server"),
  `docs/admin/breach-plan.md`, `docs/admin/court-orders-and-removals.md`; provisioning keeps nginx
  logs about 3 days (`scripts/provision-vps.sh`)

### File Browser/Editor
Tree navigator for data/ directory. Built-in viewers for text, JSON, CSV, markdown, images, audio, video.
- Web: `web/pages/files.html`, `web/pages/files-app.js`
- Server: `src/relay/storage/files.rs`, `src/relay/api.rs`

### Calculator
Arithmetic (the functions over the keys, with keyboard support and history), a unit converter and a
currency tab. Sums follow the app's own rules (Calculator Page, below).
- Web: `web/pages/calculator.html`, `web/pages/calculator-app.js`; the sums: `web/shared/sums.js`

### Calendar/Planner
Month, week and day views of MY OWN EVENTS (since 2026-12-10, organisations rung 3a, docs/design/organisations.md
section 8c): add, edit and delete an event with its title, day or start and end time, place, repeat (daily,
weekly, monthly, yearly, until a day), reminder choice (it rings since rung 3f, below), colour and details.
The events are the record the desktop keeps (`web/shared/calendar-event.js`, the twin of
`humanity_protocol::calendar`), sealed in this browser per identity (`web/shared/calendar-mine.js`: the Tasks
store, IndexedDB `humanity_dms` / `meta`, AES-256-GCM under `hum/calendar-mine-web/v1`); without the identity
Chat keeps in this browser the page says my events open with it. The old localStorage store is gone (no
migration). Quests with a due day still show as chips.
**Between my own devices (organisations rung 3b, 2026-12-14, docs/design/organisations.md 8c.6):** each change to
my own events goes to my other devices, desktop or website, as my tasks do: a note to myself
`[[hum:cal:v1]]{"events":[...]}`, signed and sealed to my own key, in my own mailbox (`calendar-mine.js`
`notesOn`, on the page's relay session, which the organisation engine now shares); my other devices' notes are
merged in (the later change wins, a deletion stays). A change waits in the sealed record (`unsent`) until its note
went, so a closed page or no connection loses nothing. Only the events travel: the ticks, the reminder choices and
what rang stay in this browser. The page says so in one line, with the 30 days a mailbox keeps mail. The Chat tab
swallows these notes; the chat's old device-to-device Sync no longer carries the calendar.
**Organisations' events (rung 3d, 2026-12-10):** the organisations I belong to show in this same Calendar
(no calendar page of their own). A row of ticks above the views shows or hides each calendar (Mine, then each
organisation A to Z; the choice kept, sealed, with my own events, `hidden`); each event says which calendar it is
in; an organisation's event opens read-only ("Only the organisation's organisers change this event.") unless my
role holds `calendar.edit`, which gives Save and Cancel event (after a hold) or Put it back on, each signed as an
`event` entry through the shared engine and sent to every member and my own mailbox; the form's Calendar choice
puts a new event in mine or such an organisation's (absent when there is none). The page starts the organisation engine (`web/shared/org-engine.js`) like the
Organisations page; in a tab that does not keep the organisations it reads what the keeping tab wrote, hands
its change over, and waits in the background to keep them once that tab closes. `/calendar#org=<id>&day=
YYYY-MM-DD` (the Organisations page's Coming up link, in the fragment, never sent to a server) opens that day
with that organisation shown. Every view's days are worked out once a render (`web/shared/calendar-orgs.js`
`buckets`, the zone read per year by `frameZone`, its last span remembered for the render): 1,000 weekly events
over a month's 42 days in about 0.5 ms in Node.
**Answers (organisations rung 3e, 2026-12-13):** an organisation's event opened in the form offers Going, Maybe
and Can't go for the occurrence clicked (mine marked), the members' counts ("2 going, 1 maybe, 0 can't go") and
Who answered, unfolding into each member's line ("a member" for one listed for organisers only); none for my own
events or one called off. Answering goes through the engine's `answer`, kept and sent to every member.
**Reminders (organisations rung 3f, 2026-12-14, docs/design/organisations.md 8c.4):** my own events with a
reminder, and an organisation's events whose occurrence I answered Going or Maybe to, ring at the time chosen:
an organisation's event's Remind me sits beside the answers (kept in this browser only, sealed with my own events
as `org_remind`; until one is picked, `org_remind_default` in `data/calendar/event_form.json`, an hour). They
ring only from an open Chat tab, one tab at a time (`web/chat/chat-reminders.js`, the Web Locks lock
`calendar-reminders:<identity>`), once a minute, through the chat's notices (kind `event_reminder`, scope
`device`: only Mute everything and quiet hours stop it; its sound set in Settings > Notifications > Sounds); a click
opens the Calendar on that day. Each occurrence rings once: what rang is kept sealed with my own events (`rang`,
forgotten a day after it started), so reopening the tab does not ring it again; one quiet hours held back rings when
they end. Nothing is sent to any server. An organisation's events and answers are read from the organisations'
store without keeping it (`HosOrgEngine.peek`), as fresh as the Organisations or Calendar page last left them.
The rules: `web/shared/calendar-remind.js`, the twin of `humanity_protocol::calendar_remind`, both held to
`scripts/tests/fixtures/calendar-remind-v1.json`.
- Web: `web/pages/calendar.html`, `web/pages/calendar-app.js`, `web/shared/calendar-event.js`, `web/shared/calendar-mine.js` (rung 3b: `noteTexts`, `parseNote`, `notesOn`, packed, sealed and opened by `web/shared/mine-tasks.js` `packNotes`, `sealSelfNote`, `openSelfNote`), `web/shared/calendar-orgs.js` (rung 3d: `calendars`, `buckets`, `frameZone`, `comingUp`, `link`, `parseFragment`, `orgEventFrom`), `web/shared/calendar-remind.js` and `web/chat/chat-reminders.js` (rung 3f)
- Data: `data/calendar/event_form.json` (the reminder and colour choices, and an organisation event's default reminder, both apps)
- Tests: `scripts/tests/calendar-event-web.test.js`, `scripts/tests/calendar-mine-web.test.js`, `scripts/tests/calendar-orgs-web.test.js` (rung 3d, on the real engine: member and non-member, read-only without calendar.edit, adding sends to every member, ticks kept, the fragment link, two tabs, the budget), `scripts/tests/calendar-remind-web.test.js` and `scripts/tests/chat-reminders-web.test.js` (rung 3f: once at its time and not after reopening, Going or Maybe only, quiet hours, no frame sent, the click), `scripts/tests/calendar-notes-web.test.js` (rung 3b, real crypto: the desktop's note bytes, the strict cases, only sealed puts to my own key, a change kept until it goes, my other device and never anyone else's, only the events travel, BUG-466, the chat swallows a note, the page's wiring) and `scripts/tests/p2p-sync-own-devices.test.js` (the calendar out of the old Sync), harnesses `scripts/tests/calendar-page-harness.js` and `scripts/tests/org-tabs-harness.js`, fixtures `scripts/tests/fixtures/calendar-event-v1.json` (both apps read and write it to the same bytes) and `scripts/tests/fixtures/calendar-note-v1.json` (rung 3b's note, both apps)

### Notes/Journal
Local-first note editor with auto-save, search, markdown preview, export, and a log of dated entries.
Kept in this browser encrypted per identity since 2026-12-17 (BUG-534): notes and log are one record per
identity in IndexedDB `humanity_notes`, sealed under `hum/notes-web/v1` (`getPqNotesKey`); a record
that does not open is copied aside, never written over; locked (no key opened here), the page says so and
shows nothing. A note can also be locked with a passphrase of its own. Two open tabs lose nothing of each
other's (each save reads and merges first, the Stuff page's rule). Before that both sat in plain text in
localStorage, no longer read (no migration); they left the own-device sync and the Settings backup with it.
Since 2026-12-21 it looks like the desktop's Notes (web-native-parity.md rung 4): the side panel's cards and
count, the title box with Saved or Unsaved changes, B and I, the counts and when it changed, and Delete Note
asking in its own row.
- Web: `web/pages/notes.html`, `web/pages/notes-app.js`, `web/shared/notes-store.js`
- Tests: `scripts/tests/notes-web.test.js`, `scripts/tests/notes-look-web.test.js` (the look)

### External Catalog (the Apps page's programs and help)
Free open-source programs and real-world help services, with search and filters: the Apps page's Other programs,
Help and Services on both apps (see Apps Page above).
- Web: `web/pages/apps.html`, `web/pages/apps-app.js`
- Data: `data/external/catalog.json` (tools+services merged 2026-07-30)

### Resources Page (retired 2026-07-30)
45 curated real-world resource links (education, health, housing, etc.) + in-game guides. Retired into
the Tools page's one catalog, `data/external/catalog.json`; `web/pages/resources.html` (removed) and
`web/pages/resources-app.js` (removed) are gone.

### Glossary / Dictionary System
150+ terms with definitions. Web: searchable tooltip overlay on all pages.
Native (v0.989): a Dictionary section in the Library (search + category
filters + term cards) plus a "Define words" toggle on every Library
document - click any word for its definition, dictionary hits underlined.
- Web: `web/shared/glossary.js`
- Native: `src/gui/glossary.rs`, Dictionary + define mode in `src/gui/pages/library.rs`
- Data: `data/glossary.json`
- Glossary marks in page words (2026-10-23): `[[term]]` in `data/i18n/en.json` draws
  underlined on both apps with the definition card on hover (desktop
  `src/gui/widgets/glossary_text.rs`; web `[data-term]` spans, click or Enter pins,
  Tab reaches it). Checked by `scripts/tests/glossary-terms.test.js`.

### Library Tags (v0.1305)
Cross-cutting filter chips on the Library, in both clients, grouped by four
axes: reality (real life / in the sim), domain (food, water, power, making,
materials, governance, mission, project), kind of document (guide, reference,
safety critical) and audience (start here, server operators, contributors,
technical, AI participants). A category is the ONE shelf a document sits on;
tags are every other way somebody might look for it, so a doc reachable under
"Making and Repair" is also reachable under "Safety critical". Picking a chip
narrows the rail without changing what is open; categories that end up empty
are hidden; the open document shows its own tags, and clicking one jumps to its
siblings.
- Taxonomy: `data/library/catalog.json` (categories + per-doc tags, the source
  of truth), `data/library/tags.json` (the vocabulary)
- Generated manifest: `data/library/index.json` via `scripts/build-library.js`,
  which FAILS the build on a tag the vocabulary does not define
- Native: `src/gui/pages/library.rs`, loader in `src/gui/mod.rs` (`load_library`)
- Web: `web/pages/library-app.js`, `web/pages/library.html`

### Library Things: the catalog of every thing (rung 1, 2026-12-08)
"Things" in the Library rail, in both apps: every thing the game's data holds (plants, creatures,
items, attachments, mounts, parts, recipes, materials, elements, alloys, compounds, gases, poisons,
conditions, enchantments; 3,743 rows over 16 lists on 2026-12-08), searchable, shown as Tiles, a detailed
List or a Spreadsheet (sortable columns with their units), filtered by list and kind, with real
things and things made up for the game kept in separate views. Each thing opens an entry with every
value the data holds: the real thing's numbers, each with a bar placing it among its kind; the
game's rules; the same thing in other lists (an item's equipment numbers); what mounts on it and
what it mounts on; WHERE IT IS USED (every recipe, plant, creature or list that names it); the
Dictionary's words in it; and, folded, every column of its files as written. No prose is written by
the app: cited entry text is rung 3. Operator, 2026-12-08: "That way when someone picks up an item
they can learn what it truly is." Plan and rungs: `docs/design/library-catalog.md`.
- Data (a list is one ROW, no code): `data/things/categories.csv` (the lists, their files, name and
  kind columns, made-up rules), `data/things/columns.csv` (each list's columns, units, links, pairs);
  words `things.*` in `data/i18n/en.json`; the two files and every list they name are built into the
  exe (`humanity_core::embedded_data`), so a missing data folder still shows the whole catalog
- Native: `src/gui/pages/library/things.rs` (the model: `Things::load`, `visible`, `links`,
  `back_links`, `pairs`, `range`), `things_view.rs` (toolbar, three views drawn only on screen),
  `things_entry.rs` (the entry); `library::show_place(state, "thing/<list>/<id>")` opens one entry
  (the game hook and its callers come in rung 2); `widgets/view_toggle.rs` `show_choices` (three or
  more views, `Picture::List`). The Library page shows one pane at a time on a phone (`one_pane`,
  Shelves and Reading; the tag rows with Shelves, BUG-476).
- Web: `web/pages/library-things.js` (model and views), wired by `web/pages/library-app.js`
  (`#things`, `#things/<list>`, `#thing/<list>/<id>`); `.view-list` in `web/shared/list-views.css`;
  the deploy now publishes tracked data CSVs (`scripts/sync-web-root.sh`); the Library's Dictionary
  and Things reuse `/shared/glossary.js`'s copy of the dictionary (`glossary.whenLoaded`), one fetch
- Tests: `things_tests.rs` and `scripts/tests/library-things-web.test.js` both match
  `tests/fixtures/catalog/expected.json` (order, links, reverse links, pairs, made up, All counts,
  ranges), a new list is one data row (in both apps), the shipped data reads with no problem;
  `things_view_tests.rs` (the three views draw the same order, an entry's link opens what it
  names); `tests/page_parity_lint.rs` "Library (Things)"; snapshots `library_things_*`

### Library Order: A to Z or Suggested (2026-10-10)
The Library rail lists every shelf and every document A to Z by default
(operator: "it's hard to search through while not alphabetical"): by title,
ignoring case and a leading "The", "A" or "An" (titles are shown as written).
Sections keep their order. Two chips at the top of the tree switch to
Suggested, the catalog's own order, the learning path. The choice is kept
(native `AppConfig::library_suggested_order`, web localStorage
`hos_library_order`). Search results keep their relevance order, and the
reader's Next footer always follows the suggested order (the next rung).
- Native: `rail_order` / `title_sort_key` in `src/gui/pages/library.rs` (unit tests there)
- Web: `web/pages/library-order.js` (the same rule), used by `library-app.js`;
  `scripts/tests/library-order-web.test.js`

### Library Default: where the Library opens (2026-12-20)
With nothing named in the address, both apps open the Library on the document
`data/library/catalog.json` names as its `default`, carried into `index.json`: "HumanityOS on One
Page" (`docs/OVERVIEW.md`, `/library#overview`). The operator asked for this: "Can we have the
library default to the overview instead of https://united-humanity.us/library#silverdale-wa".
When the default names no document, the catalog's first document opens, and the build refuses a
catalog whose default names none. "What there is to learn" (the syllabus) has its words and hint
by key (`library.curriculum*`) and its own place, `/library#what-there-is-to-learn`. That frees
`/library#curriculum` for the Accord's "Curriculum: How Humans Learn", which the view's old
place had hidden. Each app's tests open every catalogued document by its own slug. What there is
to learn and the Dictionary are steps of Back and Forward on the website, as in the app. A visit
to the Library is one step in the app; before, the bare page and the first view were two.
- Data: `default` in `data/library/catalog.json`, checked by `scripts/build-library.js`
- Native: `default_view`, `choose_default`, `CURRICULUM_PLACE` in `src/gui/pages/library.rs`;
  `src/gui/pages/library_tests.rs`
- Web: `openDefault`, `openCurriculum`, `placeInAddress` in `web/pages/library-app.js`;
  `scripts/tests/library-default-web.test.js`

### Markdown Tables and Line Joining (v0.1305)
Both markdown renderers gained pipe tables, and both now JOIN wrapped source
lines the way markdown requires. Before this a paragraph rendered as one ragged
element per source line, a bullet ended at its first indented continuation line
(42 of the 81 Library documents wrap their bullets), inline markup spanning a
line break never matched (`humanity_accord.md` showed seven bold spans as
literal asterisks), and the 14 documents containing tables showed raw pipe text.
- Native: `src/gui/widgets/markdown.rs` (tables render as an `egui::Grid`)
- Web: `web/shared/markdown.js` (table CSS ships with the renderer, so every
  consumer gets it without a fourth copy of the `.md-viewer` rules)
- Snapshot: `tests/snapshots/markdown_features.png` via `just snapshot markdown_features`

### Admin Dashboard
Server analytics for admins. Users, messages, channels, federation, game state.
- Web: `web/pages/server-settings.html`, `web/pages/server-settings-app.js`
- Server: `src/relay/api.rs` (`POST /api/admin/stats`, `post_admin_stats`: a signed request in the body)

### Server → Services (feature + daemon toggles)
Operator one-click control of features backed by OS daemons from the
native Server Settings page, no SSH. One row since 2026-12-19 (BUG-555): release seeding
(transmission), shown as "not installed on this server" with nothing to start while a server
lacks it, as ours have since the August 2026 rebuild. Its switch is read since 2026-12-19 (GitHub
issue 6, rung 1): `/api/server-info` serves it as `release_seeding`, and the seeder,
`scripts/vps/regen-releases-manifest`, seeds the releases only while it is on. The coturn row left with the voice daemon,
banned since 2026-08-07, and a test holds the sudoers drop-in to the allowlist. Two layers: a soft
`server_settings` gate (relay stops offering instantly) + an
allowlisted privilege bridge that start/stops the daemon. Non-root
relay + tightly-scoped sudoers + compile-time allowlist (no shell, no
client strings as args); security-reviewed (no HIGH/MEDIUM). v0.262.16.
- Server: `src/relay/services.rs`, `src/relay/relay.rs`
  (`service_control`/`service_state`), `scripts/sudoers.d/humanity-relay-services`
- Native: `src/gui/pages/server_settings.rs` (Services panel; `server_settings/services_tests.rs`)
- Design: `docs/design/services-toggles.md`

### Projects Page
Project Universe timeline (Dec 2017 ICU through Jan 2026 rename to HumanityOS).
- The standalone `web/pages/projects.html` (removed) timeline page was retired in the 2026-07-05 trim. (This is distinct from the live Projects task-CRUD system, documented separately.)

---

## Maps

### Multi-Scale Map
Galaxy to street level zoom on 2D canvas. Galaxy spiral, solar system, planet globe, OpenStreetMap tiles. Moon orbit fixed (v0.90.8).
- Web: `web/pages/maps.html`, `web/pages/maps-app.js` (`web/activities/map.js` (removed) and `web/activities/celestial.js` (removed) went in the 2026-07-05 trim)
- Data: `data/solar-system.json`, `data/stars-catalog.json`, `data/constellations.json`

---

## Navigation and UX

### Shell Navigation
Color-coded nav groups (red=identity, green=contextual, blue=system) with icon tooltips.
- Web: `web/shared/shell.js`

### The website's "Something went wrong" note names what failed (2026-12-20, BUG-589)
When a page's script fails, every web page shows "Something went wrong. Try refreshing." With Show
Expert Details on in Settings (Page Hints), or on a developer's own computer, the note also names the
error and the file and line it came from, so a report can quote it.
- Web: `web/shared/shell.js` (`errorDetailsShown`, the `[error-banner]` lines)
- Test: `scripts/tests/error-banner-web.test.js`

### Unfinished-software warning (both apps, 2026-10-30)
One amber line fixed to the bottom of every page until version 1.0 (rung 1 of
`docs/design/app-bottom-strip.md`): "Unfinished software: it can be wrong, break, or lose your work.
Do not rely on it for health, safety, food or water. It comes as is, with no warranty." (warranty a
glossary term), What this means opening the Library's `unfinished-software` page
(`docs/user/rights/unfinished_software.md`), and the version. Shown on every page and the title screen,
never in the first-person world or on in-world screens; decided by the version alone (every 0.x and
every pre-release of 1.0), one rule held to one list by both apps' tests
(`scripts/tests/fixtures/wip-versions.json`). Words from the dated finding
`docs/reference/findings/2026-10-30-wip-warning-and-liability.md`; colour the `warning_bg` token.
**Mute (2026-11-02):** for this session, one day or one week (`data/gui/wip_mute.json`, both apps),
from the bar's Mute or Settings > Notifications > Muted (until when, Show it again). Muted, the bar
takes no room; a mute ends at its time, at the next launch for a session's (the website: the tab),
and with a new version (one rule, `scripts/tests/fixtures/wip-mute-cases.json`); kept on the device
only (config.json `wip_mute`; the browser's localStorage/sessionStorage `hos_wip_mute`). The title
screen (website: the front page) and the warning's own Library page show it whatever the mute.
- Native: `src/gui/bottom_strip.rs` (called by `src/lib.rs` before the page; the chat footer stands
  on it, below), `src/gui/bottom_strip/mute.rs` (the mute, its menu, the Settings row; tests in
  `mute_tests.rs`), snapshots `wip_strip`, `wip_strip_narrow`, `wip_strip_title`, `wip_details`,
  `wip_strip_muted`, `wip_mute_menu`, `wip_strip_title_muted`, `wip_mute_settings`
- Web: `web/shared/shell.js` (`wipStrip`, `.hos-wip-strip`, `hosWipMuted`, `window.hosWipMute`; the
  footer stands on it through `--hos-wip-h`; every page keeps `--hos-bottom-h`, the strip's and the
  open footer's room, clear, and a spacer ends every page, 2026-12-20), `web/pages/settings-app.js`
  (`renderWipMuteRow`), `scripts/tests/wip-strip-web.test.js`, `wip-mute-web.test.js`,
  `wip-strip-room-web.test.js`

### The chat box: the chat on every page (2026-12-18, both apps; the chat footer before it)
THE CHAT BUTTON (the notices bell's place in every top menu) OPENS THE CHAT IN A BOX at the bottom
right of any page but Chat, and closes it again; the box's top-left corner is the same button and
closes it (the operator, 2026-12-18: "Then we could just have a resizable box appear for the chat
at the bottom right. Like the button expands. The top left of the box remains the chat icon but
when expanded it collapses the chat window. This way the chat window can look the same in the
society window too and all other pages."). One chat, not a second: the Chat page's own rooms list,
conversation, rows, composer (with its tools) and send path, the same open conversation and draft.
Resized from its top and left edges (the size kept); wide enough (600 points), the rooms stand
beside the conversation, narrower they are behind Rooms; too narrow for the text box beside its
tools, the bar stacks as a phone's (Attach, the tools' menu and Send under the box). Open in Chat opens the whole page. The
button's red pill counts the notices not opened yet; with none, an accent dot says a conversation
is unread; on the Chat page it goes back where you were, and on a phone it opens the Chat page.
Alt+C does the same (`data/keybinds.toml` `chat_box`; on the website `data/keybindings/web.json`,
rebindable). With the four corners the button stands on a light cyan band along Society's slanted
end, the box is edged in Society's blue, the realm's tint runs along the box's outside and Society's
blue faces inward inside it (13.17, the operator: "The chat would have the blue facing inwards to
the chat and the red of life would adjust to the edge of the expanded chat"). On the website the
box holds the Chat page itself (`/chat/?box=1`), its open state and size kept in the browser.
- Native: `src/gui/chat_box.rs` (tests in `chat_box_tests.rs`), `src/gui/widgets/chat_button.rs`,
  `src/gui/pages/chat/conversation.rs` (`draw_open`, what is open, shared with the Chat page), the vignette's split in `src/gui/pages/menu/corners.rs` (`tint`, `chat_colour`), config.json
  `chat_box`; snapshots `chat_button`, `chat_box`, `chat_box_wide`, `corners_chat_box`,
  `corners_chat_dot`
- Web: `web/shared/shell.js` ("The chat button and the chat box"), `web/chat/layout.css` (the box's
  page, `:root[data-in-chat-box]`), `scripts/tests/chat-box-web.test.js`

### Chat footer (desktop app, 2026-11-15; replaced 2026-12-18 by the chat box)
The current conversation as a footer above the unfinished-software warning on every page behind the
top menu except Chat (rungs 2 and 3 of `docs/design/app-bottom-strip.md`, section 4). **Folded** (the
default): one line the warning's height, the conversation's name, its newest message as "name:
words" cut to the line, how many other conversations are unread (the Chat page's own unread marks),
Open in Chat and Show more. **Unfolded:** a strip 180 points tall at first, resizable from its top
edge between 120 points and 40% of the window (the height kept), the last 50 messages newest at the
bottom and the box to type in. **Off** in Settings, and always off on the Chat page, the title
screen, in the first-person world, on in-world screens and when not signed in to a server. One
conversation, two views: the same `chat_active_channel`, the same draft (`chat_input`), the Chat
page's own message rows and composer and its send path (`send_composed_content`). Settings >
Appearance > Chat footer (Off, Folded, Unfolded; config.json `chat_footer`); Alt+C folds and unfolds
it, read from its `data/keymaps.ron` row (`id: "chat_footer_fold"`). Its height is in
`bottom_strip::height`, so the toasts, the dialogs and the chat videos' dock stand on it. Desktop
only (the operator's decision 4, 2026-11-02).
- Native (removed 2026-12-18): `src/gui/bottom_strip/chat_footer.rs` (removed) and its tests; the rows
  and the composer it shared with the Chat page live on in `src/gui/pages/chat/rows.rs` and
  `src/gui/pages/chat/composer.rs` (`Place::Page`, `Place::Box`), used by the chat box

### Real/Sim Toggle
Global context switch between real-life tools and simulation mode. Stored in localStorage.
- Web: `web/shared/shell.js` (toggle UI), pages listen for `hos-context-change` event

### Dark/Light Theme
Theme toggle with CSS variables.
- Web: `web/shared/shell.js`, `web/shared/theme.css`

### Space background (website, v0.861.9; a ladder of sizes since 2026-12-08)
The faint galactic core behind every page, a crop of our own Milky Way bake, with a slow drift and
scroll parallax; hidden in the light theme and high contrast, off in Settings, still under reduced
motion. It arrives as a ladder: a 64x36 copy written into shell.js shows blurred with the page's
first frame (nothing to download), then the 640-wide step (about 12 KB), then the one step that fits
the screen (1280, 1920 or 2560 wide; device pixels counted up to 2x, so a phone never fetches 2560),
each progressive JPEG fading in once decoded. Save-data stops at 640; a hidden sky fetches nothing.
The Maps page draws the same steps behind space views. Website only (the desktop app has the real sky).
- Web: `web/shared/shell.js` (`SPACE_LADDER`, `spaceLadderPlan`, `window.hosSpaceSteps`),
  `web/shared/bg/galaxy-core-<width>.jpg`, `web/pages/maps-app.js` (`loadGalaxySky`)
- Made by `scripts/gen-web-galaxy-bg.js` (sharp; writes the files and the shell.js lines), held by
  `scripts/tests/space-bg-ladder-web.test.js`

### Onboarding Tour (the first five minutes)
A short guided tour on both apps (2026-10-23): the recovery phrase written down, a first
message, the first steps in the world, and where help lives. A small card in the corner, never
over the page; skippable, resumable (Hide for now keeps the place), steps that tick themselves
when the app sees them done. Starts by itself after the desktop first-run setup; Settings >
Appearance > Guided tour on the desktop, "Take the tour" at the bottom of a page or the help button on the website.
- Steps: `data/onboarding/tour.json` (words are keys in `data/i18n/`), checked by
  `scripts/tests/first-minutes.test.js`
- Native: `src/gui/first_minutes.rs` (state in `config.json` `first_minutes`)
- Web: `web/shared/onboarding-tour.js` (state in localStorage `hos_first_minutes`)

### Settings Panel
Gear button with theme, notifications, wallet, and display settings.
- Web: `web/shared/settings.js`, `web/pages/settings.html`

### Every writing system in the desktop and phone app (2026-12-07)
Text in every writing system Unicode has a free font for draws, the same on every computer and
phone, never a silent box: 203 bundled Noto fonts (one per script, read from disk the first time a
character of its script appears), Chinese, Japanese and Korean from the bundled Noto Sans CJK
collection in each language's own design (since 2026-12-13), the computer's own fonts for anything
else, right-to-left lines in reading order (Arabic, Hebrew and the rest, a caret and a
selection where the letters are), Thai, Lao, Khmer and Burmese wrapped at their word ends, Chinese
characters in the style of each message's language, and a line under a chat message naming the
writing systems this computer cannot show. Design: `docs/design/typography.md`, "Every writing
system"; the website's side: `docs/design/ui-system.md`, "Every writing system on the web".
- Native: `src/gui/fonts/` (`mod.rs` the chains, `cjk_family_for`, `unshown_scripts`; `bundled.rs`
  the bundled provider, the CJK collection included; `system.rs` the computer's fonts through
  fontique); `pages/chat/rows.rs`
  (the line that says a script cannot be shown), `widgets/row.rs` (a message's language family)
- The bidi, cluster, caret and word-end patches: `vendor/epaint/`, `vendor/egui/`
  (`vendor/README.md`)
- Data: `data/fonts/noto/` (the fonts, `OFL.txt`), `data/fonts/scripts.json` (which file draws
  which script, written by `scripts/fonts-script-table.js`), `data/fonts/samples.json` (a line in
  each living script, for the tests)
- Findings: `docs/reference/findings/2026-12-07-noto-fonts-every-script.md`,
  `docs/reference/findings/2026-12-07-word-ends-thai-lao-khmer-burmese.md`
- Tests: `src/gui/fonts/tests.rs`, `src/gui/widgets/emoji/text_box_tests.rs`
  (`a_caret_in_a_right_to_left_word_stands_between_its_letters`), the snapshot `chat_scripts`

### Localization (i18n)
5 languages (one file each in `data/i18n/`): English complete, Simplified Chinese (简体中文) translated
by AI since 2026-12-21, Spanish, French and Japanese only started. Every word of a page (both apps)
comes from `data/i18n/en.json` by key (about 20,000 lines; since 2026-12-21 the pages that still held
words in the code have them there too, and since 2026-12-22 the menu, the first run, the sentences the
simulation makes and the kinds, units and stages in the Library's Things lists), a missing word falls back to English then to the key, and ratchets keep the hardcoded words shrinking (`tests/i18n_lint.rs`,
`scripts/tests/i18n-web.test.js`). The language picker is in Settings.
- Translations that stay true (2026-12-21, docs/design/words-i18n.md section 9): each line of
  `data/i18n/zh.json` remembers the English it was made from (`made_from`), both apps show the
  English where that English has changed since, and `node scripts/i18n-translate.js status` counts
  what is outdated or missing. The same script writes batches to translate, checks and merges the
  answers (placeholders, glossary marks, tags, plural pairs), and lists lines that stray from the
  terms list (`data/i18n/translating/zh-terms.json`). Tests `scripts/tests/i18n-translate.test.js`,
  `i18n.rs`, `tests/i18n_lint.rs`.
- A translator is told what each line is, which file shows it, who reads it and in what mood (2026-12-22):
  read off the code (`scripts/lib/word-places.js`) and `data/i18n/translating/areas.json`; `voice` in a
  language's terms file says how it makes that mood; `--area "first run"` takes one area alone. The
  guidance read for it: `docs/reference/research/2026-12-22-chinese-localisation/`.
- A row of Chinese never ends with an opening mark nor starts with a name's dot or a slash in the desktop
  app (2026-12-22, our patch in `vendor/epaint`), and the website says `zh-Hans` (`meta.tag`).
- The space where a name or a number is filled into a Chinese line follows what fills it, in both apps
  (2026-12-22: none beside Chinese, one beside Latin letters and numbers; `fill` and `fillVars`).
- The longer texts translate too (2026-12-21, words-i18n.md section 10): the dictionary, the help
  beside each page, the how-tos and the Library's documents, each a file of its own at
  `data/i18n/<code>/<the English file's path>`, laid over the English as it is read
  (`humanity_core::i18n_texts`, `src/gui/texts.rs`; web `i18n.texts`). A document goes section by
  section, and one AI translated says so under its title, and that the English original counts
  (`library.translated_by_ai`). One shown in English says there that it is not translated yet, or
  that its translation could not be loaded. A translated how-to says its translation was not checked. Thirteen
  safety guides are among them (2026-12-23): First Aid Until Help Arrives, Mental Health Under Strain,
  How Your Body Works, Bleeding and Wounds, When Food or Water Makes You Sick, Where Your Own Electrical
  Work Stops, Floating and Boats, Treating Burns, Electricity and How It Flows, Your First Solar Power, Glue
  and Joints, Soap, Lye and Cleaning, and Identifying Wild Plants. The first two have the emergency, poison and crisis numbers for Hong
  Kong, Macao, mainland China, Singapore, Taiwan and the United States, in English and Chinese, and
  Floating and Boats has whom to call for someone in the water, on the shore or at sea; each number was
  read on an official page (`docs/reference/findings/2026-12-23-emergency-and-crisis-lines.md`). Every guide
  that says to call 911 or Poison Help says that it is an American number, or names your own beside it. The chat's
  command list (`data/commands.json`) is one of them. The safety words translate too (report
  reasons, warnings about scams and files, help outside the server, the protected setup) in
  both apps. Which files:
  `data/i18n/translating/texts.json`. Tests `i18n_texts.rs`, `scripts/tests/i18n-texts.test.js`.
- The game's own things (2026-12-22): names and descriptions of items, recipes, plants, creatures,
  effects and quests, and every other list with words in it (gear, chemistry, medicine, garden, machines,
  rooms, the crew, the maps, the sky, donations, laws, the operator's map), `data/i18n/<code>/items.csv.json` and the like, each line under its field and its
  own English, laid over by the one data loader (`load_data_or_embedded`), so every registry and page
  has them; choosing a language reads the registries again. A traded item is named by its id, in the
  reader's own words. `scripts/lib/data-tables.js`, `registry_reload_tests.rs`.
- The website's own data files translate too (2026-12-22): the front page's search answers in Chinese
  from that language's own list of search words, the How-to, Library, Maps, Files, Avatar, Your home,
  Colony and wallet guide pages read their lists in the reader's language, and the recipe book names
  things as the item table does. A search typed without spaces is cut into words (`i18n.spaced`).
  `i18n.texts`, `i18n.table`, `howToIndex` in `scripts/gen-i18n.js`; words-i18n.md section 10.
- Chinese brackets, question and exclamation marks are drawn by the Chinese font, not egui's icon font
  (`src/gui/fonts/mod.rs` `hide_cjk_forms`).
- Text written without spaces is handled as such (2026-12-22): sentences and lists join as the
  language joins them (`i18n::sentences`, `clauses`, `list_and`; the simulation's through
  `humanity_core::words`), the Library's Define words finds a dictionary term inside a Chinese line
  (`Glossary::cut`, web `glossary.cut`), a note's words are counted by character
  (`text::word_count`, web `i18n.wordCount`), and the HUD's long notes break between characters
  (`text::wrap`).
- Big numbers are said in a language's own steps (`earth_market.steps`: 19 亿, 1.9 billion).
- Task labels and note tags split on the Chinese and Japanese commas as well (2026-12-21).
- A language AI translated says so beside the choice (`meta.made_by`), in the first run and in
  Settings on both apps, with a button to the Bugs page for corrections.
- A language's words are read when it is chosen, not at start; the website reads the chosen one
  before the page builds itself (`web/shared/i18n.js` `preload`).
- The first run's language step (2026-12-08, gap C10 (b) of docs/design/mobile-pilot.md): the
  first thing both apps show, every language file by its own name, read from the files
  (`humanity_core::i18n::languages`; web `i18n.languages()` from `window.HOS_I18N_LANGUAGES`,
  which `scripts/gen-i18n.js` writes from `data/i18n/*.json`), a line saying an untranslated word
  shows in English, preselected from the device's language (`humanity_core::i18n::device_choice`:
  Windows' display languages, Android's `Locale.getDefault()` in
  `crates/humanity-core/src/platform/android_jni.rs` `device_language`, a Linux locale; web
  `i18n.deviceChoice()` from `navigator.languages`), one matching rule in both apps
  (`match_language` / `i18n.matchLanguage`, cases in `scripts/tests/fixtures/language-match.json`).
  Native `src/gui/pages/title_language.rs` (step 5, where a new `GuiState` starts; Settings'
  picker chooses through its `apply`); web the first step of `web/chat/chat-onboarding.js`, and
  Settings' list on the website (`web/pages/settings-app.js` `reflectLanguagePref`) from the same
  files. Tests `src/gui/pages/title_language_tests.rs`, `scripts/tests/first-run-language-web.test.js`;
  a test build's language is its own thread's (`i18n.rs` `CHOSEN_HERE`), so a test that chooses
  Spanish never changes the words the tests beside it read; snapshots `first_run_language`,
  `first_run_language_phone`.
- Native: `crates/humanity-core/src/i18n.rs` (`t`, `tf`, `tn`, `t_marked`)
- Web: `web/shared/i18n.js`, `web/shared/i18n-en.js` (generated by `scripts/gen-i18n.js`)
- Data: `data/i18n/*.json`
- Plain-language hints on every control, three hint modes (Full / Hover / Off):
  `src/gui/widgets/hint.rs`, `web/shared/shell.js`; ratchets `tests/hint_budget.txt`,
  `scripts/tests/hints-web.test.js`.

### Accessibility
High contrast, reduced motion, colorblind mode filters. Reduced motion is the person's choice, or the device's own setting while
none is made: one attribute on every page, `data-reduced-motion` on `<html>` (2026-12-23; docs/BUGS.md, "a device set to
reduce motion"). The text size is `web/shared/settings.js`'s, on every page with the menu.
- Web: `web/shared/accessibility.js`, `web/shared/theme.css`
- Native: Settings > Appearance > Font Size (2026-11-03, BUG-225): 100% to 200%, the zoom of the
  whole desktop app (every page, both menus, the bottom strip, the HUD), applied before each frame
  and saved; Ctrl+Plus / Ctrl+Minus step it by ten, Ctrl+0 puts it back to 100%. The in-world
  screens keep their own scale. `src/gui/font_size.rs`; snapshots `settings_appearance_100/150/200`
  and `top_row_150_at_720` / `top_row_200_at_720`.
- Native: the attack alert (2026-12-20, BUG-569; since v0.745 a recoloured menu line only): hit while
  a page is open, and for 3 real seconds the screen's edges glow and every line, edge and border of
  the UI takes the alert's colour, so damage reads without sound. Settings > Animations picks the
  style (Pulse red, Pulse yellow, Flash white, Solid with no motion, or None for sound only), its
  speed, the glow's strength and depth, and "Test attack pulse for 3s" shows it. Colours from the
  theme's danger, warning and strong text tokens; Solid and the Animations master switch's Off hold
  still. `src/gui/attack_alert.rs`; snapshots `settings_attack_pulse_red`, `settings_attack_solid`;
  design: docs/design/ui-system.md ("The attack alert").

---

## Server and Infrastructure

### Licences: which licence covers what (2026-11-14)
Plan B of the licence findings: the code is AGPL-3.0-or-later (root `LICENSE`, every `Cargo.toml`), the Library
and docs CC BY-SA 4.0 (`docs/LICENSE`, `data/library/LICENSE`), the data and the Humanity Accord CC0
(`data/LICENSE`, `docs/accord/LICENSE`); releases before the change stay CC0. `LICENSING.md` maps every folder
and ships in the download; `docs/legal/trademark-policy.md` keeps the name for the real HumanityOS. Settings >
Credits opens with the project's own licences and buttons to the map, the source and the name policy; the web
footer links the map on every page. Share-alike sources may be copied, credited, into the Library
(`use: library` in `data/sources/registry.json`).
- Native: `src/gui/pages/settings/own_licence.rs` (words `credits.*`); Web: `web/shared/shell.js` (`footer.licence`),
  `web/pages/download.html` (`download.*`); Finding: `docs/reference/findings/2026-11-14-licence-change.md`

### Third-party notices: every linked package's licence, with the program (2026-11-20)
`THIRD-PARTY-NOTICES.txt` carries the copyright and licence notices of the 759 Rust packages linked into the seven
programs a release ships (the desktop targets read from build-desktop.yml's matrix, the phone app, the headless
server for x86-64 and arm64; normal edges only, a proc-macro counted, its own dependencies not) and of the website's three vendored
libraries: each entry's version, licence, repository and programs, and the full text of every licence and NOTICE
file it ships, each distinct text printed once. Generated from `Cargo.lock` and the local registry, no download
(`just notices`, `--report` for the licence counts); ships beside the program in every download and beside the
relays as a release asset (uploaded once per release by the `bundle-data` job). Settings > Credits shows it (a searchable list; a package's texts below). The freshness
test fails when Cargo.lock moves without a regeneration, the body was edited by hand, or a linked package arrives
under a licence the dependency finding has not reviewed.
- Generator: `scripts/gen-third-party-notices.js`, standard texts `scripts/lib/licence-texts/`, web libraries
  `web/shared/vendor/licences.json`; Native: `src/gui/pages/settings/third_party.rs` (words `credits.software_*`);
  Web: no Credits page to mirror (the website runs none of the Rust packages); its vendored code is served with
  its licence files beside it, and the noble bundle's header names its copyright and those files; Test: `scripts/tests/third-party-notices-fresh.test.js`; Finding:
  `docs/reference/findings/2026-11-20-dependency-licences-and-agpl.md`

### The ready-made server for x86-64 and arm64 Linux, and the Raspberry Pi (2026-11-28)
Every release carries the headless relay for both 64-bit Linux machines: `HumanityOS-relay-linux-x64`
and `HumanityOS-relay-linux-arm64` (an Arm VPS such as Ampere or Graviton, a Raspberry Pi 3, 4, 5 or
Zero 2 W on Raspberry Pi OS (64-bit)), each with a `.sha256` that names the bare file. One job builds
both with the same steps on GitHub's free `ubuntu-22.04` and `ubuntu-22.04-arm` runners: the glibc
check (2.35 at most, so Debian 12 and Ubuntu 22.04 run it) and the relay's whole test battery on that
processor before anything is published. Everything that fetches the server picks by `uname -m` and
`getconf LONG_BIT` and refuses a 32-bit system in words (a 32-bit Raspberry Pi OS on a Pi 4's 64-bit
kernel included): `provision-vps.sh` before it changes anything, the release follower on every run;
the deploy builds on the runner of the VPS's own kind. The self-hosting guide gives the measured
requirements (512 MB, 1 GB comfortable; about 4 GB of disk for a full node; no graphics card) and a
Raspberry Pi section (models, 64-bit system, an SSD over a microSD card, a systemd service; the website
works in the Pi's browser, the desktop app's 3D world has no Pi build).
- Release: `.github/workflows/build-desktop.yml` (job `relay`); deploy: `.github/workflows/deploy.yml` (`plan`, `build`)
- Fetchers: `scripts/provision-vps.sh`, `scripts/relay-follow-releases.sh` (`relay_asset`, the same text in both)
- Docs: `docs/admin/SELF-HOSTING.md` (Requirements, Option A, Run a node on a Raspberry Pi, Production Setup step 2)
- Tests: `scripts/tests/server-arm64.test.js`, `scripts/tests/relay-follow.test.js` (arm64 and 32-bit runs), `scripts/tests/mirror-release.test.js` (the mirror skips both relays)
- Route comparison: `docs/reference/research/2026-11-28-arm64-server-build/`

### The server installer assumes no identity: your domain, your mail, your SSH keys (2026-11-28, BUG-415)
`scripts/provision-vps.sh` has no built-in identity: it refuses, before changing anything, without
`HUMANITY_DOMAIN` and `HUMANITY_CERT_MAIL`; it touches root's `authorized_keys` only when
`HUMANITY_SSH_KEYS` names a file of keys, which it adds (never replacing or removing a key); and it
turns password login off only once root has a key, so it cannot lock anyone out. Until then it
defaulted to united-humanity.us and installed the project operator's keys as root's only keys on
every machine. The project's own servers keep their settings in the repo (all but the certificate
mail address, a personal address set on each server by hand) and copy them to `node.env` on a rebuild.
- Script: `scripts/provision-vps.sh` (the identity checks; section 5); template `scripts/node.env.example`
- The project's servers: `ops/vps/node.env.united-humanity.us`, `ops/vps/node.env.public.guide`
- Docs: `docs/admin/SELF-HOSTING.md` ("What provision-vps.sh does with SSH, and with your identity"), `docs/INCIDENT-PLAYBOOK.md` (the recovery sequence)
- Test: `scripts/tests/provision-identity.test.js`

### WebSocket Relay
Message routing with authentication, rate limiting, federation.
- Server: `src/relay/relay.rs` (~5800 LOC)

### REST API
50+ endpoints for all platform features.
- Server: `src/relay/api.rs` (~2800 LOC), `src/main.rs` (routing)

### Federation
Server-to-server WebSocket connections, trust tiers, profile gossip.
- Server: `src/relay/handlers/federation.rs`
- Numbered log and catch-up (2026-10-22): everything a server sends its links (chat, edits, deletes, erases, bans, profile copies, signed objects) is numbered in its outbox; a link applies it once and in order and catches up after being down or paused. The origin's edits and deletes reach every copy; bans are honoured in shared rooms. `src/relay/handlers/federation_log.rs`, `src/relay/storage/federation_log.rs`
- Per-peer flow limits (2026-10-22): every kind of frame has an allowance; a peer over it is slowed, then paused, never dropped; shown per peer in the admin API (`link.flow`). `src/relay/handlers/federation_flow.rs`
- Phase 3 test, two relays on loopback: `src/relay/handlers/federation_phase3_tests.rs`; live check: `docs/admin/federation-live-check.md`
- The desktop's Commons merges a room only across LINKED servers (2026-10-24): each signed-in server's own /api/federation/servers is read, and a federated room of the same name on a server linked to none of the others (a private node on this PC) stays in that server's list and is never routed through. One rule for the sidebar, the merged view, the header, the composer and send routing: `src/gui/pages/chat/commons.rs` `commons_carriers`; design: `docs/design/federation-ux.md`, build order 6. Since 2026-12-19 (BUG-553, build order 7) a room's carriers are the servers whose channel lists bridge it, signed in at the moment or not: a carrier whose socket drops keeps the room in the Commons (its dot goes) and a line goes by the other, and a Commons view whose room fewer than two servers bridge any more (deleted, unfederated or unlinked) is left for the same room on the active server, else #global (`leave_if_unbridged`).
- A Commons room's header says what it is about (BUG-565, 2026-12-19): the description its carriers' lists hold, the active server's first, beside the servers that carry it; on a phone, the line under its name and About this room. `src/gui/pages/chat/commons.rs` `commons_description`
- A Commons room is one list in time order, read back through the server you are on (BUG-570, 2026-12-20): the active carrier's lines and each parked carrier's from the active carrier's oldest line on, while it has older posts to read, so no server's old lines stand above a gap; scrolling to the top reads the page before through the active carrier (BUG-552) and the parked carriers' older lines come in at their time. `src/gui/pages/chat/commons.rs` `commons_horizon`, `rows.rs` `in_conversation`; tests `chat/commons_view_tests.rs`.
- Opened, a Commons room waits for the server you are on (BUG-603, GitHub #84, 2026-12-21): until its first read of the room comes, the view says it is loading and shows none of another server's kept lines, so it never flashes old lines and then jumps; a read that fails, or a server that is not connected, shows the other servers' lines instead. `src/gui/pages/chat/commons.rs` `first_read_pending`
- A shared room's history holds every linked server's posts (BUG-580, 2026-12-20): a bot's post (Deploy Bot, the GitHub webhook) travels like a member's, each server's history serves the copies of linked servers' posts with its own, and a link that comes up copies the room's earlier posts it lacks (an index first, then only what is missing, signed as live lines are); a copy removed here is never copied back; a room's pages of history go by the posts' time (`older` is a time). `src/relay/handlers/federation_history.rs`, `src/relay/api.rs` `post_as_bot`, `src/relay/storage/channels.rs` `load_channel_page`; tests `src/relay/handlers/federation_history_tests.rs`.

### Server Membership
Auto-join on connect, paginated member roster, role management.
- Server: `src/relay/storage/members.rs`

### Database Backups
Automated SQLite backup every 6 hours, keep last 5; "Back up now" in Server Settings (newest 10).
- Server: `src/relay/mod.rs` (background task), `src/relay/storage/backups.rs`

### Continuous Backup (2026-10-22)
WAL shipping built into the relay: every committed change reaches a destination within
seconds (recovery point about a minute), sealed (deflate + AES-256-GCM under a key derived
from `data/backup.key`, object names authenticated). Destinations: a folder, an
S3-compatible bucket (SigV4), or another HumanityOS server (signed by a Dilithium3 backup
sending key; the keeper allowlists senders with a size limit and stores ciphertext only).
Generations with periodic snapshots, retention window (default 72 h), point-in-time restore
(`HumanityOS --restore-backup <file> [--at <time>]`), restore drill (in-app, compares with
the live database; `--backup-drill` for the PC's monthly task, `scripts/backup-drill-pc.ps1`),
alerts when behind. Both apps: Server Settings > ADMIN > Backups and the website's Server settings page's
Backups panel, one endpoint `POST /api/admin/backups`. Runbook: `docs/admin/continuous-backup.md`.
- Server: `src/relay/backup_stream/` (wal, capture, seal, names, dest, s3, peer, host, restore, api)
- Native: `src/gui/pages/server_settings/continuous_backup.rs`
- Web: `web/pages/backups-admin.js`, `web/pages/server-settings.html`

### Environment Validation
Fail-fast startup with clear error messages for missing config.
- Server: `src/main.rs`

### GitHub Webhook
Signature-verified webhook for CI/CD integration.
- Server: `src/relay/api.rs`

### Game State Authority
Server-side game world with entity management, position validation, player sync. Since ship homes increment 3 (2026-10-04) the world IS the mothership the game draws: its rooms are the ship file's shared zones (the Commons, First Street) and the labelled volumes in them (the Commons' mess hall), furnished from `data/ships/room_equipment.ron`; the Pioneer (`data/ships/starter_fleet.ron`) is retired from the relay, and a stored Pioneer world is upgraded once at startup. The explore quest visits every shared place, then "find your home" (the player's own plot). Spatial queries (room_for_position, smallest room first; entities_near, room_by_id) for AI perception.
- Server: `src/relay/handlers/game_state.rs`, `src/relay/handlers/ship_world.rs`

### Moving aboard: the speed check, transit links, delivery by view (ship homes increment 4, 2026-10-04)
The relay checks every position update against how far anyone can go in the time since (`data/ship/shared_world.ron`: 25 m/s on foot with a margin, 1.5 s banked) and answers a move past it with `game_position_correction`, which the game applies by standing the player back where the relay holds them: corrected, never frozen. The real fast moves are told apart: spawning, a reconnect (as far as the time away allows, at most 90 m), a teleporter by its link ids, shutting the build editor onto one's own plot, driving a vehicle at its own speed. Placed structures have stable ids and pairs name ids (the shipped homestead's west teleporter used to be paired with its ladder by list index). Game news reaches only the players who have the mover in view (250 m, out at 300), never a socket that is only chatting. "Aboard" is inside the ship's bounds, and each home breathes its own air, sized from its design. Nobody is told which plot another player lives on. Declared jumps come at most one a second; the teleporter pads re-arm only once you have stepped off them. The rig walks the game (showcase `walk_to`) the way a person walks with the mouse and W: it turns to face the way it goes, walks, and turns to the facing asked for at the end, at most 150 degrees a second, easing in and out (BUG-165, `crates/humanity-core/src/turning.rs`); it judges one deliberate oversized jump, and walks onto the home's own teleporter and shuts the build editor away from the build spot, each a jump only its declaration explains (the increment 4 review, 2026-10-04).
- Shared: `crates/humanity-ship/src/moves.rs`, `crates/humanity-ship/src/transit.rs`, `crates/humanity-ship/src/ship_space.rs`
- Server: `src/relay/handlers/move_check.rs`, `src/relay/handlers/game_interest.rs`
- Game: `src/engine/move_check.rs`

### Ship's food stores (ship homes increment 3, 2026-10-04)
One stock of meals at the mess hall (`data/food/ship_stores.ron`) that NPCs and players eat from alike: a crew member who eats walks to the mess hall when a meal is due and takes one; a player takes one with the `take_meal` interaction and eats it in their game (the reply names the good, a Basic Ration, since the fleet ledger). NPC homesteads mostly feed themselves (`npc_homestead_self_provided`) and give the fleet nothing for now (the operator, 2026-10-04: 0). Two modes, the server setting `fleet_supply_mode` (2026-10-04): **unlimited**, the default during early development (the stores never run out or refuse a meal), and **stocked**, the realistic mode where an empty store is a missed meal.

**The mess halls serve (ship homes increment 6, 2026-10-12).** Each store stands just in front of
a serving counter (1.1 m), and there are two: the Commons' mess hall and the South Commons' halfway down
First Street (`mess-hall-2-stores`), so every home is within five minutes' walk of one. E at a
counter opens its card: **Take a meal** (in a server's world the server's meal, asked of the
nearest store in reach and written in the fleet ledger; away from a server the ship's stores on
this computer, one a meal time on the game clock, counted in the save's `ship_meals`) and **Fill
your bottles** (every empty water vessel carried, online and offline, counted on the same meter).
Away from a server, Inventory > The fleet says how many meals and litres were counted here. The
mess halls have tables and chairs, and the Commons a recreation room with couches and a screen.
- Native: `src/engine/mess_hall.rs` (`card_offers_meal`, `take_meal`, `fill_bottles`), `crates/humanity-systems/src/ship_meals.rs` (`serve`), `src/gui/pages/hud.rs` (the counter card), `src/gui/pages/fleet_ledger.rs` (`take_meal_at_nearest`), `src/engine/fleet.rs` (`on_meal`, stores from `game_in_view`)
- Data: `data/food/ship_stores.ron`, `data/machines/ship.ron` (`serving_counter`, the tables, the recreation room), `data/ship/fleet_ledger.ron` (the meal good)
- Server: `src/relay/handlers/ship_stores.rs` (`take_meal`)
- Server: `src/relay/handlers/ship_stores.rs`

### Fleet ledger (2026-10-04)
The operator: "the fleet has unlimited of everything and just track what they player uses and contributes. That way they can be in the red or black." Each player's own ledger on the relay: meals taken and reactor power drawn (used), items given at a fleet store and surplus power returned (contributed), each line valued from data (`data/ship/fleet_ledger.ron`: a meal as a Basic Ration, power per kWh, an item at its `trade_goods.ron` base value), with a balance in the red or the black. A give's items leave the backpack when it is made and are held with it (saved with the backpack) until the server answers: a yes keeps them given, a refusal puts them back, so they are never in two places; items promised to a confirmed trade are not free to give. Each give carries its home's id, and after a save load the game settles again any of that home's recorded gives the save does not list (with a correction when fewer items were there). Gifts made in Creative mode are recorded but not counted. A player sees only their own ledger (Inventory > The fleet; on the web, read-only, the chat's command palette "Your fleet ledger"); an admin sees the fleet's totals once three other players have a ledger, and picks Unlimited or Stocked (Server Settings > ADMIN > Fleet supply, mirrored in the web chat's Game Admin window). Erasing an account deletes its ledger.
- Server: `src/relay/handlers/fleet_ledger.rs`, `src/relay/storage/fleet_ledger.rs` (table `fleet_ledger`), setting `fleet_supply_mode` (`src/relay/storage/server_settings.rs`)
- Native: `src/gui/pages/fleet_ledger.rs` (panel + admin), `src/engine/fleet.rs` (held gives, answers, settling again after a save load, meals eaten, power reports)
- Web: `web/chat/chat-fleet.js` (your ledger, read-only), `web/chat/chat-game-admin.js` (Fleet supply + totals)

### Crew Chore AI (v0.663; nameplates v0.667)
Relay-side crew NPCs work through a data-driven chore rotation instead of the old Brownian wander: walk (straight line, no pathfinding yet) to a chore's site (a spot in a room of the ship: the Commons or its mess hall since ship homes increment 3, never on a plot, every walk clear of walls), dwell there "working" for its duration, rotate to the next chore allowed for their role; a crew member who eats goes to the mess hall for its meals (the ship's food stores). Deterministic rotation staggered per crew member; chore state + the human-readable label live in the entity's components (`chore`, `activity`, `chores_done`) so world snapshots / AI perception carry them automatically. State transitions plus 2 Hz travel positions go out as `game_npc_update` to the players who have that crew member in view (since ship homes increment 4; every socket before). Native client spawns/interpolates `RemoteNpc` entities and renders amber humanoid markers for them; each figure turns as a person turns (at most 360 degrees a second, easing in and out) to face the way it is drawn walking, and keeps that facing when it stops, worked out on each screen and never sent (BUG-166). Nameplates SHIPPED (v0.667): the HUD floats each crew member's name over their head out to 40 m, plus the live chore line ("Taking reactor readings") within 15 m -- accent-colored while working at the site, muted while walking to it. Rebuilt every frame from the RemoteNpc components via `GuiState.world.crew_labels`, drawn through the machine-label world_to_screen path.
- Server: `src/relay/handlers/game_state.rs` (ChoreDef, tick, tick_chore_agent, next_chore_index, step_toward), `src/relay/mod.rs` (broadcast loop)
- Native: `src/net/protocol.rs` (NetMessage::NpcUpdate), `src/net/sync.rs` (RemoteNpc, and its facing), `crates/humanity-core/src/turning.rs` (how a figure turns), `src/lib.rs` (route_game_message + render pass + crew_labels refresh), `src/gui/pages/hud.rs` (crew_label_lines + nameplate draw)
- Data: `data/npc/chores.ron` (14 chores across 6 rooms), `schemas/chore.toml`

### AI Perception API (v0.131.0)
Headless gameplay protocol, AI agents perceive and act in the game world via structured JSON instead of rendered frames. Validates distance for interactions (5m), perception range (20m).
- WebSocket messages: `game_perceive` (room + nearby + environment), `game_interact` (action on entity), `game_query_inventory`, `game_query_entity`
- Server: `src/relay/handlers/msg_handlers.rs` (handle_game_perceive, handle_game_interact, etc.), `src/relay/relay.rs` (routing)
- Docs: `docs/ai/onboarding.md` (Playing the Game section), `docs/design/ai_interface.md` (Game Participation role)
- Test script: `scripts/test-perception-api.js`

### Unified Binary Deploy
VPS runs `HumanityOS --headless`. relay.db at `/opt/Humanity/data/`. systemd service updated (v0.90.0).
- Server: `src/main.rs`, `src/relay/`

---

## Native Desktop Client (egui)

### The native app on Android, rung A1: the app's pages on a phone (2026-11-14)
The same native app (egui pages, chat, Settings) as an APK for an Android phone (arm64, Android 8.0
and later), built free on GitHub's runners; installed by sideloading (android/README.md has the
steps). In testing on the operator's phone (2026-12-01: BUG-444 was found holding a button on it), and each release carries the APK.
- Build: `.github/workflows/build-android.yml` runs `android/build-apk.sh` (cargo-ndk builds the
  engine's lib as a `cdylib`; aapt2, zipalign and apksigner package a NativeActivity APK, no
  Gradle; since 2026-11-20 three small Java classes under `android/java/` compiled with javac and d8,
  "The Java in the APK" in android/README.md). Release tags publish `HumanityOS-android-arm64.apk` once the project's signing
  key exists (`just android-signing-key`, `scripts/android-signing-key.sh`); else a test-signed
  workflow artifact. Tool comparison: `docs/reference/research/2026-11-14-android-build-tools/`.
- Entry: `src/android.rs` (`android_main`; HOME and TMPDIR in the app's private folder; the APK's page
  files, `scripts/lib/release-files.js --phone-list`, copied once per version; stdout and stderr to
  logcat).
- Lifecycle: `src/engine/app_lifecycle.rs` (surface dropped on `suspended`, rebuilt on `resumed`;
  `Renderer::drop_surface` / `recreate_surface` in `src/renderer/surface.rs`).
- The part of the window a person can see (2026-11-22): the pages laid out clear of Android's status
  bar, navigation bar, a cutout and the on-screen keyboard; a focused text box scrolled into view when
  the keyboard comes up. `src/gui/visible_area.rs` (`before_frame`, `keep_in_view`), Android's insets
  through `android/java/.../VisibleArea.java` and NativeActivity's content rect.
- The keyboard through a real text connection (2026-12-04, BUG-461): swipe typing, picked
  suggestions, voice typing and the keyboard's emoji (skin tones, flags, joined families) type into
  the app's boxes, the word being composed shows selected as it is typed, Backspace deletes a whole
  emoji, a tap on the focused box opens the keyboard again and secret boxes (passphrases, PINs, the
  recovery phrase; `text_input::mark_private`) get a password keyboard with no suggestions and no
  learning. `android/java/.../TextInput.java` gives the keyboard an editor (an invisible view whose
  `onCreateInputConnection` is Android's own `BaseInputConnection` over a copy of the box) and reports
  each change; `src/gui/text_input.rs` (`events_between`, `Bridge`) turns each step into egui events
  and keeps the copy in step with the box. No library: GameActivity was compared and rejected (the
  module's notes). Tests: `src/gui/text_input_tests.rs`, `android_java::tests::the_keyboard_connection_reports_every_change_and_keeps_secrets`.
- What a phone lacks, said on screen: `crates/humanity-core/src/platform/device.rs` (`Capability`,
  `has`, `notice_key`; words `device.*`): no 3D world (Play's notice, every way in lands on Play), no
  launching programs (Apps page). tray-icon, arboard and keyring left out of the phone build; the chat
  socket on rustls there.
- Weak phones' graphics (2026-11-30, the village pilot's C9): every adapter offered is ranked and the
  first whose device starts draws the pages, on wgpu's light (WebGL2) limits when it falls short of
  the standard ones, and through OpenGL ES in a second pass when Vulkan offered nothing that worked
  (`src/renderer/gpu_choice.rs`, pure and host-tested; `PagesGpu::new`, `Renderer::native_pages_gpu`).
  When nothing can draw: the words (what the app needs, what this phone offered and why each fell
  short, the website chat with this server's address, `device.no_gpu_*`) in Android's own dialog
  (`src/engine/no_gpu.rs`, `android/java/.../NoGpu.java`) with Open the website chat and Close. A
  desktop on graphics that draw only the pages notes the 3D world missing (`device::note_missing`,
  words `device.world_3d_graphics`) and never builds it. `gui::website_chat` gives the address.
- Calls in the phone app (2026-11-30, the village pilot's C3): every way into a call (the person
  card's Call, the incoming call's Accept, a voice room's join) goes through the call gate
  (`src/gui/pages/chat/call_gate.rs`): on a phone the microphone is asked for only then, after a card
  says why (`calls.mic_*`), through `src/gui/pages/chat/mic_access.rs` and
  `android/java/.../Microphone.java` (manifest `RECORD_AUDIO`); not allowed, Ask again; refused for
  good, the device notice (`device.voice_calls`, `Capability::VoiceCalls`) with Open Android's
  settings and the website chat's address, and a call held on the card goes ahead once allowed. The
  capture is the desktop's own (`src/net/voice.rs`, cpal's AAudio backend on Android); a microphone
  that will not open says so under the call bar (`calls.voice_failed`). Not yet tried on a phone.
- Scanning a code with the camera (2026-12-08, the village pilot's C6 (b) and C11 (c)): the scanner
  (`src/gui/scan/mod.rs`, drawn every frame from `frame_ui_run.rs`) opens from Scan beside My code
  (People on a phone, the desktop's people column) and from the first run's "Scan the code from my
  other device" (`title.rs`). The camera is asked for only then, after the scanner says why
  (`scan.*`), through `src/gui/scan/camera.rs` (the `CameraAccess` trait, a stand-in for tests) and
  `android/java/.../Camera.java` (Camera2, the back camera's brightness plane at 1280 px or less,
  autofocus, the flashlight; manifest `CAMERA` with `android.hardware.camera` not required); not
  allowed, Ask again; refused for good, the device notice (`device.scan_codes`,
  `Capability::ScanCodes`) with Open Android's settings; always a box for the link pasted. Frames are
  read on the `qr-read` thread by quircs (`src/gui/scan/read.rs`; no AI model; the comparison in
  `docs/reference/research/2026-12-08-qr-scanning/`). A My code goes to `links::arrive` as an opened
  link does; a device-link code (`net::identity::device_link_seed`) becomes the account through
  `title::recover_from_seed`, the typed words' path; a code not ours keeps reading with the
  router's words; someone's device link is never opened as a person. The camera stops on Close, Back,
  a code read and the app leaving the screen (`left_app`). A desktop has no camera reader and says so
  (`device.scan_codes_desktop`). The website: Scan at the head of the People list, beside My code (gone from the Account menu, 2026-12-19)
  (`web/chat/chat-people.js` `scanCode`, `chat-profile.js` `scanQrWithCamera` with the browser's
  BarcodeDetector), the code going where a pasted one goes; a browser without a reader says so
  (`scan.web_unsupported`). Tests: `src/gui/scan/tests.rs` (our codes drawn and photographed),
  `identity.rs` `a_device_link_reads_back_to_its_seed_and_name`, `tests/android_manifest_lint.rs`,
  `scripts/tests/chat-people-web.test.js`. Not yet tried on a phone.
- Remembering the key on a phone (2026-11-20): Settings, Unlock on App Launch's two remembering modes
  through Android's key store, the same secret sealed (AES-256-GCM) by a non-exportable key it makes
  (StrongBox, else secure hardware, else software, said in Settings with `unlock.*` words; usable
  only while the phone is unlocked, Android 9+). File format, names and the file store
  (`KeyFileStore` over a `Sealer`, host-tested with a stand-in key store; a file this phone's key
  store has no key for reads as nothing remembered and is removed)
  `crates/humanity-core/src/platform/key_wrap.rs`; backend `auto_unlock.rs` (`android_key_store`,
  `KeyStoreKind`, `remembered_slot`, `mode_words`, `protection`); JNI `platform/android_jni.rs`;
  Java `android/java/.../KeyStoreBridge.java`; the calls checked against the Java by
  `platform/android_java.rs`'s test. Settings card: `src/gui/pages/settings.rs` (`mode_words`).
  Row in docs/reference/cryptography.md.
- Switching Unlock on App Launch (2026-11-20, BUG-335): every switch, desktop and phone, goes
  through `auto_unlock::remember` (keeps the new mode's secret, forgets every other mode's) via
  `set_unlock_mode` in `src/gui/widgets/passphrase_modal.rs`; at start-up `auto_unlock::start_up`
  treats a mode whose secret is gone as Always ask, so Remember works again in one click.
- Touch: theme token `touch_target` (44 points, Settings > Widgets) as the smallest control height on
  a phone. `HUMANITY_PHONE_PREVIEW=1` shows the phone's view on a desktop; a test lays one thread out
  as a phone with `device::set_phone_preview_here` (2026-11-27).
- The tester's path on a phone (2026-11-27, docs/design/phone-tester-path.md): `Theme::touch_style`
  (controls a touch target tall AND wide) and `src/gui/widgets/touch.rs` (`small_button`, `link`,
  `TouchField::touch` for text boxes, the universal Button's least size; `tests/touch_widgets_lint.rs`
  refuses egui's small button); `visible_area::add_kept` (a text box a finger's height, kept above the
  keyboard); Settings' sections as one box across the top on a narrow screen; glossary words opened by
  a TAP on a phone; Skip setup lands on the Chat page on a phone. Measured by the sweep
  `src/gui/phone_path_tests.rs` (every first-run step, the tour, Settings' sections and every menu page
  at 412 x 915 upright and sideways, laid out as a phone lays it out: FIT, TAP, KEYBOARD, TAP on the
  top menu's rows too; budget `tests/fixtures/phone-path-budget.txt`) and on the website by
  `scripts/phone-web.js` (`just verify-phone-web`, pages in `scripts/lib/phone-path.json`, the Market
  among them since 2026-11-28) with the "pointer: coarse" rules in `web/shared/theme.css`
  (`--touch-target`). On a phone the top menu's two rows are a finger tall, every button in them at
  least the touch target (`escape_menu::primary_height`, `secondary_height`; 2026-11-28, BUG-417).
  The Bugs page in both apps says how to send a screenshot (`bugs.screenshot_note`; the word is
  marked, and the glossary's Screenshot entry says how to take one on each kind of device).
- The Chat page's phone layout (2026-11-27, docs/design/chat-layout.md "The phone layout"): ONE header
  row over the conversation (`src/gui/pages/chat/phone_header.rs`: the Rooms arrow, "server / # room"
  with the connection dot and the description under it, the room menu with Copy link, Switch server,
  About this room and the room's notification setting; a DM's Report, Block and Mute; a group's Copy
  invite), the server strip folded into it (`server_strip::draw_folded`, `short_label`); the box the
  bar's whole width with Attach, the message tools (search, pins, the commands' help) and Send in a row
  under it (`chat/composer_tools.rs`, who can read the room between them, `access::draw_audience_compact`);
  the top menu's second row with no More of its own, sliding sideways (`escape_menu::secondary_tab`);
  and on a phone turned with the keyboard up the conversation takes the screen
  (`chat::typing_on_short_screen`, used by `engine/frame_ui_run.rs` and `gui/bottom_strip.rs`). The rows
  above the messages went from 257 of 843 points to 137 on the operator's phone (measured,
  `chat/phone_layout_tests.rs`; the website 209 to 86 CSS pixels). The website mirrors it under 640 px: `web/chat/phone.css`,
  `web/chat/chat-phone.js` (the room bar, its menu, the message tools), held by
  `scripts/tests/chat-phone-web.test.js`.
- Finding and adding people (2026-11-30, docs/design/chat-layout.md "Finding and adding people"; pilot gap C6):
  the phone's People list (`src/gui/pages/chat/people.rs`, a People button in `phone_header.rs`; web
  `web/chat/chat-people.js`, `#room-bar-people`): here, friends, the server's members, a search by name, rows a
  finger tall, a tap opens the card. My code (`people/my_code.rs`, web `openMyCode`): a QR code and the link
  `https://<server>/add#<did:hum code>` (`people/add_link.rs`, `web/shared/add-link.js`, fixture
  `scripts/tests/fixtures/add-link-v1.json`), what it reveals said plainly, Who can reach me one tap away; it
  replaced the website's JSON contact card. The `/add` page (`web/pages/add.html`, `add-app.js`) for a phone
  without the app. On the card (`people/card_actions.rs`): Add sends the contact request on its tap only;
  Invite to a group or room for a friend, a group's ticket sent sealed as `[[hum:group-invite:v1]]` and drawn with
  Join (`people/group_invite.rs`, web `parseInvite`). The router entry for `/add` is the link router's.
  Since 2026-12-19 (web-native-parity.md, rung 2) the website's member list is drawn as the desktop's: My code
  and Scan first, then "Friends (n)" and this server's members, online first, with the follow arrows and a
  muted name for someone offline or blocked; its buttons are the one shared `.hos-button`.
- Pages-only start (2026-11-20): `src/engine/renderer_slot.rs` (`RendererSlot`: the pages' GPU always,
  the 3D world's renderer built on a worker thread or on demand, installed on the frame with
  `poll_world`; a stray reach logged by its source line; `pipeline_counts` from wgpu's own report) and
  `src/renderer/pages_gpu.rs` (`PagesGpu`: adapter, device, surface). A phone and the phone preview
  start pages-only and never build the world.
- The desktop starts pages-first too (2026-11-20, `src/engine/world_prep.rs`): the first frame with
  only the pages' GPU, and the world's renderer, star sky and planet surfaces prepared when Play is
  pressed (the default), beside the pages after the first frame, or before the pages: Settings >
  Graphics > General > Prepare the 3D world (`world_prep` in the config; each choice with what it costs,
  the one this start used with this start's own times; applies at the next start). Switches:
  `HUMANITY_WORLD_PREP=on_play|background|at_start`, `HUMANITY_PAGES_FIRST=1` (on Play) / `=0` (the old
  order). The build runs off the frame (`src/renderer/world_build.rs`: `Renderer::build_world_detached`
  from `WorldInputs` without the surface, `adopt_surface` hands it over, `Worker`, eight named steps);
  beside the pages it is polite (every thread it starts below normal priority, the cloud volumes sent a
  slab at a time). The frame's share (looking, installing) is timed against a 2 ms budget
  (`[WorldPrep] on-frame work ...`). Play before it is ready keeps the page with a progress card (the
  step in words, n of 10, a bar, "Stay on the pages") and opens the world by itself when ready. The dev
  autopilot's entry answers once the world has loaded (`waited_for_world_ms`), so rigs wait for the
  world, never a sleep; rigs take the first frame as their boot signal.
- Drawing only on change on a phone (2026-11-20): `src/engine/redraw.rs` (input, egui's repaint
  requests from any thread, a network tick that draws only when the pages' data changed, a dev
  request; `[Redraw]` frame counts every 10 s, `[Boot] first frame drawn ... ms`; `HUMANITY_REDRAW_ALWAYS=1`
  to compare). The image cache's workers wake the frame (`WakeSender`); the Music page asks for frames
  while music plays.
- Rig: `just verify-phone-start` (`scripts/verify-phone-start.js`, judge `scripts/lib/phone-start-judge.js`,
  `scripts/tests/phone-start-judge.test.js`): six boots (desktop on Play, background, Play during the
  background preparation, old order, phone preview, before), wgpu's pipeline counts, stray reaches, the
  frame's share against its 2 ms budget, page frames while the world is prepared, idle frames, start
  times. `scripts/boot-timing.js` reports the pages ready and the world ready after Play apart
  (`scripts/lib/startup-times.js`, `scripts/tests/startup-times.test.js`).
- Download page (website): the Android card shows the APK and the install walk-through only when the
  newest release in `/releases/manifest.json` carries `HumanityOS-android-arm64.apk`, else "not
  published yet" (`web/pages/download.html`, `download-app.js`, words `download.android_*`; test
  `scripts/tests/download-web.test.js`). The VPS mirror takes the APK as optional (`PHONE_RE`).
- Checks: `scripts/tests/build-android.test.js` (manifest, entry point, gated crates, mirror,
  signed-only release, the phone's file list).
- Checks since 2026-11-20: `tests/android_manifest_lint.rs` (the service, its type and property, the
  permissions, the Java built in) and `scripts/tests/build-android.test.js` (the desktop keeps keyring).
- Plan and the later rungs (the 3D world, F-Droid): `docs/design/platforms.md`.

### The app offers its own updates, on the phone too (2026-11-27)
The phone app notices a new release and offers it, so a tester never has to find a release page; the
desktop offers its updates the same way. A line at the bottom of every app page, never a window: "A new
version of HumanityOS is ready: v0.X, 87 MB." with Download and Not now; then the download's progress;
then Install on a phone (Android asks the person to confirm) or Restart to apply on a desktop; a stopped
download says why with Try again. Not yet run on a phone.
- The check, both platforms: `src/updater.rs` (`Updater::check_at_start`, `poll` once an hour by the
  clock, a failed check tried again; `UpdateTarget` Desktop or Phone; `evaluate_update`; the frame woken
  by a background result, `Waker`). Settings > Updates "Look for updates" (Always / Never by itself)
  kept in config.json `update_channel` (before, it went back to Always at every start); Check now looks
  once whatever it says.
- The phone's part: `src/updater/phone.rs` (`apk_assets`: the release's `HumanityOS-android-arm64.apk`
  AND its `.sha256`, else nothing is offered; `download_apk`: checksum first, the APK streamed and hashed
  into `files/updates/HumanityOS-<version>.apk.part`, renamed only on a match, deleted on a mismatch;
  `stale`/`clean_up` at start; `stage`, `commit`, `abandon`). Java: `android/java/.../UpdateInstall.java`
  (a PackageInstaller session since 2026-11-28: `stage` streams the checked APK into it, hashing it and
  taking only the signed bytes for an install by itself, `commit` and `abandon`; `metered`, `screenOn`;
  the class is the receiver of Android's answer, not exported, kept for `take`); manifest
  REQUEST_INSTALL_PACKAGES, UPDATE_PACKAGES_WITHOUT_USER_ACTION, ACCESS_NETWORK_STATE and the receiver;
  JNI `android_jni::update_stage`, `update_commit`, `update_abandon`, `update_take`, `network_metered`,
  `screen_on`.
- Install by itself (2026-11-28, Android 12 and later): Settings > Updates on the phone, "When a new
  version is found": Install by itself (the default, operator 2026-11-28: "I feel like auto-update should
  be default on to protect users.") or Ask me first (`updater::InstallMode`, config.json
  `update_install`). By itself downloads on its own only on Wi-Fi (`UpdateInstall.metered`; "Also
  download on mobile data", off by default, config.json `update_mobile_data`, operator: "Default to
  install by itself, with the option to auto download on wifi, and for people with unlimited data they
  can have it auto-update on mobile data."; each update was the whole app, about 170 MB, until the
  smaller updates below) and only a
  release whose signed manifest lists the APK (`phone::vet`, `verify_release_artifact_with`;
  `scripts/make-release-manifest.js` and `just sign-release` list the APK); a download by itself that
  moves onto mobile data stops and waits for Wi-Fi. It installs when the screen turns off with the app
  open, or a minute after the person leaves while Android keeps it running (`Updater::left_app` from
  `engine/app_lifecycle.rs` `suspended`, `install_if_away` each tick while away in
  `engine/event_loop.rs`), never while they left words behind (`src/gui/drafts.rs`, one list of every
  draft read from each page's state, held by a test that fails on an unlisted multi-line text box),
  streamed first and handed over only if, asked again then, they are still away and unwatching
  (`stage`, `commit`, `abandon`; failed hand-offs and leftovers never handed over dropped, `clear` at
  start, which leaves a committed session waiting for the person alone). In BOTH
  modes the release's signed manifest is read before any install: when it lists the APK, Android is
  handed only those bytes and a mismatch is refused and deleted; a manifest that does not check out
  (another version included, checked before what it lists) is refused; only no manifest or one not
  listing the APK asks without a hash, saying which and that only Android's same-key check protects
  it. Once a signed record was seen (config.json `update_signed_seen`) such a release is suspect: never
  by itself, warned before any asked install. Install reads the manifest again unless it was signed;
  an unreadable one (or a version missing from the release list) is retried once a minute. Not now holds
  the version for the run; with Stay connected on a notice says it stops. Otherwise, and when Android
  wants the person anyway (Android 11 and older, "Install unknown apps" off, Android asking), it asks
  and the line says why as Android's rule.
  "Updated to v..." once at the next start (`phone::take_updated`). The desktop's update matches its
  binary by exact name (`desktop_asset_name`), never the relay's. Finding:
  `docs/reference/findings/2026-11-28-android-self-update.md`.
- The line: `src/gui/bottom_strip/update_offer.rs` (`sentence`, `detail`, `actions`, shared with
  `src/gui/pages/settings/updates.rs`, which moved out of settings.rs). Words `app_update.*`; the
  world's HUD notice uses `app_update.toast`. The phone hides the version picker and says why (Android
  does not install an older version over a newer one).
- The release workflow checks the APK's checksum (`sha256sum -c`) before publishing both
  (`.github/workflows/build-android.yml`). The website's Download page says the phone app updates itself
  (`download.android_updating`).
- Security model and the installer route: `docs/design/platforms.md`, rung A2, "The app updates itself".
- Checks: `src/updater/phone_tests.rs` (the feed parser, newer only, a checksum mismatch refused against
  a loopback server, the Java's folder and names, the workflow), `src/updater.rs` tests (Look for
  updates off stops every check; kept across a restart), `src/gui/bottom_strip/update_offer_tests.rs`
  (the line takes room only with something to offer; since 2026-11-28 it steps aside on a phone while a
  box is typed in, Not now hides each step until the next start, "Updated to" shows once),
  `tests/android_manifest_lint.rs` (the permissions and the private receiver, no provider),
  `platform::android_java`'s test (the JNI calls against the Java). Since 2026-11-28 also: the Java's
  answers and USER_ACTION_NOT_REQUIRED only when by itself, a signed manifest not listing the APK
  refused (`phone_tests.rs`); by itself only when left without typing, a failed check or Android asking
  falls back to asking, Install by itself kept across a restart (`src/updater.rs` tests).

### Updates continue where they stopped, download only what changed, and a bad release can be held back (2026-11-29)
The first three of the update improvements the operator approved on 2026-11-28 (design, measurements
and the remaining rungs: `docs/design/platforms.md`, rung A2). Not yet run on a phone.
- Continue where stopped: `src/updater/fetch.rs` `to_part` (HTTP `Range: bytes=<held>-` into the
  `.part`, the whole file hashed, a dropped connection tried again after 2, 5 and 15 s, a continued file
  that does not match fetched whole once); the phone's APK, its files and the desktop's exe all use it;
  a start keeps a newer part (`phone::stale`, `Updater::cleanup_old_versions`); a download by itself
  whose connection stays down continues in a minute (`app_update.offer_interrupted`).
- Only what changed: `src/updater/data_sync.rs` (`plan`, `stage`, `commit_at_start` called first in
  `src/android.rs`, `make_plan`, `download_with`): the files whose size or SHA-256 differ from the data
  manifest (`scripts/gen-data-manifest.js`, now with `world` and `compiled_in`, no per-file address),
  staged in `updates/data-<version>/` and moved in by rename at the program's next start; then the
  update APK (`HumanityOS-android-arm64-update.apk`, `android/build-apk.sh` step 3c, the program alone)
  or nothing for a release of files only (`program` fingerprint, `scripts/lib/program-fingerprint.js`,
  in the signed manifest; `data-version.json`). The signed manifest lists both parts
  (`scripts/make-release-manifest.js`, `just sign-release`; `phone::Signed`). The line names the real
  size (`app_update.offer_smaller`); a release of files only says `app_update.ready_files`; a mismatch
  is refused (`app_update.file_mismatch`) and Try again takes the whole APK. Since the review of
  2026-11-29: planned on the download's own thread (`phone_download`), a smaller route the network
  cannot fetch falls back to the whole APK at once (`app_update.smaller_fell_back`), a nearly whole one
  or one of over 2,000 files takes the whole APK, the move at start is all or nothing
  (`app_update.files_unfinished`), older staged files are dropped, and a download by itself that keeps
  failing waits longer each time, up to an hour.
- With no signed release manifest (2026-12-04, BUG-460): the update APK carries the release's data
  manifest (`assets/data-manifest.json` (inside the APK), `android/build-apk.sh` step 3c), and the phone checks the
  update APK's signing certificate is the installed app's before it reads it
  (`UpdateInstall.java` `inspect`, `phone::inspect`, `data_sync::Vouch::UpdateApk`); every file is still
  checked against that manifest's hash, a certificate that differs is refused
  (`app_update.update_apk_refused`). A "no signed manifest" answer is asked again once the release
  carries one (`Updater::recheck_unsigned`); the line says "up to" the whole size before the plan
  (`app_update.size_up_to`) and why the whole APK when it is chosen (`app_update.whole_*`). A release
  is published only once every file is on it (`scripts/publish-release.js`, the draft `just tag
  --release` makes).
- Holding back a bad release: `crates/humanity-protocol/src/release_hold.rs` (the signed statement and
  its check), `src/updater/hold.rs` (read from the release, remembered in config.json `update_holds`,
  obeyed: never offered, downloaded or installed, a phone's download deleted, the line says why,
  `app_update.held`; read hourly in every step and again at its fixed address right before every
  download, hand-off and swap, `hold::gate`; kept for every release, so the version picker never
  installs one), Settings > Updates "Hold back a release" on the computer holding the release key
  (`src/gui/pages/settings/release_hold.rs`, passphrase typed each time, never kept), `HumanityOS
  --hold-release`, `just hold-release` / `just lift-hold`; the step: `docs/ai/release.md`, "When a bad
  release ships".
- Checks: `src/updater/fetch_tests.rs`, `data_sync_tests.rs`, `smaller_tests.rs`, `update_apk_tests.rs`,
  `hold_tests.rs`, `phone_tests.rs`, `crates/humanity-protocol/src/release_hold_tests.rs`,
  `src/release_update.rs` tests, `scripts/tests/program-fingerprint.test.js`, `data-manifest.test.js`,
  `build-android.test.js`, `publish-release.test.js`.

### An update that does not work on this computer is left out, or left again (2026-12-23)
Computers only. A downloaded version is started once before it goes in, and stays out when it does not run
here; one that keeps stopping can be left for the version before, always after a question in the system's own
window, and with a copy of the person's files, saves and messages made first.
- The trial run: `src/updater/trial.rs` (`HumanityOS --runs-here`, answered first in `src/main.rs`); each
  release's programs are asked the same as they are built (`.github/workflows/build-desktop.yml`).
- The way back: `src/updater/way_back.rs` (`HumanityOS --way-back`): offered by the icon beside the clock after
  two crashes in a row, and by the game at its third start in a row without a good end; the copy goes into
  `backups/before-going-back-from-<version>/`; Settings > Updates names the version left.
- Design: `docs/design/updater.md`, "Going back to the version before". The person's guide:
  `docs/user/getting-started.md`, "If HumanityOS will not open after an update". Checks: `trial_tests.rs`,
  `way_back_tests.rs`, `desktop_tests.rs`.

### The native app on Android, rung A4: staying connected while closed (2026-11-20)
Settings, Notifications, "Stay connected while HumanityOS is closed" (phone only, off by default; the
hint says a notification stays in the bar and it uses some battery) runs a foreground service that
keeps the app's process and its own chat connection alive, so messages and notices arrive while the
app is not on the screen; no push service, nothing through Google. Not yet run on a phone.
- Setting: `LocalSettings::stay_connected` (`src/notifications/settings.rs`); the switch and the
  "Android blocks notices" and "Android refused" notices: `src/gui/pages/settings/notifications.rs`
  (`phone_rows`, in place of the tray's rows on a phone).
- Start and stop, asking to allow notices (Android 13+): `src/notifications/stay_connected.rs`
  (`apply`, `ask_for_notices`, `notices_allowed`); started at launch when on (`src/android.rs`).
- The service: `android/java/.../ChatService.java` (type `specialUse`, START_NOT_STICKY,
  stopWithTask), declared in `android/AndroidManifest.xml` with FOREGROUND_SERVICE,
  FOREGROUND_SERVICE_SPECIAL_USE and POST_NOTIFICATIONS.
- The phone's notices: the Android `Backend` in `src/notifications/toast.rs` through
  `android/java/.../Notices.java`; what they say follows "A notice shows" (who by default, the
  message only by choice), and a locked screen shows a line saying only that something new arrived
  in HumanityOS (`VISIBILITY_PRIVATE` with that line as the public version) unless the person turns
  off "Show a line on the locked screen" (`LocalSettings::lock_screen_line`, ON by default since
  2026-12-01, the operator's decision for people new to phones), and then nothing
  (`VISIBILITY_SECRET`); its hint says the line hides the message only where the phone's own "hide
  sensitive content" setting is on. Stopping right after starting cannot crash (ChatService
  stops itself after `startForeground` when told to stop before it got there).
- Nothing of the app's folder leaves the phone by backup or device transfer:
  `android/res/xml/data_extraction_rules.xml` (named by the manifest beside `allowBackup="false"`).
- Why a foreground service and not UnifiedPush or Google's push: `docs/design/platforms.md`, rung A4.
- Back by itself after a restart or an update (2026-12-04, BUG-462), when the identity opens without
  the person (Settings, Account, "Remember on this device"): the restart receiver
  `android/java/.../Boot.java` (BOOT_COMPLETED and MY_PACKAGE_REPLACED, RECEIVE_BOOT_COMPLETED,
  declared disabled and not exported; on exactly while the switch is: `Boot.follow` through
  `stay_connected::follow_restarts`, at every start of the phone app, Settings' switch and the first
  run's Turn on) loads the library and calls `src/android.rs`
  `Java_us_united_1humanity_humanityos_Boot_reconnect`, which starts the service within the
  broadcast (Android's exemption for starting a foreground service from these two) and the connection
  with no window: `src/engine/connection_only.rs` (`EngineState` booted with no GPU and no outside
  services, the hidden window's tick on a thread; `reconnects_alone` decides; a locked identity or a
  panic takes the service down). The windowed app takes over in the same process
  (`connection_only::RUNNER.hand_over`, first in `src/android.rs` `start`). The Java VM and the
  Application come from the receiver's arguments (`platform::android_jni::start_without_activity`).
  Settings says it under the switch (`notifications.battery_restart`, with Android's first-unlock wait
  named as its rule, Google's), and the update notice says it comes back (`app_update.notice_body`,
  taken back once it does). Not yet run on a phone.
- A swipe from the recent-apps list ends the app and its connection, as the switch's hint says
  (2026-12-04, BUG-463): the frame loop notices the activity going for good and the process ends
  (`src/engine/app_lifecycle.rs` `activity_ended`, `src/android.rs` `end_process`), so the next open
  starts fresh instead of hanging on the H logo.

### Reaching a closed phone: the first-run offer, a tap that opens the conversation, join links (2026-11-30)
The village pilot's gaps C1 and C10 (`docs/design/notifications.md` section 13). Not yet run on a phone.
- The first run offers staying connected once, on a phone after a server was chosen, off unless the
  person presses Turn on: `src/gui/pages/title_stay.rs` (step 4, between identity and ready).
- A tap on a message notice opens its conversation: the notice's place (`notifications::clicks::Place`)
  on its PendingIntent (`Notices.java` `openConversation`) to `android/java/.../Arrive.java`, a
  window-less activity that keeps it and brings the app forward; `src/links/mod.rs` `pump` opens it
  through `gui/pages/chat/notices.rs` `open_entry` (saved servers only), after the passphrase when needed.
- Battery savers: under the switch, the words, whether Android's optimisation leaves the app alone
  (`ChatService.batteryExempt`) and Open the battery list (`ChatService.openBatterySettings`, the list
  that needs no permission): `src/gui/pages/settings/notifications.rs` `battery_rows`,
  `src/notifications/stay_connected.rs`.
- iPhone: the chat page's Add to Home Screen card (`web/chat/chat-notify.js` `showIosHomeCard`).
- Join links: `https://<server>/join` (`web/pages/join.html`, `join-app.js`) opens the app through
  `humanityos://join` (the manifest's `OpenLink` alias of `Arrive`); the data-driven link router
  (`data/links/kinds.json`, `src/links/mod.rs` `route`, `handle`) and the join question that never
  connects without the person's yes (`src/links/join.rs`).
- A person's add link (`https://<server>/add#<code>`, chatpeople's My code) is the router's second
  kind (its `web` form in `data/links/kinds.json`): opened on the current or a saved server, after the
  join question for any other (`src/links/add.rs`), through `add_link::open_code`; the /add page offers
  Open in the HumanityOS app on Android.
- The website's notices never show a group invitation's ticket: "Invitation to <group>"
  (`web/chat/chat-notify.js` `shownText`).
- Checks: `src/links/tests.rs`, `src/gui/pages/title_stay_tests.rs`,
  `crates/humanity-core/src/platform/android_java.rs`, `tests/android_manifest_lint.rs`,
  `scripts/tests/chat-reach-web.test.js`, the phone path sweep's three new scenes.

### egui GUI System
Immediate-mode UI with theme.ron, 13 reusable widgets, 20+ pages.
- Native: `src/gui/` (theme.rs, widgets/, pages/)
- Data: `data/gui/theme.ron`

### Universal Widgets (v0.90.0)
13 widgets: badge, detail_row, search_bar, sidebar_nav, category_filter, stat_card, button, data_table, icons, item_list, modal, row, toolbar.
- Native: `src/gui/widgets/` (button.rs, data_table.rs, icons.rs, item_list.rs, modal.rs, row.rs, search_bar.rs, stat_display.rs, toolbar.rs, mod.rs)

### Theme System (v0.90.0)
6 new theme colors (bg_panel, bg_sidebar, bg_sidebar_dark, badge styling). Slider widget with blue-green-red gradient + animated RGB knob.
- Native: `src/gui/theme.rs`
- Data: `data/gui/theme.ron`

### Title
The title screen, a table of contents of the whole app (2026-12-10): Enter World, then every page by chapter read from `data/gui/navigation.json` (the top menu's and the Menu page's file), in columns as the width allows, then Quit. With the four corners chosen (2026-12-19, navigation-redesign.md 13.20, the operator: "We should make the title menu match the four corners menu"), the chapters are the four realms in the corners' places (Life top left, System top right, Play bottom left, Society bottom right; one column where two do not fit), each realm's heading opening the realm's own page as its corner does (13.22), its groups and pages A to Z under it, as the Menu page lists them. Where the 3D world cannot run, Enter World and Characters stay greyed with a lock and open to say why. Overlays on the 3D scene. It is what the app opens on (2026-12-11, the operator: "Yes, open Title"): Settings > Account > Boot page lists the title screen first, its default, then every page of the menu's rows by their own words, saved in config.json `default_page` as the page's id (an id no page has opens the title screen, with a warning in the log).
- Native: `src/gui/pages/title.rs` (`draw_hub`, `toc_columns`, `split_columns`, `realm_block`, `by_corner`), tests `src/gui/pages/title_toc_tests.rs` (`with_the_corners_the_title_is_the_four_realms_in_their_corners`); snapshots `title_tv`, `title_tv_corners`; the Boot page: `src/gui/navigation.rs` `Menu::boot_pages`, `src/config.rs` `boot_page`, tests `boot_pages_start_with_the_title_screen` and `the_boot_page_reads_back_and_opens_the_title_screen_by_default`

### A control that cannot be used here, and says why (2026-12-10)
Greyed in its place with a lock, opening on hover, a tap or the keyboard to write the reason under its words; never left out silently.
- Native: `src/gui/widgets/unavailable.rs` (`show`, `Look::Button` or `Look::Row`), tests `src/gui/widgets/unavailable_tests.rs`
- Web: `.btn-unavailable` in `web/shared/unavailable.css`, on the Widget Playground (`web/pages/widgets.html`)

### Top menu (the menu as data since 2026-11-03; two rows on the desktop since rung 2)
The menu at the top of every app page, on both apps, drawn from one file (docs/design/navigation.md;
rung 1, until then two hand-written copies that drifted). The file holds the design's eight
categories with every page placed in their rows, what is reachable outside the rows (each with why),
the desktop's timings, and `today_row.web`, the website's single row until rung 5. ON THE DESKTOP,
TWO ROWS (rung 2, 2026-11-03): the eight categories (Humanity, Play, Chat, Life, Apps, Library, Dev,
Settings; "Life" is a working name, the operator's to choose), Back and Forward (the app's history,
next entry), the Aa switch, the bell and help; under it the
category's pages, only pages that exist (People, Worlds and Servers wait for rung 7; Mission, Rules,
the Roadmap and the Devlog were built on the desktop 2026-12-17). Resting the pointer 200 ms on another category previews its row (Settings >
Appearance turns it off; Escape ends it); a row that does not fit puts the rest under More, never a
third row. Play: a press of any length opens Play's page, the game's hub, called Avatar since 2026-12-20 (since 2026-11-11 nothing in the menu goes into the world by itself; the 800 ms press and hold was taken out). Sizes and
category colours are theme tokens (`nav_primary_height` and siblings, `nav_cat_<id>`), each in
Settings. The Humanity and Dev side lists became their rows. (The file name `escape_menu.rs` is
older than the menu: it is not an in-game pause overlay.)
- Data: `data/gui/navigation.json` (words and hints by key in `data/i18n/en.json`; the own-life category's id is `own_life`, its name one word, `nav.own_life`), `data/gui/theme.ron` (the sizes and colours)
- Native: `src/gui/navigation.rs` (read once and again on a save, refused whole with the entry named when malformed; the exe's own copy otherwise; `Menu::desktop`, `place_of`), `src/gui/pages/escape_menu.rs` (the two rows, the preview, More, Play's hold; `end_preview` for Escape), `src/gui/pages/avatar.rs` (Play's page and `enter_world`), `src/gui/widgets/icons.rs` (`named`: the desktop's picture for each icon name; since 2026-12-10 every page of the file has one, the thirteen added drawn on the website's 48 grid from the same numbers as `web/shared/icons.js`, whose `weather` was redrawn to match), `src/gui/widgets/mod.rs` (`hold_step`, every hold's clock)
- Web: `web/shared/shell.js` (draws `NAV_ROW`, written into it by `scripts/gen-navigation.js` from the file and en.json; `web_label` keeps the website's Home tab saying Home)
- Tests: `src/gui/widgets/icons_tests.rs` (every page of the shipped file has its picture; every picture stays within a tenth of its size of its square at 18, 32 and 64 points), `src/gui/navigation_tests.rs` (the file reads, every GuiPage once, the rows as drawn hold only pages that exist, each once, a malformed row refused, each page's place), `src/gui/pages/escape_menu_tests.rs` (the rows are the file's, a click on each category, the preview's rest and leave, a click in the preview, the switch off, Play's tap, hold and button, More at 100/150/200% on 2560x1440 and 1280x720), `a11y_tests.rs` (`a11y_the_top_menu_names_and_hints_every_stop`), `font_size.rs` (two lines at every size), `scripts/tests/navigation-web.test.js`, `page_registry_lint`, `page_parity_lint` ("The top menu")
- Snapshots: `tests/snapshots/nav_rows_tv_100.png`, `_tv_200`, `_720_100`, `_720_200` and each `_preview`, `play_page.png`, and `nav_bar_full.png`, `nav_bar_wrapped.png`, `nav_bar_icon_only.png`

### The Menu page and the one-row top bar (2026-11-30; docs/design/navigation-redesign.md rungs 1 to 3)
From the operator on his phone: "Let's turn the main menu into a hamburger that's a table of contents like scrollable noncollapsible list." THE ONE-ROW TOP BAR: Back, Forward, the Menu button (the three-line icon and the word Menu, as How buttons show says), the breadcrumb (the H for Home, the parent page, the page on screen; the H and the parent are buttons, the page is words named "..., current page" for screen readers; the separator is decorative, the middle dot by default, the right arrow or right bullet by choice, from `data/gui/navigation.json`; when it does not fit, the parent becomes a "..." button that opens the Menu, then the page's name is cut), and the bell at the right edge (no "?": help is the Menu's Help chapter). A phone shows it by default, a computer keeps the two rows by default and can choose it (Top bar, in the Menu's last chapter and Settings > Appearance). THE MENU PAGE (`GuiPage::Menu`): every page in one scroll, a chapter per category (its page, then its row's pages, each row the whole width and a finger tall at least, the name at the heading size and the hint under it), then Help (the guidance for the page under the Menu, the keys on a computer, Report a problem) and How buttons show (icon and text / icon only / text only as radio buttons, the separator, the top bar). Its header has Back; it is a step opened From the page under it, and a page chosen in it takes its place in the history (Back from the page chosen returns to the page the Menu covered). Opened from the keyboard, its first row takes the keyboard, which goes back to the Menu button when it closes. THE PHONE'S OWN BACK BUTTON (winit's go-back key, `engine/frame_keys.rs`) closes the nearest thing: a popup, the bell's list, the help panel, the Menu, the chat's rooms list, else goes Back (a phone must confirm it on a device). THE LAST CHAT ROOM per server is saved (config.json `chat_last_rooms`; rooms the server listed only, never a conversation), so a restart opens it; a room the server no longer lists opens #global and is forgotten.
- Data: `data/gui/navigation.json` (`breadcrumb`: home, separators, the default; `menu.chapters_after`; Relay Control and the Menu in `outside` with their words), words `nav.*` and `menu.*` in `data/i18n/en.json`
- Native: `src/gui/pages/menu/mod.rs` (the page, `open`, `choose`, `phone_back`, `bar_choices`), `menu/bar.rs` (the bar, the fitting), `menu/crumbs.rs` (the path), `menu/prefs.rs` (`NavPrefs` in `GuiState.shell.nav`, `remember_room`, `room_to_open`), `src/gui/history.rs` (`leave_menu`), `src/gui/pages/escape_menu.rs` (`menu_bar`, `help_button_shown`, `rows_height` one row with the bar), `src/config.rs` (`nav_separator`, `nav_top_bar`, `chat_last_rooms`)
- Tests: `src/gui/pages/menu/menu_tests.rs` (every page's path, the fitting, the Menu in the history, the phone's Back order, the last room across a restart, the separators' glyphs, the bar on a phone and the TV, every row on the Menu, the keyboard's way in and out), `src/engine/frame_keys_tests.rs` (the go-back key), `a11y_tests.rs` (`a11y_the_one_row_bar_and_the_menu_page_name_and_hint_every_stop`), `phone_path_tests.rs` (`page_menu` held at no fault)
- Snapshots: `tests/snapshots/phone_menu.png`, `phone_menu_bar.png` (412 x 915 at 200%), `menu_page.png`, `menu_bar.png` (2560 x 1440)
- Fling (2026-12-01): a flicked list keeps scrolling and slows to a stop (its speed falls by e every 0.35 s, so about a second; a new touch or an end of the list stops it; none with Reduce motion), on the Menu page, the chat's People list and (2026-12-01, the operator: standard on every long list) Settings, the chat's messages and rooms list, the Library's lists and the Files page's lists: `src/gui/widgets/fling.rs` (`vertical`, `fling_step`, `release_speed`), which drives the finger dragging itself because egui's own kinetic scrolling hands over no speed on a phone drawing under about 30 frames a second. A list moved by the finger is not held to its end that frame, so the chat's messages (which stick to the newest) drag up. A new page gets it by building its list with `fling::vertical`; `tests/fling_lint.rs` counts the pages' bare vertical ScrollAreas and the count only goes down, so a new bare one fails there. Tests: `fling::tests`, `menu_tests.rs` `a_flick_keeps_the_menu_scrolling_then_it_slows_to_a_stop`, `fling_lists_tests.rs` `a_flick_keeps_settings_scrolling`, `tests/fling_lint.rs`. The phone's Back also closes My code and the People list on Chat (BUG-449).
- Website (2026-12-01, section 11 of the design): the same bar in `web/shared/shell.js` under 768 px (the width its menu already used) or by the person's choice, in place of the whole row: Back and Forward (the browser's history; resting where the browser's Navigation API says there is nothing, which Safari does not have yet), the Menu button, the breadcrumb (`nav` named "Where you are" holding an `ol`, the current page `aria-current="page"` named with the whole path, the separators `aria-hidden`; the same fitting: the parent becomes a "..." button to /menu, then the "..." goes, then the name ends in an ellipsis). No bell in it: the website's notices bell stays in the chat page's own header (docs/design/notifications.md), and the "?" is hidden there. `/menu` (`web/pages/menu.html` + `menu-app.js`): every page with a website address as a chapter per category, each a large row with its name and hint (a choice replaces the Menu in the history), Help (the topics for the page it was opened over from `data/help/topics.json`, Report a problem) and How buttons show (button style, separator, top bar, kept in the `humanity_settings` store as `nav_display_mode`, `nav_separator`, `nav_top_bar`; the Aa button writes `nav_display_mode` too). One data source: `scripts/gen-navigation.js` writes `NAV_TREE`, `NAV_OUTSIDE`, the separators, the chapters and the bar's words into shell.js, which exposes them and the path function as `window.hosNav`. Tests: `scripts/tests/navigation-web.test.js` (the path over every page with an address, the ARIA structure, the words), `scripts/lib/phone-path.json` (`menu` held, `how_to` showing the bar with a parent).

### The four corners on a computer and the website (2026-12-14; docs/design/navigation-redesign.md 13.8, rung 1, 13.11 to 13.23)
The operator's four realms, each in a corner of a computer's window in its own colour (13.5 to 13.7): Life top left (red: your things and money, home plans, notes, calendar, learning), System top right (grey: settings, the dev tools, cheats, the servers you run), Play bottom left (green: the game: characters, worlds, servers, crafting, inventory, quests, your ship and home), Society bottom right (blue: chat, people, groups and organisations, rules, laws, governance, sharing, HumanityOS itself). A THIRD CHOICE OF THE TOP BAR, "Four corners" (Top bar, in the Menu's last chapter and Settings > Appearance; a computer's only, a phone keeps its Menu page): the one-row bar runs between the top two corners, a new bar along the bottom holds the bottom two, and the chat button (the notices bell until 2026-12-18, 13.17) stands in it, on a light cyan band of its own along Society's slanted end (13.12, the operator: "the bell could be in a slanted sliver like the WIP badge"); it opens the chat box over the page. A CORNER OPENS ITS REALM'S OWN PAGE AND EVERY PAGE OF THE REALM IS A BUTTON IN ITS CORNER (2026-12-21, 13.22, the entry below). A realm's TABLE OF CONTENTS (System's More, and every corner with the words slanted): the Menu page holding that realm alone, its groups and their pages A to Z in the words shown, a page chosen there taking the Menu's place in the history; System's ends with the Menu's Help and How buttons show (13.19: the corners have no Menu button; `menu.chapters_after[].realm` in the file). A table of contents has no "You are here" line: its heading names the realm (2026-12-19; it had named the page it was opened over, "You are here: Humanity · Chat" over Play's pages), and the page listing every page at once is the other bars' (13.19, point 6: where each of the Menu page's pieces went). SECTIONS, NOT A LINE ACROSS (13.11, the operator: "What if we got rid of the full line and instead added slanted end caps to the life/play/etc. sections"): both bars are the page's own colour, and each corner holds its part of a bar, edged in its realm's colour and ended at 45 degrees back to the window's edge; after Life's come the clock, then Back and Forward, each half as wide again as it is tall (13.25; the Menu button and the path are the other top bars' only, 13.19). WHITE WORDS (13.12, the operator: "Let's do white text on all text by default"): every corner's icon and word are white (the corner ink, a colour of its own in Settings > Appearance since 2026-12-17, so a light theme keeps it white), the red and grey darkened so white reads on them at 4.5 to 1; the two bands keep dark ink, the only one that reads on yellow and light cyan. THE TINT (13.12, the operator: "add a vignette to the interior window area of the color of the page"; 13.13: "that vignette should be into those black bar spots so the window looks fuller. The vignette should adjust to fit the corner widget shape/size"): the window takes the colour of the realm you are in at its edges, into the bars between the sections, and along every corner's section, band and triangle, never over them, fading inward; strength and depth are sliders in Settings > Appearance (0 turns it off); lightning, fire and smoke designs are planned in 13.12 with their budgets. THE REALM YOU ARE IN has its corner in full colour, its word underlined and cycling through the menu's colours (13.12: the RGB cycle by default, kept readable, stilled by the theme's active border animation or animations switch); the other corners are dimmed. EVERY CORNER'S BORDER (13.13, the operator: "The corner widgets should all have active borders where the vignette runs along"): each section's edge is its realm's full colour at the active width, lit or not. THE WIP BADGE (13.11): the unfinished-software warning becomes a yellow band with the letters WIP on the slanted end of System's corner, the letters turned 45 degrees along it (13.13: "rotate the wip text 45 degrees so it looks in line with its spot"); resting the pointer on it shows the warning's sentence, pressing it opens the sentence ("WIP: work in progress", the glossary's card on warranty, the version) with What this means, which opens the Library's page on it; Escape or a click outside closes it. The warning strip along the bottom is gone with the corners; the title screen keeps the whole strip at every start, and phones and the other top bars keep it everywhere. THE CLOCK (13.14, the operator: "Let's do the clock on life. Form YYYY:MM:DD:HH:MM:SS"): the date and time, `2026:12:15:14:03:09`, on a light pink band along the slanted end of Life's corner, in the time zone of Settings > Appearance > Time zone (UTC written after the time when that is the zone, 13.16), its form in the language file; pressing it opens the Calendar on the day it shows. THE DOOR INTO THE WORLD (13.14, the operator: "for play I like the idea of the door for immediate entry on the sliver"): a door on a light pear band along the slanted end of Play's corner; one press goes straight into the world as the character played last and where (the character picker first when nothing has been played), while Play's corner opens Play's own page, Avatar. The two band colours have their rows in Settings > Appearance under The four corners. Play's pages that the operator asked for the same day (characters, worlds and their settings, a save editor, the aim upgrade) are planned in docs/design/play-pages.md. Each corner is a keyboard stop with its hint (what it opens), named "selected" for screen readers when lit; Tab reads the two bars left to right, the top one first (13.15). ON A NARROW WINDOW the clock gives way, and nothing in the bars overlaps down to 640 points wide (13.15). THE CHAT BUTTON'S whole band takes the press, as the other bands do. UNDER THE POINTER (13.16, the operator: "so people with poor vision see it clearly"): every corner, band and button of the bars takes the hover outline and fill, the app-wide hover tokens (Settings > Appearance). THE WEBSITE (rung 8, 2026-12-17, 13.15): the same four corners from the same file on a screen wider than 768 pixels when Four corners is chosen on the Menu page (a phone keeps its Menu bar): the sections, the clock (this computer's time or UTC, opening the Calendar), the WIP badge and its popup, the door (opening the download page: the world is in the desktop app), the lit realm's word and tint; a corner opens its realm's own page (13.22), and System's More /menu#system, the realm's groups and pages A to Z; the chat button on its band (13.17, the chat box on the website too). TWO WAYS TO SET THE WORD (question 1 of 13.9, still the operator's): `level` (the default: the icon in a triangle in the very corner, the word beside it inside the bar, nothing over the page) or `diagonal` (the operator's drawing: the word at 45 degrees on a larger triangle that reaches over the page's corner, its click area the triangle itself). Windows anchored to the bottom (dialogs, toasts, the chat videos' dock, the first minutes' card) stand on the bottom bar. THE WEBSITE STARTS IN THE CORNERS (13.21, 2026-12-19): with nothing chosen, a computer's website shows the four corners (it showed the two rows); its Settings > Appearance has the How buttons show choices too. A PHONE KEEPS ITS REALMS (13.21): the one-row bar stays, in the app with the corners chosen and on the website, but the Menu opens on four big buttons (Life, System, Play, Society, placed as the corners stand, the one you are in lit), each page shows its realm's colour at the screen's edges and the line under the bar is in that colour; the Four corners choice is offered on a phone. Not yet: the corners as the computer's own, the world and the title screen (rungs 2 to 6 of 13.8).
- Data: `data/gui/navigation.json` `realms` (`label_style`, each realm's id, words, icon, colour token, corner and groups of entry ids; every page in exactly one group, the file refused whole otherwise and read again when saved; modder guide `docs/user/creating/top-menu.md`), theme tokens `realm_life`, `realm_system`, `realm_play`, `realm_society`, `realm_bell`, `realm_clock`, `realm_door`, `realm_corner_size`, `realm_area_alpha`, `realm_area_depth` in `data/gui/theme.ron` (red `#BB5566`, grey `#767676`, green `#228833`, blue `#4477AA`, the bell's cyan `#66CCEE`, the clock's light pink `#FFAABB`, the door's light pear `#BBCC33`, each editable in Settings > Appearance; the sections' edges use `nav_active_border_width` and `border_width`, the badge `warning`), words `realm.*`, `nav.top_bar_corners`, `wip.badge`, `wip.badge_heading`, `settings.theme_realm_bell`, `settings.theme_realm_clock`, `settings.theme_realm_door`, `realm.clock_format`, `realm.clock_label`, `realm.clock_hint`, `realm.door_label`, `realm.door_hint`, `settings.theme_realm_area_*` in `data/i18n/en.json`
- Native: `src/gui/pages/menu/corners.rs` (the corners, the bottom bar, the sections `section`, `sliver`, `paint_sections`, `top_right_start`, `sorted`, `ink_on`; 13.12's `ink`, `lit_word`, `bell_band`, `band_rect`, `band_shape`, `vignette`), `src/gui/pages/menu/wip_badge.rs` (the badge and the warning under it), `src/gui/pages/menu/clock.rs` (13.14's clock), `src/gui/pages/menu/door.rs` (13.14's door, `icons::paint_door`), `src/gui/navigation.rs` (`Realms`, `check_realms`, `Menu::realm_of`, `realm_button`), `menu/prefs.rs` (`TopBar::Corners`, `top_bar`, `corners_on`), `menu/mod.rs` (`realm_chapters`), `menu/bar.rs` (the bar between the corners, the realm in the breadcrumb, the top sections painted under its buttons), `escape_menu.rs` (`bell_rect`), `notice_panel.rs` (the bell's place and its band, the list opening upward), `widgets/notice_bell.rs` (`notice_bell_on`, the bell on a band), `bottom_strip.rs` (`add_height`: the bottom bar counts in the strip's height; `draw_at` leaves the warning to the badge)
- Tests: `src/gui/pages/menu/corners_tests.rs` (every page in one realm and each realm in its corner, a bad file refused saying why, A to Z in the words shown, the corners' places and what a click opens, the lit realm, the bell, windows standing on the bottom bar, the slanted corners' click area, the ink's contrast, phones, the frame cost and one frame a second when idle (the clock's, 13.14); 13.11: the operator's colours, the sections' 45-degree ends, the bars holding sections and no line across, the badge and the warning it opens, the strip giving way to it; 13.12: white ink on every corner and dark on both bands, the bell on its band, the lit word's colour cycle staying readable; 13.13: the tint to the window's edges and round every corner's section and band, cut round a slanted corner's triangle, every section's edge full and at the active width, the WIP letters along the slant; 13.14: the clock's form, band and press, the door's band and press, both bands' colours and ink)
- Snapshots: `tests/snapshots/corners.png` (Notes under the corners, level words), `corners_slanted.png` (the same with the words at 45 degrees), `corners_realm.png` (Play's table of contents), `corners_wip.png` (Notes with the WIP badge's warning open), 2560 x 1440

### Pages folded together, a strip to go between them, and the corners' icons alone (2026-12-21, both apps; navigation-redesign.md 13.23)
The operator, 2026-12-21, asked whether to fold the corners' 45 buttons down to 27: "Fold them all". Pages
that belong together share one button in their corner: Planner (Tasks, Calendar, Notes), Library (and
How-to), Apps (and Calculator, Music, Websites), Profile (and Wallet), Dev (and AI, Claude, Journal,
Performance, Planet Tuner, Testing), Servers (the ones you run, and Server settings), Humanity (and
Mission), Roadmap (and Devlog), Rules (and Laws), Watch (and Studio). On each, a strip under the top bar
has a button for every one of them, the page on screen marked; on a phone too, a finger tall. The
corners' buttons are their icons alone unless "How buttons show" says otherwise, a choice of their own
(`corner_display_mode`). The two rows and the one-row bar are unchanged: they list every page.
- Data: an item's `parts` and `icon` in `data/gui/navigation.json` `realms`; words `realm.planner`, `realm.servers`, `realm.parts_label` and the folded buttons' hints; modder guide `docs/user/creating/top-menu.md`
- Native: `src/gui/pages/menu/parts_strip.rs`, `src/gui/navigation.rs` (`NavButton::parts`), `src/gui/pages/menu/realm_buttons.rs` (`set_display`), `src/gui/pages/menu/mod.rs` (`bar_choices`)
- Web: `web/shared/shell.js` (`navPartsStrip`, `navButtonOfPath`, `navCornerDisplay`), `web/shared/bar-choices.js`
- Tests: `src/gui/pages/menu/parts_strip_tests.rs`, `scripts/tests/corners-web.test.js`
- Snapshots: `tests/snapshots/corners.png`, `corners_dev.png`, `corners_names.png`, `corners_phone.png`

### The corners' icons down the sides, the name and what it does beside each, and a language button (2026-12-22, both apps; navigation-redesign.md 13.24 and 13.25)
The operator: "Same 4 corners. Icons go vertical from their corner icon with its label. Icons can be by
themselves, mouse over shows horizontal text then description continue right. Easier on the eyes. The
top remains the life button but, after that becomes the clock horizontally. Then extrapolate to all 4
corners." Each corner keeps its button and label; its realm's pages stand as icons in a column down the
window's side from a top corner and up it from a bottom one, the first nearest the corner. The bars are
one row tall: Life, the clock, Back and Forward, the WIP badge and System along the top; Play, the door,
the chat and Society along the bottom. Resting on an icon, or landing on it with the keyboard, opens one
line in its own row: its name in bold, then what it does (leftwards on the right side, the name still
next to the icon). Each icon stands 44 points tall where the window has room (`realms.icon_height`),
less on a lower window, down to 28, then each column's last place is More, the realm's table of
contents. With names chosen under "How buttons show" the columns are as wide as their longest name.
Phones keep the one-row bar and the Menu page, a phone held sideways too.
THE LANGUAGE BUTTON (the operator: "How is someone supposed to change the language on the web
presently?") is the first icon under System, over the lock: a list of every language file by its own
name in its own script, and a choice keeps the page. It stands beside the button style in the two rows,
and on the Menu page for a phone.
- Data: `data/gui/navigation.json` `realms.icon_height`; modder guide `docs/user/creating/top-menu.md`
- Native: `src/gui/pages/menu/corners.rs` (`layout`, `column`, `side_bars`, `hint_spot`), `src/gui/pages/menu/realm_buttons.rs` (`columns`), `src/gui/pages/menu/language_button.rs`, `src/gui/widgets/hint.rs` (`hint_at`)
- Web: `web/shared/shell.js` (`navColumn`, `navLayoutCorners`, `cornerLine`, `navLanguageButton`), `web/pages/menu-app.js`
- Tests: `src/gui/pages/menu/corners_tests.rs`, `src/gui/pages/menu/language_button_tests.rs`, `src/gui/widgets/hint_tests.rs`, `scripts/tests/corners-web.test.js`, `scripts/tests/corners-layout-web.test.js`

### Every page of a realm a button in its corner, and a corner opens its realm's own page (2026-12-21, both apps; navigation-redesign.md 13.22)
The operator, 2026-12-21: "Let's add all the buttons for the four corners menus to their respective
spot. Instead of clicking on life and going to a submenu, just go to the life page with its data and
what not. Life could be a combination of things, including profile." A press on a corner opens the
realm's own page: Life's Profile (who you are, body, notes, network, interests, wallet, market and
organisations on one page), System's Settings, Play's Avatar, Society's Humanity. Every page of the
realm stands as a button in its corner, in the file's order, each its icon
and name, with its hint, the page on screen marked in the realm's colour and said "selected" to a
screen reader; since 2026-12-22 in a column from the corner (the entry above). System's always ends in
More, for Help and How buttons show. Tab goes from each corner along its buttons. With the words slanted
a corner opens its table of contents (no columns); phones, which never show the corners, are unchanged.
- Data: `data/gui/navigation.json` `realms`, each realm's `page` and `corner_hint`, and its group order; words `realm.life_corner_hint` and the other three, `realm.more_hint`, `nav.more`; modder guide `docs/user/creating/top-menu.md`
- Native: `src/gui/pages/menu/realm_buttons.rs` (`own_page`, `opens`), `src/gui/pages/title.rs` (the headings), `src/gui/navigation.rs` (`check_realms`)
- Web: `web/shared/shell.js` (`navCornerEl`, `navRealmOpens`)
- Tests: `src/gui/pages/menu/corners_tests.rs` (`every_page_is_a_button_in_its_corners_section`, `the_corners_stand_in_the_corners_and_open_their_realms_own_page`, `a_bars_two_corners_share_its_width` and more), `scripts/tests/corners-web.test.js`
- Snapshots: `tests/snapshots/corners.png`, `corners_play_buttons.png` (Avatar, Play's own page, on the TV), `corners_small.png`, `corners_narrow.png`

### Back and Forward on the desktop (navigation rung 4, 2026-11-04)
The app's history, the way a web browser has one (operator, 2026-11-02: "We need to make it so the
back button on the mouse can take the user back to where they were like the internet browser.";
docs/design/navigation.md section 10). A STEP is a page, a Settings section chosen, a Dev or Profile
section, a chat channel or conversation (server and channel), a Files place or item, a Library
document, a how-to, a Maps view; at most 100, in memory for the session only. BACK AND FORWARD: the
mouse's back and forward buttons (egui `Extra1`/`Extra2`), Alt+Left and Alt+Right while no text box
has the keyboard (a text box keeps them as its word jumps), and the top menu's two arrows (dimmed
with a hint when there is nowhere to go). With a popup open, Back closes the popup first. ESCAPE:
a popup closes first; a page opened FROM inside another goes back to it (its inside steps
included); a page reached from the menu goes into the world; the world brings back the page left;
the title screen stays. Entering the world is never a step, and in the world the side buttons do
nothing (unbound, the operator's answer of 2026-11-03). The Library's own Back list joined the app's
(its reader's Back is the app's, shown while the step before is a Library document).
- Native: `src/gui/history.rs` (`GuiState::go`, `go_to`, `back`, `forward`, `back_out`, `escape`, `enter_world`, `leave_world`, `show_title`; `note_place`, once a frame, sees a place moved to inside a page; `frame`, the side buttons and Alt+arrows, from lib.rs; `close_popup`, which asks gui/layers.rs `close_nearest`), `src/gui/pages/escape_menu.rs` (the arrows), `src/gui/pages/library.rs` (`shown_place`, `show_place`), `data/keymaps.ron` (the Menu keys)
- Tests: `src/gui/history_tests.rs` (pages, a Settings section, a chat channel, a Files place, the cap, a popup closed first, Alt+Left in a text box, the side buttons on a page and in the world, Escape's rules, the world never a step), `tests/page_change_lint.rs` (`active_page` is assigned only in history.rs; it named 40 places when it went in)

### One layer order on both apps (navigation rung 3, 2026-11-04)
What is drawn over what, the operator's order (2026-11-02: "This way it hides/shades the top menu
buttons too"; docs/design/navigation.md section 6), nearest first: 1 tooltips, hints and toasts; 2
urgent (an incoming call and the call's own bar, at the top centre under the menus, over any popup,
never taking its typing); 3 to 5 a full-screen popup's controls, window and shade (the shade dims and
blocks both menus, the warning and the page); 9 the notices and help panels; 10 and 20 the menus; 21
the warning; 30 the footer; 40 the page's drop-downs and windows; 41+ the page. EVERY POPUP closes
with Back and Escape through one path (the image viewer, the help, passphrase-change, file picker,
document viewer, trading post and PIN popups included, which rung 4 left out); a popup asking for a
decision (the passphrase at start, the privacy choice, the death screen) keeps Back and Escape and
the page under it does not move. Escape closes a popup before the pinned help panel, on every screen.
On the website every z-index is on one scale and every modal covers the whole window, the menu and the
warning included (the Tasks, Trade, Wallet, Dev, Market, Guilds and vault modals had sat under the
menu, stopping at the warning); the incoming call is a band at the top centre that dims nothing.
Nothing on layer 1 takes a click (2026-11-15, BUG-316 and BUG-318): the toasts, the F2/F3/F4
readouts, the planet card, the drop overlay and note, the chat's full timestamp and the tip above a
bar are painted, not egui Areas, so a press goes through them to what is under them.
- Native: `src/gui/layers.rs` (`Layer` in his numbers, `area`, `window`, `painter`, `shade`, `seat`, `Close`, `close_nearest`, `urgent_top`, `arrange` from lib.rs last in the frame), `widgets/dialog.rs` and every popup, panel, toast and tooltip on it; `widgets/painted_card.rs` (`PaintedCard`: a framed card of words painted on a layer, registering no widget; `painted_card::rect`)
- Web: `data/gui/theme.ron` `z_*` tokens, written by `scripts/gen-theme-css.js` into `web/shared/theme.css` as `--z-tooltip` to `--z-page`; every page's and the shell's z-indexes on them
- Tests: `src/gui/layers_tests.rs` (the order with a popup, the notices panel, an incoming call and a toast, read from egui; the shade over both menus, the bell, the help button and the warning; a popup over the notices panel opened after a press on it; Back and Escape on seven popups; the raise plan), `tests/layer_lint.rs` (no egui Area, Window or Order outside layers.rs; it named 73 places in 28 files; no Area or Window on the tooltip layer, it named 6), `src/gui/tooltip_click_tests.rs` (a press through each painted surface lands on the button under it), `scripts/tests/z-index-scale-web.test.js` (the scale in his order, no z-index written as a number, every shade over the menu and the whole window; 123 numbers in 48 values and 17 shades when it went in), `wip-strip-room-web.test.js` and `wip-strip-web.test.js` (read through the scale)

### Settings Page
Graphics, audio, controls, game, account categories with sliders and toggles.
- Native: `src/gui/pages/settings.rs`

### When I sign in to this computer: nothing, in the background, or open (desktop app, 2026-12-09; three choices since base service piece 1e, 2026-12-15)
The operator: "When I first open the laptop after powering it on I want to open to the chat page or whatever is configured." Settings > Account, under Boot page (which page it opens on), has "When I sign in to this computer": Nothing; HumanityOS in the background (the base service alone, beside the clock, the entry starting `HumanityOS --background`); or HumanityOS, open on the Boot page (a plain launch). It was one switch, "Open HumanityOS when I sign in to this computer", until the base service gave a second thing to start. Choosing either adds the running copy of HumanityOS to the computer's own start-up list, Nothing takes it out again, and the entry's words say which it holds: on Linux and the other free desktops `~/.config/autostart/humanityos.desktop` (the XDG Autostart specification; `$XDG_CONFIG_HOME` honoured; Mint's Startup Applications lists it), on Windows the `HumanityOS` value under `HKCU\Software\Microsoft\Windows\CurrentVersion\Run` (Task Manager's Startup tab lists it; HumanityOS's only registry writes), on macOS `~/Library/LaunchAgents/us.united-humanity.humanityos.plist`. The entry is the truth, read each frame the row shows, so switching it off with the computer's own tools (Cinnamon's `X-GNOME-Autostart-enabled=false`, Task Manager's StartupApproved mark, a deleted file) reads as off; choosing clears Task Manager's mark. An entry that starts another copy says which and offers "Start this copy instead", keeping the choice; the row says where the entry lives and why a change failed, and that nothing shows HumanityOS runs when in the background is chosen with the icon beside the clock off. A phone shows a line that it opens apps its own way. No web twin: a web page cannot add itself to a start-up list. The first rung of the computer opening to HumanityOS (`docs/ai/linux-dev-box.md`, "The computer opens to HumanityOS").
- Core: `crates/humanity-core/src/platform/autostart.rs` (`supported`, `is_on`, `launches` giving an `Entry` of program and words, `turn_on`, `turn_off`, `location`; the formats in `xdg`, `launch_agent`, `run_key`), `platform/registry.rs` (`Key::bytes`)
- Native: `src/gui/pages/settings/start_at_sign_in.rs` (`row`, `Choice`)
- Data: `data/i18n/en.json` (`settings.start_at_sign_in*`)
- Tests: `every_awkward_path_reads_back_as_written`, `the_reserved_characters_take_both_escape_layers`, `a_switched_off_entry_reads_as_off`, `the_words_after_the_program_survive_every_format`, `writing_reading_and_removing_an_entry_in_a_scratch_folder`, `the_launch_agent_round_trips_and_escapes_xml`, `task_managers_mark_reads_enabled_on_even_and_disabled_on_odd`, `the_registry_write_and_delete_work_on_a_scratch_key` (Windows) (autostart.rs); `each_choice_reads_back_from_the_words_it_writes` (start_at_sign_in.rs)

### The splash: the window opens dark, with the mark, never white (desktop app, 2026-12-10)
The start-up work (the data, the saves, the services) takes a few seconds before the first page is drawn, and Windows fills a window nothing has drawn into with white, so the app opened as a bright white window for about three seconds (BUG-029). Now the theme's background, the HumanityOS mark and "Starting HumanityOS" are drawn into the window before it is shown and once more right after, and stay until the first page replaces them. The words show only when the fonts loaded that early can draw them (the person's own fonts come later), so a language they alone cover shows the mark alone, never boxes.
- Native: `src/engine/splash.rs` (`window_icon`, `show_window`, `draw`: the window's half) and `src/gui/splash.rs` (`mark`, `paint`: what it looks like), called from `src/lib.rs` `resumed` where the window is shown; the boot timer's `splash` phase (119 ms in the first rig boot)
- Data: `data/i18n/en.json` (`title.starting`), `assets/icon.png` (the mark, the window icon's own pixels)
- Tests: `snapshot_splash` (`src/gui/ui_snapshots.rs`, `tests/snapshots/splash.png`, 2560 x 1440)

### Synced folders: a folder kept the same on all my devices (desktop app, 2026-12-10)
The operator, moving development to a Linux laptop: "Is there any way through HumanityOS we could sync your memories?" Settings > Data > Storage > Synced folders: add a folder (a name and its full path); every other device signed in as the same person is offered it ("Where should it go on this computer?": Keep it here, or Not on this device) and each placed folder shows a status line (reading for the first time, up to date, changes waiting to go, files past the limits, names differing only in capitals, conflict copies kept, changes taken in), with "Check with my other devices" and "Stop syncing here" (every file stays). Changes travel as sealed notes to myself in my own mailbox (`[[hum:files:v1]]`, the tasks' way): the server never sees a file name or a byte of a file, and a device switched off for weeks catches up within the server's mail lifetime; a manifest on each new connection repairs anything lost. The merge never loses a version: each version carries a version vector (one counter per device that changed the file, Syncthing's technique), so which change was made on top of which is told exactly, in any order of arrival and after any number of changes; a change made on top of another replaces it, two made apart keep both (the later keeps the name, the other becomes `<name>.conflict-<8 hex>.<ext>`, named alike on every device), an edit always beats a deletion, the same bytes on both sides are one file. Writes are crash-safe, never through a link, a path names only the file whose name matches it exactly (a rename by letter case alone arrives intact on Windows), and whatever a change from another device replaces or removes is first copied to `<data folder>/synced/kept/` for 30 days (no copy, no change); a folder that cannot be read is never read as empty. A worker thread reads each folder every few seconds; the limits are in `data/synced_folders.toml` (any text editor, read again at every reading). The website only swallows the notes (it cannot keep a folder on the disk in step while closed). Design and rungs: `docs/design/synced-folders.md`.
- Core: `src/net/synced_folders.rs` (`Version`, `Vv`, `local_change`, `decide`, `take_in`, `take_scan`, `take_note`, `manifest_notes`, `answer_manifest`, `Synced` and its encrypted state file), `src/net/dm_pq.rs` (`CTL_FILES`)
- Engine: `src/engine/synced_folders.rs` (`ensure`, `pump`, `screens_dm`, `on_mailbox_read`, `FolderDisk`, `read_folder`), hooked in `engine/dm.rs`, `engine/bg_connections.rs`, `engine/frame_ws_poll.rs`
- Native: `src/gui/pages/settings/synced_folders.rs` (`draw`)
- Web: `web/chat/crypto.js` (`CTL_FILES`), `web/chat/chat-social.js` (`ingestDmControl` swallows it)
- Data: `data/synced_folders.toml`, `data/i18n/en.json` (`settings.synced.*`), `data/glossary.json` (`sync`)
- Tests: `src/net/synced_folders_tests.rs` (two simulated devices: version vectors, order of arrival, a deletion before its creation, forty changes made while the other was away, edits made apart, edit beats deletion, the same file on both, deletions, big files in parts, every note fitting once escaped, long manifests, offers, case clashes and a rename by case, a conflict copy that cannot be made, a folder that cannot be read, the state file), `src/engine/synced_folders_tests.rs` (reading a real folder, writing into one with its kept copies, no change without its copy, exact letter case, a reading that raced a change, typed paths), `scripts/tests/synced-folders-web.test.js`

### The Linux development laptop's tooling (2026-12-09)
Development can run on a Linux laptop while the Windows PC keeps the Claude app and the games (`docs/ai/linux-dev-box.md`). `scripts/install-linux.sh --dev-box` sets the laptop up in one run (the one Linux install script since 2026-12-16, entry below: everything `--develop` does, plus the SSH server, awake with the lid closed on mains power, tmux and Claude Code), skipping what is done and signing in to nothing. `archive-build.js` and `check-delivery.js` work off Windows (`v<version>_HumanityOS` and the stable `HumanityOS` beside `data/`; the new file renamed over a running one), and `just deliver-release [tag]` (`archive-build.js --from-release`) gives a machine that no longer compiles a release's own build: fast-forward, download the platform's asset with gh, archive and stamp it.
- Scripts: `scripts/install-linux.sh` (`--dev-box`), `scripts/archive-build.js` (`fromRelease`, `releaseAsset`), `scripts/check-delivery.js`, `Justfile` (`deliver-release`)
- Tests: `scripts/tests/platform-sweep.test.js` (archive-build's Windows-only reason; check-delivery off the list), `scripts/tests/check-delivery.test.js`

### Linux in one line, for people who have never used Linux (2026-12-16)
The operator: "Let's do a fresh linux install to full HOS gameplay and dev environment? Maybe a script that someone can download and does everything." One guide, the Library's Install on Linux (`docs/user/install-linux.md`), goes from a Windows PC to playing: back up, make the Linux Mint stick with Etcher, boot it, install, the first start (updates, the NVIDIA driver, a snapshot), then one line pasted into the Terminal: `wget -qO install-linux.sh https://united-humanity.us/install-linux.sh && bash install-linux.sh` (the website serves the script, copied by every deploy). It says what the computer has (processor, memory, disk, C library, graphics card, NVIDIA driver, Vulkan devices; an ARM computer is told plainly the app has no build for it), asks 1 Play or 2 Play and develop and every other question at once (git name and email, Claude Code: optional, default no), uses the password once for the system packages (waiting out a fresh system's package lock), downloads the newest release from the project's own server (newest tag with a Linux archive, checked, unpacked, the one before kept as `~/Games/HumanityOS.previous`), and adds HumanityOS to the menu with its icon. Developing adds the code in `~/Humanity`, Rust at the pinned version, Node 26 (the pinned version's line, `.node-version`), gh, just, the build slot, the hooks, the hourly build-folder guard, and `just doctor` at the end. `--play` works on any 64-bit Linux (no apt needed); `--check` only looks; `--uninstall` keeps the person's data; `--yes` takes the defaults; everything printed is kept in `~/humanityos-install.log`. The Download page's Linux card shows the line and links the guide. It replaced the old `scripts/linux-dev-box-setup.sh` (now `--dev-box`).
- Script: `scripts/install-linux.sh`; served by `scripts/sync-web-root.sh`
- Web: `web/pages/download.html` (the Linux card); `data/i18n/en.json` (`download.linux_*`)
- Docs: `docs/user/install-linux.md` (in the Library), `docs/contributor/setup-linux.md` (the one-step way), `docs/ai/linux-dev-box.md`
- Tests: `scripts/tests/install-linux.test.js` (the pieces, and the one line identical in the script, the guide and the page), `.github/workflows/install-linux.yml` (the whole run in a fresh Ubuntu 24.04 container, run again, then uninstalled)

### Every key in a text file: data/keybinds.toml and your own keybinds.toml, hot-reloaded (2026-12-08)
The operator: "Can we not make all bindings rebindable in a human readable format editable with a text editor like notepad++?" Every key the game reads is a line of `data/keybinds.toml` (TOML: `jump = ["Space"]`; several keys, `Ctrl+`/`Shift+`/`Alt+` chords, `[]` for none; W3C key codes with letters and digits bare), grouped as Settings > Controls shows them: movement, interaction, camera, world, hotbar, the construction editor, every screen (Back/Escape, the F1 key list, Back and Forward, the text size, the chat footer, paste a picture, push to talk) and the developer keys (F2 to F12). Nothing is fixed but what the operating system keeps (the Windows key, Print Screen, Alt+Tab, Alt+F4, Alt+Space, Alt+Escape, Ctrl+Escape, Ctrl+Shift+Escape, Ctrl+Alt+Delete), which the file and the page list with why. The defaults are built into the exe too and read from the data folder first (a mod is an edit there). The PERSON'S OWN changes go in `keybinds.toml` beside config.json (only the changed actions; the rest are listed as `#` notes); Settings > Controls writes only that file (config.json holds no key, and its old `keybind_overrides` and `voice_ptt_key` are gone). Both files are watched by the one data watcher (`FileWatcher::watch_file` for the one outside data/): a save changes what a key does on the next press; a file that does not read (a key name or action the game does not know, a key given to two actions, an action written twice, broken TOML) is refused whole, the keys stay as they were, and the page and a toast say which line and why. A person's file refused at START runs on every line of it that read, with the default for each line to fix, and the Controls page never writes over a file that does not read without first keeping it whole as `keybinds.kept-<n>.toml` beside it, saying where (BUG-479). The watch follows the file when the first-boot chooser's Portable moves it beside the exe. On a phone the card offers no text editor and says so. Settings > Controls lists every action by group with its words and hint from en.json, a primary and second key cell (chords captured with Ctrl/Shift/Alt held; a modifier alone binds itself; a key another action holds asks before moving), Open my key file (Notepad on Windows; the file is made first), Show the folder, Open the defaults, and the keys the system keeps. Settings > Audio's push key is the same binding. The F1 key list (`data/keymaps.ron`) writes `{action_id}` where a key goes, so it names the keys that work for this person. A key bound alone works with any modifier held; a chord needs exactly its modifiers and wins over the same key alone. The website does not run the 3D game, so it has no copy of this keymap (its page shortcuts are `data/keybindings/web.json`).
- Core: `crates/humanity-core/src/input/bindings.rs` (`GameAction` with stable ids, `Keymap`, `Keybinds`, `Mods`, `parse_chord`, `actions_for`, `egui_pressed`), `input/keymap_file.rs` (`parse_defaults`, `parse_person`, `person_file_text`, `Problem`), `input/key_names.rs` (`KEY_CODES`, `OS_RESERVED`), `hot_reload/watcher.rs` (`watch_file`), `embedded_data.rs` (`KEYBINDS_TOML`)
- Native: `src/config/keybinds_file.rs` (`load_at_boot`, `reload`, `apply_changes`, `save_if_changed`, `open_person_file`), `src/gui/pages/settings_controls.rs`, `src/engine/frame_keys.rs` (every key through the keymap), `src/engine/keybind_capture.rs`, `src/engine/hot_reload_gates.rs`, `src/gui/font_size.rs`, `src/gui/history.rs`, `src/gui/chat_box.rs`, `src/gui/pages/keymap.rs` (`live_keys`)
- Data: `data/keybinds.toml`, `data/keymaps.ron`, `data/i18n/en.json` (`controls.*`, `keys.*`)
- Tests: `every_action_the_code_handles_has_a_default_in_the_data_file`, `every_action_named_in_the_file_exists`, `no_key_is_written_into_rust_as_a_default` (bindings_tests.rs); `a_bad_key_name_or_a_doubled_key_is_refused_with_words` (keymap_file_tests.rs); `editing_the_persons_file_while_running_changes_what_a_key_does`, `a_broken_edit_is_refused_with_words_and_the_last_good_map_stays`, `the_controls_page_writes_the_persons_file_and_not_config_json` (config/keybinds_file_tests.rs); `free_key_binds_and_marks_the_key_file` (keybind_capture.rs); `every_key_is_listed_and_a_change_goes_to_the_key_file` (settings_controls_tests.rs); `the_key_list_names_the_live_keys` (keymap.rs)

### Avatar: you in the game, the page Play opens (2026-12-20; Play's one page from 2026-12-19; the game's hub since 2026-11-11)
The operator, 2026-12-20: "What if we do play, avatar, and home at the play area? I want a few buttons, maybe 1 or 2 more but, I feel like we could do better." Play names the realm and its button, and the page it opens is Avatar (`GuiPage::Avatar`, page id `avatar`, the website's `/avatar`; `GuiPage::Play`, `pages/play.rs` (renamed), `data/gui/play.ron` (renamed) and `/play` went with no alias, the names rule). Everything below is the same page under its new name (docs/design/top-menu-and-game-pages.md section 10), except that the same day its Your home column (the home's standing and what needs you, its storage, garden, mining and vehicles) went to the Your home page's Your things (the next entry): Avatar is you, with three columns, You, Quests and the fleet, and Crafting.
The operator, 2026-12-19: "How about instead of just a menu we actually move all of the data onto the play page? I'm sure it'd all fit quite nicely with how much optimizing we're doing. I have such a big TV that I use." Play in the top menu only ever opens this page (no press and hold, since 2026-11-11). On it: a title row (Collapse all, Expand all, Start collapsed, Arrange, Creative mode where the play mode allows it); a magenta banner with the world Enter the world goes into and who goes in, a button per character saved on this computer (which chooses them), Choose who and where (the full character picker) and Enter the world; then the columns of `data/gui/avatar.ron` (Notepad or Arrange): You (status, equipment, pack), Your home (how it stands and what needs you, the same drawing as the Your home page, a press opening that page at the part; then storage, the garden, mining, vehicles), Quests and the fleet (the quest cards, Available and Completed, the chain window; the fleet's stock), and Crafting (the recipe book). The Characters, Quests, Inventory and Crafting pages folded in and are gone; whatever opened one opens Play at its section (`GuiState::go_avatar_at`: I at Status, a chest's Store at storage, the Map's asteroid at mining, Get oriented at the quests), and where only one column fits, that column shows. Your home keeps its own page for what needs the whole width (docs/design/top-menu-and-game-pages.md section 9). The website's Play is `/avatar` (`web/pages/avatar.html`, `avatar-app.js`; `/inventory` until 2026-12-19), since 2026-12-19 a read-only example of this page (the operator: "We can do an example version on the web since people can't really play through the web."): the same columns and sections in the same tints, filled with what a new character of the default start sees (its needs, its kit weighed, its home's furniture and machines room by room, the home's storage, the garden, the asteroids, the Nova, the opening quest, the fleet's ledger) from `data/game_example.json`, which `scripts/gen-game-example.js` writes from the game's data (CI checks it is fresh), with Get the desktop app in the banner and the recipe book searchable. As many columns as fit, one at a time with a button each on a phone. The website's editable on-device items and equipment lists are gone: a person's real things are the Stuff page's. The home's storage was filled out the same day in the game's data, so every new character has it: dishes, cutlery, pots and pans, linens and a pantry in the kitchen, a Bedroom (the bed's linens, a wardrobe of spare clothes, the nightstand), the workshop's garden tools and cleaning cupboard, the bathroom's towels and toiletries (new items' masses: docs/reference/research/2026-12-19-home-items/README.md).
- Native: `src/gui/pages/avatar.rs` (`draw`, `title_row`, `banner`, `column`, `section`, `next_pairing`, `choose`, `enter_world`), `src/gui/pages/avatar/layout.rs`, the sections in `inventory.rs` (`section`, `before`, `after`), `quests.rs` (`section`), `crafting.rs` (`draw_column`), `src/gui/history.rs` (`go_avatar_at`)
- Data: `data/gui/avatar.ron`
- Tests: `avatar_tests.rs` (`the_banner_and_every_section_draw_at_his_tv`, `opening_play_at_a_section_shows_its_column_where_one_fits`, `a_character_chosen_in_the_banner_is_who_goes_in`, `the_homes_things_are_on_your_home_not_avatar`, `a_window_shows_as_many_columns_as_fit`), `escape_menu_tests.rs` `play_only_opens_its_hub_and_the_hubs_button_enters`; snapshots `avatar`, `avatar_page`, `phone_avatar`

### Skills on Avatar: the game's skill sheet and abilities leave Profile (2026-12-20)

The skill sheet (every skill by family, its stage in words, what it lets you do, the next stage and
the bar to it, why the last practice gave what it gave, the guide for the stage) and the abilities
under it (Cast, energy, recharge) moved from the Profile page's Skills part to a Skills section on the
Avatar page, under You (`src/gui/pages/avatar/skills.rs`, was `profile_skills.rs`; `data/gui/avatar.ron`
lists it). These are the game's skills, earned by playing, so they stand under Play
(docs/design/two-realities.md, top-menu-and-game-pages.md section 10); the abilities' words came out of
the code into `data/i18n/en.json` (`avatar.abilities`, `avatar.ability_*`). The skill rows and
practice quality's words are built on the frames that draw Avatar (`skills_mirror::read_this_frame`,
one rule for the sheet and the recipe book). The website's Avatar example draws the same section as a
new character's: every family with its skills, each Untrained (`data/game_example.json` `skills`,
from `data/skills/families.json` and `skills.csv`). The website's Profile Skills tab stays: it is the
real-life twin; the app's Profile has no Skills part now and no real-life twin yet. Tests:
`skills_mirror_tests::the_readers_are_on_the_avatar_page`, the wall-screen part test on Interests,
`scripts/tests/game-example.test.js`; snapshots `avatar_skills`, `avatar`, `avatar_page`.

### Colony: the place your home stands in (2026-12-20)

The third of Play's pages (docs/design/top-menu-and-game-pages.md section 10): the mothership today,
later an outpost, a station or a town on Earth, every word fitting any colony. `GuiPage::Colony`,
`src/gui/pages/colony.rs`, its widgets in `data/gui/colony.json` (Notepad; no Arrange yet). Where you
live (which colony and your home's address, `humanity_ship::finds::address`), the colony's power (its
plant from `data/ship_power.ron`, your home's tie, what it draws and gives back now, the meter's
totals: these rows left Your home's power widget), Find your way (opens the Map, its Find and
Directions), and spaces for the captain, the crew and the hangars. The website's `/colony`
(`colony.html`, `colony-app.js`) is a read-only example from `data/game_example.json`.

**The ship's air (2026-12-22, docs/design/ship-life-support.md section 12.7, rung d).** A card of the
mothership's, beside its power: the ring your home is on, one word and one sentence for how its air stands,
what comes next if something has failed, carbon dioxide now and over the last day, oxygen, humidity and
methane, and what takes carbon dioxide in and gives it back, each with its mass a day. It draws what
`ship_air::ShipAirStatus` publishes (copied by `engine/frame_cards.rs` while the page shows).

**The yard (2026-12-22, docs/design/ore-to-parts.md rung 7).** A card of the mothership's: the disc that builds the
ship's next ring out of whole asteroids. 348 million tonnes in 134 sectors, about 39,600 t an hour, a year's work, on
the game's own clock; the card says which sector it is on, how often a harvester's 100,000 t comes in, what sets the
pace (its power), and the days left. Your home can give it iron, steel or nickel from home storage, one tonne or ten at
a press, and the card counts what it gave as square metres of hull. The ring is counted, not drawn outside the ship yet.
- Native: `crates/humanity-systems/src/yard.rs`, `src/gui/pages/colony.rs`, `src/engine/stock_piles.rs` (`give_to_the_yard`); data: `data/ship/yard.ron`
- Tests: `yard_tests.rs`, `the_yard_card_says_how_far_the_ring_is_and_what_your_home_gave`

**Two colonies, as data (2026-12-21, docs/design/colonies.md rung 1).** The operator: "let's start
with 2 colonies. The first one is Earth and the other is the mothership." Each colony is a file in
`data/colonies/` (`mothership.json`, `earth.json`: name and line by key, kind `ship` or `planet`,
`first_home`, a planet's file); a switch at the top of Colony names them, yours first and marked "(your
home)", and the cards below are the chosen one's, those that fit its kind (`colony::fits`). Earth's
new planet card reads the in-game Earth's own file, `data/planets/earth.ron` (12,742 km across,
gravity 1.00 times Earth's, a 24-hour day). On a phone the page now shows what reads only data files
and names the lines that need the 3D world. The folder is read by `KeptJsonDir` and the planet by
`KeptRon` (`src/gui/kept_json.rs`), both kept by modified time under the reuse switch. The website's
`/colony` has the same switch (`colonies` in `data/game_example.json`).
- Tests: `colony.rs` `earth_and_the_mothership_ship_as_colonies_with_the_mothership_first`,
  `every_colony_has_its_words_and_its_planet_file_reads`, `earths_card_reads_the_games_earth`,
  `which_widgets_fit_each_kind`, `the_website_example_fits_as_the_desktop_does`,
  `with_no_first_home_none_is_yours`; `scripts/tests/game-example.test.js` (the colonies).

**What things really cost, the market card on Colony (2026-12-21, docs/design/colonies.md rung 3).** The
operator: "we want to present all of that info in a nice clean fashion." Choose Earth on Colony (under
Play): a table for each kind of good (building materials, energy, food, metals and ores, vehicles), A to
Z, side by side where they fit, each row a good, its real price in US dollars and what the world and the
United States produce in a year, in words a person reads ("$1.07 a liter", "686 million tonnes").
Pressing a row opens what each number counts, how its source prints it, the source, its table, the day
it was read and a button to open it. Any colony whose file names a `market` gets the card; the website's
/colony draws the same one from the same file (`web/pages/colony-market.js`). A table whose rows open is a
shared widget: `data_table::show_with_details`, and `.data-table tr.row-opens` on the website.
- Tests: `colony/market.rs` (`a_number_is_said_as_the_website_says_it`,
  `every_good_of_earths_market_reads_in_words`, `steel_milk_and_a_car_read_plainly`,
  `tables_go_under_the_shortest_column`), `data_table.rs`
  (`a_row_that_opens_is_pressed_anywhere_and_shows_its_details_under_it`), the phone check's
  `page_colony_earth`, and `scripts/tests/market-data.test.js` (the website's half).

**Earth's real market, the data (2026-12-21, docs/design/colonies.md section 3.2).** The operator: "how
to provide real market data on things like steel and milk and automobiles and everything ... filling
in data with whatever we can actually find." `data/market/earth.json`: 38 goods (food, metals and ores,
energy, building materials, vehicles), 101 numbers: a price in US dollars, and what the world and the
United States produce in a year, almost all for 2025. Each was read at its source and keeps the
address, the table, the figure as printed and the day. `node scripts/market-data.js` reads them again
(recipes: `scripts/market-recipes.json`; readers: `scripts/lib/market-read.js`), refusing a table that
changed rather than guessing. Where the numbers may come from:
docs/reference/findings/2026-12-21-real-market-data.md.
- Tests: `scripts/tests/market-data.test.js` (the readers on the sources' own text, the units, the
  refusals, and that every number has a registered source, an address, a day and its words).

### Your things: what your home keeps, on Your home (2026-12-20)
The brief of 2026-12-20, Play's second page: "Home is where you wake and keep your things." The home's storage (every room and container with what is in it, Stash to and Take to backpack), the garden (its grow areas and towers, with its sow, harvest and hoe buttons), the asteroids the mining drone can reach and the vehicles moved from the Avatar page's Your home column to a **Your things** widget on the Your home page, under its own heading, side by side as many as fit at the layout's card width (all four on his TV, two in a 1280 window). Which sections it holds, in what order, is `data/gui/your_home.ron`'s `things` (Notepad); the widget itself shows, hides and moves with the others in Arrange. It is drawn even before the home's view is built, since the places come from the save. What opened Avatar at one of these (a chest's Open storage, an asteroid on the Maps page) opens Your home there, scrolled to it and outlined (`GuiState::go_your_home_at`); the inventory wall screen (`wall_screen_1`) shows Your home, and the Garden data is built only while Your home is drawn. The website's `/your-home` (new) is a read-only example: the home as the default start gives it (who lives there, what stands in each room) and Your things, from `data/game_example.json`, drawn by `web/shared/game-example.js` and `.css`, which the website's Avatar now shares. Open for the operator: the garden's own hand-job buttons beside the dashboard's crops view, which only lists them (docs/design/top-menu-and-game-pages.md section 10).
- Native: `src/gui/pages/your_home.rs` (`draw`, `draw_page`, `dashboard`, `things`), `src/gui/pages/your_home/layout.rs` (`THINGS`, `Layout::things`), `src/gui/pages/inventory.rs` (`section`, `before`, `after`), `src/gui/history.rs` (`go_your_home_at`), `src/engine/built_uses.rs`, `src/gui/pages/maps/system_view.rs`, `src/engine/home_view.rs` (`read_this_frame`), `src/engine/frame_ui_run.rs` and `src/engine/screens.rs` (the Garden data)
- Web: `web/pages/your-home.html`, `your-home-app.js`, `web/shared/game-example.js`, `web/shared/game-example.css`; `scripts/gen-game-example.js` (`your_home_layout`)
- Data: `data/gui/your_home.ron` (`things`, the `things` widget), `data/gui/avatar.ron`, `data/machines/home.ron` and `home_solo.ron` (`wall_screen_1`), `data/i18n/en.json` (`your_home.things`, `your_home.things_hint`, `your_home.store_opened`, `game_example.*`)
- Tests: `avatar_tests.rs` `the_homes_things_are_on_your_home_not_avatar`, `your_home/layout.rs` (the refusals), `home_view_tests.rs`, `ui_snapshots.rs` `your_home_container_header_click_toggles_open`, `screen_surface.rs` (the wall's Home header: `screen_click_through_uv_toggles_your_homes_home_header`, `a_section_title_click_collapses_it_and_home_is_on_the_wall`, `a_scroll_answers_at_rest_so_the_rigs_click_lands_on_the_header_it_found`), `scripts/tests/game-example.test.js`; snapshots `your_home`, `your_home_garden`, `your_home_garden_card`, `inventory_transfer`

### Your home: the whole home on one page, read only (companion play rung 1, 2026-11-28)
The operator, 2026-11-24: "We also need to think of how players could do some gameplay stuff in a non-3D game wise. Like tending to crops, equipment, or something else." The plan (docs/design/companion-play.md) makes one host run each home, with the 3D game and a panel on the desktop or the phone as two windows onto it; this rung is the panel's read model and its page on the desktop, from the world on this computer. **The home's view** (`humanity_systems::home_view::HomeView`, built by `home_view::build(world, data, now)`, no feature gate so the relay builds it): each grow area (plants, how many ripe, when the next ripens as a game-time instant, health and water, irrigated or thirsty, the pests noticed), the herd (the Homes page's `HerdRow`s), water (the store; the tanks folded by type, with what flows into them from outside, a cistern's rain inlet; the machines that bring water in, a well pump; those that pass water through and make none, the water heater; and the air handlers' coils as water given back from the air, saying so when they condense none: since BUG-428, 2026-11-28, every producer the plumbing counts was a "maker", the coils at "0.0 L a minute" and the water heater among them), power (made, used, the batteries, generators folded by type with their fuel, the ship's feed), air (the home's own and each grow room's and tent's), home storage's totals and most-held items, every automated machine with what it is doing (folded when alike), the drone (where, when back, its battery and trips), and "Needs you in the world" (ripe crops, crops to water by hand, pests, animals to collect from or care for, a generator to refuel). It carries ids, numbers and states, no English of its own: what an automated machine is doing is now published by the crafting tick as facts per machine (`crafting::auto_lines`), and the old English factory lines are made from them. **The page** (under Play, first in its row, with a Play hub card): the top line (how the home is, from this computer, running or held), Needs you in the world, then a tint section per domain whose header is its state in words, opened for detail; one column under 600 points, two above; Animals and the loops drawn by the Homes page's own code; the Ship status page's words for power, water and air. Its controls came with rung 2 (the next entry). The view is built only on a frame that draws Your home or the Play hub, at most once a second, the farm brought to now first; its version moves only when what a person would see changed; with the reuse switch off it is built every such frame. On a phone the page says plainly that the 3D world it reads is not on phones yet, what works instead and what is coming. The family homestead's view measured 5,464 bytes of JSON as it starts and 14,471 with all 91 of its grow machines planted (cap 16 KB; re-measured after BUG-428).
- Systems: `crates/humanity-systems/src/home_view/` (`HomeView`, `build`, `same_as`, `next_version`), `crates/humanity-systems/src/crafting/auto_lines.rs` (`AutoLine`, `AutoState`, `LINES_KEY`), `animal_care::HerdRow` (serde)
- Native: `src/engine/home_view.rs` (`read_this_frame`, `due`, `rebuild`, `build_for_this_frame`, called from `frame_ui_run.rs`), `src/gui/pages/your_home.rs` (`draw`, `section`, `standing`, `need_words`, `area_titles`), `herd::draw_rows`, `homes::loop_figures`
- Data: `data/gui/navigation.json` (the Play row's `your_home`), `data/i18n/en.json` (`your_home.*`, `nav.your_home`)
- Tests: `the_views_numbers_are_each_systems_own`, `the_family_homesteads_view_is_at_most_16_kb`, `the_view_is_built_while_a_reader_shows_and_every_frame_with_reuse_off`, `the_version_holds_while_nothing_changed`, `the_page_fits_a_phone` (engine/home_view_tests.rs); `on_a_phone_the_page_says_why_it_has_no_home`, `the_hub_card_says_how_the_home_is` (your_home_tests.rs); `like_machines_fold_into_one_row_with_a_count`, `the_version_moves_only_when_something_a_person_sees_changed`, `a_dry_generator_needs_a_hand_and_the_view_reads_back_from_json` (home_view/tests.rs); `each_state_says_the_words_the_channel_always_carried` (auto_lines); snapshots `your_home`, `your_home_phone`, `your_home_on_a_phone`

### Setting your home's machines through one judge: the walk-up card and Your home (companion play rung 2, 2026-11-29)
The plan's rule (docs/design/companion-play.md section 3): without the 3D world you do what your home's machines can do, and nothing a page does skips what the world makes you pay. **The actions** (`humanity_systems::home_actions`, no feature gate so the relay builds it) are target states, never toggles: what an automated machine makes and the number it keeps on hand (a recipe of its own station only), a machine on or off (any placed machine with a power draw, and a generator that burns fuel), a heater's thermostat within its data's range, the drone's trip to a known asteroid and its Keep mining order. **The one judge** (`home_actions::act`) asks every sender the same questions in order: is the press well formed (refused before anything is counted or kept), is the sender within its bucket (every press metered, refused or not), is it the home's owner (a server's admin is refused in words that say admins do not act on homes), is every machine named this home's and does it take the control, and does the target make sense, is the target already true (done, nothing changed, never a refusal), and did another device change the same target since the view the press was made on (refused once, saying what it is now and when; pressing again applies it). The bucket is ten at once, then one a second. A resend of the owner's press gets its first answer for ten minutes (only the owner's answers are kept, by id, at most 1,024). Refusals are words by key (`home_actions.*`), the same on every surface. **Where it is used**: the walk-up card's Auto-build dropdown, with a keep target, a switch and a thermostat beside it; the Mining panel's Launch and its Keep mining box and Stop; Your home's Machines section (each automated machine's recipe and keep target, a row of switches and thermostats per machine type, Keep mining off). The card and the page draw the same control functions and send the same action; each shows its last refusal. Your home says, where a person would look for a hand job (harvesting, collecting, moving goods, refuelling), that it needs their character in the world. **Switched off** is its own marker (`SwitchedOff`), obeyed by the electrical system (kept unpowered, no demand; a genset never starts), the crafting tick ("switched off", no batch), the time away and the day record. **The person's settings are saved** (`WorldSave::machine_settings`) and put back on the machines every step, so a machine respawned from its layout keeps them, through the judge's own checks; they are the only record of a machine's recipe (BUG-433: `machine_levels` also wrote it back, unchecked, until the review of 2026-11-29), a machine's own station comes from its type's data (`AutoDefault`), and a removed machine's settings go with it. The ship's machines merged into every household are not the home's: the judge refuses them and no row or card offers them. Thermostat ranges are data (`heat_setpoint_range_c` in data/machines: the heater 10 to 30 C and the heat pump 16 to 31 C, both marked as game choices; the wood stove has none). The view's switch folds brought the family homestead's view to 6,403 bytes of JSON as it starts and 15,410 fully planted (cap 16 KB).
- Systems: `crates/humanity-systems/src/home_actions/` (`Act`, `Action`, `Machines`, `Sender`, `Reason`, `Answer`, `Host`, `MachineSetting`, `Controls`, `SwitchFold`, `act`, `act_here`, `controls_of`, `switch_folds`, `enforce`, `register`, `settings_for_save`, `restore_settings`); `home_view::HomeView::switches`; `electrical.rs`, `crafting/mod.rs` (`AutoState::SwitchedOff`), `crafting/away.rs` and `humanity-ship` `machines/day_energy.rs` obey `SwitchedOff`; `humanity-core` `SwitchedOff` and `Thermostat`; `persistence::WorldSave::machine_settings`
- Native: `src/gui/home_acts.rs` (`HomeActs`, `Surface`, `Pending`, `CardControls`, `recipe_control`, `keep_control`, `power_control`, `setpoint_control`, `draw_card_controls`, `refusal_words`, `act_words`), `src/engine/home_acts.rs` (`carry`: the Keep mining box's edges, `enforce`, every queued press judged), `src/engine/frame_cards.rs` (the card's controls published), `src/gui/pages/hud.rs` (the card), `src/gui/pages/inventory.rs` (Launch), `src/gui/pages/your_home.rs` (the Machines section's controls, the hand-job lines), `src/engine/home_spawn.rs` (`Thermostat`), `src/save_load.rs`
- Data: `data/machines/home.ron` and `home_solo.ron` (`heat_setpoint_range_c`), `data/i18n/en.json` (`home_actions.*`, `home_acts.*`, `your_home.hands_*`, `your_home.switches`)
- Tests: `home_actions::tests::*` (the same action from the card and the page, a stale press refused once, a target already true a no-op, owner and admins, what a machine does not take, the drone, resends and the bucket, settings back on a respawned home, the switch folds), `engine::home_acts::tests::*`, `electrical::tests::a_switched_off_load_stays_off_and_asks_for_nothing`, `hud::counter_card_tests::the_cards_controls_send_through_the_one_judge`, `your_home::tests::the_pages_controls_send_through_the_one_judge_with_the_views_version`, `gui::home_acts::tests::the_keep_steps_are_the_judges_range`

### Your home as a dashboard: tiles per place, the status band, Needs you grouped (2026-12-18)
The operator, 2026-12-18: "This your home page is just a long list. We have so much empty space on the screen. ... Like each tower could be a widget with tower specs and 10 tiles representing the 10 slots on that line." (docs/design/companion-play.md, "The dashboard", rungs D1 to D12.) **The view, honest** (D1): a crop in one of the ship's machines (the Commons garden merged into every household) is the ship's and no longer counted as the home's; every grow machine of the home is an area, planted or not, with its machine type, its number of places and what a place is called (cup, plot, shelf); grow areas come in the order a person counts them (`home_view::natural_order`: `ntower_2` before `ntower_10`). **The tiles** (`home_view::tiles`, built beside the view and kept out of it so the 16 KB summary stays a summary): each planted place's plant, growth, health, water, state and when it ripens. **The page**: widgets across the whole width in the order of `data/gui/your_home.ron`, re-read on the next frame after a save (its modified time, under the reuse switch), a broken copy refused with the last good kept, and an **Arrange** panel that shows, hides and moves widgets and writes the file with its notes kept. A **status band** of tiles (`widgets::stat_tile`), one per part of the home, a click scrolling to and outlining its widget; **Needs you** as a line per job on one kind of machine ("Aeroponic tower (16): 160 crops ripe to harvest"), a click going to its group, jobs on machines the home no longer has left out; **the crops** as a group per kind of grow machine with its places as a stacked bar (`widgets::stacked_bar`) and a card per machine with a tile per place (`widgets::tile_grid`: the plant's picture from `data/garden/plant_icons.json`, growth as a fill, ripe, dead or short of water as its colour and edge, its data on hover, pinned by a click; laid out as many across as the medium's `place_columns` says when they fit), crops from an older home as one line; **water** with a tank (`widgets::level`), **power** with a battery and a pie of where it comes from, **air** with each reading on its scale and good band (`widgets::band_bar`; the bands' sources in the layout file) and the rooms as a table, then animals, storage, machines (their rung 2 controls), the drone's trip as its four steps and the loops in columns of cards, each card under the one above it and in its part's tint. On a phone the widgets are one column, every tile a finger's size. Levels over time (D12) are planned: the home keeps no history yet.
- Systems: `crates/humanity-systems/src/home_view/mod.rs` (`GrowArea::machine`, `places`, `unit`, `ship_machine_ids`, `natural_order`, `HomeGrow`), `crates/humanity-systems/src/home_view/tiles.rs` (`AreaTiles`, `Cell`, `build`), `crates/humanity-systems/src/grow_machines.rs` (`GrowMedium::place_columns`)
- Native: `src/gui/pages/your_home.rs` (`draw_page`, `status_band`, `need_lines`, `jump_to`, `mark_target`, `tile_words`), `src/gui/pages/your_home/garden.rs` (`groups`, `titles`, `Kind`, `area_card`, `place_words`), `systems.rs` (`water`, `power`, `air`, `storage`), `machines.rs` (`machines`, `drone`), `layout.rs` (`Layout`, `layout`, `save`, `arrange`), `src/gui/widgets/{stat_tile,tile_grid,stacked_bar,level,band_bar}.rs`, `src/engine/home_view.rs` (the tiles built with the view)
- Data: `data/gui/your_home.ron` (built in: `embedded_data::YOUR_HOME_RON`), `data/garden/plant_icons.json`, `data/garden/grow_media.ron` (`place_columns`), `data/i18n/en.json` (`your_home.*`)
- Tests: `a_ship_machines_crops_are_not_the_homes`, `grow_areas_come_in_the_order_a_person_counts_them`, `every_grow_machine_of_the_home_is_an_area_planted_or_not`, `the_operators_page_names_every_machine_and_shows_no_id`, `like_jobs_on_like_machines_are_one_line`, `a_needs_line_goes_to_its_group`, the layout's own (`layout::tests`), the widgets' own, `the_page_fits_a_phone`; snapshots `your_home_operator`, `your_home_planted`, `your_home_planted_whole` (2560 wide)

### The ship's status in Your home: one flow chart for the ship's power and the home's, graphs over time (2026-12-18)
The operator, 2026-12-18, of the Ship status page: "This ship status page is okay but, could we make it more visually interesting widget wise?", then: "What if we combine them into one chart? Like ship power and home power? How could we condense their information without losing the legibility?" The Ship status page folded into Your home (as companion-play.md section 12 planned, "Sure."; docs/design/companion-play.md, "The dashboard", rungs D7, D8 and D12). **Power**: made, used and the balance as large figures; one flow chart (`widgets::flow`, a Sankey diagram) from each kind of generator, the ship's feed and the battery while it gives, into the home, out to its loads, the battery while it takes and back to the ship, each band as wide as its watts and named with them (a flow far smaller than the rest still two points wide); the battery beside its charge, hours left and the ship's meter (connected, drawn and given back in all); then made, used, drawn and given back as lines over time. **Water**: made, used and how long the store lasts; the flow from each maker, each tank's inlet and each air handler's coils to the home's use and the tanks (or from the tanks, when the home uses more than comes in); the tank; the store over time. **Air**: each reading on its scale, then the oxygen and the carbon dioxide over time. **The record** (`home_view::history`): a sample every ten game seconds while the world runs, a game day kept, in memory for the run, empty at start, started again when the clock goes back or another home loads. **The span**: one toggle for every graph (10 minutes, an hour, 6 hours, a day: the layout file's `graph_minutes` and `graph_start`), kept for the page while the app runs. The wall screens that showed Ship status show Your home.
- Systems: `crates/humanity-systems/src/home_view/history.rs` (`History`, `Sample`, `STEP_S`, `KEEP_S`); `crates/humanity-systems/src/atmosphere.rs` (a held world publishes the home's air, BUG-551)
- Native: `src/gui/pages/your_home/systems.rs` (`figures`, `power_flow` drawing `power_ends`, `balance_ink`, `water_flow`, `graph_heading`, `graph`, `span_words`), `src/gui/widgets/flow.rs` (`End`, `show`, `thicknesses`), `src/gui/widgets/line_graph.rs` (`Graph`, `Line`, `show`, `legend`, `value_range`, `thinned`), `src/gui/widgets/view_toggle.rs` (`Picture::None`, a finger's size on a phone), `src/engine/frame_cards.rs` (`record_history`), `src/engine/save_slot.rs` (the record cleared with another home)
- Data: `data/gui/your_home.ron` (`graph_minutes`, `graph_start`), `data/i18n/en.json` (`home_systems.*`, the Ship status page's words, and the new `your_home.*`)
- Tests: `your_home_and_colony_show_the_numbers_game_home_state_reports` (engine/home_probe_page_tests.rs; the colony's meter is checked on Colony since 2026-12-20), `the_power_chart_counts_the_ships_power_once` (the bands add up with the ship's feed as the one supply, 2026-12-19), `a_held_world_still_shows_the_home_air`, the record's (`a_sample_is_taken_once_a_step`, `the_record_keeps_a_game_day`, `a_clock_that_goes_back_starts_again`, `last_gives_a_span_oldest_first`), the widgets' (`the_larger_side_fills_the_height`, `a_small_flow_still_shows`, `thinning_keeps_a_spike`), `the_page_fits_a_phone`; snapshots `your_home_operator`, `your_home_planted`, `your_home_planted_whole`, `your_home_phone`
- Web: none yet (Your home is game state; its web twin comes with companion play rung 12)

### Gameplay settings' levels, Off included (2026-11-11)
The operator: "I feel like we need to provide more than two options for our gameplay settings. Including just turning settings off completely." Settings > Gameplay draws each setting from data/gameplay/levels.json, its levels gentlest first, each with its name and a sentence saying what it changes (shown under the row and as each radio's hint). Hostile wildlife: Off (default) / Few (a third of each pack, at least one) / Normal. Vitals drain: Off / Slow / Real time (default) / Fast, plus its slider. Body heat: Off (the body at its neutral 36.8 C always, no shivering, sweat, condition or harm) / Forgiving (default) / Realistic. Illness and injury: Off (no food poisoning, no wound from a bite, burn or fall, no harm from burns or falls, any illness or wound heals at once) / Forgiving (default) / Realistic. Farm animals: Off (they take nothing and always make their full yield) / Forgiving (default) / Realistic. Walking pace: Realistic / Brisk / Simplified (default). Animation: Simplified / Realistic (default). Carrying weight: Off (no limit) / Forgiving (default) / Realistic. Death: Off (the player cannot die, health stops at 1) / Simplified (default) / Realistic. Mining drone: Off (always charged, never wears) / Simplified (default) / Realistic. Saved as `AppConfig::gameplay` (setting id to level id); an old config's true/false switches read as the defaults. The dev IPC's `gameplay` verb sets any level (`body_heat=off`).
- Native: `src/gui/gameplay_levels.rs` (the file, `level_of`, `understood`), `src/gui/pages/settings_gameplay.rs`, each system's `Mode::from_level` (`body_heat`, `illness` with `wounds` and `falls`, `animal_care`, `encumbrance`, `death_pack` with `combat` and `food`, `mining`), `src/engine/survival_env.rs`, `walk_pace.rs`, `world_load.rs` `spawn_wilds`
- Data: `data/gameplay/levels.json`, `data/game.csv` (`*_speed_brisk_mps`)
- Tests: one per system that Off means off (`body_heat_off_never_harms_or_chills`, `illness_and_injury_off_means_no_wound_no_illness_and_no_harm`, `farm_animals_off_need_nothing_and_always_lay`, `carrying_weight_off_has_no_limit`, `death_off_means_the_player_cannot_die`, `the_drone_off_flies_free`, `hostile_wildlife_off_few_and_normal`), the file's (`gameplay_levels::tests`), the page's and the save's

### The garden's and the ship's gameplay levels (2026-11-12)
The second pass of the levels: the five settings left as hand-drawn switches became rows of data/gameplay/levels.json's "garden" group, drawn under "Garden and ship" on Settings > Gameplay, each level saying what it changes. Garden pests, diseases and weeds: Off / Gentle (default, half the damage) / Realistic. Pollination: Off (every crop sets fully) / Gentle (new, default: the whole loop, but an unpollinated crop loses half of what it would, in its harvest, card and notice alike) / Realistic. Soil pH: Off (not modelled) / Gentle (new, default: the drift and the amendments, half the harvest lost outside the window) / Realistic. Picking: Off (new: every crop harvested once when ripe, its whole season at once; a part-picked plant gives only what it had left) / Forgiving (default) / Realistic. Ship life support: Station-supplied (default) / Realistic, with no Off because the air is the garden's physics at every level. Pipe markings and the HUD's survival bars stay switches: cosmetic. An old config's `pest_severity`, `soil_ph`, `pollination`, `picking_realistic` and `life_support_realistic` read as the defaults. Why each set of levels: docs/design/graphics-settings.md, "The garden's and the ship's levels".
- Native: `src/engine/garden_levels.rs` (`GardenLevels::of`, `publish`), `src/gui/gameplay_levels.rs` (`Setting::group`, `understood`), `src/gui/pages/settings_gameplay.rs` (`draw_group`); systems: `farming::pollination` (`severity`, `kept`, `CropPollinationDef::at`), `farming::soil_ph` (`severity`, `crop_ceiling`), `farming::picking` (`Mode`, `HarvestWindows::plan_at`), `life_support::Mode`
- Tests: `gentle_keeps_half_of_what_an_unpollinated_crop_loses`, `off_mode_sets_fully` (pollination), `every_soil_ph_level_takes_what_its_words_say`, `picking_off_harvests_every_crop_once`, `realistic_picking_loses_what_is_not_picked_in_time`, `every_garden_level_reaches_its_system`, `the_panels_requests_reach_their_systems`, the save's and the Garden page's key (`garden_mirror_tests`)

### A server's gameplay rules: Forgiving on united-humanity.us (2026-11-21)
The operator: "Let's make sure the first server we have setup, via united-humanity is the forgiving game mode. I think realistic will be too much for most people." In a server's shared world the realism levels of Settings > Gameplay are the SERVER'S, the same for everyone there; solo play keeps each person's own, and leaving the world gives them back untouched. A ruleset is a preset (data/gameplay/presets.json: Forgiving, a new server's, every setting at the level a new player gets; Realistic, every setting at its full level) or Custom (a level per setting). An admin picks it in Server Settings > ADMIN > Gameplay rules (mirrored in the web chat's Game Admin window); the relay saves it (`server_settings.gameplay_preset`, `gameplay_levels`), sends it in each `game_welcome` and, on a change, as a `game_rules` to every game in the world at once. Every system reads the effective level (`SettingsState::level`, `level_value`, `rules_map`, `vitals_drain_rate`), and Settings > Gameplay shows the server's rules greyed, tagged "this server's rules", while joined. The bodies' Animation is `personal`: always the person's own. Design and rungs: docs/design/server-rules.md.
- Relay: `src/relay/storage/gameplay_rules.rs` (`GameplayRules`, the presets file, `checked`, `wire`), `src/relay/storage/server_settings.rs` (`gameplay_rules`), `src/relay/handlers/gameplay_rules.rs` (`welcome_field`, `announce`), `src/relay/handlers/server_settings_update.rs`, the welcome in `src/relay/handlers/msg_handlers.rs`
- Native: `src/gui/server_rules.rs` (the effective level), `src/engine/server_rules.rs` (welcome, `game_rules`, forgotten on leaving), `src/gui/pages/gameplay_rules_admin.rs` (the admin panel), `src/gui/pages/settings_gameplay.rs` (greyed while joined)
- Web: `web/chat/chat-game-admin.js` (Gameplay rules), `web/chat/app.js` (`window.gameplayRules`)
- Data: `data/gameplay/presets.json`, `data/gameplay/levels.json` (`personal`), `data/admin/ops_registry.json`
- Tests: `a_joined_game_reads_the_servers_levels_and_leaving_gives_the_persons_back`, `a_joined_games_systems_play_the_servers_levels_and_leaving_gives_the_persons_back`, `a_new_server_plays_forgiving_and_an_admins_rules_persist`, `an_admins_change_reaches_the_games_and_a_member_changes_nothing`, `in_a_servers_world_the_page_shows_its_rules_greyed`, `the_panel_shows_the_servers_rules_and_a_pick_becomes_the_update`, `every_ruled_setting_has_a_realistic_level`

### The inventory's sections (Play's columns since 2026-12-19; the Inventory page until then)
**In columns** (2026-12-19, docs/design/top-menu-and-game-pages.md section 8, the operator: "I was
thinking the inventory page could be three or four columns. Like one column for the player gear and
home inventory. Another for fleet inventory? Another for crafting?"): You (status, what you wear,
your pack), Your home (Home storage, the garden, mining, vehicles), The fleet and Crafting, each
column scrolling on its own. Which section stands in which column is `data/gui/avatar.ron`
(Notepad, read again on save) or the page's Arrange panel, which writes the same file; as many
columns stand side by side as fit at the file's least width (420 points), the rest under the first
ones in order (`play::across`: three on a 1280 wall, Crafting under You), and only where not even
two fit does the page show one at a time with a button per column (`widgets::one_pane::chosen_keys`).
The fleet column opens on a stock table: each kind the fleet's ledger counts
(`data/ship/fleet_ledger.ron`), what the fleet has of it (∞ while the server's supply is unlimited)
and what you used of it or gave, with its worth. The Crafting column is the recipe book, the Crafting
page folded in (its kind picker, the recipe list in two lines when narrow, the chosen recipe's card,
the queue). The same day these columns became the Play page's, with Your home's and the quests'
sections (the Play entry above).
- Native: `src/gui/pages/inventory.rs` (`section`), `src/gui/pages/avatar/layout.rs`,
  `src/gui/pages/crafting.rs` (`draw_column`), `src/gui/pages/fleet_ledger.rs` (`draw_stock`);
  data `data/gui/avatar.ron`
- Website: the recipe book is the Avatar page's Crafting tab (`/crafting` until 2026-12-19, then a
  tab of `/inventory`, which became `/play` the same day and `/avatar` on 2026-12-20), `web/pages/avatar.html`, `web/pages/crafting-app.js`

Every part in a tint section (2026-11-11, the operator: "Tighten it up. Bring in the RGB sections like we have elsewhere"): Status red, The fleet blue, Equipment yellow, You and your places green, Garden cyan, Mining magenta, Vehicles red, each still a fold. The status cards are compact (name and number on one line over a thin bar, up to four across: two short rows for eight vitals), the equipment slots are labelled cards with the worn thing's name or Empty (a click takes it off), and the item tiles are tighter (80 points, a 40-point picture). Words by key.
- Native: `src/gui/pages/inventory.rs`, `src/gui/widgets/tint_section.rs` (`frame`, the section without a title of its own)

### Chat Page (3-Panel, v0.89.0)
DMs (red), Groups (green cards), Servers (blue), message feed, input bar. DMs/Groups headers have settings cog menus (v0.90.0). Server header cog replaces X disconnect (v0.90.0).
- Native: `src/gui/pages/chat.rs`
- An organisation's chat (2026-12-14, organisations rung 3g): its Groups row, conversation, announcement tick
  and strip, and menu in `src/gui/pages/chat/org_chat.rs`; see Organisations.

### Compact Theme (v0.90.3)
All spacing/sizes halved for actual visual density. 35+ theme variables editable in Settings > Widgets.
- Native: `src/gui/theme.rs`
- Data: `data/gui/theme.ron`

### All Pages Refactored (v0.90.1)
All 27 pages refactored to use theme system and universal widgets consistently.
- Native: `src/gui/pages/*.rs`

### Post-Quantum Sealed-Sender DMs (both clients, 2026-08-23)
DMs use Kyber768 / ML-KEM-768 (FIPS 203) -> BLAKE3-KDF -> AES-256-GCM with the
SENDER SEALED INSIDE the ciphertext: the inner payload `{v:2,from,to,ts,text,sig}`
is Dilithium3-signed (preimage `hum/dm/v2\n...`) and clients verify authorship
end-to-end. The relay stores only `(to_key, envelope, arrival_day)` in `dm_mailbox`;
it never learns who a message is from, mail expires after `dm_mailbox_ttl_days`
(Server Settings, default 30), and `dm_purge` scrubs a user's own queue on demand.
Long-term history lives client-side under seed-derived encryption: native
`src/net/dm_store.rs`, web `web/chat/chat-dm-store.js`. Byte-shape identical
web<->native (`src/net/dm_pq.rs` <-> `web/chat/crypto.js`). The v1 dual-seal
`{v:1,r,s}` envelope, the plaintext-capable `dm` message, and the legacy
`direct_messages` graph table are all deleted. Canonical detail: the crypto
table in `CLAUDE.md` + `docs/reference/retention_and_deletion_semantics.md`.
- Native: `src/net/dm_pq.rs` (seal/open), `src/gui/pages/chat.rs` (send/receive UI)
- **Kept by mailbox, not by arrival (2026-11-06, BUG-259)**, and the rows numbered in arrival
  order dropped by the upgrade (2026-11-07, BUG-262: `dms::OLD_NUMBER_CEILING`, the migration in
  `src/relay/storage/mod.rs`). Ending the pairing for good (your own copies off the mailbox, cover
  traffic) is planned, not built: `docs/design/unpairable-dms.md`.

### HUD
Health bar, hotbar, crosshair, compass, day/night indicator, FPS counter. **Survival rows and the active quest
(2026-09-25):** food, water, energy, air, body temperature and waste under the health bar, then the first
active quest and its step. Settings > Gameplay > "Survival bars on the HUD": Always / When low (the default:
a need shows once below half; air and body temperature whenever out of range) / Off (health only).
`hud::vital_rows` decides, tested; snapshot `hud_vitals`.
- Native: `src/gui/pages/hud.rs`

### Maps Page
Multi-scale map with celestial navigation (nav label "Maps", `GuiPage::Maps`; the
duplicate `GuiPage::Cosmos` variant merged into it in v0.1145). Real Kepler orbital mechanics (`crates/humanity-core/src/cosmos.rs`,
one `SolBody` set + one propagator shared by the Maps page, FPS world spawn,
and the ECS position resolver -- see `crates/humanity-core/src/ecs/cosmos.rs`), a "Focus" button
(since Maps increment 1 a flight to the body that then stays with it; it was a
one-shot snap-to) and a "Track" button (continuous camera follow as the body
orbits, v0.647.0).
- Native: `src/gui/pages/maps/` (Maps increment 0, 2026-10-20: it was
  the old `src/gui/pages/cosmos.rs`, 3,880 lines, carved by view): `mod.rs` (the page,
  the view tabs, the shared pan and zoom canvas and footer), `system_view.rs`
  (the 3D Solar System view, its camera `MapCamera`, the reference-orbit and
  Lagrange overlays, a body's card with Focus and Track), `body_list.rs` (its two
  side panels), `planet_view.rs`, `galaxy_view.rs`, `night_sky.rs`,
  `sky_events.rs` (conjunctions, eclipses, the forward scan), `time_bar.rs` (the
  page's clock), `tests.rs`; state `GuiState.tools.maps` (`src/gui/state_types/maps.rs`).
  The build order from here: `docs/design/maps-zoom-to-anything.md` section 6.
- **Opens on you, follows you, draws your ship (Maps increment 1, 2026-10-21).**
  Opening the page from the game frames your ship (about 1.5 ship lengths, Earth
  behind it) and follows it as it moves; "Stop following" leaves the camera where
  it is, a pan or a Focus on a body ends following too, and "Back to me" (or the
  Home key) flies back and follows again; Settings-style toggle "Open where I left
  it" on the page (`settings.maps_open_where_left`, persisted). The camera is an
  anchor plus an f64 offset, 10 m to 1e14 m, the ship's own up at ship scale and
  the fixed stars beyond Earth orbit, with an interruptible zoom-out, travel,
  zoom-in flight (`maps/camera.rs`, `maps/controls.rs`). At ship scale and aboard,
  the backdrop is the real world rendered from the map's camera (the ship from its
  own meshes, lit by the real Sun, the real Earth behind; half resolution while
  the camera moves), `src/engine/map_view.rs`; the page says why when it cannot
  draw it (not aboard, world not loaded, clock off Live). The ship's name and real
  height, its orbit line (from its own state vector), "You" aboard, and the mining
  asteroids at their data positions relative to the ship: `maps/you_layer.rs`. The
  Stations rows come from every `data/stations/*.ron` with a computed altitude
  (`maps/stations.rs`; the home is 35,870 km up, synchronous with the 24-hour
  solar day). Everything about the ship comes from the engine, never recomputed:
  `src/engine/map_feed.rs` (`MapSelf`). The clock opens on Live (the game's own);
  scrubbing detaches it and hides the world layer. Rig verbs `map`,
  `map_distance`, `map_ship`, `map_turn`, `map_report` (`debug/map_done.json`);
  vantages `maps-follow-home*` with the pixel-judged "ship centred" check
  (`scripts/lib/map-centre-check.js`) and its control; snapshot `maps_follow_home`.
- **A solar system that looks real (Maps increment 2, 2026-10-21).** Every body is
  a disc of its REAL colour (`map_color` in `data/star_systems/sol.json`, the mean
  of its albedo map where it has one, `scripts/build-body-colors.js`) lit on the
  side facing the Sun, so the phase shows (`maps/bodies.rs`), at true size with an
  icon floor, giving way to the real globe where the world layer draws one. The
  Sun is limb-darkened with an eye's point-spread glare round it. Orbit lines fade
  behind their bodies, the body is an exact vertex, sampling adapts to the view,
  and an orbit too small or far too big on screen fades out; asteroids' and
  comets' orbits show only near or selected (`maps/orbits.rs`). The belts are
  20,000 REAL minor planets from the Minor Planet Center's MPCORB
  (`data/maps/belts.json` + `data/maps/MPCORB-header.txt`, `scripts/build-belts.js`,
  terms in `docs/reference/findings/2026-10-21-mpc-orbit-data.md`): the main belt,
  the Hildas, Jupiter's two trojan swarms, the Kuiper belt (`maps/belts.rs`).
  Names go through the label placer, none overlapping (`maps/labels.rs`). The
  overlays are data: `data/maps/layers.ron` (the switches), `reference_orbits.ron`,
  `lagrange_pairs.ron` (`maps/overlays.rs`). The world layer draws the real star
  sky behind the solar system (`ViewPasses::SkyOnly`, `engine/map_view.rs`) and
  the whole world out to the edge of near space. A Diagram switch (log-spaced
  orbits, enlarged bodies, labelled not to scale, `maps/diagram.rs`). Theme tokens
  `map_*` (Settings > Appearance "Maps colors", Widgets "Maps: ..."). Cost stage
  `cpu.maps_symbology`. Rig verbs `map: overview`, `map_layer`, `map_diagram`
  (`engine/map_rig.rs`); vantages `maps-system-overview` and its control with the
  `map_overview` check (`scripts/lib/map-overview-check.js`); snapshots
  `maps_system_overview`, `maps_earth_moon`. Web: `web/pages/maps.html` places the
  planets at their real positions from the same sol.json, in their map colours,
  lit toward the Sun, with fading orbit trails, the real belts from the same
  belts.json and the names through `web/shared/label-placer.js`
  (`web/shared/sol-orbits.js`, the web twin of the orbit model).
- **Into the ship, deck by deck (Maps increment 3, 2026-10-22).** Close to your ship the
  LEVEL PICKER (`src/gui/widgets/level_picker.rs`) lists its levels top to bottom with yours
  marked; the levels come from the data (`crates/humanity-ship/src/levels.rs`: every distinct storey floor of
  every body aboard, neighbours' homes included; ordinals as IMDF's, named as the editor names
  storeys). Picking one shows it CUT OPEN: the home is drawn cut at that level by the build
  editor's own rule (`HomeStructure::cut_away`, which moved there from the editor;
  `src/engine/map_cut.rs`, `editor::wanted_cuts`, `HomeDraw::cut` now `Cuts`), roof and hull
  left out; its rooms are filled in their room types' colours (`default_color` in
  `data/rooms.ron`, `RoomBounds::fill`) and named as the HUD names them, with your dot and the
  way you face (the feed's `level` and `you_room`, by the game's own rules)
  (`src/gui/pages/maps/ship_view.rs`). "Plan" turns it straight down and draws it from baked
  PLAN TILES (`src/engine/map_tiles.rs`, their grid `src/gui/pages/maps/tile_grid.rs`: 512 px tiles keyed by level, zoom, x, y, one baked a
  frame through `ViewPasses::Plan`, 64 MB least recently used, and only the tiles an edit
  touched dropped, from a hash of every wall, slab, piece, light, room volume, corridor,
  neighbour and machine). Theme tokens `map_room_fill`, `map_room_edge`,
  `map_room_fill_alpha`. Cost stages `gpu.map_tile_*`, `cpu.map_tiles` (rows "Maps: plan
  tiles"). Rig verbs `map_level`, `map_plan` (`src/engine/map_rig_ship.rs`), the report's
  `ship` block; vantages `maps-ship-upstairs`, its control `maps-ship-upstairs-ground` and
  `maps-ship-plan` (with an edit through the `console` verb) judged by
  `scripts/lib/map-ship-check.js`; snapshots `maps_ship_upstairs`, `maps_ship_plan`. Web: a
  "Ship" button on `web/pages/maps.html` opens the ship's plan level by level
  (`web/shared/level-picker.js`, `web/shared/ship-plan.js`) from `data/maps/ship_plan.json`,
  which the app writes (`the_web_ship_plan_is_current`).
- **Find and Directions aboard (Maps increment 4, rungs 1 and 2, 2026-12-20 and 22).** The operator's "GPS"
  for the mothership. A Find box at the Map page's top left while you are aboard lists what
  matches aboard, the nearest first: the shared places, the streets and Main Street, every home by
  its address ("Home 3, Street 16", yours "Your home"), the parks and commons across Main Street by
  their kind ("Park 1, Main Street", walked into), the named rooms of the shared places and
  your home, the lifts at each of their landings, your home pod, every hangar (numbered like the
  street above it), and the machines and stores, the ship's and your own at home and in your pod. A name standing many times in one place is one find with its count
  ("Chair (16)" in the Commons, "Hydroponics Bay (4)" in your home), and each result says what it
  is and where ("Machine, The Commons"). All of it is made from the ship's own data
  (`crates/humanity-ship/src/finds.rs`). Choosing one flies the map to it
  (`MapAnchor::Aboard`) and shows its level. Directions are drawn on the decks from where you
  stand, with the distance, the minutes and each leg in words: a place walked through at 1.4 m/s, a
  ride in a lift with its seconds ("Lift down to Your home pod, 18 s"), a flight of stairs or a
  ladder. The part on the level shown is drawn full, the rest faint. A hangar has no way down from
  the street yet, and the card says so. No route enters a neighbour's home or pod. The way is the
  quickest over the ship's doors (`door_points`), lifts, stairs and ladders: straight across open places like the
  streets, round the walls and furniture of walled ones over the crowd's navigation mesh
  (`crates/humanity-ship/src/route.rs`). Page code: `src/gui/pages/maps/search.rs`, `directions.rs`; words
  `maps.find.*`; snapshots `maps_find`, `maps_find_lift`. Web: the ship plan's dialog on `web/pages/maps.html` has
  the same Find and Directions, with a "From" choice since the web cannot know where you stand
  (`web/shared/ship-find.js`, from `data/maps/ship_find.json`, which the app writes:
  `the_web_ship_plan_finds_are_current`; `scripts/tests/ship-find-web.test.js` holds it to the
  app's answers). Next rungs (people, the rest of the ship, rail):
  `docs/design/maps-zoom-to-anything.md`, increment 4.
- **Guide me (Maps increment 4, rung 3, 2026-12-22).** A button on the Directions card that takes you
  into the world and leads you there. A ring on the HUD stands on the way's next turn, with the
  place's name, the metres left and what comes next ("Next: Lift down to Your home pod, 18 s"), and
  the way lies on the floor as a strip as wide as a hand. A machine's card that would lie under the
  guide's words is left out while it would. It is worked out again at every step, so wandering off
  finds a new way, and it ends with a notice when you are there. A crew member's "Show me the way"
  is the same guide; the newest replaces the last, and "Stop showing the way" ends either. Code:
  `src/engine/guide.rs`, `src/gui/pages/hud_markers.rs` (every ring on the HUD), `Guide` in
  `src/gui/state_types/maps.rs`, `crates/humanity-ship/src/route.rs`
  (`next_turn`, `next_leg`, `go_on`); words `maps.find.guide*`, `talk.guide_*`. Proven on every push by
  the headless walk's guided legs. The website has no world to be guided in, so it has none.

### Profile Page
Your own page: a section_nav over the profile's privacy-tiered sections plus Wallet, Market and
Organisations. `GuiPage::Profile` (the variant was `Real` until 2026-11-27, when the `Profile` alias
that forwarded to it was deleted and it took the name people see).
Each section says where its words go (BUG-427, 2026-11-28: until then two name boxes, a second bio box, the pronouns, location and website boxes, every measurement, the private notes and the interests saved nothing, every word gone at the next start). PRIVATE: Body & Measurements and Private Notes, kept only on this device, encrypted with the identity's key (`src/gui/private_profile.rs`; read-only while the identity is locked, saying why). PERSONAL: Identity (your name, changed in Settings > Account, and your key); Network Profile (the one bio, pronouns, location, website and picture, saved with the profile on the server you are on, the bio in the copy you sign for the servers it is linked with: `own_profile.rs`; each of pronouns, location and website with a Friends only box, the website's lock on the same privacy map words, a new location friends only and pronouns and website public in both apps; a box the server would refuse, such as a website without https://, says why beside it and a save goes without it rather than being refused whole, its note shown on the Profile page and beside the Privacy page's directory switch); Interests (kept with the private sections, on this device only). PUBLIC: Social links and Streaming (BUG-436, 2026-11-29, docs/design/stream-live-status.md): one list of every account a person has on other sites, any site at all, the sites in `data/social/sites.json` shown with their mark (a name typed on its own makes the link for a site with one shape of address): since 2026-11-29 each site's REAL LOGO where its owner's rules allow it (19 drawings from Simple Icons 16.39.0 in `assets/icons/brands/`, each its owner's trademark, in the colour its rules name; YouTube's only on a channel, Facebook's never beside the word, the person's handle beside a logo), else a neutral icon with the platform's rule in words on the row (TikTok, GitLab, LinkedIn; Kick and Bandcamp not yet checked; SoundCloud, drawn only from 48 pixels), every mark on one tile the same size on both apps (the file's `logo_tile`, 36 pixels with a 30-pixel mark: `src/gui/widgets/logo_tile.rs`, `HosProfileLinks.tileHtml` + `web/shared/logo-tile.css`; docs/reference/findings/2026-11-29-brand-logos-for-profile-links.md), each link public or Friends only (a new one starts friends only), saved with the profile on the server in two link sets (`socials`, in the signed copy for linked servers; `socials_for_friends`, shown only to someone holding the person's friendship pass and in no copy; the rules in `crates/humanity-protocol/src/profile_links.rs`, the website's twin `web/shared/profile-links.js`); a link marked I stream here and an I'm live switch (Profile > Streaming, and the Studio page's right panel) put "Streaming live now" with Watch on <site> on the profile card and a LIVE badge in the member list of both apps for 12 hours or until turned off (the relay adds each member's public live time to the member list, `UserInfo::live`). Links are plain ASCII (the add box turns a host in another script into `xn--...`), two devices' edits are put together link by link, and a profile is kept only under a name registered to the saving key: a placeholder name such as "Player" keeps none, and a released name takes its profile with it (the critic's review, 2026-11-29). Nothing asks Twitch, YouTube or Rumble anything yet: what checking them would take is the finding docs/reference/findings/2026-11-29-stream-live-status.md, and the rungs after this one wait on the operator's decisions listed in the design.
- The website's Profile page has the same Social links list and I'm live switch (`web/pages/profile.html`, `profile-app.js`, pushed by `web/chat/chat-profile.js`); its private tab for a legal name, birth date, emergency contact and medical notes is **Personal details** (it was "Identity" until 2026-11-29: Identity means your name and key, in both apps).
- Native: `src/gui/pages/profile_page.rs` (the page), `src/gui/pages/profile.rs` (the sections), `src/gui/pages/profile_links.rs` (Social links, I'm live, someone's links on their card), `src/gui/private_profile.rs` (the private sections' encrypted file), `src/gui/pages/own_profile.rs` (the profile on each server)

### Tasks Page
The Tasks page in native UI: My tasks and this server's board side by side (2026-11-02,
docs/design/tasks.md), each kind's line saying who can see it.
Since 2026-12-21 the website's looks like it (web-native-parity.md rung 4): the header with Hide
suggestions and + New Task, the kinds as tabs, Project: (My tasks), Search: and Priority: filters,
the new task form as a card above the columns, cards with the priority badge and View, and the
details as a side panel with Status: and Priority: and Edit, Save and Cancel.
- Native: `src/gui/pages/tasks.rs`
- Web: `web/pages/tasks.html`, `web/pages/tasks-app.js`
- Tests: `scripts/tests/tasks-mine-web.test.js`, `scripts/tests/tasks-look-web.test.js` (the look)

### Suggested cards on the Tasks page (2026-10-30)
The learn-by-doing chains (`data/onboarding/quests.json`) as hollow "Suggested"
cards at the top of the Todo column (Backlog on the web), replacing the separate
Learn by doing side panel at the operator's request: title, one-line `purpose`,
"1 of 4", the steps with their ticks (the same `chain:step` progress keys as
before), a step's words with Go there and, where a step names a written how-to
(`how_to`), Open the how-to. Add to my tasks makes the chain one of My tasks,
linked to it (`GuiTask::chain`, the record's `chain`), in one click in both apps
(since 2026-11-02; the website's used to open the server's New Task form); the card
then goes away and the task shows its steps. The cards show on My tasks only. Hide
suggestions hides them. The shared hollow card is `widgets::card_suggested` /
`.card-suggested`.
- Native: `src/gui/pages/tasks.rs` (draw_suggestion), `src/gui/widgets/mod.rs` (card_suggested)
- Web: `web/pages/tasks-app.js` (renderSuggestions), `web/shared/theme.css` (.card-suggested)

### Wallet Page
Wallet management in native UI: balance, address, history and tokens; no send yet, so its send card names the website's Wallet page (BUG-541; `src/gui/pages/wallet_tests.rs`).
- Native: `src/gui/pages/wallet.rs`

### Market Page
Life's Market: the listings, the Directory (default) and free-form Classifieds. Trading game items
was part of it from 2026-11-27 (when the Trade page joined it) until 2026-12-20, when it became
Play's Market (below).
- Native: `src/gui/pages/market.rs`

### Play's Market: trading game items between players (2026-12-20)
The fourth of Play's pages (docs/design/top-menu-and-game-pages.md section 10), named Market under Play:
how a trade works, your trades (in progress, Trade with someone, the history), and the sell orders,
in both apps for the first time (find, buy, post, take down, what you bought and sold; the server keeps
only the record of a sale). Currencies: `data/market/order_currencies.json`. The website's
`/game-market` signs in on the socket it shares with Life's Market (`web/shared/market-session.js`).
- Native: `src/gui/pages/game_market.rs`, `src/gui/pages/game_market/orders.rs`, `src/gui/pages/market_trades.rs`
- Web: `web/pages/game-market.html`, `web/pages/market-trades.js`

### Market Directory (v0.1141)
The read side of the signed catalog: background REST fetch of
`/api/v2/objects` (provider_v1 + offering_v1), client-side CBOR decode,
latest-revision resolution per (provider root, offering_key), TTL/expiry
filtering, Real/Sim split via the `reality` field. Views: offering browse
(need-shaped category sidebar + search), provider storefronts, full offering
detail with copyable provider key for DM contact. Categories are the
federation-shared vocabulary in `data/market/categories.json` ({id, label,
desc}), enforced at the relay's ingest chokepoint and consumed by native,
web (select population + badge palette), and the validator alike. Someone banned or muted on a server
is left out of its directory, its listings and the game's sell orders until that is lifted, and
anything they send meanwhile is refused with the reason in words; they can still take down their own
(2026-12-23, BUG-698, `src/relay/handlers/market_access.rs`; market-directory.md, "Who is kept out").
- Native: `src/gui/pages/market_directory.rs`, `src/gui/pages/market.rs` (tabs)
- Vocabulary: `data/market/categories.json`; relay: `market_payloads::shared_categories`
- Web: `web/pages/market-app.js` (`loadMarketCategories`)

### Market In-App Publishing (v0.1143)
"+ Publish" on the native Directory tab: create/update your shop
(provider_v1) and publish offerings (offering_v1) without a terminal.
Payloads are validated locally with the EXACT relay validators before
anything is sent, signed with the chat identity (`pq_object_keypair` +
`ObjectBuilder`), POSTed to `/api/v2/objects` off-thread; a success
refetches the directory. Enum dropdowns read the same
`market_payloads` pub consts the validator enforces. End-to-end test:
`market_publish::tests::end_to_end_against_local_relay` (ignored; run
against a throwaway `--headless` relay).
- Native: `src/gui/pages/market_publish.rs`; identity: `src/net/identity.rs::pq_object_keypair`

### Maps Galaxy View on the Real Catalog (v0.1145)
The Maps page's Galaxy view draws data/stars-map.bin: the full HYG catalog
(109,400 stars) as true galactic-cartesian positions in light-years,
brightest-first so the zoom-scaled magnitude cutoff is a plain break.
Spectral colors via the skybox's ci_to_rgb (one physics, two renderers),
1-2-5 distance rings to 10,000 ly, named-star labels + hover detail.
Generator scripts/build-stars-map-bin.js (just build-stars-map) is
self-verifying (31 checks) and the Rust parser locks it with
shipped_stars_map_bin_is_real (Sirius 8.6 ly, Vega 25 ly, sort order).
Ladder: docs/design/maps-ladder.md (OSM planet GPS next).
- Native: src/gui/pages/maps/galaxy_view.rs (map_stars/parse_stars_map/draw_galactic_view)

### Maps Planet View: OpenStreetMap Regions (v0.1146)
Since whole-Earth maps rung 2 (2026-11-09) the view draws named places cut from the map packs; the region files below are retired.
The Maps page's first view is Planet: real Earth regions as GPS-style 2D
maps. data/maps/regions/*.bin (HOSMREG1: roads by class + building
footprints with heights, meters east/north of a region origin) are
generated by scripts/fetch-osm-region.mjs from a one-off Overpass fetch
(the app NEVER calls OSM at runtime; ODbL attribution renders in the
view footer, a license obligation). Renderer: class-laddered road
styling, building outlines tinted by height, named-road labels + hover,
scale bar, viewport culling. Demo region: Seattle Center (8,966 roads,
1,457 buildings, byte-deterministic rebuilds). Rust lock:
shipped_seattle_region_is_real (Pike Street, Rainier Square Tower 259 m).
Ladder: docs/design/maps-ladder.md rung 3 (next: 3D extrusion in-world).
- Native: src/gui/pages/maps/planet_view.rs (map_regions/draw_planet_view; the parser, parse_region, is crates/humanity-terrain/src/osm_region.rs)
- Generator: scripts/fetch-osm-region.mjs

### Map Packs Fetched When the Maps Page Needs Them (2026-12-09)
The phone app's APK comes without the two map packs (82.6 MB of the v0.1589.0 APK's 189.1 MB; the
next APK is about 106.5 MB; it was 125 MB in v0.1595.0), and the Planet view offers them: what it needs, the size, on the phone
whether this is mobile data and what it costs of the plan, Download (nothing downloads without a
tap, or Settings > Data's "Download them by themselves on Wi-Fi"), progress and Stop, resume after a
dropped connection, "Continue on mobile data" after a pause, a failure line and Try again; the other
views work without them. Settings > Data > Map packs downloads or removes them ahead of time with
their size. Each pack must match data/maps/packs.json (size and SHA-256; a data file the APK's
signature and every vouched update carry), checked when it arrives and whenever the Planet view
reads it; the signed release manifest lists them too. The desktop's download keeps them (its 3D
world uses them). The website's Maps page uses OpenStreetMap tiles, so nothing to mirror. Detail:
docs/design/platforms.md S8.
- Native: src/map_packs/ (catalog.rs, fetch.rs, ui.rs: the frame step), src/gui/pages/maps/planet_view/ (places.rs: the worker that reads and checks the packs; pack_offer.rs), src/gui/pages/settings/map_packs.rs
- Release: scripts/gen-map-pack-catalog.js (data/maps/packs.json), scripts/lib/release-files.js OPTIONAL, scripts/make-release-manifest.js, scripts/publish-release.js, .github/workflows/build-desktop.yml (bundle-data uploads the packs)
- Updates: src/updater/data_sync.rs DataFile::optional and not_asked_for (a phone's update never fetches a pack the device does not hold); a desktop's (src/updater/desktop.rs `plan`) fetches packs it never had, as any file the install never had, and skips only packs the person removed (`data_sync::REMOVED_MARK`, left by Settings > Data's Remove: BUG-482)

### Compare Ships: the Ship Generator, Rung 0 (2026-12-17)
Maps > Compare ships lays every colony ship order side by side, cut in half along its spin axis and
painted flat in its parts' zone colours: the sector car, Drum 1 as three cars, and the colony module
at 10,000, 100,000 and 1,000,000 homes. True scale puts them to one scale bar along one line; Each
fitted gives each a row and its own scale bar. Under each ship its figures (homes, rings, spin,
length, the hull wall or its refusal, floor, shield, air, power, radiators, spin-up, the
locomotive); the legend names each zone kind and a click shows that kind alone; a click on a part
names it; Change opens a small form that writes an order's fields back into its file (comments
kept). Nothing in it is drawn by hand: the generator turns each order into a plan of named parts
by rules about the spin axis, with the master plan's numbers pinned by tests (homes on the grid,
spins, hull walls, steel refused at the 1,000,000 size with its reason, lengths, air, power, the
band roof, the locomotive from the space program). A new size is a new order file. The website's
Maps page does not show it yet; why is written in docs/design/ship-generator.md section 7.
- Generator: crates/humanity-ship/src/ship_gen/ (mod.rs the order, rules and plan; sizing.rs the arithmetic; parts.rs the layout; tests.rs)
- Data: data/ship/orders/*.ron, data/ship/gen_rules.ron, data/ship/zone_kinds.ron (the Okabe-Ito colours), data/ship/space_program.toml (read)
- Native: src/gui/pages/maps/lineup_view.rs (MapView::CompareShips)
- Design: docs/design/ship-generator.md (rungs 2 to 5 planned)

### Every Ship Size in 3D: the Zone View, Ship Generator Rung 1 (2026-12-18)
Press Z in the world, or pick Settings > Graphics > Ship zone view, to see every colony ship order
at full size, side by side past the far end of your ship, smallest first. Each surface is flat in
its zone kind's colour, unlit. Z steps through whole, cut in half along the spin axis, cut across,
and off; F9 flies you round them (the mouse wheel speeds the flight up). The shells are the
generator's plans built in f64 and drawn by a patch tree. The patches are small near the eye and
large far off, so the 18.7 km million-home module and the 500 m sector car share one budget. Each
end cap's spoke-lift openings are cut exactly. A saved order or rules file redraws within a
second, rebuilding only what changed. Maps has a "Ship zones" layer; rigs have the zone_view and
zone_view_ship showcase verbs.
- Shell: crates/humanity-ship/src/ship_gen/shell.rs; the world's ship file: crates/humanity-ship/src/drums.rs and data/ship/drums.ron (the lineup, the patch settings, each part's material)
- Patch tree: crates/humanity-core/src/surface_patches.rs
- Native: src/engine/zone_view.rs; material type 28 in assets/shaders/pbr/90-fragment-main.wgsl
- Design: docs/design/ship-generator.md rung 1, docs/design/ship-geometry.md rung 1

### The Steel Ship Is Your Ship, on the 34 x 55 m Plot (2026-12-19)
You now live on master plan 1.14's steel ship: two counter-turning rings of S690QL steel, 2,286 m
in radius and 2,670 m long, turning once every 96 seconds for 1 g, 34,110 homes in all. A home's
plot is 34 m along the ring's axis and 55 m round it (master plan 1.12), and a ring is as long as
its whole row pairs (1.13), so no floor is left over at its ends. The rings carry no water (1.11,
"bare rings"): their floors and soil shield the homes. The roof's vaults run round the ring, each
spanning 222 m along the ship between two valleys over every third street, on ribs and columns
sized for its 225 m end vaults.
- **The order** (data/ship/orders/steel_ship.ron): the floor's radius, two rings, the band roof,
  shield `Bare`, the hull steel. The world's ship is drums.ron's `world_ship`.
- **Compare ships** (Maps): a third shield choice, "None on the rings", and the steel ship in the
  row.
- **Figures:** the hull is 592 mm (4.65 t/m2), the generator and master plan 1.14 agreeing since
  2026-12-19, when material-rings.js began counting the air's push between the roof's ties and the
  hull and the air's own weight, as the generator does. Since question 39's roof (2 m panes on
  round bars over deep arches, in the generator 2026-12-21) it is 722 mm (5.67 t/m2), carrying
  55.6 kPa: the roof weighs 1.32 t a square metre of floor where 1.14 counts 0.3.
- **The homestead fills its plot** (2026-12-19): the house and its lift at the plot's back, the
  greenhouses, the hens' run and the grass beside them, and a 34 x 34 m garden from the street,
  its gate where the front walk comes in; the home pod turned under the house. The plot has no roof
  of its own (`open_roof`, BUG-566): the ring's band roof of glass vaults is the only one
  overhead, each greenhouse has a pitched glass roof of its own, and the streets, the shared halls and the home
  pod draw no ceiling either. A machine grid in a
  machine file can turn (`rotation` on an `arrays` row), and a home's narrow stores stand against
  its outer wall whichever way they run (`ZoneFiller::cells_within`).
- **The homestead's air** (2026-12-19, BUG-549): six air handlers under its ceilings, one in each
  greenhouse (two in the tropical one) holding it at 75% humidity and one over the living room
  holding the home's own air at 50%, every coil's water back to the tanks; until then its air
  reached 100% in about 25 days and mildew and gray mold took the garden. The air machines'
  controller lands each air on its setpoint over a slice (BUG-567). Measured in
  docs/design/ship-life-support.md section 11.
- **The homestead's hot water and its resident's breath** (2026-12-20, BUG-568): a 151 L electric
  water heater in the wet corner beside its door (the ship's trunk brings cold water only), and a
  Food loop in home_cell.ron (one person's 2,200 kcal a day against about 3,170 grown, on calories
  only; complete nutrition does not close yet), which the Home page shows and from which the home's
  air takes the person's breath: 1.8 L of water and about 0.78 kg of carbon dioxide a day.
- **A dark roof frame** (2026-12-20): the band roof's ribs, gutters, columns and the glass's frame
  lines are dark bronze (`looks.ron`'s `dark_bronze_steel`), as glasshouse frames are, so the
  view out through the roof is no longer hidden behind a bright sheet of ribs.
- **The roof turned round the ring, on coated glass** (2026-12-21, master plan 1.21, questions 39
  and 40): the vaults run round the ring, so from a plot the ribs run toward the ship's open ends
  and the view along the ring passes between them; a gutter rings the ship over every third street,
  the columns stand in those streets every 28.5 m round, clear of every home's car berth and gate
  (`gen_rules.ron`'s `roof_column_clear_m`). The order's `runs` turns them back along the axis
  (`Along(blocks_per_vault: 1)`), as do the Maps lineup's two buttons. Panes 2 m between round ribs
  with no mullions; every glass face coated and three panes bonded into one block, so the glass
  passes 86% of the view at 15 degrees up where four bare panes passed 11%, drawn by the angle it
  is seen at (`looks.ron`'s `surfaces` and `coated`).
- **A glass front wall and its promenade** (2026-12-22, master plan 1.21, question 40): the first
  ring's wall facing the ship's open bow is glass from the grass to the roof's edge, 30 m tall and
  bowed out 4.5 m on 15 cm bars the air pulls straight along, with the end street paved behind it as
  a promenade: the ring's one view of the planet or star the ship faces. The order's `front`
  (`Glazed` or `Steel`) and the Maps lineup's two buttons choose it. It cannot be walked to yet: the
  floor is walked only near the drawn homes, 1.3 km away.
- **The far side is a town** (2026-12-22, rung 3b): every plot of both rings but the dozen drawn as
  themselves shows its home and garden from straight above, on the ground it stands on, from 15 m
  away to the ring's far side 4.6 km overhead. Each is one of the homestead's gardens, a park or a
  commons, dealt as the near plots are, no two neighbours in quite the same tone. The pictures are
  drawn at start by a worker thread from the same walls, beds, plants and lamps a near plot is drawn
  from, so at night the far side is a town of small lights and glowing greenhouses
  (`drums.ron`'s `far_plots`, `plot_bake.rs`, `plot_floor.rs`, `src/engine/far_plots.rs`).
- **The street goes on past the last home** (2026-12-22, rung 3c): on those plots out to 1.5 km the
  homes stand, each in its plot's own walls, roof and paint, with doors, windows and greenhouses, their
  rooms lit at night, and their trees to 500 m, each on its own picture and its own paved street. Within
  40 m of you every plant of their gardens and greenhouses stands itself (2026-12-23). Past
  120 m their greenhouses' bars are a tint of the glass, past 300 m their walls are plain, then the
  picture stands alone. A mod changes the distances in
  `drums.ron`'s `far_plots` (`bars_m`, `whole_m`, `plain_m`, `trees_m`;
  `humanity_ship::plot_copies`, `src/engine/plot_copies.rs`, `src/renderer/copies.rs`).
- **Glass you see through** (2026-12-22): the homes' glass walls, windows and roofs stop a tenth of what
  is behind them and mirror the light round them, faintly face on and brightly at a slant, where they
  were near black by day. How much one stops is the last number of its colour in
  `data/blueprints/wall_materials.ron` ("Tempered glass", "Greenhouse glass");
  `assets/shaders/pbr/80-fragment-shared.wgsl` (`is_clear_pane`).
- **The deck opens over a shaft** (2026-12-22): the ship's 5 m deck has a hole exactly where the walls of a
  lift's or a stair's shaft go down through it, one under each near home and one for any shaft built in
  the editor: four walls that rise through the whole deck and meet are enough, and moving them moves the
  hole within a second. `crates/humanity-ship/src/ship_gen/shafts.rs`, `ship_gen/shell.rs`
  (`open_shafts`), docs/design/ship-geometry.md section 9.

- **Light in the shade on the deck** (2026-12-22, rung 3f): house fronts, garden walls and the
  undersides of eaves are lit by the sunlit grass below them and the far side overhead, following the
  hour, where they were near black at noon. A wall under a deep eave is darker than one in the open,
  and the sunline's shadows reach 128 m (Settings > Graphics > Room light shadows at Full; Simplified
  has the light without either). `crates/humanity-ship/src/ring_shade.rs`,
  `src/renderer/ring_shade.rs`.
- **The underside** (2026-12-19): a 55 m hangar under each pair of facing homes, round the ring
  (`gen_rules.ron`'s `stack.hangar_m`), 13 m tall (still a proposal), and between the hangars
  19 m strips under the homes' backs for their lifts and pods. Since 2026-12-22 tram lines run along
  the ring under every third cross path (21 on the steel ship, home-grid.md 12.6), and a public
  stair cell stands over each of their 210 stops (`gen_rules.ron`'s `trams`, `at_tram_stops`). Since
  the same day the plan also has the rest of the underside's ways (`underside_ways`, home-grid.md
  12.5 to 12.9): fire walls along both edges of every hangar hall, a tram line round the ring under
  Street 19, a road through every hall, a one-way lane under each path without a tram, and at the
  hub end a lift up the edge wall to each lift to the axis. They show on Maps' ship lineup; none is
  drawn in the world or can be used yet.
- **The disc at the stern** (2026-12-19, one disc since 2026-12-20): one still disc past the last
  ring, 4,682 m across and 30 m off it, the bow open (master plan 1.18: one disc a train, so one side
  of the ship always looks out at the stars, a planet or the Sun). Dry by master plan 1.16 (no
  shield water anywhere on the train): its steel frame alone, with no skirt and no collar
  (`tail: Disc` in the order; sizes in `gen_rules.ron`'s `discs`). The ship is 5,455 m long and
  0.89 Gt (0.74 until question 39's heavier roof, 2026-12-21). Raising `water_m` to 10 m gives the
  disc 3.22.5's water face, skirt and collar back (5,465 m, 1.10 Gt). Compare ships has a "Tail" row: open or the disc.
- **The colony orders removed** (2026-12-19): the 10,000, 100,000 and 1,000,000 colony modules'
  order files are gone; the row of every size (Z, F9) shows the sector car, Drum 1 train and the
  steel ship. The generator's tests build the three colony sizes in code, so the master plan's
  tables stay pinned.
- **Not yet:** the plot's ground is level (up to 76 cm over the grass at its spine edge on this
  ring).
- Code: crates/humanity-ship/src/ship_gen/ (`Shield::Bare`, `sizing::ring_length`), crates/humanity-ship/src/ring_plots.rs
- Design: docs/design/ship-generator.md, docs/design/home-grid.md, docs/design/mothership-master-plan.md 1.11 to 1.14

### The Ship's Own Frame: Fly Away, Stop, and Come Back (2026-12-18 and 19)
Fly away from the ship (Dev flight) and stop, and you hang where you stopped beside it, moving with
it, as you would holding station beside a real spacecraft; fly back within its reach and it holds you again. Until
2026-12-18 leaving the hull let go of the ship at once, so it shot off along its orbit at about 3 km/s
and could not be caught. Near the ship you are in its own frame; it lets go only far out (the world
ship's frame reaches 733 km and lets go at about 917 km), and every hand-over keeps the view exactly
as it was. An F6 bookmark near the ship is saved in the ship's frame, so restoring it puts you back
beside the ship, not where it was. Since 2026-12-19 (rung 6) the ship seen from past its frame
stands as it flies, at its own attitude, instead of swinging end-on at the hand-over. Still planned
(rung 7): past its reach the ship goes on along its orbit.
- Settings: data/stations/home.ron `local_frame` (`reach_radii`, `min_reach_m`, `release_factor`)
- Code: crates/humanity-ship/src/station/ride.rs (the frames and transitions as one step), src/engine/frame_station.rs
- Design: docs/design/world-frames-and-coordinates.md section 2.2a

### Your Home on the Generated Colony Ship: Ship Generator Goal 3 (2026-12-18)
*Since 2026-12-19 the home ship is the steel ship (the entry above), and the colony orders, this
one included, have left the data.*
You lived on the generated 1,000,000-home colony module (colony_1m), on one cell of its first
ring's floor, in a homestead built round its lift. The hand-made seed ship (mothership-1, First
Street, the 55 x 89 m homesteads, the cabins and the hull wrap) is gone, on the operator's yes. The
ship is drawn round you in its materials, always: the floor's soil running away up the curve of the
ring on both sides, the glass roof's panes letting the sky and the sun through, the hull beyond.
- **The home** (data/homes/homestead.ron): one person on one plot, 34 x 55 m since 2026-12-19
  (built on a 21 x 34 m cell, then turned, with a 34 x 34 m garden to the street). A 5 x 8 m house of
  wood round the pillar (the trunk of utility lines, the spiral stair and a 1,600 kg lift's shaft
  in one column at the eye of the Fibonacci spiral), four greenhouses (cool, warm, temperate,
  tropical), a hens' coop and open grass. Its furniture and growing beds are
  data/machines/home_cell.ron: bed, wardrobe, kitchen, desk, the home's command seat and server,
  the wet room, the respawn pod by the lift, the greenhouses' beds and towers (the acre's two
  households, home.ron and home_solo.ron, stay as files no start names).
- **The home pod and the lift** (data/ship/home_pod.ron; added the same day): an 8 x 8 m concrete
  room 18 m under every plot, on the underside's floor. The one under your home holds the cell's
  workshop (workbench, smelter, electronics bench, mushroom cabinet), its battery, CO2 scrubber,
  cistern, greywater recycler and composter, and its stores (the Barn). Your lift stands in it:
  call it from the landing beside the house, step in, Shift rides down 18 m in 18 seconds, Space
  rides up. First Steps is walked to its end at home. The pod's roller door onto the underside
  stays shut until the underside can be walked; Maps shows the pods as Basement 1. No loops between
  the machines yet.
- **The refuge at the foot of every home's lift** (2026-12-22; the operator said yes to "A refuge at the
  foot of every home's lift, one room for both storms and lost air"): a steel room of 25 m3 beside the
  pod's roller door, a few steps from the lift, for a solar storm or for the day the ring loses its
  air. Its one door turns inward, toward the air it holds, and is worked by hand with E at the valve
  beside it, from either side, with no power; a window beside the valve shows what is beyond. Inside are
  two steel benches (E sleeps on one), carbon dioxide canisters and an oxygen bottle, a week for two
  people. Find it on the map as "Refuge". The valve, the gauge and the air bottles do nothing yet: they wait for the
  ring's air to be lost for real (docs/design/ship-life-support.md, section 13.9, rung 3).
  Rules held by crates/humanity-ship/src/refuge_tests.rs.
- **The ship's places** (crates/humanity-ship/src/ring_plots.rs): twelve homestead plots on the
  row pairs nearest halfway along the ring, each with its street (the path round the ring) and
  front walk; the spine (the cross path at the floor's lowest point) joining every street; and the
  seed ship's shared places (the Commons with its mess hall, General Services, since 2026-12-22 the
  town centre round it, the mall, the South Commons) on cells of their own, from data/ship/shared_places.ron. Made again from
  the files at every load, the same on the game and the relay. Since 2026-12-20 a park or commons
  cell that the grid puts across Main Street from the homes stands as a plot of its design's kind
  (gen_rules.ron's `design`), nobody's to claim, with no pod: on the steel ship, four parks, each
  an orchard round a lawn (data/homes/shipped/park.ron).
- **The zone view** (Z) now steps your ship alone, every size beside it (the row moved past your
  ship's hull), and the cuts, which open your ship too. The glass is see-through (looks.ron's
  `alpha`), and in the materials look the empty cells are open floor.
- **One start:** the homestead, for one person (data/homes/starts.ron).
- Native: src/engine/zone_view.rs; the home as before (engine/home_plot.rs, save_slot.rs)
- Design: docs/design/ship-generator.md section 9, rung 2; docs/design/home-grid.md; docs/design/minimum-home.md

### The Ships in Their Materials: Ship Generator Goal 2 (2026-12-18)
Press X in the zone view, or pick Settings > Graphics > Ship look, to switch the generated ships
between their zone colours and their materials. Materials is the default. Each surface is drawn as
what it is made of, lit by the sun with shadows: the steel hull's 12 x 2.5 m welded plates, the
roofs' glass panes in their frames, grass and soil on the floor, the radiators' panels, and the
shield's water where a cut opens it. Air is left out, so a cut shows the floor and the homes. Every
look is one row of data/ship/looks.ron (pattern, colours, plate size, seam width, roughness), so a
change in Notepad shows within a second. The patterns are drawn in the shader from metre texture
coordinates that run on across patches without a seam. Seams and plate shading fade out where they
would shimmer, from the hull up close to a 15 km ring far off.
- Looks: data/ship/looks.ron, crates/humanity-ship/src/ship_looks.rs
- Texture coordinates: crates/humanity-ship/src/ship_gen/shell.rs (`UV_WRAP_M`, `metric`)
- Native: src/engine/zone_view.rs (material type 29); `ship_look` in assets/shaders/pbr/90-fragment-main.wgsl
- Design: docs/design/ship-generator.md section 6, "The materials look"

### The Band Roof's Ribs, Gutters and Columns: Ship Generator Rung 4 (2026-12-18)
*Since 2026-12-19 the roof stands over the steel ship, since 2026-12-20 its frame is dark bronze,
and since 2026-12-21 its vaults run round the ring on coated glass; the entry "The Steel Ship Is
Your Ship" has all three. Below is the roof as first built, its vaults along the axis.*
Look up from the floor of the 1,000,000-home colony module, or fly over its roof, and the glass
vaults stand on their frame at its real size: a white steel rib arching over every vault every 2 m
along the axis, the panes hanging under them; a gutter beam along each valley 30 m up; and a column
under it every 21 m along each cross path, so no column stands on a home. The vaults run along the
spin axis from one edge wall to the other, each spanning one block round the ring (master plan
3.21.3). The members draw near the eye and fade into the glass's own lines beyond (ribs within about
230 m, columns about 1.1 km, gutters about 1.5 km), and their far patches take nothing from the
frame's draw budget. Which parts are drawn as members, and how fine a patch must be to draw them,
is data/ship/drums.ron (`members`, `patches.member_side_per_width`); their sizes are
data/ship/gen_rules.ron's `structure`, each beside the load it carries.
- Shell: crates/humanity-ship/src/ship_gen/shell.rs (MEMBERS, `SurfaceShape::Members`, `Member`)
- Plan: crates/humanity-ship/src/ship_gen/parts.rs and mod.rs (`Shape::Arches`)
- Patch tree: crates/humanity-core/src/surface_patches.rs (`PatchSurface::splits_by_angle`, `draws`)
- Design: docs/design/ship-generator.md section 9, rung 4

### The Sunline: the Ship's Own Day, Ship Generator Rung 3a (2026-12-19)
Inside a ring of the steel ship the light is the ship's own: the sunline lights every point of the
floor from the ring's axis, straight down its own up, so the far side 4.6 km overhead is lit like
the ground underfoot instead of drawn black, and every home on the ring has the same hour. It
follows one shared day on the clock you read aboard: daylight-white from 06:00 to 19:00, bright
enough for the gardens (28 mol of light a square metre a day), a dim warm evening for the 3 hours
before bedtime, and an 8-hour night (the crew health rules of master plan 3.13). Each level is
drawn as an eye adapted to it sees it (the renderer has no eye adaptation yet): the day like
daylight under glass, the night as dark as the planet's moonless night. The hours, the
change times, each level's strength, colour and lux are data/ship/sunline.ron, so a different day
is a Notepad edit, seen within a second. Outside the rings (flying round the ship, the other sizes
in the lineup) the Sun lights as before, and the construction editor's own sun still wins.
- Data: data/ship/sunline.ron, crates/humanity-ship/src/sunline.rs
- Native: src/engine/zone_view.rs (`RingSpace`, `ring_light`), src/engine/frame_sky_light.rs; the camera's `ring_light` rows (src/renderer/camera.rs) and `key_light_dir` in assets/shaders/pbr/80-fragment-shared.wgsl
- Vantage: `far-side-up` (tests/visual/vantages.json)
- Design: docs/design/ship-generator.md section 9, rung 3

### Map Label Placement (2026-09-27)
Star and street names on the Maps views never print over each other: one greedy
collision pass per view, the standard interactive-map technique. Names are offered
in priority order (brightest star first; motorway before side street, then the
longer road), each with candidate spots in preference order (a star's name right
of its dot, then left, above, below; a street's name at five points along its
length, middle first), and a name with no clear spot is dropped. Labelled dots,
the footer and the scale bar are reserved; a street name is not repeated within
220 px and wears a thin ground-coloured halo. The footer (and the OpenStreetMap
attribution the licence requires) sits on a themed backing chip. The web Maps
page runs the same placer for its star labels and puts its attribution on the
same chip, from theme variables.
- Native: `src/gui/widgets/label_placer.rs` (`LabelPlacer`, `point_candidates`,
  `along_polyline`, `LABEL_GAP`, unit tests), `src/gui/pages/maps/galaxy_view.rs`
  (`label_stars`, `label_rings`) and `src/gui/pages/maps/mod.rs` (`MapFooter`)
- Web: `web/shared/label-placer.js`, `web/pages/maps.html` (`renderStellar`,
  `#attribution`)

### OSM Regions Extruded In-World (v0.1148)
Retired by whole-Earth maps rung 2 (2026-11-09): the mesher stays, fed by `map_meshes` districts from the packs.
The same HOSMREG1 regions stand up in the 3D world: real roads draped on
the terrain and real buildings extruded from their footprints, planet-
fixed (they ride Earth's spin like the trees). crates/humanity-terrain/src/osm_region.rs
is the shared parser + projection contract (region meters <-> lat/lon <->
unit dir, f64 end-to-end per the planet-scale discipline) + ear-clipper
triangulation + build_region_meshes, which takes an elevation closure so
mesh building stays testable without a renderer. src/engine/region_meshes.rs
wires it live: a progressive 512x512 elevation grid sampled on the main
thread (TerrainTiles cannot cross threads; 16,384 samples/frame), a
background mesh-build worker, five materials (masonry/concrete/glass by
height band, asphalt, footpath), roads lifted +0.18/+0.12 m over the
ground, building walls skirted 2.5 m below grade so slopes never show
gaps, sea-clamped bases. Regions auto-load from data/maps/regions/*.bin
within 40 km (drawn to 60 km) and rebuild once when terrain tiles sharpen.
Shipped regions: Seattle Center + Silverdale WA (the operator's real
town). Probe vantages silverdale-osm-ground + seattle-osm-5km +
silverdale-osm-2km lock it visually.
- Native: crates/humanity-terrain/src/osm_region.rs, src/engine/region_meshes.rs (lib.rs hook in the earth branch)

### Region Water: Real Inlets, Lakes, and the Terrain Carve (v0.1149)
Retired by whole-Earth maps rung 2 (2026-11-09): the shore band in `map_ground` replaced the carve.
Operator field report: "the water isn't right... Dyes Inlet is missing.
Lakes are missing too." Root cause: the sea only renders where the coarse
(460 m) heightmap dips below sea level, so narrow inlets vanish, and
lakes sit above sea level where the ocean shell cannot exist. Fix is the
flight-simulator technique: vector water masks override raster terrain.
HOSMREG2 adds water records (sea assembled from OSM coastline ways with
the land-left/water-right closure rule, inland water incl. multipolygon
relations, island inner rings). crates/humanity-terrain/src/water_carve.rs rasterizes
each region's water to a 1024x1024 mask and the terrain formula sites
(build_patch_mesh + drawn_elevation_normalized, i.e. patches, walk clamp,
grass, region grids) press ground under sea polygons 2 m below sea level,
so the EXISTING animated ocean fills the inlet; the water shell's
coverage + depth bake honor the mask too. Lakes get flat sheets at their
lowest-shore level (RegionMeshKind::WaterInland) with beds carved 1.5 m
under. The 2D Planet view draws the same polygons (ear-clipped fills,
island repaint, named-water labels). Rust locks: 7 water_carve tests +
shipped-file locks (Dyes Inlet sea area > 5 km2, Island Lake + its Clark
Island hole, Lake Union in Seattle Center).
- Native: crates/humanity-terrain/src/water_carve.rs, osm_region.rs (HOSMREG2 + lake sheets), planet_chunks.rs (carve + shell), src/engine/region_meshes.rs (mask publish), src/gui/pages/maps/planet_view.rs (2D)
- Generator: scripts/fetch-osm-region.mjs (HOSMREG2, coastline sea assembly, 34 self-checks)

### Whole-Earth Maps, Rung 1: the Coast Yardstick, the Tile Key, the Credit (2026-11-09)
The first rung of docs/design/whole-earth-maps.md (one grid for the map and the ground). THE GATE:
the showcase verb `{"shore_probe":"lat,lon;lat,lon","shore_step_m":"2.5"}` writes
`debug/shore_probe.json`, the ground along a great-circle transect every 2.5 m: the walk oracle the
player stands on, the patch drawn there, the raw land layer (the region's survey DEM, else the
uncarved ground) and the game's own coastline reading with its source (a region's OSM polygons,
about 9 m cells, or the 0.05-degree ocean mask). A vantage's `shore_probe` makes probe-sweep judge it
(scripts/lib/shore-probe-check.js): wet, dry, no_false_wall, kept_cliff, shallow, no_seam, with ends
checked against coastline data (a coast the game can only see on the coarse mask must be declared,
with its source, or the vantage is MISCONFIGURED). Four vantages measure today's coasts:
coast-silverdale-waterfront, coast-silverdale-old-edge, coast-dover-cliffs, coast-norderney-beach
(their red results are in each vantage's `_red`). Rig-only switches `HUMANITY_SHORE_TAPER=0` and
`HUMANITY_REGION_DEM=0` rebuild the region masks without the v0.1153 taper or the DEM overlay, for the
red runs. THE TILE KEY: crates/humanity-terrain/src/map_tiles.rs (relay-safe): level for a depth,
ancestor tile by mask, tile containing a point, the nested height lattice, the great-circle clipper
with clip-edge flags, the 10^7-degree codec. THE CREDIT: the OpenStreetMap notice over the 3D view has
its own layer (src/gui/map_credit.rs), so it shows in the construction editor, the showroom and with
the HUD off, and only while a region is within draw range (`region_meshes::drawn_names`; it used to
stay on anywhere on Earth once a region had been built); LICENSES.md no longer files the region `.dem.bin` files under OSM; data/credits.ron gains
NOAA ETOPO 2022 and the AWS Terrain Tiles.
- Native: src/engine/shore_probe.rs, src/engine/ipc.rs (verb), crates/humanity-terrain/src/map_tiles.rs, src/gui/map_credit.rs (rung 1's `water_carve.rs` and `region_meshes.rs` were retired by rung 2, below)
- Rig: scripts/lib/shore-probe-check.js, scripts/probe-sweep.js, tests/visual/vantages.json; tests: scripts/tests/shore-probe-check.test.js, map_tiles_tests.rs, credits.rs `shipped_heights_and_maps_name_their_sources`

### Whole-Earth Maps, Rung 2: Home Packs, the Shore Band, the Nested Lattice (2026-11-09)
The second rung of docs/design/whole-earth-maps.md. THE PACKS: `data/maps/packs/*.hmpack` (HOSMPAK1,
crates/humanity-terrain/src/map_pack.rs), one per depth-6 terrain patch (about 110 km), every layer
cut into the level-6, -9 and -12 tiles by the same PatchId key: GEDTM30 land heights and ETOPO seabed
as the tiles' 64-segment nested lattices, ESA WorldCover classes, and OpenStreetMap water rings (the
sea closed tile by tile, clip edges flagged), ways and buildings, each layer with its source,
snapshot and licence and the ODbL/CC BY/Copernicus notices in the pack's own manifest. The two home
packs (f00-320230 and f00-320212: Silverdale straddles them, Seattle Center is in the second) ship
with the app; data/maps/places.ron names the places and their gates, data/maps/levels.ron the levels
and the shore band's numbers. THE BUILDER: our own Rust tool (crates/humanity-terrain/src/map_build/,
`just map-packs`): its own OSM PBF reader, tiled GeoTIFF reader and GEDTM30 decode (the SCALE trap
pinned on Rainier and Adams), each pack built twice and compared byte for byte, every chunk decoded,
every place's gates passed. THE GROUND: crates/humanity-terrain/src/map_ground.rs, applied inside
`drawn_elevation_at_depth` (the one formula): land from the lattice (a patch vertex IS a sample),
OSM's coastline deciding land from water exactly, the distance to the TRUE shoreline shaping a shore
band (a straight slope through the waterline at least one vertex spacing wide past the wet distance,
so even a 54 m triangle draws water 12 m out; the equilibrium beach profile into ETOPO's seabed;
lakes flat at the median of their shore), faded into the base only at an edge whose neighbour pack is
missing; decoded tiles resident while the selection's patches need them, all of it obeying the Dev
page's reuse switch; the built-over mask for trees and grass per level-12 tile. THE MESHER: every
patch's 16-segment vertices are now four rounds of the tree's own midpoint subdivision (the nested
lattice), and DrawnPatchSurface finds the drawn triangle by the same descent. THE STREETS:
src/engine/map_meshes.rs builds OSM districts (level-9 tiles whose nearest ground is within 15 km
of the camera, drawn within 25 km) on a worker, every vertex on the finest drawn ground; the Maps
Planet view cuts its places from the packs. A drawn vertex on a tile border is judged 5 cm inside
its tile (the rings' corners are rounded to OSM's integers), so the open sea has no ridges along
tile borders. Retired:
data/maps/regions (HOSMREG2, HOSDEM1), scripts/fetch-osm-region.mjs, scripts/fetch-region-dem.mjs,
water_carve.rs, region_meshes.rs, the AWS Terrain Tiles credit. Red-run switch:
`HUMANITY_SHORE_BAND=0`. Road beds and building pads came in rung 2b (below).
- Native: crates/humanity-terrain/src/{map_pack.rs, map_levels.rs, map_ground.rs, map_build/}, planet_chunks.rs (nested lattice, the formula), drawn_surface.rs, osm_region.rs (`region_from_pack`), src/engine/map_meshes.rs, src/engine/shore_probe.rs, src/gui/pages/maps/planet_view.rs
- Data: data/maps/packs/, data/maps/levels.ron, data/maps/places.ron; tests: map_ground_tests.rs (the waterfront and the old box edge at depths 13 and 20, tile-border vertices in the open Sound), map_pack_tests.rs, map_build's own, map_tiles_tests.rs `lattice_is_the_meshers_vertices`, drawn_surface_pack_tests.rs

### Whole-Earth Maps, Rung 2b: Road Beds, Building Pads, Full Detail in a Pack (2026-11-09)
The rung between 2 and 3 of docs/design/whole-earth-maps.md (as built: section 6.4; outcome in
section 13). ROAD BEDS: inside the one ground formula (crates/humanity-terrain/src/map_beds.rs, a
child of map_ground, before the shore band), each road piece's centreline profile (the land layer
every 2 m, averaged per class, held to the class's grade, pinned to the natural ground at both ends)
with a flat carriageway plus shoulder and 1 in 2 cut or fill back to natural; bridges, tunnels and
`layer` above 0 leave the ground alone. BUILDING PADS: the floor is the median of the land layer over
the footprint, held over it and a 1.5 m apron, then 1 in 2 back. Pinning each piece at its ends makes
a profile identical in every tile that reads it (the clip's crossing is the same point on both sides
of a tile border), so the pack format is unchanged. The coast wins within the shore band. A modifier
changes a patch only where wider than one vertex spacing, and never above depth 15. THE MESHER draws
each ribbon edge on its own ground plus a 4 cm decal offset (2 cm for a footway), every 6 m (4 m on service roads and footways), and
stands a building's floor on its pad with a plinth down to the natural ground: the 0.18 m and 0.12 m
lifts and the 2.5 m buried skirt are gone (kept only behind `HUMANITY_GROUND_BEDS=0`, the red run);
tunnels are hidden, bridges keep the draped ribbon until their deck. FULL DETAIL: an installed pack's
tile refines to patch depth 20 within 100 m of the camera with or without the tile tier
(ChunkParams::deep, levels.ron's `pack_detail`; measured: 2 to 8% more GPU time near Silverdale, where
the whole view cost 16 to 65%; the dev showcase keys `pack_depth` and `pack_within_m` compare settings
in one boot). THE GATE: src/engine/bed_probe.rs
(the `bed_probe` verb), scripts/lib/bed-probe-check.js (road_on_bed, building_on_pad), the vantages
silverdale-road-slope and silverdale-building-slope. Bench: examples/bench_map_patches.rs.
- Native: crates/humanity-terrain/src/{map_beds.rs, map_beds_tests.rs, map_ground.rs, map_levels.rs, osm_region.rs (`road_edge_radius`, `building_levels`, `MeshGround`), planet_chunks.rs (`DeepTiles`)}, src/engine/{map_meshes.rs (`DistrictGround`, `deep_tiles`), bed_probe.rs, ipc.rs}
- Data: data/maps/levels.ron's `beds` block; tests: map_beds_tests.rs (sloped streets flat, sloped footprints on their floor, a road across a tile border, coarse patches untouched, grades, the coast owning the waterfront street, each with a beds-off negative control), osm_region's mesher tests, scripts/tests/bed-probe-check.test.js

### The Sharp Converged Sky (v0.1165, phase 8)
The temporal cloud map is 2048^2 (edge-sharpness ceiling halved to
~0.11 deg/texel = 1.7 screen px; the v0.1161 ground-occlusion cull paid
for the 4x texels - pass measured 6.4 ms), and the MEDIUM quality tier
now arms and composites the same map instead of marching per-pixel at
full resolution (the quality-ladder inversion: Medium measured SLOWER
than High; its celestial pass dropped 21.5 to 7.0 ms). Orbit and
unarmed cases keep their existing paths.
- Native: src/renderer/cloud_temporal.rs (size), src/lib.rs (Medium gate), assets/shaders/pbr/40-clouds.wgsl (dispatch + map texel angle), 45-cloud-temporal.wgsl (jitter stratum), src/renderer/clouds.rs (size-angle lock)

### Clouds Move Like Weather (v0.1163, phase 7 stage 1)
Per-family winds replace the single solid-body drift (which moved every
family at every altitude at 127 m/s equatorial, 10-40x too fast for a
low deck). CloudRegime carries wind_lo/wind_hi per family (cirrus rides
the jet at 28-60 m/s, stratus ambles at 3-7); the carve and erosion
domains drift at the sample's own band height so tower tops outrun
their bases (wind-shear skew), and placement follows the family's base
wind (coherence: silhouettes never slide through interiors). Realistic
rates also make the temporal map's deep EMA sub-texel for standing
viewers - the motion fix and the smear fix are the same change.
- Native: assets/shaders/pbr/40-clouds.wgsl (CloudRegime winds, cloud_wind_omega, cloud_weather_adv), src/renderer/clouds.rs (mirror + regime_winds_follow_the_real_ladder)

### The Luminous Deck (v0.1162, phase 6)
The cloud lighting energy rework (fidelity findings 3/4/5/11): the
multi-scatter is the true Wrenninge/Schneider octave ladder (extinction,
energy, and phase-g each halve per octave) plus a two-stream diffusion
floor - conservative-scattering transmittance decays ALGEBRAICALLY, so a
thick overcast is luminous grey from below, never exponentially black.
Forward HG g raised 0.55 to 0.80 (droplet optics): backlit rims blaze
into real silver linings. Ambient is two-tone - sky-hued (from the
aerial sky colour, so dusk ambient warms and night darkens for free)
plus a warm ground bounce - giving warm-lit/blue-shadow chromatic
separation. Aerial perspective applies at the cloud's FIRST-HIT surface
and its opacity raises the fragment alpha, so far masses recede into
haze colour while keeping their silhouette.
- Native: assets/shaders/pbr/40-clouds.wgsl (scatter ladder, two-tone ambient, first-hit aerial), 90-fragment-main.wgsl (aerial_transmittance), src/renderer/clouds.rs (mirror + re-banded locks)

### The Band-Limited Sky (v0.1161, phase 5)
From the 5-agent realism audit (12 pixel-measured findings): both cloud
noise volumes carry variance-renormalized box-filter mip chains and
every march sample picks the mip matching its physical footprint (LOD
at all five volume tap sites + per-tap light-march LOD - distant clouds
read pre-averaged noise instead of aliasing). The temporal map now
accumulates PREMULTIPLIED colour: straight-alpha EMA darkened every
cloud by its own hit fraction twice and bilinear-dragged edges toward
black (the "grey gauze"; measured cores at alpha 0.32). The celestial
pass sun colour is the transmittance-tinted cur_sun (was a hardcoded
white since v0.639 - sunset now reddens clouds, terrain, water). Limb
fade gates to outside cameras (the horizon deck thickens, as real).
Octa-map rays that strike the planet before the slab are culled (61%
marched the ANTIPODAL slab through the Earth; pass cost measured down
to 1.9 ms) and out-of-disc texels skip.
- Native: src/renderer/cloud_noise.rs (mip_chain + renormalize), mod.rs (per-mip upload, tinted sun), assets/shaders/pbr/40-clouds.wgsl (phase 5 LOD block), 45-cloud-temporal.wgsl (premultiply, disc skip)
- Locks: wgsl_lod_offsets_match_the_tile_ladder, mip_chain_sizes_match_wgpu_and_preserve_the_mean

### The Converged Sky (v0.1160)
The v0.1159 adaptive EMA chased noise instead of averaging it (in a
noisy region the new sample ALWAYS disagrees with history, so the blend
stayed high exactly where convergence mattered - the operator: tiny
dots became big dots). Now a deep near-flat EMA (0.04, ~25-march
average per direction) with a whisper of catch-up: grain converges into
soft cumulus bodies; real change still lands within ~1.5 s.

### Clouds Stop Being Static (v0.1159, phase 4)
Temporal accumulation, Horizon/Nubis-class: a 1024x1024 direction-
indexed cloud map (Lambert azimuthal on the local up - no reprojection
matrix, no fold seams) re-marched each frame with the animated
golden-ratio jitter and EMA-blended (0.10 at rest, 0.6 on hard change).
The type-15 composite samples the map through the albedo slot - zero
bind-group-layout changes - and is NET FASTER than the direct march.
Active under/near the deck at High quality; the direct path froze its
jitter (animation without accumulation was the boiling static).
- Native: assets/shaders/pbr/45-cloud-temporal.wgsl,
  src/renderer/cloud_temporal.rs, pipeline.rs (octa PSO in hot-reload)

### The Physical Cloud Medium (v0.1158, phase 3)
The fidelity-expert six-finding rewrite: silhouette/density separation
(interior = full density, Nubis-style), physical per-family extinction
(cumulus 45/km, cirrus 1.2/km), a hard condensation base (band knee 3%),
convection-keyed towering, the 8 km cell-split tap (discrete 1-2 km
cumuli near the camera), aerial perspective at the cloud own depth, the
moire jitter fix, and the in-game weather owning the local sky (a
Cloudy/Rain HUD label now guarantees matching clouds). From below: a
field of discrete dark-based cumulus with sky gaps and a horizon depth
ramp. Fenced next: temporal reprojection (the grain unlock).
- Native: assets/shaders/pbr/40-clouds.wgsl, src/renderer/clouds.rs,
  src/lib.rs (weather floor), src/engine/ipc.rs (cloud_type pin)

### Clouds Read From Below (v0.1157, phase 2)
The from-below presence fix: extinction moved toward physical (2.6/km
High, 1.75/km Medium - phase 1 look-preserved the old value, which left
the short vertical under-deck path at tau under 1, the probe-bisected
invisible-deck failure). The deck now renders as real cloud from under
it and orbital decks go solid white like actual Blue Marble imagery.
Plus the cloud_type dev pin (params2.w = 2+tc) so cloud vantages
measure a KNOWN family.
- Native: assets/shaders/pbr/40-clouds.wgsl, src/engine/ipc.rs

### Physical Cloud Slab (v0.1156, phase 1)
The cloud deck now lives at REAL altitudes: per-planet cloud_base_km /
cloud_top_km in the RON (Earth 0.4-12 km - the old hardcoded fractions
put it at 25.5-76.5 km, a leftover of the deleted 4x terrain
exaggeration). A second per-material data vector (params2) carries the
slab + planet radius to the shader; the whole noise/extinction ladder is
metric now (km constants converted per invocation), the seven family
bands are re-authored to real altitude bands, Medium marches the same
physical slab (with its first rig vantage as the BUG-049 lock), and the
rig gained cloud_quality / cloud_cover showcase pins. Orbit look
verified with live MODIS. Phase 2 (from-below presence calibration on
the thin slab) is fenced in docs/design/clouds-depth.md.
- Native: crates/humanity-terrain/src/planet.rs (cloud_slab_scales), renderer pipeline
  params2, assets/shaders/pbr/40-clouds.wgsl, data/planets/earth.ron
- Dev: scripts/measure-cloud-depth.mjs, probe-sweep junction self-heal

### Tiled Lights Stay In Their Lane (v0.1155)
The other half of the night-glow report: with tiled lighting on, the
whole terrain lit up at night. Mechanism: the tile lists are built
once per frame from the lit interior pass, but the celestial/terrain
pass writes its camera uniform without lit_uniform, so its declared
light_count is 0 - the classic loop correctly gives terrain no point
lights, while the tiled path ignored light_count and smuggled the
interior lights onto the night terrain through the tile lists. Fix:
the tiled loop skips any index >= the pass declared light_count. A/B
locked by the silverdale-osm-night vantage, which now pins
lights_tiled ON: dark terrain, dim rain, and 15 -> 22 fps at that
vantage since terrain stopped evaluating phantom lights.
- Native: assets/shaders/pbr/90-fragment-main.wgsl (one guard)

### Night-Honest Rain (v0.1154)
Operator field report: the rain shader glows at night. The particle
billboard shader rendered every authored tint at full brightness
regardless of scene light (correct only in daylight). The particle
frame uniform now carries a scene-illumination scalar in its free pad
(Renderer::scene_illum: sun + fill luminance, clamped to a small
moon/ambient floor), and non-emissive particles (rain, snow, leaves,
dust) scale by it while emissive ones (sparks, embers) stay self-lit.
Night rain now reads as faint grey streaks. (Since 2026-12-22 the lamps near them
light them too, and the shader is particle_sprites.wgsl.) The wider night-glow
report is bisected to the tiled-lights setting (A/B proven, mechanism
hunt journaled) and stays open.
- Native: assets/shaders/particle_sprites.wgsl, src/renderer/mod.rs (scene_illum)

### Real Coastlines and Hills: Region DEM + Shore Taper (v0.1153)
Retired by whole-Earth maps rung 2 (2026-11-09): GEDTM30 in the packs and the shore band replaced the DEM and the taper.
Operator field report: the carved water edge was a sheer cliff and the
heightmap had no coastal gradients. Two-part fix. (1) SHORE TAPER: the
region mask now builds a distance-field beach profile (two chamfer
feature transforms): water reaches full carve depth only 90 m from
shore (0.7 m at the waterline), and land within 60 m of water blends
down toward its adjacent waterline (sea or lake, propagated per cell),
never raised. (2) REAL ELEVATION: scripts/fetch-region-dem.mjs pulls
public AWS Terrain Tiles (terrarium decode, minimal zero-dependency
PNG reader, ~13 m grid) into HOSDEM1 files beside each region;
inside coverage the drawn ground IS the survey data (edge-blended over
400 m; bathymetry spikes floored at -2 m since the carve owns
underwater), applied at the shared carve seam. The patches and the region
grids agreed from the start; the trees, the grass and the player's feet did
not until BUG-156 (2026-10-05): they stood on `DrawnPatchSurface`, whose copy
of the elevation formula had no carve, so beside the Dyes Inlet waterfront
trees hung about 37 m in the air and the player stood up to 40 m above the
drawn ground. The formula now lives in one function,
`planet_chunks::drawn_elevation_at_depth`, which all of them call. Locks: north-up orientation test +
shipped-file geography gates (Dyes Inlet <= 2 m, the SW ridge > 150 m:
an orientation flip would land the ridge in the inlet). Probe rig
hardened the same day: tree-kill + rig-path process sweep + EBUSY
retry (three zombie instances in one session).
- Native: crates/humanity-terrain/src/osm_region.rs (parse_dem/RegionDem), water_carve.rs (taper + dem_overlay), src/engine/region_meshes.rs (DEM load + lake levels)
- Generator: scripts/fetch-region-dem.mjs (HOSDEM1, 17 self-checks + geography gates)

### Vegetation Keeps Off the Streets (v0.1152)
The region mask gained a BUILT channel: building footprints filled,
road ribbons stroked at their real class width plus a 1.5 m curb strip,
never painted over water cells (a bridge keeps the carve beneath it).
All four vegetation streams gate on it in lockstep: the card bake, the
near-model mirror, and the far sheet reject candidates at bilinear
weight > 0.35 (canopy clearance), grass at > 0.6 (hugs the curb). The
gates take lat/lon in DEGREES directly (the streams generate candidates
as lat/lon; recomputing them from the dir halved in-region fps before
the A/B caught it) and a per-harvest disc pre-reject makes them free
outside any region. Probe-proven: Silverdale's streets and homes read
through the forest instead of under it, 29.8 fps vs the 30 fps ungated
baseline.
- Native: crates/humanity-terrain/src/water_carve.rs (CELL_BUILT + built_weight_at_deg + any_mask_in_disc), planet_chunks.rs, near_trees.rs, far_trees.rs, grass.rs

### Chat Live Strip + Streaming Revive (v0.1150)
The v0.855-0.857 broadcast pipeline (app-window capture, MJPEG over a
binary WebSocket: /ws/live/pub in-band-signed, /ws/live/sub/<name>,
GET /api/live directory) re-verified live (34 tests incl. the real-frame
e2e) and surfaced where the operator wanted it: a full-width EXPANDABLE
LIVE STRIP at the top of the Chat page. Collapsed: one row with your
on-air state and the server's live count. Expanded: Go Live / End Stream
/ Open Studio plus the live-now directory with one-click Watch. Fixes
the dead Chat Go Live (it never set broadcast_request, so it silently
broadcast nothing) and replaces four stale "rehearsal only" strings with
honest publisher-mirrored status (ON AIR viewers/kbps/dropped,
Connecting, or the verbatim error). Web /watch accepts ?u=<name> as an
alias of ?s=. Design + remaining increment work: docs/design/studio-watch.md.
**2026-11-23: the strip left the Chat page** (operator, on his phone: "the go live and open
studio buttons could be hidden in the studio page instead of also being in the chat page"): Go
Live, its status and the stream address are the Studio page's, the live-now directory is the Watch
page's, and the web chat's live-now list (web/chat/chat-live.js) went with it.
- Native: src/gui/pages/chat.rs (draw_live_strip), studio.rs, watch.rs (helpers shared)
- Web: web/pages/watch.html (?u= alias)

### Quests/Tasks Split (v0.1145)
Quests = gameplay (sim quests, auto-tracked, native-only). Tasks = real
life: the kanban plus the learn-by-doing tutorial chains, since 2026-10-30
as suggested cards at the top of the Todo column (see "Suggested cards on
the Tasks page"; until then a collapsible guide panel beside the board). Web
nav entry renamed Onboarding, then folded into Tasks on 2026-12-22; /quests redirects to /tasks.
- Native: src/gui/pages/quests.rs, tasks.rs (draw_suggestion). `onboarding.rs` (the chains' old
  drawing and loading) was removed 2026-10-30: the Tasks page reads the chains itself.

### Quests: the active card and the chain window (2026-10-30)
Operator: "when we click on that quest, I want it to like popup all the quests in the chain.
We'd want two modes." A quest under way is a card: "Quest 1 of the First Steps chain", its
name, "Step 2 of 8" over a meter with a segment per step, the step it is on as the card's focus
("Now", on a faint accent ground), and its rewards. Several under way sit side by side;
Available and Completed sit in a column beside them (stacked when narrow). A click on any quest
(under way, available or finished) opens its CHAIN: every quest joined to it by `prerequisite`,
top to bottom, quests needing the same one drawn as branches off it (finishing it starts them
all, so none locks another). Normal play shows only what the player has reached: the finished
steps and the current one, "6 more steps to discover", "More quests to discover"; the steps
ahead and the quests not unlocked are left out of the data itself (`Reveal::Learned`), not just
hidden. The Dev play mode with the cheats switch on (`cheats_active`) shows every quest and step,
the ones not reached dimmed. The chain is built only while its window is open on the Quests
page. The website has no quests of its own: its learn-by-doing guides are Tasks' suggested cards (2026-12-22).
- Native: src/gui/pages/quests.rs, src/gui/pages/quests/chain_window.rs, src/gui/quest_types.rs,
  crates/humanity-systems/src/quests/chain.rs (the view and its no-spoiler tests); lib.rs quest mirror
- Snapshots: quests, quests_branches, quests_chain_first_steps, quests_chain_branches, quests_chain_dev

### Market Directory (web mirror, v0.1143)
The web market page opens on a Directory section mirroring the native tab:
offerings browse (search + category filter), providers with storefront
filtering, detail modal with copyable provider key, same latest-revision +
TTL rules. CBOR decode via `decodeCanonicalCbor`, since BUG-517 (2026-12-13) the website's one
strict decoder (a payload not exactly the canonical encoding of what it holds is not read), and the
amounts decimal text (`dirDecimal`), never floats; encoder untouched, byte-lock proven by
`scripts/group-object-kat.mjs`.
- Web: `web/pages/market-app.js`, `web/pages/market.html`, `web/shared/canonical-cbor.js`

### Crafting (the recipe book; a page of its own until 2026-12-19)
Recipe browsing and crafting UI, the Avatar page's Crafting column since 2026-12-19 (see
Inventory Page). A hand craft takes its inputs from the
backpack first, then home storage, then the tanks for tap water, wherever the
player is aboard with their own home on the ship (BUG-147, 2026-10-04): the
Ingredients card shows each input's split ("3 in backpack + 40 in home
storage / needs 45") and says plainly what is short. What the backpack cannot
take of the result goes to home storage with its grade; the rover, truck and
Nova still roll out as vehicles. On a planet, in open space and as a guest on
a shared ship, only the backpack counts, and the column says why.
- Native: `src/gui/pages/crafting.rs`, `crates/humanity-systems/src/crafting/home_store.rs`
  (`HomeStore`, `Draw`), `src/engine/built_uses.rs` (`home_storage_here`)

### Trades on Play's Market (the Trade page until 2026-11-27, the Market's until 2026-12-20)
P2P trading, on Play's Market since 2026-12-20 (see P2P Trading: both people confirm). Since v0.1433.0
a trade moves real items: an offer line names an item you carry (by name or id), Confirm waits until
you carry the whole offer, and when the trade completes each player's game hands over its side, with
the item's wear and grade (`market_trades::settle_completed`). The web page's offers are text and do
not move.
- Native: `src/gui/pages/market_trades.rs`, types in `src/gui/trade_types.rs`

### Studio Page
Content creation / streaming rehearsal tools: scenes, sources, resolution/bitrate/FPS,
chat overlay. Real mic-level meter (v0.658, `crate::net::voice::mic_level()` -- reads
0 unless a mic test or live voice session is actually capturing, matching the page's
"rehearsal only, no real transport yet" honesty fix from v0.652.0). First-ever adoption
of the built-but-previously-unused help_modal system (4 topics: scenes/sources, stream
settings, chat overlay, program/preview) -- see the Help Modal entry below.
OBS-style Program/Preview split (v0.664): clicking a scene stages it into PREVIEW only;
a "Cut to Program" transition button deliberately pushes it live. Source editing always
targets the preview working set while PROGRAM renders a frozen snapshot from the last
cut, so a streamer can rearrange safely mid-broadcast. Center canvas is two panes side
by side (Program left / Preview right) when wide, one pane + toggle when narrow. Scene
list marks PGM/PRE. State + transitions live in `GuiState.studio` (`StudioState::
select_preview_scene` / `cut_to_program`, unit-tested; persists across page switches).
Headless snapshot: `just snapshot studio`.
- Native: `src/gui/pages/studio.rs`

### Clip Maker (movie mode)
Films the game for social media (v0.1435.0). `just clips` boots the release build in
the background rig, flies to each shot in `scripts/clips.json` (a planet vantage or a
place aboard the home, with weather, sea state and hour), and records it in the engine's
movie mode: every frame advances time by exactly 1/fps and goes straight into ffmpeg, so
the video is smooth however slowly frames render, and the animation clock the water,
clouds and wind read is slid to match. Camera motions: hold, an eased pan, a keyframed
dolly through the home, and an exponential drop from orbit toward the ground. Each shot
comes out as 1920x1080, 1080x1920 (a centre crop for now), a still and the full-size
master, with a clips.md of suggested first lines, in Videos\HumanityOS clips.
- Native: `src/engine/movie.rs` (`debug/record_request.json`), `src/renderer/capture.rs`
  (`capture_current_frame_rgba`)
- Script + shots: `scripts/make-clips.js`, `scripts/clips.json`

### Mission Page
The Mission Dashboard and the server's live numbers (the Civilization page's, folded in; the module
`civilization.rs` was deleted 2026-12-17). See Mission, under Web Tools and Utilities.
- Native: `src/gui/pages/mission.rs`

### Calculator Page
Calculator in native UI. Two modes since 2026-11-13: Arithmetic (the keypad and history) and
Pulleys (below). Since 2026-12-22 a whole sum is typed and shown, then worked out in the order taught at
school (brackets, powers, times and divide, plus and minus: 2 + 3 * 4 is 14), with twelve functions
(sin cos tan in degrees, log ln sqrt, pow, pi e, n!, ^ and %). A past sum goes back on the display with a
click, and DEL after an answer gives the sum back to change.
- Native: `src/gui/pages/calculator.rs`; the sums: `src/gui/pages/calculator/sums.rs`, the same rules as
  the website's, both held to `tests/fixtures/calculator_sums.txt`; snapshot `just snapshot calculator`

### Pulleys: the block-and-tackle designer (native, rung 1, 2026-11-13)
The Calculator page's Pulleys mode (docs/design/pulleys.md). Give it the load, the lift height,
who pulls (one person, four people, a truck's winch, a ship's winch, the hangar hoist), the rope
(manila, 6x19 wire) and the sheave bearings (plain, bronze, roller); it searches about 2,800
plans of up to four tackles stacked block on block and picks the one with the fewest stages, then
the fewest sheaves, then the least rope pulled. It shows each tackle's parts, sheaves, rope and
sheave diameters and block length, the real and ideal advantage, the pull, the rope pulled (ideal
advantage x lift), the time, the rope and block masses, the trade in words, advice when a geared
hoist, more hands or a winch's first-layer rule matters, and a schematic drawn from the same
numbers. Realistic mode: friction compounding per sheave (Crosby's published ratios within 2
percent), the blocks' and rope's own weight, and a rope over its working load limit refused with
the numbers; Simplified mode: the ideal machine. Every block dimension (sheave, pin, side plates,
partitions, shackle, mass) is derived from the rope and the load, with a mesh (boxes, lathed
sheaves and pins, parallel-transported rope and shackle tubes) and collision boxes and capsules from
the same numbers, built once per configuration under the reuse switch. No web mirror yet (rung 2).
- Model: `crates/humanity-systems/src/pulley/` (`tackle.rs` the physics and `recommend`,
  `geometry.rs` the sizing, mesh, collision and `ShapeStore`, `data.rs` the rows, `tests.rs`)
- Data: `data/pulleys/pulleys.ron` (pullers, ropes, bearings, block rules, geared hoists, each with
  its source); finding `docs/reference/findings/2026-11-13-pulleys-and-rigging.md`
- Native: `src/gui/pages/calculator/pulleys.rs`; snapshot `just snapshot calculator_pulleys`
- Library: "Force, Levers and Mechanical Advantage" (`docs/user/skills/`) describes it
- World choice (2026-11-13): beside the load, Earth, the Moon, Mars, Pluto and the other planet files
  (`data/planets/*.ron`, each its own gravity) and the ship's habitat rim (its spin: 4 pi^2 r / T^2
  from `data/closed_loop/mothership.ron`, about 9.79 m/s^2); the load weighs by the world chosen
  (`pulley::data::worlds`). Lighter pullers (an older adult, a child) are not added: no readable
  primary source gives a sustained pull by age (finding `2026-11-13-pulling-force-by-age.md`); every
  puller row cites its finding or says it is a design value (a test holds it)

### Calendar Page
The month and the chosen day's events in native UI, MY OWN EVENTS since 2026-12-10 (organisations rung 3a): Add,
Edit (the card fills the form) and Delete (asks first) with Place, Repeat (until a day), Remind me, colour and
details; repeats stepped on the reader's own calendar (monthly on the 31st skips shorter months, yearly on 29
February skips other years). Kept per identity in `<data folder>/calendar/<name>.mine`, sealed under
`hum/calendar-mine/v1`; a file that does not open is set aside, never written over; locked, the page says my
events open with the identity. The old `personal.json` calendar part is gone (no migration; the notes left it on 2026-12-17, "Notes Page").
On a phone the month and the day stack.
**Between my own devices (organisations rung 3b, 2026-12-14):** each change to my own events (save, delete) is
marked unsent in the sealed file and goes, on the next frame, as a note to myself `[[hum:cal:v1]]` to my own
mailbox on every server I am connected to (`src/engine/calendar_notes.rs` `pump`; what waits goes on the next
member list, `flush`); a note from my other device is merged in, never stored or shown as a message
(`screens_dm` in `ingest_dm` and `bg_screen`), and one from anyone else is dropped unread. Only the events travel:
the ticks, the reminder choices and what rang stay on this device. The page says so in one line under the alerts,
with the 30 days a mailbox keeps mail.
**Organisations' events (rung 3d, 2026-12-10):** the same in native UI: the ticks above the month (kept in the
sealed file, `hidden`), each card naming its calendar, an organisation's read-only for anyone without
`calendar.edit` and with Edit and Cancel event (asked first) or Put it back on for an organiser, each signed as an
`event` entry through the Organisations page's `sign` and queued for every member and my own mailbox, and the
form's Calendar choice. An organisation's page has a Coming up card (its next three events, a called-off one
struck through) whose "Open in the Calendar" opens that day with the organisation ticked on. THE MONTH IS WORKED
OUT ONCE A FRAME (`calendar_month::build`): every shown event borrowed, expanded once over the grid's 42 days,
each day counted in one pass, the zone read per year by `FrameZone` (Windows' offset is an OS call, 1.4 us) and
its last span remembered for the frame; 1,000 weekly events in 0.40 ms in a release build (median of 200 frames,
2026-12-11; 1.11 ms before the span was remembered), the test holding a debug build to 10 ms and the zone to 60
asks, nothing kept between frames.
**Answers (organisations rung 3e, 2026-12-13):** an organisation's event card (not called off) shows Going,
Maybe and Can't go for that occurrence, mine as the chosen button, the members' counts and Who answered,
unfolding into each member's line (`calendar_orgs::card_answers`, `answer`, `who_lines`; read fresh each
frame, nothing kept); answering keeps it in the sealed `.answers` file and queues it for every member.
**Reminders (organisations rung 3f, 2026-12-14):** my own events with a reminder, and an organisation's events
whose occurrence I answered Going or Maybe to, ring at the time chosen; an organisation's card has a Remind me row
under its answers (No reminder and each choice; kept on this device only, in the sealed `.mine` file as
`org_remind`; until one is picked, `org_remind_default` in `data/calendar/event_form.json`, an hour). The look
runs once a minute from the notice pump (`src/engine/reminders.rs`, every frame's `engine::notify_act::pump`, so the
tray's hidden tick too), whichever page is open; a reminder is a notice of kind `event_reminder`, scope `device`
(only Mute everything and quiet hours stop it; its sound in Settings > Notifications > Sounds; a click opens the
Calendar on that day). Each occurrence rings once: what rang is kept in the `.mine` file (`rang`, forgotten a day
after it started), so a restart does not ring it again; one quiet hours held back rings when they end, while still
due. No frame goes to any server. The rules: `crates/humanity-protocol/src/calendar_remind.rs`.
- Native: `src/gui/pages/calendar.rs` (+ `calendar_tests.rs`), `src/gui/calendar_mine.rs` (+ `calendar_mine_tests.rs`; rung 3b's `note_texts`, `parse_note`, `unsent`), `src/engine/calendar_notes.rs` (+ `calendar_notes_tests.rs`: rung 3b's sending and arrival rule), `src/gui/calendar_month.rs` (+ `calendar_month_tests.rs`: `FrameZone`, `build`, the budget), `src/gui/calendar_orgs.rs` (+ `calendar_orgs_tests.rs`: `calendars`, `sources`, `sign_event`, `set_cancelled`, `coming_up`, `open_day`), `src/gui/pages/orgs_coming_up.rs` (the Coming up card), `src/engine/reminders.rs` (+ `reminders_tests.rs`: rung 3f's look)
- Rules: `crates/humanity-protocol/src/calendar.rs` (the one event record, its limits, repeats and merge; since
  rung 3d also the ONE set of event rules both records use: `Fields`, `Rules` `MINE`/`ORG`, `shape_problem`,
  `limit_problem`; an organisation's three differences kept as rules: a timed event needs an end, its colour may
  be any case, its repeat may not stop before it starts)

### Notes Page
Notes/journal in native UI. Kept on this device encrypted per identity since 2026-12-17 (BUG-533): one file per identity,
`<data folder>/notes/<name>.notes`, sealed under `hum/notes/v1`; a file that does not open is set aside, never written
over; locked, the page says the notes open with the identity. Before that they sat in plain text in `personal.json`,
which is no longer read (no migration). A new note takes the id after the highest kept one (BUG-532).
- Native: `src/gui/pages/notes.rs`, `src/gui/notes_store.rs`

### The data/ browser (the HumanityOS folder place of the Files page since 2026-10-19)
The developer's browser and editor for `data/` was its own Files page (Platform > Files) until
2026-10-19, when it became the Files page's "HumanityOS folder" place (see "Files Page, formerly the
Media Page"), starting one folder up so assets/ and mods/ show too. Dev tooling: kept, nothing lost.
A Library guide in `data/library/` opens in the Library from there (2026-10-20, "Open in the Library").
- Native: `src/gui/pages/files/app_folder.rs`
- Web: `web/pages/files-folder.js`, the place "The server's data folder" (the server's data/ through `/api/data-files`, signed POSTs for the server's admins only since BUG-206), a place of `/files` shown to admins alone

### Resources Page (retired)
Resources directory in native UI; `src/gui/pages/resources.rs` (removed) went on 2026-06-11, and its
links live in the Tools page's catalog, `data/external/catalog.json`.

### Bugs Page
Report a problem to the server you are on (title, description, severity, category) and read what it
holds. A report carries the version, and who sent it and from where, which only that server's admins and
moderators can read (BUG-280). One holding your recovery phrase is not sent.
- Native: `src/gui/pages/bugs.rs`
- Web: `web/pages/bugs.html`, `bugs-app.js`: the same page in the app's look since 2026-12-21, with a
  vote on each report and choices that narrow the list (the website's own)

### Send my log (native, desktop and phone, 2026-12-03; the run before and the crash record, 2026-12-05)
A person sends a cleaned copy of the app's own logs (the logs folder, `src/log_files.rs`; on Android
inside the app's folder) to someone who is helping them, from inside the app, with no cable and no
terminal. Before this the only way to get a phone's log was a USB cable and Android's developer tools.
- What can go, each a box with its size and how much of it goes: "Since you opened the app"
  (`game.log`, on), "The time before this one" (`game.prev.log`, on when it is there) and "Crash record"
  (the end of `game-crash.log`, on when it holds any). Each start moves the last run's `game.log` to
  `game.prev.log` (one generation, replaced at the next start) before it begins a new one, so after a
  crash and a relaunch the crashed run, its panic at its end, goes without the person having to know
  to choose it. Until 2026-12-05 every start emptied `game.log` and `game-crash.log` was never sent, so the
  log of a crash was gone by the time the app was open to send it.
- Sent as ONE file: a first line saying what it is, then each chosen part under a line of = signs
  naming it and its file (`===== Crash record (game-crash.log) =====`), with a line where its earlier lines
  were left out. 256 KB at most in all, the crash record at most 64 KB of it; the parts share the room
  (a short part leaves the rest to the others), each scrubbed first and then cut at the start of a
  line, so the copy never passes the cap.
- Where: one block, "Send my log", at the top of Settings > Data and on the Bugs page under the
  report form. Its button opens a panel in place: what the log is in plain words, the parts to tick,
  how big the copy is, "Look at it first" (the exact text that will be sent), "Read the logs again",
  and "Send to..." (the person's direct-message conversations; choose one, then "Send the log to
  NAME").
- Every part is scrubbed on the device before it leaves, the crash record included
  (`send_log/scrub.rs`, a pure function): `token=` and
  `ticket=` values, what follows "Bearer", a passphrase / password / PIN / Authorization / Cookie to
  the end of its line, any other named secret's value (`upload_token`, `api_key`, `secret`,
  `private_key`, `seed`, `credential`), eight or more BIP39 words in a row, the person's folder name
  in a path, network card addresses, IPv4 and IPv6 addresses (a placeholder; loopback stays),
  random-looking text of 20 characters or more (base64, base58, a UUID), and any run of 13 or more
  hex characters, cut to its first 12 (the most of a public key the copy shows).
- The copy is made when the panel opens, when a part is ticked or unticked, and on "Read the logs
  again", and that very text is both shown and sent; the send is also held to the recovery-phrase
  guard on the text (the person's own phrase).
- Sent as a file, `humanityos-logs-<date>.txt`, through the chat's attach path (`attach_send.rs`
  `send_bytes_to_dm`): encrypted on the device, uploaded as ciphertext, its marker sealed inside the
  direct message, like any file sent there. The conversation opens once it is on its way.
- Tests: `send_log/scrub_tests.rs` (a line per kind of secret, none survives; what a helper needs is
  kept), `send_log/tests.rs` (each chosen part under its own line, the crash record scrubbed, the
  cap held with long logs, the room shared), `log_files.rs` (a start keeps the last run and only
  the last), `chat/attach_send_tests.rs` `bytes_for_a_dm_go_sealed_under_their_name`, and the phone
  sweep's held scene `send_log_panel`.
- Native: `src/gui/pages/send_log.rs`, `src/gui/pages/send_log/scrub.rs`, `src/log_files.rs` (the
  file names, the folder, the move to `game.prev.log` at each start, and since 2026-12-15 the logger and
  the panic hook themselves, `init`, which lib.rs `init_logging` calls; the base service writes
  base.log, base.prev.log and base-crash.log through the same `init`)
- Web: none, on purpose. The website has no log files (a browser tab writes none, and its console
  is the browser's own), so there is nothing there to send.

### Give something you made (Donate page, native, 2026-12-11, rebuilt 2026-12-12)
A person gives HumanityOS a program, a picture, a sound, a translation or a fix from inside the app, with
no GitHub account; the people who look after HumanityOS review it without running it and log it under
the name its maker chose. Rebuilt on 2026-12-12 for people new to computers (it was "Offer your work to
the project" on the Bugs page). Design: `docs/design/contributions.md`; legal finding:
`docs/reference/findings/2026-12-11-contributions-outside-pull-requests.md`.
- **Giving:** a section on the Donate page, after the ways to give money: who it goes to and Start, then
  five numbered steps (1. a file or a folder, chosen or dropped on the window; 2. what it is called and
  what it does; 3. the name to show: mine, another, or none; 4. four short promises and "I agree"; 5.
  "Send it to NAME", with "Still needed: ..." until every step is done). A folder is packed by the app
  into `<folder>.tar.gz`, leaving out build leftovers and files that often hold passwords
  (`data/contributions.json` `leave_out`) and links, each named back. It goes to the person
  `data/contributions.json` `send_to` names (no conversation needed first), sealed to their key card
  checked against that key, through the chat's sealed file path exactly as it is; the BLAKE3 is taken on
  the upload worker over the bytes then encrypted, and the marker carries `"given": {agreed, title,
  about, name, blake3}` (`give-v1`) beside the key, inside the signed DM. It finishes on any page (a
  poll every frame) and waits up to 30 s for the receiver's key card. Never to a public room.
- **Reaching the receiver:** a gift's `dm_put` carries `"gift": true`; the relay lets it through only
  to someone its own `data/contributions.json` names, unless they take messages from nobody, at a
  stranger's knock; the receiver's app keeps it from Requests only when it is a gift and its owner is a
  listed receiver.
- **Receiving:** under the file's card, "Given to HumanityOS: TITLE", the name to show, the promise and
  their words; Save writes `<file>.given.json` beside the file (what was given, the giver's checked key
  and name, when it was sent).
- **Reviewing:** `just intake <file>` (scripts/intake-contribution.js) reads zip, tar and tar.gz itself,
  never runs anything, refuses an archive with any entry outside its folder or over the caps, leaves
  out links, checks the BLAKE3 and agreement, and writes `.intake/<id>/` (git-ignored) with INTAKE.md:
  binaries, scripts and build hooks, dependencies, licences, possible secrets, web addresses.
- **Logging:** `just intake --accept .intake/<id> --commits <sha>` (or `--accept-pr` for work sent
  through GitHub) appends to `data/contributions.json`, refusing an unchecked gift; the People page
  shows the log on both apps as "People who built it" (Settings > Credits until 2026-12-19). The log holds only the title, the chosen name, how (app or
  github) and on what terms it came in, the fingerprint, the days, the commits and the release: no key,
  no address.
- Native: `src/gui/pages/give_made.rs`, `src/gui/pages/give_pack.rs`, `src/net/dm_pq.rs` (`Given`,
  `GIVE_AGREEMENT`, `build_given_marker`, `file_marker_given`), `src/gui/pages/chat/attach_send.rs`
  (`give_job`, `start_give`, `send_dm_to`), `src/gui/pages/chat/attach_view.rs` (`GivenFrom`,
  `draw_given`, `given_note_path`), `src/gui/drop_files.rs` (`register_with_folders`),
  `src/engine/reach.rs` (`takes_gifts`), `src/relay/handlers/reach.rs` (`DmAsk::Gift`,
  `gift_receivers`), `src/gui/pages/people/credits.rs`, `crates/humanity-core/src/credits.rs`
  (`Contribution`, `GiveSetup`, `load_give_setup`)
- Tests: `src/gui/pages/give_made_tests.rs`, `give_pack.rs`'s tests, `src/gui/pages/chat/attach_give_tests.rs`,
  `drop_files_tests.rs`, `engine/reach.rs` and `relay/handlers/msg_handlers_reach_tests.rs` (the gift
  lane), `relay_wire_tests.rs`, the tests in `people/credits.rs` and `credits.rs`, `people_tests.rs`,
  `scripts/tests/intake-contribution.test.js`
- Web: the Donate page has a card saying it is in the desktop app, with the download link (rung 2 is
  sending from the website). The website's chat sends a file in a DM encrypted the same way, but
  without the note. The website's People page shows the log (`people-app.js`, from
  `/data/contributions.json`; `scripts/tests/people-web.test.js`).

### Donate Page
Donation page. As of v0.659 native fetches the CONNECTED server's real funding info
(GET /api/server-info `funding.addresses` + `goal_usd`/`goal_label`) on connect --
previously only the web client did this and native's list stayed empty unless a
self-hosting operator hand-typed addresses into Settings. Server-fetched funding
lives in `donate_addresses_server` (never persisted, so it can't clobber the
operator's local Settings list), is cleared/discarded whenever the connected server
changes (money-routing data: server A's addresses must never display as server B's
-- `GuiState::apply_server_funding` + tests), and the old hardcoded fake
"$350 / $1000" progress bar is replaced by a card showing the server's REAL goal
only when one exists. Preference order on the page: server list > local Settings
list (the two single-address Settings fields for Solana and Bitcoin that stood
beside it were removed on 2026-12-15; the list takes any network). Since 2026-10-04 the page
leads with the giving routes (`data/donate/routes.json`, see "Donation Page"
above), and the old fallback that offered an address derived from the VIEWER'S
OWN key as the place to send money is gone.
- Native: `src/gui/pages/donate.rs` (`build_tip_sources`), `src/gui/mod.rs` (`ServerInfo.funding`, `DonateAddress::from_funding_json`, `GuiState::apply_server_funding`), `src/lib.rs` (connect-time fetch in the `peer_list` handler + per-frame drain)

---

## Game Engine

### Three-Mode Camera
First-person, third-person, orbit/free with smooth transitions.
- Native: `src/renderer/camera.rs`

### wgpu Renderer
PBR-lite rendering with depth buffer, materials, instanced rendering.
- Native: `src/renderer/mod.rs`, `src/renderer/pipeline.rs`

### Startup: the clouds compile in the background (v0.1517.0)
The two pipelines that bake the volumetric cloud march (the cloud shell's transparent PSO and the near-field screen march) were the two slowest compiles of the twenty, and the boot waited for them alone. They now compile on a background thread started beside the other eighteen, one step above normal priority, and are installed on the first frame after they finish (`Pipeline::poll_clouds`, called from the frame loop). Until then the frame draws no clouds: `transparent_for(Cloud)` and `cloud_screen_pipeline()` answer `None`, the draw loops skip the cloud shell, and the near-field cloud passes and the composite do not run. A shader hot reload still builds them inline (the A/B rig captures on its log line) and supersedes a background build still running (`renderer::deferred_build`, tested both ways round, seen red). No cache: nothing is kept between boots.
- Measured on `scripts/boot-timing.js`, 3 boots per arm on the same quiet machine the same day (2026-10-19, i7-8700K + RTX 4070, DX12/DXC): to playable median 13.3 s for the v0.1516.0 archive (12.9 to 13.4), 8.7 s with this (8.6 to 8.9); `pipeline_new` 8.3 s to 2.9 s. The clouds compile in 8.3 s and land a median 2.2 s after playable on an autopilot entry that skips the menu; the boot timer reports them as BACKGROUND spans (`cloud_psos_compile`, `clouds_ready_after_open`), never as part of the time to playable. `[Pipelines] clouds ready after N s, in the background` in game.log says when.
- `scripts/probe-sweep.js` waits for that line before its first capture.
- Every PSO compile runs on a thread with a 64 MiB stack (a reservation), and none on the main thread. An exe with no `dxcompiler.dll` + `dxil.dll` beside it compiles with FXC, and FXC overflows its thread stack on the Cloud Transparent PSO about 8.4 minutes in whatever the size (64 MiB and 1 GiB both, 2026-10-18), which aborts the process; so an FXC run builds everything else (the world in about 3 minutes) and leaves the clouds OFF, saying so once in game.log. `HUMANITY_FXC_CLOUDS=1` tries the cloud pair under FXC anyway (dev knob).
- Native: `src/renderer/pipeline.rs` (`CloudPsos`, `spawn_cloud_build`, `poll_clouds`), `src/renderer/deferred_build.rs`, `src/renderer/celestial.rs`, `src/renderer/scene_draw.rs`, `crates/humanity-core/src/boot_timing.rs` (background spans)

### Startup: the planet surfaces are prebuilt at boot (v0.1517.0)
Reading `data/planets/*.ron`, loading or synthesizing each elevation grid, loading each colour grid and baking each surface texture (about 1.2 s) used to run on world entry. It is CPU work on files, so a boot thread does it beside the star-sky prebuild (`net_route::bake_planet_defs`), and the first world entry only installs the result and uploads the textures (`install_planet_defs`, about 60 ms). A planet RON hot reload before world entry drops the prebuild so a stale one is never installed; later entries and hot reloads bake on the main thread as before (`reload_planet_defs`). Measured the same day as the cloud entry above, 3 boots: `planet_defs_bake` 1.22 s to 0.62 s on an autopilot entry that skips the menu (it waits out the rest of the 1.29 s prebuild, reported as the BACKGROUND span `planet_defs_prebuild`), and to playable 8.7 s to 8.4 s (8.3 to 8.6). With anyone on the menu for over a second, the wait is gone.
- Native: `src/engine/net_route.rs` (`bake_planet_defs`, `install_planet_defs`, `reload_planet_defs`), `src/engine/world_load.rs`, `src/engine/state.rs` (`planet_defs_preload_rx`), `src/lib.rs` (the boot thread)

### Room GI: per-room irradiance probes (rung 1, 2026-09-27)
Indirect light inside the ship. Each detected room gets its own lattice of DDGI irradiance probes (Majercik et al., JCGT 2019), about 1 m apart, updated on the GPU every frame: 64 rotated rays per probe traced against the room's own box, each hit lit by that room's lights with exactly the fragment loop's attenuation, by the sun where it comes in through a glass roof, and by the previous frame's probes for every further bounce. A fragment reads only its own room's probes (DDGI's 8-probe sample with backface weights), so one room's lamp never leaks through a wall into the next. Before this the whole indirect term indoors was a 0.005 floor: at `25b-mushroom-racks` a wall no lamp faced read sRGB 4 beside a floor of 146; it now reads 46 (wall/floor 0.17 before the tone map, where interreflection predicts 0.24 to 0.31 for a 10 x 10 x 3 m room), and the shelf undersides at `25c-oyster-rack-close` go from 2 to 76. Screens and clear panes keep the old floor; the fruiting tents' frosted film, which does reflect diffusely, reads its room's probes (2026-11-13). Cost at `great-room-face-6` about 0.6 ms (update 0.21, sampling about 0.4). Storage is DDGI's format (8x8 octahedral irradiance plus 16x16 depth moments per probe in one atlas), so rung 2 (tracing each room's contents, with DDGI's visibility test switched on per room) changes only the intersection. Dev switches `showcase {"room_gi":"0"}` (A/B, the old floor) and `{"room_gi_vis":"1"}` (force the visibility test on); GPU timer `gpu.room_probes`.
- Native: `src/renderer/room_probes.rs` (layout, math, CPU twin + tests), `src/renderer/room_probes_gpu.rs` (atlas, room table, compute update), `src/engine/room_gi.rs` (rooms to probe boxes from `data/blueprints/wall_materials.ron`), `assets/shaders/pbr/85-room-gi.wgsl` (the sample, behind the `HAS_ROOM_GI` feature switch in `frag_tail`), `assets/shaders/room_probes_update.wgsl`
- **Bounced light detail (2026-10-20):** Settings > Graphics > Light and sky picks how finely the probes are laid out, live, no restart: Low, Medium, High (the default, the design's 1 m and 32,768 probes) and Ultra, each shown with its probe cap and its video memory (the cap x 3,392 bytes, about 27 to 212 MB). The frame's work is the same at every level. The page names the graphics card and its own memory (read from its driver's install record on Windows) and warns when a level would take more than a twentieth of it. The levels are data (`data/gui/bounced_light_detail.json`); the setting persists (`bounced_light_detail` in config.json); dev request `showcase {"bounced_light_detail":"low"}`. Native: `src/renderer/bounced_light_detail.rs` (the levels, their memory and words, the card's memory), `room_probes_gpu.rs` (`RoomGi::set_budget`, the atlas resize), `room_probes.rs` (`ProbeBudget`, `lattice_for`), `engine/room_gi.rs` (applies it each frame), `gui/pages/settings/graphics.rs` (`draw_bounced_light_detail`). Design: `docs/design/room-gi.md`.
- Rigs: `node scripts/photograph-home.js --ab room_gi`; vantages `25c-oyster-rack-close` (home) and `great-room-face-6-room-gi-off` (probe sweep)
- Design: `docs/design/room-gi.md` (destination, rung 1 as built, measured, limits, next)

### Shadows from room lights, people and furniture (rung 1, 2026-11-10)
Before this the room lights cast no shadows at all and the near world (the homes, furniture, every person's body) was never drawn into the sun's shadow map, which only the celestial list fills (measured from the rendered pixels: the design doc, section 1). One depth ATLAS a frame, drawn before the celestial pass: the room lights that matter most where you look (brightness times the light each puts at the eye and 2, 4 and 8 m ahead of it, up to a budget: 8 on Full, 4 on Simplified) each get six cube faces (a spot light one view), sized by rank and packed largest first in Morton order; a face with nothing in it, or that nothing in view can look up, gets no tile. Each lamp's shadow reaches only as far as its light stays above a twentieth of its value a metre away (5.2 m for the homestead's 15 m panels), fading out over the last fifth, so a lamp's shadow work stays in the room it lights. Plain opaque casters draw through a FAST PATH (2026-11-11): sorted by mesh, one instanced draw a run with each caster's matrix as an instance attribute, which (with one upload for every view's camera) cut the CPU cost of the ground hall's shadows from 3.4 ms to about 1.7 to 2.0 ms (1.0 in the mess hall); what sways or cuts out keeps the classic path. Measured costs, and the scene pass's share that is paid even at Off until rung 1b: the design doc's section 10. The NEAR SUN VIEW, an orthographic tile around you along the sun that lights the scene (the hull-frame sun aboard), shades the sunlight through a glass roof and outdoors on a planet, multiplied into every sun term after the far map, so the terrain under you and the floor under a chair both get it. Every opaque caster: structure, furniture and model packs, the compute-skinned near bodies (a bounding sphere per mesh, `Mesh::bounds`), card hair and cluster cards through `fs_shadow`, the middle tier and the first-person body's UNFOLDED twin through two skinned shadow PSOs (your shadow keeps the head the eye camera's copy folds away). A surface that gives off light (a lamp's bulb, a screen) never casts. 16 bilinear comparisons on a Vogel disk (Full) or 4 (Simplified), normal-offset bias in world units. Line lights (strips) are not shadowed yet (rung 3). Nothing is kept across frames except which lamps were shadowed (a 1.3x preference against flicker), which obeys the reuse switch.
- Native: `src/renderer/local_shadows.rs` (levels, light choice, views, packing, culling, table, the pass), group 0 bindings 8-10 (`pipeline::camera_bind_group`), `assets/shaders/pbr/00-bindings-vertex.wgsl` (`shadow_atlas_view`, `local_light_visibility`, `near_sun_visibility`) and the light loop in `80-fragment-shared.wgsl`, behind the feature switch `HAS_SHADOW_ATLAS` (surface, vegetation, terrain); `renderer/skinning.rs` (`skin_shadow_only`, `draw_skinned_shadow`); `engine/animation.rs` (the first-person twin).
- Settings > Graphics > Light and sky > **Room light shadows** (Off, Simplified, Full; levels in `data/gui/shadow_levels.json`): each level's lamps, face size, near-sun texel and video memory worked out beside it, the measured cost (`gpu.shadow_local`, `gpu.shadow_near`, `cpu.shadow_local`, `cpu.shadow_near`, `vram.shadow_atlas`), the card's memory against the level, and how many lamps cast shadows this frame. Sun shadows also switches the near sun view.
- Rung 1b (2026-11-12): Off is free (while the level is Off the surface, vegetation and terrain PSOs are twins with the atlas lookups compiled out, `pipeline::ATLAS_TWINS`, built in the background when the level crosses Off; the Settings line says "Off costs nothing in the scene pass", or that the shading is still rebuilding), and a caster is drawn into a lamp's face only if its shadow can reach the view (the shadow-caster cull, `local_shadows::shadow_reaches_view`). `scripts/home-shadow-metrics.mjs --gate` judges the shelves and the hut by the light they keep with and without the shadows.
- GPU-driven casters (2026-11-13): the plain casters' meshes copied once into one arena (`renderer/shadow_gpu.rs`, `ArenaBook`, keyed by the serial `add_mesh` and `replace_mesh` give each mesh, behind the reuse switch), a compute cull (`assets/shaders/shadow_cull.wgsl`: the same rule as `local_shadows::face_keeps` / `sun_keeps`) writing each face's indirect draws, and ONE `multi_draw_indexed_indirect_count` per face. Devices without multi-draw indirect, its count variant or a first instance in indirect draws keep the per-draw loop, and Settings > Graphics says so under Room light shadows, naming what the card lacks. Since 2026-11-14 the draws are DRAW SETS (`shadow_gpu::DrawSet`: one pipeline over one vertex source, one command a set a face): plain surfaces, card-hair cutouts per material (`assets/shaders/shadow_atlas_cutout.wgsl`, `fs_shadow`'s type 26 test written again) and the see-through sheets (into the transmittance atlas through shadow_transmit's own pipeline), from the arena or from a compute-skinned body's own buffers (the vertices the main view draws, skinned this frame; never an arena copy), and the caster upload writes only the casters that changed (`changed_runs`, everything with the reuse switch off). Since rung 4 (2026-11-14) the swaying plants (types 19 to 22: photoscanned leaves, procedural plants, cluster cards, baked bark) are sway sets of their own (`assets/shaders/shadow_atlas_sway.wgsl`: vs_main's `wind_displace` copied verbatim and held equal to it by `the_sway_sets_wind_is_vs_mains`, fed the per-draw loop's own wind and clock; fs_shadow's LOD dither and type 19 and 21 cuts), and the middle-tier bodies and the first-person twin are compute-skinned once a frame into a shadow pool (`renderer/shadow_pool.rs`; `skinning.wgsl` gained an output base and a no-motion-target flag; a body's regions are ranges of one index buffer) and drawn as plain and card-hair sets. The sprite tree cards and grass stay on the per-draw loop.
- Partial casters (2026-11-13): glass and the tents' frosted film cast faint, tinted shadows. A transmittance atlas beside the depth atlas (`renderer/shadow_transmit.rs`, `assets/shaders/shadow_transmit.wgsl`; the same faces and tiles at half the texels, Rgba16Float, group 0 binding 11) holds what the sheets in front let through (multiplied) and how far from the light the nearest is (Min), read in `shadow_atlas_view` (`shadow_transmit_at`, four texels each tested on its own) and coloured into the light loop and the sun term (`g_shadow_tint`). The film passes its `light_transmittance` (0.8 face-on, `data/garden/grow_media.ron`), less at a slant, counted where the light enters the cover; glass (any see-through pane of the procedural types: the home's roof and windows are type 1) its Fresnel (0.92 face-on) on both faces, tinted by its opacity; the see-through list joins the casters as `CasterList::SeeThrough`, whose sheets alone cast. The near sun tile too. Sheets stay on the per-draw loop (`gpu.shadow_partial`); the transmittance atlas is 32 MB at Full and 8 MB at Simplified, counted in the level's memory and said on its own line under Room light shadows. Showcase `partial_shadows` "0" is the red twin.
- Showcase: `local_shadows` ("0", a level id, "auto"), `near_levels` ("0", "auto"), `fp_shadow_twin` ("0" drops the first-person twin), `shadow_fast` ("0" draws every caster the classic way), `shadow_gpu` ("0" sends every plain caster's draw from the processor, the GPU-driven path's red twin), `shadow_gpu_more` ("0" puts the skinned bodies, the card hair and the sheets back on the per-draw loop, the 2026-11-14 rung's red twin), `shadow_gpu_sway` ("0" puts the swaying plants back on the per-draw loop) and `shadow_gpu_crowd` ("0" puts the middle tier back on it; rung 4's red twins), `shadow_cull` ("0" draws every caster in a face, no shadow-caster cull), `atlas_code` ("1" keeps the lookups compiled in at Off); vantages `shadow-racks-night` (the picture gate: one lamp over the racks), `shadow-hall-chair-night`, `shadow-racks-noon`, `shadow-planet-third`, `shadow-fp-racks-noon` and their `-off` red twins; scored by `node scripts/shadow-metrics.mjs`.
- Design: `docs/design/local-light-shadows.md` (what cast what before, the 2030 plan, budgets, rungs, rung 1 measured)

### Environment regions (plumbing, 2026-09-21)
Positioned, sized environmental effects that every consumer reads the same way, instead of each one scavenging a spare lane in a uniform. A region carries a planet-fixed direction, a great-circle angular radius, a kind, an intensity and a soft edge; influence at a point is a smooth falloff in angle from the region centre. Uncapped storage buffer of 48-byte records at group 0 binding 4, the same shape v0.782 gave scene lights at binding 1, so adding a new kind of effect costs a row in a data file rather than a hunt for a free float. Kinds are data (`data/environment/region_kinds.ron`: storm, rain, snow, cloudy, fog, wildfire, sandstorm, each with a default radius in km, an edge softness, an altitude band and its cloud floor/placement weights); radii are stored in km and converted to an angle per body, so the same table works on a moon. The CPU falloff and the WGSL one are a locked twin, pinned by a test that reads the shipped shader text and checks the struct field order and the binding number.
THE RULE it exists to enforce: an environmental effect's weight at a point is a function of THAT POINT, never of the camera. BUG-080 was a weather term faded by camera altitude.
- Native: `src/renderer/env_regions.rs`, `assets/shaders/pbr/00-bindings-vertex.wgsl`, layout in `src/renderer/pipeline.rs`, upload `Renderer::set_env_regions`
- Data: `data/environment/region_kinds.ron`
- Design: `docs/design/environment-fields.md` (includes the inventory of what else should be regional: wind, temperature, humidity, fog, pressure, snow cover, outbreaks, pollution, aurora, light pollution, ocean currents)
NOT YET CONSUMED: the buffer is built, bound and uploadable, and nothing reads it yet. Increment 2 feeds `disasters.rs` (which already stores position/radius/intensity and is read by nothing) through it; increment 3 moves the weather condition onto it and deletes the altitude ramp that causes BUG-080.

### Aurora (2026-09-21)
Auroral ovals around both poles, drawn as real emission inside the air rather than as a decal on a sphere. Two environment regions of band 2, one per pole, carrying the oval geometry in their payload: inner and outer ring angle (the real oval sits 20 to 25 degrees from the pole) and the emitting altitude band. The atmosphere fragment solves the view ray against that layer and integrates along the crossing, so limb brightening falls out for free: a bright arc where the view grazes the layer, a faint glow looking straight down, from one emissivity. Gated to ground in darkness with a soft terminator edge, coloured 557.7 nm green low down fading to 630 nm red at the top, with broad folds and finer vertical rays that lean with height. Intensity is the region's, so solar activity has somewhere to live.
It is the SECOND consumer of the environment region buffer and was the test of whether that mechanism generalises: an aurora shares nothing with a storm except having a place and a size, and it needed no new uniform channel and no new binding.
Since 2026-09-27 it is drawn by its own FULLSCREEN ADDITIVE EMISSION PASS rather than inside the atmosphere shell (PRIORITIES 1b): after the cloud composite for a camera above the emitting layer's floor, so the 12 km deck no longer paints over emission that sits 99 to 190 km above it, and before the transparent list for a camera below the floor, so an overcast sky covers it from the ground. Rays are analytic and clipped at the planet and the scene depth; the layer's top is data, no longer capped by the shell mesh; and the aurora is visible from the ground and from aircraft for the first time (it was invisible below 99 km). Dev switch `showcase {"aurora":"0"}` for A/B, GPU timer `gpu.aurora`.
- Native: `assets/shaders/pbr/30-atmosphere.wgsl` (`aurora_emission`), `assets/shaders/pbr/95-emission-pass.wgsl` (`fs_emission_pass`), `src/renderer/emission_pass.rs` (placement + marker), regions emitted in `src/engine/frame_shells.rs`
- Measure: `scripts/aurora-gate.js` (green-excess, and the linear light the aurora delivers against an aurora-OFF twin)
- Data: `data/environment/region_kinds.ron` kind `aurora` (ring angles, altitude band, size, softness)
- Fixtures: `aurora-polar-1500` (close over the night-side oval) and `aurora-orbit-5000` (the whole oval on the dark limb); the deck gate `aurora-over-land` / `aurora-over-water` with their clouds-off and `-dark` (aurora-off) twins; from below, `aurora-under-deck` / `aurora-under-clear` and `aurora-ground-horizon`
- Design: `docs/design/environment-fields.md`

### Environment Layer 1: each world's climate (2026-09-27)
The base field under all weather: the air temperature, air pressure and prevailing wind at any place and date on a world, a pure function of the direction from the body centre, the altitude, the share of land around the place and the time of year. Temperature is North, Cahalan and Coakley's energy-balance form (a P2 profile plus a seasonal term that flips between hemispheres) with separate land and sea seasons per hemisphere; pressure and the lapse are the 1976 US Standard Atmosphere's two lowest layers, started from the place's own sea-level temperature; the wind is the zonal-mean 10 m wind (trades, westerlies, Antarctic easterlies, and their seasonal shift) as a 16-term sine series. Earth's numbers are fitted to the NCEP/NCAR Reanalysis 1 1991-2020 means by a checked-in script; Mars carries its NASA fact sheet column; a world without a row keeps the generic body model. The weather is now a DEVIATION on top of it: the at-player temperature, pressure and wind the body heat model reads come from Layer 1 where the player stands, so the equator, a mountain and the pole feel different air. Implemented twice, f64 for the simulation and f32 WGSL for the renderer, and a test RUNS the shader functions on the CPU (a naga-IR interpreter) over about 2,000 places and dates against the Rust copy. No GPU caller yet: cloud advection is the first.
- Native: `crates/humanity-systems/src/env_layer1.rs` (model; tests in `env_layer1_tests.rs`), `assets/shaders/pbr/00-bindings-vertex.wgsl` (`EnvClimate`, `env_l1_*`), `crates/humanity-systems/src/weather.rs` (`air_at_player`, the at-player export), `src/engine/survival_env.rs` (feeds the body heat model), `src/engine/frame_lock.rs` (direction + land share), `src/renderer/shader_loader/wgsl_eval.rs` (the test-only WGSL interpreter, reusable for any pure shader twin)
- Data: `data/environment/climate.ron` (one row per world, sources beside every number); `node scripts/climate-fit.js` reproduces Earth's row
- Design: `docs/design/environment-fields.md`, "Layer 1 as built"
### In-world screens (rungs 1 and 2, 2026-09-16)
Any native egui tool page (inventory, tasks, chat, library, the MJPEG Watch page, ...) renders onto a flat display placed in the 3D world, and the player can look at it, click it, scroll it and type into it. It is the real page function drawn against the real `GuiState` (the wall inventory IS the player's inventory), under a second egui context per screen so scroll and open states are per screen. The scene samples the page's texture directly through a type-24 emitter material (no readback, no copy; sun and shadow do not darken a display, aerial haze still applies). Input: the camera look ray while the cursor is grabbed, the cursor ray while it is free, 3.5 m reach, click consumption (the game's own click skips a frame a screen took), keyboard focus on the last-clicked screen while its page wants text, Escape releases. Data: a `screen` block on a machine def (`page`, `px`, `face`, `bezel_m`, `brightness`) plus a per-instance `screen_page`; two `wall_screen` instances ship in the common room. Dev IPC: `debug/screen_request.json` (hover / click / scroll / text / snapshot through the same event API) and `debug/screen_done.json`. Every plain tool page now goes through ONE dispatch table shared by the main UI and the screens. Design doc: `docs/design/in-world-screens.md`.
- Native: `src/gui/dispatch.rs`, `src/gui/screen_surface.rs`, `src/engine/screens.rs`, `src/engine/ipc.rs` (`poll_screen_request`), `src/renderer/materials.rs` (`MATERIAL_TYPE_SCREEN`, `add_material_with_albedo_view`, `update_material_albedo_pixels`), `assets/shaders/pbr/90-fragment-main.wgsl` (type 24), `crates/humanity-ship/src/machines.rs` (`ScreenDef`)
- Web: none by design. The screens are surfaces inside the 3D world the native renderer draws; the website has no world to place them in.
- Data: `data/machines/home.ron`, `data/machines/home_solo.ron` ("Displays" category: `wall_screen`, `desk_monitor`)

### Live feeds and in-game cameras on screens (in-world screens rung 3, 2026-09-16)
Two more things a wall screen can show, both chosen from the data file alone. `watch:<stream id>` shows the relay's MJPEG live stream (the stream id is the publisher's registered name, lower case): each screen owns its OWN `LiveViewer`, started on its first frame against the configured server and dropped with the surface, so two walls on one stream get every frame instead of splitting them; frames are letterboxed into the surface's own size (never stretched), a status page covers "connecting" and "stream offline" with the relay's reason, and an ended stream is retried every 15 s. `camera:<instance id>` shows the game world from a placed CAMERA POST: a machine def with `camera: Some((yaw, pitch, fov))` (the instance's rotation adds to the yaw), resolved to a lens pose on every placement rebuild and move. The world is rendered straight into the screen's surface (created in the scene's format) through `render_view_onto`, the sky + scene passes refactored out of the hi-res screenshot so both share one function; at most one camera renders per frame and each at most 10 times a second (starvation-order round-robin), sky and scene passes only (no planet/cloud pass: its temporal history belongs to the player's camera). Ships as `camera_post` in both home catalogs, `camera_post_1` in the garden looking down the tower rows, and two great-room wall screens (`wall_screen_3` = the garden camera, in the screens den; `wall_screen_4` = `watch:shaostoul`, the television). The dev IPC done file now carries the provider's status fields (`connected`/`frames`, `renders`/`live`/`error`). Design doc: `docs/design/in-world-screens.md`, "Live and camera sources".
- Native: `src/engine/screens/live.rs` (`LiveProvider`, `letterbox_rect`, `letterbox_into`), `src/engine/screens/camera.rs` (`CameraProvider`, `pick_due`, `camera_from_pose`, `EngineWorld`), `src/gui/screen_surface.rs` (`WorldRender`, `WorldRenderState`, `surface_format`, `new_with_format`), `src/engine/screens.rs` (`camera_posts_from`, the scheduler in `frame_surfaces`), `src/engine/ipc.rs` (`render_view_onto`, `ViewPasses`, the status merge), `crates/humanity-ship/src/machines.rs` (`MachineDef.camera`, `CameraPose`, `PlacedMachine::camera_pose`)
- Web: none by design (the screens live in the 3D world the native renderer draws).
- Data: `data/machines/home.ron`, `data/machines/home_solo.ron` (`camera_post`)

### A live screen names its own wall, and a test publisher to prove it (2026-09-18)
`live::live_status(server, stream, last_error)` is one pure decision returning both the words and whether to connect, so a `watch:` screen with no server set says "No server set" and where to set one and opens NO socket (it used to compose a host-less URL and retry "No host name in the URL" forever, which the operator photographed in the screens den), a name nobody is publishing says "Stream offline / No one is streaming as ... Trying again shortly.", and a real socket failure keeps its reason; the case is chosen on `net::live_viewer::EndReason` rather than by matching English. Two defects the new rig caught and fixed: a stopped publisher left every viewer hanging on a dead broadcast channel (teardown now sends a zero-length sentinel frame and `viewer_loop` closes on it), and a memoized status page could not be searched by the dev IPC's `find` (it now runs when `core.find_pending()`). `scripts/live-publish.js` publishes a moving test pattern to a LOCAL relay (it refuses a non-loopback server without `--allow-remote`), authenticating exactly as the native publisher does and claiming its stream name through the ordinary identify challenge; `scripts/verify-live-screen.js` starts its own relay, publishes, and proves the wall live (99.4% of pixels changed in a second against a 0.00% static control), then proves both messages, with the no-socket claim read out of the log rather than taken on trust.
- Native: `src/engine/screens/live.rs` (`live_status`, `LiveStatus`, `LastError`, `server_has_host`), `src/net/live_viewer.rs` (`EndReason`), `src/relay/live.rs` (`END_OF_STREAM`)
- Scripts: `scripts/live-publish.js`, `scripts/verify-live-screen.js`
- Web: none by design (the screens live in the 3D world the native renderer draws).
- Docs: `docs/design/in-world-screens.md` ("What the wall says when it cannot show a stream", "The live-screen rig")

### Aim assist, screens of any size, build-mode handles and each screen's cog (in-world screens, 2026-11-06)
The operator's ask: a proximity click for in-game screen buttons with a line from the crosshair, screens of any width and height (a 100" 16:9 or a 200" 32:9 TV), edge handles and a move area in build mode, and a cog for each screen's settings. AIM ASSIST: while looking near a screen, the nearest clickable widget within a cone of the crosshair (3 degrees by default, Settings > Controls, on by default) is outlined in the accent colour, a thin line runs to it from the crosshair, and a click goes to it. The widgets are egui's own record of the screen's last pass (sensing a click and taking focus, so selectable text is not offered; enabled; not clipped away; on top at its centre), measured as ANGLES from the look ray so a small button on a far screen is as easy as a big one near by; a ray just off the picture still reaches a widget at its edge; hysteresis (keep while within 1.25 x the cone, switch only below 0.7 x the current angle) stops the choice flickering between neighbours; a held press moves the pointer only by the ray's movement so a click stays a click. A screen's reach grows with its diagonal (3.5 m floor, 1.75 m per metre so the shipped 79-inch wall screen keeps 3.5 m, 25 m cap). ANY SIZE: a placed screen keeps its picture size in metres (`screen_size_m`, beside `screen_source`, written only when set); the body is the picture plus the bezel, and the surface keeps the def's pixel height with the width from the aspect (32:9 is 2560 x 720) under a 1920 x 1080-pixel cap. BUILD MODE: on the screen under the cursor or selected, an edge drag resizes (the opposite edge stays), a corner keeps the aspect (Shift frees it), the middle slides it along its own wall, the grid snap steps 5 cm, and the cog near the top-right corner opens the screen's panel: size presets and width/height, and what it shows (always a HumanityOS page, or always a camera post). A page surface is resized in place and keeps its scroll state; a stream's or clip's surface is made anew at the final shape when the handle is let go. FULL VIEWS ON THE WALL: a page on a wall screen is laid out for that screen's own size and shape, and a full view it opens (a chat video's Full window, the picture viewer, the 3D view) opens on that screen, drawn by its own run and closed there; the picture viewer's and the 3D view's state is per screen (swapped like the textures), so nothing a wall opens lands on the app screen (the 3D view shows its plain "needs the app's graphics" words on a wall until the surfaces get the viewer's GPU pieces). A CONTROL ROOM (one fixed screen per page, all live) was built as the next rung on 2026-11-27: the Bedroom command center, below.
- Native: `src/engine/screens/aim.rs` (`targets`, `pick`, `plane_px`, `reach_m`, `Shown`, `PressHold`, `draw_overlay`), `src/engine/screens/edit.rs` (`handle_at`, `Frame`, `ScreenGrab`, `drag`, `write_drag`, `try_pick`, `apply_drag`, `draw_handles`), `src/gui/screen_tuning.rs`, `src/engine/screens.rs` (`Screens::aim_at`, `follow_placements`, the in-place resize in `sync_screens`), `src/gui/pages/screen_settings.rs` (the cog's panel), `src/gui/screen_surface.rs` (`draw_screen_full_views`, the per-screen `image_viewer_url` and `chat_model_view`), `src/gui/pages/chat/inline_video.rs` (Full window on a wall), `src/gui/pages/settings.rs` (Settings > Controls), `crates/humanity-ship/src/machines.rs` (`MachineInstance.screen_size_m`, `screen_px_for_shape`, `body_size_for_display`, `display_size_of`)
- Data: `data/gui/screens.json` (the aim assist's cone, hysteresis and reach; the size limits, grid, handle band and presets)
- Web: none by design (the screens live in the 3D world the native renderer draws).
- Docs: `docs/design/in-world-screens.md` ("Aim assist, any size, and each screen's own settings": the whole feature and its rungs; rungs 3 to 5, rules, live channels through the embedded-browser host and neighbour snapping, are designed, not built)

### The Bedroom command center: screen walls, every page screen live, the Ship status page (in-world screens rung 3, the control room, 2026-11-27)
**Since 2026-12-18 the Ship status page is Your home's power, water and air widgets** ("The ship's status in Your home", below the dashboard's entry), and the walls show Your home in its place; what follows is the entry as built.
The operator, 2026-11-21: "We can treat the bedroom as the battlestation/command center for one player. So, we can setup multiple TVs to cover all the game menu pages." SCREEN WALLS: one `screen_walls` entry in a home's machine file expands at load into ordinary placed screens, one per page (`<id_prefix>_<page>`, the first cell at `origin`, columns along `along`, rows down, the top row filled first, each picture `size_m` with the def's bezel); every cell has the cog, the build editor's handles and its own saved size, because the first edit to a cell turns its wall into ordinary instances with the same ids, places, sizes and pages (`detach_array_member`, as for an array cell). A page named twice in the file's walls, or one an ordinary screen in the same room already shows, is refused with a warning (logged at load; its cell left empty so the others keep their places); an unknown page id shows the screens' "No source named" notice. THE BEDROOM: nine 87-inch cells (1.92 x 1.08 m pictures, 1280 x 720 surfaces): Inventory, Crafting, Quests, Maps, Ship status and Home in two rows on the south wall (clear of the door), Chat, Tasks and Calendar in one row over the bed on the west wall, with the Profile screen beside the mirror kept as it was (it shows the part of Profile last chosen, on the main screen or on the wall, one choice: `the_profile_wall_screen_follows_the_profile_part`); in both of the Homestead's households (home.ron, home_solo.ron); the chair and coffee table moved back from the south wall to face it. EVERY PAGE SCREEN LIVE: every page screen in view within 40 m joins the turns (`framed_in_view`; before, only the nearest four of any kind were framed, so a fifth page screen froze), still one page draw a frame (N screens each at fps / N, the hovered one every frame), the screens with a provider (video, camera, web) keeping the nearest-four cap; the Dev page's "turn off all reuse" switch draws every page screen in view every frame. SHIP STATUS: a new page (Play row of the top menu, and a bedroom cell) with the home's power, water and air as cards, each with its state in words and colour, read from the same GuiState mirrors as the HUD's power line and the dev MCP's `game_home_state`; it says so when no world is running, and on a phone, which has no 3D world yet, it shows the 3D world's notice instead (what it needs, what works instead; 2026-11-28, BUG-419). The ship's reactor, atm and kWh on it are marked glossary words.
- Native: `crates/humanity-ship/src/machines/screen_walls.rs` (`ScreenWall`, `expand`, `cell_id`, `cell_offset`), `crates/humanity-ship/src/machines.rs` (`MachineHome::screen_walls`, `HouseholdMachines::screen_walls`, `all_instances`, `detach_array_member`, `screen_wall_problems`), `src/engine/screens.rs` (`framed_in_view`, `frame_surfaces`), `src/gui/pages/ship_status.rs` (removed), `src/gui/dispatch.rs` (page id `ship_status`)
- Data: `data/machines/home.ron` and `home_solo.ron` (`screen_walls`), `data/gui/navigation.json` (the Play row's Ship status), `data/i18n/en.json` (`ship_status.*`)
- Tests: `crates/humanity-ship/src/machines/screen_walls_tests.rs`, `src/engine/screens.rs` (`twelve_page_screens_in_view_are_each_redrawn_within_twelve_frames`), `src/engine/screens/control_room_tests.rs` (the shipped walls name real pages and overlap nothing; in `just validate-data`), `src/gui/pages/ship_status_tests.rs` (removed)
- Web: none by design (the screens live in the 3D world; the Ship status page is game state, and no game runs in a browser).
- Docs: `docs/design/in-world-screens.md` section 6 and "The rungs" item 3, `docs/design/home-grid.md` section 17.4 (the screens' decisions)

### Cloud dev panel (F10) with data-driven test markers (v0.1289)
Live cloud-renderer switches (every probe-rig pin: caches, step economy, bisect channels, resolution). `data/gui/dev_tests.json` names the rows the operator is being asked to test; the panel lists them at the top and paints a red TEST tag beside each named row, re-read live while the panel is open, so the chat and the panel name the same switch.
Since 2026-09-05 the panel is a LEFT SIDEBAR (resizable egui SidePanel, default 420 px) whose whole body scrolls with an always-visible bar, with a slim collapse tab on its right edge (painted arrow, `icons::paint_arrow_left/right`). F10 opens it expanded and FREES the cursor for as long as it is expanded (the held-Alt rule made sticky: `GuiState::cloud_dev_sidebar_expanded` feeds `reconcile_cursor` and the mouse-look gate in `lib.rs`), so no key needs holding to scroll or click; F10 again, or the tab, closes/collapses it and the cursor returns to whatever the game would have (grabbed in first person). Collapsed = only the tab remains at the screen edge, and only while the cursor is free (menu page, Alt held): with the cursor grabbed the tab is not drawn at all, because the hidden cursor drifts to the window edge on a long turn and a click target there would eat the next fire click; F10 expands a collapsed sidebar in that state. The tab also carries a painted close cross (closes the sidebar outright, same as F10 on an expanded one), so the panel can be closed from the UI as well as the key. Slider rows show their value as a plain label rather than egui's click-to-type box (a focused number box makes egui swallow every key event, which would freeze WASD mid-flight), so nothing on the panel can take keyboard focus. The collapsed flag and the cursor mirror (`GuiState.shell.cursor_free`, written only by `reconcile_cursor`) are session-only, like every switch on the panel.
**Keys and the Escape ordering (2026-09-18).** F10 on a closed or collapsed sidebar opens it expanded; F10 on an expanded one closes it (`engine::input::toggle_cloud_dev_panel`). Escape closes an EXPANDED sidebar FIRST and does nothing else that press (`engine::input::escape_closes_cloud_dev`, called at the top of the Escape ordering in lib.rs, ahead of the in-world modal gate, the help-panel unpin and the menu cascade: the topmost thing on screen is what Escape means, and the sidebar never takes the keyboard so closing it interrupts no typing); with the sidebar closed or collapsed, Escape keeps its usual meaning (help panel, then the menu). The cursor re-grabs through `reconcile_cursor` either way. Both rules are pure `GuiState` functions shared by the key, the unit tests (`engine::input::tests`) and the dev IPC below.
**Clickable under the HUD (BUG-076, 2026-09-18).** The sidebar took no input in the world from the day it became a SidePanel: the HUD's full-screen Area allocated a `Sense::hover` rect in the Middle order, and egui's hit test stops at the first widget that covers the search area whatever its sense, so every widget in the Background-order panel under it was dropped. The HUD no longer allocates any rect (it only paints). Pinned headlessly by `cloud_dev::tests::a_sidebar_checkbox_click_flips_its_flag_under_the_hud` (the HUD and the sidebar drawn in one frame, a checkbox located by its text and clicked), proven red before the fix.
- Native: `src/gui/pages/cloud_dev.rs` (`dev_tests`, `test_mark`, `collapse_tab`, `draw_body`, the headless click tests), `src/engine/input.rs` (`toggle_cloud_dev_panel`, `escape_closes_cloud_dev`, `cursor_want_free`, `cloud_dev_flag`), `src/gui/pages/hud.rs` (no full-screen rect), `src/gui/ui_snapshots.rs` (`snapshot_cloud_dev`, `snapshot_cloud_dev_collapsed`), `src/lib.rs` (F10 + Escape call sites, `reconcile_cursor`)
- Web: none, by design. This is native-only renderer diagnostics (it drives wgpu cloud-march flags on the local GPU); the website has no renderer to diagnose, so there is nothing to mirror.
- Data: `data/gui/dev_tests.json`

### Main-UI dev IPC: `debug/ui_request.json` (2026-09-18)
Permanent dev tooling, the sibling of the in-world screens' `debug/screen_request.json` for the MAIN egui context: a rig can press the F10 sidebar's keys and click its widgets without a human at the keyboard, and read back what the cursor authority and egui think happened. Drop `{"action": "f10" | "escape" | "state" | "pointer_move" | "click" | "find", "pos": [x, y], "text": "...", "flag": "<name>"}` while the game runs. `find` answers where a drawn text is on the main frame (`found`, `text`, `matches`, `rect_px`, `pos_px` = the centre, ready to be a `click`'s `pos`) through the same `find_text_in_shapes` rule the screens use (exact, then prefix, then substring; clipped text skipped), scanned from that frame's shapes in lib.rs before tessellation, so a rig clicks a named toggle instead of guessing a pixel. `f10` and `escape` call the SAME functions the keys run (`engine::input`), so what they prove is the rule, not the winit layer between the key and the rule (that layer is covered by the headless harness and the operator's own key). `pointer_move` and `click` push `egui::Event::PointerMoved` / `PointerButton` into the main context's pending input, so egui's own hit-testing runs on the real panel; a click is move, press, release on three consecutive frames. `pos` is in window pixels (screenshot coordinates), converted with the live pixels-per-point. `flag` names any `GuiState` `cloud_dev_*` field (or `show_cloud_dev_panel` / `cloud_dev_collapsed`) and is reported before and after; an unknown name or a missing `pos` fails at once. Every request is consumed, and `debug/ui_request_done.json` answers after the frame the last event landed in, with: `ok`, `action`, `cursor_free` (winit side), `gui_cursor_free` (the GuiState mirror), `cursor_want_free` (what `reconcile_cursor` wants; the one to read in a background rig, where the window is never touched and `background_no_cursor` is true), `cloud_dev_sidebar_expanded`, `show_cloud_dev_panel`, `cloud_dev_collapsed`, `active_page`, `world_loaded`, egui's `wants_pointer_input` and `is_pointer_over_area`, `flag` / `flag_before` / `flag_after`, `pos_px` / `pos_points` / `pixels_per_point`, and `closed` for `escape`.
- Native: `src/engine/ipc.rs` (`UiIpc`, `poll_ui_request`, `ui_request_scan_shapes`, `complete_ui_request`), `src/engine/input.rs` (the rules and `cloud_dev_flag`), `src/lib.rs` (the update-phase poll beside `poll_screen_request`; the shape scan between `egui_ctx.run` and tessellation; the completion after the post-present `reconcile_cursor`)
- Web: none (a native dev rig).
- Docs: `docs/dev/performance-profiling.md` (the debug file protocol table), `docs/design/in-world-screens.md` (cross-reference from the screens IPC)
- Only in a developer's sandbox (2026-12-12, BUG-524): this and every other dropped dev request file is run only by a game whose launcher set `HUMANITY_DEV_IPC=1` and whose files are a sandbox (every rig, `just launch-bg`); a person's own game ignores them (`src/engine/ipc_gate.rs`, `docs/design/dev-ipc.md` "Who may drop files").

### Temporal anti-aliasing (renderer roadmap rung 1a, 2026-11-13)
Before this the 3D world had no anti-aliasing at all: every edge stair-stepped and everything thinner than a pixel (hair, grass, leaves, railings, highlights) shimmered as it moved. Each frame is now drawn a fraction of a pixel to one side (a Halton 2,3 sequence of eight, added in clip space after the view-projection), every opaque pass writes where each surface was on the last frame into a motion target beside the colour, and a resolve after the transparent pass blends the frame into a history fetched through that motion (closest-depth motion, five-tap Catmull-Rom fetch, variance clip in YCoCg) and sharpens the result back into the scene target (contrast-adaptive, after AMD's published CAS idea). The overlay, the lines and the particles draw after it, unjittered. On by default (the operator's answer of 2026-11-12), at native resolution.
- Native: `src/renderer/taa.rs` (jitter, the CPU twin of the motion, the floating origin's `frame_delta`, the per-object `MotionBook`, the resolve), `assets/shaders/taa.wgsl` (resolve and sharpen), `assets/shaders/pbr/00-bindings-vertex.wgsl` (`taa_jitter`, `taa_motion`, `FragOut`/`frag_out`, `wind_displace` evaluated at both clocks, the water at both clocks), `skinning_vs.wgsl`, `renderer/scene_draw.rs` (`colour_uniform`, the motion attachments), `renderer/celestial.rs`, `renderer/view_depth.rs` (the off-screen views' motion target), `engine/planet_build.rs` (`note_body` feeds the floating origin)
- What writes motion: the camera (each pass with its own previous view-projection), the floating origin (the celestial pass through the locked body's placement, so a planet turning under you does not streak; the scene pass through the home's offset), wind-moved vegetation (classes 19 to 23, the wind at the previous clock), the ocean (its displacement at the previous clock), objects that moved (last frame's model of every mesh drawn once a frame) and the bodies' poses (a previous palette of each person's rows from the last frame, by key: the near tier skins a last-frame copy bound at vertex slot 2, the middle tier skins by it in `vs_skinned`). The sky sentinel (motion w = 0) reprojects by the camera's turn alone. The responsive mask (motion z) lowers the history under blended surfaces (glass, water, atmosphere, the cloud shell). Geometric specular anti-aliasing (the GGX lobe widened by the normal's screen-space change) rides Temporal.
- Measured (2026-11-13, same boot, medians, RTX 4070 at 2560 x 1387): `gpu.taa` 0.25 to 0.28 ms on the ground hall, the crowd, a planet horizon and a hair close-up; history 54 MiB.
- Settings > Graphics > Image > **Anti-aliasing** (Off, Temporal) with what each changes, the history's video memory at this window's size against the card's, and why DLSS, XeSS and FSR 4 are not offered (the project's own open-source rule); **Sharpening** under Temporal. Cost rows: `gpu.taa`, `vram.taa_history`, the motion's share of `gpu.scene` and `gpu.celestial`.
- The reuse switch (Performance page, `HUMANITY_NO_REUSE=1`): the history and the motion book are discarded every frame, so the picture aliases as Off does.
- Dev page > Image: the motion target, the history's weight and the responsive mask drawn in place of the picture. Showcase: `taa` ("off", "temporal", "auto"; "off" is the red twin), `taa_view` (0 to 3), `taa_reset`. A rig window capture resets the history and waits `taa::SETTLE_FRAMES` resolved frames (the deterministic capture mode).
- Design: `docs/design/renderer-roadmap.md` sections 2, 3 and 12 (rung 1a as built); engine rules: `docs/ai/renderer.md` (Temporal anti-aliasing)

### Mirrors: a real planar reflection, you included (2026-11-21)
The operator asked whether a player running in front of the bedroom's mirror would see their model; it was a wall screen showing the Profile page. A machine def with a `mirror` (data: `MachineDef::mirror`, any piece in any catalog; face, frame inset, the glass's tint) is now real glass. While a mirror is in view the scene is drawn a second time from the eye reflected in the glass's plane, through Kooima's generalized perspective projection whose near plane is the glass (everything behind the glass clipped, the glass's corners on the texture's corners, the view a proper rotation so every pipeline draws it unchanged), into a texture sized to the glass on screen; the glass turns the reflection's tone-mapped colour back into light and tints it. One mirror reflects at a time, the nearest in view (in front of its glass, in the frustum, within 15 m, not hidden by the home's walls and floors); others show plain silvered glass; nothing is drawn while none is in view. The reflection shows the room, other players and the crew, and the player's own body whole in first person (the unfolded twin the shadow maps use, the eye's folded copy left out; with "Show my body in first person" off, the body is posed for the glass alone).
- The bedroom (both homestead households): `standing_mirror_1` is a mirror in a walnut frame (E still opens the look editor); the Profile page moved to its own wall screen beside it, `profile_screen_1` (the east wall south of the mirror, 1.2 m up).
- Native: `src/renderer/mirror.rs` (the reflection camera `reflected_view`, `picture_size`, the levels, `mirror_begin` / `mirror_end`, the counter), `src/engine/mirrors.rs` (`pick`, `choose`, `render`, the glass quads, the mirror probe), `src/renderer/camera.rs` (`Camera::off_axis`), `src/renderer/skinning.rs` (`skin_mirror_twin`), `src/engine/animation.rs` (the twin for the glass, `Person::mirror_only`), `assets/shaders/pbr/90-fragment-main.wgsl` (type 24 with `params2.y = 1`), `80-fragment-shared.wgsl` (`aces_inverse`)
- Measured (2026-11-21, RTX 4070 at 2560 x 1387, the bedroom mirror 2.25 m away, the machine loaded by other builds so the figures run high): High 1.31 ms of the graphics card and about 2.8 ms of processor submission (744 of the scene's 3,180 draws), Low 0.50 ms; nothing with no mirror in view or at Off.
- Settings > Graphics > Light and sky > **Mirror reflections** (Off, Low, High; `data/gui/mirror_levels.json`), each level's sharpness and most video memory beside it, the measured `gpu.mirror_scene`, `gpu.mirror_transparent`, `cpu.mirror_scene`, `vram.mirror`, and what the mirrors draw now. Performance page: the Mirrors rows.
- Showcase: `mirror` ("0" the red twin, a level id, "auto"), `mirror_me` ("0" leaves you out of the reflection), `mirror_probe` (writes `debug/mirror_probe.json`). Rig: `home-mirror` (the wet corner's mirror since 2026-12-18; passes counted, your body judged in the glass by the shown/hidden method), `-nobody` (the figure check's red twin), `-away`, `-off`, `-low` (`scripts/lib/mirror-check.js`).
- Design: `docs/design/mirrors.md`; engine rules: `docs/ai/renderer.md` (Mirrors)

### Hashed alpha under Temporal: one-pass card hair, far tree cards, dithered crossfades (renderer roadmap rung 1b, 2026-11-13)
Under Temporal anti-aliasing a partly transparent cutout keeps or drops each pixel by comparing its alpha with a threshold that changes per pixel and per jitter phase (Wyman and McGuire 2017's hashed alpha testing, with Jimenez's interleaved gradient noise moved one eighth per phase), and the resolve averages that into a soft edge. Card hair, brows and lashes draw in ONE opaque pass (solid at or over the 0.8 cut, hashed under it, so the coverage is what the two blended passes drew), which writes depth and motion, needs no sorting, and shows the player's own hair fringe on a planet, where the body has no transparent list. The far tree cards (type 12) test the sprite's alpha against the threshold instead of a hard cut, and the card stage dissolves over its last tenth instead of ending at a ring. Every level-of-detail crossfade (terrain patches, near trees fading in) dissolves through the threshold instead of a still 4 x 4 screen door.
- Native: `src/renderer/hashed_alpha.rs` (the CPU twin of the threshold, the hair, card and crossfade rules and their tests; `Renderer::hashed_skips` leaves the hair's fringe pass out of the main view), `camera.taa_hash` (`src/renderer/camera.rs`, stamped in `taa.rs` `taa_camera`), `assets/shaders/pbr/00-bindings-vertex.wgsl` (`taa_hashed`, `taa_hash_threshold`), `80-fragment-shared.wgsl` (the crossfade), `90-fragment-main.wgsl` (the hair, type 12)
- Off, the showcase `taa_hashed` "0" (the red twin), the reuse switch off, the shadow passes and the off-screen views keep the two hair passes, the hard cuts and the Bayer crossfade.
- Measured (2026-11-13, same boot, medians, RTX 4070 at 2560 x 1387): the hair's transparent pass 0.05 to 0.08 ms cheaper in the rooms with the opaque pass unchanged within its spread; the player's fringe on a planet about 0.015 ms; terrain and forests unchanged.
- Vantages `taa-hair-planet-third` and its red twin `taa-hair-planet-third-two-pass`; `scripts/hair-fringe-metrics.mjs` scores the fringe from a same-park A/B.
- Design: `docs/design/renderer-roadmap.md` sections 3.3 and 12 (rung 1b as built); engine rules: `docs/ai/renderer.md` (Hashed alpha)

### The tree card stage on every install: the card floor and the card counter (BUG-301, 2026-11-14)
The far tree cards (baked silhouette cards carrying a forest from where the 3D models end out to Settings > Graphics "Tree silhouette distance") stand on terrain patches at depth 15, which only the 460 m tile tier used to reach, so no release and, from 2026-11-09, no dev boot drew one. The planet selection now refines to depth 15 within the card distance on a world that grows trees (the card floor), so the stage draws on every install; the screen error and the leaf budget still decide each split, and the cutoff is still pulled back to the reach really built. Every frame the drawn patch set is counted: the card patches, the cards they carry, the cards inside the window the fragment stage keeps, the deepest drawn patch and whether the sprite atlas is baked.
- Native: `crates/humanity-terrain/src/tree_card_stage.rs` (`CardFloor`, `CardTally`, `tally`), `planet_chunks.rs` (`ChunkParams::card_floor`, `max_depth_for`, `PatchMesh::card_trees`, `ChunkState::last_sel_card_floor`), `src/engine/tree_card_stage.rs` (`floor_for`, the showcase `card_floor` switch, `note`, `done_json`), the `[TreeCards]` log line, `tree_cards` in every screenshot's done file.
- Rig: vantages with `min_tree_cards` fail without their card stage (`scripts/lib/tree-cards-check.js` in `scripts/probe-sweep.js`): `fuji-forest-ground` (verify-runtime), `fuji-forest-hillside`, `fuji-forest-far`, `black-forest-far`; the control `fuji-forest-ground-no-floor` passes only by failing. `scripts/probe-hot-ab.js` keeps each capture's done file.
- Measured (same boot, medians, RTX 4070 at 2560 x 1387): the stage costs 7.3 to 10.2 ms of the world surface pass and 1.4 to 2.2 ms of the sun shadow pass at the four forest vantages.
- Engine rules: `docs/ai/renderer.md` (The tree card stage needs depth-15 ground); the defect: `docs/BUGS.md` BUG-301.

### The tree card cull: far tree cards culled on the GPU before they are drawn (2026-11-14)
The far tree cards used to be drawn with the ground of the terrain patch they were baked into, whether or not they could show: about half of them sat inside the 3D models' range or past the silhouette distance, many more behind the camera, and every pixel of theirs was still rasterized and thrown away one by one; the sun's shadow pass drew each card's two faces over the same texels twice. Now a compute pass tests every card's bounding sphere each frame (against the kept window and the camera's view for the picture, against the shadow map's box for the sun) and writes the survivors into compact index buffers drawn with one indirect multi-draw a pass, the sun's with one face a card; the ground draws its own range. GPU-driven culling as in Haar and Aaltonen (SIGGRAPH 2015) and Wihlidal (GDC 2016). The picture does not change: the tests are conservative and the per-pixel tests still decide every edge. Settings > Graphics "Tree silhouette distance" states the cull's time, the cards' video memory and the passes they share.
- Native: `src/renderer/tree_card_cull.rs` (`card_tail`, `face_record`, `CardRecords`, `plan`, `CardCull`, `cpu_keeps`, the showcase `card_cull` and `card_sun_hide` pins), `assets/shaders/tree_card_cull.wgsl`, `src/renderer/patch_arena.rs` (the records kept beside the arena), `src/renderer/celestial.rs` (the dispatch, the ground ranges, the card draws), `crates/humanity-terrain/src/planet_chunks.rs` (the skirt emitted before the cards so the cards are the mesh's tail), the counter's `culled_patches` and `culled_faces` (`src/engine/tree_card_stage.rs`), `gpu.card_cull` and `vram.tree_cards`.
- Measured (same boot, medians of four, RTX 4070 at 2560 x 1387, default 1,500 m): the world surface pass 1.1 to 1.6 ms faster and the sun shadow pass 0.3 to 0.7 ms faster at `fuji-forest-ground`, `fuji-forest-hillside`, `fuji-forest-far` and `black-forest-far` (1.4 to 2.0 ms of GPU a frame in all); the cull costs 0.02 ms; the cards' memory reads 82 to 107 MB. Pictures equal within capture noise (culled against unculled differ no more than two captures of one arm). Showcase `card_cull` "0" is the red twin.
- Engine rules: `docs/ai/renderer.md` (The tree card stage needs depth-15 ground, the cull bullet).

### Tree card outlines: each far tree card drawn as a polygon around its tree, not a square (2026-11-14)
A far tree card was the whole square of its picture while the tree fills only a fifth to a quarter of it, so most of every card's pixels were drawn only to be thrown away. Now each card is drawn as a six-sided outline fitted around the visible part of its tree's baked picture, read back from the graphics card when the forest's pictures are made, so the empty corners are never drawn; nothing that shows is cut, and the soft edge and the far fade are unchanged. And a card standing inside the range where the real 3D trees stand no longer casts a sun shadow: the 3D tree already casts its own there, and the two together left a dark board-shaped blot beside it.
- Native: `crates/humanity-terrain/src/card_hull.rs` (`fit`, the per-tile table, `hull_table`, `face_indices`, `emit_sprite_card`, the showcase `card_hull` pin), `src/renderer/billboard_bake.rs` (each tile read back and fitted, the `[Bake] card outlines` line), `src/renderer/tree_card_cull.rs` (faces of 3 to 8 vertices, the near faces left out of the sun view, showcase `card_sun_hide`), `src/engine/tree_card_stage.rs` (the in-place rebuild when `card_hull` changes; the done file's `hull`, `hull_area`, `hull_pending`, `sun_hide`).
- Measured (same boot, medians of four against the square, RTX 4070 at 2560 x 1387, default 1,500 m, the eight-vertex arm; six is cheaper still): the world surface pass 0.4 to 0.8 ms faster and the sun shadow pass 0.1 to 0.2 ms faster at the four forest vantages; the outlines cover 30 to 38% of the square. Pictures equal within capture noise except the near-tree shadow correction.
- Engine rules: `docs/ai/renderer.md` (the outline and sun-hide bullets under the tree card stage).

### Graphics presets: Ultra (reference) and Extreme (v0.1289)
Settings > Graphics > Presets applies a named preset from data. "Ultra (reference)" is what the probe rig measures and what every performance number in PRIORITIES means by Ultra (cloud march at half resolution, constructed bodies, every surface and lighting feature at its physical strength); "Extreme" is every slider at its limit (full-resolution cloud march, 4x the reference). Unknown keys are logged and skipped so the file can grow ahead of the code.
- Native: `src/gui/pages/settings.rs` (`graphics_presets`, `apply_graphics_preset`)
- Data: `data/gui/graphics_presets.json`

### Graphics settings say what they change and what they cost (2026-11-10)
Every control on Settings > Graphics is followed by its description (what you will see differently,
by key, glossary marks kept) and a cost line for this computer: the graphics card's time each frame
in the passes it drives, the processor's, the video memory or the frame time, MEASURED live from the
engine's own timers and memory counters (the Performance page's numbers); WORKED OUT from the choice
and shown with it; a DOWNLOAD whose size is on its button (the star catalogues' and the Ultra glow's
read from their release records); or nothing measurable, with why. It says when it cannot know:
before the world has drawn a frame, a pass the card cannot time, a pass not running now. One row per
control in `data/gui/graphics_settings.ron` (compiled in); the test
`every_graphics_control_states_its_cost` fails on a control without its description and cost, a row
without a cost, or a measured id the engine never records. The audit that made it, and the checklist
for a new setting: `docs/design/graphics-settings.md`.
- Native: `src/gui/pages/settings/graphics.rs` (`graphics_hint`, `cost_line`, `registry`, the page),
  `src/gui/pages/settings/graphics_tests.rs`, `src/renderer/stars.rs` (`StarCatalogTier::download_bytes`,
  `GALAXY_GLOW_ULTRA_BYTES`)
- Data: `data/gui/graphics_settings.ron`; words under `graphics.*` in `data/i18n/en.json`
- Web: none (the website draws no 3D world).
### PBR Shader with Emissive (v0.90.0)
PBR material pipeline supports emissive strength via params.w.
- Shaders: `assets/shaders/pbr/` (the megashader, split into numbered files in v0.973.0)

### 12 Procedural Materials (v0.90.0)
Glass, ice, water, leather, crystal, rust, moss, lava + original brick, metal, wood, concrete.
- Native: `src/renderer/pipeline.rs`
- Shaders: `assets/shaders/procedural_material.wgsl`, `assets/shaders/procedural/*.wgsl`
- Data: `data/materials/procedural_materials.ron`

### Sky Renderer (replaced)
Time-of-day colors (dawn/day/dusk/night) modified by weather. The `SkyRenderer` in `src/renderer/sky.rs` (removed)
was dead code, removed in v0.651.0; the sky is drawn by the megashader's atmosphere
(`assets/shaders/pbr/30-atmosphere.wgsl`), described in `docs/design/atmosphere-and-sky.md`.

### Stars Renderer
Star field rendering for space scenes.
- Native: `src/renderer/stars.rs`

### Hologram Renderer
Holographic display rendering for ship interfaces.
- Native: `src/renderer/hologram.rs`

### Multi-Scale Renderer (stubs removed)
Floating-origin and multi-scale rendering for planetary to galactic distances. The renderer draws
camera-relative itself; the never-wired stubs `src/renderer/multi_scale.rs` (removed) and
`src/renderer/floating_origin.rs` (removed) went in the 2026-11-29 KISS pass (`docs/design/kiss-pass.md`).

### Particle System (v0.90.0; state checked against the code 2026-12-22)
Billboarded sprites, simulated and drawn on the graphics card (`particle_pool.rs` + `particle_pool.wgsl`, `particle_sprites.wgsl`): one pool of up to 262,144 particles that every effect has a run of, so any number of sources burn at once. Since 2026-12-22 (block 2 of docs/design/visual-effects.md) they have pictures (`data/effects/pictures/`, PNG, a row of square pages plays as a film), soft edges where they meet a wall, the light of the lamps near them, air that slows and swirls them, a floor they bounce on, and colours and sizes in any number of steps; flames and sparks add their light, smoke covers what is behind it. `data/particles.ron` DEFINES 15 rows; an effect file (below), the weather or the surroundings start them.

An effect either streams (`spawn_rate`) or goes off all at once (`burst`: the explosion). One in the home's frame moves with the ship, one on a planet turns with its ground (BUG-706), and effects are drawn farthest first.
- Native: `src/renderer/particles.rs` (the emitters), `src/renderer/particle_pool.rs` (the card's side), `src/renderer/effect_pictures.rs`
- Settings: Graphics, Effects: Light draws half of them with hard edges, Full all of them (`data/gui/effect_levels.json`)

- Data: `data/particles.ron`, read live (2026-12-22): save it and every effect in the air changes. A file that does not read is refused, named on screen, and the effects stay as they were (`src/renderer/particle_defs.rs`).

### Effect files (2026-12-22)
An effect is a text file, `data/effects/<name>.ron`: layers on a timeline, each one particles, a glowing surface (ball, dome, tube, box, sheet, disc or ring), a beam or a bolt of lightning, a trail, a bend of the picture behind it (a shockwave, hot air, a pull), a look for whoever stands in it, a light, or a sound. Save the file and the effect changes on the spot. `data/effects_when.ron` says what in the game starts which: a burning campfire, a machine being welded together, a door broken in an attack being mended, a running air stone, a car driving, an explosion, eating, waking after a death, a teleporter's two ends, and every ability by its own name, by the harm it does or by its kind.
- Safety no file can get round: at most three flashes a second on the whole screen, all effects counted together (`src/renderer/flash_guard.rs`); every file names what it is with Reduce motion on, and one that does not is refused.
- Never sent over the network: each computer draws what it knows happened.
- Native: `src/renderer/effect_player.rs`, `src/renderer/effect_shapes.rs`, `src/renderer/effect_bend.rs`, `src/engine/effects.rs`. Native only: the website has no 3D world.
- Data: `data/effects/` (README.md there says what each line means), `data/effects_when.ron`
- Not yet: abilities that neither harm, heal nor build are refused by the ability system, so shields, summonings and blinks are seen on the row only; nothing in the game makes the ship jump, so `ship_jump` is too.

### Looks, and a line round what you can use (2026-12-22)
Settings, Graphics, Look shows the whole world as a cartoon, a comic, a pencil sketch, a painting, a blueprint, big pixels, an old film or screen, in black and white, through night glasses, or by warmth (people, animals, fires and running machines glow, in the dark too). The menus stay as they are. Outline what you can use draws a line round the thing the use key would work on, and round everything in reach while Tab is held.
- Native: `src/renderer/effect_looks.rs`, `src/engine/looks.rs`; data: `data/looks.ron`, read live, where a new line is a new look

### Effects row (2026-12-22)
In Developer mode, every effect in `data/particles.ron` and `data/effects/` runs on stands along the first street outside the player's own gate, in three rows: calm, as it is, and strong. The stands are low and their signs lean back, so a near one does not hide the names behind it. Each stand's sign gives the effect's name and what it costs a frame on the graphics card. Two portals stand on the street, by the gate and where it meets Main Street, each showing what is at the other. The use key at a stand opens a panel that changes the effect while it runs (amount, size, speed, life, spread, rise or fall, wind, light, colours, and each layer of an effect file, whose particles open from its panel); Save writes that effect into its file with every note and other effect left as it was, and Put back returns it to the file. "Try it on me" plays it full size round you. The Dev page's card shows or hides the row, stops them all, and takes you there. A new effect gets its stands by itself.
- With more effects than the street holds 0.9 m apart (37), the row comes in even parts: the first stand by the gate, "More effects", and a button on the Dev page show the next one.
- Bursts go off one stand at a time, first the stand you come to, then those of the effect you look at, then those by you, and the whole screen never flashes more than three times in one second (`src/renderer/flash_guard.rs`).
- Native: `src/engine/effects_row.rs`, `src/gui/effects_row.rs`. Native only: it stands in the 3D world, which the website does not have.
- Data: `data/dev/effects_row.ron` (where the stands go, what each row multiplies, how an effect too big for a stand is shown), read live.
- Design: docs/design/visual-effects.md, section 3a. For rigs: `{"effects_row":"go:fire"}` and the verbs beside it (`dev_verb`).

### Films that do not flash (2026-12-23)
A film or a live stream never flashes more than once in a second: on a wall screen, in the chat, on the Media page and on the Watch page. Where it would, the whole picture is darker for a moment, or its red weaker, and it plays on. All films and the game's own effects share one count for the whole screen, never more than three in a second. There is no off switch, because fast flashing can cause seizures; Settings, Audio, Videos says so and names what is not held yet, in the app and on the website.
- Native: `src/media/flash_limit.rs`, asked in `VideoPlayer::poll` (`src/media/mod.rs`) and `LiveViewer::take_latest` (`src/net/live_viewer.rs`).
- Website: `web/shared/flash-limit.js` on the Chat, Files, Watch and Settings pages. A video that flashes is shown at a third of its light until it was calm for a second; a moving picture (GIF) that flashes stands still and says why.
- The app's own pages: `src/gui/page_flash_tests.rs` draws each one for three seconds and counts, so that none flashes by itself on a wall screen.
- What counts as a flash: docs/reference/findings/2026-12-23-flash-and-pattern-limits.md. Design: docs/design/visual-effects.md, section 4.

### Glow Around Bright Lights (bloom, rebuilt 2026-12-23)
A few parts in a hundred of every pixel's light lands round it, as in a lens and an eye, so a lamp reads as brighter than a white wall. No threshold: an evenly lit wall is unchanged. One compute pass halves the finished picture into up to eight smaller ones and mixes them back up (Jimenez 2014); the present pass mixes the result into the light before the tone curve. Settings > Graphics > Image > "Glow around bright lights", 0 (off) to 2. The first version (v0.90.0) was built and never applied.
- Native: `src/renderer/bloom.rs`
- Shaders: `assets/shaders/bloom.wgsl`, mixed in by `assets/shaders/present.wgsl`
- Data: `data/lighting/bloom.ron` (share, spread, ceiling), read again when saved

### Light in Real Units, and Eyes That Adapt (2026-12-22)
Every light has a measured strength: lamps in lumens (the number on the box), the Sun 128,000 lux above the air, a full Moon a quarter of a lux, the sky from its own model. The picture's exposure follows from the picture: a compute pass counts its light, and a curve says how bright a view of that much light is shown, so a night stays darker than a day. Step from a sunlit street into a dim room and it is dark for a moment, then clears. Settings > Graphics > Image: "Brightness", and "Eyes get used to the light gradually" (off: the right brightness at once).
- Eyes get used to a light's colour too (2026-12-23): paper is nearly white under a warm lamp, most of it at once and the rest within a minute (`src/renderer/eye_white.rs`, `white` in `data/lighting/exposure.ron`; Settings > Graphics > Image).
- Native: `src/renderer/exposure.rs`, `src/renderer/exposure_curve.rs`, `src/renderer/light.rs` (`units`, `falloff`)
- Shaders: `assets/shaders/exposure_meter.wgsl`; `light_seen` in `assets/shaders/pbr/80-fragment-shared.wgsl`
- Data: `data/lighting/exposure.ron`, `data/lighting/light_types.ron` (`lumens`)
- Design: docs/design/lighting.md 2.8

### Clear Water: a Sea You Can Look Into (2026-12-23)
Near the sea you see the bottom through the water, bent as water bends it, with a moving net of light on the sand. The shore, boats and people in view stand in its mirror, and whoever wades in is cut by the surface. Dive, and daylight fades with depth, red first, while a lamp in your hand keeps its colours; look up, and the world above is one bright circle. Settings > Graphics > Water surface: Full, Simplified or Off.
- Native: `src/renderer/clear_water.rs`, `src/renderer/scene_copy.rs`
- Shaders: `assets/shaders/pbr/92-clear-water.wgsl`, `assets/shaders/scene_copy.wgsl`
- Data: `data/water/clear_water.ron` (reloads live)
- Design: docs/design/water-rendering.md 2.5 and 2.7

### Surface Relief: Stones, Bark, Bricks and Boards That Stand Out (2026-12-23)
Within 15 metres the ground's stones and clods, a tree's bark, the bricks and boards of the homes and the slabs of the paving have real depth: they hide what is behind them as you walk past, their sides catch the light, and each shades the hollow beside it. No two bricks lie quite level, plaster and soil have a grain, and rain gathers in what is low, so stones stand out of a puddle. How deep each is, is a number in a text file. Settings > Graphics > Surface relief: Full, Simplified or Off.
- Native: `src/renderer/surface_relief.rs`
- Shaders: `assets/shaders/pbr/89-surface-relief.wgsl`
- Data: `data/materials/surface_relief.ron` (reloads live), `joint_mm` and its neighbours in `data/ship/looks.ron`
- Design: docs/design/surface-relief.md

### Near Shade: Corners, Under Tables, and Where a Cup Stands (2026-12-23)
The soft dark that says where a thing stands: in corners, under furniture, along a skirting board and at the foot of a cup on its shelf, aboard the ship and on a planet's ground alike. Only the light that is really in the way is dimmed: a crevice in sunlight keeps its Sun. It took the place of an ambient occlusion that only terrain had. Settings > Graphics > Near shade: Full, Simplified or Off.
- Native: `src/renderer/near_shade.rs`, `src/renderer/view_distance.rs`
- Shaders: `assets/shaders/near_shade.wgsl`, `assets/shaders/view_distance.wgsl`
- Data: `data/lighting/near_shade.ron` (reloads live)
- Design: docs/design/near-shade.md

### Skin, Cloth, Paint and Eyes (2026-12-23)
People stop looking like painted plaster. Light soaks into skin, so shade on a face has a soft red edge and an ear glows with the Sun behind it. Cloth catches light along its edges, polished shoes and a car's paint have a clear shine over their colour, and an eye has an iris set back behind a clear, wet front, with a pupil that opens in the dark. A material names a row in a data file. Settings > Graphics > Skin, cloth and paint turns it off.
- Native: `src/renderer/surface_finishes.rs`
- Shaders: `assets/shaders/pbr/88-surface-finishes.wgsl`
- Data: `data/materials/surface_finishes.ron` (reloads live)
- Design: docs/design/surface-finishes.md

### Light in the Air: Dust, Fog and Smoke (2026-12-23)
Air is seen when something in it catches light: dust in a sunbeam through a window, a glow round lamps in fog, and smoke over every burning fire, lit from below by its own flames and leaning with the wind. How thick the smoke is follows from the grams a fire gives off. Settings > Graphics > Light and sky > "Light in the air": Full, Simplified or Off.
- Native: `src/renderer/lit_air.rs`, `src/engine/air.rs`
- Shaders: `assets/shaders/lit_air.wgsl`, `assets/shaders/lit_air_through.wgsl`
- Data: `data/air/kinds.ron` (reloads live), `data/air/levels.ron`
- Design: docs/design/lit-air.md

### Marks on Surfaces (2026-12-23)
Places show they are lived in: a ring where a cup stood, a splash by the sink, scuffs in a doorway, black ground under a campfire. Feet leave prints in snow and wet ground, and carry mud onto the next floor, fainter each step. Grass leans away from them, springs back, and keeps a path for some minutes. A mark is part of the surface before light falls on it, so a wet one shines and a print has a lit side. No pictures: each kind is a shape in data, sharp at any distance. Settings > Graphics > Light and sky > "Surface marks".
- Native: `src/renderer/surface_marks.rs`, `src/engine/marks.rs`, `src/engine/tread.rs` (grass)
- Shaders: `assets/shaders/pbr/87-marks.wgsl`
- Data: `data/marks/` (`kinds.ron`, `feet.ron`, `placed.ron` reload live; `levels.ron`)
- Design: docs/design/surface-marks.md

### Open Sky, Wet Ground and Snow (2026-12-23)
On a planet every place is lit by the part of the sky it can see: a closed hut is dark inside, a porch has shade, and ground in full sun lights the wall over it. Rain darkens and shines the ground that is open to the sky, fills its hollows with puddles that ring under the drops, and dries by the air, the wind and the Sun there; snow settles on what faces up and melts when it thaws. Under a roof the ground stays dry. Settings > Graphics > Light and sky > "Shade under roofs and trees".
- Native: `src/renderer/open_sky.rs` (17 views of what stands around, in the shadow atlas), `crates/humanity-systems/src/ground_cover.rs` (the sums), `src/engine/frame_ground_cover.rs`
- Shaders: `assets/shaders/pbr/83-open-sky.wgsl`, `assets/shaders/pbr/84-ground-cover.wgsl`
- Data: `data/weather/ground_cover.ron`, `data/gui/shadow_levels.json` (`sky_views`)
- Design: docs/design/open-sky.md

### A Real Twilight (2026-12-22, BUG-141)
After sunset the sky stays lit from above for an hour: blue overhead (the ozone layer takes out the orange), a band of orange and yellow where the Sun went, the stars coming out in their real order. Each star has the light it really sends, so a full Moon, a dusk or a lit street hides the faint ones and leaves the bright. The same light falls on the ground, the sea, the clouds and into rooms, brighter and warmer on the side that faces the glow.
- Native: `src/renderer/atmo_luts.rs` (the model, tested against published light levels), `src/renderer/sky_view.rs`
- Shaders: `assets/shaders/sky_view_lut.wgsl`, `assets/shaders/pbr/08-sky-light.wgsl`
- Data: `ozone`, `haze`, `atmosphere_color` and `scale_height_m` in `data/planets/<world>.ron`
- Design: docs/design/atmosphere-and-sky.md 2.2

### Sun Direction Uniform (v0.90.8)
Data-driven sun direction passed as shader uniform instead of hardcoded in WGSL.
- Native: `src/renderer/pipeline.rs`
- Shaders: `assets/shaders/pbr/` (the megashader, split into numbered files in v0.973.0)

### Planet Registry (v0.90.8)
Unified celestial body management for renderer, terrain, and maps.
- Native: `crates/humanity-terrain/src/planet.rs`

### Construction Placement (v0.90.8, partial)
Scaffolded placement system for building in the game world. Needs full integration. **⚠️ `PlacementSystem` NOT registered, never ticks (see the lint).**
- Native: `crates/humanity-systems/src/construction/mod.rs`

### GLTF Model Loading
Load .glb/.gltf models with normal and UV fallbacks. Cached by path.
- Native: `src/assets/mod.rs`

### Instanced Rendering
GPU instancing through the per-instance vertex stream at slot 1 (`INSTANCE_STRIDE`, `GrassInstance`): one mesh, one material, one draw, N instances (the grass strands). The old `InstanceBatch` / `render_instanced` path, a per-instance uniform loop that drew straight to the swapchain and had no callers, was deleted 2026-09-27 with the HDR scene target.
- Native: `src/renderer/mesh.rs` (instance layout), `src/renderer/mod.rs` (grass instances)

### Scene Target and Present Pass
Every scene pass draws its light into a scene target; one full-screen present pass shows it on the display before egui, through one tone curve (2026-12-22; the target and its dither since 2026-09-27). So the Sun, a lamp or a fire keeps how bright it is past display white, and haze, cloud, glass and shafts mix with what is behind them as light does. Off-screen views (camera screens, the hi-res capture) draw into a view-sized scratch and are presented the same way. The scene target is `Rgba16Float`, and the present pass adds ONE triangular dither of about one display code before the 8-bit write, which ends the banding on dark gradients; black and white stay exact. Showcase key `present_dither` (0 or 1). A scene shader writes through `light_out`; the curve, its inverse and that guard are written once (`assets/shaders/pbr/07-tone-curve.wgsl`).
- Native: `src/renderer/scene_target.rs`, `src/renderer/tone_curve.rs`, `assets/shaders/present.wgsl`, `assets/shaders/pbr/07-tone-curve.wgsl`; tests `src/renderer/scene_target_tests.rs`; design `docs/design/hdr-scene-target.md`; lints `tests/scene_format_lint.rs`, `tests/tone_curve_lint.rs`; banding metric `scripts/band-census.js`; A/B analysis `scripts/hdr-ab/abdiff.js`

### Icosphere Planet Terrain
Recursive subdivision from icosahedron. LOD from billboard to walkable surface.
- Native: `crates/humanity-terrain/src/icosphere.rs`, `crates/humanity-terrain/src/planet.rs`
- Data: `data/planets/*.ron`

### Procedural Sky-Planet Surfaces (v0.763)
Sky planets render as fractal-surfaced icospheres instead of flat-color
spheres: seeded FBM elevation displaces land (oceans stay smooth at the
sphere radius), per-face colors classify from elevation + latitude (ocean,
shore, lowland, highland, mountain, polar cap; dark basins on dry worlds),
plus a translucent fresnel atmosphere shell for bodies with air. Subdivision
level is screen-size-driven (one more level per doubling of projected pixel
size; threshold + max level + master toggle live in Settings, Graphics,
Planets, persisted in AppConfig). Meshes cache per (body, level). Colors ride
packed in the UV channel (PBR shader material types 12/13), so no new vertex
layout or pipeline. Planet defs HOT-RELOAD (v0.764): saving a
`data/planets/<id>.ron` mid-game re-reads the defs + drops cached meshes, so
palette/noise/sea-level tuning shows in the sky within a frame.
- Native: `crates/humanity-terrain/src/planet_surface.rs`, `crates/humanity-terrain/src/planet.rs`
  (`lod_level_for_pixels`), `src/renderer/mesh.rs` (`from_planet_surface`),
  `assets/shaders/pbr/` (types 12/13), sky loop in `src/lib.rs`
- Data: `data/planets/earth.ron`, `mars.ron`, `moon.ron` (palette + noise
  params per body; a new planet look = a new RON file)

### Chunked Planetary LOD (2026-07-11)
When a heightmap-bearing planet's disc overflows the screen (the LOD
ladder's level-8 rung), the whole-sphere path hands off to a quadtree of
surface patches whose detail follows the camera: 20 icosahedron roots, each
patch a 16x16-tessellated spherical triangle (256 grid + 96 skirt
triangles), refined by screen-space error down to depth 13 (~54 m triangle
edges near the surface; the ~1 m goal is a documented follow-up at depth
~19 + micro-detail synthesis). Per-patch f64 anchors keep sub-cm precision
(vertices are small f32 offsets; translations compose in f64 and narrow
last). Culling: horizon cone test (the far side costs zero geometry) +
frustum planes, both during tree descent; built patches carry measured
radial bounds for tight culls. Depth-scaled skirts seal cross-depth seams.
Streaming: budgeted builds (6/frame, worst-error first), restricted descent
(no holes ever), 256 MB LRU cache (64 MB warm floor after departure, roots
pinned, renderer slots recycled). Below the heightmap's 0.05 deg resolution,
3 octaves of seeded land-masked detail noise (~30 m) keep close terrain
from going flat. Toggle in Settings > Graphics > Planets ("Chunked surface
detail"), persisted in AppConfig.
- Native: `crates/humanity-terrain/src/planet_chunks.rs` (pure math + 17 headless tests),
  sky loop in `src/lib.rs` (selection/build/draw), `src/renderer/mesh.rs`
  (`placeholder` slot recycling)
- Data: any `data/planets/<id>.ron` with a `heightmap` (Earth today)

### Heightmap Terrain Generation
Procedural terrain from heightmaps with 16 biome types.
- Native: `crates/humanity-terrain/src/heightmap.rs`

### Voxel Asteroids
Sparse octree storage, greedy meshing, ore veins by classification, mining.
- Native: `crates/humanity-terrain/src/asteroid.rs`

### Ship Interiors
Ship layouts from RON, room mesh generation, BFS pathfinding between rooms.
- Native: `crates/humanity-ship/src/layout.rs`, `crates/humanity-ship/src/rooms.rs`
- Data: `data/ships/starter_fleet.ron`

### Physics (rapier3d)
Rigid bodies, colliders, raycasting, simulation stepping.
- Native: `crates/humanity-core/src/physics/mod.rs`

### Audio (kira)
Sound effects, music, spatial audio with distance falloff, volume controls.
- Native: `crates/humanity-core/src/audio/mod.rs`, `crates/humanity-core/src/audio/sounds.rs`

### Loudness: "Even out loudness" and the video start volume (2026-11-06)
Every sound played at the loudness of its kind (speech, video, music, sound effects, ambience,
interface, notifications; targets in LUFS as data), an ITU-R BS.1770 meter written here (tested on
EBU Tech 3341's signals), the shipped sounds measured into data by `just loudness`; Settings >
Audio "Even out loudness" (on by default). And the volume a new video starts at, one choice for chat
videos, the Media page and in-world screens ("My last volume", kept across restarts, or "A set
volume"), in both apps, with a volume bar on the Media page's player and a screen's strip and a
"Volume settings" cog beside a chat video's bar. Rungs 2 to 5 (videos and received files levelled as
they play, voices levelled per person, a slider per kind, an opt-in mic level) are planned in
`docs/design/loudness.md`.
- Native: `crates/humanity-core/src/audio/loudness.rs` (meter), `audio/levels.rs` (kinds, gains),
  `audio/start_volume.rs` (the video choice), `audio/mod.rs` (`AudioManager::one_shot`, the reuse
  switch), `src/gui/pages/settings.rs` (`video_start_choices`), `src/gui/widgets/video_view.rs`,
  `src/gui/pages/chat/inline_video.rs`, `src/engine/screens/video.rs` (`compose_mix` with the clip's
  own volume)
- Data: `data/audio/loudness.toml`, `data/audio/measured_loudness.toml` (generated), `category` in
  `data/sounds.toml`
- Web: `web/shared/video-volume.js`, Settings > Audio & Video > Videos (`web/pages/settings.html`)

### Live music and the ship's hum (2026-11-06)
The music on the pages, from the app's start (2026-11-11, the operator: "we should have the music start playing when HumanityOS starts", then "Play on the app pages as well."): ONE switch, Settings > Music > "Music on the app's pages" (on by default), plays the score on the title screen and the app's pages from the moment HumanityOS opens and all session, a trip into the world and back included; its hint says it plays alongside your own music player, each at its own volume in Windows. (A second switch, "Play the music when HumanityOS opens", which stopped at the first world entry, was folded into it the same day.) It follows Music on and the Master and Music volumes; an instance a script started in the background has no sound device until a person clicks into it, so rigs stay silent (`engine/music.rs` `gains`; test `the_music_starts_with_the_app_and_a_script_launch_stays_silent`).
The game composes its own music live at A = 432 Hz (440 one setting away): a composer walks each
mood's chord graph with voice leading, varies motifs and never repeats a phrase within ten minutes;
synthesised voices (pads, a formant choir, celesta bells, the STEEL PAN, membrane DEEP DRUMS and
taiko, FM electric piano, plucked bass and harp, noise drums, vinyl crackle) with a reverb and a
limiter, levelled to the music category's loudness. Six moods (mothership calm, menu, garden
morning, night watch, tension, action), places and the ship's hour choosing among them; GENRES as
data over the moods, chosen on the Music page's one genre control (Settings > Music's until 2026-11-14) (mothership calm, lo-fi, and since 2026-11-12
ELECTRO SWING at 128 bpm: swung eighths over a house kick, a walking upright bass, gypsy-jazz comping,
brass stabs, clarinet calls answered by trombone, its own minor-key jazz progressions, played by the
core set's recorded trumpet, trombone, clarinet, pizzicato bass and, since 2026-11-13, a Martin
steel-string guitar; a blend slider; places that may pick a livelier genre;
community genres are files; since 2026-11-13 the GENRE PASS (music.md section 7a: a piece draws electro
swing's house kit or brushes, its Martin or honky-tonk piano comping, its upright bass or tuba;
lo-fi's drum machine or jazz kit and its piano or electric piano; a calm mood's strings or the four
choir voices singing its pad; the Music page's stand-in line under the genre names the pack that brings each
recording) and DEEP DUBSTEP (music.md section 7e: 140 bpm half-time, the snare on 3, a protected
sine sub ducking under the kick, a wobble whose 24 dB filter sweeps in time at a rate changing bar
by bar, FM growls talking in vowels, a structure of intro, builds with snare rolls and a riser, a
silent beat, drops with an impact; the core set's LMMS hits; built on rung E1's genre `structure`
and rung E2's bass toolkit, music.md section 7d)); since 2026-11-14 rungs E5 and E4 (music.md section
7f): a WAVETABLE oscillator that plays the core set's AKWF single cycles (or a pack's) band-limited
per half octave and morphs between them in time, UNISON with the JP-8000 supersaw's measured detune
and mix curves, the PULSE with its width modulated, and DRUM-MACHINE voices in the 808 and 909 style
(kicks, snares, claps, closed and open hats with a choke, toms, cowbell, rimshot), as lo-fi's 808 kit
and electro swing's 909 kit, with deep dubstep's pieces drawing a wavetable growl or a pulse-width
pad, each levelled to what it stands beside; since 2026-11-14 rungs E3 and E6 (music.md section 7g,
`fx.rs`): the mix's TEMPO DELAY (a note value at the tempo, straight, dotted or triplet, its repeats
band-limited in the loop as a tape echo's, ping-pong, each role's send), a GATED REVERB the composer
opens at each gated hit, a LOW CUT on the reverb's send and a genre's own hall, transitions (a
DOWNLIFTER, a REVERSED CYMBAL ending on a section's downbeat, the TAPE STOP slowing the whole score
to nothing in place of a build's silence), FILLS down the toms at a phrase's end, arpeggios locked to
the tempo, and four more genres: HOUSE (120 to 126 bpm, four on the floor, the 909 kit or 808
percussion with a cowbell and the clave on the rimshot, an off-beat bass and short chord stabs
pumping under the kick, intro, breakdown, build and drop), DRUM AND BASS (170 to 176, the two-step
with a ride on every eighth and ghost notes, a REESE bass of two detuned saws over a clean sub, a
build ending in a tape stop), SYNTHWAVE (80 to 118, a gated-reverb snare, sixteenth-note bass, the
SUPERSAW arpeggiating each chord, the WAVETABLE PAD holding it, a gliding lead through a tape delay,
song form) and AMBIENT (no drums, the wavetable pad over a drone, sparse bells through a tempo-synced
tape delay band-limited to 600 Hz to 1.2 kHz, a nine-second hall with its lows cut); PIECES BY SEED (2026-11-13, music.md section 7c, `piece.rs`): each piece a
seed that draws its key, tempo, form (AABA and the like, sections that return), each section's chords
(electro swing's from a harmonic grammar of functions, secondary dominants, tritone substitutes and
passing diminished chords), its own riffs (motif rules) and its lead voices (clarinet, hot-club violin,
tenor saxophone, vibraphone or piano; trombone, violin or trumpet answering), a new piece every few
minutes (the Music page's What plays, "A new piece", Never included; Settings > Music's until 2026-11-14) crossfading at a phrase, the seed on the
Dev page and `HUMANITY_MUSIC_SEED`; a genre change heard at the next bar (BUG-297); SEEKABLE PIECES AND THE LONG ARC (2026-11-21,
music.md section 7h, `arc.rs`, `data/music/arcs/*.ron`): a piece planned whole before its notes from its genre's arc (song, drift,
club: intro, theme, development, build, a planned climax in a lifted key, the theme's return, coda; roles entering and leaving, energy
over time) scaled to "A new piece" (now 2 to 60 minutes; an endless piece goes round its arc every 8), every phrase and bar drawn from
seeds derived from the piece's seed, so any bar is computed directly (`Composer::seek_to_bar`, at most two phrases of work at minute 1
or day 3), the piano roll draws the whole plan and writes down only the bars in view, a click on any bar of a composed piece seeks
there, and a rebuild carries on from its bar; DANGER AND ACTION driven by an intensity the game sets (stinger, riser,
bar-line transitions, taiko ostinatos, brass stabs; the Dev page's knob and the `music_intensity` /
`music_breach` showcase verbs); the ship's hum (brown noise with resonances on the key at 432, louder
and darker toward the drive at the stern, softer in small rooms, silent off the ship, a stressed
breach alarm with a klaxon tuned to the key); the optional tones (off by default, honest words);
Settings > Music; `just music-render` renders offline. Since 2026-11-07 (BUG-266 to 270): the build
(the data read, the recordings decoded) runs on its own thread and a new score takes over at a
phrase (after an instrument install, a change of genre, and every phrase with "turn off all reuse"
off); the music sits 12 dB under a playing chat video's sound and 6 dB under on a page opened from
the world; the moods' pads, bells and drones and lo-fi's keys, lead and melody play recorded
instruments where installed. Rungs 5 to 10 (the self-meter, voice-call ducking, the website...) are
planned in `docs/design/music.md`.
- Native: `crates/humanity-music/` (the crate: `composer.rs`, `voice.rs`, `osc.rs`, `wavetable.rs`, `drum_machine.rs`, `score.rs`, `bed.rs`,
  `intensity.rs`, `kira_sound.rs`, card `docs/crates/humanity-music.md`), `src/engine/music.rs` (the
  frame wiring), `src/gui/pages/settings_music.rs`, `src/gui/pages/dev_music.rs`,
  `crates/humanity-core/src/audio/mod.rs` (`AudioManager::play_data`, the ambience volume)
- Data: `data/music/instruments/*.ron`, `data/music/moods/*.ron`, `data/music/genres/*.ron`,
  `data/music/places.ron`, `data/music/intensity.ron`, `data/music/tones.ron`, `data/audio/hum_sources.ron`
- Tools: `just music-render <mood> <genre> <seconds>`, the example `crates/humanity-music/examples/music_render.rs`

### The Music page: explore, tune, keep, export and see the music (2026-11-13)
The operator, 2026-11-13: "a dedicated music page to try infinite seeds and variations and genres and
what not ... set some as permanent ... see the song in some sort of music sheet kind of thing and have
a visualizer that moves around to the beat." Apps > Music (docs/design/music-page.md, rung 1):
EXPLORE the game's pieces by genre, mood (the danger moods heard with their stingers and drums) and
seed (previous, next, random under a million, typed), with the piece in words ("D harmonic minor,
AABA, 128 beats a minute", its lead voices, the section and chord now); TUNE it (a key transposition
that moves the bridge too, a tempo within the genre's range or a tenth either way of a one-tempo
genre, each lead role's voice, each part's level and mute: a mute never changes what is composed);
KEEP favourites (the person's own `music/favourites.json` beside config.json, saved by ids, written
through a temporary file, an unreadable file moved aside), a favourite as "my music" for any mood (a
danger mood's plays when the game turns dangerous), share codes (`HOSM1-` and Crockford base32 with a
checksum); SAVE a favourite as a WAV file of 1 to 60 minutes ending in a fade, rendered on its own
thread with the instruments the game plays, into `Music\HumanityOS` in the home folder; SEE it: a
beat pulse, a meter per part and a ten-band spectrum read from the score (the analyser runs only
while the page is open, about 0.007 ms a block), and a piano roll of the bars around the playhead
with chord symbols and section letters, the real piece written down by the composer run dry. ONE
PLACE CHOOSES THE MUSIC (2026-11-14; the operator: "We should have one place ideally or at least
have the synced so users don't get different music on different pages"): the page's What plays
chooses Let the game choose (new pieces of the genre in the game's mood, my music for a mood, a new
piece every few minutes, places and a blend, all moved here from Settings > Music) or Play my choice
(the genre, mood, seed and tuning, played on every page and in the world until chosen again; a mood,
a seed, a change of tuning, an opened favourite or a pasted code picks it). The choice is one state
in the person's settings (`MusicSettings`: `genre`, `game_chooses`, `mood`, `seed`, `tune`) read by
the score, the page and Settings > Music, which keeps only how the music sounds, says what is playing
now in the page's own words (`music::now_playing_words`) and has a Choose the music button; the one
genre control is the page's (tests `there_is_one_genre_control_and_no_settings_page_draws_one`,
`a_choice_made_on_the_music_page_plays_after_leaving_it`, `settings_music_says_what_the_music_page_says`).
A new choice takes over at the next bar. Web: `/music`, the shell and the favourites kept as share codes in the browser, with the
reason it cannot play them (the engine runs in the app; a WebAssembly build is rung 5).
- Native: `src/gui/pages/music/` (`mod.rs` state and favourites, the choice's `chosen`, `shown`,
  `apply` and `now_playing_words`, `controls.rs` What plays, Explore, Tune and Keep, `view.rs` the
  visualizer and the piano roll, `tests.rs`), `src/gui/pages/settings_music.rs` (what plays in
  words, Choose the music), `crates/humanity-music/src/settings.rs` (the choice in
  `MusicSettings`), `src/engine/music.rs` (the person's choice, my music, the export thread), `crates/humanity-music/src/tune.rs`, `sheet.rs`, `favourite.rs`, `render.rs`
  (`render_piece`, `export_favourite`), `score.rs` (the analyser)
- Web: `web/pages/music.html`, `web/pages/music-app.js`; `web/pages/settings.html` Audio & Video >
  Music (Choose the music, and why the website plays none yet)
- Tools: `just music-render x x <seconds> --favourite <share code>` renders a favourite exactly as
  the page exports it
- Data: the part colours `music_role_*` in `data/gui/theme.ron`; words `music_page.*`, `music.mode.*`

**Version 2 (2026-11-20, docs/design/music-page.md sections 5 to 11 and 23).** The operator: "we have
a lot of real estate for the UI. We could condense things." The NOW PLAYING STRIP along the top
(pause, previous and next piece, what plays, genre, mood and seed chips, and LIKE: the piece shown
with every change kept as a favourite in one click under a name made for it; Liked opens Your music
with it marked), then TABS (Listen, Explore, Written music, Your music; wide pages in columns with
the piano roll docked along the bottom, narrow pages one column). The PIANO ROLL'S LENGTH SLIDER (2
bars to the whole piece), its OVERVIEW of the whole piece with the window marked (click or drag to
move it), Follow the music, bar numbers; a composed piece of a set length written down to its end.
EXPLORE as cards: each genre's plain sentence (`plain_words` in its file), tempo and instruments,
each mood's "where it plays" (`where_words`), the pieces heard this session. WRITTEN MUSIC as a
catalogue: search, sort (title, composer, era, year, length), composer and era filters, a details
panel (composer and years, era, year, key, length, instruments, edition, source with a link,
typesetter, licence, tempo and its finding, credit), from the index's new fields. Rename on Your
music.
- Code: `src/gui/pages/music/strip.rs` (removed in v3 rung 1), `roll.rs`, `explore.rs`, `written.rs`, `tests_v2.rs`
- Web: the same tabs, cards and catalogue from `data/music/catalogue.json`
  (`scripts/gen-music-catalogue.js`, `scripts/lib/ron-read.js`); `scripts/tests/music-web.test.js`

**Version 2, rung 2 (2026-11-20, docs/design/music-page.md section 24).** The MIXER: a compact strip
per part (fader -24 to +6 dB, MUTE, SOLO: solo one or more parts and only those sound, the piece
unchanged) with a LEVEL METER measured from the sound each part's voices make (after its fader, on the
audio thread, only while the page is open); the genre's drum machine counts as the drums and its risers
as the texture (`tune::part_of`), so Solo silences everything else. A card's LISTEN plays 20 seconds of
audio of a piece in that genre or mood, then what played before comes back where it was (its phrase,
or a written piece's bar), the person's choice untouched. The PIECES HEARD are kept across restarts in
the person's data folder (`music/heard.json`, with Clear; Like from the list). A click on a bar of the
piano roll (or the overview) PLAYS A WRITTEN PIECE FROM THAT BAR (a seek sent in the score's context).
MUSIC FILES: the piece playing saved as a Standard MIDI File (format 1, a track per part, tempo, meter,
key, section letters as markers, chord symbols as text) or as MEI (a written piece's own file copied
exactly; a composed piece notated by our own MEI writer, triplets and ties included) to a name and a
folder the person chooses; a written piece's details save it too. MIDI IMPORT: a `.mid` file opened
into Written music as a piece of the person's own (an MEI file and a line in their own index in
`music/scores/`, details editable, Remove), refused in words when it cannot be read; read and written
through midly (the Unlicense, the operator's yes of 2026-11-20). KEYBOARD SHORTCUTS (Space, N/P or the
arrows, L, 1 to 4, [ and ], F, /), listed under the strip, never while a text box has the keyboard.
- Code: `crates/humanity-music/src/smf.rs` (MIDI in and out), `mei_write.rs` (the MEI writer),
  `own.rs` (the person's own pieces), `voice.rs`/`score.rs` (the meters, the seek), `tests_rung2.rs`;
  `src/gui/pages/music/mixer.rs` (removed in v3 rung 1), `history.rs`, `files.rs`, `keys.rs`, `tests_rung2.rs`;
  `src/engine/music.rs` (the audition and its way back, the person's own pieces)
- Web: the shortcuts (1 to 4, /), the pieces opened kept in the browser with Clear, each written
  piece's MEI file to download (MIDI says plainly it is saved from the app); `music-web.test.js`

**Version 2, rung 3a (2026-11-21, docs/design/music-page.md section 25): SOUND STYLES.** Any written
or imported piece played through one palette of our own instruments, its notes unchanged (the
operator, 2026-11-20: "a genre like mode for playing any music piece in midi"). Styles are data
(`data/music/styles/*.ron`): what plays each staff by its part, else its role, else a default; an
imported MIDI file's staves by their General MIDI PROGRAM and its drum track KEY BY KEY by the General
MIDI drum map. Shipped: RETRO FM (every part on our own operator-FM voices in the spirit of the
early-1990s game sound cards: `InstrumentKind::FmOps`, up to four operators with ratios, levels,
envelopes, the four cut sine waveforms, key scaling, feedback and a drum's pitch drop, all data;
fourteen instruments `retro_fm_*`, Chowning's 1973 method, nothing sampled), SOLO PIANO (every part on
the `piano` part, the core set's FreePats upright where installed, as a PIANO REDUCTION: notes folded
into the keys, unison doublings struck once, at most ten keys together keeping the outer notes and
every pitch class, chords voiced top-heavy; a drum track left out, said in words) and BY INSTRUMENT
NUMBER (the General-MIDI-like table: how an imported file plays unless another style is chosen; each
program or drum key with no instrument of ours plays on the piano or the closed hi-hat and is NAMED on
the piece's details, never dropped). Chosen for all written music (Written music, and a card each on
Explore) or for one piece (its details, which list what plays each part), kept in the person's settings
(`MusicSettings::style`, `styles`). Rung 2's leftovers on the Listen tab's Tune card: SWING (where the
off-beats fall, 50 to 75% of the beat, or the genre's own), INTENSITY (0 to 100%, or the mood's own;
kept in favourites and share codes) and the TUNING (A = 432 or 440, for everything the page plays).
- Code: `crates/humanity-music/src/fm_ops.rs` (the voice), `style.rs` (styles, the plan, the
  reduction), `scores.rs` (a staff's program, drum channel and drum map), `written.rs` (drum maps on
  the player), `settings.rs` (`chosen_style`, `style_for`), `tune.rs`/`favourite.rs` (the intensity),
  `tests_style.rs`; `src/gui/pages/music/styles.rs` (the choosers, the per-part list, the notes in
  words), `controls.rs` (swing, intensity, tuning), `explore.rs` (the style cards), `tests_style.rs`;
  `src/engine/music.rs` (`styled`: the style applied on the build thread before the parts are attached,
  a change rebuilding the piece; the readout's `written_style` and `style_notes`)
- Data: `data/music/styles/{retro_fm,solo_piano,general_midi}.ron`, `data/music/instruments/retro_fm_*.ron`,
  the 128 General MIDI program names and the drum map's names in `data/i18n/en.json` (`music.gm.*`)
- Web: Explore's style cards from `data/music/catalogue.json` (`styles`), saying the app plays them;
  the Listen tab names the tuning, swing and intensity the app sets; `music-web.test.js`

**Back to composed music (2026-11-21, BUG-343, docs/design/music-page.md section 27).** The operator:
"I can't seem to play the procedural music any more." Choosing composed music anywhere plays it in
place of a chosen written piece, from the next bar: a genre or mood card (chosen or not), a seed, a
piece heard again, an opened favourite or a pasted code, What plays' two choices (one rule,
`music::back_to_composed`). While a written piece is the choice the Now playing strip shows BACK TO
COMPOSED MUSIC beside its title, the Listen tab says which kind of music is the person's
(`music::kind_words`: a written piece by name, or composed music with its genre and mood), and Explore
says its cards play composed music again. Listen's 20-second audition still returns to exactly what
played, the written piece included; N, P and L follow what plays.
- Code: `src/gui/pages/music/mod.rs` (`back_to_composed`, `written_title`, `kind_words`, `apply`,
  `open_favourite`), `strip.rs`, `explore.rs`, `view.rs`, `controls.rs`; tests
  `src/engine/music_tests_back.rs` (each click heard in the runtime), `src/gui/pages/music/tests_back.rs`
- Web: nothing to mirror (the website plays no music and has no strip)

**Version 3, rung 1: one list, the transport bar at the bottom, your choice everywhere (2026-11-21,
docs/design/music-page.md sections 28 and 29).** The operator: "I think one list would be better",
"Bottom would probably be best for phone users", "Let's add icons for the buttons too", "We still want
danger music breaking in". ONE LIST of three kinds of item (a written piece, a composed piece with a
length, a station: a genre and mood composed without end): the item playing, Up next, the station at
the end, history, shuffle and repeat (off, all, one), kept in the person's `music/queue.json`; Next and
Previous the same for every kind (through Up next, then the station; Previous back through what was
heard); a choice made anywhere (a card is a station, a seed or favourite a composed piece, a written
piece's Play) plays now and keeps Up next; Add to Up next on written pieces, favourites and pieces
heard. THE TRANSPORT BAR along the bottom of every Music tab: the seek bar with position and length (a
station says it plays on), previous, play or pause, next, shuffle, repeat, what plays, Like, Up next
(the list above the bar: play now, up, down, remove, clear) and the music volume with a speaker that
silences it, every button an icon DRAWN AS SHAPES in theme colours with its name as its accessible name.
NOW PLAYING (the Listen tab renamed) in the operator's layout: what plays in words and the Sound area
(tuning, key, tempo, swing, intensity, lead voices, written music's style) beside the switch between
your music and the game's, then from the bottom up the bar, the piano roll and the PARTS ROW that merged
the visualizer and the Mixer (each part's live level bar beside its fader, Mute and Solo, the pulse and
spectrum at its end; two rows of four on a phone). Your music plays on every page and in the world;
DANGER BREAKS IN (a composed piece goes into the danger mood itself; a written piece gives way to the
danger music and comes back at its bar) and your music returns. Keys S shuffle, R repeat, U Up next.
- Code: `src/gui/pages/music/queue.rs`, `transport.rs`, `parts.rs`, `like.rs`, `mod.rs`, `keys.rs`;
  `src/gui/widgets/transport_icons.rs`; `src/engine/music.rs` (`danger_now`, `danger_choice`, a
  choice's `length_s`); crate `settings.rs` (`MusicSettings::minutes`); tests
  `src/gui/pages/music/tests_v3.rs`, `src/engine/music_tests_v3.rs`
- Web: `web/pages/music.html` (the Now playing tab, the bar's controls as our own SVG icons, named and
  greyed), `web/shared/transport-icons.js`; test `scripts/tests/music-web.test.js`

### The score player: written music stored as MEI (rung 1, 2026-11-20)
The goal of 2026-11-16 ("save orchestral music in a file format everyone can easily modify"), with MEI
approved 2026-11-20 ("MEI sounds right unless there's better"; docs/design/score-player.md). Our own
reader of MEI (the MEI Basic 5.1 core MuseScore reads and writes, and the full-MEI spellings of the
same things): notes, rests, whole-bar rests, chords, durations with dots, tuplets (nested, exact
fractions), ties (`@tie` and the `tie` element, joined into one sounding note), the key signature and
the bar's accidentals worked out as a musician reads them (MEI Basic has no `accid.ges`), quarter
tones, transposing staves, several staves and layers, tempo marks at their beat, dynamics and `vel`,
and lyrics (`verse`/`syl` with their word positions, kept with their note's id and time: the
sing-along's hook); an unknown element is skipped and counted, never a crash. A timeline in seconds
plays through the same score as the composer (`ScoreEngine::written`: the same voices, reverb,
level and limiter), sample accurate, at the person's tuning, resting then playing again. Pieces are
data (`data/music/scores/index.ron` and one `.mei` each); the first is the Ode to Joy theme with
Schiller's words, written by the project by hand (CC0). The Music page's Written music list plays and
stops a piece (`MusicSettings::written`), and Settings > Music says what plays in the page's words.
- Native: `crates/humanity-music/src/mei.rs` (the reader), `written.rs` (the timeline and the
  player), `scores.rs` (the index), `score.rs` (`ScoreEngine::written`), `src/engine/music.rs`
  (`load_written`, the build and the takeover), `src/gui/pages/music/written.rs` (the list)
- Data: `data/music/scores/index.ron`, `data/music/scores/ode_to_joy.mei`
- Tests: `crates/humanity-music/src/tests_written.rs` (each element, a dotted quarter at 90 landing at
  sample 48,000 in the rendered sound, the tuning counted in the sound, the music loudness target,
  no allocation, the shipped score read with nothing skipped), `src/gui/pages/music/tests.rs`
  (`the_written_pieces_list_plays_and_stops_a_piece`)

### The score player, rung 2: three public-domain pieces and how they are played (2026-11-20)
Repeats and endings played in the order written (`|:`, `:|`, first and second endings, a run of
endings ending the repeat), grace notes taking their time from the note after them (an appoggiatura
half of it, a slashed one at most a 32nd, `grace.time` when given), octave lines moving the notes under
them, fermatas holding their moment twice its length (the tempo map slows there), hairpins and "cresc."
words moving the loudness to the next dynamic (or one step on), `sf`/`fp` accents, articulations
(staccato held half, tenuto all, accents struck harder), measured tremolos playing their strokes, a
staff's part (`data/music/parts.ron`) played on the best installed recording of it, and the written
piece drawn in the Music page's piano roll. Three pieces converted from public-domain Mutopia
Project LilyPond files with our own converter (`scripts/ly-to-mei.js`): Für Elise (Breitkopf 1888),
Grieg's piano In the Hall of the Mountain King (University Society 1918) and the first movement of
Beethoven's Symphony No. 5 (Breitkopf 1862-1865, twelve staves, 502 bars), each credited beside it on
the Music page and in data/credits.ron.
- Native: `crates/humanity-music/src/mei.rs` (repeats, graces, spans, fermatas, dynamics, tremolos),
  `written.rs` (`TempoMap::with_holds`, held lengths), `sheet.rs` (`Sheet::from_timeline`),
  `scores.rs` (parts, provenance, `written_parts`, `point_staves`), `src/instrument_packs/score.rs`
  (`attach_with`), `src/engine/music.rs` (`build_with`), `src/gui/pages/music/view.rs` (the roll),
  `src/gui/pages/music/written.rs` (the credit)
- Data: `data/music/scores/fur_elise.mei`, `mountain_king.mei`, `beethoven_symphony5_1.mei`, their
  lines in `index.ron`; `data/credits.ron` (Mutopia)
- Tools: `scripts/ly-to-mei.js` and `scripts/ly-to-mei.pieces.json` (each source file's SHA-256)
- Tests: `crates/humanity-music/src/tests_written2.rs` (each rung-2 element), `tests_scores.rs` (the
  three pieces' bars, lengths and openings), `scripts/tests/ly-to-mei.test.js` (the converter),
  `src/instrument_packs/library_tests.rs` (`a_written_staff_plays_the_recording_of_its_part`),
  `src/gui/pages/music/tests.rs` (`the_music_page_credits_each_written_piece_and_draws_the_one_playing`)

### Sound levels: each shipped sound's own level (2026-11-06)
Settings > Audio > "Sound levels": every sound the game ships (each `data/sounds.toml` entry whose
file exists), grouped by kind, each with its name by key (`sound_names.<id>`), a level slider from
-24 to +12 dB (0 = as the app plays it, on top of "Even out loudness"), Play (heard at that level
through the game's own one-shot path) and Reset; a search box and Reset all. The levels are the
person's, kept in `config.json` (`sound_levels`, by sound id); `data/sounds.toml` stays the shipped
default. The website plays only notification sounds, so its mirror lists just those (kept in the
browser, `hos_sound_levels`; a level past the `<audio>` element's volume goes through Web Audio).
- Native: `crates/humanity-core/src/audio/sound_levels.rs` (the held levels), `audio/mod.rs`
  (`one_shot` and `preview` apply them; `AudioManager::without_device` for tests on kira's mock
  backend), `src/gui/pages/settings/sound_levels.rs` (the section and `play_preview`), `src/config.rs`
- Web: `web/shared/sound-levels.js`, Settings > Audio & Video > Sound levels (`web/pages/settings.html`),
  `web/chat/chat-notify.js` (`playSound` plays at the level)
- Buses (2026-11-07, BUG-265): the game plays every catalogued sound on its catalogue bus, as Play
  does (`src/engine/sfx.rs`); a NOTIFICATIONS volume (Settings > Audio > Volumes, `AppConfig::
  notifications_volume`) carries every notice's chime, so turning the clicks down never silences
  one; the "ambient" bus follows the ambience volume.

### Free instrument library: the core set, downloadable packs, Settings > Audio > Instruments (2026-11-06)
Real recorded instruments for the live score (`docs/design/music.md` rung 6, section 23), all public
domain (CC0): FreePats' Upright Piano KW, VCSL, VSCO 2 Community Edition and Karoryfer's Black And
Green Guitars, and since 2026-11-07 Jeff Learman's steel pan, FreePats' Hang and Karoryfer's Big
Rusty Drums, downloaded once to the dev machine (`docs/reference/instrument-sources.md`, licence
texts in `docs/reference/instrument-licences/`). `just instrument-packs` keeps the samples each
instrument needs, MEASURES each one's pitch (so the library's real tuning is recorded; nothing is
retuned on disk, the engine plays each at the rate for A = 432 or 440) and encodes Ogg Vorbis: a
small core set ships in the app (piano, harp, vibraphone, glockenspiel, tubular bells, wine glasses,
violins, cellos, a steel pan, a bass drum), and five packs (keys, strings, mallets and bells with the
steel pan, guitars, percussion and deep drums with the big mallet toms and the Hang, which plays only
its own nine notes) are one checked archive each, GitHub release assets the operator uploads. Settings >
Audio > Instruments lists them like the star catalog's tiers: what each holds, its size, its licence
in plain words, installed or not, Download / Remove with progress, and what the music plays for each
part now. Each pack is checked against its SHA-256 before it is unpacked; a damaged one is refused.
For each part of the score the best instrument installed plays, and its synthesised voice when none
is (`data/music/parts.ron`), so the music always plays. Decoded samples obey the "turn off all
reuse" switch. The score plays them through its sampler voice (`src/instrument_packs/score.rs` attaches them by part).
**The 2026-11-13 batch** (the research list, approved): the core set gains a button accordion, a
ukulele, a small electric bass, a small jazz guitar, a dozen LMMS hits and risers and 207 AKWF
single-cycle waves kept as plain PCM (wave sets, `data/music/waves/`, for the synthesiser's wavetable
rung; nothing plays them yet); six more packs: Band and jazz (Sneakybass, alto and baritone saxes,
War Tuba, Fashionbass, the honky-tonk Piano FB, a jazz guitar), Brushes and jazz drum kits (Virtuosity,
Swirly), Folk and world (bagpipe, steel pan version 2), Synth waves (all 4,358 AKWF waves), and two
credited CC BY packs, Electric pianos (Greg Sullivan) and Choir (epic-choir), credited on the Credits
page and in their licence lines. 37 new parts wait marked `not_used_yet` until a genre names them.
**The full packs (2026-11-13**, the operator: "I'm interested in having all the instruments"): Keys,
Strings, Mallets, Guitars, Percussion and Folk at version 2 and a new Orchestral winds and brass pack
hold the WHOLE of VSCO 2, VCSL, Big Rusty Drums, Black And Green Guitars, the full KW piano, the Hang,
jSteelDrum 1 and the Martin: 417 instruments, every way of playing, velocity layer and round robin, up
to 30 s a sample, 649 MiB in all (`music.md` section 23). The catalog records each instrument's layers,
round robins, samples and seconds and which core instrument it is the whole recording of (`full_of`);
Settings folds a set of more than 12 instruments under a counted header.
**Streaming (2026-11-14):** a recording longer than 2 s that a note plays straight through keeps only
its first half second in memory and streams the rest from disk through one of 32 rings, decoded just
ahead of the note on a worker thread (`humanity_music::stream`, `data/music/streaming.ron`); a note that
cannot stream plays its attack and fades, never a click. The full Steinway part: 452.0 MiB whole, 14.6
MiB streamed. Settings says each installed set's memory while its parts play (and held whole), the Dev
page's music card the playing score's memory and how many notes stream (`music.md` section 23).
- Native: `src/instrument_packs/` (catalog, definition, install, library, memory, samples, tar, ui,
  waves), `crates/humanity-music/src/stream.rs` and `decode.rs`, `src/gui/pages/settings/instruments.rs`,
  `instrument_packs::ui::tick` in `src/lib.rs`
- Data: `data/music/packs.ron` (generated), `data/music/parts.ron`, `data/music/streaming.ron`, `data/music/instruments/*.ron`
  and `data/music/samples/<id>/` (generated core set, each with `LICENSE.txt` and `source.ron`)
- Tools: `scripts/instrument-packs.js`, `scripts/instrument-recipes.json`, `scripts/lib/sevenzip.js`
  and `lzma.js` (FreePats' .7z), `scripts/serve-instrument-packs.js` (try packs on 127.0.0.1);
  upload recipe in `docs/ai/release.md`, "Instrument packs"
- Web: none yet (the website plays no music until music.md rung 9)

### Models with their own metal, gloss and relief, and machine models made by scripts (2026-12-22)
A machine or a piece of furniture whose file says how rough and how metal it is now draws that way
(`docs/design/blender-models.md`): chrome reflects the room it stands in and the ceiling panel as the
square it is, enamel has a sheen, and a relief catches the light. The first model of our own is the
washing machine, 9,948 triangles from a 50-line script that Blender runs in the background, CC0; players
never need Blender. Thirty-one more followed on 2026-12-23: the homestead's shower, water heater, kitchen sink,
toilet, basin and server, the respawner, composter, air handler and watering box, the trunk's two boards, the workbench, refinery, recycler, rolling mill, three printers, battery bank, carbon
dioxide scrubber, water tank, purifier and the refuge's canisters, bottle and valve under it, and a single bed, stove, oven, sewing machine and wood
stove for other homes. The living room's furniture is ours too, in oak with a grain: the double bed, nightstand,
wardrobe, desk, chair and low table, with the pantry cupboard, the steel fridge and freezer, the couch, the
bookshelf, the low shelf and the dining table of other homes, and the refuge's steel benches. Furniture detail's Simple level halves the new pictures too, and Boxes draws none.
A model may have several materials, glow by itself (a lit display) and have clear glass you see through
(2026-12-23). Every model's, plant's and tree's picture has all its smaller copies, so nothing sparkles
far away, and a leaf sheet's copies keep as much leaf as the sheet.
- Native: `src/renderer/model_materials.rs` (type 30), `src/assets/model_pictures.rs`,
  `src/engine/machine_models.rs` (a home's files read several at a time), `src/renderer/room_probes_gpu.rs`
  and `bounced_light_detail.rs` (the rooms' faces), `src/renderer/light.rs` (`RoomLight::panel`)
- Shaders: `assets/shaders/pbr/86-shiny.wgsl`, `85-room-gi.wgsl` (`gi_room_seen`), `90-fragment-main.wgsl`
  (type 30), `assets/shaders/room_probes_update.wgsl`
- Data: `data/lighting/light_types.ron` (`panel_m`), `data/machines/*.ron` (`model:`)
- Assets: `assets/models/machines/` (`SOURCE.md`, `manifest.json`, one folder a model)
- Tools: `scripts/blender/` (`build.js`, `hos_model.py`, `surfaces.json`, `models/*.py`); `just blender-models`
- Tests: `scripts/tests/blender-models.test.js`, the `model_materials`, `machine_models` and `model_pictures`
  lib tests, `what_a_shiny_model_reflects_is_guarded_by_its_switch_and_its_type`
- Web: none (the website draws no 3D home)

### NVIDIA SimReady props: real-scale furniture, fixtures, tools and safety gear (2026-11-09)
The project's first 3D models that are not CC0 (`docs/design/simready-props.md`; licence research
`docs/reference/findings/2026-11-08-nvidia-simready-assets.md`): 40 of NVIDIA's CC BY 4.0 SimReady
Assets ship in the app (`assets/models/simready/`), and the 6 Medical Bay ones are the first
downloadable model pack. `just simready` converts each OpenUSD package with the installed Blender's
own `pxr` (extract), simplifies it and bakes its many materials onto one texture set (base colour,
normal, ORM; Cycles, fixed seed), then packs ONE GLB per model in node (mesh 0 the baked model, mesh
1 a quarter-triangle distance version, then its collider hulls), with NVIDIA's `LICENSE.txt` byte for
byte, a `SOURCE.md` of every change and a `physics.ron` of its UsdPhysics values; `check` rebuilds
and compares every byte. Every model passed a brand and emblem check first (eight repainted: maker
names, logos, two certification marks, and a red-and-white cross turned to the ISO 7010 green, plus
three names moulded into the geometry painted out of the bake itself; one dropped). Catalogue rows: the toilet, bathroom sinks, both workshop benches, the tool storage, the
mushroom humidifier, pantry and workshop shelving and the Commons serving counter, plus 35 new rows
(kitchen and bathroom props, hand tools, a bench vise, lamp and multimeter, a step ladder, a
workshop cabinet, a fire extinguisher and its stand, a first aid kit, storage, and the Medical Bay).
The walk-up card of each carries a one-line credit (a prop with nothing else to report shows its
name until looked at). Settings > Graphics > Furniture detail (Auto, Full, Simple, Boxes) shows each
level's measured video memory (textures and meshes) and warns when the card is short. Every machine
model now stands centred on its placement (`GltfCpuMesh::centre_footprint`: the Kenney furniture was
drawn from its corner), and a model read decodes only the picture it draws.
- Native: `src/assets/model_physics.rs`, `src/model_packs/` (catalog, ui), `src/gui/furniture_detail.rs` (+ the engine's rebuild, `src/engine/furniture_detail.rs`),
  `src/engine/home_meshes.rs` (`build_machine_bodies`), `src/gui/pages/settings/furniture.rs`
- Data: `data/machines/home.ron`, `ship.ron` (rows), `data/models/packs.ron` (generated),
  `data/gui/furniture_detail.json`, `data/credits.ron` (`nvidia_simready`)
- Assets: `assets/models/simready/<model>/` (GLB, LICENSE.txt, SOURCE.md, physics.ron), `manifest.json`,
  `assets/models/LICENSE-nvidia-simready.md`
- Tools: `scripts/simready/` (`fetch.js`, `build.js`, `extract_usd.py`, `bake_lods.py`, `bake-run.js`,
  `pack.js`, `repaint.js`, `review-sheet.js`, `find-blender.js`, `starter-set.json`); `just simready`
- Tests: `tests/simready_lint.rs`, `scripts/tests/simready-pack.test.js`, `model_physics` and
  `model_packs` lib tests, `config::every_offered_furniture_detail_survives_a_restart`,
  `gui::furniture_detail` tests, `hud::walk_up_card_tests`,
  `crossing_tests::assets::every_modelled_machine_in_the_home_is_drawn_centred_on_its_placement`
- Web: none (the website draws no 3D home); the Files page's 3D viewer opens the GLBs

### Embeddable AI, rung 1: the engine skeleton and the door, with no model (2026-11-09)
AI is optional, never required (the operator, 2026-11-09; `docs/design/embeddable-ai.md`, section 14
item 1). The app holds NO model and NO runtime: what will run a model is the AI engine,
`humanity-ai.exe`, a separate program in `crates/humanity-ai-engine/` with a workspace of its own
(never a member of the app's, never a dependency; `just ai-engine` builds it). Rung 1's engine has no
runtime: `--fake` answers with scripted lines and timing (prompt reuse, cancel, memory, speech and a
label photo all stood in), and without `--fake` it refuses every model request in words. The two talk
over the engine's standard input and output, one JSON message a line, every message carrying the
protocol version (`crates/humanity-ai-protocol/`); a mismatched engine is refused with words. The
app's client starts the engine on demand by its full path, with pipes (no socket, no listener), no
console window, at below-normal priority, inside a Windows job object that caps its memory, ends it
with the app (even a crashed one) and keeps a crash quiet; it stops it after five idle minutes; a crash
falls back at once, the next request restarts it, and two failures in a row stop automatic restarts
until Try again; the Dev page's reuse switch reaches it. Settings > AI says "No AI is installed.
Everything in HumanityOS works without it.", what that means, this computer's memory, cores, AVX2,
graphics card and free space in plain words, and one card per later AI choice (talking characters Rich
and Quick, the helper on strong and mid computers, the computer voice and its small model) with what
it needs, whether this computer has it, and what works instead. Dev > AI drives the fake engine
(start, stop, stop as a crash, Try again, a test question streamed word by word, status, the job and
priority and memory against the cap, counters, the reuse switch's effect) and pretends less free
memory so every notice can be seen. No downloads yet (rung 2).
- Native: `src/ai/` (`client.rs`, `job.rs`, `hardware.rs`, `choices.rs`, `paths.rs`, `shared.rs`),
  `src/gui/pages/settings/ai.rs`, `src/gui/pages/dev_ai.rs`
- Crates: `crates/humanity-ai-protocol/` (serde types, in the app under `native` only),
  `crates/humanity-ai-engine/` (the engine program; its own `Cargo.lock`)
- Data: `data/ai/choices.ron` (the choices and their needs), `data/i18n/en.json` (`ai.*`, `dev.ai.*`),
  `data/glossary.json` (AI, AI engine, AI model, computer voice, AVX2), `data/gui/navigation.json` (Dev > AI)
- Tests: `tests/no_ai_in_app_lint.rs` (in `just lints`: no model runtime in the app's manifests or
  Cargo.lock, no model file in data/ or assets/), `src/ai/client_tests.rs` (the real fake engine over
  pipes: on demand, in its job at below-normal priority, ended with the job, the memory cap, crash and
  the two-failure rule, another protocol refused, idle stop, the reuse switch), `src/ai/hardware_tests.rs`,
  the protocol's lib tests, `just ai-engine test`, `scripts/tests/check-crate-layers.test.js` (a crate
  with a workspace of its own)
- Snapshots: `just snapshot settings_ai`, `settings_ai_low_memory`, `dev_ai`
- Web: Settings > AI in `web/pages/settings.html` says AI is optional and desktop-only, and why

### Embeddable AI, rung 2: the catalog, downloads, checks and removal; llama.cpp and Granite 4.0 1B (2026-11-09)
AI a person can actually choose, download, use and remove (`docs/design/embeddable-ai.md`, section 14
item 2). The engine gains llama.cpp behind its `llama` cargo feature (CPU only; one
`ggml-cpu-<level>.dll` per processor generation, the best chosen at start; built from the pinned
llama.cpp source of the crate llama-cpp-sys-2 0.1.161 through the engine's own C door, `shim.c`, with
the CMake inside Visual Studio's Build Tools): load, a reply streamed in whole characters with cancel,
max_tokens and an optional GBNF grammar, unload, a status with its real committed memory, prompt reuse
that obeys the reuse switch. `just ai-engine package` makes the stored, licensed zip
(`humanity-ai-engine-v1-windows-x64.zip`). The app compiles in `data/ai/catalog.ron` (written by
`just ai-catalog` from its recipe: every file's size and SHA-256, Granite's equal to IBM's own; files of
2 GiB or more in parts, over 2,000,000,000 bytes since 2026-11-11), and Settings > AI shows, before anything downloads, each downloadable model's
size (the engine's added the first time: it comes with the first model and goes with the last), source
and licence (its full text opens on the card); Get downloads in the background with progress, Stop
keeps what arrived and Get carries on with an HTTP Range request, every file is checked (a mismatch is
deleted and said in plain words), parts are joined and checked whole, the engine is unpacked from its
checked zip; Remove deletes a model (the engine with the last), Remove all AI lists exactly what goes
and that it cannot be undone, then deletes the `ai` folder. Dev > AI's "Send a test question" goes to
the installed engine and Granite (checked byte for byte before its load, the job object's cap raised to
its need plus 512 MB, 4 threads on a 6-core PC) and streams Granite's answer.
- Native: `src/ai/` (`catalog.rs`, `install.rs`, `models.rs`, `zip.rs`; `client.rs` gains
  `set_memory_cap`, `shutdown_now`, a real `load`), `src/gui/pages/settings/ai.rs`, `src/gui/pages/dev_ai.rs`
- Engine: `crates/humanity-ai-engine/` (`build.rs`, `crates/humanity-ai-engine/src/llama/` with `shim.c`,
  `crates/humanity-ai-engine/src/real.rs`, `crates/humanity-ai-engine/src/text.rs`, `crates/humanity-ai-engine/src/memory.rs`; `llama-src/` pins the llama.cpp source), `scripts/ai-engine.js`
  (`just ai-engine build|test|check|package|measure`)
- Data: `data/ai/catalog.ron` (generated), `data/ai/licences/` (apache-2.0.txt, llama.cpp-mit.txt),
  `data/credits.ron` (llama_cpp, llama_cpp_rs, granite_4_0_1b), `data/i18n/en.json` (`ai.card.*`,
  `ai.download.*`, `ai.remove_all.*`, `ai.licence.*`, `dev.ai.brain*`, `dev.ai.loaded*`)
- Scripts: `scripts/ai-catalog.js` + `scripts/ai-catalog-recipe.json` (`just ai-catalog [--stage DIR]`),
  `scripts/check-ai-catalog.js` (in `just preflight`), `scripts/serve-ai-files.js` (a loopback server
  with Range, for trying downloads before an upload; with `HUMANITY_AI_CATALOG` and
  `just ai-catalog --print --base-url http://127.0.0.1:<port>/`)
- Tests: `src/ai/install_tests.rs` (the built-in catalog; its rules; install, resume with Range,
  refusal and deletion of a mismatch, parts joined and checked whole, Remove and Remove all leaving
  nothing, the zip read strictly, brain threads; and the ignored `granite_through_the_app_end_to_end`),
  the engine's llama tests (`just ai-engine test`), `scripts/check-ai-catalog.js`
- Snapshots: `just snapshot settings_ai` (Granite not installed, its licence open),
  `settings_ai_installed` (installed, Remove all AI's confirmation)
- Release files: the `assets-ai-1` release (the top-level session uploads; `just ai-catalog --stage`
  prepares exactly its files and the `gh release create ... --latest=false` command)

### Embeddable AI: Ministral 3 3B, the Rich brain for talking characters (2026-11-11)
The operator, 2026-11-11: "setup ministral". Mistral AI's own text-only GGUF
(`Ministral-3-3B-Instruct-2512-Q4_K_M.gguf`, 2,147,023,008 bytes, SHA-256 Mistral's own) is a downloadable
model beside Granite: the Rich choice of Talking characters (`data/ai/choices.ron` `characters-rich`), the
stronger brain beside Granite's Quick one. The pinned llama.cpp runs it unchanged (architecture
`mistral3`); measured on the operator's PC at 4 threads and below-normal priority: 2.2 s load, about
2.1 GB committed, 54 to 57 tokens a second reading a persona and 12 to 14 writing (design 9.3a). Its
catalog row comes from the recipe with the Apache 2.0 text and the finding's credit README beside the
file; it goes up to `assets-ai-1` in two parts, because any file over 2,000,000,000 bytes is now split
(7% under GitHub's 2 GiB; the recipe's `part_bytes` and the app's `PART_LIMIT`, held equal by
`scripts/check-ai-catalog.js`). Settings > AI's Rich card shows its size, maker (Mistral AI) and
licence before anything downloads. The engine's prompts never use the GGUF's own default system message
(the finding's condition), and the talk card itself is rung 3.
- Data: `scripts/ai-catalog-recipe.json` (the row), `data/ai/catalog.ron` (regenerated with
  `just ai-catalog --keep-engine`, which keeps the published engine zip's row), `data/credits.ron`
  (`ministral_3_3b`), `CREDITS.md`, `LICENSES.md`
- Scripts: `scripts/ai-catalog.js` (`--keep-engine`; `--stage DIR --add ID` stages only the files to add
  to the published release and writes the `gh release upload` command), `scripts/check-ai-catalog.js`
- Tests: `ministral_loads_and_answers` (the engine, `just ai-engine test`; SKIPPED in words without the
  file), `ministral_installs_in_its_parts_from_a_loopback_server` (`src/ai/install_tests.rs`)
- Snapshot: `just snapshot settings_ai` (both models' cards, nothing downloaded)

### Embeddable AI, rung 3: the talk card, written for everyone and AI for those who chose it (2026-11-12)
The card the operator approved on 2026-11-11 (`docs/design/embeddable-ai.md`, section 14 rung 3 as
built). Walk up to a crew member, look, press E: their name, job and what they are doing; their line;
and WRITTEN choices from data per role and person: Talk about (the ship, their job, the cause,
directions), Work (the quests they offer, with their state, and Take it on), Trade (only someone who
trades), Show me the way (the game guides you there, the Map's Guide me: a ring on the next turn,
with the place's name and the metres left, until you arrive), Goodbye. Works whole with no AI installed. With a brain installed (Granite or
Ministral) and "Written lines and Say anything" chosen in Settings > AI, a "Say anything" box: the
character answers in its persona from the project's own prompt, in the fixed shape (the line and at
most one action the card grants, offered as a button the player clicks), through the filter on every
streamed piece, with the AI tag on every AI line, and falls back to its written lines on any failure,
refusal or timeout, in words. The model is checked, loaded and handed the persona when the card opens
(warm-up). Local only. The AI engine 1.1.0 formats Ministral in its own `mistral-v7-tekken` shape;
Settings > AI offers the engine update to anyone whose models came with 1.0.0; and with nothing
installed the card offers AI once.
- Native: `src/gui/talk/` (`mod.rs` the card's state and choices, `book.rs` talk.ron and crew.ron,
  `chat.rs` the box and the engine, `card.rs` drawing), `src/ai/talk.rs` (prompt, grammar, shape check,
  grants, filter, counts), `src/engine/talk.rs` (the way on the HUD, the talk IPC), `src/ai/models.rs`
  (`pick_brain`), `src/ai/install.rs` (`update_engine`), Settings > AI (`src/gui/pages/settings/ai.rs`:
  How characters talk, Which AI model, the engine update), Dev > AI's talk counts,
  `crates/humanity-systems/src/quests/mod.rs` (`DestinationDef::target`)
- Engine: `crates/humanity-ai-engine/src/llama/shim.c` (`hai_template_for`), the fake's talk shape
- Data: `data/npc/talk.ron`, `data/npc/crew.ron` (`persona`), `data/ai/prompts/character.txt`,
  `data/ai/filter.ron`, `data/ai/catalog.ron` (engine 1.1.0); words under `talk.*` and `ai.talk.*`
- Settings: `ai_talk_mode`, `ai_brain`, `ai_talk_offer_dismissed` (config.json)
- Rig: `just ai-talk` (`scripts/ai-talk-rig.js`, timing), `debug/talk_request.json`
- Tests: `src/ai/talk_tests.rs`, `src/gui/talk/tests.rs`, `an_engine_update_keeps_the_models_and_drops_the_old_engine`,
  `the_fake_answers_the_talk_cards_shape` and the Tekken check in `ministral_loads_and_answers` (engine)
- Snapshots: `just snapshot talk_card`, `just snapshot talk_card_ai`
- The ship's real places (2026-11-13, prompt version 2): the persona lists the zones aboard with their
  rooms, which zone joins which and the places outdoors, from the data "Show me the way" resolves
  (`gui::talk::place_map`, `ai::talk::PlaceMap`, `ShipPlaces`' zones, joins and districts), and the
  filter stops a line naming a place the ship does not have (`data/ai/filter.ron` `place_words`, the
  rule "place"), falling back to a written line

### ECS (hecs)
System trait, SystemRunner, 20+ components, per-frame tick.
- Native: `crates/humanity-core/src/ecs/systems.rs`, `crates/humanity-core/src/ecs/components.rs`

### Hot-Reload
File watcher (notify) invalidates asset cache per frame.
- Native: `crates/humanity-core/src/hot_reload/`, `src/assets/mod.rs`

### The registries live: save a data file, the running game reads it (hot reload rung 1, 2026-12-11)
Every file the game's registries are read from (items, recipes, plants, skills, status effects, creatures, containers, quests, trade goods and the rest: whatever `load_data_registries` and `load_crafting_recipes` read, reported by the load itself) is read again about 300 ms after a save, on a worker thread (the load costs about 200 ms in a debug build, so the frame never waits; the first frame that finds it finished swaps it in). A saved file that does not read is refused: nothing is swapped, the game keeps what it had, and one toast and Settings > Data name the file, the line and why (BUG-675: one message a save, however many readers met it, `src/gui/unread_files.rs`). Settings > Data, "Live data files": how many files are watched, what the last reload did, "Reload data files now". The dev verb `{"reload_data":"1"}` and the MCP tool `game_reload_data` reload and answer. Design: `docs/design/hot-reload.md` section 2.
- Native: `src/engine/registry_reload.rs` (+ `_tests.rs`), `crates/humanity-core/src/embedded_data.rs` (`reporting`, `LoadReport`, `settle_builtin_copies`), `crates/humanity-core/src/hot_reload/data_store.rs` (`absorb`), `src/engine/registries.rs` (`seed_registry_state`), `src/gui/pages/settings/data_reload.rs`, `src/engine/verbs.rs` (`ReloadData`), `src/engine/mcp/tools.rs` (`game_reload_data`)
- Copies that follow: the Crafting page's recipes, quality grades and tap litres, the Inventory card (`GuiState.prefs.item_registry`, no longer its own items.csv parse), the Cheats page's species, the fleet's prices, the trading post's list (`registry_reload::mirror`)

### The home live, and AI watch: build the home by editing its files while you stand in it (hot reload rung 3, 2026-12-12)
Saving the home's design (`data/homes/<kind>.ron`), the generated ship's shared places (`data/ship/shared_places.ron`; until 2026-12-18 the seed ship's file, deleted with it) or the household's machines (`data/machines/<file>.ron`, the ship machines it names and the machine catalog `data/machines/catalog.ron`) rebuilds the home in the running game where the player stands, about 300 ms after the save, with the build editor's own rebuild; a file that does not read, or a design that no longer fits its plot, is refused with its reason (toast, game.log) and the home stays as it was. Offline, where the data files are the home (the Dev play mode, or no home of the character's own); it waits while the build editor is open. The Dev page's AI watch card lets an AI session on this computer look at the game (the world without the interface, the player, the home, the logs, the frame costs) while it builds; off at every start. `just validate-data` reads every home file the same way with no game running. docs/design/live-building.md.
- Native: `src/engine/home_reload.rs` (+ `_tests.rs`), `crates/humanity-ship/src/ship_structure.rs` (`HomeDesign::parse`, `ShipStructure::load_ship_file`: the generated ship made again), `src/engine/hot_reload_gates.rs`, `src/engine/verbs.rs` (`reload_data` reads the home too), `src/engine/mcp/` (watch mode, `tools::WATCH_TOOLS`), `src/gui/pages/dev.rs` (`draw_watch_card`)
- Dev: `scripts/mcp-server.js` (never closes a watched game), the MCP tool `game_reload_data` (the home's sentence beside the registries')

### Homes on the ship: plots (increment 1a of docs/design/ship-homes-and-logistics.md, v0.1442.0)
**Since 2026-12-18** (ship generator goal 3, on the operator's "Yes, delete them") the plots are the generated colony module's: twelve homestead plots, p1 to p12, on its first ring beside the shared places (`crates/humanity-ship/src/ring_plots.rs`, `data/ship/shared_places.ron`, docs/design/home-grid.md). The seed ship file below is deleted with its Commons, First Street, districts and cabin plots; this entry records the increment as it was built.
The ship and the home are separate files: `data/blueprints/ship_structure.ron` (removed)
holds the Commons, street-1, the corridors, 13 districts and a `plots` list
(twelve homesteads since 2026-10-04: p1 on the Commons and p2 to p12 down the
west side of First Street, which runs 1.1 km; `default_plot`; since increment 6, 2026-10-12,
also sixteen cabin plots, c1 to c16, on Cabin Block A east of the street's north end, and the
South Commons halfway down it); `data/homes/homestead.ron` holds the home design (23 room
zones, door, spawn); `data/machines/ship.ron` the Commons machines (zone-local).
Loading assembles the ship with "my home" at my plot's origin
(`ship_structure::load_and_assemble`); moving a plot moves the whole home, its
machines and its spawn. Plots and zones may not overlap; the E key builds only
inside your own plot (Dev exempt); outside Dev the ship's machines are
read-only. Dev mode has a Plots and Districts panel in Construction
(`src/gui/pages/construction/ship_tools.rs`). The relay hands out plots since 1b
(`src/relay/handlers/game_state.rs` `assign_home`, `src/relay/storage/plots.rs`), and since
increment 6 a plot of the kind the player's start asks for (next entry).

### Where you live: starts, the Cabin, one save per world (ship homes increment 6, 2026-10-12)
**Since 2026-12-18** (ship generator goal 3, on the operator's "Yes, delete them") the homestead is the only start: the Cabin, its block and the apartment start went with the seed ship. The rest of this entry (one save per world, the relay handing out plots, the Characters page) stands.
The kinds of home a player can start in are data, read by the relay and the game alike: Cabin
and Homestead offered (the Homestead the default), Apartment shown greyed until there is an
apartment block. Each row names its design, plot kind, households (Family/Solo now lives here,
per start), kit, storage, opening quest, whether the home has its own air, and which of the
homestead's world content it carries. The Cabin is one room of 3.15 x 2.5 m (7.54 m2 inside
its walls) with a single bed, nightstand, wardrobe, desk, chair and wall screen; sixteen of them
line Cabin Block A's hall, which has one shared washroom. The relay gives a joining player a
plot of the kind their `start` asks for and always keeps one already held; `game_home_request`
and `game_choose_home` say where you live there and let you choose while you hold none (answers
name only your own plot and the free counts). Your own home is `saves/offline_home.json` and
each server keeps its own save for you on this computer (`saves/servers/`), made fresh from the
start you choose there: only your name, look and outfit cross. A server's home is the shipped
design on your plot; a cabin breathes the ship's air and has none of the homestead's herd, wilds
or garden; an erased account's server save is set aside, never deleted. Choose it in Settings >
Gameplay "Where you live" (the household, for the live save), on the Home page (read only), and
in Characters (Play): "A new home" while your own home has no save yet, and the connected
server's card. The website's chat has a "Where you live" window (command palette).
**Characters relaid out (2026-11-02, docs/design/top-menu-and-game-pages.md section 5):** the
WHO and WHERE columns are shares of the window, the character stands in the middle of the stage
between them (a camera lens shift), the characters, homes and servers are small cards side by
side, the selected server shows its name, Connected, description and how many people with the
rest behind Server details, and the kinds of home are cards side by side, each with its first
sentence, the household choice where it belongs, Choose, and a "What it is like" fold; every word
by key. Tests: `showroom_tests.rs` (`the_picker_reads_evenly_at_the_operators_size`,
`the_stage_keeps_its_room_at_every_size`, `every_control_on_the_picker_answers_a_click`,
`the_character_stands_in_the_middle_of_the_stage`).
- Data: `data/homes/starts.ron`, `data/homes/shipped/cabin.ron` (removed; the player's copy `data/homes/cabin.ron` (removed)), `data/machines/cabin.ron` (removed), `data/places/cabin_seed.json` (removed), `data/asteroids/belt.ron`, `data/blueprints/ship_structure.ron` (removed; `cabins-1`, c1 to c16, `commons-2`), `data/blueprints/zone_types.ron`
- Native: `crates/humanity-ship/src/starts.rs` (`Starts`, `HomeAnswer`, `refusal_words`), `src/engine/save_slot.rs` (`wanted`, `fresh_save`, `follow`, `home_for`, `on_game_message`), `crates/humanity-systems/src/persistence/live_save.rs` (`ActiveHome`, the choices waiting for a fresh save, `set_aside_erased`), `src/save_load.rs` (`apply_onto_running_world`, `starting_kit`), `crates/humanity-systems/src/persistence.rs` (`SaveSlot`, `slot_path`, `ShipPlace`, `ShipMeals`), `src/engine/home_plot.rs` (`add_join_fields`, `guest_arrival`), `src/engine/world_load.rs` (`refresh_home_content`), `crates/humanity-ship/src/ship_space.rs` (`air_spaces_for`), `src/gui/pages/where_you_live.rs`, `src/gui/pages/showroom.rs`, `src/gui/pages/settings.rs`, `src/gui/pages/homes.rs`, `src/engine/ipc.rs` (`choose_start`, `pairing`, `meal`, `water`, `home_session`)
- Server: `src/relay/handlers/game_state.rs` (`JoinHome`, `assign_home`, `HomeAssignment::add_to_welcome`), `src/relay/handlers/home_plots.rs` (`handle_home`, `answer_home`), `src/relay/storage/plots.rs` (`claim_plot`, `held_by`, `free_of`)
- Web: `web/chat/chat-home.js` (palette item `openWhereYouLive` in `data/commands.json`)
- Tests: `crates/humanity-ship/src/starts.rs`, `src/engine/save_slot_tests.rs`, `src/engine/save_slot_home_tests.rs`, `src/save_load_slot_tests.rs`, `src/gui/pages/where_you_live_tests.rs`, `src/gui/pages/showroom_tests.rs`, `src/relay/features.rs` (`a_cabin_and_a_homestead_on_one_ship`), `scripts/tests/chat-home.test.js`. Design: `docs/design/ship-homes-and-logistics.md` (increment 6 as built), `docs/design/ship-homes-increment-6-plan.md`

**Home layout checks and drawings (2026-11-13, the room program; docs/design/minimum-home.md section 15, rung 2).** A home design is checked as data and drawn from the same files: each plot tiled by its ground zones and the upper floor over its slabs and stairwell, every door on a wall between two rooms, every room reached from the street and the upper floor by a stair, every bedroom to England's space standard inside its walls (a double's room 11.5 m2 and 2.55 m wide, one double 2.75 m wide), every room lit and every light inside a room, no wall through a door, the game finding every room its zones name, every machine in its room, every open span along gardens. The space standard and the lights run on every shipped design (the homestead with each household, and the cabin) and on a copy broken on purpose; the rest run on a draft file through `a_draft_passes_every_check` until a shipped design keeps the room program's conventions. `node scripts/draw-homes.js <folder> [kind ...]` writes an SVG and a PNG per floor (street at the top) and the room table; `--file <draft.ron> --terrace N` draws a draft in the same shape. The house stair (`stairs_house`: 16 risers of 187.5 mm on 254 mm goings, 1.0 m wide) stays a structure type. The room program's six draft homes built with these (two homesteads on h1 and o1, four row houses on Row Street, 2026-11-13) were deleted on 2026-12-11 by the operator's decision; the one-person home is replanned in docs/design/minimum-home.md.
- Data: `data/blueprints/structure_types.ron` (`stairs_house`)
- Scripts: `scripts/draw-homes.js` (its test `scripts/tests/draw-homes.test.js`, in `just rig-tests`)
- Tests: `crates/humanity-ship/src/home_program_tests.rs` (the checks; `a_draft_passes_every_check` runs them all on a draft file)
- Finding: `docs/reference/findings/2026-11-13-shared-house-room-sizes.md`

**Open shell spans and fences on your plot line (2026-11-13, docs/design/home-grid.md section 17.6).** A body's shell can be OPEN along stretches of its perimeter (`HomeStructure::open_shell`, `OpenSpan`): the mesh draws only what marks the line (a mowing strip, a kerb, a low wall of its `height` and `thickness`), the eye sees across, and the walk keeps the line, except where two zones touch and are open over the same stretch, which join with no corridor (`ShipStructure::open_span_cuts`, `open_span_joins`, listed as doors in the door points and as exits by the relay). A zone whose purpose is "corridor" is a passage, a way through and no place to visit. A low fence (1 m) and a privacy fence (1.8 m) are buildable walls, and a wall laid along your own plot's line snaps onto it aboard, so a resident fences any boundary at the height they choose. Built for Row Street's row houses (an open green behind a terrace), which were deleted with the draft homes on 2026-12-11: no shipped zone or design uses an open span or a passage since.
- Data: the fences in `data/blueprints/basic.ron`
- Native: `crates/humanity-ship/src/home_structure.rs` (`OpenSpan`, `perimeter_pieces`, the mesh), `crates/humanity-ship/src/wall_collision.rs` (sight over an open span), `crates/humanity-ship/src/ship_structure.rs` (`open_span_cuts`, `open_span_joins`, `PASSAGE_PURPOSE`), `crates/humanity-ship/src/door_points.rs` (the open joins as doors), `src/relay/handlers/ship_world.rs` (open joins as exits, `quest_places`), `src/engine/planet_build.rs` (`onto_plot_line`)
- Scripts: `scripts/draw-homes.js` draws the open spans (`perimeterPieces`)
- Tests: `crates/humanity-ship/src/open_shell_tests.rs` (the edge winding, the mesh, sight and walk, the joins), `ship_world::tests::open_joins_are_exits`, `ship_world::tests::the_explore_quest_lists_no_passage`, `planet_build::plot_line_tests::a_wall_laid_along_your_own_plot_line_lands_on_it`, `scripts/tests/draw-homes.test.js`

**Neighbours lit and planted in the open view (2026-11-14, docs/design/home-grid.md section 17.6; docs/design/room-gi.md).** Seen from Row Street's open green (deleted with the draft homes on 2026-12-11), the neighbours' houses and yards had been near black (a neighbour is drawn without rooms, and indoors a surface takes its light from its room) and their yards empty (a neighbour draws no machines). Now every neighbour within 72 m of the eye (8 m of slack before it goes out) hands the room GI its design's rooms, moved to its plot, and its switched-on lamps: AMBIENT-ONLY rooms, each one colour worked out on the GPU every frame from the sky through its glass lid and its lamps' first arrival and bounce, never holding probes, and lamps that light only their rooms' ambient colour, never the fragment loop (no screen tile gains a light, no party wall leaks one, no shadow slot is spent); at most 256 neighbour rooms, whole plots nearest first, each plot one row of the room table that a fragment's room pick tests before walking its rooms (measured: the neighbours cost +0.2 to +0.5 ms of GPU at Row Street's vantages, from +1.2 to +2.4 ms with every room walked). Each neighbour design's planted yard is baked once at two levels by the garden's own worker (one merged mesh a design and level, the soil beds one more, the crop the showcase sows in each bed) and drawn at every neighbour plot near the eye, the near level within 30 m and a quarter of the clumps, each widened, out to 72 m: a draw a mesh a plot. Cosmetic only; nothing of a neighbour's garden is simulated, saved or sent. An open span's marking wall can be drawn thicker (`OpenSpan::thickness`, a brick and a half met Row Street's kerb beside each gate), and the explore quest lists no passage (`PASSAGE_PURPOSE`) as a place to visit. Showcase `{"neighbour_rooms":"0"}` turns the neighbours' light and gardens off (the same-boot A/B).
- Native: `src/engine/neighbour_rooms.rs` (which neighbours are lit, their rooms and lamps), `src/engine/plot_gardens.rs` (renamed from `neighbour_gardens.rs` 2026-12-20; the gardens' jobs, beds and draws), `src/renderer/room_probes.rs` (`room_ambient_with_unlit`, `ROOM_UNLIT_SHIFT`, `table_order`, `pick_room_counted`, `pack_plot`), `assets/shaders/pbr/85-room-gi.wgsl` (`gi_pick_room`'s plot rows), `src/renderer/room_probes_gpu.rs` (`set_room_gi_neighbours`, ambient-only rooms), `assets/shaders/room_probes_update.wgsl` (`cs_ambient`'s unlit first arrival), `src/engine/plant_pass.rs` (`GroupJob::cap_share`), `crates/humanity-ship/src/home_structure.rs` (`OpenSpan::thickness`), `src/relay/handlers/ship_world.rs` (`quest_places`)
- Tests: `room_probes::tests::an_unlit_lamp_lights_its_room_with_its_first_arrival`, `neighbour_rooms::tests::a_neighbour_s_room_is_lit_within_range_and_dark_beyond`, `neighbour_rooms::tests::a_fragment_outside_every_room_tests_each_plot_once`, `plot_gardens::tests::a_plot_s_garden_draws`, `plot_gardens::tests::a_design_s_garden_plan_is_its_garden`, `ship_world::tests::the_explore_quest_lists_no_passage`

**Gardens planted from garden plans (2026-12-20, docs/design/home-grid.md rung 9, "Real plants on the topside").** The operator, 2026-12-20: "We could also get orchards planted so it's not just glass. Might as well make the greenery area actually have plants." Every homestead's 34 x 34 m garden stood bare. A garden plan (`data/homes/gardens/<id>.ron`, Notepad-editable: blocks of soil beds sown with crops, trees and bushes standing alone, and rows of cane fruit on posts and wires) now says what grows there, and every plot nobody gardens draws it: the neighbours', and the player's own until they place a bed of their own in the garden. The first plan, the kitchen garden and orchard (one of the five a homestead can be dealt since 2026-12-21, below), holds 56 grow beds in columns of one crop and an orchard of dwarf figs, oranges, lemons and bananas with a hedge of raspberries along the street (minimum-home.md's "dwarf fig, citrus and banana"). The ring's shared cells got designs of their own the same day: the park (`data/homes/shipped/park.ron`: one green with a community orchard round its edges, two blocks of allotment beds and an open lawn, low walls a seat's height) and the neighbourhood commons (`data/homes/shipped/commons.ron`: a 23 x 12 m hall facing Main Street with a mess hall for about 78, parcel lockers and the notice board, a laundry, a tool shed and a first-aid room, on a green of fruit trees and kitchen beds), each with its garden plan; the generator places them as plots of kinds "park" and "commons". Drawn through the neighbours' levelled garden path: one merged mesh a garden and a level, two draws a plot. Since 2026-12-22 the garden is open to the street with no fence, as the operator chose ("I kinda prefer the open green area and then players that want a wall/fence can add one?", and "Agreed." for the grid's streets, home-grid.md question 14): the plot's line is a strip of concrete in the ground, and you walk onto your garden anywhere along it, from your own street over the metre of verge between them and from Main Street (`ship_structure::OpenGround`: a short front walk between two open edges is a path on open ground, with floor and air all round it and no gate or walls of its own). The four parks across Main Street are walked into the same way, by anyone (`ShipStructure::plots_walked_onto`; they were shut like a neighbour's home). Only the hens' grass keeps its fence there, and a fence on an open line now stops you (at Main Street one was walked through). The raspberries stand between two wires on posts of their own (a plan's `rows`: `TrainedRow`), to the sizes Iowa State University Extension gives.
- Data: `data/homes/gardens/kitchen_garden.ron`, `park_orchard.ron`, `commons_green.ron`; `data/homes/shipped/park.ron`, `commons.ron` (embedded beside the homestead, `embedded_data::SHIPPED_HOMES`); fig and banana recipes in `data/plants_visual.ron`
- Native: `crates/humanity-ship/src/gardens.rs` (`GardenPlan`, `for_design`, `placed`, `problems`), `src/engine/plot_gardens.rs` (renamed from `neighbour_gardens.rs`: `plan_beds` from the plan, `garden_job`'s lone plants, `own_unworked`, `planted_gardens`, `draws`)
- Tests: `gardens::tests::every_homestead_garden_is_planted`, `gardens::tests::a_plan_s_beds_are_sown_in_turn`, `gardens::tests::a_trained_row_has_posts_and_wires`, `gardens::tests::every_garden_plan_fits_its_designs`, `open_shell_tests::a_fence_on_an_open_line_is_not_walked_through`, `plot_gardens::tests::a_design_s_garden_plan_is_its_garden`, `plot_gardens::tests::a_lone_plant_is_one_plant`, `plot_gardens::tests::the_own_plot_shows_its_plan_until_gardened`, `plot_gardens::tests::a_plot_s_garden_draws`
- Vantage: `home-garden-noon` (tests/visual/vantages.json)

**The gardens stand on soil and grass, not the deck (2026-12-20, docs/design/home-grid.md rung 9's ground).** In the first rig picture of the planted gardens the orchard and beds stood on a white-grey floor, the design's own floor in its shell's steel, so a garden read as a pavement. A garden plan now names its `ground`: areas of the design's floor, each drawn in a look of `data/ship/looks.ron` (mostly `soil_on_steel_deck`, grass and soil in patches up to 30 m; the hens' run is `straw_and_earth`, straw over scratched earth, since 2026-12-22), so a person changes the colours in the ship's one looks file. An area may cover only an open garden of its design, an animals' run (room types `garden` and `ranch`) or the greenhouse its plan is for, never a house's rooms; on the player's own home, a room built where the garden was keeps its own floor. Every planted plot's ground, the player's own included whether or not they garden it, is one quad an area a centimetre over the floor, merged into one mesh a look and drawn at every distance (the floor under it is), its texture coordinates its ship metres so the patches run on from plot to plot instead of repeating at each. The homestead's ground covers its garden, the open grass beside the house and the hens' run; the park's its whole green; the commons' its green before the hall.
- Native: `crates/humanity-ship/src/gardens.rs` (`GroundArea`, `GardenPlan::ground_on`, `problems`), `src/engine/plot_gardens.rs` (`ground_meshes`, `prepare_planted`, `push_draws`)
- Data: `ground` in every plan in `data/homes/gardens/`
- Tests: `gardens::tests::a_garden_s_ground_stands_only_in_an_open_garden`, `gardens::tests::every_garden_plan_fits_its_designs`, `plot_gardens::tests::every_planted_plot_stands_on_its_ground`
- Vantage: `home-garden-noon` (tests/visual/vantages.json)

**Every neighbour's house has walls, a roof and colours of its own, and its greenhouses are planted (2026-12-22, docs/design/home-grid.md 13.1 and 13.6 rung 4).** The operator, 2026-12-22: "how difficult would it be to clone to all the other plots with a bit of variation so it's not all exactly the same? They just kind of look like cement slabs for houses." Each homestead but the player's own is dealt walls (timber, painted boards, lime render, brick, steel sheet or cob), a roof (green, solar on a gable or a shed, shingles or a steel barrel), a fence and one of twelve paints for its frames, edges and painted boards, by the same deal as its garden; a cob house never gets a steel roof, and no wall or fence is painted darker than brick, so none reads as black in the shade (2026-12-23). The roofs are real shapes standing on the house's flat ceiling, and every outside door and window has a frame. The finished pieces of all the neighbours are one mesh a look. The slabs seen from outside the ring were mostly the greenhouses' bare floors, 361 m2 a plot, so each greenhouse now has a floor and planted beds from a garden plan of its own, near, far and in the far pictures. Saving a finishes or recipe file draws the neighbours again at once.
- Data: `data/homes/finishes.ron`, `data/homes/variety/homestead.ron` (`walls`, `roof`, `fence`, `tint`, `unless`), `data/homes/gardens/under_glass_*.ron`, 15 rows in `data/ship/looks.ron`, and `part` and `roof_eaves` in `data/homes/homestead.ron`
- Native: `crates/humanity-ship/src/home_variety.rs` (`Finishes`, `Finishing`, `plot_finish`, `note_edit`), `crates/humanity-ship/src/home_exterior.rs` (`bake_roof`, `outside_frames`), `crates/humanity-ship/src/home_structure.rs` (`ShellPart`, `ShellGroup`), `crates/humanity-ship/src/neighbours.rs` (`bake`), `crates/humanity-ship/src/ship_looks.rs` (`painted`, `as_group`), `crates/humanity-ship/src/gardens.rs` (`GardenPlan::for_plot`), `src/engine/plot_gardens.rs` (`plot_plans`), `src/engine/home_reload.rs` (`poll`)
- Tests: `neighbours::tests::every_neighbours_home_wears_its_own_plots_finish`, `home_variety::tests::homes_side_by_side_seldom_share_walls_and_roof`, `home_variety::tests::what_never_goes_together_is_swapped_and_every_option_keeps_its_share`, `home_exterior::tests::every_roof_covers_its_house_and_stays_under_the_glass`, `gardens::tests::every_greenhouse_is_planted_and_its_doors_are_clear`

**Hedges and dry-stone walls between the homes (2026-12-23, docs/design/home-grid.md 13.1).** The gardens lie side by side, and what parted them was the same low boards everywhere. A plot can now be dealt, and you can pick for your own on the Home page, a clipped hedge or a dry-stone wall, half a metre thick, on the plot's edges; the fences inside the plot stay boards or wattle. Near you a hedge has leaves and a wall has its stones, each a shade of its own; far off each is its outline.
- Data: `fences` and `fence_shapes` in `data/homes/finishes.ron`, the `fence` choice in `data/homes/variety/homestead.ron`, `clipped_hedge` and `field_stone` in `data/ship/looks.ron`
- Native: `crates/humanity-ship/src/home_fence.rs` (`FenceShape`, `HomeStructure::bake_fence`), `crates/humanity-ship/src/home_structure.rs` (`ShellPart::Screen`), `crates/humanity-ship/src/home_variety.rs` (`Finishing::fence`), `crates/humanity-ship/src/plot_copies.rs` (`fence_pieces`), `src/engine/far_plots.rs` (`Worn::over`)
- Tests: `home_fence::tests::a_thick_fence_stands_on_every_edge_fence_and_nowhere_else`, `home_fence::tests::a_cut_leaves_a_gap_in_a_hedge`, `home_fence::tests::a_home_with_a_hedge_keeps_its_boards_inside_the_plot`, `home_fence::tests::no_bed_or_plant_stands_in_a_thick_fence`

**The homesteads' greenhouses are greenhouses (2026-12-22, docs/design/home-grid.md 13.1).** The operator, 2026-12-22: "Are those supposed to be the green houses? Should we have real green houses instead of cubes?" The four glass boxes of every homestead now stand on low solid walls, with walls of panes between bars and posts, glazed doors that slide on a rail, and pitched glass roofs with gutters, girders and ridge vents. How one is built is a data file (pane, bar, post and gutter sizes, bays, pitch), and a glass slab in Build Mode has a Roof choice, flat or greenhouse, with the way its ridge runs. Each greenhouse's room holds the air under its own roof.
- Data: `data/homes/greenhouses.ron`, `greenhouse` on a floor slab in `data/homes/homestead.ron`, material 11 in `data/blueprints/wall_materials.ron`
- Native: `crates/humanity-ship/src/greenhouse.rs` (`Builds`, `House`, `roofs`, `wall`), `crates/humanity-ship/src/home_structure.rs` (`wall_groups`, `meshes_around`), `crates/humanity-ship/src/door_panels.rs` (`PanelPlacement::pieces`), `src/gui/pages/construction/storeys.rs` (`draw_greenhouse_roof`)
- Tests: `greenhouse::tests::every_greenhouse_is_shut_but_for_its_doors`, `greenhouse::tests::a_greenhouses_metal_keeps_to_its_walls_and_faces_out`, `greenhouse::tests::a_greenhouse_room_holds_the_air_under_its_roof`, `greenhouse::tests::a_greenhouses_doors_are_glazed_and_hang_in_front_of_their_openings`, `greenhouse::tests::a_neighbours_greenhouses_are_glazed`

**The halls and the mall have roofs, and your own beds hold soil (2026-12-22, docs/design/home-grid.md 13.6 rung 4).** The last bare slabs seen from outside the ring were the shared buildings' ceilings. A design can now name its own finishes from the same file the homes are dealt from: solar tiles on a gable over each neighbourhood's hall, a planted roof on the town hall, steel vaults over the mall. The beds, trays and fields you place show the soil inside their boards, where they were closed boxes, and which machines hold soil is one word in a data file. A greenhouse's doors have the clear glass of the walls beside them, and no pane gives off light at night.
- Data: `finishes` and `roof_eaves` in `data/homes/shipped/commons.ron` and `data/ship/shared_places.ron`, `soil` in `data/garden/grow_media.ron`
- Native: `crates/humanity-ship/src/home_variety.rs` (`Finishing::of_design`, `own_roofs`), `crates/humanity-ship/src/home_structure.rs` (`HomeStructure::finishes`), `crates/humanity-ship/src/door_panels.rs` (`Glazed`), `src/engine/plot_gardens.rs` (`prepare_placed_soil`)
- Tests: `home_variety::tests::no_roof_on_the_ring_is_a_bare_slab`, `plot_gardens::tests::a_placed_bed_shows_its_soil`, `greenhouse::tests::a_greenhouses_doors_are_glazed_and_hang_in_front_of_their_openings`

**The homesteads are five houses (2026-12-22, docs/design/home-grid.md 13.3 and 13.6 rung 6).** The operator, 2026-12-20: "For now we can just copy the first homestead design to others but, we eventually want to have them all look different instead of the same cookie cutter." The neighbours' plots are now dealt one of five houses by the same deal as their gardens and roofs: the homestead, a tower house of two storeys with a stair, a bedroom upstairs and a balcony over the front door, a long house with three greenhouses in a row, a courtyard house round a paved court with a fig tree, and a barn house with house and barn under one roof. Each keeps the lift, the trunk, the front walk and the garden where the first has them, so any of them fits any plot, and each has the same four greenhouses. A garden plan is measured from its own room's corner, so one plan fills that room in every house and is built once.
- Data: `data/homes/shipped/homestead_tower.ron`, `homestead_long.ron`, `homestead_courtyard.ron`, `homestead_barn.ron` (embedded: `embedded_data::SHIPPED_HOMES`), the `design` choice in `data/homes/variety/homestead.ron`, `data/homes/gardens/courtyard.ron`, `open_grass.ron`, `hens_run.ron`
- Native: `crates/humanity-ship/src/home_variety.rs` (`design_of`, `Finishing::design`), `crates/humanity-ship/src/ship_structure.rs` (`HomeDesign::built_in_of`), `crates/humanity-ship/src/neighbours.rs` (`Neighbour::design_id`), `crates/humanity-ship/src/gardens.rs` (`GardenPlan::stood`, `floor`), `src/engine/plot_gardens.rs` (`plan_beds`, `room_corner`), `src/engine/far_plots.rs` (`picture`)
- Tests: `home_program_tests::every_house_of_a_kind_fits_the_same_plot`, `gardens::tests::every_growing_room_is_laid`, `gardens::tests::every_garden_plan_fits_its_designs`, `plot_gardens::tests::a_greenhouse_grows_wherever_its_house_stands_it`

**The homesteads' gardens differ plot to plot, and dissolve between their levels (2026-12-21, docs/design/home-grid.md 13.1 and 13.6 rungs 1 and 3; rung 9's hand-offs).** The operator, 2026-12-20: "we eventually want to have them all look different instead of the same cookie cutter." A home kind's recipe (`data/homes/variety/<kind>.ron`, Notepad-editable) lists choices, each with weighted options; for each choice the ship's plots of that kind are dealt the options in the order of a fixed hash of the ship's id, the plot's id and the choice, each option taking its weight's share, so every computer deals the same and a ring of twelve shows each as often as its weight says. The first choice is the garden: the homestead deals the kitchen garden, a market garden (fourteen long beds of one crop each) and an orchard (five rows of figs, oranges, bananas and lemons with grass between) 2 : 1 : 1. Each garden is baked once, whatever the number of plots dealt it. The gardens' hand-offs dissolve: over the last 12% of the near and far reaches the outgoing level dissolves out and the incoming one in through the Bayer threshold, so a garden no longer pops at 30 m or vanishes at 72 m.
- Data: `data/homes/variety/homestead.ron`; `data/homes/gardens/market_garden.ron`, `orchard.ron`, and since 2026-12-22 `lawn_and_beds.ron` and `wild_garden.ron` (five gardens dealt 2 : 2 : 1 : 1 : 1)
- Native: `crates/humanity-ship/src/home_variety.rs` (`Recipe`, `plot_looks`, `shares`, `seed_of`), `crates/humanity-ship/src/gardens.rs` (`GardenPlan::load`, `FADE_SHARE`), `src/engine/plot_gardens.rs` (`plot_plans`, `Garden`, `planted_gardens`, `levels_at`, `prepare_planted`)
- Tests: `home_variety::tests::every_computer_deals_the_same_and_each_option_its_share`, `home_variety::tests::the_shipped_recipes_pick_what_exists`, `gardens::tests::every_homestead_garden_is_planted`, `plot_gardens::tests::each_plot_draws_the_garden_it_was_dealt`, `plot_gardens::tests::a_garden_dissolves_between_its_levels`

**The far gardens keep their trees: plant pictures from 72 to 600 m (2026-12-21, docs/design/plant-impostors.md rung 1; docs/design/home-grid.md rung 9).** Past 72 m a garden's meshes stopped, so from any home ten of the steel ship's other eleven gardens stood bare. Each garden's trees and bushes now go on as impostors: one picture a plant and growth (the plant built exactly as its garden builds it, seen from 64 directions over the upper half of the sphere, colour and normal-depth, a 512 px layer of two texture arrays, its mips made view by view so a far tree never thins), drawn one camera-facing quad a plant in ONE instanced draw with the three nearest views blended, each standing where its far mesh stands and a stage model turned and as tall as its far mesh (so a tree dissolves into a picture of itself), lit live with the megashader's own copied lighting (a test keeps each copy equal), writing its own depth and motion. The far mesh dissolves into the pictures over its last 12% and they dissolve out before 600 m; the bake runs one picture at a time, its readback never waited on, and obeys the reuse switch. Its own pipeline and bind group: the megashader's sixteenth texture slot is the ship generator's.
- Native: `src/renderer/plant_impostors.rs` (`PlantImpostors`, `bake_impostor`, `finish_impostor_bake`, `render_impostors_onto`, `picture_mips`, `hemi_oct_encode`), `src/engine/plot_gardens.rs` (`Level`, `levels_at`, `lone_plants`, `picture_look`, `prepare_pictures`, `impostor_instances`, `far_placement`, `bed_readers`), `src/engine/plant_pass.rs` (`slot_seed`, `spot_seed`, `model_turn`, `stage_model_name`), `crates/humanity-ship/src/gardens.rs` (`NEAR_M`, `FAR_M`, `PICTURE_M`: the levels' reaches, beside the plans so the setting reads them), `src/engine/home_meshes.rs` (`PlantPass::picture_inputs`, `PlantPass::model`), `src/gui/pages/settings/graphics.rs` (`draw_far_gardens`)
- Shaders: `assets/shaders/plant_impostor.wgsl` (the draw), `assets/shaders/plant_impostor_bake.wgsl` (the capture)
- Data: the `far_gardens` row in `data/gui/graphics_settings.ron`; `gpu.impostors`, `cpu.impostors` and `vram.impostors` in `data/performance/budget_systems.ron`
- In-app: Settings > Graphics > View distances > Far gardens (on by default; its picture memory worked out beside it); showcase pin `impostors` ("0" the red twin)
- Tests: `plant_impostors::tests::the_copies_are_the_megashaders`, `plant_impostors::tests::the_shaders_validate`, `plant_impostors::tests::the_views_cover_the_upper_half_of_the_sphere`, `plant_impostors::tests::a_pictures_mips_keep_each_view_to_itself`, `plant_impostors::tests::a_views_transform_frames_the_sphere`, `plot_gardens::tests::a_garden_dissolves_between_its_levels`, `plot_gardens::tests::the_far_gardens_want_few_pictures`, `plot_gardens::tests::a_tree_s_picture_stands_as_its_far_mesh`

**The town centre: a town hall, a library room and a square with trees (2026-12-22, docs/design/home-grid.md section 11 and its rung 6).** The operator, 2026-12-20: "We also need to come up with a centralized gathering zone like a mall and town hall." Its first cell stands halfway along the ring's homes, on Main Street: 68 m along the ship and 55 m round. The fore half is the town hall, one storey of rooms under a roof: a foyer with the public counter, a council chamber with 60 public seats, a meeting room, a quiet room, the offices, a reading room, and General Services (the public respawner's hall, the barracks and the medbay) where it stood before. The aft half is the square, paved and open its whole length onto Main Street and the next street, with nine lamps and six orange and apple trees, each in a planter whose wall is a seat. Its trees are a garden plan like a plot's, so they are drawn near, far and as pictures out to 600 m. The death screen still offers "General Services": a place to wake is named for the room its pod stands in.
- Data: `data/ship/shared_places.ron` (`town-centre`), `data/homes/gardens/town_square.ron` (`place`, and `height` on its ground), `data/machines/ship.ron` (its furniture), `data/rooms.ron` (`town_hall`, `library`, `quiet_room`, `square`), `data/blueprints/zone_types.ron`, `data/ships/room_equipment.ron`; its rooms' names in `data/i18n/en.json` (`ship_zones.town_centre`, `ship_rooms.town_centre.*`)
- Native: `crates/humanity-ship/src/gardens.rs` (`GardenPlan::place`, `for_place`, `height_at`, `GroundArea::height`), `src/engine/plot_gardens.rs` (`PLACE`, `Site`, `sites`, `zones_of`), `crates/humanity-ship/src/respawners.rs` (`Respawner::place_name`)
- Tests: `gardens::tests::every_place_s_garden_fits_it`, `gardens::tests::a_raised_area_raises_what_stands_on_it`, `plot_gardens::tests::the_square_has_its_trees`, `respawners::tests` (the hall's pod, its place's name), `room_types::tests::every_room_of_the_shipped_ship_reads_as_a_place_never_an_id`

**The mall: a covered walk of shops, a food hall and a provisions market (2026-12-22, docs/design/home-grid.md section 11 and its rung 6).** Across the middle street from the town centre's square, on the ring's next row pair, 68 x 55 m: a walk 8 m wide with five lemon trees and lamps down its middle, open at both ends; a cafe, a food hall for 120 at six counters, six shops (apothecary, clothing, furniture, garden, repair, tools) and a provisions market with a service yard behind. A trading post stands by each shop's door and three in the market, where goods are bought and sold as at the Commons'. One storey for now.
- Data: `data/ship/shared_places.ron` (`mall`), `data/homes/gardens/mall_arcade.ron`, `data/machines/ship.ron` (its furniture), `data/rooms.ron` (`food_hall`, `market`, `service_yard`, `shop`), `data/blueprints/zone_types.ron`, `data/ships/room_equipment.ron`; its rooms' names in `data/i18n/en.json` (`ship_zones.mall`, `ship_rooms.mall.*`)
- Vantage: `mall-arcade-noon` (tests/visual/vantages.json)
- Tests: `furniture_fit_tests::the_shared_places_pieces_are_flush_with_their_walls_and_in_none`, `gardens::tests::every_place_s_garden_fits_it`

**The two Commons as whole places: a market, gardens, an orchard and rooms with roofs (2026-12-23, docs/design/home-grid.md section 11.6).** The Commons and the South Commons fill their cells, 68 x 55 m each. The Commons: a timber mess hall with a kitchen, open to a court with fruit trees; first aid, a mending room, a potting shed, a mushroom room and a glasshouse in one row; the recreation room; a covered market; a playing field and an orchard. The South Commons: a brick mess hall and a wing of lockers, mending room, first aid and tool shed round a court of figs, 45 allotment beds and an orchard of 48 trees. Until then they were ten empty rooms with no ceiling and three tables on bare deck.
- Data: `data/ship/shared_places.ron` (`commons`, `commons-2`), `data/homes/gardens/commons_court.ron`, `data/homes/gardens/south_orchard.ron`, `data/machines/ship.ron` (their furniture); words `ship_rooms.commons.*`, `ship_rooms.commons_2.*`
- Tests: `shared_places_tests` (a place fills its cells, its lamps hang in it, a room's name covers most of it), `furniture_fit_tests::the_shared_places_pieces_are_flush_with_their_walls_and_in_none`, `gardens::tests::every_place_s_garden_fits_it`

**The public stair, two lifts and the central station: the first way between the decks for everyone (2026-12-22, docs/design/home-grid.md sections 12.3 and 12.6, and its rung 7).** The operator, 2026-12-20: "We need to figure out the ramps, walls, ladders, elevators, train rails around the ship. All that stuff." On the town centre's square stands a glass head with three doors. Behind one a public stair goes down 18 m in six flights with a landing and a lamp every 3 m; behind the other two are lifts, 18 m in about 11 s, two so that one stopped strands nobody. At the foot is the central station, a lit hall with seats and the platform of the tram beside it. Until now the only way down was a home's own lift. A floor is open wherever a lift or a stair from below comes up through it, taken from the piece itself, so what is drawn and what is walked cannot differ; the house's floor over the home's lift opened the same way.
- Data: `data/ship/tram_stop.ron` (the head, the hall and the platform every stop is built from), `data/ship/shared_places.ron` (`tram_stop` on `town-centre`: `town-station`), `data/blueprints/structure_types.ron` (`public_lift`, `stairs_public`, `stair_landing`), `data/machines/ship.ron` (its seats)
- Native: `crates/humanity-ship/src/lifts.rs` (`WayUp`, `ways_up`, `floor_openings`), `crates/humanity-ship/src/home_structure.rs` (`generate_meshes_open`, `rect_without`), `crates/humanity-ship/src/tram.rs` (`TramStop`), `crates/humanity-ship/src/ring_plots.rs` (`SharedPlace::tram_stop`), `src/engine/footing.rs` (the same openings underfoot)
- Vantages: `town-station-head-noon`, `town-station-hall` (tests/visual/vantages.json)
- Tests: `footing::tests::the_public_stair_is_walked_from_the_station_to_the_square_and_back`, `home_structure::tests::a_floor_less_its_holes_covers_the_rest_once`, `ring_plots::tests::ring_plots_stand_on_the_floor`

**The first tram: a ride under Main Street, end to end (2026-12-23, docs/design/home-grid.md section 12.6 and its rung 7).** The operator, 2026-12-20: "We need to figure out the ramps, walls, ladders, elevators, train rails around the ship. All that stuff." One car goes there and back between three stops, the glass front, the town centre and the hub end, 2.4 km in about two and a half minutes of riding. Each end has a green of its own over its stop: lawns, 42 fruit trees and the glass head with its two lifts and stair. You wait behind a glass wall, its doors open when the car stands behind them, you walk on, stand or walk about inside while the tunnel goes by, and walk off. The card in the corner says where it goes and when, in the car and on the platform; Directions on the map ride it when that is quicker than walking, and Find lists its stops under "tram". It runs by a timetable from the shared clock, so everyone aboard sees one car in one place and it costs the server nothing.
- Data: `trams` in `data/ship/shared_places.ron` (its stops, cars, speed, times and the car's own size and doors), `data/ship/tram_stop.ron`, `data/homes/gardens/fore_green.ron`, `data/homes/gardens/hub_green.ron`; words `tram.*`, `tram_stops.*` and `ship_zones.*` in `data/i18n/en.json`
- Native: `crates/humanity-ship/src/tram.rs` (`TramLine`, `Track`, `WayOff`), `src/engine/trams.rs` (the clock, a rider carried, the card, the lamps, the drawing), `src/engine/tram_look.rs` (the car, its doors and the tunnel), `src/engine/doors.rs` (the platforms' doors), `src/relay/handlers/move_check.rs` (`MoveDecl::OffTheTrack`)
- Tests: `tram::tests` (the timetable, getting on, riding and getting off, the ship's own line), `engine::trams::tests` (the clock, a ride from the town, the boards, the car in its tunnel), `move_check::tests::a_tram_goes_no_faster_than_the_walk_is_allowed`, `move_check::tests::off_the_track_is_only_from_a_track_to_its_platforms`

**A neighbour's glass is glass: their yards in the sun like your own (2026-11-14, BUG-307, docs/design/sun-cascades.md "a neighbour's roof is glass").** A neighbour's home used to be baked all opaque, its glass roof drawn as the concrete ceiling over its whole plot, house and yard, and the hull's top plating, open over every glass zone roof (your own home's among them), closed over every neighbour's plot; since the near sun view draws the homes and the hull near you into the sun's shadow map, the two put every neighbour's yard and upper rooms in shade at noon (82.6 of 255 against your own yard's 199.8). Now a neighbour's glass roof is drawn with the zones' glass roofs (the transparent ceiling pass), its glass slabs with the glass floors, and the hull is open over it, so the sun comes through as through your own; its walls, solid slabs, trim and an opaque roof (the cabin's steel, under shut plating) still cast, so each house's shadow across its own yard at a low sun stays. Showcase `{"neighbour_glass":"0"}` brings back the opaque bake and the shut plating (the red twin, same boot). Since 2026-12-18 the seed ship's hull plating is gone with it (ship generator goal 3, on the operator's "Yes, delete them"); the generated ship's shell is drawn by `engine/zone_view.rs`, so only the neighbour's glass half of this entry stands.
- Native: `crates/humanity-ship/src/home_structure.rs` (`HomeStructure::bake_shell`, `ShellBake`; `bake_shell_groups` is the all-opaque bake), `crates/humanity-ship/src/neighbours.rs` (`GLASS_DRAWN`, `glass_drawn`, `set_glass_drawn`, the bake routing the glass), `crates/humanity-ship/src/hull.rs` (removed; `hull_geom` opens the plating over a neighbour's glass roof), `crates/humanity-ship/src/ship_structure.rs` (`any_glass_roof` counts a neighbour's), `src/engine/ipc.rs` (showcase `neighbour_glass`)
- Tests: `neighbours::sky_tests::a_neighbours_open_yard_sees_the_sky_as_your_own_does`, `home_structure::mesh_tests::a_neighbours_shell_keeps_its_glass`, `hull::tests::shipped_hull_profile_wraps_the_shipped_ship` (the yards gate over Row Street's open yards, `home-shadow-metrics.mjs --yards`, went with Row Street on 2026-12-11)

### The home's data model: one machine catalog, furniture apart, rows from the trunk (minimum-home rung 1, 2026-12-12)
Every machine and furniture type is defined once, in `data/machines/catalog.ron` (88 machines, 21
pieces of furniture), and every home names it: the machine files (`home.ron`, `home_solo.ron`,
`cabin.ron`, `ship.ron`) hold only what stands in that home, plus `overrides` where a home needs a
type's own figures (the one-person home's 20: a smaller shower, sinks, water tank and the rest). Furniture has no
port, power or running part, and the catalog refuses one that has (`MachineCatalog::problems`). The
21 hand items that stood on counters and benches as if they were machines (a mug, a kettle, a
hammer, a multimeter, towels...) are items now, kept in the start's storage: the kitchen's
cupboard, drawer and shelf, the workshop's toolbox and the bathroom cabinet (a toaster joined
`data/items.csv`). Each home design names its trunk point (`trunk`, the homestead's in the plant
room, the cabin's at its door), and a machine in the home is placed from it, so the machines follow
the trunk. The trunk's lines have rows in `data/piping/pipe_materials.ron`: 6 inch steel for the
water and fire main, 4 inch steel for the coolant, 500 kcmil copper at 380 A for power, each with
its source (findings 54 and 55); the 3/4 inch copper that was called the main is a branch line.
- Data: `data/machines/catalog.ron`, `data/machines/*.ron` (`overrides`), `data/homes/homestead.ron`, `data/homes/cabin.ron` (removed) and their shipped copies (`trunk`), `data/places/seed.json` (the kitchen, workshop and bathroom), `data/items.csv` (`toaster_0`), `data/piping/pipe_materials.ron` (`steel_sch40_4`, `steel_sch40_6`, `thhn_500_kcmil`), `docs/reference/findings/2026-11-01-pipe-and-cable-routing-rules.md` (54, 55)
- Native: `crates/humanity-ship/src/machines/catalog.rs` (`MachineCatalog`, `written_defs`), `crates/humanity-ship/src/machines.rs` (`MachineHome::overrides`, `resolve_catalog`, `parse`, `override_problems`, `ZoneRect::frame`, `zone_world_pos`), `crates/humanity-ship/src/ship_structure.rs` (`HomeDesign::trunk`, `machine_frame`), `crates/humanity-core/src/embedded_data.rs` (the catalog built in), `scripts/lib/home-furniture.js` (`readCatalog`, `readTrunk`, `readShippedHome`)
- Tests: `crates/humanity-ship/src/machines/catalog_tests.rs`, `machines::tests::a_homes_rows_are_measured_from_its_trunk`, `a_save_writes_no_catalog_and_keeps_the_overrides`, `no_household_overrides_a_type_the_ship_places`, `run_materials::tests::the_shipped_trunk_rows_carry_the_acres_design_load`, `scripts/tests/home-furniture.test.js`. Design: `docs/design/minimum-home.md` (section 15, rung 1), `docs/design/home-machines.md`

### Multiplayer Networking
WebSocket client (tungstenite), message protocol, ECS sync, position interpolation.
Other players are drawn by snapshot interpolation (v0.1440.0, BUG-125): a short buffer
per player, placed on the sender's own clock (`timestamp`, seconds, real time),
drawn `INTERP_DELAY_S` behind at constant speed, brief extrapolation on the
real velocity the sender now sends, teleports snapped (`SnapshotBuffer`,
`PositionSender` in `src/net/sync.rs`). A scripted second player
(`scripts/second-player.js`) signs in as a real identity and walks a path, for
testing with one person (`just verify-second-player`).
- Native: `src/net/protocol.rs`, `src/net/sync.rs` (its frames come over the chat socket, `src/net/ws_client.rs`)

### Mod Support
Mod manifest format, directory scanning, load order, path override resolution.
Nothing calls `ModLoader` yet: the working way to mod today is editing the files
in the data folder. Every registry reads the folder's copy of a file only when
this version can read ALL of it (a single CSV row it cannot read refuses the
file); otherwise it uses the copy built into the exe, says so once in a toast
at the corner of the screen and in one `[built-in data copy]` log line, each
naming the file, the line and why, and lists it in Settings > Data (BUG-163,
2026-10-05; every other loader of a home's data the same way since BUG-673,
2026-12-22). Since 2026-10-12 every start brings each data file nobody edited
up to the running game's copy and keeps each edited one (a stamp,
`data/.shipped.json`, records what the game wrote), never in a source tree or a
linked folder; Settings > Data > "Data folder" lists what the last update did,
the files it kept with "Use the game's copy", and the files this run did not
use (BUG-163 part 2, `docs/design/data-folder-updates.md`).
- Native: `crates/humanity-core/src/mods/mod.rs`, `crates/humanity-core/src/embedded_data.rs` (`load_data_or_embedded`),
  `crates/humanity-core/src/data_parse.rs` (`refusing_rows`), `crates/humanity-core/src/storage/refresh.rs` (the
  refresh), `src/gui/pages/settings/data_folder.rs` (the Settings block)
- Data: `data/mods/README.md`, `data/mods/example-mod/mod.json`

### World Persistence
Save and load game world state (entities, terrain, player progress). Every save
is written to a temp file and renamed over the real one, and the previous
version is kept as a snapshot under `backups/saves/<slot>/` (the newest 10, at
most one per 15 minutes, never a duplicate); Settings > Data lists them with
Restore and "Snapshot now" (v0.1442.0, BUG-129).
- Native: `crates/humanity-systems/src/persistence.rs`, `src/save_load.rs` (the offline home: inventory,
  skills, wallet, quests, vehicles, crops, builds and scaffolds, craft batches in
  flight, the world clock; since 2026-09-27 also the asteroids as mined down,
  the drone in flight with its cargo, the "Keep mining" standing order and the
  herd's yield timers)
- **What the home's machines hold (2026-09-27):** each battery bank's charge,
  each water tank's litres and each machine vessel's contents (the genset and
  refinery fuel drums, the grain silo, the pantry, the freezer, the furniture
  drawers, with their residue and toxic history) are saved by machine instance
  id and carried across world entry, which respawns every machine. Before, each
  restart and each world entry reset banks and tanks to half and emptied every
  vessel, destroying what was stored in it. None of them moves on by the time
  away. `crates/humanity-systems/src/machine_levels.rs`, `WorldSave.machine_levels`. The home's
  air (oxygen, carbon dioxide, humidity) and each grow room's air were already
  saved in `SoilMemory` (`home_air`, `rooms`).
- **Offline progression (2026-09-25):** crops, scaffolds under construction and
  craft batches catch up by the real time away when the game loads, with a
  notice. Settings >
  Gameplay > "Keep growing while away". `save_load::catch_up_world`;
  `docs/design/offline-progression.md`.
- **The world held until it is entered (2026-11-06, BUG-253):** the world loaded at startup
  neither runs nor speaks until the person enters it, nor while the character picker is open:
  its systems tick with no time passing (a page's request still applies), its notices wait and
  show on entry (a load while held drops the old world's), and a save written while held is
  stamped with the moment the world is current to, so the next catch-up counts the held time.
  A system's reply to a page's request (a craft refused at an unpowered station, a Plant press
  with no seed, a drone's service short of parts) is not the world speaking and shows at once
  (BUG-258): the system writes it on the replies channel, `humanity_systems::notices::reply`,
  the world's own lines on `notices::world`.
  `src/gui/world_entry.rs`, `src/engine/world_hold.rs` (`world_hold_tests.rs`),
  `save_load::WorldHold`, `crates/humanity-systems/src/notices.rs`.
- **Offline progression, the rest of single player (2026-09-27):** the
  automated machines run the time away through moment by moment on the inputs
  really on hand and the power the home could spare, resting at their keep
  targets and feeding each other (`crates/humanity-systems/src/crafting/away.rs`); the drone
  finishes its trip and keeps flying a standing order out of the asteroid's
  real ore (`mining::advance_away`); each animal's egg, milk or wool timer
  moves on to one yield waiting (`livestock::timers_after_away`), and since
  2026-10-12 they eat the time away's feed out of home storage
  (`systems::animal_care`, the character feeding them). Nothing else is
  used up, and nothing dies, without the player's say. A character select now
  restores the Barn with the save (`save_load::after_resume`). The power the
  time away charges each machine is what it really drew over its last game
  day (2026-10-22, the day record, `systems::day_energy`, saved as
  `WorldSave.machine_day_energy`), its data's estimate until it has run one:
  a space heater about 182 W in a fruiting tent, 1,500 W where it never
  reaches 24 C. (From 2026-10-05 only a heater had its own figure, its draw
  at the moment of the save, `heater_draw_w`, which the record replaced.)

### Data-Driven Tools (v0.90.7)
The tool catalog loads from external JSON instead of hardcoded data (the Apps page's Other programs,
Help and Services since 2026-10-19).
- Native: `src/gui/loaders.rs` (`load_external_catalog`), `src/software/catalog.rs`, `src/gui/pages/apps/programs.rs`
- Data: `data/external/catalog.json` (tools+services merged 2026-07-30)

### Data-Driven Sounds (v0.90.7)
sounds.rs loads sound configuration from TOML instead of hardcoded data.
- Native: `crates/humanity-core/src/audio/sounds.rs`
- Data: `data/sounds.toml`

### Chat Tint Colors in Theme (v0.90.7)
Chat channel tint colors moved from hardcoded values to theme.ron for customization.
- Data: `data/gui/theme.ron`

### Server Config Externalized (v0.90.7)
Server constants moved from hardcoded Rust to external JSON configuration.
- Data: `data/server-config.json`

### 8 Game System Modules (v0.90.7)
Scaffolded system modules for expanded gameplay.
- Native: `crates/humanity-systems/src/`

### Shader Library
WGSL shaders: planet surfaces (earth, mars, venus, mercury, jupiter, saturn, uranus, neptune, moon, pluto), PBR, procedural materials (brick, metal, wood, concrete, fabric, aperiodic), stars, constellations, orbit rings, ghost preview, particles, bloom, the Sun's visibility taps (`sun_vis.wgsl`).

### The Sun as a body (2026-10-21)
The Sun at its true angular size (0.533 degrees across at 1 AU, from its real radius and distance; a far Sun is held at 0.7 px and dimmed so its light is kept), a limb-darkened photosphere (Hestroffer & Magnan 1998 per colour channel) in its own colour (Kurucz flux atlas chromaticity), at its real radiance (the lighting's irradiance over its solid angle, about 46,000 times a sunlit wall), so the tone curve decides how it looks: white by day, yellow then orange near the horizon. Through air the scattering shell draws it with the ray's own per-channel transmittance (a Sun setting into Earth's limb from orbit reddens row by row). Baumbach's mean corona round it (faint at the fixed daylight exposure, seen round a covered disc). The glare round it is the diffraction of a camera aperture (30 mm by default; Settings > Graphics > Light and sky, "Sun glare: camera opening (mm)", since 2026-10-22: smaller spreads it wider, as a phone camera's) convolved with the disc, added over the finished frame in the present pass and scaled by how much of the disc each view can see (64 depth taps over the celestial and the scene depth). God rays now stop above the air, on a body with no air, and aboard the home (they lay on the planet below the Sun from orbit, and spread a soft glow over open space). A see-through pane (the home's glass roof, a window) takes its light from the side it is seen from, so the roof seen from below by day is clear glass with space behind it, not a sunlit grey with a dark hole round the Sun. Dev keys: `sun_glare`, `sun_aperture_mm` (a pin over the setting), `godrays`. Code: `src/renderer/sun_disc.rs`, `sun_glare.rs`, `assets/shaders/sun_vis.wgsl`, type 17 in `90-fragment-main.wgsl`, `sun_disc()` in `80-fragment-shared.wgsl`, the shell term in `30-atmosphere.wgsl`, the glare in `present.wgsl`.
- Shaders: `assets/shaders/`, `assets/shaders/procedural/`

---

## Game Systems

> **Registration status (recounted 2026-07-08 after the combat arc; older per-system notes below may be stale):** **24** systems are actually registered + tick in the runtime (`src/lib.rs`, grep `system_runner.register`): Time/Day-Night, Weather, Solar, Electrical, Plumbing, Atmosphere, Player Controller, Interaction, Farming, Inventory, ContainerCompatibility, Crafting, Construction, Manufacturing, Food, Drone, Vehicles, Livestock (v0.751), Ability (v0.753), Combat (v0.760), AI (v0.761), Economy (v0.747), Skills, Quests. Systems still **implemented but NOT registered** never tick (Ecology, Hydrology, Disaster, Psychology, and the scaffold-tier systems). `tests/engine_wiring_lint.rs::DEFERRED_SYSTEMS` is the authoritative live list (the build fails if a system is neither registered nor deferred-with-reason) -- always cross-check THAT before trusting any per-system note below, since these notes silently go stale as systems get registered over time. `docs/STATUS.md` has the per-system status.

### Combat (v0.760 - v0.765)
The X1 combat arc live end to end at the wolf tier. CombatSystem (registered
v0.760): hits arrive via the `damage_events` channel, armor mitigates per
damage type, death inserts Dead, kills roll the creature's authored loot table
(chance-gated, min..=max counts) into the killer's pack when the PLAYER landed
the blow, creature corpses decay after 20s. AISystem (registered v0.761):
predators hunt prey INCLUDING the player, close distance under their own
locomotion, and bite (~15% of beast health per 1.5s, kinetic). Combat deaths
publish "killed by a Wolf" to the death screen. Armor-on-equip: worn
equipment.csv armor columns rebuild the player Armor component every frame,
per-type sums capped 0.85. Livestock flee living predators within 12m at
double speed (v0.762). Kills train melee (kinetic) / ranged (else) via
xp_grants. Melee (v0.765): F swings the worn hands-slot weapon (tool/blade
equipment rows: axe 14, spear 15 at 3m, pickaxe 12...) or bare hands (3 dmg);
offensive abilities cast at the faced creature (v0.760). Wild spawns are data.
**Attackers that respect walls (2026-12-22, alien invasions rung 1):** aboard, a creature after
something walks the crowd's paths to it, round walls and furniture and through open doors; a shut
door keeps it out until somebody opens it, and nothing is bitten through a wall, nor hit by you through one. It moves at its
species' own speed, never faster than the player runs, and bites about 1.3 m away (it was 5 m). An
attacker is one because it was put on the attackers' side, never for its species: the Cheats page's
"Spawn as an attacker", or a rig's `{"spawn_creature":"hive_drone,6,attacker"}`. Solo only.
**An attack on the ship (2026-12-22, alien invasions rung 2):** now and then something tries to get
into the provisions market by the mall's goods door: a warning ten minutes ahead in words, light and
sound, then they cross the yard, break the door, eat and leave. It ends by itself, held or not; nobody
has to go, a home is never the target, and the crew mend the door. Settings > Gameplay > Attacks: Off,
Few (default), Normal; none in a character's first ten hours. Cheats > Attacks starts one now. Data:
`data/attacks/schedule.ron` and `ways_in.ron`; code: `crates/humanity-systems/src/attacks.rs`,
`src/engine/attacks.rs`, `src/gui/pages/hud_attack.rs`. Your own world only, for now.
**Helping without fighting (2026-12-22, alien invasions rung 3a):** stand inside the door and press the Use
key once to brace it, or to mend it when it is broken; the work goes on by itself until you step away.
Settings > Gameplay > Fighting: one patch (Forgiving, the default) or clean, fit, weld and test
(Realistic), each step with its reason. Whoever helped is thanked and paid the same as whoever fought.
Data: `data/attacks/jobs.ron`; code: `crates/humanity-systems/src/attack_jobs.rs`,
`src/engine/attack_jobs.rs`.
**The yard gun (2026-12-23, alien invasions rung 4):** a gun on the wall over the mall's service yard. In an attack,
switch it on at its cabinet inside, by the goods door; it then turns and fires by itself at whatever is attacking,
never at people or animals, as long as the ship has power. In a drill it fires paint. Its lamp is green while it guards.
By itself it only just stops the largest wave. Press the Use key at the cabinet again to see through its camera and aim it
yourself, which is quicker. With Fighting on Realistic it has to be loaded, gets too hot and jams. Data: `data/attacks/guns.ron`; code:
`crates/humanity-systems/src/attack_guns.rs`, `src/engine/attack_guns.rs`.
**An attack for everybody on a server (2026-12-23, alien invasions rung 5):** in a shared world the server runs one
attack for all who are on: the same alarm, card, door, braces, hurt crew and attackers for everybody. Two people can brace
one door or fight one attacker, and the server judges every blow by what the person who struck saw. One comes by itself
while two or more are on. The server's owner can start one, hold a drill, or end either (Admin, Attacks on the ship). Code:
`src/relay/handlers/attacks.rs`, `src/engine/attack_events.rs`, `src/engine/attackers.rs`, and
`attack_told.rs`, `attack_news.rs`, `attack_seen.rs` and `attack_strikes.rs` in `crates/humanity-systems/src/`.
**Peaceful or Combat (2026-12-23, docs/design/game-modes.md section 7):** whether a fight can hurt people. Settings >
Gameplay for your own world, and one setting for everybody on a server (Server Settings, Gameplay rules, above the presets),
which its card says before anybody joins. In Peaceful, the one to start with, blows are felt and take nothing: too many and
you rest for half a minute, attackers go home when they have had enough, and the ship cannot be holed. In Combat a fight wounds
and kills, holes leak, and the word COMBAT stays on the screen in a server's world. Code: `crates/humanity-systems/src/harm.rs`,
`src/relay/handlers/gameplay_rules.rs`, `src/relay/storage/gameplay_rules.rs`; data: `data/gameplay/levels.json` (`harm`),
`data/gameplay/presets.json` (`apart`), `data/attacks/schedule.ron` (`peaceful`).
**Nobody steals (2026-12-23, the same section):** a trade's offers hold only items the game knows, shown with their wear, grade
and state, and a confirmation counts only for the two offers the person was looking at. Offers are made and confirmed in the
game. Every message a player can send has to say whose things it can change. Code: `src/relay/handlers/trade_offers.rs`,
`tests/whose_things_lint.rs`.
**The crew who are hurt (2026-12-22, alien invasions rung 3b):** when the door gives, up to three of the crew
are hurt and sit in the mall's food hall. Stand by one and press the Use key: one go of first aid
(Forgiving), or the steps for bleeding, a bite or a broken arm with the reason for each (Realistic). 5 CR a
person. The ship's medics see to whoever is left within the hour, and nobody dies.
**Drills (2026-12-22, alien invasions rung 3c):** practice for an attack, by the same rules, with crew in
bright tops as the raiders. A hit only marks somebody out, and everything is as it was when it ends. The ship
holds one after five hours played, before a character's first real attack. Settings > Gameplay > Attacks: a
level of its own, Drills only, and a button, Hold a drill now.
**How a hit feels (2026-12-23):** a blow is heard, your arm swings or punches, what you hit leans away and gets
lighter for a moment, and falls over when it dies. A hit on you moves the picture a little, never your aim,
your reach or your body, and a mark at the edge of the screen shows where it came from. So does a door giving way,
and the steps of something heavy that is after you. Settings > Animations > Camera shake: 0 to 100%; Reduce
motion turns the movement off. Every sound has a mark or words beside it. Data: `data/combat/hit_feel.ron`,
`data/characters/gestures.ron`; code: `crates/humanity-systems/src/hit_feel.rs`, `src/engine/hit_feel.rs`,
`crates/humanity-animation/src/gesture.rs`; sounds: `scripts/make-hit-sounds.js`.
- Native: `crates/humanity-systems/src/combat/` (system, `player_swing`, damage types),
  `crates/humanity-systems/src/ai/mod.rs` (behavior machine + bites, `make_attacker`),
  `crates/humanity-systems/src/ai/hunt.rs` (the way to a target), `src/engine/creature_ground.rs`
  (where the walls and shut doors are), lib.rs bridges (swing, loot settle, armor rebuild, cast targeting)
- Data: `data/crowd/creatures.ron`, `data/entities/wild_spawns.ron`, `data/creatures.csv` loot tables,
  `data/equipment.csv` damage/armor columns, 128 generated loot items in
  `data/items.csv` (`scripts/gen-loot-items.js`)

### Characters: skinned, animated bodies (character animation rungs 0 and 1, 2026-11-08; real bodies 2026-11-09)
Every humanoid is one skinned, animated body (`docs/design/character-animation.md`): the player in
third person (third person now WALKS the body, with the walls, floors, ladders and lifts of first
person, the camera behind it), the other players (speed and turning read from their interpolated
positions; their chosen body rides in their look), the crew, the showroom figure (tinted live by the
look and the outfit) and the dev crowd. **The bodies are MakeHuman's (CC0), a female and a male**
(1.59 and 1.73 m), made by our own converter `scripts/gen-makehuman-body.js` from MakeHuman's data
(56 of its 163 bones, the rest merged; long-sleeved shirt, trousers, shoes, hands, hair with a thin
shell, brows and eyes as tinted regions), each with 15 shape targets as glTF morph targets: the look's
height drives the height targets on the GPU (a tall person is long in the leg, not scaled up head and
all) and the skeleton follows the shaped mesh (`Skeleton::reshaped`). The character page chooses the
body and, since 2026-11-09, shapes it: **Body shape** sliders for build (muscle and weight, MakeHuman's
grid), proportions (shorter to longer legs) and ancestry (African, Asian and European as shares of
one whole), each a row of the body file (`shape.sliders`), saved in the look (`Appearance::shape`),
carried to other players clamped (`PlayerLook::shape`), the height holding still while they move and
the skeleton following, with Reset body shape; crew are women and men of varied build, ancestry and
height (a stable hash per person in `characters.ron`'s ranges). **The clips are Quaternius's Universal Animation Library (CC0)**:
idle, walk, jog and sprint play now, crouch, jump and sit are retargeted for rung 2; turning on the
spot stays our procedural clip. A locomotion state machine with blend spaces plays idle, turning on
the spot, and walk, jog and sprint stride-matched to the real speed (each clip's speed measured from
its feet, scaled to the body's legs), backwards when walking backwards. **The walking pace** is a
Settings > Gameplay level (three since 2026-11-11: Realistic, Brisk at 2 and 6 m/s, Simplified; data/gameplay/levels.json, the speeds game.csv's `*_speed_<level>_mps`): Realistic walks at 1.4 m/s and runs at 4, Simplified keeps 5 and 9.5
(data/game.csv). The nearest bodies (up to 16 within 15 m) are skinned once a frame by a compute pass
into ordinary meshes that every pass draws unchanged (and, since 2026-11-10, the shadow atlas: until then the scene list they stand in never reached the sun's map, so no body cast a shadow); the rest are skinned in
the vertex shader. The body is DATA: the humanoid standard uses VRM 1.0's bone names as roles; any
rig maps onto it by a role map (MakeHuman's default skeleton, Quaternius's rig, the test rigs, SOMA's
30 joints), with the MakeHuman-to-SOMA joint map written out for a learned model later; clips are
retargeted by role at load (rest poses aligned, a finger riding its hand's alignment, root travel
scaled by leg length), in memory only. The procedural test figure stays as the test asset and the
fallback for a body that does not load; the old box figures stand in if the data cannot be read, and
for a same-boot A/B (showcase `figures`).
- Crate: `crates/humanity-animation/` (card `docs/crates/humanity-animation.md`): skeleton, roles,
  role and joint maps, poses and the pose palette, clips and retargeting, the graph, the motion
  tracker, the tiers
- Native: `src/assets/skin.rs` (glTF skins: every primitive, JOINTS_0/WEIGHTS_0, the node tree,
  inverse binds, animations), `src/renderer/skinning.rs` (compute and vertex-shader skinning, the
  palette), `assets/shaders/skinning.wgsl`, `assets/shaders/skinning_vs.wgsl`,
  `src/engine/animation.rs` (every person each frame), `crates/humanity-core/src/skin_data.rs`,
  `SkinnedVertex` in `crates/humanity-core/src/vertex.rs`, material type 25
  (`renderer::materials::MATERIAL_TYPE_CHARACTER`)
- Data: `data/characters/` (`characters.ron`, `skeletons/humanoid.ron`, `bodies/`, `role_maps/`,
  `joint_maps/`, `clips.ron`, `locomotion.ron`); the bodies `assets/models/characters/makehuman/`
  (made by `scripts/gen-makehuman-body.js`), the clips `assets/models/characters/quaternius_ual/`
  (trimmed by `scripts/gen-quaternius-clips.js`, Quaternius's `License.txt` beside them), the test
  figure `assets/models/characters/hos_test_figure/` and clip library
  `assets/models/characters/hos_test_clips/` (made by `scripts/gen-test-figure.js`); the walking
  pace's speeds in `data/game.csv`
- Settings: Gameplay > Walking pace (three levels, `walk_pace` in `data/gameplay/levels.json`; `src/engine/walk_pace.rs`); the
  character page's body chooser (`Appearance::body_type`, carried to other players in the look) and Body shape
  sliders (`Appearance::shape`, `PlayerLook::shape`; `draw_body_shape` in `src/gui/pages/showroom.rs`)
- Dev: showcase verbs `crowd`, `figure_path`, `figures`, `camera_mode`, `body`, `look_height`,
  `walk_pace`, `shape`, `lineup`, `skeletons`, `varied_shapes` (engine/ipc.rs); the Dev page's Show skeletons
  (every joint and bone drawn on top); vantages `anim-*` (`anim-shape-*` the sliders at their ends) (rung 0's box baselines `*-boxes` beside them;
  `anim-tp-{female,male}-{idle,walk,run}` for the bodies in third person); costs `cpu.animation`,
  `cpu.skinning`, `gpu.skinning`

**Feet on the world, crouch and jump (character animation rung 2a, 2026-11-09;
`docs/design/character-animation.md` section 15).** Every near body's feet stand on the ground under
them: the floor, a stair tread, a ramp, a deck or a built piece aboard (the footing, asked per sole
point), the drawn terrain on a planet (map packs' road beds and building pads included; positions
and directions in f64 to the sampler). Contacts are labelled on every clip at load; two-bone analytic
leg IK on each person's reshaped skeleton puts a planted foot's sole on the ground (no more sinking
in the walk cycle) with the pelvis lowered by the larger drop, the foot turned to a slope about its
heel or ball, foot locking so a planted foot never slides, and footsteps planned on stairs onto each
tread's middle (from the stair piece's riser and tread). Middle bodies, near bodies beyond the feet's
measured per-frame budget (`full_budget_ms`), and everyone in Settings > Gameplay > Animation:
Simplified, get the pelvis offset alone. **Crouch** is a key (C, Settings >
Controls): the walk slows to the crouch pace (data/game.csv), the first-person view lowers, the body
plays the crouch idle and crouch walk, and other players see it; **jump** (Space) plays the
take-off, air loop and landing. The movement message carries the stance (`humanity_core::stance`,
one number, left out when standing so a standing player's message is unchanged, clamped by the relay
and the app alike). The character page shows the height in metres ("1.62 m"), measured from the
body with the look's build and ancestry.
- Crate: `crates/humanity-animation/src/feet.rs` (the `Ground` trait, `FootRig`, `label_contacts`,
  `FootPlacer`, `two_bone`); the graph's `Crouch`, `Airborne`, `VerticalSpeed` and `StateTime`
  inputs (`graph.rs`); `crates/humanity-core/src/stance.rs`
- Native: `src/engine/feet_ground.rs` (the ground aboard and on a planet), `src/engine/foot_probe.rs`
  (the drawn feet measured against the ground), `src/engine/animation.rs` (the feet per person and
  tier), `Footing::tread_at` (`src/engine/footing.rs`), the controller's crouch (`src/renderer/camera.rs`,
  `Camera::view_drop`), `GameAction::Crouch` (`crates/humanity-core/src/input/bindings.rs`), the
  relay passing the stance on (`src/relay/handlers/msg_handlers.rs`)
- Data: `characters.ron`'s `feet`, `locomotion.ron`'s crouch and jump states, `data/game.csv`'s
  `crouch_speed_*_mps`
- Settings: Gameplay > Animation (`animation` in `data/gameplay/levels.json`, Realistic by default); Controls > Crouch;
  the character page's height in metres (`my_height_m`, `src/gui/characters.rs`)
- Dev: the Dev page's Feet on the world (Show skeletons also marks where each foot found the
  ground); showcase verbs `feet`, `animation_mode`, `crowd_crouch`, `foot_probe`, `hold` with
  `crouch`; vantages `anim-stairs`, `anim-ramp`, `anim-crouch`, `anim-slope-map` with the
  `foot_probe` check (scripts/lib/foot-probe-check.js) and their `-feet-off` red twins,
  `anim-crowd-{near,middle}-feet-off` for the cost

**The look: faces and bodies feature by feature, real clothes, shoes, hats and hair (character
animation, 2026-11-09; `docs/design/character-animation.md` section 16).** Each near person (and the
player, and the showroom's figure) is drawn with their OWN mesh, built once when their look changes:
their build, proportions, ancestry and 248 face and body detail sliders (MakeHuman's detail targets:
head, forehead, brows, eyes, nose, cheeks, mouth, chin and jaw, ears, neck, torso, chest, belly, hips,
arms, hands, legs, feet, tailor's measurements, whole-body shapes, one side against the other) applied
to every base-mesh vertex; MakeHuman's clothes (12 outfits), shoes (6), fedoras (2), hair (10 styles),
brows (12) and lashes (4) placed on that shaped mesh by their own bindings, so every shape fits them,
and skinned with the body; the body under a garment hidden where MakeHuman's own fitting file says
(cosmetics.csv's `covers`), so skin never pokes through; the skeleton and the feet's soles measured
from the person's own mesh with their shoes on (a shoe's sole lifts them). Cloth draws with its
texture, ambient occlusion and normal map; hair, brows and lashes as alpha cards in two passes (a
solid core and a blended fringe) with Karis's hair shading, coloured by the look's hair colour. The
character page gains the detail sliders (folded by group, a reset per group and for all) and choosers
for hair style, brows and lashes; the wardrobe lists the MakeHuman garments. The look reaches other
players when Done is pressed, at most once every 10 seconds, read through one clamping reader at
the relay and in the app (unknown sliders, garments and cosmetics dropped, values clamped, counts
capped), and passed only to players who can see you. Middle bodies keep the shared body with its shape
on the GPU. Settings > Controls > Crouch: Hold or Toggle. **Garment textures (2026-11-10)**: each garment's
texture is packed and BC7-encoded at conversion time by our own encoder (a DDS beside its source
PNGs, a quarter of the uncompressed memory), and lives in a slot of a GARMENT TEXTURE POOL (one array
texture per slot shape, allocated once, slots handed from garment to garment as people come and go,
sized from the near tier's cap; a full pool makes a newcomer wait in its mean colour, never an
allocation on the frame). Settings > Graphics > Garment textures (levels as data since 2026-11-10,
`data/gui/garment_textures.json`): 512, 1K and 2K, a garment never drawn larger than its own colour
map (`art_px`, measured by the converter: 24 garments at 2048, 6 shoes at 1024, 16 brows and lashes
at 512; no colour map reaches 4096, so 4K is not offered), each level with what it shows, its pools'
video memory on this card and its download; 512 and 1K ship, 2K is an optional pack (24 garments,
256 MB (268,460,032 bytes), a release asset under `assets-garments-1`, its size and SHA-256 compiled in from
`data/characters/garment_packs.ron`) downloaded when 2K is picked, resumable, checked, removable,
and drawn once installed (1K meanwhile); a level whose pools pass an eighth of the card's own memory
says so in words; a GPU without block compression draws them uncompressed, decoded from the same
files, and the page says so in words.
**The own-mesh pool (2026-11-10)**: each near person's own mesh lives in a range of three GPU buffers
(source vertices, their skinned copy, indices) allocated once on entering the world and sized for
the near tier all in the largest dressed person (the terrain patch arena's first-fit range
allocator), so a crowd arriving is two queue writes a person and never an allocation on the frame; a
newcomer takes the room of a person out of the near tier (one whose room alone fits it, else the
longest out), and when the free room is in
pieces the people near are packed down one a frame; a mesh past the plan is drawn with the shared
body and logged. Its memory shows under the garment textures in Settings > Graphics.
- Crate: `crates/humanity-animation/src/look.rs` (`LookLibrary`, `build_person`, `look_key`,
  `rebuild_due`), `library.rs` (`dress_for`, wearers' `dress`), `feet.rs` (`FootRig::with_soles`)
- Core: `crates/humanity-core/src/look_data.rs` (the binary readers, `GarmentData::place`),
  `player_look.rs` (`detail`, `wear`, `eyes`, `LookIds`, `clean_detail`, `clean_wear`, `look_due`),
  `cosmetics.rs` (`model`, `covers`), `Appearance::{detail, brows, lashes}`
- Native: `src/engine/animation.rs` (own meshes built on `look_threads` worker threads, garment
  materials, their slots in the garment texture pools and their release after 30 s unworn, the fringe pass), `src/engine/look_textures.rs` (a garment's DDS read off the frame, its levels for the setting, decoded where there is no block compression), `src/renderer/texture_pool.rs` (`SlotPool`, `create_texture_pool`, `texture_pool_write`, `set_material_pool_slot`), `src/renderer/bc7.rs` (the DDS reader and the BC7 decoder), `src/gui/garment_textures.rs` (the levels, `plan_for`, `pool_shapes`, `effective`, `source`, the notices, the section's state and `tick`), `src/gui/garment_textures/packs.rs` (the compiled-in pack catalog, `packs_dir`), `src/gui/pages/settings/garments.rs` (the levels with their memory and downloads, Remove, the notices, the own-mesh pool's memory), `src/instrument_packs/install.rs` (the resumable download), `scripts/gen-makehuman-look.js --pack` and `--check-pack` (the 2K pack), `scripts/lib/ustar.js`, `src/renderer/mesh_pool.rs` (`MeshPool`: the own-mesh pool's books, `next_step`, `pack_step`), `src/renderer/skinning.rs`
  (`skin_create_own_pool`, `skin_own_next_step`, `skin_own_place`, `skin_own_pack`, `skin_release_body`), `src/renderer/patch_arena.rs` (`RangeAlloc`, shared with the pool), `src/renderer/materials.rs` (`add_character_material`,
  `add_material_like`, types 25 textured and 26 hair), `assets/shaders/pbr/90-fragment-main.wgsl`
  (the pack, the cotangent frame, the hair's two passes and lobes), `src/engine/net_route.rs` (the
  look's send and `game_player_look`), `src/gui/pages/showroom.rs` (details, hair, brows, lashes),
  the relay's `take_look` (`src/relay/handlers/msg_handlers.rs`)
- Data: `data/characters/details.ron`, `data/characters/garments.ron` (generated by
  `scripts/gen-makehuman-look.js`, which packs and encodes the textures through `scripts/lib/garment-texture.js` and `scripts/lib/bc7.js`), `data/gui/garment_textures.json` (the setting's levels), `characters.ron`'s `look`, `look_threads` and
  each wearer's `dress` (players, crew, others), cosmetics.csv's MakeHuman rows,
  `assets/models/characters/makehuman/` (base files, details, garments with their source textures and
  their BC7 `<id>.dds`, `LOOK-SOURCE.md` with each texture's quality), the encoder scan
  `docs/reference/research/2026-11-10-bc7-encoders/`
- Dev: showcase verbs `own_mesh`, `covers`, `soles`, `garment_textures`, `look_detail`, `look_wear`,
  the `lineup` verb's `d:`, `hair=`, `wear:`; vantages `anim-look-face-{female,male}`,
  `anim-look-covers-off`, `anim-shoes` and `anim-shoes-soles-off` (the shod foot probe and its red
  twin), `anim-stairs-soles-off`, `anim-crowd-near-look-off`; costs
  `cpu.look_build`, `vram.characters`, `vram.textures` (the pools); `HUMANITY_NO_BC=1` starts the renderer
  without block compression (the fallback's arm)

**Interactions anchored to things, hands, look-at and true first person (character animation rung
2b, 2026-11-10; `docs/design/character-animation.md` section 17).** Sitting, lying, climbing a ladder,
working at a bench and a hand on a door are ANCHORS, rows of `data/characters/interactions.ron`
(where on the object, the approach, the contact targets, each phase's clip or target pose, root
driven or not, time limits) that objects name: a machine definition's `anchors` (the chair, the
couch's three seats, the bed's mattress and edge, the workbenches), a structure type's (the ladder),
an opening style's (a swing door's handle). A new chair is a row. **Motion warping** moves the hips
from where the sit clip puts them to where THIS seat puts them (the seat's height from the drawn
model, the flesh under the hips measured on each person's drawn mesh), eased in to the enter clip's
contact frame and out from the exit clip's lift-off; the root's travel and turn are eased over the
approach (a walk-in first when the player stood further off). E at a seat sits the player (the
capsule held there, a movement key or E gets up); E at the bed sleeps and lies them down; the
ladder's own climb shows hands and feet on its rungs (from the piece's rung spacing, a diagonal
gait; out at the hatch the hands let go); an open workbench card puts both hands on its top; a hand
opens a hinged door (the operator, 2026-11-10): walking up to a shut swing door the hand reaches for
its handle, the door starts to swing at 0.40 m from it (or a body at its face), away from the
person, pushed ahead of them as they walk through with the palm on it; sprints, animals, sliding and
corridor doors still open at 2.6 m (`opening_styles.ron`'s `hand`). On a seat high for the body
the legs hang from it (only the lower legs swing, so nothing clips down through the seat or
stretches). Where the free clip library has no clip (lying, climbing, a bench, a door) the
pose is a target pose with two-bone IK, said so in the design. **Hands**: two-bone arm IK with the
hand turned as asked and a grip library (`data/characters/grips.ron`: relaxed, power, rung, pinch,
staff, two-handed, flat) blended per finger; the equipment's single hands slot split into two grip
sockets for held things (gloves stay worn on the hands). **Look-at**: the head, then the eyes,
toward the camera's aim (the player), another player's yaw and pitch, or the player for a crew
member near and facing them, at a person's turn rate within the head's limits. **True first person**:
the same body drawn for the eye, the head and neck folded to the base of the neck, the camera riding
the drawn head with a low-pass (Settings > Gameplay: Show my body in first person, Reduce motion).
The movement message carries the look's pitch and the act (anchor id and phase), each through one
clamping reader at the relay and the app, left out when idle.
- Crate: `crates/humanity-animation/src/interact.rs` (anchors, grips, the hand rig, `apply_limbs`,
  `look_at`, `collapse_subtree`, phases, weights and warping, the lying pose, `climb_limbs`);
  `FootFrame::pelvis_fixed` (`feet.rs`); `crates/humanity-core/src/stance.rs` (`Doing`, `Act`,
  `AnchorIds`, the pitch)
- Native: `src/engine/interact.rs` (anchors placed in the world, the grants, the capsule held,
  `local_doing`), `src/engine/anchor_probe.rs` (the drawn body against what it touches),
  `src/engine/animation.rs` (each person's act, track, warp, limbs, look-at, first person),
  `CameraController::held` and `Camera::view_offset` (`src/renderer/camera.rs`), the relay passing
  the pitch and act on (`src/relay/handlers/msg_handlers.rs`), Settings' two switches
  (`src/gui/pages/settings.rs`), `MachineDef::anchors`, `StructureType::anchors`,
  `door_anim::opening_styles`
- Data: `data/characters/interactions.ron`, `data/characters/grips.ron`, the furniture's `anchors`
  in `data/machines/*.ron`, the ladder's in `data/blueprints/structure_types.ron`,
  `data/blueprints/opening_styles.ron` (rows with anchors), `data/inventory/equipment_slots.json`
  (two grip sockets), `data/equipment.csv`'s `grip` column
- Dev: showcase verbs `crowd_act`, `act`, `warp`, `hand_ik`, `fp_head`, `fp_body`,
  `reduce_motion`, `rung2b`, `anchor_probe`; vantages `anim-sit-chair`, `anim-sit-couch`,
  `anim-lie-bed`, `anim-ladder-climb`, `anim-workbench`, `anim-door-hand`, `anim-fp-legs`, their
  red twins, `anim-fp-legs-no-body`, `anim-crowd-{near,middle}-2b-off`; the rig's judge
  `scripts/lib/anchor-probe-check.js`

### Crowd navigation: people who walk somewhere (rung 1, 2026-11-13)
People walk to destinations through doors, round furniture and round each other
(`docs/design/crowd-navigation.md`, every rung planned there). A NAVIGATION MESH of one storey of a
region is built from what the walk collides with (the walls and doors as `wall_collision`
segments by the walk's own height rule, every placed machine and piece of furniture as a turned
footprint, the floors of the ship's zones, corridors and slabs from its layout): 0.1 m cells whose
centres keep a body's 0.25 m radius clear, merged into convex rectangles joined by portals, rebuilt
only when the fingerprint of what it was built from changes (a table moved), and every frame with
the Dev page's "Turn off all reuse" switch off. Paths are A* over the rectangles, string-pulled by
the funnel algorithm; people avoid each other by ORCA (optimal reciprocal collision avoidance) and
keep off the walk's edge; a body's centre never enters furniture or a wall. The dev crowd's walkers
(the `crowd` verb, aboard) use it and open automatic doors as they come; the relay's crew adopt it
next (design section 9). No doorway queueing yet (rung 2): a walker stuck 4 s gives its destination
up.
- Native: `crates/humanity-ship/src/crowd_nav/` (`mesh.rs`, `path.rs`, `avoid.rs`, `crowd.rs`,
  `floor.rs`; in the relay's build too), `src/engine/crowd_walk.rs` (the dev crowd on it; its cost
  is the stage `cpu.crowd_nav` inside `cpu.animation`), the crowd as door actors in
  `src/engine/home_meshes.rs`
- Data: `data/crowd/walking.ron` (time horizon, neighbours, personal space, dwell, give-up; each
  number's source in the design)
- Dev: the `crowd` verb's sixth field (`nav`, `nav:<roam_m>`, or `circle` for the old circles);
  vantages `crowd-nav-mess-hall` and `crowd-nav-doors`; tests `crowd_nav::tests::*` (a path through
  the door, no body in furniture over a minute, two walkers head-on pass, the mesh rebuilt only when
  furniture moves, the crowd's region holding while it walks, the shipped ship's Commons to the
  home)
- The player stops at furniture too (2026-11-13, the operator: "We want the ship to feel alive"):
  the same footprints (`Footprint::of_placed`, one list kept by `crowd_walk::refresh_furniture`)
  feed the walk's collision as blockers between their heights (`Footprint::walls`: four edges and
  a core), so a table, a bed or a shelf stops the body and a rug under the knee does not; a seat or
  bed the player is sitting or lying on is left out while the interaction holds. Tests
  `crowd_walk::tests::*` (cannot walk into a table, every shipped seat and bed still reached, a rug
  does not block)
- Every placed piece flush with its wall and in none (2026-11-14): for every shipped home design with
  every household's machine file its starts give it, no piece stands more than 5 mm into a wall, a
  piece on the floor with a side within 0.10 m of a parallel wall face is flush with it, and a piece
  hanging within 0.30 m of a wall (a mirror, a wall basin, a wall screen) hangs flush on it; a piece
  standing on another (a monitor on a desk) is that piece's. Each problem names the piece, the wall and
  the centre that stands flush. A piece's FOOTPRINT is kept inside its zone (`machines::zone_world_pos`,
  `plan_half_extents`), not its centre a flat 0.3 m in, so a thin piece can stand flush on a shell.
  Test `furniture_fit_tests::every_placed_piece_is_flush_with_its_wall_and_in_none` (red on the day's
  data: 96 pieces in 9 machine files)
- No piece in a doorway, and every room walked into round its furniture (2026-11-15, BUG-315): in
  every shipped home (nine then, three since the draft homes were deleted on 2026-12-11), in front of every doorway (an interior door that opens, the front door cut
  through the shell) on each side it is come through from, a zone the doorway's full width and
  1.22 m deep holds no piece (the 2010 ADA Standards' push-side front approach, quoted in the test;
  deeper where a swinging leaf is wider); and on every storey, at the player's radius, a body stands
  a step inside every doorway and walks from one of each room's doorways to its middle, as the
  crowd's navigation mesh builds the floor. Tests `doorway_tests::no_piece_stands_in_a_doorway` (red
  on the day's data: 19 pieces in 7 machine files, the kitchen counter across the pantry's sliding
  door among them) and `doorway_tests::every_room_is_walked_into_round_its_furniture` (red: 4). The
  homestead's photo vantages (scripts/home-vantages.json) are held to the rooms they name, on their
  storeys and clear of the furniture: `home_vantage_tests::every_home_vantage_stands_in_the_room_it_names`
  (red: the six upstairs rooms' rows at the ground floor's eye, `10-bedroom` in the dining room)

### Livestock (v0.751)
CreatureRegistry parses all 92 `data/creatures.csv` species (new `renewable_product`
column: `item:amount:regrow_seconds`). Starter herd placed by `data/entities/livestock.ron`, each
row in a room of the home or by one of its machines (`at`): since 2026-12-22 the ring homestead's three
hens, in its coop's run (the file's goats and sheep need the old acre's fields). They wander on per-animal
lissajous graze paths. Walk-up `[E]` collects the regrown product (egg/milk/wool)
volume-gated into the pack, grants farming XP + a `harvest_<creature>` quest event.
Placeholder block bodies sized from real species mass.
- Native: `crates/humanity-systems/src/livestock.rs` (registry, spawn list, collect, LivestockSystem),
  `crates/humanity-core/src/ecs/components.rs` (`Creature`, `Harvestable`), lib.rs walk-up + collect bridges + render pass
- Data: `data/creatures.csv`, `data/entities/livestock.ron`, `wool_0` in `data/items.csv`
- **Animal care (2026-10-12, first-hour audit S6):** each kept animal eats real dry matter a
  day from home storage (the machines' `home_stock` channel; which items are feed is
  `data/livestock/care.ron`) and drinks from the home's water tanks, then stored tap water.
  Short of either it makes less, then nothing; Settings > Gameplay > Farm animals: Realistic
  (it then sickens and dies, and stays dead across restarts: `WorldSave::herd_lost`) or
  Forgiving (production only). Yields are per real day at 1x (a hen every 26 h, a goat 3 L a
  day, a sheep's fleece a year), timed in f64. Each living animal breathes the home's air, its
  carbon dioxide and oxygen by its weight (2026-12-22, `herd_breath`). The walk-up prompt says how the animal is and
  what it needs; Home > Animals lists the herd. Feed is drawn while the player is away, and
  nothing sickens then. Native: `crates/humanity-systems/src/animal_care.rs` (+ `_tests.rs`),
  `src/gui/pages/herd.rs`; data: `data/livestock/care.ron`, `hay_0` (items.csv, trade_goods.ron,
  30 bales in the seeded Barn).

### Forage flora and resource nodes (v0.978, v0.982)
Rooted, stationary rows of `data/creatures.csv` that regrow their `renewable_product` and
collect by the same walk-up `[E]` bridge as livestock (volume-gated into the pack; what does not
fit stays ready at the source). Forage flora (v0.978): berry bushes (`fruit_berries_0`) and wild
flax (`fiber_flax_0`) past the outdoor fields. Resource nodes (v0.982, so the tech tree stops
hanging off the vendor): fallen logs, stone outcrops, clay pits, salt flats and sand pits; ore
outcrops and rare ore veins (2026-10-04, first-hour audit B5) feed the Survey and Expedition
quests. Each collect grants farming XP (not foraging or mining: noted as a skill gap in
`docs/design/activities.md`). (Entry added 2026-11-14 by the activities catalog: the feature
shipped without one.)
- Native: `crates/humanity-systems/src/livestock.rs` (spawn and collect), `src/lib.rs` (the collect bridge)
- Data: `data/entities/wild_spawns.ron`, `data/creatures.csv`

### Abilities (v0.753)
AbilityRegistry parses all 110 `data/abilities.csv` rows (renamed from spells.csv;
new `flavor` column: real | tech | fantasy). AbilitySystem drains `ability_request`
casts: skill gate (level-1 gates baseline-open), energy cost (mana + stamina columns
both pay from the energy vital), live cooldowns. v1 effects are self-scoped healing
(first_aid, cauterize, repair, heal...); offensive rows load but honestly wait for
the combat arc. Profile > Skills gains the Abilities panel with Cast buttons (on Avatar's Skills section since 2026-12-20).
**Building abilities (BUG-153, 2026-10-05):** a row whose `builds` column names a
blueprint builds that piece where a piece in hand would go (the engine's spot,
`abilities::BUILD_SPOT_SLOT`), through `construction::begin_build`, spending its
energy only when the build starts. The Campfire ability builds a campfire
(`construction::fires`: lit with its own logs, burns down, E adds a log, radiates
heat the body heat model feels; outdoors only).
- Native: `crates/humanity-systems/src/abilities.rs`, `src/gui/pages/profile.rs` (panel),
  lib.rs bridge (`pending_cast`, `ability_status`, `ability_cooldowns`),
  `src/engine/build_place.rs` (`publish_cast_spot`), `crates/humanity-systems/src/construction/fires.rs`
- Data: `data/abilities.csv`, `data/blueprints/basic.ron` (`campfire`)

### Player Controller
WASD movement, gravity, jump, ground detection via raycast.
- Native: `crates/humanity-systems/src/player.rs`

### Interaction System
Raycast from camera, find nearest interactable entity.
- Native: `crates/humanity-systems/src/interaction.rs`

### Day/Night Cycle
One game clock (2026-09-27, `docs/design/game-clock.md`, formerly decision-briefs.md Brief 6): an hour is 3,600 game seconds, a day is the Settings "Hours in a day" (default 24, 12 to 48), a year the "Days in a year" (default 365), and the "Time speed" (default 1 = real time, presets Realistic 1x, a day an hour 24x, Simplified 72x, Garden testing 720x, up to 1,000x) is the only speed-up: crops, tanks, batteries, the body's daily needs, the weather, the sun, the planet's spin and the seasons all follow it. The sun is up the middle half of any day (`GameTime::solar_hour`). Holds over the speed: the F11 freeze, sleep (7,200x, a night in 4 real seconds) and the probe rig. Offline time counts at the time speed.
- Native: `crates/humanity-systems/src/time.rs`, `src/gui/pages/settings_time.rs` (Settings > Gameplay > Time)

### Weather System
7 conditions (clear, cloudy, rain, storm, snow, fog, sandstorm). Seasonal transitions. **Registered, ticks live** (`WeatherSystem` is NOT in `tests/engine_wiring_lint.rs::DEFERRED_SYSTEMS` -- this "NOT registered" note was stale, corrected 2026-07-01 during the overnight loop's registration-status sweep).
- **Rain or snow decided by the air (2026-09-27).** The condition says whether water falls and how hard; the air where it falls says rain or snow, by Jennings et al. 2018's rain-snow model (air temperature, humidity and pressure, a smooth band about 3 C wide centred near 1 C in wet air): a Rain roll at the winter pole snows, a Snow roll at the equator rains, a mountain climb crosses the snow line, and nothing falls where there is no air. The body heat input, clothing wetness, the HUD, the weather fog, the rain and snow particles, rain watering fields and the water bodies all read the one answer.
- **The HUD weather line reads the air the player stands in (2026-09-27):** the condition as it falls there ("Rain and snow" inside the band), the temperature at the player, and the wind at the player (environment Layer 1's prevailing wind plus the weather's own) with the compass point it blows from. The F11 panel repeats it as "At the player". Sealed indoors (the home aboard) the line
is the home's air instead, "Indoors 20C, still air" (`hud_weather_text`, 2026-09-28): it used to show the planet's weather
in a room at 20 C.
- Native: `crates/humanity-systems/src/weather.rs`, `crates/humanity-systems/src/precipitation.rs` (phase), `src/gui/pages/hud.rs` (`weather_line`)
- Design: `docs/design/environment-fields.md`, "Rain or snow, decided by the air"

### Hydrological System
Rain cycle, rivers, aquifers, contamination tracking, water table simulation. **⚠️ NOT registered, never ticks (see the lint).**
- Native: `crates/humanity-systems/src/hydrology.rs`

### Atmospheric System
Gas tracking, explosions, suffocation, pressure simulation. **Registered (v0.617), ticks the home's sealed EnclosedSpace + publishes live AirStatus** (`AtmosphereSystem` is NOT in `DEFERRED_SYSTEMS` -- the lint's own comment there notes it was removed at v0.617; this "NOT registered" note was stale, corrected 2026-07-01).
- Native: `crates/humanity-systems/src/atmosphere.rs`

### Disaster System
21 disaster types with chain reactions, severity scaling, black holes. **⚠️ NOT registered, never ticks (see the lint).**
- Native: `crates/humanity-systems/src/disasters.rs`

### Farming
6 growth stages, water/health simulation, seasonal effects. Yield follows the
crop's SEASON health, the time-average of its health while growing
(`farming::season_health`, FAO 33 linear response; v0.1350.0), shown on the
crop card; stage models map to species through `stage_models` in
`data/plants_visual.ron`. Light (v0.1352.0): green crops grow only while lit
(the sun, through the skylight indoors; after dark, the powered `lights_crops` grow
lights near them, each covering about 0.58 m2 of canopy per 100 W, nearest machines
first: `farming/lighting.rs`, `data/garden/lighting.ron`, v0.1364.0) and pause in the
dark; plants.csv `needs_light` is false for fungi. Each crop's own light need
(plants.csv `dli_target` for 27 crops, v0.1368.0) sets its share of a grow light, the
lights run on an 18 h timer (off at midnight, Runkle), and the crop card shows the need.
Picking windows (v0.1369.0): tomatoes, peppers, cucumbers, zucchini, strawberries, kale
and cut herbs are picked over a cited window at a cited interval, their season split
into picks that sum to the cited season yield (`farming/picking.rs`,
`data/garden/harvest_windows.ron`); seed return follows what was harvested; Settings:
Picking Forgiving/Realistic. The harvest basket (2026-11-21, BUG-339): a harvest's yield
is never rounded; what falls short of a whole item (a radish cup's 4 g of a 300 g bunch)
is kept on the player per produce and added to the next harvest of it, saved in the home
save, and each harvest press says what it picked and what is kept
(`farming/basket.rs`, `WorldSave::harvest_basket`). The Garden card's "Basket" row says it too, for
every crop of that produce ("112 g of 300 g kept toward the next radish", `GuiCrop::kept`, made in
`engine/garden_mirror.rs`; native only: the website shows no crop card). Grow machine cards show kcal a day computed from their
crops (`systems/grow_machines.rs`), the same figure the Home page's food loop sums.
Each bed, tray or field plot is drawn with the plants it holds at the crop's spacing, up
to 128 per plot and then as wider clumps, within a per-plot vertex budget
(`engine/plant_layout.rs`, `data/plants_visual.ron`; only changed machines rebuild).
Mushroom crops are drawn as the substrate they grow from (2026-09-27): oyster and shiitake
as 5 lb fruiting blocks of the supplier's size, two to a rack shelf, colonising white in
their filter-patch bags (shiitake browning and fruiting bare), button as a cased compost
bed across the shelf; the fruit follows the stage, pins then full flushes (oyster clusters
from the bag's X cut, single shiitake caps, white buttons through the casing), drawn rigid
so nothing sways in the tent (`engine/fungus_mesh.rs`, `data/plants_visual.ron` `fungi`).
Each rack's fruiting tent (2026-11-13; five flat quads of tinted glass until then) is a fitted
plastic cover built from the rack's frame (`engine/fruiting_tent.rs`; the cover's data and its
references in `data/garden/grow_media.ron`, `enclosure.cover`): frosted milky film (material type
27: matte, lit from the side it is seen from, passing on part of the light behind it, milkier
where it is seen at a slant) that bows in between the posts and shelves and keeps its packet's fold
lines, welded seams and a hem, a zippered front door that rolls up to the top on its two ties while
you tend the rack (its card pinned open, standing at it) and rolls back down after, a vent sleeve
for the fan's exhaust and a grommet for the humidifier's refill tubing. Since 2026-11-13 the film
casts a faint shadow (about 20% of a lamp's light, tinted: the partial casters under Shadows from
room lights) and, with Settings > Graphics > Image > **Blur behind frosted plastic** on (the
default), what is behind it is blurred as fogged plastic blurs it, the more the farther behind the
sheet (`renderer/film_blur.rs`, `assets/shaders/film_blur.wgsl`: the films' far sides drawn
first, a half-size colour pyramid of the scene behind, the near sides blending the level whose
texels match the gap's disc, `film_frost` in `90-fragment-main.wgsl`; the scattered share is the
film's haze, `transmission / light_transmittance`, the spread its `scatter_spread`, 0.15, the gap held to its `blur_reach_m`, 0.7 m, the cover's depth). Off is the
look before. Since 2026-11-14 all of it rides the see-through pass's own encoder and submit (the far
sides through a camera group of their own), the pyramid is a normalized convolution over a coverage
mark the films' faces draw at the render's size (so the blur never borrows what is beside a tent:
the nearest tent's dark edges at night), and only the screen rectangle the films cover is
processed (`screen_rect`, `level_rect`). GPU timers `gpu.film_far` (the far sides) and
`gpu.film_blur` (the coverage and the pyramid), memory `vram.film_blur` (about 23 MB at 2560 x 1440:
the pyramid's two layers and the coverage mark); showcase `film_blur` "0" / "1", `film_v1` "1" (the
merged blur: its own submit, no coverage, the whole screen). Since rung 4 (2026-11-14) the pyramid is
ONE compute pass of a dispatch per level (`cs_base`, `cs_down`; one upload of every level's numbers,
the level groups made with the pyramid, 0 written outside the films' rectangle), `film_passes` "1"
its red twin (the six render passes).
Heaters (2026-10-05, BUG-155; the heat pump and the wood stove 2026-10-20): three
placeable machines warm the air they stand in (a grow room's or a tent's, else the
home's own) on a 24 C thermostat (`farming/heat.rs`, THE HEAT in
`data/garden/humidity.ron`). The space heater (`heater`, 1,500 W, its heat its draw);
the heat pump (`heat_pump`, a Mitsubishi Electric MSZ-FS09NA: 620 W for 2,815 W of
heat, its COP read off its spec sheet's table at the station air's temperature,
`heat_cop` / `HeatPump`, charged only its draw by the meter and the time away); and
the wood stove (`wood_stove`, an EPA-certified Drolet Escape 1800: 13,040 W, no power,
4.07 kg of Wood Logs an hour from its own 68 L `stove_firebox`, which takes only Wood
Logs, `VesselTakes::Firewood`; burned exactly in f64 at any frame rate; its fire burns
1.094 kg of oxygen per kilogram, its exhaust goes up the flue; a half-burned log is saved,
`MachineLevels::stove_burned_kg`; `FuelStove`, `burns_fuel`). Where a stove's fire gets
its air is data (2026-10-20, `burns_fuel.combustion_air`, `CombustionAir`): the shipped
stove has its maker's outside air kit (`Outside`, per 24 CFR 3280.709(g) and Drolet's
manual, docs/reference/findings/2026-10-20-stove-combustion-air.md), so it takes none of
the home's oxygen and the ship's supply ledger meters it on an "oxygen" line in kg
(`ship_power::OXYGEN`, both Ship life support modes); a stove with `Room` takes it from
the home's air as before. Each is
built at a workbench (`build_heater`, `build_heat_pump`, `build_wood_stove`) and placed
from the Construction page's Life support tab; neither home places one. The Garden panel
names each kind ("heat pump flat out, 2,815 W of heat on 620 W", "stove off (no wood)"),
says where a burning stove's air comes from ("and its air from outside through its kit" /
"from this room"), keeps a room-air stove's oxygen apart from breathing, and gives an
outside-air stove's day from the ship's air apart from the home's balance. Tests:
`farming::heat_tests` and
`engine::home_spawn::tests::the_heat_pump_and_wood_stove_are_built_and_placed_and_the_stoves_box_takes_only_wood`.
Greenhouse air (v0.1370.0): each grow room gains the water its crops breathe out and
loses it to leakage and an exhaust fan (`exhaust_fan_1`, humidity-triggered, cube-law
power), relative humidity from the FAO-56 formula; gray mold, powdery mildew and downy
mildew are pests.ron rows favoured by humid air, with ventilate, remove leaves, sulfur and
potassium bicarbonate controls; a crop outside its plants.csv humidity range is capped
(`farming/humidity.rs`, `data/garden/humidity.ron`). A plant picked over a season keeps
drinking, breathing and taking stress through its window. Beds, trays, fields and racks are
divided into plots (grow_media.ron `plots`), one crop per plot, each crop tagged with
the machine it stands in. A plot holds as many plants as fit at the crop's cited
spacing (plants.csv `area_per_plant_m2`; a tower cup is one plant) and yields a
cited harvest per plant, with water and nutrient need per plant (`farming/units.rs`,
`data/garden/yields.ron`, v0.1367.0). Pollination (v0.1367.0): an indoor fruiting
crop sets its cited share without help; Hand-pollinate and a bumblebee hive
(`bumblebee_hive` in the machine catalog) restore full set; fields set fully;
Settings: Pollination Off/On (`farming/pollination.rs`, `data/garden/pollination.ron`).
Soil pH (v0.1366.0): each soil plot has a pH remembered
between crops (beds start at 6.5; tower solutions are held at 6.0); nitrogen from urine
and fertilizer acidifies it, garden lime raises it and garden sulfur lowers it after
their delays, buffered over the plot's real floor area; a crop outside its plants.csv
`ph_min`..`ph_max` has its health capped; Lime and Sulfur buttons per grow area;
Settings: Soil pH Off/On (`farming/soil_ph.rs`, `data/garden/soil_ph.ron`).
Nutrients (v0.1355.0):
each unit holds grams of N, P2O5 and K2O (`CropSoil`), crops draw their
season need, the scarcest nutrient caps health, compost adds its cited
first-season nutrients, the "nutrient" slider runs a feeder from home
storage, and the soil is saved (`farming/soil.rs`, `data/garden/nutrients.ron`).
Nitrogen sources (v0.1359.0): compost banks the organic N it does not release
in year one and releases it over the following years; stored urine (collected
on the Compost action) is an all-available N fertilizer withheld a month
before harvest; legumes draw only their unfixed share and leave a credit
(plants.csv `n_fixed_pct`). A crop's season need is its expected harvest
times its cited removal per kg (plants.csv `removal_n_g_per_kg`,
`removal_p2o5_g_per_kg`, `removal_k2o_g_per_kg`, 64 crops, v0.1363.0, sources
in `data/garden/nutrients.ron`), else its index read against the tomato
anchor; the crop card shows what each kg takes. Pests (v0.1361.0): aphids, spider mites, cabbage
caterpillars, slugs and Colorado potato beetles build up per grow area on their
host crops under their favouring conditions and cap crop health; the Garden
panel lists each with its controls in IPM order (hose off, hand-pick, Bt,
predatory mites, insecticidal soap made from the player's soap, iron phosphate
bait); rotation lets pressure decay; Settings: Off/Gentle/Realistic
(`farming/pests.rs`, `data/garden/pests.ron`). Weeds (2026-09-26): every soil grow
area holds a weed cover and a seed bank (saved), weeds come up from the bank and cap
crop health hardest in the crop's cited critical period at WSSA's season-long losses;
Hoe (wears the backpack hoe) and Mulch with sawdust or bark (spends them, stops most new
weeds for a cited time, ties up nitrogen as it rots) per soil area; the pest severity
setting covers weeds (`farming/weeds.rs`, `data/garden/weeds.ron`). Plantable grow
areas beyond towers (v0.738 grain loop): beds/trays/fields render as Garden
groups with a Plant button (crop = edit-modal Crop field or the medium's
`default_crop` in grow_media.ron; survival consumes one seed per unit,
replant is idempotent); bed crops carry the grow-area MACHINE id in
CropInstance.tower_id + tower_slot = unit index, so grouping/irrigation/
harvest reuse the tower paths. 8 `grain_<plant>_0` harvest items (dry_goods,
silo-compatible) + fruit_sunflower_0. Garden slots render as a compact TILE
GRID with one detail card (v0.739) and each group has a "Harvest N ready"
bulk button (`harvest_many_request` channel). Harvest overflow routes to a
compatible home vessel (v0.729 silo routing). A seed's Plant button in the
backpack (2026-10-12, first-hour audit F11) sows it into the nearest free
tower cup, bed, tray or field plot within 5 m of where the player stands (a
mushroom's spawn only onto a rack, nothing into a fish tank: grow_media.ron
`takes`), so it is drawn and irrigated like any machine crop; with nothing in
reach it plants nothing and names the nearest machine with room
(`farming/sowing.rs`). The notice and each crop's card say when it ripens in
real time at the clock's speed and what its water needs (`farming/outlook.rs`;
lib.rs fills `GardenPests::outlook`). The Garden section lays out only the
groups and rows of tiles on screen (2026-10-31): one wholly off screen takes
its remembered size, kept under a key of everything that decides it and off
with the Dev page's "Turn off all reuse" (`gui/widgets/offscreen.rs`, the
reusable helper), so a bigger farm costs no more to look at. The farm runs on
its own clock (2026-10-31, `farming/clock.rs`, docs/design/farm-clock.md rung 2):
each grow area advances once per interval by exactly the time it owes, on its
own turn, the air on its own turn at least every game second; Settings >
Gameplay > Garden updates (every frame, every second by default, every minute,
every hour). Whatever reads a crop (a command, the Garden page, the plant
meshes of the grow areas in the camera's view) brings its area up to now
first, inside the frame's home-storage window so its fertilizer draws leave
the containers (`engine/stock_piles.rs`); areas in view take 1 s turns. The
save writes the garden as it stands with what each area still owes
(`WorldSave::farm_owed`), and the load owes it again. The Garden page keeps
each grow area's rows and tile keys until that area's change number
(`farming/versions.rs`), a data file it reads or the clock's words move
(`engine/garden_mirror.rs`); a wall screen builds at most an eighth of the
crops a build. "Turn off all reuse" runs every area every frame and builds
every row every build.
- Native: `crates/humanity-systems/src/farming/mod.rs`, `src/gui/pages/inventory.rs` (Garden), `src/gui/widgets/offscreen.rs`
- Data: `data/plants.csv`, `data/garden/grow_media.ron`, `data/items.csv`

### Inventory
ItemStack slots, add/remove/transfer, max stack from data. Volume tracking
(v0.726, material-storage Stage A slice 1): every item carries `volume_l`
(items.csv column generated by `scripts/gen-item-volumes.js` from mass /
material density × per-category packing fraction; `RECOMPUTE_MATS=` env to
refresh a material's rows); `Inventory.volume_current_l` recalculated every
tick beside weight, `volume_capacity_l` default 65 L; the Avatar page shows
a Volume tile + per-item Volume detail row. Slice 2 ENFORCEMENT (v0.727):
`add_item_volume_gated` caps by remaining litres on transfers/crafting/
harvest/compost; `outputs_fit` volume headroom pauses auto-machines; a
volume-legal add GROWS the slot grid (v0.735 — volume is the real pack limit,
raw `add_item` stays slot-bound for bandolier-likes). Transfer UX (v0.736):
right-click an item tile for a Stash/Move/Take context menu at the cursor,
or DRAG a tile onto any container header (accent highlight + floating label).
Auto machines draw recipe inputs from HOME STORAGE backpack-first (v0.737),
the build menu too, and hand crafts since BUG-147: the main loop mirrors the
organize-layer placed items into a `home_stock` map pre-tick (leaving out
chests built on a planet, whose contents are not in the home); the systems
count + consume; the diff drains back post-tick.
- Native: `crates/humanity-systems/src/inventory/mod.rs`, `src/gui/pages/inventory.rs`,
  `crates/humanity-systems/src/crafting/mod.rs` (home_stock), `src/engine/stock_piles.rs`
  (`publish_home_stock`, `take_consumed_home_stock`),
  `crates/humanity-systems/src/inventory/placed.rs` (`stock_counts`, `take_consumed`)
- Data: `data/items.csv` (volume_l), `data/materials.csv` (densities)

### Typed Containers (volume-capped vessels)
Volume-capped, content-class-typed vessels (barrels, tanks, jars:
capacity_liters, no-mixing, wrong-class damage/breakage) with registry +
tests. WIRED (v0.728+): `MachineDef.container_type` in home.ron spawns a
`Container` component on the machine entity (grain silo bin, steel fuel
drum); the walk-up machine card shows "Holds: Nx item" + Take + per-item
Store buttons; harvest overflow fills them; the backstop
genset burns only the fuels its data names (`fuels` on its `Generator` power
role, spawned as `BurnsFuels`; BUG-154), and its drum takes and offers only
those (`vessel_takes_item`, `store_offers` in `containers.rs`;
`crates/humanity-systems/src/electrical.rs`). The homes' genset names Gasoline, which the fuel
refinery distils from crude oil along with Diesel at EIA's split (`refine_crude`:
10 crude oil of 1.25 L into 6 L of gasoline and 4 L of diesel; both are litre items at their
GREET densities, cited in `data/items.csv`; 2026-10-20, replacing "Refined Fuel").
The refinery's drum is its feed (2026-10-20): it draws its recipe's crude oil from
the drum first, then home storage, in a session and through the time away, and its
products go to home storage; so the drum takes and offers only the feedstock its
recipe names (`VesselTakes::Feed`, `vessel_takes`, `feed_items`), where it took any
liquid, and the card's note says why the rest have no Store button (`refused_note`;
a generator's drum says the same of its fuel).
The diesel burns (2026-10-20): both homes' catalogs carry `generator_diesel`,
"Generator (diesel)", a Kubota GL-7000 class set (6.5 kW prime output on 2.6 L of
diesel an hour at full load, 0.40 L a kWh against the gasoline set's 0.63, 235 kg;
its spec page quoted in `data/machines/home.ron`). Not placed by default: built at a
workbench (`build_generator_diesel` in `data/recipes.csv`) as `generator_diesel_0`
and placed from the Construction page's Power tab like any machine; a backstop whose
drum takes, offers and burns only Diesel (`fuels: ["diesel_0"]`, `vessel_takes`).
Test: `engine::home_spawn::tests::the_diesel_generator_burns_diesel_and_nothing_else`.
Always pre-check `registry.check().is_accepted()` before `try_store` — a
wrong-class store DAMAGES the vessel by design.
Content memory and materials (v0.1345.0): a vessel remembers its last
content and any toxic history, needs a Clean (water from the tanks) before
switching contents, never holds food again after fuel or solvents, and its
material (`data/containers/materials.csv`) refuses what it reacts with.
- Native: `crates/humanity-systems/src/inventory/containers.rs`, `crates/humanity-ship/src/machines.rs`
- Data: `data/containers/types.csv`, `materials.csv`, `content_traits.ron`, `data/machines/home.ron`
- Design: `docs/design/containers.md`

### Quality Grades for Crafted Goods
Hand-made durable goods are graded (defective to masterwork, from
data/manufacturing.ron) by the crafter's skill level; the grade scales a
tool's uses and its sale price, never merges across stacks, and survives
storage. Machines make standard goods (v0.1353.0). Above standard the
trading post pays the grade's multiple only up to a ceiling set by what
the good's parts cost there, so no grade loops money (BUG-146, v0.1463.0).
- Native: `crates/humanity-systems/src/crafting/quality.rs`, `crates/humanity-systems/src/inventory/mod.rs` (`ItemStack::quality`, `add_item_q`, `TransferOp`), `crates/humanity-systems/src/economy/mod.rs` (`vendor_sell`), `crates/humanity-systems/src/economy/parts.rs` (`graded_pay`, `parts_prices`)
- Data: `data/manufacturing.ron` (`quality_levels`)

### Cooking: heat, time and doneness (cooking rung 1, 2026-11-21)
A hand-cooked dish (food_system.ron `dishes`: boiled eggs, beans, grilled fish, roast poultry,
soups, stews, rice, pasta, porridge, breads, cakes, pizza) has a method and comes out undercooked,
done, overcooked or burnt from the heat and time it cooked, by a first-order model of the inside
heating toward the medium per food class (`food_classes`). Safety is separate: CDC's internal
temperatures (poultry 74 C, fish 63 C, egg dishes 71 C), FDA's 30-minute boil for dry beans, and
dough or raw egg safe only once done; an unsafe dish keeps its raw food's risk when eaten, a burnt
one is lost, an overcooked one loses vitamin C and B by USDA's retention factors in the intake
ledger, and a meal grade from the cook's skill rolls its status effects (well fed, inspired).
Settings > Gameplay > Cooking: Simplified (the station picks; always done), Guided (choose heat and
time, see the inside's temperature), Realistic (see it only with a food thermometer). The Crafting
page's cooking card; the inventory card says how a dish came out; the `Cook` quest objective and
Cook It Through. Design: docs/design/cooking.md; sources: docs/reference/findings/2026-11-21-cooking-safety-facts.md.
- Native: `crates/humanity-systems/src/cooking.rs`, `crates/humanity-systems/src/food.rs` (`consume`), `crates/humanity-systems/src/crafting/mod.rs` (`deliver_goods`), `src/gui/pages/cooking_panel.rs`
- Data: `data/food_system.ron` (`cooking_methods`, `food_classes`, `dishes`, `not_dishes`, `meal_quality_levels`), `data/gameplay/levels.json` (`cooking`), `data/quests/survival.ron` (`food_cook`), `data/how_to/food/cook_meat_to_a_safe_temperature.json`
- Web: `scripts/gen-recipes-json.js` -> `data/recipes.json` (`dish`), `web/pages/crafting-app.js`

### Preserving: drying and canning against spoilage (preserving rung 1, 2026-11-21)
Drying and canning are procedures with right and wrong ways (food_system.ron `preserving`).
Dry Apples and Dry Carrots (oven) dry on a thin-layer water curve to NCHFP's dryness (fruit 20%
water, vegetables 10%); the sun dries fruit only, at 29 C (85 F) or warmer; taken off too soon, the
food spoils on its fresh food's clock. Can Applesauce (boiling-water canner), Can Carrots, Can
Potatoes and Can Chili (pressure canner; chili in pints only) follow the USDA guide's tested tables as
NCHFP prints them, by jar size and altitude; a low-acid jar canned any other way (boiling water, not vented, too little pressure,
too short) carries a botulism risk on the jar, and eating it can give Botulism: by the Illness and
injury setting, fatal in Realistic unless treated at a medbay, serious but survivable in Forgiving
(the operator's call, 2026-11-21). The medbay's treatment: stand in a medbay (General Services has one)
and choose Get treated (the Avatar page's Status section, or [E] there). The canners
are kept at home (data/crafting/tools.ron `at_home`: the homestead's Barn), and a craft at home takes
them from storage. A dried or canned food keeps on its own USDA
profile's longer clock (dried apples six months, a jar a year); an eaten jar hands back its empty
jar. Settings > Gameplay > Preserving: Simplified (the station picks the tested process; always
safe), Guided (choose; told before the start how it will come out), Realistic (choose; the tested
table only). The Crafting page's preserving card; the inventory card says how a preserved food came
out (never a safe-looking botulism jar); the `Preserve` quest objective; Dry It and Can It after Keep
It. Design: docs/design/preserving.md; sources: docs/reference/findings/2026-11-21-preserving-safety-facts.md.
- Native: `crates/humanity-systems/src/preserving.rs`, `crates/humanity-systems/src/food.rs` (`consume`, `freshness_of`), `crates/humanity-systems/src/crafting/mod.rs` (`deliver_goods`, tools kept at home), `src/gui/pages/preserving_panel.rs`, `crates/humanity-systems/src/illness.rs` (`harm`, by mode), `crates/humanity-systems/src/medbay.rs`, `src/engine/medbay.rs`, `src/gui/pages/medbay.rs`
- Data: `data/food_system.ron` (`preserving`, five preserved profiles), `data/items.csv` (dried apples and carrots, three pint jars, the two canners), `data/medical/illnesses.ron` and `data/status_effects.csv` (`botulism`), `data/gameplay/levels.json` (`preserving`), `data/quests/survival.ron` (`food_keep_dry`, `food_keep_can`)
- Web: `scripts/gen-recipes-json.js` -> `data/recipes.json` (`preserve`), `web/pages/crafting-app.js`

### Byproducts and Machine Output to Storage
Recipes leave real byproducts at sourced ratios (slag, sawdust, bran, press
cake, olive and apple pomace, whey; ratios and sources as # comments in
data/recipes.csv), each consumed by another recipe (slag concrete, compost,
whey bread); `tests/byproduct_use_lint.rs` keeps them used and stops
byproduct recipes creating mass or multiplying an input. Automated machines
deliver into home storage (the Barn) and rest while `auto_keep` of their
product is on hand (v0.1351.0).
- Native: `crates/humanity-systems/src/crafting/mod.rs` (`home_stock_outputs`, keep gate), `src/engine/stock_piles.rs` (`receive_machine_outputs`)
- Data: `data/recipes.csv`, `data/items.csv`, `data/machines/home.ron` (`auto_keep`)

### Station Power (idle and working draw)
A work station's power role can carry `idle_watts` (data/machines/*.ron): it
draws that until a craft runs at it and its full `watts` while one does. A
manual craft at an electric station with no powered machine of its type is
refused (notice, nothing spent) and the Crafting page says the station has no
power (v0.1349.0).
- Native: `crates/humanity-systems/src/crafting/mod.rs` (`station_unpowered`, the draw pass at the end of the tick), `src/engine/home_spawn.rs` (`MachineType`, `StationLoad`), `crates/humanity-ship/src/machines.rs`
- Data: `data/machines/home.ron` (stove, oven, electronics bench, sewing machine)

### Hand Tools and Tool Wear
A manual craft needs its hand tools in the backpack (data/crafting/tools.ron:
rules by station and category, plus per-recipe lists); tools are not consumed
but each craft wears one use off them, and they break at their items.csv
durability. The inventory card shows "Uses left". Automated machines need no
tools. The web Crafting page lists the same tools (v0.1348.0).
- Native: `crates/humanity-systems/src/crafting/tools.rs`, `crates/humanity-systems/src/crafting/mod.rs`, `crates/humanity-systems/src/inventory/mod.rs` (`wear_item`), `src/gui/pages/crafting.rs`
- Data: `data/crafting/tools.ron`, `data/items.csv` (durability)
- Web: `scripts/gen-recipes-json.js` -> `data/recipes.json`, `web/pages/crafting-app.js` (the Crafting tab of `web/pages/avatar.html` since 2026-12-19)

### Tap Water and Water Vessels (fluids as litres)
A recipe that needs a measure of tap water draws it from the home tanks when
the backpack has none (the Crafting page counts the tanks too); a water
tank's walk-up card fills the empty bottles and jerrycans you carry and
pours full ones back; drinking a bottle hands the empty back (v0.1347.0).
- Native: `crates/humanity-systems/src/fluids.rs`, `crates/humanity-systems/src/crafting/mod.rs`, `crates/humanity-systems/src/food.rs`
- Data: `data/containers/fluids.ron`, `data/items.csv` (water_bottle_empty_0, water_jerrycan_empty_0, water_jerrycan_0)

### Visible Storage (Barn racks and tank gauges)
The Barn's storage zone builds open pallet racks (`ZoneFiller` mesh_kind
"rack"), and whatever is filed in the Barn (the organize layer's places tree)
shows as 96 L crates on their decks, bottom deck first, updating as the stock
changes. Every water tank carries a level gauge (v0.1346.0).
- Native: `src/engine/stock_piles.rs`, `crates/humanity-ship/src/structure.rs` (`rack_deck_levels`, `ZoneFiller::cells`)
- Data: `data/places/seed.json` (the seeded Barn store), `data/blueprints/zone_filler.ron`

Every other district kind has its own shape too (v0.1434.0,
`structure::filler_parts`): market stalls (counter, back shelf, posts, roof)
in the mall, medical and arena zones; parking spots for craft (floor rails with chocks; called cradles until 2026-11-07) in
hangars and mech bays; machine arrays (plinth, machine, riser pipe, ceiling duct)
in industrial, power and agriculture zones. A new kind is one match arm.

### Machine Walk-Up Cards (live)
Distance-LOD machine labels (dot → name → stat card) with LIVE values
(v0.724): a per-frame pass patches each label's stats from its entity via
`MachineInstanceId` — cistern litres from the plumbing sim, battery kWh from
the electrical sim, "low" status under 15%. The pinned (E-opened) card grows
an "Auto-build:" recipe dropdown (v0.725): same-station recipes.csv rows,
selection rewrites the entity's AutoRefine (home.ron auto_recipe = default
only). The dropdown is its own interactable Area — the HUD layer is
deliberately paint-only (v0.461 click-eating lesson).
- Native: `src/gui/pages/hud.rs` (cards + `draw_machine_recipe_selector`), `src/lib.rs` (live-stat + selector bridges), `crates/humanity-core/src/ecs/components.rs` (`MachineInstanceId`)

### Crafting
Recipe matching from CSV, input validation, timed crafting.
- Native: `crates/humanity-systems/src/crafting/mod.rs`
- Data: `data/recipes.csv`

### Construction
Blueprint placement, snap-to-grid, timed building, material consumption. **Registered, ticks live** (`src/lib.rs`
`system_runner.register(...ConstructionSystem::new())`; the old "NOT registered" note here was stale, corrected
2026-09-25). Materials are real item ids (BUG-082, 2026-09-25: the catalog had named items that did not exist,
so nothing could be built). Finished structures and scaffolds persist in the save. **A built structure is a
workstation** when its blueprint lists `stations` (a Furnace works as a smelter and a kiln, a Crafting Table as
a workbench), feeding the same recipe station gate the home's machines do; the Crafting page says "or build a
Furnace" when a station is missing.

**A built bed and chest do something (2026-09-27).** Looking at a finished structure within 5 m shows an
[E] prompt when its blueprint's `provides` names a use (`systems/construction/uses.rs`; any blueprint can opt
in by data, no ids in code; the first structure the look ray meets wins, so a wall hides what is behind it):
- `provides: "rest"` (the Bed): E lies down and sleeps 8 game hours. The clock runs 120 times faster through
  the night (the time scrubber's channel, so crops, crafts and the sun live the night by their own rules;
  never a clock jump), then the player wakes with full energy, no `fatigued`, the `rested` buff, the clock back
  at its old speed, and a notice saying when. Dying asleep restores nothing. `crates/humanity-systems/src/sleep.rs`, run by
  FoodSystem. The Inventory page's button is a **Short rest** since 2026-09-27: a ten-minute nap (Brooks and
  Lack 2006, Sleep 29(6)) that repays ten minutes of sleep (1.6 energy points) and lifts the `fatigued` slowdown
  for 155 minutes (the `refreshed` buff) for a tired person, not an exhausted one (energy below 10); a second
  nap inside the window adds nothing. Only the bed restores energy (`sleep::short_rest`).
- `provides: "storage"` (the Storage Chest): every finished one is a container in the Avatar page's "You &
  your places" tree (a keyed node, `gui/organize.rs` `sync_built_stores`), so drag onto its header, right-click
  Stash to / Take to backpack / Move to all work on it, and its contents count as home storage for crafting and
  building (a chest built in the home; one built on a planet holds what is on that planet). Its items are placed items filed under `built:<uid>`; `Structure.uid` is saved with the structure,
  so the chest comes back at the same address and its contents with it. E on the chest opens the Inventory
  page. No volume limit yet: no places container has one.
- `provides: "shelter"` (walls, roof) **shelters (2026-09-27).** Standing outside under a finished shelter
  piece overhead (the roof: whichever shelter piece is straight above the head, not an id or category) with
  finished shelter pieces on at least THREE of the four sides within half a metre of the edge of the COVERED
  AREA (the roof overhead and every roof touching it, so a hall under several roof tiles counts:
  `uses::covered_run`) (`uses::shelter_at`, level rays at chest height), with the open side away from the wind,
  sets `EnvironmentContext::sheltered`,
  on a planet's ground as well as aboard (the test runs in the player's build site), so the body heat
  model gets still air and nothing falling at the outside temperature. The fourth side is left open as the way
  in, like a lean-to (or, since 2026-09-28, a room closes with a Wood Wall with Door). On a wet, windy 5 C day the everyday outfit holds
  36.66 C after 6 h under it, against 36.28 C soaked in the open. A roof with walls missing keeps the rain and
  snow off, and since 2026-09-28 the WIND depends on which way it blows (`ShelterCheck::wind_share`): a wall on
  the windward side stops it, and each open side facing into it lets in the cosine of the wind's angle to it, so
  three walls keep the wind off only with the open side turned away from it ("back to the wind"). The HUD's
  survival rows say "Sheltered", "Out of the rain and the wind", or "Out of the rain; 70% of the wind gets in",
  and the Avatar page's readout says Sealed / Sheltered / Outside.

**Walls on uneven ground meet at the top (2026-09-28).** A piece standing on the ground that touches a finished piece
of the same kind and built height whose top is within 0.3 m of its own is made that much taller or shorter, its
bottom on its own ground, so the tops meet and a roof rests flush (`placement::level_top`). Before this the roof, which
rests on the tallest wall, left a sliver of sky over a lower one on uneven sand.

**Doors in walls (2026-09-28).** A blueprint can carry a `doorway` (width and height): the Wood Wall with Door
(`data/blueprints/basic.ron`, 9 planks) is one piece to place, save and take down, drawn and walked into as its parts
(`systems::construction::doorway::parts`: the wall either side of the gap, the lintel, and the door leaf, drawn in a
darker wood so a shut door reads against its wall; vantage `planet-built-door`). Looking at it
the crosshair says "[E] open or shut the door"; E toggles the `DoorOpen` marker (with the home's own door sounds), and an open door swings a
quarter turn out of the gap and stops blocking. An open door stays open across a save (`ConstructionSave.open`).

**Windows in walls (2026-09-28).** A blueprint can carry a `window` (width, height, sill): the Wood Wall with Window
(7 planks and a glass pane) has a 1 x 1 m pane 0.9 m up (`doorway::window_parts`: the wall around the opening and the
pane). The pane is solid to walk into and is drawn in the transparent pass with the home's own window glass: aboard in the
scene's transparent list, at a planet build site in the celestial transparent list AFTER everything else, water included
(`celestial_order::list_key`), so the sky and the ground seen through it are already there when it blends. Vantage
`planet-built-window`.

**Built pieces are solid (2026-09-28).** Every finished piece in the home frame whose box reaches from
above the knee to the eye (a wall, a bed, a chest, a machine) joins the home's own walls in the first-person
wall resolver (`engine::build_place::built_piece_segments` into `ship::wall_collision::resolve`), so you no longer
walk through what you built; roofs overhead, floors underfoot and scaffolds still going up do not block. On a planet's
ground the player moves by the frame lock's anchor, so the walk's step is resolved in the build site's own frame
against that site's pieces (`engine::planet_build::collide_on_site`); dev fly mode stays noclip. On a planet the walk
also STANDS on them (2026-10-20): its floor is the higher of the terrain and the top of a finished piece under the body
within a 0.6 m step up of its feet (`engine::planet_build::built_floor_radius`, the aboard walk's `footing::STEP_UP_M`,
taken into `surface_move::walk_rest`), in the build site's frame and in f64 to the answer, so a roof, a wall's top or a
foundation holds a player up, a body climbed over a roof lands on it, and walking off one's edge is a fall like any other,
its landing hurting the way data/medical/falls.ron says (proven in the running game by `just verify-falls`' planet deck
leg). Before, the planet walk's floor was the terrain alone and a player went straight through a roof. So nobody can be walled
in, a piece can be TAKEN DOWN: with a piece in hand, the Swing tool key (F) takes down the finished piece in view
within 8 m and puts all its materials back in the pack (what does not fit goes to storage, through the "Take to
backpack" channel; on a planet that storage is the home's, in orbit); a chest that still holds anything is refused until it
is empty (`build_place::take_down_plan`). The look ray (E and F alike, `uses::first_in_view`) meets a door or window wall as
its parts, so it goes through an open doorway, and a scaffold in front hides what is behind it (review of 2026-09-28), and
aboard it stops at the home's own walls (`uses::ray_crosses_walls` against `wall_colliders`), so a chest in the next room
cannot be opened or taken down through one.

**Placing a built piece (2026-09-27).** Build on the Crafting page's Structures now puts the piece IN HAND
(`engine/build_place.rs`): the page closes and a half-dithered scaffold ghost follows the crosshair, on the floor
point the look ray meets (1.5 to 8 m ahead, 4 m when looking level). The Toggle roof key (R) turns it a quarter,
Interact (E) builds it where the ghost stands and keeps it in hand for the next one, Esc puts it down; the hint
under the crosshair says so with the player's own keys. Where it lands is one function,
`construction::placement::placement_pose`, used by the ghost and the ConstructionSystem alike: x and z on the
metre grid, the turn saved in the Structure's rotation, and y on the floor or, for a blueprint with
`mount: OnTop`, on top of the tallest finished `snap_to` piece its footprint covers (a roof on the walls at 3 m,
walls on a foundation at 0.2 m), resting only on pieces standing on the player's own storey and never on a
few centimetres of overlap. The ghost's pose is kept every frame and E builds exactly that pose; a second
build of a box that already stands (or is still going up) is refused before anything is spent, and the hint
says "already built here". While a ghost stands, the machine, door, talk, vehicle and livestock "[E]" prompts
hide, since E builds. Before this every piece went 4 m ahead at world y 0, unturned (and mirrored
left-right off the look direction by a sign slip in the old bridge).

**Building on a planet (2026-09-27, BUG-102 fixed).** On a planet's ground a piece goes into a BUILD SITE
(`construction/site.rs`): the body and an origin in its unrotated frame in f64, with a flat Y-up tangent
frame; a new piece joins the site of the nearest piece within 1 km of it (and its grid), and the player is
at the site of the nearest piece within 1 km. The ghost meets the drawn ground under the
crosshair (`placement::aim_point_on_ground`, the surface the player's feet stand on), the shelter test and
the bed and chest look ray run in the site, and the save carries the site. Site pieces draw with the
terrain's own `render_off` and `rot_d` in the celestial pass only, at every distance (hidden by hills,
casting the sun's shadow, and behind whatever stands in front of them); the celestial pass's near plane is
5 cm (`terrain::celestial_projection::CELESTIAL_NEAR_M`, one shared constant), so a wall beside the eye is whole
(`engine/planet_build.rs`). The piece in hand on a planet is drawn in the scene pass, on top and without a
shadow, as a preview. On a planet a piece is built from what the player CARRIES (the home's storage is in
orbit; the hint under the crosshair says what is missing), a station built there is on no power grid until
its own site makes power (the home's grid is in orbit; the Crafting page says so), and the stations that
count for crafting are the ones where the player is: aboard, the home's machines and pieces built in the
home; at a planet site, that site's built stations; elsewhere, none (`engine/built_uses.rs`
`publish_stations`, `CraftingSystem::station_unpowered_at`). Building refuses, with a plain hint, in open
space, in a vehicle, while flying and on water. Dev (no dev gate, like every showcase verb): showcase
`{"build":"id@dx,dz,turns;...","build_at":"lat,lon"}` stands pieces up finished (the rig's
`planet-built-shelter` vantage uses it through `post_showcase`), and `{"stand":"dx,h,dz,heading,pitch",
"stand_at":"lat,lon"}` puts the eye at a point of that site (the `planet-built-inside` vantage stands inside
an open hut with a chest and a furnace in front of its north wall, through probe-sweep's new
`final_showcase`, sent after the re-park). `{"walk":"1"}` (v0.1420.0) then turns fly mode off, so the
survival rules and the HUD's outdoor lines run as for a player on foot; every park leaves fly mode on, so
before it no capture could show them (`planet-open-noon-walk`). `{"hold":"forward","hold_s":"100"}`
(BUG-156, 2026-10-05) presses movement keys for that long through the controller's own action path, so a
capture can ARRIVE on foot the way a player does instead of by teleport (`engine/rig_walk.rs`), and
`{"tree_ground":"1"}` writes `debug/tree_ground.json`: every near tree's base and the eye against the
ground drawn under them, the finest ground and the surface the harvest sampled (`engine/tree_ground.rs`).
A vantage with `ground_probe` has probe-sweep read it after the capture and fail the vantage when an
on-screen tree floats or the eye is not standing on the drawn ground (`scripts/lib/tree-ground-check.js`).
Still missing: a door or window set INTO a wall (they sit on the floor); a second storey (on a planet a player
stands on a roof since 2026-10-20, but pieces are placed only from the ground, and aboard nothing stands on a built
roof or foundation yet: the aboard walk's floor is the rooms and the ship's own structures, `engine::footing`); a
built roof that stops a climb from below (on a planet Space climbs up through one, and once the feet are within a
step of its top the body is stood on it); the one canonical layout schema (built
pieces, the home editor's `InteriorWall`s and the ship structure pieces are three different shapes); pieces
on a planet stand at the drawn ground's height where they were built, so far off, where the terrain draws at
a coarser level, they can sit a little high or low; a planet piece's face turned from the sun reads near
black; a generator that can be built at a site (nothing on a planet can make power yet, so a planet stove
or oven stays unpowered).
- Native: `crates/humanity-systems/src/construction/mod.rs`, `crates/humanity-systems/src/construction/placement.rs`,
  `crates/humanity-systems/src/construction/site.rs` (build sites), `crates/humanity-systems/src/construction/uses.rs`,
  `crates/humanity-systems/src/sleep.rs`, `src/engine/built_uses.rs` (prompt, E press, chest sync, the stations where the player is),
  `src/engine/build_place.rs` (the piece in hand), `src/engine/planet_build.rs` (the frame, the ground, the
  draw, the dev build verb), `src/engine/survival_env.rs` (shelter to the body), `src/gui/organize.rs`
  (`place_path`, `sync_built_stores`), `src/gui/pages/hud.rs` (the prompts and the Shelter row)
- Data: `data/blueprints/basic.ron` (`mount`, `provides`, `snap_to`)

### Body heat (2026-09-27)
The core temperature is a heat balance, not a drift toward the air. Before this, the core moved toward the air
temperature at 0.5 C a second, so stepping outside on a 15 C day was hypothermia in 4.5 s and death about 47 s
later. Now it is the **Gagge two-node model** (Gagge, Stolwijk and Nishi 1971; the 1986 form ASHRAE 55 and
ASHRAE Fundamentals ch. 9 use, coefficients from pythermalcomfort's `two_nodes_gagge`): metabolic heat from
what the player is doing (ASHRAE met: standing 1.2, walking 2.0, sprinting 3.8, driving 1.5, asleep 0.7),
clothing insulation in clo (the everyday outfit is 0.61; worn gear adds its `clo` from `data/equipment.csv`),
convection with the weather's wind (two thirds of the 10 m wind reaches a person), radiation, sweat
evaporation, breathing, and the body's answers: skin blood flow, sweating, and shivering (capped, fading at 30
to 32 C, tiring after hours: Eyolfson et al. 2001, Tikuisis et al. 2002). Rain soaks clothing, which loses
about 30 percent of its insulation and cools the body as it dries (Zhao et al. 2025; Havenith et al. 2013).
Inside the sealed home it is the home's own air, still. In everyday clothes 15 to 25 C is comfortable
indefinitely; standing in a 5 m/s wind at 0 C reaches 35 C after about 10 h; walking holds it off; heavy work
at 35 C reaches heatstroke in about 2 h. Calibrated against the Cold Exposure Survival Model (Tikuisis 1995)
and measured human trials (Helland et al. 2025; Thompson and Hayward 1996).
- Conditions: `hypothermia` below 35 C, `heat_exhaustion` above 39, `heat_stroke` above 40, `shivering` while
  the body shivers. Lasting harm only below 32 C (moderate hypothermia) and above 40 C (heatstroke).
- **Two modes** (Settings > Gameplay > Body heat): **Forgiving** (the default: the same physics, the core swings
  half as far from normal and harm comes at half the rate, so it can never kill sooner) and **Realistic**.
- Inputs: `EnvironmentContext` (air, humidity, wind, precipitation, pressure, activity, and `sheltered`, set
  since 2026-09-27 when a built roof on three walls is over the player aboard: Construction, above), published
  by `engine::survival_env`. Outside, the air temperature, pressure and wind are the weather's at-player values:
  environment Layer 1 where the player stands plus the weather's deviation (2026-09-27), and what falls is rain
  or snow as the air there decides (`systems::precipitation`; snow wets clothing at a third of rain, a game choice).
- **The open sky and the sun** (v0.1416.0, sun v0.1417.0): in the open the body radiates to a sky well below the
  air (Swinbank's clear-sky temperature, clouds bringing it back to the air's; about 0.5 C on a clear 10 C night),
  and by day the sun adds its warmth (ASHRAE 55 SolarCal: about 47 C mean radiant with a clear sun overhead in 20 C
  air). A roof overhead keeps both off: warmer to stand under on a clear night, shade on a hot day
  (`body_heat::open_sky_radiant_c`, `sun_mrt_rise_c`, `Weather::cloud_share`). The HUD's weather line ends with
  what the air feels like when that is 2 C or more from its temperature ("feels 35C" in the noon sun in 20 C air,
  v0.1419.0): the model's operative temperature, `body_heat::operative_c`.
- **A campfire's warmth** (BUG-153, 2026-10-05): a burning built fire radiates (16 kW for the campfire) and a
  person near it feels warmer surroundings, falling as the inverse square: about 16 C instead of -11 C at 1.5 m
  on a clear 0 C night, nothing at 20 m, nothing from an out fire (`construction::fires::warmth_at`,
  `body_heat::radiant_with_source_c`, applied in `engine::survival_env`).
- **Sweat costs water** (v0.1422.0): the sweat the model evaporates comes out of hydration, about 50 mL a
  point (an hour walking in dry 35 C air, about 0.2 L; hard work in heat several times that), scaled by the
  Vitals drain slider (`BodyHeat::sweat_litres`, `HeatOutcome::sweat_l`, `food::HYDRATION_PER_LITRE`).
- **A drink puts back the water it carries** (2026-10-20): its litres (`drinks` in
  `data/food/item_profiles.ron`) times the share of it that is water (its profile's `water_g`, USDA's figure) at
  20 points a litre, so a 500 mL bottle of water puts back 10 points, a litre jug 20, a litre of milk about 18
  and a cup of coffee under 5 (`FoodSystem::drink_points`). Every drink gave 30 points before, whatever it was.
- **Food feeds and waters by what it weighs** (2026-10-20): every food says how many grams of it are eaten
  (`portions` in `data/food/item_profiles.ron`: its items.csv weight less the peel, core, shell, rind or bone
  USDA's SR28 counts as refuse, cited per row), and those grams put back their food energy at a day's 2,000 kcal
  (21 CFR 101.9(d)(9)) for a day's hunger (`SATIATION_PER_KCAL`) and their water at 20 points a litre (each
  profile's `water_g` in `data/food_system.ron`, USDA's figure). A 300 g loaf of bread 5.7 Satiation and 2.2
  Hydration, a cucumber 0.5 and 5.4 (`FoodSystem::portion_g`, `satiation_points`, `water_points`). It was 0.15
  points per kcal in 100 g whatever the item weighed (a loaf 40, nearly three days) and 10 Hydration for produce,
  3 for the rest. Coverage tests: `every_food_says_how_much_of_it_is_eaten`,
  `every_profile_says_how_much_water_it_carries`.
- Native: `crates/humanity-systems/src/body_heat.rs` (model, tests in `body_heat_tests.rs`), `crates/humanity-systems/src/food.rs` (the vitals
  pass), `src/engine/survival_env.rs` (inputs), `src/gui/pages/settings.rs` (mode)
- Data: `data/equipment.csv` (`clo`), `data/status_effects.csv` (the four conditions)
- Design: `docs/design/body-heat.md`

### Carrying weight (2026-10-04, BUG-136)
What the player carries has a limit and, in the Realistic mode, consequences. The limit is the inventory's own 50 kg
plus what worn gear adds (`carry_capacity` in `data/equipment.csv`: a large backpack adds 25 kg), comfortable at 1 g
(9.81 m/s^2, the homestead's gravity and Earth's), and it FOLLOWS GRAVITY: the legs hold up weight, mass times local
gravity, so the same legs carry 9.81 / g times the mass (about 2.6 times on Mars, 6 times on the Moon, no limit when
weightless). The gravity is the one the walk applies: the planet's at the player's altitude while a surface is engaged,
otherwise the homestead's `gravity_m_s2`. Operator decision 2026-10-04: "slower walking in realistic mode and no
jumping in nonzero G based on weight/mass. We can obviously carry heavier in low-g to zero-g but, mass still applies."
- **Two modes** (Settings > Gameplay > Carrying weight): **Forgiving** (the default: the same limit, a warning only,
  movement unchanged) and **Realistic**: over the limit, walking slows by how far over (10% over walks at 90%, half
  again over at half speed, never below a 15% crawl) and there is no jumping; and any load is extra mass to launch,
  so a jump leaves the ground at sqrt(70 / (70 + load)) of its speed (30 kg: 84%; a 150 kg load on the Moon, well
  under the limit there, still 56%). The slowdown is WALKING only, kept in its own controller field
  (`carry_speed_factor`) apart from the status-effect and gear multiplier: dev flight, the planet's flight band
  (10-100 km), swimming and ladders move at their usual speed whatever is carried. On a planet Space is a held climb
  at walking speed rather than a one-shot jump, so the jump scale gates climbing in mid-air too.
- Shown: the Avatar page's Weight tile (the real limit where you stand, and a line saying where it comes from and
  why you are slow or cannot jump) and a HUD line under the survival bars while overloaded.
- Not modelled, because the movement model has no momentum there: starting and stopping are instant in both walks
  (no horizontal inertia), and there is no zero-g pushing (the homestead always has its gravity; dev flight is a
  noclip camera). The jump is the one place carried mass acts. Ladders climb at the same rate whatever is carried.
- The mode is each player's own setting, also in the shared world: a server cannot yet require Realistic carrying
  (tracked in `docs/design/in-app-ops.md`).
- Native: `crates/humanity-systems/src/encumbrance.rs` (the rules, standalone tests), `src/engine/carry_load.rs` (applies them each
  frame), `src/renderer/camera.rs` (`carry_speed_factor` and `jump_scale`, the homestead walk and jump),
  `crates/humanity-systems/src/surface_move.rs` (`carry_walk_factor` and `carry_gated_radial`, the planet walk and jump), `crates/humanity-systems/src/inventory/mod.rs` (`carry_bonus_kg`, the gravity-aware `encumbered` flag),
  `src/gui/pages/inventory.rs` (tile), `src/gui/pages/hud.rs` (HUD line), `src/gui/pages/settings.rs` (mode).
  Web: none; movement and the in-game Status tiles exist only in the desktop app.

### Death and your pack (2026-10-04)
What dying costs, in two modes (the operator's decision on the first-hour audit: "Today the death screen says
'Nothing was lost.' I'd keep that as the Simplified mode. In Realistic mode, your carried items would stay where you
fell for a while, to go back for."). Either way you wake in the respawner with full health.
- **Two modes** (Settings > Gameplay > Death): **Simplified** (the default: nothing is lost, the death screen's old
  words) and **Realistic**: everything in the backpack stays behind as one pack where you fell; what you wear and what
  you have equipped stay on you, and so do credits, skills, quests and home storage. Aboard it lies on the floor under
  you; on a planet on the ground under you; from open space (outside every room) on the nearest room's floor; from deep
  water on the nearest dry ground (a ring search, then back to the shore); from the air on the ground below; on a body
  with no ground to walk to near you, on the ship's nearest floor. The death screen says what stayed, where, and why
  somewhere else when it is.
- A tracked HUD marker ("Your pack · 120 m", BUG-148's direction-placed marker, numbered when there are several) and
  "[E] Take back your pack (14 items)" in reach: E takes back as much as the backpack's volume holds, each stack with
  its wear, grade and food age, and leaves the rest in the pack (last in the E chain).
- It stays for 60 minutes of PLAY, counted only in the world and alive, never while the game is closed, with a notice
  5 minutes before and when it is gone. The save keeps every pack (`WorldSave::left_packs`), a pack in the home moves
  with the home to another plot, and food in a pack keeps aging.
- On a shared server the pack is yours alone (it lives in your own game and save): a lootable pack is an open
  decision, and the design note lists what it would need.
- Native: `crates/humanity-systems/src/death_pack.rs` (rules, leave, take back, clock, placement; relay-safe), `src/engine/death_pack.rs`
  (the frame: death surfaced, where you fell, prompt, E, draw, marker; tests in `death_pack_tests.rs`),
  `src/gui/pages/hud.rs` (`death_screen_lines`, the prompt), `src/gui/pages/settings.rs` (`death_hint`, the mode),
  `src/config.rs` (`death_realistic`), `src/save_load.rs` + `crates/humanity-systems/src/persistence.rs` (the save).
  Web: none; the 3D world exists only in the desktop app.
- Data: `data/world/death.ron` (the time, the warning, reach, facing cone, air height, wall clearance, room slack,
  open-space distance, shore search, the pack's size and colours)
- Design: `docs/design/death-and-your-pack.md`

### Respawners as places, and General Services (2026-11-21)
**Since then:** the hand-made ship is gone, and the places below with it (First Street, Cabin Block A, the Medical
Bay, the upstairs bedroom). The home's respawner stands in its warm greenhouse (`data/machines/home_cell.ron`), and
General Services is a hall, a barracks and a medbay of the town centre, halfway along the ring
(`data/ship/shared_places.ron`, zone `town-centre`, rooms `gs-hall`, `gs-barracks`, `gs-medbay`; see "The town
centre" below). The death screen names a place by the room its pod stands in (`Respawner::place_name`).
Rung 2 of `docs/design/game-setting-and-intro.md` (rung 1 is the Library shelf "The Game's Story": The Fleet,
Coming Back as Yourself, What Is Made Up in This Game, and the glossary's lifeline, field lifeline, beacon, respawner,
general services and frontier). Where you wake after a death is a place, in data:
- **Respawners are machines** whose type `provides: Some("respawn")` (`respawn_pod`): one in each Homestead
  household's main bedroom UPSTAIRS (`data/machines/home.ron`, `home_solo.ron`), Cabin Block A's shared pod by its
  washroom and General Services' public pod (`data/machines/ship.ron`). Who may use one is the zone it stands in: your
  own home's; a residence zone's for the homes whose door opens on it; any other ship zone's for anyone. A guest (no
  plot, home put away) wakes in General Services.
- **General Services**, zone `general-services-1` beside the Medical Bay, reached from First Street by a corridor at
  z 138: its hall with the public pod, a barracks of ten bunks you can sleep in (`bunk`, `provides: "rest"`), and a
  medbay room.
- **The death screen** speaks the lore ("Your body died. You did not.", asleep on the lifeline) and lists where you
  may wake, your usual place first; a press wakes you there, standing just outside the pod's door on its own storey.
  E at a respawner makes it your usual place (`WorldSave::wake_at`). With no respawner yours to use, one button wakes
  you at your front door as before.
- **In the shared world** the respawn's join carries `wake` (a home pod plot-local with its floor, or a ship pod's zone);
  the relay checks it (`wake_spawn`, `ShipPlots::wake_eye`) and stands you there, and writes one `body` line, used,
  worth 0, in your fleet ledger (`data/ship/fleet_ledger.ron`); the website's fleet ledger shows it by its label.
- Native: `crates/humanity-ship/src/respawners.rs` (places, access, the wake spot; tests `respawners_tests.rs`),
  `src/engine/wake.rs` (the death screen's list, the respawn's spot, the join field, E at a pod, the probe; tests
  `wake_tests.rs`), `src/gui/wake_view.rs`, `src/gui/pages/hud.rs` (`draw_death_screen`), `src/engine/frame_settles.rs`
  (the respawn), `src/relay/handlers/game_state.rs` (`JoinWake`, `wake_spawn`), `src/relay/handlers/fleet_ledger.rs`
  (`record_body`). The respawner room type's purpose is read by key (`room_types.respawner.purpose`).
- Rig: `just verify-respawn` (a rig dies, wakes at home and at General Services, judged where it stands,
  `scripts/lib/respawn-judge.js`); snapshot `just snapshot death_screen_wake`.
- **Follow-ups (2026-11-21):** a shared zone's own floor reads as the zone on the HUD and the map, by key
  (`ship_zones.<id>`, `room_types::zone_words`): General Services' hall says "General Services", not
  "general-services-1:room_3", and a corridor names the two zones it joins (`hud.corridor_between`; test
  `every_room_of_the_shipped_ship_reads_as_a_place_never_an_id`; snapshot `just snapshot hud_general_services_hall`).
  The Map page and the web plan name a zone's floor once (its biggest pocket, `zone_floor` / `zoneFloor`) and leave
  corridors unnamed, as tubes. The one-person homestead (`home_solo.ron`) linked none of the ship's machines that day
  (its figures added up every machine it held), so its death screen said under General Services that its pod was not
  drawn; the same day a household's figures came to count only its own machines ("A household's figures count only
  its own machines", after "Home Machine Layout"), the solo file links the ship's rows and draws General Services' and Cabin Block A's pods,
  and the note is gone (tests `every_household_draws_the_ships_pods`,
  `every_place_the_death_screen_offers_is_a_pod_the_world_draws`; snapshot `just snapshot death_screen_wake_solo`).
  Dev verbs: showcase `household` (the live save's household, the home built again with its machines; verify-respawn
  looks at the solo household's death screen with it) and `crew_figures` ("hidden" leaves the crew out of the picture,
  for verify-copresence's crew look, which now counts what the crew's figures change between two pictures instead of
  the old amber).
- **Its rooms' own names (2026-11-21, second follow-up):** a room a shared zone's builder named reads that name by key
  over its room type's (`ship_rooms.<zone>.<room>`, `room_types::room_words`, `RoomInfo::label_is_name`): General
  Services' medbay says "Medbay" and its barracks "Barracks" on the HUD and the map (native and the web plan), not
  "Medical Bay" (the district next door) and "Crew Quarters"; the cabin block's washroom says "Washroom", not
  "Bathroom". The home's rooms keep their types' names. The death screen names places by zone, so it still says
  "General Services".

### Skills/Progression
**The base set, skills rung 1 (2026-11-14, docs/design/skills.md, approved by the operator).** 90
skills in 11 families (`data/skills/skills.csv`, `families.json`), each with six named stages,
Novice to Master, and 1 to 3 "I can" statements per stage (`data/skills/stages.json`, words by key
in `data/i18n/en.json`; 821 statements, checked against primary sources on 2026-11-14 with 103
corrections, each corrected statement's source in `stages.json`'s `sources`, the review in
`docs/reference/research/2026-11-14-skill-statement-review/` and held by
`crates/humanity-systems/src/skills/statement_review_tests.rs`); no cap (the levels go on past Master). XP comes from doing the real
procedure: recipes through their `skill_required` (all 386 re-pointed, none trains nothing), every
other live verb through `data/skills/practice.json` (`skills::practice`, `practice_first`,
`practice_scaled`, `practice_with`, `practice_distance`, `queue_practice`), weighed in the
SkillSystem by difficulty against the level and the result's quality (`practice_weight`), with
declared transfers. Wired verbs: the walk-up collect by yield, building (masonry for stone), harvests
(mushrooms for a fungus), composting waste, a bee colony, running power, water, data and air lines,
laying out walls, deploying a vehicle kit, distance swum, climbed, driven and carried, reaching a quest
destination, a landed strike (the weapon's `skill` in `data/equipment.csv`, unarmed for bare hands),
a hunting kill, vendor sales and settled trades, votes and proposals, finishing a music track
(joining a guild taught civics until guilds retired into organisations on 2026-11-15; accepting an
invitation on the Organisations page sends `join_org`, `data/skills/practice.json`, since then). A save's retired skill ids are dropped, not mapped. The skill sheet: the app's Avatar
page's Skills section (`src/gui/pages/avatar/skills.rs`, snapshot `avatar_skills`; Profile > Skills
until 2026-12-20) and the website's Profile Skills tab (`web/pages/profile.html`, the real-life twin
kept in the browser), each skill's stage in words,
its "I can" list, the next stage's and the bar to it, by family. Tests:
`crates/humanity-systems/src/skills/skill_tests.rs`, `tests/skills_data_lint.rs` (every skill named
in data is a row, no retired id in code, every practice id in the table),
`tests/activities_catalog_lint.rs` (every skill trained by an activity or says why),
`scripts/tests/xp-curve-web.test.js` (no cap on the website). The later rungs: skills.md section 10.

**Practice quality, skills rung 2 (2026-11-15, skills.md section 3, points 3 and 4).** Each attempt at
a named task (`SkillXPEvent::task`, one verb on one thing: `collect.<item>`, `build.<blueprint>`,
`craft.<recipe>`, `harvest.<crop>`) is weighed by **variety** (the first tries at a task in a rest
window count in full, each after is worth less down to a floor, each try stops counting a day later,
the very first try ever counts extra) and by **help**: reading, to its end, the Library guide written
for the stage you are at (`data/skills/guides.json`, 56 guides for 30 skills; the Library notes the
end reached after a reading time, `pages/library.rs` `note_read`) multiplies that skill's practice for
some in-game hours, once per guide per stage; practising within reach of a crew member two stages
above you (`data/npc/crew.ron` `skills`) multiplies it and the HUD says so while it applies. Numbers
in `data/skills/practice_quality.json`, per level of the new **Settings > Gameplay > Skill learning**
(`data/gameplay/levels.json` `skill_learning`: Off, Simplified default, Realistic). The memory of what
was practised when is saved with the player (`WorldSave::practice`). The Skills page says why the
last practice gave what it gave, the guide for each stage with Open the guide, a teacher near, and
"How practice counts" (native `avatar/skills.rs` + `src/engine/practice_view.rs`; the website's tab
weighs each "Practised" press the same way and links each stage's guide). Plain grants (quest rewards,
ability casts, mining's batch) are not weighed. Players as teachers wait for the presence sync to
carry their stages. The headless soak's routine report lists each try at a skill with its value
(`src/engine/sim_soak.rs` `practice_text`, `sim_routine::practice_since`). Tests: `crates/humanity-systems/src/skills/quality_tests.rs` (seen red),
`scripts/tests/skills-practice-web.test.js`.

Before rung 1: 20 skills across 5 categories, XP curves, level-up notifications. **Registered, ticks live** (`SkillSystem` is NOT in `DEFERRED_SYSTEMS` -- this "NOT registered" note was stale, corrected 2026-07-01). A separate, unused `Skill`/`add_practice` in `crates/humanity-systems/src/skills/learning.rs` (removed) had zero callers and is gone (checked against the code 2026-12-16: `crates/humanity-systems/src/skills/` holds `mod.rs` and `quality.rs`).
- Native: `crates/humanity-systems/src/skills/mod.rs`, `crates/humanity-systems/src/skills/quality.rs`, `src/engine/practice_view.rs`, `src/engine/skills_mirror.rs` (the rows the Skills section and the Crafting page read, built only on a frame that draws one of them and kept while the player's skills, the skill data and the language hold, 2026-11-21)
- Data: `data/skills/skills.csv`, `data/skills/families.json`, `data/skills/stages.json`, `data/skills/practice.json`, `data/skills/xp_curve.json`, `data/skills/practice_quality.json`, `data/skills/guides.json`

### AI Behaviors
5 behavior types (passive, aggressive, herd, predator, guard) with state machines, registered and ticking since v0.761: see Combat above. (The relay drives its ambient NPCs separately, server-side.)
- Native: `crates/humanity-systems/src/ai/mod.rs`

### Vehicles/Mechs
Enter/exit vehicles, torso twist, jump jets, heat management. **⚠️ NOT registered, never ticks (see the lint).**
- Native: `crates/humanity-systems/src/vehicles/mod.rs`

### Ecology/Disease
Disease spread by proximity, seasonal effects, population tracking. **⚠️ NOT registered, never ticks (see the lint).**
- Native: `crates/humanity-systems/src/ecology.rs`

### Quests
Data-driven quest progression from RON files. 10 objective kinds: Gather, Craft, Make, Harvest, Build, Travel, Talk, and since 2026-10-04 Eat, Plant and View. **Registered, ticks live in native single-player too** (`QuestSystem` is NOT in `DEFERRED_SYSTEMS`; this "NOT registered, native single-player doesn't work" note was stale, corrected 2026-07-01. The relay separately runs the authoritative quest chain for multiplayer -- that part remains accurate.) Each step done posts a notice naming the next step, and a finished quest one naming what it gave and the quest that starts (`step_notice`, `completion_notice`, `next_quest_notice`).
- Native: `crates/humanity-systems/src/quests/mod.rs`, `crates/humanity-systems/src/quests/objectives.rs`
- Data: `data/quests/*.ron`, `data/entities/destinations.ron`

**The opening: the first ten minutes (2026-10-04).** First Steps (`gs_first_steps`, accepted at spawn) is a new player's first ten minutes, in the order the operator accepted: check your vitals (press I, Avatar > Status), eat (a Basic Ration from the starting kit), plant (I > Your home > Garden > the Variety Greens and Beans tower > Plant this tower), craft a tool (I > Crafting > Carve Fishing Rod, a plank and a wire from the Barn at the workbench), get rock (Your home > Mining > M-12 > Launch drone; iron ore to dig or buy until 2026-12-22), get a kilogram of iron out of it (the refinery does it by itself, or Crafting > Refine Metallic Rock), build a Storage Chest (Crafting > Structures > Build, then E), and step out of your own front door. Then Toolsmith and Build First Habitat follow as before. Each step's line is the HUD's quest line (64 characters with its counter) and names the key, page and section as the game shows them (BUG-617: the garden and the mining drone moved to Your home on 2026-12-20, and the steps followed on 2026-12-22, held by `every_quest_step_names_the_page_its_section_is_on`; checked against the quest data 2026-12-23). A player who finished the old two-step First Steps keeps it finished (same id).
- **Eat** counts what the food system really eats from the backpack (`eat_<item>`, `FoodSystem` on the consume channel; a drink is not eating). **Plant** counts every crop the player sows, from a backpack seed, a tower design or a bed (`plant_<crop>`, `FarmingSystem`; the showcase garden is not the player). Both count any item when the step names none. **View** is a view coming on screen: the Avatar page's Status section marks "vitals" (`GuiState::on_screen`) and `src/engine/quest_hooks.rs` reports it once per opening. A Plant button that plants nothing now says why (no seed in the backpack for what it grows, or every cup or plot already taken).
- **Travel** is done while the player stands in the place AND it is the current step (`destinations_here`): walking past a place earlier does not count. A destination can be `at: Some(OwnFrontDoor(out_m: 1.5))` instead of a fixed `pos`: the doorstep of the player's OWN front door, on whichever plot they were given (each home opens on a street of its own since 2026-12-18), published every frame from the assembled ship (`front_door_of`, `publish_front_door`, `FRONT_DOOR_KEY`). A step line can say what the door opens on with `{front_door_opens_on}` (`step_text`). A guest (no plot, the home put away) has no front door aboard, and cannot build or craft at the home's stations either, so a guest's opening waits until they hold a plot or play solo.
- Tests: `src/engine/crossing_tests/quests_opening.rs` (the engine's since the crate split moved tests that reach up) walks the whole opening on the shipped data with the real systems, plus one test per new kind, the HUD's 64 characters for every step of every shipped quest on every plot, the names each step quotes, and a returning player; `every_shipped_home_has_what_the_starter_quests_need` (`crates/humanity-ship/src/machines.rs`) checks both shipped homes have the food, the seeds, the tower, the stations and every recipe input the chain uses.

**Each start has its own opening (ship homes increment 6, 2026-10-12).** A new character is given its start's `opening` (data/homes/starts.ron): the Homestead's First Steps above. (The Cabin's **Settling In**, `gs_first_steps_cabin`, went with the cabin start and the seed ship on 2026-12-18.) The mess hall and the recreation room are destinations of a new kind, `at: Some(NearestVolume(zone_type: ...))`: the ship's labelled volume of that zone type nearest the player's own front door (nearest where they stand, for a guest), the place being its whole floor plus the destination's radius (the ship's volumes are published every frame beside the front door, `publish_front_door`, `SHIP_PLACES_KEY`). The Quests page never offers another start's opening (`ship::starts::opening_quests`).
- Data: `data/quests/getting_started.ron` (`gs_first_steps`), `data/entities/destinations.ron` (`mess_hall`, `recreation`), `data/homes/starts.ron` (`opening`)
- Tests: `src/engine/crossing_tests/quests_opening.rs` (the engine's since the crate split moved tests that reach up) (`a_trip_to_the_mess_hall_walks_on_this_data`, `the_mess_hall_is_the_nearest_one`), `crates/humanity-systems/src/quests/mod.rs` (`a_shared_place_aboard_is_its_whole_floor`)

**The survival chains, rung 1 (2026-11-20, docs/design/quest-chains.md section 4.3).** Eight offered or chained quests that teach water, food, rest, clean hands and first aid, each fact sourced in the data and refuted before it shipped: Water First (look at Hydration, fill and drink bottles, take in 2.5 L in one day, hold Hydration at 60 or more for a day), Food First (2,000 kcal in one day) and its branches Keep It and Grow Your Own (plant a crop, harvest a lettuce you grew and eat it; 2026-11-21), A Night's Sleep (Energy 25 or more for two days; a regular sleeper's day ends tired and above the line since Energy reaches it after 17 waking hours, Williamson and Feyer 2000, no nap needed), Clean Hands (Waste 75 or less for three days), Ready for Accidents and When Water Leaves You (mix and drink oral rehydration salts). Homestead start only (`QuestDef::starts`) until the per-start test (P10). The engine pieces:
- **Joins (P1):** `after: None / Quest / AnyOf / AllOf` replaced `prerequisite` (`quests/after.rs`); a finished quest starts every quest whose `after` names it and is met (Start Farming is `AnyOf(["tutorial_first_habitat", "food_grow"])`); the chain window draws a join once, under the branch taken.
- **Rewards that do not fit (2026-11-21):** a quest's item reward goes into the backpack by volume, as every pickup does, and what has no room goes to home storage (`quests::reward_into_pack`, filed by `engine::stock_piles::receive_machine_outputs` beside a hand craft's overflow); the completion notice says so in words (`quests.reward_to_storage`). Never dropped, never packed past the backpack's volume.
- **The tracked quest (P2):** `QuestTracker::tracked`, the Quests card's "Show on HUD" (words `quests.track*`, `quests.on_hud*`); the HUD shows the tracked quest, else the most recently accepted (`hud::hud_quest`), and the Play hub's Quests card the same.
- **The intake ledger (P3):** `crates/humanity-systems/src/intake.rs`, 24 hourly buckets of water, kcal, protein, carbohydrate, fat, fibre, vitamins (%DV) and minerals, written in `FoodSystem::consume` for what the body took in, saved in `BodySave::intake`.
- **Objective kinds Drink, Keep and Learn (E1 to E3):** `drink_<item>` from the food system; Keep reads `quests/readings.rs` (`vital.*`, `intake.*`) with a game-clock streak kept in the progress map (`keep_since_<step>`); Learn counts `learn_library:<file>` (the Library reader opening a guide) and `learn_how_to:<id>` (`HowToState::open`), reported with the views on the sim step (`engine/quest_hooks.rs` `report`). A Keep step's card shows the reading now, its band and the hours held (`gui::keep_line`, words `quests.keep_*`, `quests.reading_*`, `quests.unit_*`).
- Data: `data/quests/survival.ron`; the soak routine `data/sim/routines/survival_week.ron` (new routine acts Accept, View, Read, Craft, Plant, PlantTower, Compost, and an act's `day`). BUG-337 (Energy drained while asleep) fixed with it.
- Tests: `a_join_starts_from_any_one_of_its_quests`, `a_keep_step_holds_on_the_game_clock_and_starts_again_when_it_slips`, `a_reward_too_big_for_the_backpack_goes_to_home_storage_and_says_so`, `the_hud_quest_is_the_tracked_one_else_the_most_recent` (quests/mod.rs), `the_hud_shows_the_tracked_quest_with_two_and_three_running` (gui/pages/hud_quest_tests.rs), `a_drink_is_reported_as_a_drink_and_eating_is_not` (food.rs), `the_intake_ledger_counts_what_the_body_took_in_and_survives_a_save` (save_load_body_tests.rs), `the_survival_chains_finish_in_the_soak` (engine/frame_sim_tests.rs: every survival quest finished in the headless sim runner on the real systems in 70 game days, Start Farming started through its join, and a regular sleeper never under the fatigue line from the first morning on, `HumanityOS --sim soak --routine survival_week --days 70`).

### Combat
Damage calculation, status effects. **⚠️ `CombatSystem` NOT registered, never ticks (see the lint).**
- Native: `crates/humanity-systems/src/combat/`

### Economy
Fleet resource management. **⚠️ `EconomySystem` NOT registered, never ticks (see the lint).**
- Native: `crates/humanity-systems/src/economy/`

### Economy Automation Phase 1: the living production chain (v0.663)
The operator's living-ecosystem loop, running with ZERO player interaction after one
click: commission a mining drone (with "Keep mining" checked) and raw asteroid ore
becomes finished tools on its own. Three pieces:
- **AutoRefine machines** (`data/machines/home.ron` `auto_recipe` -> `AutoRefine` ECS
  component): a machine continuously runs one recipe against the HOME inventory
  whenever the inputs are in stock -- the refinery auto-runs `refine_rock` (drone rock ->
  iron and all the rest; the smelter on ore and coal until 2026-12-22), the NEW workbench machine auto-runs `craft_hammer` (840 g of iron
  -> a hammer; iron and a plank until 2026-12-22). Inputs consumed from home stock, timed batch per machine (machines run
  concurrently), outputs land back in home stock. Deliberately no skill gate: owning
  the machine is the unlock. Data-driven -- any machine gains auto production by
  adding `auto_recipe` in the RON, no code.
  **Since BUG-150 (2026-10-04) "home stock" is home storage only:** a machine never
  takes from the player's backpack (the sawmill used to saw the logs the player
  carried), its status line says "waiting for X in home storage", and the drone
  unloads its haul into home storage, so the chain still runs untouched. A quest's
  Gather step counts what the home holds as well as what is carried.
- **Drone standing orders**: the Mining panel's "Keep mining" checkbox turns a
  commission into a standing order (`auto_mine_order`); the drone re-launches the
  same trip after every delivery until the asteroid depletes (which removes the
  target and ends the loop naturally) or the box is unchecked.
- **Game-time economy clocks** (`systems::time::scaled_dt`): craft timers, drone
  phase timers, and manufacturing progress all scale with `time_scale`, so
  "accelerated for testing" speeds the whole economy, not just the wall clock
  (previously they all ran on raw frame dt and ignored the time scale).
Locked by 5 new tests, incl. `full_chain_drone_rock_becomes_a_hammer_untouched`: one
drone commission -> rock -> refined iron -> auto-crafted hammer, untouched.
- Native: `crates/humanity-systems/src/crafting/mod.rs` (AutoRefine arm + completion redirect), `crates/humanity-systems/src/mining.rs` (standing order), `crates/humanity-systems/src/time.rs` (`scaled_dt`), `crates/humanity-systems/src/manufacturing.rs`, `crates/humanity-core/src/ecs/components.rs` (`AutoRefine`), `crates/humanity-ship/src/machines.rs` (`MachineDef::auto_recipe`), `src/lib.rs` (spawn + bridge), `src/gui/pages/inventory.rs` ("Keep mining")
- Data: `data/machines/home.ron` (the refinery's `auto_recipe` + the new workbench machine)

### Real amounts of material: grams, real rock and the refinery (2026-12-22)
The operator: "We're not really concerned about dollar value. We need sheer volume." Rungs 1 and 2 of docs/design/ore-to-parts.md.
- **Materials are weighed.** An item id that ends in `_g` is counted in grams and shown as "850 g", "3.5 kg" or "2 t" on every page of the app and the website (`humanity_core::amount`, `web/shared/amount.js`); the trading post prices it by the kilogram. No recipe makes more than goes into it (`tests/recipe_mass_lint.rs`).
- **Asteroids are rock.** Each is a lump of one kind (stony, carbonaceous, metallic) and weighs what its size says; a drone brings home 85 kg of it, and its window says what that makes. What a tonne of each kind holds is real, with its source (`data/asteroids/rock.ron`).
- **The refinery** takes any of it apart: iron, nickel, water, carbon, sulfur, a trace of copper, tin, silver, gold and platinum, and slag; aluminum, chromium and titanium too. What is less than a gram is kept in the machine until it makes one. It smelts as well, and stands where the smelter did.
- **Settings > Gameplay > Machine speed**: Simplified (60 times faster, one number in `data/gameplay/levels.json`) or Realistic.
- Native: `crates/humanity-core/src/amount.rs`, `crates/humanity-systems/src/refining.rs`, `crates/humanity-systems/src/mining.rs`, `src/engine/machine_speed.rs`; web: `scripts/lib/rock.js` (the recipe book's rows)
- Tests: `a_trip_to_m12_leaves_the_refinery_as_metal`, `a_tonne_of_rock_comes_apart_into_a_tonne` (refining_tests.rs), `scripts/tests/rock-web.test.js`

### The home's 3D printers (2026-12-22)
The operator: "We'll have really advanced 3D printers in the future so let's make sure we design around that." Rung 3 of docs/design/ore-to-parts.md.
- **Two printers**, metal and plastic, stand in the pod beside the refinery (and in the forge room of both older homes); each can be built at a workbench and placed from the Construction page.
- **A print needs no recipe**: it takes the part's own weight of its own material and 3% more. The game works out one for everything `data/printing/made_how.ron` calls printed: 128 tools, pots, knives, buckets and parts. `data/printing/printers.ron` says what each printer melts, how fast and how big a part.
- **A list for every machine that works by itself**: put things on it from Crafting (On your machine), the machine's own card or Your home; it works through them in order, at home and while you are away, and then goes back to what it keeps in stock.
- **Every item's card says how it is made**: printed, put together, forged, grown, found and so on.
- **The trading post pays for skill again** (BUG-643): a hand-made thing is worth its material and its maker's time.
- Native: `crates/humanity-systems/src/printing.rs`, `crates/humanity-systems/src/home_actions/` (the lists), `src/gui/home_acts.rs`, `src/gui/pages/crafting.rs`; web: the recipe book lists the prints (`scripts/lib/print.js`)
- Tests: `crates/humanity-systems/src/printing_tests.rs` (`a_hammer_a_pot_and_a_chair_leg_from_a_days_rock_at_home`, and the same while away)

### Every weapon, piece of armor and round is made at home (2026-12-22)
The operator: "They'd offer everything since players need to be able to print everything at their home."
- **All 354 of them.** A longsword, a steel helmet or a breastplate comes off the metal printer whole. A bow, a gun, a spear or a padded coat is put together at the workbench: the printers make its metal, plastic and ceramic parts, and the wood, cloth and leather are cut to fit. A kit weighs what the thing weighs, and the rest of a plank is sawdust.
- **With Machine speed on Realistic** the parts are printed first (steel parts, iron parts and so on, half a kilogram at a time); in Simplified the kit takes the beads and its card says so.
- **A game, not a manual**: a recipe says what a thing is made of by weight, and nothing of how a real gun or round is made.
- **Crafting's search** finds things by kind, material, station and skill as well as by name ("armor", "steel", "tailoring"), in the app as on the website.
- `data/printing/put_together.ron` (what each is made of, a text file), `data/printing/made_how.ron`, `data/feedstock/forms.ron` (`printed`)
- Native: `crates/humanity-systems/src/kits.rs`; web: `scripts/lib/print.js` (the recipe book's rows)
- Tests: `crates/humanity-systems/src/kits_tests.rs` (`every_weapon_and_piece_of_armor_is_made_at_home`)

### Everything else a home needs is made at home too (2026-12-22)
The operator: "They'd offer everything since players need to be able to print everything at their home." No kind of item is without an answer: it has a recipe, or its card says why no home makes it.
- **Clothes, power tools, lamps, kitchen things, instruments, books and paper** are made from their own weight of what they are of, each at the machine that really makes it: a coat at the sewing machine, a blanket on the loom, an enamel mug at the kiln, a defibrillator at the electronics bench. With Machine speed on Realistic the hard parts are printed first, and plastic for clothes is spun, not printed.
- **Spinning gives thread, and weaving turns thread into cloth.** Fiber and thread are counted by weight, and wool has a use.
- **The dock's printer builds the rest of the vehicles**: sedan, cargo truck, buses, tractor, excavator, motorboat, submarine, airplane, helicopter, cruiser and three railway cars. The rolling mill rolls steel plate and rail.
- **Rock gives salt, lye and potassium bicarbonate as well as metal**, each by what a tonne really holds; the chemistry set mixes toothpaste and slug bait; Canned Food is a pint of chili canned at home by the USDA guide's tested recipe.
- **Fourteen things no home makes**, and the card of each says why: six medicines and rehydration salts come from a laboratory, blood from a person, garden insects breed, and the game does not say how gunpowder is made. The trading post sells them all.
- `data/printing/put_together.ron` (`stations`, a line's `station`), `data/printing/made_how.ron` (`not_made`), `data/feedstock/forms.ron` (`whole`, `soft`)
- Tests: `crates/humanity-systems/src/kits_tests.rs` (`everything_has_a_recipe_or_says_why_not`, `a_thing_is_made_where_it_really_is`), `refining_tests.rs` (`rock_gives_salt_and_lye_and_nothing_is_counted_twice`)

### The recycler, the rolling mill, and glass and ceramic prints (2026-12-22)
Rung 4 of docs/design/ore-to-parts.md.
- **The recycler** melts scrap back into beads by itself, and takes a whole thing apart only when a person asks (Crafting, Recycling, or the Recycle button): a thing of one material comes back as its own weight, a thing put together as the parts every recipe for it took. A worn-out tool leaves its metal as scrap. `data/printing/recycler.ron`.
- **The rolling mill** makes rod, strip and wire. With Machine speed on Realistic, a recipe worked by hand asks for the form a smith would use; in Simplified it takes beads and its card says the bar comes first, and only wire is made. The home is wired in aluminium. `data/feedstock/forms.ron`.
- **The glass and ceramic printer** makes cups, jars, plates, pots and tiles from glass beads or ceramic powder, which is ground from the refinery's slag.
- **Every recipe balances**: cloth and leather are counted by weight, brass takes brass, and a recipe that loses over a tenth of its weight says where it went (`data/recipe_mass_notes.ron`).
- Native: `crates/humanity-systems/src/recycling.rs`, `feedstock.rs`, `printing.rs`, `crafting/losses.rs`; web: `scripts/lib/print.js`
- Tests: `recycling_tests.rs`, `feedstock_tests.rs`, `printing_tests.rs`; `tests/recipe_mass_lint.rs`

### The bead pipe, the freight door and the district's plant (2026-12-22)
Rung 5 of docs/design/ore-to-parts.md.
- **The bead pipe** is a line like water and power: draw it on the Construction page from the refinery or the recycler to the printers and the rolling mill. The homes come with it. With Machine speed on Realistic a printer no pipe reaches waits and says so; in Simplified it needs none.
- **The freight door at the trading post**: what your pack cannot take of a purchase goes home, and the Sell tab lists the materials in your home's storage, sold by the kilogram or all at once. Aboard your ship only.
- **Leftover slag** (Settings > Gameplay): a home keeps 500 kg, and the district's plant takes the rest and, at the real speed, sends back the aluminium, titanium and chromium in it. Or keep it all.
- **The refinery's oxygen** joins the ring's air.
- Native: `crates/humanity-ship/src/machines.rs` (`off_the_bead_pipe`), `crates/humanity-systems/src/refining.rs` (`SlagKept`), `crates/humanity-systems/src/economy/mod.rs` (`vendor_sell_from_home`), `src/engine/stock_piles.rs` (`sell_from_storage`), `src/gui/pages/vendor.rs`
- Tests: `at_the_real_speed_a_printer_waits_for_its_bead_pipe`, `what_a_pack_cannot_take_goes_home_by_the_freight_door`, `a_tonne_sold_from_home_storage_leaves_the_containers`, `slag_over_what_the_home_keeps_comes_back_as_light_metals`

### The tug, the dock's printer and the ship's hauler (2026-12-22)
Rung 6 of docs/design/ore-to-parts.md: tonnes instead of kilograms.
- **The mining tug**: a 300 kg craft printed at the dock that brings home about 8 t of rock a trip, less from further out, where the drone brings 85 kg. The Mining panel chooses which one flies. Its propellant is your home's own water, on Realistic. `data/mining/drones.ron`.
- **The dock's printer** makes whole vehicles from their materials, 5 t an hour, asked for on the Crafting page. It is the ship's, so it takes no room at home, and what it finishes parks by your home or waits for a free place there.
- **Your share of the ship's hauler**: choose a kind of rock on the Mining panel, and what was in 10 t of it comes to your home storage by the freight door with every load, while you are away too, until you hold 1,000 t. `data/mining/hauler.ron`.
- Native: `crates/humanity-systems/src/mining.rs`, `crates/humanity-systems/src/hauler.rs`, `crates/humanity-systems/src/crafting/mod.rs`, `src/engine/sim_boot.rs` (`park_arrivals`), `src/engine/home_spawn.rs` (`spawn_shared_machines`), `src/gui/pages/inventory.rs`
- Tests: `mining_costs_tests.rs`, `hauler_tests.rs`, `the_docks_printer_builds_vehicles_by_itself_by_their_weight`, `what_the_docks_printer_finished_parks_beside_what_stands_there`

### Economy Automation Phase 2, Stage 1: Vehicle Kits (v0.677)
The operator's staged vehicle pipeline (decision 2026-07-02: BOTH item and world-spawn
models, staged). Stage 1 makes big end-products CRAFTABLE as an oversized flat-pack
"kit" ITEM that reuses the whole existing crafting/storage chain, then DEPLOYS into a
real, persistent Vehicle entity standing in the world:
- **Kit items + recipes are pure data**: `truck_pickup_kit_0` / `rover_kit_0` rows in
  `data/items.csv` (category `vehicle`, subcategory `kit`), workbench recipes in
  `data/recipes.csv` (steel + iron + rubber), and the kit->vehicle mapping with body
  proportions in `data/vehicles/kits.ron` (`VehicleKitRegistry`). Adding a deployable
  vehicle is data rows, no code (infinite-of-X).
- **Deploy action**: the inventory item card shows Deploy for vehicle kits ->
  `pending_deploy_kit` -> `deploy_kit_request` channel -> `VehicleSystem::handle_deploy`
  (first registration of VehicleSystem; its enter/exit/mech arms stay dormant until
  Stage 3). Registry lookup happens BEFORE consume so an unknown kit never costs the
  item; survival consumes the kit, creative deploys free (same semantics as crafting).
- **The vehicle is real world content**: spawned 6 m in front of the camera at floor
  level facing the player's look direction, rendered as body/cabin/4-wheel primitives
  scaled from the registry (build-once meshes, drone-dock pattern), and persisted in
  `WorldSave.deployed_vehicles` so a parked truck survives an app restart.
Locked by 8 tests incl. one-kit-cannot-become-two-vehicles and the save round-trip.
Next: Stage 3 (physical transport the player can follow or take over).

### Economy Automation Phase 2, Stage 2: Factory World-Spawn (v0.679)
Factories now END the production chain in a vehicle standing on the lot, not an item
on a shelf. (Its machine, a vehicle factory on the home's plot, was retired on 2026-12-22 for the
ship's printer at the dock, above; the rest stands.)
- **Vehicle-class outputs**: any recipe output the kit registry resolves as an
  assembled vehicle world-spawns at the factory pad instead of the inventory
  (`CraftingSystem::deliver_outputs`, shared by timed + instant completion). A full
  backpack cannot stall the line (`outputs_fit` skips vehicle outputs); a machine
  despawned mid-batch still delivers at the pad captured at start; a MANUAL
  assemble craft rolls the vehicle out in front of the player.
- **Machines have a world pose now**: every home-machine ECS entity carries a
  Transform (resolved position from load_world; raw offset in menu mode) -- the
  factory pad, and the anchor for future per-machine spatial behavior.
- Factory-spawned vehicles are the same persistent Vehicle entities Stage 1 deploys
  (rendered by the same pass, saved in `WorldSave.deployed_vehicles`).
Locked by 5 tests incl. the full-backpack line, mid-batch despawn, and a data lint.
- Native: `crates/humanity-systems/src/crafting/mod.rs` (`deliver_outputs`, `ActiveCraft::pad`), `src/lib.rs` (machine Transform)
- Data: `data/recipes.csv` (`assemble_truck` and the rest at `dock_printer_0`)

### The home's berth: where its vehicles park (2026-12-20, BUG-578)
A home design names its berth (`berth` in `data/homes/homestead.ron`, `HomeBerth`), a rectangle in
home-local metres where its vehicles park nose to tail. The homestead's is the near half of its
street beside the garden, clear of the gate's walk, until the hangar under the home can be reached
(docs/design/home-grid.md section 12.10). A brand-new home's starter vehicles (the Nova) park there
once the home stands on its plot, instead of in the garden, and a vehicle on the berth goes with the
home when it moves to another plot or is put away, saves included.
- Native: `crates/humanity-ship/src/ship_structure.rs` (`HomeBerth`, `home_berth_spots`), `src/engine/sim_boot.rs` (`park_arrivals`), `src/engine/home_plot.rs` (`carry_berth_vehicles`, `carry_saved_berth`)
- Data: `data/homes/shipped/homestead.ron`, `data/homes/homestead.ron`

### Economy Automation Phase 2, Stage 3 slice 1: Vehicles Move (v0.680-v0.682)
The first moving vehicles. The **Vehicles section** (on Your home, under Your things, since
2026-12-20; the Inventory page's until then) lists every
vehicle standing in the world (name, live distance, status); **Summon** a distant
one and it drives itself to you -- straight-line travel on game time, yawing to
face its motion, parking within 4 m ("En route to you..." while moving). Stage 2's
pad lanes automatically reuse the slot a summoned vehicle vacates.
- `VehicleRoute { dest, speed_mps, arrive_radius }` ticked by VehicleSystem;
  removed on arrival. Transit is deliberately NOT persisted (a mid-transit save
  restores the vehicle parked in place, consistent with drone flights).
- Per-vehicle speeds in `data/vehicles/kits.ron` (truck 8 m/s, rover 6 m/s).
- **Live production status (v0.681)**: the same section shows one honest line per
  auto machine each tick -- "Assemble Rover — 42%", "waiting for Steel Ingot x6",
  "pad full, line paused" -- covering assembler, smelter, and workbench (from the
  operator's field test: the assembler sat idle with no rubber and nothing said so).
- **Docking sequence (v0.682)**: the hangar drone lifts off (~2 s to +4 m) before
  vanishing and settles back down on return, instead of popping.
- Web parity: none by design -- these are views into the live 3D world, which the
  web client does not render.
Remaining Stage 3: follow-cam, take-over driving (VehicleSystem's dormant
enter/exit arms), the buy-side order flow (gated on the wallet/currency decision).
- Native: `crates/humanity-systems/src/vehicles/mod.rs` (summon + `tick_routes`), `crates/humanity-systems/src/crafting/auto_lines.rs` (`auto_craft_lines`), `src/gui/pages/inventory.rs` (Vehicles section), `src/net/sync.rs` (crew grounding, v0.681), `src/lib.rs` (sync + bridges + `drone_dock_anim`)
- Native: `crates/humanity-systems/src/vehicles/mod.rs` (registry + deploy arm), `crates/humanity-core/src/ecs/components.rs` (`Vehicle`), `src/lib.rs` (registry load + channel + bridge + render pass), `src/gui/pages/inventory.rs` (Deploy button), `crates/humanity-systems/src/persistence.rs` + `src/save_load.rs` (`deployed_vehicles`)
- Data: `data/vehicles/kits.ron`, `data/items.csv` (kit rows), `data/recipes.csv` (kit recipes)

> The old "Navigation" and "Logistics" support-module entries were removed 2026-07-02:
> `crates/humanity-systems/src/navigation/` (deleted) and `crates/humanity-systems/src/logistics/` (deleted) were deleted in the v0.674.0
> dead-code sweep (zero callers). `crates/humanity-systems/src/transportation.rs` (CargoVehicle routes)
> still exists unregistered and is the Stage 3 raw material.

---

## Construction and Build Editor (v0.455 - v0.606)

The in-app homestead builder. An overlay editor (gated by the `construction_active` flag in
`src/gui/mod.rs`, NOT a `GuiPage` variant) over the 3D viewport: a left object browser + 3D astral
camera + a right details pane + a bottom placement palette. The panel UI lives in `construction.rs`;
the input/gizmo/grab/duplicate/snapshot logic lives in `src/lib.rs`.

### Build Editor Shell
Three-zone editor: resizable left `SidePanel` (search box at top + collapsible sections), center orbit
viewport, right detail pane that routes to the selected object's editor, and a bottom placement palette.
Save/Close pinned to the bottom of the left panel so "Save home" is never off-screen.
- Native: `src/gui/pages/construction.rs` (`draw`, `draw_wall_editor`)
- Flag: `src/gui/mod.rs` (`GuiState.construction_active`)

### Unified Object Browser (v0.596 - v0.598)
One single-line row per object across every type (walls, structures, machines, lights, roads, conduit
nodes), grouped into collapsible per-type sub-headers with counts. A filter box and per-type collapse.
Double-click a row to fly the camera to that object.
- Native: `src/gui/pages/construction.rs` (`draw_object_browser`); filter via `construction_object_filter`; focus via `construction_focus_request` (consumed in `src/lib.rs`)

### Move / Select / Duplicate Gizmos (v0.549 - v0.600)
Tap-to-select vs hold-to-move on every object; drag corner-nodes, machines, openings, lights,
road/conduit nodes, and the player-spawn avatar. Double-click-to-focus. Duplicate the selected object
with Ctrl+D. Grid-snap toggle (0.25 m). Constant-width "line circle" gizmo bounds visible through walls;
the active grabbed gizmo RGB-cycles.
- Native: `src/lib.rs` (`construction_duplicate`, the `construction_*_grab` states), `src/gui/pages/construction.rs` (browser hints, grid-snap toggle)

### Lock Per Object Type (v0.614)
Each object-browser type-group has a "Lock type" toggle: a locked type (walls, structures, machines,
lights, road/pipe nodes) can't be selected or grabbed in the viewport, and shows no `[x]` in the browser
-- so on a busy build you lock your walls while arranging machines and never fat-finger them. The group
title shows `[locked]` in the warning colour. (Viewport HIDE-per-type is a deferred follow-up.)
- Native: `src/gui/mod.rs` (`construction_locked_types`), `src/gui/pages/construction.rs` (the per-group toggle), `src/lib.rs` (the pick dispatch gates each `try_pick_*` on the type not being locked)

### Alignment Snap Guides (v0.613)
While dragging any object, its X and/or Z snaps to the nearest other object within 0.3 m (independent per
axis, applied after grid-snap), and a faint amber guide line spans the box along the snapped axis so you
see what you are lining up with. Walls contribute both corners; the dragged object is excluded.
- Native: `src/lib.rs` (`snap_to_alignment` pure helper + `gather_other_positions`, wired into `apply_object_drag`; the guide line drawn into the construction overlay's `ring_lines`)

### Pipe materials and marker bands (2026-10-04)
Pipes, hoses and cables draw their real MATERIAL (copper tube, rubber hose, a power cord's or a data
cable's jacket, from `data/piping/pipe_materials.ron`), and coloured MARKER BANDS say what flows inside,
from the ship's marking scheme, ISO 14726 (`data/piping/marking_schemes.ron`, every row citing
`docs/reference/findings/2026-10-04-pipe-marking-standards.md`). Markers sit beside each machine, just past
each bend and never more than 6.1 m apart (GSFC's 20 ft) along a run, generated from what the line
carries, never typed (honest by construction): its connection kind, made specific only by the machine it
leaves (a machine type's `outlet_media`, `MachineHome::line_content`), so water leaving the purifier is
marked drinking water, an air handler's line condensate, the toilet's line waste, and the cistern's untreated
water fresh water's group colour alone. Grain conveyed to the silo is deliberately unmarked (ISO 14726 does not
cover cargo). Two modes, Settings > Gameplay > Pipe markings: Simplified (one band of the main colour) and Full
(the scheme's whole marker: potable water blue-green-blue, condensate blue-yellow-blue, electrical lines
MIL-STD-1247D's brown and orange stripes). Copper is drawn with measured copper's reflectance. The registry also carries ISO 20560-1, ASME A13.1, BS 1710, DIN
2403 and MIL-STD-1247D for the Real side. All bands of one colour are one merged mesh (one draw per colour).
The build editor's utility legend reads the same scheme. Dev pin: showcase `{"pipe_marking":"full"}`.
- Native: `crates/humanity-ship/src/pipe_marking.rs` (registry, placement, bands), `crates/humanity-ship/src/pipe_materials.rs`,
  `src/engine/pipe_markers.rs` (merged band meshes, mode switch), `src/engine/home_meshes.rs`
  (`rebuild_connection_objects`), `crates/humanity-ship/src/machines.rs` (`connection_color` = the scheme's main colour, `line_content`,
  `gizmo_colours`: the 3D port gizmos in linear light, dark band colours outlined), `src/gui/pages/construction.rs`
  (`legend_look`: the editor legend is an outlined swatch of the pipes' marker beside theme text)

### Run catalogs: rules and materials as data (spline routing rung 0, 2026-11-02)
What pipes, hoses, tubes and cables ("runs") are made of, and the "to code" rules they are laid by, as
data rows with a source each: the foundation the spline routing rungs build on
(`docs/design/spline-routing.md`). ONE material catalog: `data/piping/pipe_materials.ron` grew from the
pipe looks into every material's behaviour class (Rigid, Bendable, Flexible), form, what it may carry,
tags, and its SIZES (outside and inside diameter, DN, minimum bend radius by method, stick length,
mass per metre, roughness, temperature rating, and for cable the AWG, ampacity, voltage rating, ohm per
metre, bandwidth, range, RF emission, cost per metre). The old cable registry
(the old `data/utilities/conduits.ron`) merged in as size rows of their materials, every id kept, so a
connection's pinned `spec` resolves to look, behaviour and specs; WiFi is a radio link row (a data
medium with no run). Copper Type L (drawn and annealed, CDA Table 4.1's bend radii), PEX, CPVC,
coiled CPVC, PVC, steel, CSST, hydraulic and rubber hose, portable cord, NM-B and THHN (Southwire's
radii), Cat6, OM4 fibre, EMT, and the fictional superconductor. `data/piping/run_rules.ron`: 101 rules,
every kind of the design's 7.1 (bend radius, fittings only, support spacing and nearness, separation,
keep-out, vertical order, no shared holes, supports or bundles, slope, drain turns, penetrations, pull
limits, fill, allowed materials) grouped into three profiles, `dwelling_us` (24 CFR 3280, UFGS, makers),
`ship_us` (46 CFR, IEEE 45.8) and `spacecraft` (NASA-STD-8739.4A, FAA AC 43.13-1B), each rule with its
standing there (Law, Standard, Specification, Guidance, Maker, Ours) so the editor calls only law
"code". `fittings.ron` (elbows, R38's drain bends, tees, couplings, glands, transits, plates, PEX bend
supports), `anchors.ron` (straps, cushioned clamps, rod hangers by pipe size, J-hooks, trays, ties,
protector ramps), `benders.ron` (Klein's EMT benders, copper benders at the CDA's radii). Every row
names a finding of the 2026-11-01 findings (R1..R44, D1..D19) or `Ours` with a reason; the tests read
the findings documents' numbered paragraphs, so a row with no source, or naming a finding that does
not exist, fails `just validate-data`. All of it loads disk-first and relay-safe; nothing evaluates the
rules yet (rung 8), and the game routes, draws and simulates as before. The drinking-water copper-only
rule is the ship profile's `Ours` row (the operator's v0.535 rule; an open question in the design's
section 19).
- Core: `crates/humanity-core/src/run_materials.rs` (the catalog's types and loader, here because
  `utilities` reads its cable specs), `crates/humanity-core/src/row_source.rs` (`Source`, the findings
  check), `crates/humanity-core/src/utilities.rs` (`conduit_types()` is a flat view of the catalog's
  checkable rows)
- Ship: `crates/humanity-ship/src/run_rules.rs` (`RunRules`, `RuleKind`, `Applies`, `Standing`), `crates/humanity-ship/src/run_fittings.rs`,
  `crates/humanity-ship/src/run_anchors.rs`, `crates/humanity-ship/src/run_benders.rs`, `crates/humanity-ship/src/pipe_materials.rs` (today's four drawn
  kinds over the catalog)
- Data: `data/piping/pipe_materials.ron`, `run_rules.ron`, `fittings.ron`, `anchors.ron`, `benders.ron`
- Tests: `shipped_run_rules_find_the_nm_cable_spacing_in_the_dwelling_profile` (24 CFR 3280.808's 1.37 m),
  `shipped_catalog_carries_the_cda_radius_for_half_inch_annealed_copper` (57 mm), the `*_cite_real_findings`
  and `shipped_*_registry_parses_and_is_sound` tests; `crates/humanity-ship/src/machines.rs`
  `shipped_connection_specs_resolve_through_the_material_catalog` (every pinned spec resolves)
- Check: `scripts/check-run-sources.js` (the same source rules in `just lints` and CI, which runs no lib
  tests; its test `scripts/tests/run-sources.test.js`, in `just rig-tests`)
- Design: `docs/design/spline-routing.md` (rung 0); findings `docs/reference/findings/2026-11-01-pipe-and-cable-routing-rules.md`

### Conduit Flow Visualization (v0.622, refined v0.623)
Makes connections legible in a dark room. Every pipe was drawn as a STATIC line in its utility colour
(the `connection_color` legend), faintly emissive; since 2026-10-04 a pipe draws its material and its
marker bands instead (see "Pipe materials and marker bands" above), and the legend is the ship's marking
scheme. The SELECTED machine's
connections additionally get animated rainbow marker spheres travelling along their routed path in the
flow direction, so it's obvious which runs go to/from the thing you're inspecting (v0.623: selected-only,
where v0.622 animated every pipe -- the change both declutters the view and keeps the render loop cheap
no matter how many conduits the home has). Build-mode only, gated on the "Helper gizmos" toggle; the
markers are small (0.10 m) beads with moderate emissive so they read as spheres, not flat discs.
- Native: `src/lib.rs` (`connection_flow_paths` carries `(path, from_id, to_id)` from `rebuild_connection_objects`; the render loop animates only `from_id`/`to_id == construction_machine_selected` via the `flow_rgb_mats` rainbow), `crates/humanity-ship/src/machines.rs` (`connection_color` legend, read from the ship's marking scheme since 2026-10-04)

### Rail cars -- the rail line comes alive (M2b, v0.637)
A small car now animates along each rail edge in build mode, so the rail graph (v0.635) reads as a living
transit line rather than static topology. Render-only (no state, no new field): mirrors the conduit flow-
marker pattern -- a box `RenderObject` slides from rail-node A to B by a `start_time`-driven phase, looping,
oriented along the track, one per edge (staggered). Confirms the rail graph at a glance; full passenger/
cargo routing + stops is later M2b.
- Native: `src/lib.rs` (`rail_car_mesh`/`rail_car_mat` + the per-edge animated car in the render loop)

### Viewport hide-per-type (declutter) (v0.636)
A per-type HIDE toggle in the object browser, beside the existing Lock toggle, for each type group
(Walls / Structures / Machines / Lights / Road nodes / Pipe nodes). Hiding a type skips its meshes +
gizmos in the 3D view and makes it un-pickable -- so a busy build can be decluttered to focus on one
system at a time. Machines hides the machine bodies + bounds cubes + port nodes; Pipe hides the routed
pipes + conduit-node rings; Road hides the road-graph gizmo; all six disable picking (like Lock). The
group header shows a `[hidden]` badge. Not serialized (a pure view toggle), mirroring lock-per-type.
- Native: `src/gui/mod.rs` (`construction_hidden_types`), `src/gui/pages/construction.rs` (Hide/Show toggle + `Act::ToggleHidden`), `src/lib.rs` (render + pick gating on the hidden set)

### Mothership rail graph (M2 transit) (v0.635)
The first transit network of superstructure M2 (`docs/design/mothership-superstructure.md`): a RAIL line as
a NODE + EDGE graph, generalising the v0.592 paired-train-platform link into a multi-stop line. Mirrors the
road graph exactly. `HomeStructure` gained `rail_nodes` + `rail_edges` (serde-default; `RailNode` = id +
(x,z) like `RoadNode`, `RailEdge` = from/to) with `add_rail_node` / `remove_rail_node` (prunes touching
edges) / `add_rail_edge` (refuses self-loop, unknown endpoint, or either-direction duplicate). A "Rail"
editor panel drops stops + wires edges (from/to pickers); a gizmo renders each stop as a pale-gold ring
and each edge as a straight track line. Cars + multi-stop routing are M2b.
- Native: `crates/humanity-ship/src/home_structure.rs` (`RailNode`/`RailEdge` + the rail-graph methods + tests), `src/gui/pages/construction.rs` (`draw_rail_editor`), `src/lib.rs` (rail-graph gizmo render), `src/gui/mod.rs` (`rail_edge_from`/`rail_edge_to`)

### Zone interactivity -- click / drag / duplicate (v0.634)
Zones (the macro districts from M1) became first-class gizmo objects, like machines/nodes. Click a zone
box in the 3D view to SELECT it (ray-vs-AABB pick, runs last so it never steals a click from anything in
front); the selected box highlights bright white and its detail shows on the right -- type + purpose,
editable origin/size, and Duplicate / Remove / Deselect. Drag a selected zone on the floor (its centre
follows the cursor). `duplicate_zone` clones a zone with a fresh id nudged +2 m. No new persisted field
(`construction_zone_selected` is a pure selection); zones render live so edits show immediately.
- Native: `src/lib.rs` (`try_pick_zone` + `ObjectGrab::Zone` drag + selected-zone highlight), `crates/humanity-ship/src/home_structure.rs` (`duplicate_zone`), `src/gui/pages/construction.rs` (`draw_zone_detail` + dispatch), `src/gui/mod.rs` (`construction_zone_selected`)

### Machine rotation (yaw) (v0.633)
A placed machine can now be ROTATED about its vertical axis -- so a box-shaped machine (a teleporter, a
server, a battery bank) can face a chosen direction instead of always being axis-aligned. `MachineInstance`
gained a `rotation` yaw field (degrees, serde-default 0, so every existing home + array cell is unchanged);
it flows through `PlacedMachine` into the renderer (`Quat::from_rotation_y`). The machine detail panel has
a Rotation control (a degree DragValue + a "+90" button); direct instances only (an array member has no
individual pose). Persists with Save.
- Native: `crates/humanity-ship/src/machines.rs` (`MachineInstance.rotation` + `PlacedMachine.rotation` + placements carry it), `src/lib.rs` (yaw threaded through `machine_objects` + applied in the machine RenderObject), `src/gui/pages/construction.rs` (Rotation control in `draw_machine_detail`)

### Conduit node TIERS + service-entrance grid-tie (v0.632)
The conduit pipe-graph gained its trunk-hierarchy controls (`conduits-node-graph.md` Stage 2 foundation +
`grid-hierarchy.md`). A selected conduit node's detail panel now sets its TIER -- Main (0) / Sub (1) /
Subsub (2) -- and the node renders sized by tier (a main line is a big ring, subs smaller) so the trunk-
and-branch reads at a glance. And a node can be flagged a GRID TIE / service entrance (where the home or
zone meets the external mothership/fleet grid), rendered as a distinct amber double ring. `ConduitNode`
gained a `grid_tie` bool (serde-default); both tier + grid_tie persist with the home.
- Native: `crates/humanity-ship/src/machines.rs` (`ConduitNode.grid_tie`), `src/gui/pages/construction.rs` (tier selector + grid-tie checkbox in `draw_conduit_node_detail`), `src/lib.rs` (tier-sized + grid-tie node rendering)

### Mothership ZONES, M1 -- the macro layout primitive (v0.631)
The first piece of the mothership superstructure (`docs/design/mothership-superstructure.md`): a ZONE is a
labelled, bounded VOLUME -- the macro analogue of a room. A `zone_types.ron` registry (infinite-of-X)
defines the districts the operator named -- residential, civic mall / meeting zone, industrial / factory,
hangar bay, mech bay, cargo, storage, agriculture, power, medical, transit hub -- each with a colour,
purpose, and default size. The Construction editor's "Zones" panel adds them (type picker -> drops one
centred in the footprint), lists them, and edits their origin/size; each renders as a colour-coded
wireframe box in build mode so the layout reads at a glance. Zones live on `HomeStructure` (serde-default,
so every existing home parses unchanged) and persist with Save. Data model only this stage -- transit
graphs (M2), the civic mall (M3), industrial+cargo (M4), hangar/mech (M5) build on it.
- Native: `crates/humanity-ship/src/structure.rs` (`ZoneType` + `zone_types()`), `crates/humanity-ship/src/home_structure.rs` (`Zone` + `zones` + `add_zone`/`remove_zone`), `data/blueprints/zone_types.ron`, `src/gui/pages/construction.rs` (`draw_zones_editor`), `src/lib.rs` (zone wireframe render)

### Room identity + the screens den (zone-named rooms, homestead increment)
Rooms detected from the walls (`HomeStructure::detect_rooms`) stop being anonymous: a room-grade
zone whose footprint contains a detected room's centre lends it its id, label and, through the new
`Zone::room_type` (a `data/rooms.ron` key), its FUNCTION: purpose, walk-up actions
(`data/rooms/room_actions.ron`) and access class, which the HUD's "you are in ..." surface reads
through `RoomTypeRegistry::function_for`. Rooms no zone covers keep `room_N`. Smallest containing
zone wins; a zone names at most one room; an unknown `room_type` warns and yields no actions. The
construction editor's zone detail panel has a room-type picker and shows what the pick resolves to
(GUI-first). The SCREENS DEN is the household's fixed workstation (the mothership bridge is the
"command deck", a different room). It began as a room of its own and, since 2026-11-13, is the east
end of the homestead's great room (zone `room-common`, x 42..55, z 43..51, rooms.ron `livingroom`,
whose actions carry the den's terminal, chat and tasks beside the living room's own;
`docs/design/home-grid.md` section 17.4). It is the mounting point for in-world screens
(`wall_screen`, `desk_monitor`, built since: see "In-world screens" and "Video on in-world
screens"): the web screen and the garden camera on its east wall and a chat desk monitor. Also added
room-grade zone types `room_garden` and `room_living`, and `room_type` on every house zone with a
rooms.ron entry.
- Native: `crates/humanity-ship/src/home_structure.rs` (`Zone::room_type`, `name_rooms_from_zones`, `room_actions_for`), `crates/humanity-ship/src/fibonacci.rs` (`RoomInfo::room_type`/`label`/`type_key`), `crates/humanity-ship/src/room_types.rs` (`lookup_type`, `function_for`, `RoomFunction`), `src/engine/home_meshes.rs` + `src/engine/world_load.rs` (RoomBounds join), `src/gui/pages/construction.rs` (`draw_zone_detail` room-type picker), `src/gui/mod.rs` (`room_type_registry`)
- Data: `data/blueprints/zone_types.ron`, `data/rooms.ron` (`livingroom`), `data/homes/shipped/homestead.ron` (zone `room-common`, the den's light and screens)
- Docs: `docs/design/home-and-ship-structure.md` section 2.5 (room identity), `docs/design/home-grid.md` section 17.4 (the screens den), `docs/game/ship_zoning_transit.md`

### Grow-light power meter (v0.664, homestead gap #5)
The honest teaching artifact docs/design/self-sufficiency.md called for ("turns red the instant any LED
is added past the free pump headroom"). A `grow_light` machine (100 W LED panel, matching
`data/electrical.ron`) is placeable from the construction palette in both home designs; the moment one
is placed, the Buildability panel grows a dedicated "Grow-light power meter" row: GREEN while the lights'
draw (watts x a documented 14 h/day crop photoperiod, `GROW_LIGHT_DUTY_HOURS`) fits inside the home's
free headroom (generation minus all non-grow-light demand), AMBER when the home starts eating its battery
reserves every day, RED when the lights ALONE outdraw everything the home generates -- with the plain-
language note "this is why the garden uses the sun." Pure + world-free (`MachineHome::grow_light_report`),
so an AI can read it before committing a design. Neither seed design places a light (the reference gardens
are sun-lit; discovering the meter is the lesson). Same release also fixed `utility_meters` counting each
battery bank's bus terminal as 48 kWh/day of phantom demand.
- Native: `crates/humanity-ship/src/machines.rs` (`GrowLightReport`, `GrowLightVerdict`, `grow_light_report`, `GROW_LIGHT_DUTY_HOURS`), `src/gui/pages/construction.rs` (`draw_buildability` grow-light section), `data/machines/home.ron` + `home_solo.ron` (`grow_light` catalog entry)

### Usage meters + home self-sufficiency (grid S2, v0.630)
The Buildability panel now shows per-utility USAGE METERS: for power (kWh/day), water (L/day), and data
(Mbps) it reports the home's daily GENERATION vs DEMAND and a self-sufficiency fraction. Framed to TEACH,
non-punitively (grid-hierarchy.md): "makes 4.5, uses 2.4 kWh/day -- fully self-sufficient (+2.1 to share
with the community)" or "... 60% self-sufficient (X imported from the grid)". Pure + world-free
(`MachineHome::utility_meters`, computed from the placed machines' catalog roles), so it runs in the
editor and an AI can read it; no penalty for consuming, just understanding what you use + make.
- Native: `crates/humanity-ship/src/machines.rs` (`UtilityMeter` + `utility_meters` + `data_supply_mbps`), `src/gui/pages/construction.rs` (`draw_buildability` usage section)

**The day record (2026-10-22, the operator's "Do rooms not automatically calculate their volumes on
the fly?").** The meters read the simulation: the machines' power tick (`ElectricalSystem`) records
what every placed machine drew, an hour at a time on the game clock, as a rolling record of its last
24 game hours (`crates/humanity-ship/src/machines/day_energy.rs`, `DayEnergy`), its request kept apart for the hours its
island had shed it. Once a machine has run a whole game day the meters charge that day (what it drew
plus what it asked for while shed: what the home needs); until then, and for a work station's idle
draw or a battery, the data's figure (`MachineDef::average_load_watts`, the estimate). So a fan in a
room made bigger or smaller, or a player's own room, is charged what its controller really did there.
Every daily figure reads the same record (`MachineHome::day_draw`): the Usage meter and the
Buildability energy balance, the grow-light meter, the Construction page's machine card ("Daily
energy"), the Home page's Energy, Water and Air loops (a live "running" line, `HomeLoop::meter`) and
the time away (`crafting::away::day_power_balance`). The pages say which figures are measured and which
are estimated. Saved with the home (`WorldSave::machine_day_energy`); the time away adds nothing to it.
- Native: `crates/humanity-ship/src/machines/day_energy.rs`, `crates/humanity-systems/src/electrical.rs` (step 3b), `crates/humanity-ship/src/machines.rs` (`DayDraw`, `DaySource`, `MeterSource`, `day_draw`, `grid_day_draw`, `loop_meter_line`), `src/gui/pages/construction.rs`, `src/gui/pages/homes.rs`; tests `crates/humanity-systems/src/day_energy_tests.rs`, `farming::humidity_tests::a_room_resized_changes_its_fans_day_on_the_meter`, `farming::heat_tests::the_time_away_charges_each_machine_the_day_it_drew`

### Viewport conduit-node placement + drag-a-port-to-a-node (build Phase 2, v0.629)
The pipe GRAPH is now built in the view, not via panel dropdowns. The Conduit-nodes panel has a "Place in
view" toggle: while active, clicking the floor drops a junction node there (a "main line" point); right-
click cancels. And a dragged machine PORT can now land on a conduit NODE (not just another machine) -- it
branches the machine onto the main line as a graph edge (`add_conduit_edge`, machine -> node), routed as a
real pipe. The drag preview snaps to a hovered node and rings it. Together this is the operator's "drag the
node to the main power line." Nodes already had drag + remove gizmos (v0.599); this adds in-view creation +
port-to-node wiring.
- Native: `src/lib.rs` (`construction_place_conduit_node` mode in the press chain; `port_drop_node_target`; the release-handler node branch; the preview snap-to-node), `src/gui/mod.rs` (the place flag), `src/gui/pages/construction.rs` ("Place in view" toggle)

### Pipes terminate at port nodes (grid S1, v0.628)
A wire/pipe now ROUTES TO the matching-utility port NODE (the v0.627 sphere+arrow gizmo above the machine)
instead of a generic floor anchor -- a water pipe plugs into the water node, the power wire into the power
node, so the two also leave the machine at different points (less overlap). Resolved from `port_pick` by
matching `port.utility.id()` to the connection's kind, falling back to the floor anchor if the machine
declares no port of that utility. First concrete step of the grid-hierarchy staging (`docs/design/grid-
hierarchy.md` S1: "cables/pipes go to the input/output nodes").
- Native: `src/lib.rs` (`rebuild_connection_objects` route building resolves each machine endpoint to its port-node position)

### Port NODE gizmo: central sphere + in/out arrows (v0.627)
The v0.625/626 in/out rings weren't legible at a glance, so a machine port is now drawn as a real NODE: a
solid ~10cm sphere (coloured by utility) with 4 CARDINAL ARROWS radiating from it. Arrows pointing IN
(heads near the sphere) mark an INPUT/draw port; pointing OUT mark an OUTPUT/supply port; both heads =
bidirectional (a battery terminal). Far clearer than the rings, and the sphere is a real object (toward
the operator's "eventually plug into a 3D model with real ports"). Shown for the selected machine; still
the drag-to-connect grab target. Captured alongside it: the GRID HIERARCHY vision (`docs/design/grid-
hierarchy.md`) -- home breakers -> residential substations -> generators -> the mothership/fleet grid,
with non-punitive consumption METERING to teach supply/demand + community self-sufficiency (the
civilization-on-a-mothership goal).
- Native: `src/lib.rs` (`port_node_mesh` central sphere in the all-objects pass; the 4-arrow in/out gizmo in the line overlay)

### Clickable pipes/wires + bracket dedup + bolder port handles (v0.626)
Pipes/wires became first-class clickable objects (they had no viewport interaction before). Click a
routed connection in the 3D view and it's selected (`try_pick_connection` ray-samples each route's
polyline): the pipe traces bright white and the right panel shows "Wire / pipe" with its utility,
endpoints, and a **Remove** button (`remove_connection_between`, either direction). Also: the conduit
support FITTINGS (ceiling hangers + wall gaskets) are now DEDUPED by position across all connections --
many pipes share a service-height run, so their brackets used to stack invisibly at the same spot,
wasting polygons; one bracket now serves every pipe through that point. And the v0.625 port handles got
a bolder double/triple ring so the drag-to-connect targets are obvious.
- Native: `src/lib.rs` (`try_pick_connection` + press-chain wiring + the selected-pipe highlight + the fitting dedup `HashMap` in `rebuild_connection_objects` + bigger port rings), `crates/humanity-ship/src/machines.rs` (`remove_connection_between`), `src/gui/mod.rs` (`construction_connection_selected`), `src/gui/pages/construction.rs` (`draw_connection_detail` + dispatch + `clear_sel`)

### Viewport drag-to-connect (machine ports) + array-member move (v0.625)
The panel dropdowns ("pick from, pick to, Connect") were a confusing way to wire machines, so wiring is
now a VIEWPORT gesture. Select a machine and its declared ports (`derive_ports()`) show as coloured
handles floating above it (amber power, blue water, violet data, ... -- the pipe legend; an OUT port
gets an outer "target" ring). Click-drag a handle and a rubber-band line follows the cursor: it turns
the utility colour over a machine that has a compatible (same-utility) port and RED over one that
doesn't. Release to create the connection (`add_connection`, oriented supply->demand). The dropdown
panel stays as a fallback. Also fixed: dragging a machine that is part of an ARRAY (e.g. a grain tray)
now WORKS -- the first drag explodes that array into individual instances (`detach_array_member`, ids +
positions preserved so nothing jumps), since array cells had no editable offset before.
- Native: `src/lib.rs` (`port_pick` built in `rebuild_machine_objects`; `port_gizmo_pos`; `try_pick_port` + `port_drop_target` + `machine_has_port`; the release-handler wiring; port-gizmo + rubber-band render; `ObjectGrab::Machine` detach-on-drag), `crates/humanity-ship/src/machines.rs` (`detach_array_member`), `src/gui/pages/construction.rs` (the "drag a port handle" tip)

### Build-editor click fix + lock/list footgun guards (v0.623 + v0.624)
**v0.624 (the real root cause):** entering build mode never rebuilt the machine PICK VOLUMES
(`machine_pick`), so machines were not clickable in the viewport until some *other* edit (e.g. nudging a
light -> `construction_structure_dirty` -> `rebuild_homestead` -> `rebuild_machine_objects`) repopulated
them -- the operator's "I have to drag a light first, then it updates and machines are clickable" repro.
Fix: build-mode entry now sets `construction_structure_dirty` so the pick volumes rebuild immediately, in
the editor's coordinate space. **v0.623 (partial mitigations, still useful):** a locked object type
silently blocks viewport picking, and a >12-row type group (e.g. 24 grow towers) collapses and egui
remembers it collapsed -- so the browser shows a loud "LOCKED (can't click in 3D): ..." banner with a
one-click "Unlock all", and the group holding the current selection is forced open.
- Native: `src/lib.rs` (force `construction_structure_dirty` on build-mode entry), `src/gui/pages/construction.rs` (locked-types banner + `Act::UnlockAll`; `CollapsingHeader::open(Some(true))` for the selected group)

### Capped-cylinder mesh fix (v0.624)
`Mesh::cylinder_capped` wound BOTH end caps inward (their front faces pointed into the cylinder), so under
the renderer's CCW-front + back-cull convention the caps were culled and tanks/cisterns rendered open-
topped. Flipped both caps to face outward (verified against the side-wall winding, which is the reference).
Fixes the missing tops on the water cistern + every other cylinder-shaped machine (and the podium).
- Native: `src/renderer/mesh.rs` (`cylinder_capped` cap winding)

### Multi-Select + Group Delete / Nudge (v0.612)
Ctrl+click rows in the object browser to build a multi-select set (across every type -- walls, machines,
lights, structures, road/pipe nodes); selected rows show a `*` and the accent colour. A group-action bar
gives Delete (removes them all, index-keyed types in descending order, id-keyed types via the pruning
helpers so connections stay consistent), Clear, and Nudge (+/-X, +/-Z by 0.5 m, keeping each object's
height). A plain click resets the set to single-selection.
- Native: `src/gui/pages/construction.rs` (`group_delete`, `group_nudge`, the browser's Ctrl+click + group bar), `src/gui/mod.rs` (`construction_multi`)

### Construction Console (AI / dev act surface) (v0.578 - v0.580)
A text-command console, the discoverable act surface for both a human and an AI. Verbs: `help`, `list`,
`add_wall`, `rm_wall`, `set_material`, `add_door`, `add_window`, `set_style`, `add_lock`, `add_light`,
`rm_light`, `add_structure`, `rm_structure`, `add_layer`, `rm_layer`, `add_road_node`, `rm_road_node`,
`add_road`, `rm_road`, and the storey verbs `storey`, `add_slab`, `rm_slab`, `slab_glass`.
- Native: `src/gui/pages/construction.rs` (`exec_construction_command`, `CONSOLE_VERBS`)
- Dev IPC (2026-10-21): the showcase verb `{"console":"<line>"}` runs one line on the live home for
  that session only, never arming the autosave that writes the data files in the Dev mode
  (`src/engine/ipc.rs` `console_this_session`); its answer is the game.log's `Showcase: console` line.
  `just verify-falls` places and removes its deck with it.

### Live Home JSON Introspection (AI read surface) (v0.576)
Every rebuild writes a machine-readable snapshot of the live home so an AI can READ what the operator is
building, to `debug/home_snapshot.json`.
- Native: `crates/humanity-ship/src/home_structure.rs` (`HomeStructure::to_introspection_json`), written by `src/lib.rs` (`rebuild_homestead`)

### CAD Dimension Overlay and Wall Wireframe (v0.545, v0.594)
A live measurement overlay: wall lengths, corner angles, and the angle where a custom wall meets the box
hull; per-wall length labels; a wall-wireframe (layout outline) debug toggle. Master "Helper gizmos" +
dimension-overlay toggles in the "Options / Dev" section.
- Native: `src/gui/pages/construction.rs` ("Options / Dev" header, `construction_dimension_overlay`, `construction_show_helpers`); overlay lines drawn engine-side in `src/lib.rs`

### Footer Placement Palette and Building Info (v0.527, v0.602, v0.605)
Bottom palette with a "Structure" tab plus per-category machine tabs, a 10-column grid, held-item
highlight, expand/collapse. Holding a building shows its info card: category, size, power role, stat
readouts, and its connection points (ports) with direction arrows and per-utility colors.
- Native: `src/gui/pages/construction.rs` (`draw_palette`, `draw_building_info`, `draw_held_structure_info`, `port_line`/`port_color`)

---

## Home Structure (fixed box + interior walls) (v0.532 - v0.591)

The home-construction data model (replaced the old rooms-as-sliding-AABBs approach): a FIXED outer box
(the mothership allotment, default 55x89x3 m steel, glass roof) plus freely-placed INTERIOR WALLS; rooms
EMERGE from the walls via grid flood-fill rather than being placed as boxes.

A glass roof is drawn on its GLAZING BARS (2026-11-14): the glass row of wall_materials.ron says how
a roof of it is glazed (`glazing`: 1.2 x 2.4 m panes on 60 x 120 mm aluminium bars), and
`home_structure::glass_roof_frame` hangs the bars under the roof, whole panes each way; the engine
draws them (the shell family `homestead_roof_frame`) exactly when the glass roof is, and leaves them
out of build mode's top-down view and the map's level cut. Before, the homestead's upper rooms looked
straight out at the stars with nothing to show a roof was there. Test
`home_structure::mesh_tests::a_glass_roof_is_carried_on_glazing_bars`.

### HomeStructure Model + the Ship Superstructure (v0.766 - v0.769)
The serialized home body: box dims + shell/roof material, interior walls, placed lights, placed
structures, a road graph (nodes + edges), and the player spawn point. Meshes regenerate on edit; rooms
detected by flood-fill. The ship-superstructure arc (docs/design/ship-superstructure.md, absorbs
decision-briefs Brief 1) generalized it into a whole vessel:
- **Zones (v0.766)**: the home body is ONE ZONE of `ShipStructure { zones }` - each zone carries
  id/label/purpose (residence | commons | bay | agriculture | corridor) + a world origin + the full
  home body unchanged. Editor Ship zone selector (Add zone, label/purpose/origin, confirmed delete);
  machines carry a `zone` id (default "home") and clamp into their zone's footprint; a lone legacy
  home_structure.ron adopts once as zone "home".
- **Corridors (v0.767)**: one data row (from_zone/door -> to_zone/door, width, glass_top) GENERATES the
  walled tube (floor, sides, glass-or-steel lid) and cuts walkable door apertures through both zones'
  perimeter shells in mesh AND collision. Straight/axis-aligned v1 with specific validation rejections;
  editor Corridors section; save prunes broken rows.
- **The Commons (v0.768, pure data)**, removed 2026-12-18 with the seed ship (ship generator goal 3, on the operator's "Yes, delete them"): the seed ship's communal hall - a 34x55x8 glass-roofed commons
  zone with a 3x3 aeroponic tower grove (tank-watered, composter-fed like the home garden), apothecary
  towers + mushroom rack, three open-fronted Trading Post stalls, and a 10 m glass gallery from the
  home's east door. Zero engine code - the architecture's proof.
- **The Hull Wrap (v0.769)**, removed 2026-12-18 with the seed ship (ship generator goal 3, on the operator's "Yes, delete them"; the generated ship's shell replaces it, `engine/zone_view.rs`): lofted plating swept through data-driven silhouette stations scaled to
  the cluster's real bounds (long-axis auto-detect), taper clamps that never slice a pressurized box,
  top cutouts over every glass roof + corridor lid, double-sided plating (look up through glass and see
  hull), greebles (engines/radiators/masts) as data rows. Regrows on any structure edit; H key /
  Settings "Show hull" toggle; purely visual (no exterior collision - bay doors/EVA are follow-ups).
  Dev pin: showcase `{"hull":"0"}` hides it as H does (released with "1" before every other vantage;
  the ship-first-street vantage uses it to see the homes along First Street, 2026-10-05).
- Native: `crates/humanity-ship/src/ship_structure.rs` (zones + corridors, load/save/adopt, merged meshes),
  `crates/humanity-ship/src/home_structure.rs` (the per-zone body incl. shell cuts), `crates/humanity-ship/src/hull.rs` (removed; profile +
  loft + greebles), `crates/humanity-ship/src/wall_collision.rs` (`ship_wall_segments` + shell-cut gaps),
  `crates/humanity-ship/src/machines.rs` (per-zone clamping)
- Data: `data/blueprints/ship_structure.ron` (removed; the seed ship: home + Commons + gallery),
  `data/blueprints/hull_profile.ron` (removed; silhouette stations, margin, greebles - screenshot-tunable)

### Interior Walls + Wall Materials (v0.552, v0.585)
Walls are corner-node segment chains with per-wall material, per-wall thickness (down to a 1 mm screen),
and stackable surface LAYERS. The wall material picker shows real engineering values (density, tensile
strength, cost/kg, renewable) while you build.
- Native: `crates/humanity-ship/src/home_structure.rs` (`InteriorWall`, `SurfaceLayer`, `WallMaterial`, `wall_materials`)
- Data: `data/blueprints/wall_materials.ron` (8 materials: Steel, Concrete, Oak, Tempered glass, Aluminum, Pine, Granite, HDPE)

### Mitred Corners and Wall Joins (v0.549, v0.558, v0.566, v0.574)
Clean mitred corners where walls meet; round corner columns at 3+-wall joins; mid-span T-junction
clipping so a thick wall doesn't spear through another; corner-node snapping to a shared 5 cm grid.
- Native: `crates/humanity-ship/src/home_structure.rs` (`wall_end_miter`, `clip_end_to_walls`, `corner_column`, `quantize_corner`, `CORNER_GRID`)

### Doors and Windows (openings) (v0.533 - v0.578)
Doors and windows are openings placed on still-solid walls, each with a position/width/sill/height,
draggable opening gizmos + edge resize handles, and a data-driven animation STYLE: swing, slide, iris,
rotate, fold, energy, nanowall, fixed. Doors carry auto-open vs manual states + an interaction distance,
and an optional control panel.
- Native: `crates/humanity-ship/src/home_structure.rs` (`Opening`, `OpeningKind`; `style` is a data-driven String), `crates/humanity-systems/src/door_anim.rs` (style to `PanelMotion`), `crates/humanity-ship/src/door_panels.rs` (`panel_placements`, `PanelPlacement`)
- Editor: `src/gui/pages/construction.rs` (`OPENING_STYLES` const)

### Room Finishes: skirting, crown, casings, sills and rails (2026-11-14, 2026-11-15)
Every room's walls carry real swept trim at trade sizes, mitred at every corner the way a joiner
fits it: a skirting along the floor and a crown under the ceiling (rung 1); a casing round every door
and window on each face, mitred at the head, the skirting stopping against its outer edge; a stool
(inside sill) under each window running past the casing with the casing board under it as the apron,
or the window framed on all four sides when its face has no stool; a chair rail and a picture rail
where chosen, stopped at the casings (rung 2). Chosen per room, per interior wall side and per outer
wall's inside face, each field falling back to the room purpose's default; casings ripped narrower
near a corner or the crown. Baked with the home, one draw per trim material, a neighbour's home at a
coarse outline.
- Native: `crates/humanity-ship/src/room_finishes.rs` (`Finish`, `WallFinish`, `ShellFinish`, the
  catalog and `resolve`), `crates/humanity-ship/src/room_trim.rs` (the outline, the runs, `layout`,
  `bake_trim`), `crates/humanity-ship/src/room_casings.rs` (`Frame`, `fit`, `frame_sweeps`, `rip`)
- Editor: `src/gui/pages/construction/finishes.rs` (Room finish, This wall's finish, Outer walls of
  this room: seven pickers each and a to-scale drawing of every section)
- Data: `data/blueprints/room_finishes.ron` (profiles, materials, `fit` heights, defaults by room
  purpose); design: `docs/design/room-finishes.md`
- Dev: the showcase's `{"room_trim":"0"}` bakes the homes with no trim, for a same-boot look and cost

### Door Control Panels (v0.567)
Walk up to a manual door and press E at its control panel to open it; the panel mounts beside the door at
hand height.
- Native: `crates/humanity-ship/src/door_panels.rs` (`control_panel_pos`), `crates/humanity-systems/src/interaction.rs`

### Door Locks (v0.570)
Data-driven locks on a door; a door is passable only when every lock is Unlocked or Broken. Lock
interactions: KeyItem, Code (keypad), Knob, Crank (emergency no-power override), Biometric, Panel. Defeat
methods: Lockpick, HackPanel, ShootOut, BlowOpen, CutPower. Power-dependent flag per lock.
- Native: `crates/humanity-ship/src/lock_types.rs` (`LockType`, `LockInteraction`, `DefeatMethod`, `LockState`), `crates/humanity-ship/src/home_structure.rs` (`LockInstance`)
- Data: `data/blueprints/lock_types.ron` (metal_key, keypad, knob, crank, biometric)

### Per-Home Lights (v0.571 - v0.576)
Data-driven placeable lights; the renderer evaluates up to 8 point lights. Add lights from a picker,
click a light to edit it, drag light gizmos (RGB range sphere + diamond). Energy doors emit light
(emissive-as-light). Sun/global-illumination off toggle.
- Native: `crates/humanity-ship/src/home_structure.rs` (`PlacedLight`), `src/renderer/light.rs` (loads the registry), editor in `src/gui/pages/construction.rs` (`draw_lights_editor`, `draw_light_detail`)
- Data: `data/lighting/light_types.ron` (ceiling_panel, hall_panel, warm_lamp, post_lamp, cool_panel, spotlight, strip; kinds Point/Spot/Bar)

### Wall and Door Collision (v0.556)
Geometric first-person collision against walls (substepped so a sprinter can't tunnel a thin wall); door
apertures are walk-through gaps, window spans stay solid (glass blocks).
- Native: `crates/humanity-ship/src/wall_collision.rs` (`WallSegment`, `wall_segments`, `resolve`)

---

## Structural Pieces (v0.583 - v0.592)

A data-driven registry of buildable structural pieces, rendered by the construction "Structure" palette.
Add a buildable by adding one `.ron` line; no code.

### Structure Registry
Each piece has an id/label/category, a `kind` (drives behaviour) and a `shape` (placeholder geometry),
size, color, and step count. Kinds: Wall, Stairs (also Ramp via shape), Ladder, Elevator, Teleporter,
Train, Road, Deck. Shapes: Box, Steps, Ramp, Ladder, Frame, Slab.
- Native: `crates/humanity-ship/src/structure.rs` (`StructureType`, `StructureKind`, `MeshShape`, `structure_types`, `structure_mesh`, `walk_surface`)
- Data: `data/blueprints/structure_types.ron`

### Walkable Stairs / Ramps / Decks (v0.584, v0.588 - v0.589)
Walk UP stairs and ramps (a ground-height sampler lifts you step to step); a floor/deck piece for
multi-level builds; "place at height" so a deck sits at the top of a staircase.
- Native: `crates/humanity-ship/src/structure.rs` (`walk_surface`, `in_footprint`), placement in `src/lib.rs`

### Ladder Climb (v0.589)
Stand at a ladder and hold Space to climb (Shift to descend), step off onto a deck.
- Native: `src/lib.rs` (ladder-climb state), `crates/humanity-ship/src/structure.rs` (`StructureKind::Ladder`)

### Elevator Ride (v0.590)
A moving car that carries the player between levels; wait in the shaft to recall it.
- Native: `src/lib.rs` (elevator-car state), `crates/humanity-ship/src/structure.rs` (`StructureKind::Elevator`)

### Teleporters (v0.584)
Step through a teleport arch to jump to its paired pad (pair set in the detail panel).
- Native: `crates/humanity-ship/src/structure.rs` (`StructureKind::Teleporter`), pairing via `PlacedStructure.pair`

### Train / Rail Line (v0.592)
Pair two train platforms and a rail track connects them.
- Native: `crates/humanity-ship/src/structure.rs` (`StructureKind::Train`)

### Roads as a Node Graph (v0.585 - v0.591)
Roads are a node graph (nodes + edges); each edge is a road-class ribbon with a fixed top-to-bottom
material STACK (wearing course down to subgrade). Edge centerlines curve through the graph via
Catmull-Rom splines. Draggable road-node gizmos + per-node detail panels.
- Native: `crates/humanity-ship/src/home_structure.rs` (`RoadNode`, `RoadEdge`, `road_edge_centerline`), `crates/humanity-ship/src/structure.rs` (`RoadType`, `road_types`)
- Editor: `src/gui/pages/construction.rs` (`draw_roads_editor`, `draw_road_node_detail`)
- Data: `data/blueprints/road_types.ron` (footpath, residential, highway, runway)

---

## Home Power and Electrical Sim (v0.437 - v0.606)

The live electrical simulation for the home, plus the data-driven machine layout it runs on. Both
`ElectricalSystem` and `SolarSystem` ARE registered and tick the live home power sim (`src/lib.rs`).

### Live Electrical System
Each tick: sum active generators, sum enabled consumers, shed load by priority on a deficit, and
integrate the surplus/deficit into battery banks (charge/discharge with the day/night solar swing). As of
v0.607 the flow is PER ISLAND (a generator only feeds loads on its own wired circuit). Publishes a live
`PowerStatus` (generation, consumption, balance, battery Wh, autonomy hours) to the DataStore for the GUI.
Solar panels follow the sun where they stand: the home's longitude aboard (BUG-090), a planet build site's own
on the ground (v0.1413.0), and on the ground under the weather's clouds (v0.1418.0: Kasten and Czeplak's
`1 - 0.75 (N/8)^3.4`, a quarter under a full overcast, `solar::cloud_light_share`). Panels aboard are above the
weather.
- Native: `crates/humanity-systems/src/electrical.rs` (`ElectricalSystem`, `integrate_battery`, `PowerStatus`), `crates/humanity-systems/src/solar.rs` (`SolarSystem`)
- Data: `data/electrical.ron`
- ECS: `PowerGenerator`, `PowerConsumer`, `Battery`, `PowerCircuit` (island) components

### The ship's reactor, metered per home (2026-09-27)
The operator's energy decision (PRIORITIES Blocked #3b): in the default Ship life support mode
(Station-supplied) every home power island carries a feed tap to the ship's bus; after the island's own
generation and batteries the reactor of its section (302 MW net, a helium-cooled gas turbine reactor of Japan's GTHTR300 design since 2026-12-23; a 30 MW KLT-40S before) supplies the
rest, so a home never sheds, and every watt-hour drawn and returned is metered per home and utility in
f64, saved with the home, and shown on the Home card's Live power, the HUD power line and the Usage
meter. Realistic mode runs on the home's own generation and batteries. A buildable Solar Panel
blueprint (400 W, `generates`) offsets the draw one for one aboard, and powers a planet build site on
its own island, which the reactor never reaches. In a server's shared world the power a home
draws and returns is reported to that server's fleet ledger (built 2026-10-04, see "Fleet
ledger"; designed in docs/design/ship-life-support.md section 8). Since 2026-12-22 the ship has one
reactor for every 500 homes (`homes_a_reactor`), counted from the homes its generator makes: 70 on the
steel ship, 2,100 MW, enough for every home to run every machine at once with 22 to spare. Colony's
Power card says so (mothership-master-plan.md 1.24).
- Native: `crates/humanity-systems/src/ship_power.rs` (`ShipPlant`, `ShipFeed`, `ShipSupplyLedger`, `feed_watts`, `site_island`), `crates/humanity-systems/src/electrical.rs` (`ShipFeedReading`), `crates/humanity-systems/src/construction/mod.rs` (`wire_built_generators`), `src/engine/home_spawn.rs` (`spawn_home_feed_taps`), `crates/humanity-systems/src/crafting/away.rs` (`meter_away_reactor`)
- Data: `data/ship_power.ron`, `data/blueprints/basic.ron` (`solar_panel`)
- Tests: `crates/humanity-systems/src/ship_power_tests.rs`

### The ship's own air: each ring's plants, people and machines in one balance (2026-12-21)
Each ring of the ship keeps its own carbon dioxide, oxygen and humidity, worked out on the game clock from
what grows, burns, rots and is eaten there, with condensers for the water and scrubbers as the backup.
Everything is counted by area and by head, never plant by plant. It is saved with the game and starts a new
one settled. The ring's animals are in it by count, three hens a home, with their methane. Since 2026-12-22
the ship's shared places (the Commons, the streets, the other plots) breathe it: its temperature, humidity
and oxygen are what a person there feels. So do the open garden and grass of a home that stands under the
ring's roof: the homestead's own air is its house and greenhouses, and the house airs into the ring at
47 m3 an hour, so one person's breath holds it a few hundred ppm of carbon dioxide above the ring. Two players on one server read the same air with nothing sent,
because every game steps it on the same quarter hours of the shared clock. What fails in it is sent: a
world's owner can start and end a drill (Every admin action > The ship's air: a ring's lamps, condensers,
scrubbers, garden beds' crop or hens), and the air changes for everyone over the hours, days or weeks that
takes. Hours in stuffy or thin air tell on a person: a headache, then tiredness from carbon dioxide, a
short breath and then a light head from too little oxygen, coming on and going slowly in the Realistic level
of Settings > Gameplay > Ship life support, and only a warning in Station-supplied, the default. Its reading
for the Colony page's
card "The ship's air" (`ShipAirStatus`, `src/gui/pages/colony.rs`) says good, watch or act, why, and what comes next.
docs/design/ship-life-support.md section 12.
- Native: `crates/humanity-systems/src/ship_air.rs` (`ShipAirModel`, `ShipAir`, `ShipAirSystem`, `world_ship_rings`), `src/engine/registries.rs` (loads it with the registries, so saving the file in a running game reads it again)
- Failures: `src/relay/handlers/ship_air_events.rs` (the server's list), `src/relay/admin/air.rs` (the owner's drill), `src/engine/ship_air_events.rs` (the game's side)
- What it does to a person: `crates/humanity-systems/src/bad_air.rs` (`BadAirSystem`), `data/medical/bad_air.ron` (the lines, how fast a body follows the air), `data/status_effects.csv` (what each effect does)
- Data: `data/ship/air.ron` (`failures`: what can fail), `data/admin/actions.json` (`air.*`)
- Who breathes it: `src/engine/survival_env.rs` (`in_ship_context`), `crates/humanity-ship/src/ship_space.rs` (`AirSpaces`), `crates/humanity-systems/src/farming/humidity.rs` (`AirMap::ring`), `crates/humanity-systems/src/life_support.rs` (`HomeInputs::ring`)
- Tests: `crates/humanity-systems/src/ship_air_tests.rs`, `crates/humanity-systems/src/bad_air_tests.rs`, `src/engine/world_sim_tests.rs` (`a_person_in_the_commons_breathes_the_rings_air`)

### Holes in a Hull, and the Air That Goes Through Them (2026-12-22)
What happens when something opens a hole in the ship: the hangar hall or works strip it is in loses air by the hole's
area and the pressure on both sides, in real seconds, and the ring's air comes down to it through the ramps and through
flaps in the deck that open by themselves. A 16 m2 hole leaves a hall within 5 kPa of the ring; the same hall with
nothing to feed it would be down to thin air in 33 minutes. A person breathes the hall they stand in, and every hall
with no hole keeps its ring's air. A data file saved while the game runs keeps the holes. A derelict station or a
base can use the same thing with a file of its own (none has one yet): rooms by size, doors part open, stuck, welded or broken, and the air
it stands in. One function makes a hole, and it refuses one that a person makes in a fleet ship, whatever cause is given.
In the shared world the server keeps the holes, saves them and tells every game when one is made or patched. The
ring over a hole loses what goes out of it: 1% of spare air makes it up first, then the pressure falls for the whole
ring, and new air brings it back once the hole is patched. Colony's card says where the ship is holed, how much goes
out an hour, how much spare air is left and how long until the air is too thin. **The only cause so far is a drill**
the world's owner starts (`air.hole`, `air.patch`).
docs/design/ship-life-support.md section 13.
- Native: `crates/humanity-systems/src/sealing.rs` (`Sealing`, `Hull`, `Hole`, `SealingSystem`, `air_below`, `wind_m_s`), `src/engine/registries.rs` (loads the ship's parts), `src/engine/sim_boot.rs` (keeps the holes), `src/engine/survival_env.rs` (who breathes it), `crates/humanity-systems/src/ship_air.rs` (`SpareAir`, `holed`: what the ring loses), `src/engine/ship_air_events.rs` (what the server says), `src/gui/pages/colony.rs` (`hole_readings`)
- Relay: `src/relay/handlers/ship_air_events.rs` (`air_hole`, `air_patch`), `src/relay/admin/air.rs`
- Data: `data/ship/parts.ron`, `data/ship/air.ron` (`spare_air`), `data/admin/actions.json` (`air.hole`, `air.patch`)
- Tests: `crates/humanity-systems/src/sealing_tests.rs`, `src/engine/world_sim_tests.rs` (`a_person_under_the_homes_breathes_the_halls_air`)

### The Refuge Holds Its Own Air, and the Home Loses Its with the Ship (2026-12-22)
When a hole takes the air of your ring or of the works strip under your home, your house and your pod lose theirs with it,
and a notice says so and where your refuge is. The refuge, the steel room at the foot of the lift, keeps the air it had
when its door was shut. Whoever is inside breathes it; its canisters take up the carbon dioxide and its bottle lets in
oxygen, enough for one person for over two weeks or two for eight days, and the crew bring new ones a day after it is over.
Its door does not open while the air pushes on one side: E turns the valve beside it, the prompt says how many kilograms
or tonnes the air still pushes with, and once both sides are even E opens the door. The gauge, the canisters and the
bottle show what is left on their cards. The save keeps it.
docs/design/ship-life-support.md section 13.9.
- Native: `crates/humanity-systems/src/sealing/refuge.rs` (its air, `hand`, `reading`), `crates/humanity-systems/src/sealing.rs` (`Hull::take_in`, `Sealing::news`), `crates/humanity-systems/src/atmosphere.rs` (the home at its ring's pressure), `crates/humanity-ship/src/ship_space.rs` (`Refuge`: where it is), `src/engine/refuge.rs` (the door, the valve, the prompts and the cards)
- Data: `data/ship/refuge.ron`; the room is `data/ship/home_pod.ron`, its pieces `data/machines/home_cell.ron`
- Tests: `crates/humanity-systems/src/sealing/refuge_tests.rs`, `src/engine/refuge_tests.rs`, `crates/humanity-ship/src/refuge_tests.rs`

### Which Farm Animals Can Share, and the Ring's Herds (2026-12-22)
A table of all 55 pairs of eleven kinds says who may live in one house, stand on one field, or follow each other on
the same ground, each with its reason; a pair nobody has written is kept apart, so a modder's animal is safe from the
start. A home's starting animals obey it: ducks written into the hens' run are left out and the game says why. The
ring's own herds, 440 sheep, 60 goats and 40 cows with their young, are counts: the grass they have, the block each
flock stands on by the world's clock, about 900 L of milk a day and 3.5 t of wool a year, and their breath in the ring's
air. A herd that stays longer than its worms allow, or whose worms come back too soon with it or another herd, is refused
and the game says why. **Nobody can see the herds yet,
and nobody receives the milk or wool.** docs/design/ship-animals.md.
- Native: `crates/humanity-systems/src/animal_sharing.rs` (`Sharing`), `crates/humanity-systems/src/ship_herds.rs` (`ShipHerds`), `src/engine/world_sim.rs` (`spawn_herd`), `crates/humanity-systems/src/ship_air.rs` (`herds`)
- Data: `data/livestock/sharing.ron`, `data/ship/animal_sections.ron`; the reasons are `animals.share.*` in `data/i18n/en.json`
- Tests: in the first two files, and `src/engine/world_load_tests.rs` (`a_kind_that_may_not_share_the_coop_is_left_out`)

### The Gene Vault's Data (2026-12-22)
For every plant and animal in the game's files: which store of the gene vault it sleeps in (dry seed at -18 C, or cells at
-196 C), what it needs to live again (ground, a laboratory, a mother, a host hen, eggs of its kind), and whether real
people can do that today. A kind a modder adds has a place by itself. Aliens, monsters and spirits are kept out of
Earth's store. **Data only: no vault stands in the ship and no page shows it yet.** docs/design/gene-vault.md.
- Native: `crates/humanity-systems/src/gene_vault.rs` (`GeneVault`, `Kept`)
- Data: `data/ship/gene_vault.ron`
- Tests: in the same file (`every_kind_in_the_game_has_an_answer`)

### What Goes Dim First Between the Stars (2026-12-23)
The order in which a ring's ground loses its daylight when reactors are lost at a stop between two stars: lawns and
streets first, then trees, the beds last. It is a file to edit in Notepad, with the sums that turn the power there is into the light
each kind of ground gets. **Data only: the ship stands by a star, and nothing draws the lamps yet.** docs/design/ship-lamps.md.
- Native: `crates/humanity-ship/src/ship_lamps.rs` (`ShipLamps`, `light_at`)
- Data: `data/ship/lamps.ron`
- Tests: in the same file (`the_ground_goes_dim_in_the_file_s_order`)

### Home Machine Layout
The data-driven machine layout for the 3D home: a catalog of machine types, placed instances + arrays
(row x col grids), connections, conduit nodes/edges, and self-sufficiency loops. Machines carry a power
role (Solar / Generator / Consumer / Battery) and stat readouts; positioned by absolute box-home
coordinates. Editable live in the construction editor (place / move / wire / inspect).
- Native: `crates/humanity-ship/src/machines.rs` (`MachineHome`, `MachineDef`, `MachineInstance`, `MachineArray`, `MachineConnection`, `MachinePower`, `HomeLoop`, `placements`)
- Data: `data/machines/home.ron`
- Editor: `src/gui/pages/construction.rs` (`draw_machine_detail`)

### A household's figures count only its own machines; the ship's are the ship's (2026-11-21)
The operator's "Yes" to "Should a household's figures count only its own machines? I recommend yes,
with the ship's machines shown as the ship's." Every household file merges the ship's own rows
(`data/machines/ship.ron`: the Commons' gardens, fish tank and humidifiers, General Services' and Cabin
Block A's pods), the one-person homestead's (`home_solo.ron`) too since then, so every household's world
draws the ship's pods and machines. Each row knows whose it is (`MachineHome::owner_of`, `Owner`): a row
in a ship zone of a layout that links the ship's file is the ship's, every other the household's, the
same rule the save splits the two files by. A household's figures count only its own machines: the food
it grows (`grown_kcal_per_day`), the power, water and data meters (`utility_meters`, so each loop's live
line and the Energy gauge), the grow-light meter, and the buildability report with its power circuit
(the Commons' loads no longer need wiring to a household's battery). The ship's machines are counted as
the ship's (`ship_share`: how many, the food they grow and what they draw for everyone aboard), shown on
the Home page above the loops and on the Construction page under the meters (`home.whose_*`). In the
live sim an island of only the ship's machines is tapped as the ship's (`ship_power::SHIP_MACHINES`), fed
from the ship's bus in either Ship life support mode, metered as the ship's and left out of the
household's Live power card, and the ship's machines' entities are marked `ShipMachine` so the Live
water card leaves them out too. The family home's three wires from its battery to the Commons are gone.
Figures: the family home grows about 4,890 kcal a day of its 6,600 (74%; it was 6,000, 91%, with the
Commons garden's 1,110 counted as its own) and draws 21.8 kWh a day Station-supplied (was 24.0); the
one-person home's figures are exactly its own file's (food 1,760 kcal, 8.9 kWh), its composter and wall
screen renamed `composter_small` and `wall_screen_small` so the ship's same-named machines draw with the
ship's definitions, and its tent humidifier and CO2 fan carrying the ship's definition (the same
machine; the meter's estimate rose 0.2 kWh a day until they have run a game day). The death screen's
"its pod is not drawn" note is gone with the case. A type both files define (the tent humidifier and
tent CO2 fan) keeps one definition, measured in the family home's tents; each household's meter
charges its own tents' real draw once they have run a game day. The family home's Water and Air loop
words were re-measured on its own machines the same day (docs/design/ship-life-support.md section
10). Left for later: a fleet-level view of the ship's machines on the fleet ledger page (Inventory >
The fleet).
- Native: `crates/humanity-ship/src/machines/owner.rs` (`Owner`, `owner_of`, `instances_of`, `ship_share`), `crates/humanity-ship/src/machines.rs` (`grown_kcal_per_day`, `utility_meters`, `grow_light_report`, `buildability_report_in`), `crates/humanity-systems/src/ship_power.rs` (`SHIP_MACHINES`, `ShipMachine`, `ship_machines_feed_watts`), `crates/humanity-systems/src/electrical.rs`, `crates/humanity-systems/src/plumbing.rs`, `src/engine/home_spawn.rs` (`spawn_home_feed_taps`), `src/gui/pages/home_whose.rs`, `src/gui/pages/homes.rs`, `src/gui/pages/construction.rs`, `src/engine/wake.rs` (`places_for`, `pods_drawn`)
- Data: `data/machines/home_solo.ron`, `data/machines/home.ron`, `data/machines/ship.ron`, `data/i18n/en.json` (`home.whose_*`)
- Tests: `a_households_meters_count_only_its_own_machines_and_the_ships_are_the_ships` (machines.rs), `a_households_food_loop_excludes_the_commons_garden` (grow_machines.rs), `the_ships_machines_appear_as_the_ships` (home_whose.rs), `every_household_draws_the_ships_pods` (respawners_tests.rs), `every_place_the_death_screen_offers_is_a_pod_the_world_draws` (wake_tests.rs); verify-respawn's `solo_draws_the_general_services_pod`

### Household size: Family vs Solo home design (v0.656)
A second, fully self-sufficient home layout for ONE person alongside the existing 3-person
`home.ron`: `data/machines/home_solo.ron` (see the one-person design of 2026-07-01, `docs/design/home-grid.md` section 17, for the
full sizing derivation -- 4 solar / 2 battery / 1 wind / 1 generator, 1 cistern / pump /
purifier / household tap, 1 air recycler, 2 composters, 9 nutrition towers + 1 apothecary + 8
potato beds + 3 oilseed beds + 2 grain trays + 2 mushroom racks + 1 aquaponic tank + 1 grain
field + 1 legume field + 1 silo + 1 irrigation -- the same 34x34 m garden room that covers
only ~half the calories for 3 people closes ~94% for 1). Since ship homes increment 6
(2026-10-12) the household belongs to the SAVE, not the install: each start in
`data/homes/starts.ron` lists its households (the Homestead "A family of three" = `home.ron` and
"Just you" = `home_solo.ron`; the Cabin "Just you" = `cabin.ron`), the save records which
(`WorldSave::household`; a save from before is a family), and `machines::home_ron_path()` reads
the live save's start and household (`persistence::live_save::ActiveHome`) at every real `MachineHome::load`
call site. Chosen in Settings > Gameplay > "Where you live", which replaced "Home Design"
(Family / Solo, one setting per install in `AppConfig.home_variant`, now gone). Takes effect the
next time you enter the world, not live mid-session.
- Native: `crates/humanity-ship/src/machines.rs` (`home_ron_path`), `src/save_load.rs` (`ActiveHome`), `crates/humanity-ship/src/starts.rs` (`Starts::household`), `src/gui/pages/where_you_live.rs` (`draw_settings_section`), `src/gui/pages/settings.rs` (`draw_gameplay_content`)
- Data: `data/machines/home_solo.ron`, `data/machines/cabin.ron` (removed), `data/homes/starts.ron`

### The Home page as cards that use the width (2026-10-30)
The operator, of the Home page: "everything is left aligned. There's a ton of unused space ... We
should join the two areas and make everything more visually friendly. Like the Closed-loop
self-sufficiency areas are brutal walls of text." The page is ONE scroll (the Household card and the
animals stood still above a scroll of their own, and the Household card had a capped third). Its
parts are cards in rows that fill the width, one column on a narrow window and as many as fit on a
wide one: the Household card beside Where you live; the Animals as a card each (the kind's tile, a
pill for doing well / needs care / dead, what it makes, its feed and water a day) or a table, one row
each, switched by a Table / Cards toggle; At a glance and the live power, water and air readouts side
by side, with gauges (make against use, the battery, the cistern); the home's loops as cards (a pill
for closed or short and "weakest loop", a gauge where the numbers are known: the food the placed
crops grow, and the power meter's make against use; the need and supply cut to two lines, whole on
hover; the rest behind "How this is worked out", which opens in a panel the width of the grid under
the card's row, so the long words read at a comfortable width and the cards beside it keep their
size); the ideal loops the same, or a table, each loop's
arithmetic (`balance`) and assumptions now shown in its fold (both were in the data and invisible);
the traded loops edged in the warning colour, why behind a fold; the bill of materials in columns;
each room a card. The web Home page mirrors the ideal loops (cards or a table).
- Native: `src/gui/pages/homes.rs` (`draw`, `draw_page`, `draw_design`, the readout cards, `room_card`), `src/gui/pages/home_loops.rs` (`draw_home_loops`, `gauge_for`, `draw_outline`, `draw_cannot_close`), `src/gui/pages/herd.rs` (`draw_card`, the cards and the table), `crates/humanity-systems/src/animal_care.rs` (`HerdRow`'s columns, `needs_parts`), `src/gui/widgets/cards.rs` (`Grid`, `status_badge`, `plain_badge`, `gauge`, `fold`, `clamped`), `src/gui/widgets/view_toggle.rs`, `src/gui/widgets/data_table.rs`
- Web: `web/pages/home.html`, `web/shared/view-toggle.js`, `web/shared/list-views.css`
- Tests: `gui::widgets::cards::tests`, `gui::widgets::view_toggle::tests::a_click_on_table_shows_the_table`, `gui::widgets::data_table::tests`, `gui::pages::home_loops::tests`, `systems::animal_care::tests::the_walk_up_lines_and_the_animals_card_say_it_plainly`, `scripts/tests/view-toggle-web.test.js`; snapshots `homes`, `homes_wide`, `homes_narrow_tables`

### A new home already partly planted, and grow towers with real cups (2026-12-22)

A new home's greenhouses are part sown on the first day: about a third of its beds and towers hold
crops at every age, some ripe, and the rest wait for the person to plant (the opening's Plant step
fills the first tower). The grow towers are columns on a reservoir with a net cup for every plant, clay
pebbles in the cups and a cap, instead of bare cylinders; the plants stand in the cups.

- Data: `data/homes/starts.ron` (`growing`: machines, crops, how far along), `data/towers/aeroponic_configs.ron` (`height_m`, `diameter_m`, `slots`, `helix_turns`, `cup_m`, `reservoir_l`)
- Native: `crates/humanity-systems/src/farming/first_planting.rs` (`sown`), `src/save_load.rs` (`fresh_garden`), `src/engine/grow_tower.rs` (`Helix::cup`, `body`, `filling`), `src/engine/plot_gardens.rs` (`prepare_placed_soil`)
- In Creative and Dev the showcase garden still fills every bed and tower of a new home (`engine::ipc::auto_seed_showcase`)
- Tests: `farming::first_planting::tests`, `engine::grow_tower::tests`

### How your house looks (Home page, 2026-12-22)
The house itself: the five houses of the kind by name (`houses` in `data/homes/finishes.ron`). A click on
one draws it and says what it is; "Move into this house" makes your home that house at once, with
everything that stands in it carried along: each thing to its room's place in the new house, what has no
room there out on the grass. What you changed on the old house in the build editor stays with it, and the
card says so beforehand.
**Two homes in the Dev mode** (2026-12-23): the card picks which one stands on your plot, "The one everyone
starts with" or "Your own home", and that is the one the build editor there changes and says it is changing.
The first is written to the game's data files, so its houses are only shown on the card; the second stays in
your save, and is yours to move and finish as in any mode. The home left standing is the one the next start
shows; leaving the Dev mode puts your own back on your plot, when you have one; and what is in the machines of the one put away waits for them (`SettingsState::dev_own_home`,
`engine/own_home.rs` `stand_asked_home`; the rig's verb `{"dev_home":"own"}` or `"shared"`).
Your own house's roof, walls, fence and paint, picked by name from `data/homes/finishes.ron` (the list
the neighbours' homes are dealt from), each with its colour beside it; "As it was built" takes one back
and a button under them takes back all. A pick is worn in the world at once and saved with the home.
Beside the choices, a drawing of your own house as picked, turned by dragging it, made from the same
geometry as the world's. Only for a home with a house on it; the website has none (it has no world to
show the home in).
- Native: `src/gui/pages/home_outside.rs` (`draw_card`, `draw_choice`, `picture`), `crates/humanity-ship/src/home_exterior.rs` (`HomeStructure::house_facets`, `has_a_house`), `crates/humanity-ship/src/home_variety.rs` (`PlotFinish`, `Finishing::of_design`, `swatch`)
- Native, moving house: `crates/humanity-ship/src/house_move.rs` (`furnish`, `HouseMove`), `src/engine/moving_house.rs`; the rig's verb `{"move_into":"homestead_tower"}` (`engine/ipc.rs`)
- Data: `data/homes/finishes.ron` (`name`, `houses`), `spots` in `data/homes/shipped/homestead_tower.ron`, `HomeStructure::finishes` in the saved home
- Tests: `gui::pages::home_outside::tests`, `house_move::tests`, `home_variety::tests::a_home_wears_what_its_person_picks`; snapshot `home_outside`

### "What one home cannot close" panel (Home page)
The pedagogical payoff of the homestead design (operator: "people need to see the bare minimum
for 100% self-sufficiency so they understand the importance of all supporting civilizational
infrastructure"). Directly below the closed-loop summary, a visually distinct outlined panel
(warning stroke, muted treatment -- deliberately NOT the green closed-loop styling) lists the
five loops no single homestead can close: electronics/semiconductors, metal from raw ore,
medicine synthesis, equipment replacement, and raw chemistry inputs. Each is a card (since
2026-10-30, edged in the warning colour): its title, a "traded" pill and the "provided by" trade
line; "Why it stays open" opens a plain-language body naming the game recipe that abstracts the
gap away (manufacture_cpu, smelt_steel, ...). Medicine names the opposite: since 2026-10-05 no recipe makes antibiotics (the
old craft_antibiotics cultured them from water, flour and sugar), and the trading post sells
them. Intro + footer carry the non-defeatist framing: these gaps ARE why
civilization exists. Data-driven (infinite-of-X): categories live in the RON, not code.
Since ship homes increment 6 (2026-10-12) the Home page shows "Where you live" (the live save's
start and household, read only) under the Household card, and draws the homestead's
section (its design, its loops and this panel) only when the loaded household file has loops,
so a Cabin's Home page has none.
- Native: `src/gui/pages/homes.rs` (`CannotCloseEntry`, `CannotCloseData`, `load_cannot_close`, the panel in `draw_design`, `home_has_loops`), `src/gui/pages/where_you_live.rs` (`draw_home_line`)
- Data: `data/self_sufficiency/cannot_close.ron` (distilled from the one-person design; `docs/design/home-grid.md` section 17.7)
- Tests: `gui::pages::homes::tests::{cannot_close_data_parses_and_is_complete, cannot_close_missing_file_is_empty}`

### Buildability Report (v0.524, v0.605 - v0.606)
A design-time validator surfaced in the editor with check marks. Checks: Power source (a consumer needs a
generator/solar), Energy balance (kWh/day generated vs consumed + overnight battery sizing), Wiring (no
connection dangles to a missing machine), Conduits (per power run, validate the pinned cable or auto-pick
the cheapest copper against the load + run length: ampacity + voltage drop), and Power circuit (union-find
over the power graph: every electrical LOAD must share a wired component with real generation; a battery
is storage, not a source).
- Native: `crates/humanity-ship/src/machines.rs` (`buildability_report`, `power_circuit_check`, `electrical_islands`, `BuildabilityReport`, `CheckStatus`), `src/gui/pages/construction.rs` (`draw_buildability`)

---

## Utility Wiring (v0.604 - v0.607)

Power, water, air, and data do NOT magically transmit through the air; they travel through cables and
plumbing with real limits (volts, watts, amps, AWG gauge, ampacity, shielded vs unshielded). A machine
declares physical IN/OUT ports by utility. Stages 1-3 shipped; the wire-A-to-B gizmo + the superconductor
upgrade mission are the next stages.

### Data Routing + Medium Picker (v0.621, telecom Stage 2)
The telecom utility's primary function: wire devices to the internet via a chosen medium, validated like
a power run. `Port` gained an `mbps` field; machines declare Data IN/OUT ports (a `home_server` demands
100 Mbps, a `network_uplink` supplies it). A "data" connection carries a medium `spec`; the editor's
utility-lines panel shows a per-data-run medium picker (auto / Cat6 / fibre / WiFi). A new "Data links"
buildability check sizes each data run (bandwidth + range via `check_data_link`); a WiFi link passes
exactly like a wired one wherever its bandwidth and range suffice. (Until 2026-09-27 it also warned that
a wireless link's RF can harm a grow; that warning went with the crop harm, see below.) The seed home
wires its uplink to its server over Cat6.
- Native: `crates/humanity-core/src/utilities.rs` (`Port.mbps`, `Port::data_in`/`data_out`), `crates/humanity-ship/src/machines.rs` (`data_demand_mbps`, the "Data links" check), `src/gui/pages/construction.rs` (the "data" kind + the data-medium picker)
- Data: `data/machines/home.ron` (`network_uplink`, `home_server`, a `data` connection on `eth_cat6`)

### Telecom RF -> Plant Harm (v0.620) -- REMOVED 2026-09-27
A powered `wifi_router` used to drain the health of every crop in the home. The operator decided "We'll
assume no wi-fi crop harm at this time" on the evidence in
`docs/reference/findings/2026-09-27-wifi-and-plants.md` (no source shows a household router harming a
garden at the distances plants sit from one), and the harm was removed that day: the FarmingSystem's
home-RF drain, the `RfEmitter` component and its spawn, `MachineDef.rf_emission`, and the Data-links RF
warning. The `wifi_router` stays as a powered network device (8 W, a wireless data port).
- Test: `powered_wifi_router_leaves_crop_health_unchanged` (`crates/humanity-systems/src/farming/mod.rs`)
- Data: `data/machines/home.ron` (`wifi_router`, placed as `router_1` in the study)

### Data / Telecom Media, Stage 1 (v0.619)
The internet/telecom utility: teach real telecommunications. Data is `Utility::Data` in the same
cable registry (the material catalog since 2026-11-02), with media that have real tradeoffs -- bandwidth, range, latency, cost, and RF
emission. Stage 1 ships the data model + link physics + 3 core media; emissions becoming detection
signatures + the full media catalog are later stages. (RF harming plants was built in v0.620 and removed
2026-09-27; the medium's `rf_emission` stays as the real property a detection layer would read.)
- Native: `crates/humanity-core/src/utilities.rs` (`ConduitType` data fields `bandwidth_mbps`/`range_m`/`latency_ms`/`wireless`/`rf_emission`, `ConductorMaterial::{Glass,Radio}`, `check_data_link`/`cheapest_data_link_for`/`data_media`)
- Data: `data/piping/pipe_materials.ron` (`eth_cat6` quiet wired workhorse and `fiber_om4` high-bandwidth no-RF, size rows; `wifi_6` convenient but RF-loud, a radio link row)
- Design: `docs/design/telecom.md` (the 21-media catalog + the emissions-as-signature design + the staged plan)

### Conduit / Cable Data Model + Physics
A closed `Utility` enum (Electricity, Water, HotWater, Air, Data, Fuel, Nutrient, Waste);
`Port { utility, dir: In/Out/Bidirectional, label, watts, flow_lpm, anchor }`; a cable registry with real
NEC-ish copper specs (AWG, ampacity, voltage rating, ohm/m, cost/m, grade). `check_cable` computes amps +
round-trip voltage drop into Pass/Warn/Fail; `cheapest_cable_for` is the auto-picker; `awg_to_mm2` for
display.
- Native: `crates/humanity-core/src/utilities.rs` (`Utility`, `Port`, `ConduitType`, `ConductorMaterial`, `Grade`, `check_cable`, `cheapest_cable_for`, `conduit_types`)
- Data: `data/piping/pipe_materials.ron`, the one material catalog (copper 14/12/10 AWG home and 6 AWG industrial shielded as sizes of the power cord, the `sc_room_temp` superconductor upgrade target, two water pipes; the old `data/utilities/conduits.ron` until 2026-11-02)
- Design: `docs/design/utility-wiring.md`

### Superconductor Bulk-Upgrade (v0.616)
The late-game wiring payoff: an "Upgrade all power runs to superconductor" button in the utility-lines
editor sets every power connection's `spec` to the room-temperature superconductor (near-zero loss, huge
ampacity, so the Conduits check goes all-green); "Reset to auto" reverts to cheapest-copper auto-sizing.
The action ships now; a future quest gates earning it.
- Native: `src/gui/pages/construction.rs` (the bulk-spec buttons in `draw_machines_and_connections`), `data/piping/pipe_materials.ron` (`sc_room_temp`)

### Per-Connection Cable Picker (v0.615)
The utility-lines editor gives every POWER run a cable dropdown: "auto (cheapest copper)" or a pinned
type from the registry (copper 14/12/10/6 AWG ... the room-temp superconductor). Picking sets the
connection's `spec`; the Conduits buildability check then validates it (over-ampacity or >5% voltage drop
-> warn/fail), so the whole cable-physics system is finally interactive in the editor.
- Native: `src/gui/pages/construction.rs` (`draw_machines_and_connections`, the cable ComboBox writing `MachineConnection.spec`), choices from `crates/humanity-core/src/utilities.rs::conduit_types`

### Machine Ports + Conduit Checks (v0.605 - v0.606)
`MachineDef` gained `ports: Vec<Port>` + a `derive_ports()` fallback (electrical ports inferred from the
power role; fluid ports declared); `MachineConnection` gained `spec: Option<String>` (a pinned cable id,
else auto-pick). The Conduits + Power circuit buildability checks consume these. The seed `home.ron` is a
physically connected network (PV + wind + generator to battery bus to loads).
- Native: `crates/humanity-ship/src/machines.rs` (`MachineDef::derive_ports`, `MachineConnection.spec`), `crates/humanity-core/src/utilities.rs`

### Runtime Power-Flow Gating (v0.607)
Each spawned power entity carries a `PowerCircuit { island }` from `MachineHome::electrical_islands`, so
`ElectricalSystem` balances + sheds PER ISLAND instead of summing the whole world. A load on an
unconnected circuit is shed (no magic transmission). Entities without the component fall into one shared
bucket (the old global behaviour, for tests/legacy).
- Native: `crates/humanity-core/src/ecs/components.rs` (`PowerCircuit`), `crates/humanity-ship/src/machines.rs` (`electrical_islands`, `power_component_roots`), `crates/humanity-systems/src/electrical.rs`

### Live Water / Plumbing Sim + Power Coupling (v0.608)
The water mirror of the electrical sim, and the first POWER -> WATER consequence chain. A machine's
water producers/consumers derive from its PORTS (`flow_lpm`); a cistern's capacity from
`MachineDef.storage`; `water_islands` groups them per pipe network. `PlumbingSystem` fills/drains the
cistern per island and publishes a live `WaterStatus` (production, demand, stored, days autonomy). A
producer/consumer flagged `needs_power` only flows while the SAME entity is powered -- cut the power and
the pump stops, the cistern drains. Shown on the Home page next to Live power.
- Native: `crates/humanity-systems/src/plumbing.rs` (`PlumbingSystem`, `WaterStatus`), `crates/humanity-core/src/ecs/components.rs` (`WaterTank`, `WaterProducer`, `WaterConsumer`, `PlumbingCircuit`), `crates/humanity-ship/src/machines.rs` (`water_islands`, `MachineStorage`, `water_production_lpm`/`water_demand_lpm`/`water_capacity_l`), `src/gui/pages/homes.rs` (Live water card)
- Data: `data/machines/home.ron` (cistern storage + rain inflow, pump water-out, tower/irrigation water-in)

### Live Air / Atmosphere Sim + power -> air -> Vitals (v0.617 - v0.618)
The 3rd life-support utility, with its consequence chain. The AtmosphereSystem (now REGISTERED) ticks the
home's sealed air space (a HomeAir + HomeMachine tagged `EnclosedSpace`), publishing a live `AirStatus`
(O2/CO2/pressure/temp/breathable) to a "Live air" Home-page card beside power + water. **Stage 2 (v0.618):**
occupancy (a ~3-person household) steadily drains O2 + raises CO2; a powered `air_recycler` (an `AirScrubber`
derived from an Air-OUT port, gated on its PowerConsumer) offsets it. Cut the grid -> the recycler sheds ->
O2 falls -> the FoodSystem drains the player's `Vitals.oxygen` -> hypoxia. So **power -> air -> Vitals** runs end
to end. Since 2026-12-22 everything judges air by the pressure of its oxygen, never its percent, so a room with a
hole in it and a mountain top count right, and how fast the meter falls follows how long people really stay
clear-headed (`data/medical/bad_air.ron`, `no_oxygen`).
- Native: `crates/humanity-systems/src/atmosphere.rs` (`AtmosphereSystem`, `AirStatus`, `HomeAir`, `AirScrubber`, the occupancy/scrubber dynamics), `src/lib.rs` (`spawn_home_air_space`, the AirScrubber spawn from an Air-OUT port), `crates/humanity-core/src/ecs/components.rs` (`EnvironmentContext::o2_kpa`), `src/gui/pages/homes.rs` (Live air card)
- Data: `data/machines/home.ron` (`air_recycler`: a critical-priority power consumer + an Air-OUT port, wired to the battery bus)

### Water to Food Coupling (v0.611)
The downstream end of the power to water to food consequence chain. The `FarmingSystem` reads the live
`WaterStatus`: if the home has a real cistern and it has run DRY, automated irrigation can no longer top
crops up, so they dehydrate and lose health (existing crop water-stress logic). Cut the power, the well
pump sheds, the cistern drains over days, then the garden starts to wilt. Absent water system / no
cistern = water available (un-plumbed homes + tests unchanged).
- Native: `crates/humanity-systems/src/farming/mod.rs` (the `water_available` gate on the per-area irrigation top-up)

### Node-Based Conduits (v0.535, v0.581)
Conduit junction nodes + auto-routed edges in the editor (draggable node gizmos), plus the
Manhattan/service-height auto-router that runs pipes up to the ceiling and down to the fixture
(auto-placing brackets, elbows, and wall-passthrough gaskets).
- Native: `crates/humanity-ship/src/machines.rs` (`ConduitNode`, `ConduitEdge`, `ConduitEnd`), `crates/humanity-ship/src/conduits.rs` (`ConduitKind`, `ConduitRoute`, `route_conduit`)
- Editor: `src/gui/pages/construction.rs` (`draw_conduit_node_detail`)

---

## Game Data

### Chemistry Database
118 elements, 59 alloys, 132 compounds, 35 gases, 52 toxins across 5 CSV datasets.
- Data: `data/chemistry/elements.csv`, `data/chemistry/alloys.csv`, `data/chemistry/compounds.csv`, `data/chemistry/gases.csv`, `data/chemistry/toxins.csv`

### Solar System Database
70+ celestial bodies with orbital parameters, physical properties, and RON planet definitions.
- Data: `data/star_systems/sol.json` (71 bodies; `data/solar_system/bodies.json` (moved) in v0.199.0), `data/solar_system/earth.ron`, `data/solar_system/mars.ron`, `data/solar_system/sun.ron`

### Materials Database
125 materials with properties and categories (26 added 2026-12-08 for the kitchen, weapons and armor sets and for the item rows that named materials the table lacked; sources in docs/reference/research/2026-12-08-items/materials.md).
- Data: `data/materials.csv`

### Components Database
102 components for crafting and construction.
- Data: `data/components.csv`

### Items Database
~1,530 items for crafting, construction, and gameplay. (Counts here are
approximate and drift as data grows; run `just data-counts` for live figures.)
- Data: `data/items.csv`
- Real equipment sets (2026-12-08), each cited row by row in `docs/reference/research/2026-12-08-items/`: kitchen utensils and cookware (123 items, 13 held tools), weapons and their ammunition (142 items, 113 rows in `data/equipment.csv`), and body armor, helmets and shields (99).
- Weapon, armor and shield attachments (2026-12-08, `attachments.md` in the same folder): 156 items (sights and scopes, lights and lasers, slings, bipods, suppressors and chokes, bayonets, magazines and loaders, scabbards, frogs, holsters and quivers, PALS pouches and belts, rifle plates and vest protectors, historical harness and helmet pieces, NVG mounts and visors, shield bosses, straps, rims and viewports). What mounts on what is data: `data/attachments.csv` (310 rows, incl. the weapon-to-ammunition map) over `data/mount_kinds.csv` (107 kinds: rails, PALS, plate pockets, bayonet lugs, calibres, vervelles, boss openings), schemas `schemas/attachment.toml` and `schemas/mount_kind.toml`. NOT WIRED YET: no code reads the two files; the runtime home is `HardpointSlot` in `crates/humanity-core/src/ecs/components.rs`.

### Loadouts: the body as a host (plan and rung 0 data, 2026-12-08)
The plan for what a character wears, holds and carries, and the loadout designer screen, after the
operator's 2026-12-08 ask (pockets that really contain, a shoulder lamp with the gear it needs, a
place at every part of the body, a shin spike that makes a kick deadly): `docs/design/loadouts.md`
(the body as data, one store with a place on every stack, compartments with inner sizes, power and
connections said in words, strikes from energy, hit locations and armor by region, worn weight in
real numbers, the designer for every input and a phone, budgets, two modes, fifteen rungs).
- Rung 0, data only: `data/characters/body_regions.csv` (45 humanoid regions: bone, socket, look
  cover, skin share by the rule of nines, reach class, what lies beneath, layers offered) and
  `data/characters/body_layers.csv` (skin, under, mid, armor, outer, load-bearing, cover, held);
  schemas `schemas/body_region.toml` and `schemas/body_layer.toml`. NOT WIRED YET: no code reads
  them; rung 1 loads them and retires `data/inventory/equipment_slots.json` (the eight slots, whose
  schema `schemas/equipment_slot.toml` now describes the real file).

### Recipes Database
~444 recipes for crafting and construction.
- Data: `data/recipes.csv`

### Plants Database
164 plants with growth stages, climate requirements, and harvest data.
- Data: `data/plants.csv`

### Creatures Database
99 creatures with behaviors, stats, habitats, and loot tables.
- Data: `data/creatures.csv`

### Abilities Database (v0.90.0 as spells; renamed v0.753)
Castable spells, tech abilities and powers (159 rows on 2026-12-16) with mana costs, cooldowns and
effects; `data/spells.csv` (renamed) became abilities in v0.753, when first aid, cauterize and repair
became castable.
- Data: `data/abilities.csv`

### Structures Database (v0.90.0)
163 structures for construction with material costs and placement rules.
- Data: `data/structures.csv`

### Status Effects Database (v0.90.0)
88 status effects (buffs, debuffs, conditions) with duration and stacking rules (the last ten, 2026-12-08, are the effects data/enchantments.csv names).
- Data: `data/status_effects.csv` (every column read since BUG-162; stacking is
  read but not acted on yet)

### Illness and medical items (BUG-162, 2026-10-05)
Food poisoning takes water over game days and passes on its own (Realistic two
days, Forgiving one, Settings > Gameplay > Illness and injury); drinking puts the water back,
oral rehydration solution most (sachets in the starting kit, mixed by the
`mix_ors` recipe); harm only through dehydration. The Inventory's Use button works
for the medical items, each from data: health restored, effects ended by tag
(antibiotics: `bacterial` only), a plain reason when it cannot help. Spoiled or
raw food eaten while still ill does not start it over (`again_adds_h`, 0 for food
poisoning) and the player is told the time it still has to run. The body's needs,
its health and the illness's countdown are exact at any frame rate (BUG-164,
`change_exactly` and f64 effect timers).
- Code: `crates/humanity-systems/src/illness.rs`, `crates/humanity-systems/src/treatment.rs`, `crates/humanity-systems/src/food.rs`
- Data: `data/medical/illnesses.ron`, `data/medical/treatments.ron`

### Wounds and healing (first-hour audit S8, 2026-10-12)
A creature's bite takes health and leaves Bleeding (stops on its own in about ten
minutes, or at once with a Bandage or Medkit) and a Bite Wound (heals over days); a
fire leaves a burn by how long you stood in it: red skin, blistered or deep (no fire
burns anyone in play yet: FireSystem is not registered). A wound that can go bad
may turn into an Infected Wound a day or two in, far less often once a Bandage, a
Medkit or Antiseptic has cleaned and covered it (`Wounds Cared For`; a new wound is
not covered); Antibiotics end it. A body heals by itself when nothing is harming it:
Realistic about three weeks from near death, Forgiving about three days, 1.8 times as
fast asleep, half as fast Hungry or Thirsty, never while bleeding, infected or ill.
Well Fed no longer heals. Both modes are Settings > Gameplay > Illness and injury.
The HUD shows a row per wound and illness with what helps; the Inventory's Status
section says how each passes. Wounds are status effects, so the save keeps them.
MedicalSystem, its `MedicalConditions` component and the never-read
`data/medical.ron` (deleted) were deleted.
- Code: `crates/humanity-systems/src/wounds.rs` (data and rules), applied in `crates/humanity-systems/src/food.rs`'s
  body pass; injuries from `crates/humanity-systems/src/combat/mod.rs` and `crates/humanity-systems/src/fire.rs`;
  tests `crates/humanity-systems/src/wounds_tests.rs`
- Data: `data/medical/wounds.ron`, the `wound` rows of `data/status_effects.csv`,
  `cares` in `data/medical/treatments.ron`

### Falls (2026-10-20)
A landing hurts by how fast the floor stops you, so the same rule holds under the
ship's spin gravity, on the Moon and on Earth (a 4 m drop on the Moon lands at 3.6
m/s and does nothing; it takes about 24 m there to land as hard as 4 m on Earth).
In Realistic, on Earth: about 2 m leaves a Sprained Ankle (two weeks, limping),
about 3 m a Broken Ankle (six weeks), about 6 m a Broken Leg (twelve weeks), each
slowing walking while it heals, and from full health about 15 m kills ("a fall" on
the death screen). Every speed is a cited fall height through v = sqrt(2 g h): the
field triage guideline's 10 ft and 20 ft, Warner and Demling's two and three
storeys, Risser's five storeys, the NHS's healing times. Forgiving, the default
(Settings > Gameplay > Illness and injury), reads a fall at 70% of its speed, so
it needs about twice the height and hurts less. Landing in water, a fall that began
in dev flight (fly mode, F9's hover, the flight band), and the landing after the
body was placed (a teleport, driving, the rig's camera hold) hurt nobody; a step
and the game's own jump are well under the first harm. The HUD row reads "Broken
Ankle: from a fall; you hobble". Letting go of a ladder's keys part way up now
holds on there (it used to drop you); stepping away from it is a fall.
- Code: `crates/humanity-systems/src/falls.rs` (data, `FallWatch`, `player_landed`); the landing
  aboard in `CameraController::update_first_person` (`src/renderer/camera.rs`), on
  a planet in `surface_move::radial_step` (`RadialStep::impact_m_s`) handed to
  `CameraController::surface_step`; lib.rs takes it once a frame
  (`take_landing`); the injury in `Wounds::take_injuries` (`crates/humanity-systems/src/wounds.rs`);
  tests in `crates/humanity-systems/src/wounds_tests.rs`
- Data: `data/medical/falls.ron` (speeds, harm, sources), the `sprained_ankle`,
  `broken_ankle` and `broken_leg` rows of `data/medical/wounds.ron` and
  `data/status_effects.csv` (which replaced the never-applied `broken_bone`)
- Checked in the running game: `just verify-falls` (`scripts/verify-falls.js`, judged by
  `scripts/lib/falls-judge.js`, 2026-10-20; brought up to the homestead's upper floor
  2026-10-21) places a 3 m deck in the greenhouse with the build editor's console (the
  showcase `console` verb, for that session only) and walks off its edge by holding
  forward, in Forgiving (a landing reaches the body and does nothing) and Realistic (a
  Sprained Ankle, the health taken on the landing frame); walks down the 16-riser stairs
  (no landing); climbs the ladder and steps off its top through the hatch's gate onto the
  upper floor (no fall, no wound); drops the player from a placement (no landing reaches
  the body); and checks world entry hands the body no landing. The dev IPC's body probe (`src/engine/body_probe.rs`): health and
  wounds in the recorder's home session vitals, health on every recorded frame, a `falls`
  block (landings handed to the body, the last speed, the mode), the showcase `illness`
  verb, and a `[Falls]` game.log line per landing

### Enchantments Database (v0.90.0)
91 enchantments for equipment with tier scaling and compatibility rules, each tagged magic or tech, each reaching only the items it can physically apply to (2026-12-08: the file now matches `schemas/enchantment.toml` and every reagent is a real item; no code reads it yet, by design: `docs/reference/research/2026-12-08-items/enchantments.md`).
- Data: `data/enchantments.csv`

### Trade Goods (v0.90.0)
185 trade goods with balanced pricing, weight, categories, and regional availability.
- Data: `data/trade_goods.ron`

### Factions (v0.90.0)
Faction definitions with relations, territories, and reputation thresholds.
- Data: `data/factions.ron`

### Biomes (v0.90.0)
Biome definitions with flora, fauna, climate parameters, and resource distribution.
- Data: `data/biomes.ron`

### Tech Tree (v0.90.0)
Technology progression tree with prerequisites, costs, and unlock rewards.
- Data: `data/tech_tree.ron`

### NPCs (v0.90.0)
NPC definitions with dialogue triggers, schedules, and trade inventories.
- Data: `data/npcs.ron`

### Dialogues (v0.90.0)
Dialogue trees with branching choices, conditions, and consequences.
- Data: `data/dialogues.ron`

### Particle Emitters (v0.90.0)
15 particle emitter DEFINITIONS (fire, smoke, sparks, rain, snow, dust, magic_sparkle, engine_exhaust, healing, explosion, bubbles, welding, dive_bubbles, leaf_drift, space_dust). In the game itself only leaf_drift, dive_bubbles, space_dust, rain, snow, the weather-event emitters (dust, sparks) and welding (a broken door being mended in an attack) are started; all of them run on the effects row in Developer mode. See "Particle System" and "Effects row" under rendering for the detail.
- Data: `data/particles.ron`

### Sound Configuration (v0.90.0)
Sound effect and music configuration with volume, spatial, and category settings.
- Data: `data/sounds.toml`

### Offline Behaviors (v0.90.0)
Autonomous agent presets for off-screen NPC simulation (patrol, trade, farm, build, explore).
- Data: `data/offline_behaviors.ron`

### Simulation Systems (v0.90.0)
Data-driven simulation modules for engineering and infrastructure. **⚠️ Most consuming systems are still
unregistered scaffolds (see `tests/engine_wiring_lint.rs::DEFERRED_SYSTEMS`); their data files exist but
nothing consumes them at runtime. EXCEPTIONS now LIVE: `ElectricalSystem` + `SolarSystem` (home power
sim) and `PlumbingSystem` (home water sim, v0.608) -- see "Home Power and Electrical Sim" + "Utility
Wiring" above. The old `plumbing.ron`/`WaterFixture` scaffold was removed when PlumbingSystem went live.**
- Data: `data/electrical.ron`, `data/hvac.ron`, `data/transportation.ron`, `data/fire_system.ron`, `data/docking.ron`

### Real-World Systems (v0.90.0)
Data definitions for social and biological simulation. **⚠️ The consuming systems are scaffolds, NOT registered, they never tick (see the lint); data exists but isn't consumed at runtime.**
- Data: `data/governance.ron`, `data/psychology.ron`, `data/food_system.ron`, `data/economy.ron`, `data/creative_arts.ron`, `data/aging_fitness.ron` (`data/medical.ron` (deleted) was deleted 2026-10-12: see "Wounds and healing")

### Science Systems (v0.90.0)
Data definitions for natural science simulation. **⚠️ The consuming systems are scaffolds, NOT registered, they never tick (see the lint); data exists but isn't consumed at runtime.**
- Data: `data/geology.ron`, `data/oceanography.ron`, `data/astronomy_tools.ron`, `data/genetics.ron`, `data/manufacturing.ron`, `data/waste_management.ron`

### Data Schemas (v0.90.0)
24 TOML schema files documenting all data formats for modding and validation. (Count corrected 2026-07-01: the old "22" omitted room; chore added with the crew chore AI.)
- Data: `schemas/*.toml` (item, material, component, creature, spell, structure, status_effect, enchantment, recipe, quest, biome, celestial_body, faction, npc, chore, room, skill, sound, vehicle, weather, economy, offline_agent, equipment_slot, container)

### Platform Brand SVGs
Platform detection icons (Steam, Epic, GOG, PlayStation, Xbox) as inline SVGs.
- Assets: `assets/icons/platforms/`

### Total: ~215 data files, thousands of entries (`just data-counts` for live figures)

---

## UI Foundation (v0.92.0)

### Design System Spec
Canonical reference for tokens, components, and dual-UI parity rules. Must be read before any widget or page work.
- Docs: `docs/design/ui-system.md`

### Infinite-of-X Principle
Enforced rule: anything that can exist more than once is a data file, not code. Includes a pre-ship checklist and current audit of hardcoded instances.
- Docs: `docs/design/infinite-of-x.md`

### Theme Token Pipeline
Single source of truth for colors, spacing, radii, fonts. Native reads `data/gui/theme.ron` directly. Web's `theme.css` is regenerated from the same file by a Node script. Editing the RON updates both UIs after running the generator.
- Data: `data/gui/theme.ron`
- Native: `src/gui/theme.rs`
- Web: `web/shared/theme.css` (auto-generated section marked with comments)
- Script: `scripts/gen-theme-css.js`

### Universal Help Modal
`data/help/topics.json` is shared between web and native. Both UIs load it on startup and show the same help content. Help buttons (`?`) anywhere in the UI open a themed modal with the topic body. The native `help_button`/`draw` plumbing was fully wired at the app level (registry loads at startup, modal draws in the render loop) since it shipped, but had ZERO real call sites in any native page until v0.658 wired 3 into the Studio page (Scenes, Resolution/Bitrate/FPS, Chat Overlay) -- the first native page to actually use it.
- Data: `data/help/topics.json`
- Native: `src/gui/widgets/help_modal.rs` (help_button + draw fn + HelpRegistry loader), `src/gui/pages/studio.rs` (first real adoption)
- Web: `window.hosHelp.register/show` in `web/shared/shell.js`, plus `[data-help-id]` attribute on any button

### Anchored Help Button (dual UI, v0.1212)
One `?` button pinned to the top right of every screen, which becomes an `X` while the
panel is open so the way in and the way out are the same pixel. It is the single
tutorial entry point on both clients, and it replaced the onboarding tour's auto-popup:
the tour used to open itself 2s after load behind a full-viewport click catcher, which
also swallowed the first tap anywhere on the page. The tour still exists, opt-in, from
inside the panel.
The panel is per-page and data-driven: prose from the shared `data/help/topics.json`
(its `pages` map pairs a route with topic ids; `native_pages` aliases the screens whose
name is not the route), keys from `data/keymaps.ron` on native and
`data/keybindings/web.json` on web. Only bindings that actually resolve are listed.
- Absent in two places on native: the first-person world view (the screen belongs to the
  game there) and Title (neither draws a nav bar to reserve the corner). F1 still
  works everywhere, including both.
- **F1 is unchanged**: hold to glance, non-interactable, centred, exactly as since
  v0.465. The button pins the SAME panel, which additionally scrolls and shows prose.
  Prose is pinned-only ON PURPOSE: the F1 overlay does not scroll, so a page with topics
  (`/chat` is 3 topics, 14 paragraphs) overflowed a 900px window and clipped key rows
  out of reach. Guarded by `snapshot_help_f1_prose_page`.
- Data: `data/help/topics.json` (`pages`, `native_pages`), `data/keymaps.ron`, `data/keybindings/web.json`
- Native: `src/gui/pages/keymap.rs` (`draw_help_toggle` + `draw`), `src/gui/widgets/help_modal.rs` (`topics_for_page`), `src/gui/pages/escape_menu.rs` (reserves the nav corner), `src/lib.rs` (per-frame draw + Esc precedence)
- Web: `initHelpPanel` in `web/shared/shell.js` (`#hos-help-toggle` / `#hos-help-panel`)
- Snapshots: `tests/snapshots/help_button_closed.png`, `help_panel_open.png`, `help_f1_world.png`, `help_f1_prose_page.png`

### Every page has its help, and the user's page list (2026-12-16)
Until this date 13 of about 45 pages had a help topic and the rest showed "Nothing is written about
that page yet" in the Menu's Help chapter and the website's help panel. Every built page in the menu
now has one (38 new topics), and four that no longer matched the app were rewritten: Getting started
named the removed Real/Sim concept, Groups and servers said group messages move only when members are
online together (every group message goes through a server since 2026-10-09), Recovery phrase said
the words are made from the key (the keys are worked out from the words) and promised message
history from the phrase, and the Accord pointed at "the docs" instead of the Library. The desktop's
aliases changed with it: Library to `/library` (was `/accord`), Profile to `/profile` (was
`/identity`), Quests to its own `/quests` (was `/onboarding`, whose chains moved to Tasks), and
`Homes` to `/home`, `BugReport` to `/bugs`. The user's map of the app, `docs/user/every-page.md`
(in the Library as Every Page of HumanityOS), has its page list written from the menu's data and
words, so it cannot drift.
- Data: `data/help/topics.json` (`topics`, `pages`, `native_pages`), read with `data/gui/navigation.json` and `data/i18n/en.json`
- Scripts: `scripts/gen-every-page.js` (`--check` in preflight and CI)
- Tests: `scripts/tests/help-topics.test.js` (every built page has help on both apps; the last three, Ops, Widget Playground and Download, were written the same day, so no page is excused)

### Real/Sim Help Icon (REMOVED)
The Real/Sim toggle was removed (operator, 2026-07-16: "do NOT bring it back";
`docs/design/two-realities.md`), and its help topic `real-sim` left `data/help/topics.json` on
2026-12-11. The help system itself: the entry above.

### Learn-by-doing guides (dual UI)
Six short chains of real-life steps (First Steps, Water Independence, ...), shown as the Tasks page's suggested cards. Progress is kept on the device, per step. On the website they show with no account too, under the words that say My tasks need one (2026-12-22, when its Onboarding page was folded in).
- Data: `data/onboarding/quests.json` (version 5: six chains, 26 steps; each chain has a one-line `purpose`, a step may name its written `how_to`)
- Native: `src/gui/pages/tasks.rs`
- Web: `web/pages/tasks.html`, `tasks-app.js`; the front door's "What brought you here?" shows the matching chain's progress (`web/pages/index-app.js`)

### Universal Spreadsheet / Nested-Row Widgets (v0.400 - v0.517)
The one-panel inventory redesign's reusable primitives: a nested expandable row, a fixed-width row cell,
a collapsible section disclosure, item swatch tiles, and the recursive nested-container renderer (person
to shirt to pocket to wallet spatial inventory) with cross-container item transfer that persists across
restart.
- Native: `src/gui/widgets/mod.rs` (`expandable_row`, `row_cell`, `section_disclosure`), `src/gui/pages/inventory.rs` (`draw_container`, `item_tile`), `src/gui/mod.rs` (`Place`), `crates/humanity-systems/src/inventory/placed.rs` (`PlacedItem`)

---

## Developer Tooling

### `just doctor`, and the work only on this computer (2026-12-16)
`just doctor` (`scripts/doctor.js`, `scripts/lib/doctor-checks.js`) answers "is this computer ready
to develop HumanityOS?" in one read-only run: one line per check, the fix under each one that needs
it, exit 1 when anything is MISSING. It checks the git identity, Rust and Node at the
pinned versions (`rust-toolchain.toml`, `.node-version`), just, gh
installed and signed in (by exit code: no token, email or key is ever printed), GitHub reachable, Claude Code, the build slot, the git hooks, the disk guard scheduled and recent (Task
Scheduler, or the laptop's crontab), the share guard running (Windows), free disk, memory, the
graphics driver (a GTX 10 card on NVIDIA's 590 Linux series is MISSING), the optional game downloads,
Claude's memory folder, the server and laptop SSH aliases, and the work only here. Its first run found
the PC's share guard had not run since 2026-10-25. `just local-work` (`scripts/local-work.js`,
`scripts/lib/local-work.js`) lists what the checkout holds that GitHub does not: branches with commits
no remote ref reaches (one `git rev-list --branches --not --remotes=origin`) that the landed ledger
does not prove merged, named and agent branches apart; unpushed main commits; stashes; uncommitted
files (`--worktrees`: every worktree). It takes about 2 s, and `just brief` prints its one line as
ONLY HERE; the content proof (5 to 14 s a branch) stays with `just merged-branches backfill --write`.
Same day: the pre-commit hook no longer refuses every commit touching `crates/` (its dead-path check
predated the 2026-11-01 crate split).
- Scripts: `scripts/doctor.js`, `scripts/lib/doctor-checks.js`, `scripts/local-work.js`, `scripts/lib/local-work.js`, `scripts/brief.js` (ONLY HERE), `scripts/install-git-hooks.js`, `Justfile` (`doctor`, `local-work`)
- Tests: `scripts/tests/doctor.test.js`, `scripts/tests/local-work.test.js`, `scripts/tests/install-git-hooks.test.js`

### A worktree cleanup that sees squash merges, and the ledger of landed branches (2026-11-20)
`just clean-worktrees` (`scripts/clean-worktrees.js`, replacing `clean-worktrees.sh`) removes an
agent worktree only when its branch has LANDED: its tip is in main's history, the ledger
`data/coordination/merged-branches.jsonl` records it, or main provably holds every change it makes
(a three-way merge into main's tip, or into the squash commit itself, adds nothing; or, where the
squash was resolved by hand and so conflicts again, every conflict region of that commit has each
line the branch added and none it removed, the rest matching byte for byte;
`scripts/lib/landed.js`). Every agent branch is squash-merged, so the old ancestor test called all
of them unmerged and removed 2 of 211 worktrees on 2026-11-16. It also keeps a locked worktree
(Claude Code locks a running agent's), one changed in the last 2 hours (`--min-idle-hours`), and
one with any uncommitted file except `.claude/settings.local.json`; it keeps every removed
worktree's branch, re-checks each worktree just before removing it, and writes nothing into the
repository while it judges (scratch trees go to a temp object folder; `git status` runs without
optional locks). It removes nothing unless run from the main checkout, so a dispatched agent
inside its worktree is refused (the 2026-07-01 failure, now mechanical). `--dry-run` prints every
verdict with its reason, from anywhere. The merge step writes the ledger:
`just record-merge <branch>` right after the squash commit (the `merge-agent` skill), noting
"partial" when the commit does not hold every change; `just merged-branches backfill --write`
records the branches that landed before the ledger, `check <branch>` and `list` read it. Tests:
`scripts/tests/clean-worktrees.test.js` (throwaway repositories: squash-merged and hand-resolved
merges removed; unmerged, uncommitted, untracked, locked and detached kept, and so are merges
whose resolution dropped an added line or kept a deleted one; the ledger's partial merge and
post-merge commits; the hook-environment trap).

### The simulation soak: game days of the homestead in seconds, no window or GPU (2026-11-15)
The headless sim runner's increment 2 (`docs/design/headless-sim-runner.md`). The world's
systems step from the simulation's own parts, `frame_sim::systems_slice` (`src/engine/frame_sim.rs`),
the one step the windowed frame's ECS stage (`frame_ecs.rs`), the soak and the no-GPU tests all
run. `src/engine/sim_home.rs` enters the homestead the way the game does (sim_boot, the
registries, the save's progress, world_sim::build), plants the opening quest's tower and reads
every system's quantities by name (the clock, the body's needs, the crops, the batteries, the
tanks, the home's air, home storage, the herd). `HumanityOS --sim soak [--days N] [--step S]
[--force] [--report FILE]` (`just sim-soak`, `src/engine/sim_soak.rs`) steps N game days at the
safe step and prints days per second, each system's state at the end of every day and the step's
measured error against a fine step; a step past the safe one is refused without `--force`.
`--sim ladder` (`just sim-ladder`) steps one span at 10, 60, 600 and 3,600 s against 1 s and says
which systems hold at which step; the tolerances and the safe step are data,
`data/sim/step_tolerances.ron`. Two runs give identical reports, the routine soak's too; the
run's seed (`crates/humanity-systems/src/sim_seed.rs`) starts every system's random stream (the
weather's and the disasters', and since BUG-333 a `sim_seed::Stream` each for the illness a meal
can bring and a wound going bad, a harvest's count, a craft's grade, the creatures' wandering,
combat's loot and fire's spread); the windowed game sets none and keeps the entropy.
The machine guard does not count a `--sim` run as a game (`scripts/lib/machine-guard.js`
`isSimRun`). In the app: Dev > Simulation, Run a week (`src/gui/pages/dev_sim.rs`), the same
command as a separate low-priority process, its report on the card. Tests:
`src/engine/frame_sim_tests.rs` (a game day with no GPU, the split-step test at the frame's dt,
the ladder holding the recorded safe step, repeat runs, the routine soak repeated in one process
and in a second), `tests/sim_gpu_free_lint.rs`, `tests/sim_random_lint.rs` (no draw from the
thread's shared generator in the systems).

### A soak's person who eats, drinks and sleeps: the frame's bridges on the sim's parts (2026-11-15)
The headless sim runner's increment 3 (`docs/design/headless-sim-runner.md`, "Built so far"). The
frame's bridges' world-feeding half is `frame_sim::bridges_slice` (`src/engine/frame_sim.rs`): the
body's environment published from where the person is (`BodyPlace`, plain values: the sealed
home's air around the body, the weather outside, the locked planet, the felt gravity) and the GUI's
requests carried into the systems (`src/engine/frame_sim_requests.rs`: eat, drink, use, plant,
harvest, craft, the water tank card's Fill, the backpack's transfers, rest and the rest), run by
the windowed frame (`frame_bridges.rs`) and by the soak before the systems' slice. One clock both
drive: `FrameClock` (`EngineState::clock`, advanced by `frame_clock.rs`; the soak's game step is
turned into the frame's dt at the clock's speed, so a night's sleep steps as in the game). Door
easing is a sim stage of its own (`src/engine/doors.rs`), and the rigs' verbs are polled every
frame, presented or not. A person's routine is data: `data/sim/routines/daily.ron` (drink, eat,
sleep at hours of the home's day), turned into the requests a player's clicks make by
`src/engine/sim_routine.rs`, which measures what each did from the backpack and the bottles.
`HumanityOS --sim soak --routine daily` (`just sim-soak --routine daily`) reports the drinks, the
meals, what came from the garden, the water drawn from the tank and whether the person lived; the
default soak (no routine) keeps its report. In the app: Dev > Simulation, "Run a week of a person's
day". The soak and ladder judge the bridges' quantities too (`env.*`, `pack.items`,
`pack.water_l`, rows in `data/sim/step_tolerances.ron`). Tests: `src/engine/frame_sim_tests.rs`
(the soak's body breathes the home's air, the routine's acts fall due, a person following the
routine lives three days, the split-step test over a drink from the tank and a meal),
`tests/sim_gpu_free_lint.rs` (one bridges' slice for the frame and the soak, on one clock).

### The homestead walked with no window or GPU: the engine's GPU optional and one step for both drivers (2026-11-15)
The headless sim runner's increment 4 (`docs/design/headless-sim-runner.md`, "Built so far"). The
engine's GPU is one optional part, `EngineState::gpu: Option<Gpu>` (the window, the renderer and
egui's window state and painter; the view reaches it through `gpu!(state)`), and the engine boots
through `EngineState::boot(BootOptions, Option<Gpu>)` (`src/engine/engine_boot.rs`): the windowed
app passes its GPU, a headless run passes None and nothing GPU is created (the app's outside
services, audio, live weather, the updater, a host node, start only when `BootOptions::services`
asks). The world's entry skips its drawing without a GPU and names what it skipped
(`state.gpu_dirty`). The simulation's step is one function, `src/engine/frame_step.rs`, run by the
windowed frame after its clock and by the headless walk; the settles, the Respawn button's settle
and the doors run inside it, before anything draws. `HumanityOS --sim walk --route FILE
[--without-wall X,Z]` (`just sim-walk`, `src/engine/sim_walk.rs`) enters the homestead that way and
walks the cell homestead's route (`scripts/sim-walk-route.js` writes it from `scripts/lib/cell-walk.js`; the storeys rig's until the two-storey homestead went on 2026-12-18), reporting
leg by leg where the body went, every floor stood on, the rooms the HUD would name, the fastest
step, the holds a wall cut short and whether it crossed the leg's wall line. Home storage at the
start is seeded by the sim side for both the windowed game and the soak
(`sim_boot::seed_home_storage`). Tests: `tests/frame_split_lint.rs` (every frame stage named Step,
Input or View; the step first and once; the step reads no view state, the view writes no sim state;
the walk steps through `frame_step::run`), `tests/sim_gpu_free_lint.rs`.

### The simulation computes the same bits on every computer: deterministic maths (2026-11-28, BUG-426)
`humanity_core::det_math` (`crates/humanity-core/src/det_math.rs`): exp, exp2, exp_m1, ln, ln_1p,
log2, log10, log, powf, powi, sin, cos, tan, sin_cos, asin, acos, atan, atan2, the hyperbolic
functions, cbrt and hypot, each for f32 and f64 and named as the std method, backed by the pure-Rust
`libm` crate (MIT, the Rust project's own, already in the build) instead of the operating system's
maths library, whose last bits differ between Windows, Linux and macOS. Every call in the core, ship,
terrain and systems crates' non-test code and in the engine's simulation files goes through it
(about 480 call sites, re-exported as `crate::det_math` in the three upper crates); glam's own
rotations use libm by its `libm` feature and rapier steps deterministically by its
`enhanced-determinism` feature (the workspace Cargo.toml). So a home simulated on a Linux host
(docs/design/companion-play.md, rungs 3a to 5) and on the player's Windows desktop, or an MMO server
and its clients, compute the same state. The farming golden was re-recorded once for it (the
platform maths, not a gameplay change). Tests: `det_math_tests.rs` pins every function's bits on a
spread of inputs (taken from libm on Windows; Linux CI must agree), `tests/det_math_lint.rs` (in
`just lints`) refuses a std transcendental call in those crates' non-test code, with
`// det-math-exempt: <why>` for a justified line. The rule: docs/ai/code-patterns.md, "Deterministic
maths in the simulation".

### The rigs' verbs as one table, and the storeys rig with no window or GPU (2026-11-20)
The headless sim runner's increment 5 (`docs/design/headless-sim-runner.md`, "Built so far"). The
rig verbs that change the simulation (walk, illness, gameplay, face, hold, console, time,
time_scale, weather, enter, cam, and since 2026-12-22 spawn_creature and attack) are one table, `src/engine/verbs.rs` (`Verb::parse`,
`Verb::apply`), which the windowed `debug/showcase_request.json` drop takes each verb through in its
old order and the headless transport runs too. `HumanityOS --sim verbs [-|FILE] [--data DIR]`
(`src/engine/sim_verbs.rs`) boots with no GPU, enters the homestead and answers JSON lines (verbs,
step, record_begin/record_end/record, quit), its recorder writing the windowed recorder's shape
(`ipc::recorder_frame`, `ipc::recorder_done`, shared by both). A rig's held keys and the camera
park's grace are timed on the step's clock (`state.clock`), not the wall clock, and the held keys
live in the engine's state. The recorder's home session reads the saves folder the engine booted
with (`EngineState::saves_dir`), so a headless run never reads the person's own saves. Measured: the
headless storeys run passes 73/73 (3 skipped) in under 8 s and agrees with the windowed run's 76/76
on every check both judge. `node scripts/verify-storeys.js --headless` walks the storeys route
through it (`scripts/lib/sim-transport.js`) and is judged by the same `storeys-judge.js` (the three
screenshots SKIP: they need the picture); `--compare A B` lists the checks a windowed and a headless
run judge differently. Tests: `verbs.rs`, `sim_verbs.rs` (the engine with no GPU driven by verbs),
`rig_walk.rs`, `tests/frame_split_lint.rs`, `tests/sim_gpu_free_lint.rs`,
`scripts/tests/storeys-judge.test.js`. Not yet headless: the console verb (the home's rebuild draws
and builds walls together) and so verify-falls aboard.

### The play journal and F8, Mark this moment (2026-10-24, rung 1 of docs/design/play-journal.md)
While the game runs it keeps what happened, by kind, in small capped files in a `journal` folder
beside its logs (the operator's install: %APPDATA%/HumanityOS/journal): `log` (every warning and
error line), `panic`, and `mark`. F8 on any page (or the dev IPC's `{"action": "mark"}`) writes
a numbered mark with that frame's picture (`marks/<n>.png`, the last 30 kept). A Claude session
reads it through the dev MCP, even after the game closed: `dev_play_marks` lists the marks,
`dev_play_journal {since_mark: 12}` gives everything after one. Never in it: message words, keys,
tokens, recovery phrases. `crates/humanity-core/src/play_journal.rs` (its frame half `src/engine/play_journal_frame.rs`), `data/dev/journal_kinds.json`,
`scripts/mcp-server.js`. In the app: Dev > Journal (`src/gui/pages/dev_journal.rs`, rung 2): each
kind's count and newest event, the marks with Open picture, Mark this moment, Open the folder and
Clear the journal. Rung 3 (the same day): `page` (each page change), `frame` (hitches: 100 ms and
three times the recent average), `world` (entered, aboard, the room, death, falls, saves) and
`net` (signed in, connection lost, a refused line and why, a refusal by someone's choices, never
who), from one cheap call a frame plus calls where those events happen. Rung 4: every rig vantage
marks itself (labelled, no picture), and a failed vantage's manifest entry and log carry what the
game recorded since its mark (`scripts/probe-sweep.js`, `scripts/lib/play-journal.js`).

### Code map for AI sessions (2026-10-18)
One generated line per source file (every `.rs` under `src/`, every `.js` under `web/`): what its
header comment says it is, and its main public items, with a one-line-per-folder index first. A
session or helper agent reads the Folders section (about 5 KB) and greps the rest instead of
opening hundreds of files to find where something lives. Never edited by hand; `just brief`
refreshes it every session, and `--check` says whether it is stale. CLAUDE.md's START HERE points
at it; the same day CLAUDE.md lost its 34 KB cryptography table to
`docs/reference/cryptography.md` (122 KB to 89 KB, loaded by every session and every helper).
- Generator: `scripts/code-map.js`; output `docs/ai/code-map.md`; recipe `just code-map`

### Rules that check themselves (2026-10-19)
Four of CLAUDE.md's "Known gotchas", each the cause of a past incident, turned into checks that
fail on their own, each proven red against the original mistake:
- `tests/schema_alter_order_lint.rs`: nothing in `Storage::open` names a column before the ALTER
  that adds it (BUG-046 took the live relay down; the v0.262.2 crash loop was the same with an
  INSERT). In `just lints` and CI.
- `tests/bind_group_entry_lint.rs`: every `create_bind_group` site carries the same bindings as
  the layout it is built from, followed through fields, functions and callers; a site it cannot
  resolve fails (the v0.1029 to v0.1038 world-entry panic). In `just lints` and CI.
- `scripts/check-encoding.js`: refuses a file that gains a byte-order mark or UTF-16, and
  mojibake in added lines, the marks of a PowerShell `Get-Content`/`Set-Content` round trip;
  `--fix <file>` repairs one. Pre-commit, `just lints`, CI, `just check-encoding`. Checked with a
  real PowerShell round trip.
- `scripts/tag-release.js` (`just tag`, `--release <notes>`, `--dry-run`): tags HEAD with the
  version read from the committed Cargo.toml and refuses an empty version, an existing tag, an
  uncommitted bump, or a HEAD not on origin/main (the stray `v` and `v0.1212.2` tags). `just
  release` stages only the version stamps and tags through it.
- Tests: `scripts/tests/check-encoding.test.js`, `scripts/tests/tag-release.test.js` (temporary
  repos; push and gh are recorded, never run).

### Low impact: rigs that keep running while the operator plays (2026-10-22)
The operator: "I'd rather development testing continue if possible ... minimum graphics vs max."
A GeForce cannot be split, so what a rig does while one of his GPU-heavy programs runs
(`scripts/lib/operator-apps.json`, and his own HumanityOS: any copy outside a rig folder, a
worktree, a target or a temp folder, `machine-guard.js isOperatorGame`) depends on what its verdict is made of, one table for every rig
(`scripts/lib/rig-needs.js`): a rig whose checks are about behaviour (verify-runtime's
boot-and-enter check, verify-storeys, verify-falls, verify-copresence and its --build, --starts and
--household modes, verify-screens, verify-live-screen) does not wait for it, it boots its game in
LOW IMPACT beside it; a rig that judges the picture or times frames (probe-sweep, photograph-home,
make-clips, boot-timing, perf-report) waits for it to close and refuses low impact. `--low-impact`
and `--full-graphics` override per run. Low impact is one environment variable the rig sets for
its game only (`HUMANITY_LOW_IMPACT`, read once at boot, never shown to players): the rig-only
"minimum" graphics preset laid over the sandbox config and never saved (clouds off, bounced light
at Ambient, sun shadows, god rays, ambient occlusion and grass off, few 3D tree models), VSync off
and a 15 fps cap, a 960 x 540 window not maximized, the god-ray, aurora and Sun-glare passes off,
and the showcase pins that would put any of it back held. Nothing the game does changes. The game
confirms with `debug/low_impact.json`; a game that never does is stopped. Every manifest records
`low_impact`; perf-report refuses a low-impact sweep; a low-impact verify-runtime PASS says which
passes it did not cover.
- Engine: `src/engine/low_impact.rs`; hooks in `src/config.rs` (load / save), `src/lib.rs` (the
  window, the renderer switches), `src/engine/ipc.rs` (held pins), `src/engine/launch_focus.rs`
- Rigs: `scripts/lib/rig-needs.js`, `scripts/lib/game-launch.js` (point 7),
  `scripts/lib/machine-guard.js` (`own.lowImpact`, `operatorApps`)
- Data: `data/gui/graphics_presets.json` ("minimum" and "simplest", `unlisted`)
- Tests: `scripts/tests/rig-needs.test.js`, `machine-guard.test.js`, `game-launch.test.js`,
  `perf-report.test.js` (`just rig-tests`); `src/engine/low_impact.rs` tests (`just test-lib low_impact`)

### The dev tooling on Linux and macOS (2026-11-20)
The rigs, the machine guard, game launch and the build slot ask one module for the OS instead of
speaking Windows: the binary's name (`HumanityOS.exe` or `HumanityOS`), the process list (the CIM
query on Windows, /proc on Linux, `ps` on macOS), ending a process tree, a process's start time and
lowering a priority. Windows runs the same commands as before. The build slot measures memory and a
compile's tree from /proc on Linux; macOS keeps a stub that says it does not wait. CI runs every node
rig test on Linux and the headless `--sim soak` and `--sim walk` on a Linux build.
- Code: `scripts/lib/platform.js`, `scripts/lib/machine-guard.js`, `scripts/lib/game-launch.js` (point 9),
  `scripts/build-slot/hos-build-slot.rs` (`procfs`), `.github/workflows/verify.yml` (`tooling-linux`, `native-linux`)
- Design: `docs/design/cross-platform-dev.md`
- Tests: `scripts/tests/platform.test.js`, `scripts/tests/platform-sweep.test.js` (no script speaks Windows
  by itself), `machine-guard.test.js`, `build-slot.test.js` (`just rig-tests`)

### Hidden Rig Windows and the Boot Ledger (2026-11-14)
A developer's script boot no longer shows on the operator's screen, and every boot is counted. A
background boot asked to be quiet (`HUMANITY_NO_FOCUS` or the `no_focus.txt` marker: every rig,
since `spawnGame` always sets it, and `just launch-bg`) is DWM-cloaked ("not visible to the user",
"still composed by DWM": every frame is still drawn and the dev screenshots still come out) and made
a tool window (no taskbar button, no Alt+Tab entry) before its first show, at exactly the client
size a shown boot gets. A human launch, and a background launch nobody asked to be quiet (a
person's launcher, Steam, a terminal), are never hidden. `HUMANITY_RIG_VISIBLE=1` keeps a rig's
window visible behind the others; nothing an agent sets gives a boot the focus. Every probe-sweep
asks the window itself once the world is up (`DWMWA_CLOAKED`, the extended style, the taskbar
buttons naming it) and exits 2 when a boot meant to be hidden is not. Every boot appends one line
(when, checkout, script, rig, purpose, duration, how it ended, hidden or not) to the machine-wide
`%LOCALAPPDATA%\HumanityOS\dev\boots.jsonl`, written by the launcher (a log, never read back);
`node scripts/boot-ledger.js` prints the last day per worktree and per rig, with the repeats.
Mechanism, the option table and the proof: `docs/ai/game-boots.md`.
- Engine: `src/engine/rig_window.rs` (the rule and the Win32 calls), `src/engine/launch_focus.rs`
  (`quiet_asked`, `show_window_behind`), `src/engine/boot_ledger.rs` (a boot no launcher recorded,
  held across `run()` by `src/main.rs`)
- Rigs: `scripts/lib/boot-ledger.js`, `scripts/lib/game-launch.js` (point 8),
  `scripts/lib/window-state.js` + `window-state.ps1`, `scripts/probe-sweep.js` (the window check),
  `scripts/mcp-server.js` (finishes a `game_boot` line on close), `scripts/boot-ledger.js` (report)
- Tests: `scripts/tests/boot-ledger.test.js`, `window-state.test.js` (`just rig-tests`);
  `src/engine/rig_window.rs` and `boot_ledger.rs` tests (`just test-lib rig_window`, `boot_ledger`)

### Headless UI Snapshots
Renders native egui pages to PNGs via an offscreen egui-wgpu + wgpu pipeline (no extra dependency; egui_kittest was rejected over an accesskit / egui-winit 0.31.1 incompatibility), so the native UI can be reviewed without launching the app. Output lands in `tests/snapshots/`.
- Native: `src/gui/ui_snapshots.rs`
- Output: `tests/snapshots/` (PNG)
- Recipe: `just snapshots`

### Build / Verify Recipes
Convenience recipes for the pre-push gate. `just verify` runs both feature builds (native + relay) plus lib tests and lints; `just lints` runs the four `src/gui` file-scanner lints via standalone rustc (Windows-PDB-safe, dodges the LNK1318 limit); `just snapshots` renders the UI PNGs; `just preflight` checks untracked source + doc links then runs verify.
- Recipes: `Justfile` (`verify`, `lints`, `snapshots`, `preflight`)
- **Before a push, only what the change touches (2026-12-20):** `just verify-changed` measures the
  change against `origin/main`, prints first what it will run and which paths triggered each (the
  doc and page checks and `just lints` always, both warnings ratchets, the lib tests of the changed
  members and every member depending on them, `just validate-data` for `data/`, `just rig-tests`
  for `web/` or `scripts/`, the KATs a changed file feeds, the Library's freshness), then runs it;
  `--plan` only prints. A file under `data/` (outside `data/library/`) counts as a change to every
  member whose source names it or reads its folder whole, and to the scripts' tests that do, so
  their tests run too (2026-12-20). `just verify` stays whole for a release. Script: `scripts/verify-changed.js`
  (test: `scripts/tests/verify-changed.test.js`); docs/ai/builds.md, "Before a push".
<!-- bug-numbers:off (this bullet explains the placeholder) -->
- **BUG numbers given at the push, not at the start (2026-12-20):** a session writes `BUG-NEW`
  (`BUG-NEW-2`, ...; `BUG_NEW`, `bug_new` in names) for a new bug, its `## BUG-NEW:` entry included,
  and `node scripts/bug-numbers.js` gives each the next free number from main as fetched at the
  push, in the unpushed commits' files and messages (`just ship` runs it; `just bug-numbers` by
  hand; the orchestrator runs it after each merge). It patches the shared checkout's index and
  working tree line by line, never touching another session's edits, refuses what it cannot
  number safely, and moves a number main took meanwhile. `--check` (in `just lints` and GitHub's
  Verify) fails when main holds a placeholder or two entries share a number; the `git push` hook
  (`scripts/hook-push-guard.js`) warns before a hand push that would send one. Test:
  `scripts/tests/bug-numbers.test.js`; docs/ai/builds.md, "BUG numbers are given at the push".
<!-- bug-numbers:on -->
- **sccache behind an off switch (2026-12-20, not on yet):** `just build-slot --sccache` sends the
  dependency crates' compiles through sccache by a small wrapper (`scripts/build-slot/hos-sccache.rs`),
  never our own crates; `HUMANITY_NO_SCCACHE=1` or `HUMANITY_NO_REUSE=1` leaves it out of one
  command. `just sccache-status`, `just sccache-clear` and `just sccache-measure` (a fresh worktree's
  cold build, about 30 minutes) show, empty and measure it. Measured, it does not pay yet, so the
  operator's PC runs without it; docs/ai/builds.md, "sccache, measured 2026-12-20".
- **Co-presence rig (v0.1441.0):** `just verify-copresence` boots one background game
  against a throwaway relay (`scripts/lib/throwaway-relay.js`, shared with
  `just verify-second-player`), has `scripts/second-player.js` cross in front of the
  camera, and judges what the GAME drew, frame by frame, with `scripts/lib/copresence-judge.js`
  (unit tests in `just rig-tests`). The recorder is a dev request,
  `debug/remote_players_request.json` (`src/engine/ipc.rs`): each frame's drawn remote
  players, the frame clock, the computer's clock and the camera. `--dry-verdict
  <manifest.json>` re-judges a saved run.

### Crash-Safe Logging (v0.601)
A file logger that tees every log line to disk (flushed per line) plus a panic hook, so a windowed exe
that crashes leaves the cause on disk even with no console. Truncated `game.log` per launch + an appended
persistent `game-crash.log`, under `%APPDATA%/HumanityOS/logs` (Windows) / `~/.local/share/HumanityOS/logs`
(Linux).
- Native: `src/log_files.rs` (`init`, the `std::panic::set_hook` panic hook, `log_dir`; moved from
  `src/lib.rs` on 2026-12-15 so the base service sets up its own logs the same way), called by lib.rs
  `init_logging`

---

## Unified Chat + Co-presence + Dev Tools (v0.771 - v0.779)

### In-World Chat (feed + interactive panel)
The SAME relay chat visible in the 3D world: a paint-only bottom-left feed of the
active PUBLIC channel (DM/group channels fall back to #global so private text never
paints on the world overlay / a stream), and an interactive panel opened with Enter
(frees the cursor, disables look/move, swallows gameplay hotkeys while typing; Esc or
click-away closes, typed text survives a dismissed panel and an aborted send). Channel
switcher mirrors the Chat page semantics (clear + refetch + unread clear).
The feed shows each message as ONE styled line read the way the Chat page reads it
(2026-09-27): bold, italic, code, strike, links and quotes are styled by the Chat
page's own span painter (`widgets::row::append_formatted`) and their markers never
show; a fenced code block becomes inline code where it sat, list items keep their
bullet, and the line elides at the box edge with an ellipsis.
- Native: `src/gui/pages/hud.rs` (feed), `src/gui/pages/chat.rs` (`draw_ingame_chat`,
  `channel_display_label`, `one_line_formatted`), `src/lib.rs` (modal input guards
  keyed on `GuiState::in_world_modal_open`, Enter handler)

### Shared-World Co-presence (visible)
Auto-joins the relay's shared game world whenever in-world + connected (no launcher
step); HUD top-left shows "Shared world - <host>" + a live roster of other players
(entity-count, duplicate names NOT collapsed). The session survives menu round-trips
(net_sync keeps applying updates; the relay treats a duplicate game_join as a RESYNC
and re-sends the welcome + snapshot). Relay reaps ghost player entities on restart
(persisting their progress) so counts stay honest and rejoins work. Each other player's name floats over
their teal figure, the way the crew's do (v0.1421.0, `engine::net_route::nameplate_labels`: out to 40 m,
hidden behind walls like the crew's; the relay always sent the name, nothing drew it). In the shared world the host's
clock wins (v0.1424.0, operator decision): the relay's `game_time_sync` sets the game clock, its speed and its calendar
(24-hour days, v0.1427.0) while the
player is joined, crops keep their age across the jump (`time::REBASE_SLOT`), and the bed says the night can't be
slept away there. The shared world's clock runs in real time (1x) by default, like a new solo game (operator,
2026-10-04 evening: "For normal mode, especially for my MMO server, let's have everything be real time, not the 72x.
That way anyone joining isn't dealing with accelerated death."; it had shipped at 72x earlier that day with the admin
control he asked for: "let's do 72x but, make sure there's admin tools for me to adjust it from inside the app"):
the server setting `world_time_scale` (`server_settings`, 1 to 1,000, `relay::storage::default_world_time_scale`),
changed in Server Settings > ADMIN > Shared world clock (native
`src/gui/pages/world_clock_admin.rs`, web: the chat's Game Admin window), which says in words what the picked speed
means from the data (at 1x a day takes a real day and a lettuce its real 45 days; at 72x a day passes in 20 minutes
and a lettuce grows in about 15 hours). The relay applies it to the running world at
once and sends a `game_time_sync` carrying `time_scale` to every game (`handlers/server_settings_update.rs`
`set_world_clock`); a game runs at the host's speed between words (`time::HostClock`). Only the clock is scaled: the
crew walk and do their chores in real seconds. Each other player looks like themselves (v0.1430.0 and v0.1431.0, `crates/humanity-core/src/player_look.rs`): their
skin tone, hair colour and height travel in `game_join` (clamped by the relay and the client), and their figure's head
and a cap of hair wear them, sized by their height (`net_route::remote_figure_parts`); the body stays teal.
- Native: `src/lib.rs` (multiplayer block, roster mirror), `src/gui/pages/hud.rs`
- Server: `src/relay/handlers/msg_handlers.rs` (`handle_game_join` resync + 48-char
  name clamp + name stamp), `src/relay/handlers/game_state.rs` (ghost reap in
  `restore_from_db`)

### Server Join Surface (launcher + public counts)
The character-select launcher lists the server you are connected to (virtual row,
deduped against bookmarks; a bookmark of the live connection counts as connected) with
live `/api/server-info` details and a working "Enter World". `/api/server-info`
exposes `game_players` (avatars in-world, distinct from chat `users_online`) - the
public mirror of the in-world roster, shown as "In world" in the launcher pane. Since ship
homes increment 6 (2026-10-12) the connected server's card also asks the server where you live
on its ship (`game_home_request`) and shows your home there, or each kind of home with how many
are free and a Choose button (`game_choose_home`), with the note that a server starts you fresh
and keeps your home there on this computer; Enter on a server pairing plays that server's own
save. The WHERE column's new-home row is "A new home", offering "Choose where you live" while
your own home has no save yet.
- Native: `src/gui/pages/showroom.rs`, `src/gui/pages/where_you_live.rs` (`draw_server`, `draw_choice`), `src/engine/save_slot.rs` (`ask_where_you_live`, `choose_on_server_gui`, `enter_pairing_gui`)
- Server: `src/relay/api.rs` (`get_server_info`), `src/relay/handlers/home_plots.rs` (`handle_home`)

### Dev Tab (the developer tools, 2026-10-20)
One top-menu category, Dev, holding the developer tools: Bugs, Testing, Performance, Dev,
Planet Tuner, (2026-10-22) Claude and (2026-10-24) Journal, the play journal (all permanent: perpetual development). Since
navigation rung 2 (2026-11-03) they are the Dev row of the top menu instead of a side list: the
Dev button opens the developer's tools, Bugs and Testing are pages of their own, the rest the Dev
page's parts; Report a problem (the Bugs page) is in the pinned help panel too, for everyone.
It replaced the Platform tab, which
the operator called redundant on 2026-10-20: Platform's Calculator, Notes, Calendar and Browser
are HumanityOS tools on the Apps page, its Recovery is in Settings > Account.
- Native: `src/gui/pages/dev_tab.rs` (`SECTIONS`, `GuiPage::Dev`, page id "dev"); tests in
  `dev_tab_tests.rs` (the Dev row lists the six and nothing else, no side list; the top menu says Dev, never Platform)
- Web: `web/pages/dev.html` (Dev: the website's icons, files, shared pieces, colours, and Claude) under the same strip; the top menu's
  Dev tab opens it; `web/pages/platform.html` (removed) retired (removed from the live site by
  `scripts/sync-web-root.sh`)

### Dev > Claude: what Claude is doing (2026-10-22)
The Dev tab's Claude section, read-only: from this computer's own files, refreshed on background
threads only while it is on screen (files every 3 s, git every 10 s, the exe checks every minute,
GitHub every ten minutes), it shows every git worktree (the main checkout first, then the agents'
folders under `.claude/worktrees/`, newest commit first) with its branch, last commit subject and
time, uncommitted files and whether the agent holding it still runs; the agents' handoff notes
(`.claude/handoff/*.md` in the checkout and each worktree); the newest three journal decisions; the TIER 0 headings of PRIORITIES.md; Cargo.toml's version against the newest GitHub
release; whether the taskbar exe holds this tree's code (check-delivery's verdict, ported); the
share guard, the disk guard, the rigs' boot lock and the build slot (who compiles our crate now and
who waits for memory). A missing guard file reads as "not running",
never as an error. git runs with optional locks off, so the panel never holds an agent's index.
- Native: `src/gui/pages/dev_agents/` (`mod.rs` the panel and its jobs, `read.rs` the readers,
  `delivery.rs` the port of `scripts/check-delivery.js`, `tests.rs`); words in
  `data/i18n/en.json` under `dev_claude`; snapshot `just snapshot dev_claude`
- Web: the Claude tab of `web/pages/dev.html` (`web/pages/dev-claude.js`, tested by
  `scripts/tests/dev-claude-web.test.js`): GitHub's newest release and commit on main, TIER 0 from
  GitHub's copy, the journal the site serves; it names what only the desktop app can show

### Dev > Performance: each pie's legend a table beside its donut (2026-11-06, BUG-254)
Each pie's legend is a table measured first (the widest share, amount and name), each row reading
swatch, share, amount, name, so every number stands next to its own name whatever the names'
lengths; it sits beside its donut when the column has room, under it when not, and the page uses
two columns only when every pie fits beside its legend. At 2560x1440 the old legend right-aligned
the numbers against the whole column, where they read as the next pie's. Neighbouring wedges are
cut apart by a thin line, a legend row under the pointer lifts its wedge, and neighbouring rows of
a pie look different over the page (measured as the eye sees them: several theme tokens are near
twins, and orbit_line and constellation_line are too faint for a wedge).
- Native: `src/gui/widgets/pie.rs` (`Legend`, `donut`, the cuts in `paint_pie`),
  `data/performance/budget_systems.ron`; tests `src/gui/pages/performance_layout_tests.rs` (2560x1440
  and 1280x720) and `performance::tests::neighbouring_rows_differ_in_colour`; snapshots
  `performance`, `performance_wide`, `performance_narrow`

### Dev > Performance: the slow-frame record and one-off part timers (2026-10-31)
Beside each stage's average and its worst frame per 5 s window, the frame costs keep the last 32
slow frames: any frame whose work (`cpu.frame_total`) ran more than 4 ms over its running average,
with THAT frame's eight largest stages and spans (spans by their own CPU time where the platform
counts it). The worst-frame windows name each id's largest frame, which may be two different
frames for two ids; a spike is one frame, so its parts are what made it long. One-off jobs are
timed in parts so a spike names its cause: a home rebuild (`cpu.home_rebuild.*`, also a log line
"Homestead rebuilt: N rooms in X ms (...)"), a page screen's turns up to its first picture
(`cpu.screen_first.*`, and a `[Screens]` log line), and the save (`cpu.save.read`, `.extract`,
`.serialize`, `.disk`, `.write`). These are parts of stages already counted, never rows of their own.
- Native: `crates/humanity-core/src/frame_costs.rs` (`note_spike`, `spikes()`, `SPIKE_OVER_MS`, `SPIKES_KEPT`;
  `spikes` in `snapshot_json`, read by the dev MCP's `game_frame_costs`), the timers in
  `src/engine/home_meshes.rs` (`RebuildParts`), `src/gui/screen_surface.rs`
  (`note_first_turn`), `crates/humanity-systems/src/persistence.rs` and `src/save_load.rs`; test
  `a_slow_frame_is_kept_with_what_made_it_slow`; the survey that used them:
  `docs/design/sim-frame-cost.md`, "Survey 2"

### Cheats page: every cheat in one place (2026-12-11)
The operator, 2026-12-11: "Let's add a dedicated cheats button between dev and settings. That way we
can trim some of the stuff from dev that's mostly just cheats. Like teleportation, immortality, no
clipping, spawning items, whatever." The Cheats category sits between Dev and Settings in the top
menu (no row: its page is the whole category; desktop only, so the website's Menu page lists it
dimmed with "In the desktop app", opening /download). Its page holds the cheats switch
(`Theme::cheats_enabled`, its one control, moved from Settings > Animations; saved at the frame's end),
the play mode the cheats need with a button to Settings > Gameplay, and the cheats themselves, moved
out of the Dev page and the pages they were scattered over:
- Fly: fly mode as a switch, "no gravity, through walls" (the operator's no clipping; F9 in the world,
  the `fly_mode` binding), and its speed (1x to 1e9x; above x1k the homeship flies).
- Travel: teleport to the Sun, every planet and the Moon (arriving in orbit on the sunlit side), land
  on a surface (surface mode, the planet held still), Return home, and the F6 location bookmarks
  (teleport, delete, move to a category). Since 2026-12-18 (BUG-548) Return home is offered as soon
  as you leave the hull and always lands you aboard, riding the ship (at the pose saved when you left
  if that was aboard, else at the home's arrival point), and an F6 bookmark saved on or beside the
  ship keeps the ship's frame, so it brings you back beside the ship wherever its orbit has carried
  it. Out of the hull you stay in the ship's frame (`data/stations/home.ron` `local_frame`, about 50
  of the ship's radii), so a stop leaves the ship hanging where you left it. In a shared world, travel needs the Dev mode and steps you
  out of that world first; the page says so.
- Stock up: Stock all materials (was Crafting's "Dev: stock all materials"), Stock seeds and Grow all
  (were the Inventory Garden's "Dev:" buttons), Every skill to Master (was Profile's). Each says what it
  asked for; Stock seeds and Grow all are greyed with their own reason when there is nothing to stock
  for or nothing planted.
- Spawn creatures and people: the searchable list of every creatures.csv species, Spawn drops one
  ~2 m ahead (passive species keep the anchored livestock graze - no AIBehavior; hunt species spawn as
  predators; with "Spawn as an attacker" on, any species comes after you), Despawn all and the live count. Walk-up editor: look at any creature, press G - rename,
  health (0 = kill via the real Dead marker), Hostile toggle (maps to "predator", the behavior that
  actually hunts the player), size, tint, despawn; the AI is only touched if the toggle is actually
  flipped.
A cheat works in the Dev play mode (`Capability::Cheats`) with the switch on (`GuiState::cheats_active`);
otherwise every control stays in its place, greyed, opening to say why (`widgets::unavailable`).
Can't be hurt (immortality) is not built: harm reaches the player's health in several systems, so it
waits for one funnel (docs/design/cheats.md, section 5). The Dev page keeps the inspection tools
(Music, Simulation, Characters, Image) under the Dev play mode alone.
- Native: `src/gui/pages/cheats.rs` (`draw`, `unavailable_reason`, `draw_creature_editor`),
  `src/config.rs` (`Capability::Cheats`), `src/gui/mod.rs` (`cheats_active`, `pending_theme_save`),
  `src/engine/frame_bridges.rs` (teleport, surface, spawn, despawn consumers), `src/engine/frame_tail.rs`
  (the switch saved), `crates/humanity-systems/src/livestock.rs` (`spawn_creature_at`)
- Data: `data/gui/navigation.json` (the `cheats` category), `data/gui/theme.ron` (`nav_cat_cheats`,
  `cheats_enabled`), `data/keybinds.toml` (`fly_mode`), `data/i18n/en.json` (`cheats.*`)
- Tests: `src/gui/pages/cheats_click_tests.rs` (`the_cheats_are_greyed_until_dev_mode_and_the_switch_then_each_does_what_it_says`),
  `snapshot_cheats`, `src/gui/navigation_tests.rs`, `scripts/tests/navigation-web.test.js`
- Design: docs/design/cheats.md

### A server's books: the Money part of the Donate page, at /money (2026-12-22)
The operator: "I want people to be able to got to a single URL and see what's what." A server's owner writes down what running the server costs, what comes in and every payment, in Server Settings > ADMIN > The server's books (both apps), sees the page as others will, and publishes it as one object signed with their own key. Everyone reads it as the Money part of the Donate page: an ordinary month with one sentence comparing income and costs, then one bar for each company or way of giving that opens in steps (what is coming up, then every payment by month). Money that came in says what kind it is (tips, ad income, commission or other; `data/donate/income_kinds.json`, another kind with no code), with a plain sentence for each when the bar is open; the owner chooses it for every line of income. `/money` opens the page there, and `/money#<company>` at that bar. Only the owner can publish; a published line stays, and a correction is marked beside it; the reader's app checks the signature and the limits before drawing. A book about a coin is kept apart: its fees, purchases, sales, paid promotions and holdings never enter the server's totals, its note stands above its figures, and words that read as a promise are pointed out while it is written. It replaced the monthly funding figures of 2026-11-22. Not built: the CSV reader; the coin checker's facts in the coin's book. Design: docs/design/money-page.md.
- Shared: `crates/humanity-protocol/src/server_books.rs` (the shape, the limits, the sums, `refusal_after`), `server_books_edit.rs` (what each press of the editor does)
- Relay: `src/relay/storage/server_books.rs` (`put_server_books`; table `server_books`), `src/relay/server_books.rs` (`GET /api/server-books`), `POST /api/v2/objects`
- Native: `src/gui/server_books.rs` (asked for, checked, the owner's sealed copy, publishing), `src/gui/pages/money.rs` (the page), `src/gui/pages/server_settings/books.rs` (the editor)
- Web: `web/shared/server-books.js`, `web/shared/server-books-edit.js`, `web/shared/books-desk.js`, `web/shared/money-view.js` + `money-view.css`, `web/pages/donate.html`, `web/pages/server-settings-books.js`, `web/pages/money.html`, `docs/website/money.html`
- Data: `data/donate/income_kinds.json`, `data/i18n/en.json` (`books.*`, `books_admin.*`), `data/admin/ops_registry.json`, `scripts/tests/fixtures/server-books-v1.json`
- Tests: `server_books_tests.rs` (protocol and relay), `server_books_edit_tests.rs`, `src/gui/server_books_tests.rs`, `money_tests.rs`, `server_settings/books_tests.rs`, `snapshot_money`, scripts/tests/server-books-web.test.js, books-desk-web.test.js, money-web.test.js

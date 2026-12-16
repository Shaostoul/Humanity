# HumanityOS: Feature Status

> **STALE - READ FEATURES.md AND PRIORITIES.md FIRST (flagged 2026-09-20).** This
> file stopped at v0.684.0 and HEAD is past v0.1326, about 640 releases. It has
> ZERO coverage of the in-world screens ladder, the media player and seek, the
> readable web, the 23-room player home, or the frame-cost and cloud arcs - so it
> will tell you something is unbuilt that shipped months ago. `docs/FEATURES.md`
> is current to 2026-09-18 and `docs/PRIORITIES.md` to v0.1326.1; trust those.

> **Last updated:** 2026-07-04 | **Version:** v0.684.0 (vehicle-pipeline arc v0.677-0.684: kits deploy, factories world-spawn onto pad lanes, Summon self-drives; see FEATURES.md)  | previously: v0.637.0 - **PARTIAL RE-SYNC**, closed the
> single biggest known gap: the Construction/Home-Building arc (v0.437-0.637, walls,
> utilities, mothership superstructure) was entirely undocumented here and now has its
> own section below; the Game Engine table's registered-systems count and the Electrical
> / Solar / Plumbing / Atmosphere rows were corrected to match `tests/engine_wiring_lint.rs`.
> Other sections (Civilization Trust Layer, Marketplace, Wallet & Funding, Web Tools,
> Task Board, etc.) were NOT re-audited this pass and may still lag the binary; treat
> their older rows as "claimed built," not "re-verified 2026-06-30." Prior header
> context (still current as far as known): native voice v0.485-495 (pure-Rust
> capture/Opus/WebRTC, per-channel rooms, live audio web↔native, DSP, transmit modes,
> see the Communication table); website parity v0.469.1-3; inventory/garden UI overhaul
> v0.400-414; homes-as-profiles + aeroponic towers + seed economy v0.379-399.
>
> **⚠️ KNOWN GAPS (the strategic backlog lives in [ROADMAP.md](ROADMAP.md)):** multiplayer
> co-presence is WIRED (`NetSyncSystem` is instantiated in the client loop and avatar streaming is
> shipped); what remains is the two-human live-world proof on the VPS -- see
> [docs/design/first-playable.md](design/first-playable.md) +
> [characters-and-servers.md](design/characters-and-servers.md). RESOLVED 2026-06-16: desktop
> auto-update (v0.470.0 now signed) and the web a11y/i18n/glossary modules (now wired into every
> page, v0.471.0).
>
> This is a **feature inventory**, what is built, partial, or planned.
> Update this file every time features are added or status changes.
>
> **⚠️ This file is NOT the backlog.** The authoritative, strict-ranked "what gets
> worked on next" lives in **`docs/PRIORITIES.md`** (TIER 0 → TIER 4). If STATUS.md
> and PRIORITIES.md ever disagree, **PRIORITIES.md wins**, it is kept current every
> session; this file is a slower-moving inventory. See the "What's NOT done" section
> at the bottom for the gap list, which is a summary of PRIORITIES, not a replacement.

**Legend:** ✅ Built/working | ⚠️ Partial/needs work | ❌ Not yet built | 🔜 Next priority

> **Truthfulness rule:** A feature is ✅ only when its behaviour runs end-to-end.
> "Module exists and ticks" without behaviour is ⚠️, not ✅. A ✅ that is not actually
> verified end-to-end should be downgraded to ⚠️ (partial / unverified) rather than
> left as a false "done", lying to STATUS.md means future agents skip work that
> wasn't done. **Many ✅ rows below predate v0.132 and have not been re-verified
> against the current binary; treat older ✅ rows as "claimed built," not "audited."**

---

## Architecture & crypto reality check (read before trusting old rows)

Several rows further down were written before major migrations and are now
**factually wrong about HOW a feature works** (the feature exists, but the
described mechanism is stale). The current ground truth:

- **A Cargo workspace, one binary.** Since 2026-11-01 (the crate split,
  `docs/design/crate-split.md`) the root package `humanity-engine` (`src/`) and the crates
  cut out of it so far, `crates/humanity-core/` and `crates/humanity-protocol/` (rung 1) and
  `crates/humanity-ship/`, `crates/humanity-terrain/` and `crates/humanity-systems/` (rung 2,
  2026-11-02), compile into one `HumanityOS.exe`. The server/relay is `src/relay/`. Feature flags (`native`, `relay`,
  `wasm`) select what's built. The pre-v0.90 `server/` and `native/` directories **no longer
  exist**, and neither do the old `crates/` ones: today's `crates/` holds only the workspace's
  members. (See `CLAUDE.md`.)
- **Chat identity is Dilithium3 / ML-DSA-65, not Ed25519.** Since the post-quantum
  cutover (v0.262.x–v0.264.x), the chat identity = a Dilithium3 keypair derived
  from the BIP39 seed. Ed25519's **only** remaining roles are the seed source and
  the Solana wallet address. Old "Ed25519 identity" rows describe the pre-PQ world.
- **DM E2EE is pure Kyber768 / ML-KEM-768 → BLAKE3-KDF → AES-256-GCM, not ECDH.**
  The ECDH P-256 DM path was **deleted** (web v0.263.4, native v0.264.0). Any row
  or note below mentioning "ECDH P-256" for DMs is stale.
- **Native vault PBKDF2 is 600,000 iterations** (v0.277.0), matching web, not the
  100k "pending upgrade" some notes still claim.
- **Full crypto inventory:** `CLAUDE.md` → "Cryptography (canonical)" table is the
  authority. Read it before quoting any algorithm. Activation note: the PQ stack is
  shipped AND the attended Inc6 wipe ran (confirmed 2026-05-20), so PQ chat/DM is
  live, not merely "awaiting activation."

---

## Civilization Trust Layer (v0.98.0 – v0.109.0)

Strategic build executed across 7 phases. All server-side, all PQ-native, all
purely additive (existing chat untouched). See
`~/.claude/plans/okay-claude-here-s-a-floating-wozniak.md` for the full plan.

| Layer | Status | Release | Implementation |
|-------|--------|---------|----------------|
| **Post-quantum crypto core** | ✅ | v0.98.0 | ML-DSA-65 (Dilithium3) signing, ML-KEM-768 (Kyber768) KEM, Argon2id KDF, BLAKE3 hashing. `crates/humanity-protocol/src/pq_crypto.rs`, `kdf.rs`. 14 PQ + 7 KDF tests. |
| **Signed-object substrate** | ✅ | v0.98.0 | Generic `signed_objects` table backs every higher-level domain. Auto-indexes VCs, governance, AI status, recovery, disputes on insert. `src/relay/storage/signed_objects.rs`. `POST/GET/LIST/COUNT /api/v2/objects`. |
| **DID resolver** | ✅ | v0.100.0 | `did:hum:<base58(BLAKE3(pubkey)[..16])>`. Resolves to current Dilithium3 pubkey + first/last seen + activity count. `crates/humanity-protocol/src/did.rs`, `src/relay/storage/dids.rs`. `GET /api/v2/did/{did}`. |
| **Verifiable Credentials** | ✅ | v0.101.0 | 12 indexed schema types (vouch, verified_human, member, role, account_age, skill_endorsement, graduation, employment, controlled_by, juror, trust_score, ai_consent, attested_session, liveness). Issuer-auth-checked revocation, subject-auth-checked withdrawal. `src/relay/storage/credentials.rs`. `GET /api/v2/credentials`. |
| **Multi-layer trust score** | ✅ | v0.102.0 | 0..1 normalized total + 6 sub-scores (vcs, vouching_graph, activity_diversity, age, economic_stake, reputation). 5-min cache. Inputs always exposed (Accord transparency). The weights are constants in `trust_score.rs` (`W_VCS` and the rest); `data/identity/trust_weights.ron` exists but nothing reads it (checked 2026-12-11). `src/relay/storage/trust_score.rs`. `GET /api/v2/trust/{did}`. |
| **Governance** | ✅ | v0.103.0 | 9 proposal types in `data/governance/proposal_types.ron` (5 local, 4 civilization scope). Vote weight = trust score capped at 0.95 (Accord power-asymmetry mitigation). One vote per voter per proposal. AI agents excluded from voting. Deterministic tally. `src/relay/storage/governance.rs`. `GET /api/v2/proposals`. |
| **AI-as-citizen** | ✅ | v0.104.0 | Mandatory `subject_class_v1` (`human`/`ai_agent`/`institution`) and `controlled_by_v1` operator binding. AI silently excluded from governance voting per Accord. Same trust curve as humans (no flag discount). `src/relay/storage/ai_status.rs`. `GET /api/v2/ai-status/{did}`. |
| **Social key recovery** | ✅ | v0.105.0 + v0.109.0 | Shamir share storage (PR 1) + recovery_request_v1 / recovery_approval_v1 with guardian-auth flow (PR 2). Server stores opaque ciphertext only; reassembly is client-side. Auto-flips request status to "ready" when threshold met. `src/relay/storage/recovery.rs`. `GET /api/v2/recovery/setup/{holder_did}`. The client flow shipped in v0.1541.0: recovery through trusted people in Settings > Account and at /recovery (`src/gui/pages/settings/recovery.rs`). |
| **Federation v2** | ✅ | v0.107.0 + v0.108.0 | `SignedObjectGossip` RelayMessage federates ANY post-quantum object across servers (PR 1). Per-observer per-issuer continuous trust + dispute_v1 auto-discount + multi-hop gossip with cycle-breaking via dedup (PR 2). `src/relay/handlers/federation.rs`, `src/relay/storage/issuer_trust.rs`. |
| **Schema registry** | ✅ | v0.98.0+ | `data/identity/schemas.ron`, hot-reloadable, infinite-of-X compliant. 4 active substrate schemas, 22 reserved per-phase schemas. |
| **Documentation pages** | ✅ | v0.106.0 | `/`, `/onboarding`, `/download` web pages + native `main_menu.rs`/`onboarding.rs` updated to describe new architecture (PQ + DIDs + VCs + trust + governance + AI + recovery). |
| **Quest chains** | ✅ | v0.110.0 | `data/onboarding/quests.json` schema_version 2: 6 chains covering identity & trust, civic participation, interaction preferences. Teach the new layers by doing. |

### Core counts after Phase 0–5 + 8 + 3 + 4:

- 144 unit tests passing
- ~5000 LOC added across crypto/identity/credentials/trust/governance/recovery/federation
- 14 new REST endpoints under `/api/v2/`
- 0 changes to existing chat, all additive
- 13 production releases shipped this session

### Still in flight:

- ⚠️ Phase 6c liveness: schemas wired, no signaling integration yet
- ⚠️ Phase 6a Solana RPC: read-only balance proxy ships (v0.110.0); no transaction signing in relay (intentional, client-side per BIP39 path)
- ⚠️ Phase 6b STARK selective disclosure: scaffold + Merkle disclosure verifier wired (v0.111.0–v0.112.0); full STARK verifier circuit deferred
- ⚠️ Phase 7a Litestream replication: ops doc shipped (v0.110.0), VPS deployment is operator action
- ⚠️ Phase 7b LoRa mesh: serial driver landed (v0.112.0), real radio integration deferred
- ✅ PQ-native chat: **SHIPPED** in the v0.262.x–v0.264.x cutover (this "still pending" note is obsolete). Chat identity = Dilithium3, DM = pure Kyber768, ECDH removed, KAT-locked web↔native↔relay. See the crypto reality-check at the top + `CLAUDE.md`.

---

## Releases v0.110.0 – v0.121.3

| Version | Theme | Highlights |
|---------|-------|------------|
| v0.110.0 | Solana RPC + Liveness + Litestream + FEATURES sync | Balance proxy, liveness schema docs, Litestream ops guide |
| v0.111.0 | STARK ZK scaffold + LoRa stub + PQ JS bridge | Pieces in place for selective disclosure + mesh radios |
| v0.112.0 | Final TODO closeout | Merkle disclosure verifier, LoRa serial driver, JS PQ crypto |
| v0.113.0 | Universal Button widget | Single source of truth for every button (`src/gui/widgets/button.rs`) |
| v0.114.0 | Tab/nav buttons converge on Button + theme color editor | In-app theme editing |
| v0.115.0 | Page audit | Filled governance/identity/recovery gap, modal cleanup |
| v0.116.0 | Storage architecture doc + content sweep + multi-AI coordination + items/toxicology DB | Coordination layer for multiple AI agents working in parallel |
| v0.116.1 | Items refactor + 1B-item performance section | Items hold pure ingredient lists; toxicology derived from ingredients sidecar |
| v0.117.0 | Commit `src/relay/storage/issuer_trust.rs` (was untracked, breaking CI) | Fix CI breakage from un-staged file |
| v0.117.1 | Cargo.toml drift fix | Local 0.116.5 vs git tag v0.117.0 |
| v0.118.0 | Agent dashboard (`/agents`) + AI usage tracker (`/ai-usage`) + orchestrator continuity | Multi-AI coordination tooling lands |
| v0.119.0 | Server-signed announcements channel | Agent overrides + external triggers |
| v0.120.0 | Wire 5 missing pages into native escape-menu nav | Reduce dual-UI parity gap |
| v0.121.0 | 21/21 scopes audited + native onboarding styling fix + native AI Usage form | Full agent-coordination audit pass |
| v0.121.2 | README rewrite | Current architecture, accessible language |
| v0.121.3 | Worker agent expands items-game scope | 500-item milestone hit |
| v0.131.0 | AI Perception API, headless gameplay for AI agents | `game_perceive`/`game_interact`/`game_query_inventory`/`game_query_entity` WebSocket messages; ship layout loading; spatial queries. AI experiences the game world as JSON instead of pixels. (`docs/ai/onboarding.md` §"Playing the Game"; `docs/design/ai_interface.md` §5 Game Participation) |
| v0.131.1 | Version sync after `just build-game` | No code changes, version-string-only patch |
| v0.132.0 | Perception API bug fix, typed RON deserialization | Caught via new unit tests: `room_type: bridge` (unquoted RON enum identifier) was parsing as `Value::Unit` not String, so all room equipment lists came up empty. Now uses typed `ShipDef` from `crates/humanity-ship/src/layout.rs`. 6 new GameWorld tests prevent regression. |

See `git log --oneline` for the per-commit detail; the rows above call out
the user-facing theme.

---

## Architecture (v0.90.0)

| Feature | Status | Details |
|---------|--------|---------|
| Unified binary | ✅ | One workspace, one binary, `HumanityOS.exe`: the root package at `src/` and the crates the crate split cut out of it, `crates/humanity-core/` and `crates/humanity-protocol/` (rung 1, 2026-11-01), `crates/humanity-ship/`, `crates/humanity-terrain/` and `crates/humanity-systems/` (rung 2, 2026-11-02); former `server/`/`native/`/`crates/` folded in (v0.90.0). Server relay = `src/relay/` |
| Headless mode | ✅ | `HumanityOS --headless` for server-only. Releases carry the server for 64-bit Linux on x86-64 and, since 2026-11-28, arm64 (`HumanityOS-relay-linux-x64`, `-arm64`; an Arm VPS or a Raspberry Pi 3/4/5 or Zero 2 W on Raspberry Pi OS (64-bit)), each built on its own kind of runner with the relay test battery run there; the fetchers pick by `uname -m` and refuse a 32-bit system in words. Needs glibc 2.35+, 512 MB (1 GB comfortable), about 4 GB of disk for a full node (`docs/admin/SELF-HOSTING.md`, Requirements and the Raspberry Pi section) |
| Default build | ✅ | Includes relay + renderer + game. Feature flags: `native`, `relay`, `wasm` |
| The crate split | 🟡 | Ten crates decided (operator, 2026-10-30, `docs/design/crate-split.md`); rung 0 (no reference points up the plan), rung 1 (the workspace, core and protocol cut out) and rung 2 (ship, terrain and systems cut out) done, rungs 3 and 4 planned. The 17 unused crates of before v0.90 stay deleted |
| Config location | ✅ | `%APPDATA%/HumanityOS/` (stable across exe versions) |
| Versioned exe archives | ✅ | `v{version}_HumanityOS.exe` in repo root, auto-purge keeps last 5 |
| Version bump | ✅ | Only a release moves the version (the release skill, `just release`) since 2026-12-15; `scripts/tests/release-door.test.js` fails on any other bump |
| Auto git tagging | ✅ | `just _commit` auto-tags releases (v0.90.5) |
| GitHub auto-publish | ✅ | Releases auto-publish on tag push via CI (v0.90.5) |
| Cross-platform build | ✅ | Replaced dirs:: crate with std::env::var for portability (v0.90.6) |
| Worktree hygiene | ✅ | `just clean-worktrees` prevents AI context rot (v0.90.2) |
| Launcher scripts | ✅ | Taskbar pinning support |

---

## Communication

Mostly **built and working**; the two voice-parity rows flagged ⚠️/❌ below are the open items.

| Feature | Status | Details |
|---------|--------|---------|
| WebSocket relay | ✅ | relay.rs ~5800 LOC, message routing, Fibonacci rate limiting, Dilithium3 identify (proof-of-possession nonce challenge, v0.274.0) |
| Channels | ✅ | Create, switch, ordering, read-only, invite codes, auto-lockdown |
| Direct messages | ✅ | E2E encrypted, **pure Kyber768/ML-KEM-768 → BLAKE3-KDF → AES-256-GCM** dual-seal (web v0.263.0, native v0.264.0; ECDH P-256 deleted), @mentions, notifications. KAT-locked web↔native |
| Threaded replies | ✅ | Thread view panel, reply indicators, reply count tracking |
| Message editing | ✅ | Server-side edit history, client UI |
| Pins | ✅ | Server-side + client UI, per-channel |
| Emoji reactions | ✅ | Persistent storage; web draws OpenMoji pictures from our own server (2026-11-20, docs/design/emoji.md); the desktop and phone apps draw the same pictures in messages, reactions and, since 2026-12-05, text boxes as you type |
| Markdown rendering | ✅ | Collapsible quotes, code blocks |
| Message search | ✅ | FTS5 full-text search with LIKE fallback |
| WebRTC voice calls (web) | ✅ | 1-on-1 audio, group voice rooms, TURN server |
| **Native voice (desktop client)** | ✅ | **Built end-to-end (arc v0.485-495), all pure-Rust (no C toolchain).** Mic CAPTURE (`cpal` WASAPI, accepts any device format i16/u16/f32 + any sample rate via a streaming linear resampler to/from 48 kHz) → DSP → **Opus** encode (`unsafe-libopus`) over a `rtrb` ring; **WebRTC transport** (`str0m` bidirectional Opus MEDIA m-line on the existing per-peer `Rtc`, strictly opt-in so the P2P data mesh is unchanged); receive path decodes each peer's Opus per-peer and mixes for playback. `src/net/voice.rs` (`run_voice_session`), `src/net/webrtc.rs`, `src/lib.rs`. |
| Native per-channel voice rooms | ✅ | The voice room **IS the text channel**, keyed by the channel's own string id (relay validates the channel's `voice_enabled` flag - no separate voice_channels table; `VoiceChannelData.id` is now `String`). Native JOIN registers with the relay (`{type:voice_room, action:join, room_id}`) so you appear in the channel roster; WebRTC signaling rides the web's `voice_room_signal` protocol (newcomer-offers / incumbents-wait glare rule). **Interoperable with the web client - audible both ways** (v0.491-495). Relay: `src/relay/handlers/{msg_handlers.rs,broadcast.rs}`. |
| Native voice DSP + transmit modes | ✅ | Mic gain 0-200% (clip-protected); noise FILTER modes Off / Light (85 Hz biquad high-pass + noise gate) / Noise suppression (RNNoise via pure-Rust `nnnoiseless`); TRANSMIT modes Open mic / Push-to-talk / Voice-activated / Push-to-mute (bindable push key via raw winit input so PTT works in-game, + VAD threshold). Defaults: RNNoise + Push-to-talk on CapsLock. Persisted to `AppConfig` (`VoiceFilterMode` + `VoiceTransmitMode`). Mic-test loopback with toggle / animated RGB border / live level meter / device selectors. UI in `src/gui/pages/settings.rs` `draw_audio_content`. (v0.485-490) |
| Native per-peer voice controls | ⚠️ | Per-peer volume/mute/squelch UI not yet built on native (mirror of `web/chat/chat-voice-modal.js`); audio works, the per-peer control panel is the remaining UI debt. |
| Web transmit-mode UI | ❌ | The web client has NO transmit-mode UI yet (gain / filter / PTT-VAD selectors are native-only) - web parity debt. |
| Video calls (web) | ✅ | Camera selection, PiP overlay, gallery view |
| Screen sharing (web) | ✅ | Concurrent camera+screen layers, draggable PiP |
| Streaming system (web) | ✅ | Streamer dashboard, WebRTC relay, scenes/presets |
| Voice join/leave sounds | ✅ | Audio cues when users enter/leave voice channels (v0.35.1) |
| Role badges in sidebar | ✅ | Visual role indicators next to usernames in member lists (v0.35.1) |

---

## Identity & Security

| Feature | Status | Details |
|---------|--------|---------|
| Dilithium3 chat identity | ✅ | ML-DSA-65 keypair derived from BIP39 seed = the chat identity (PQ cutover v0.262.x–v0.264.x). Sign/verify on chat messages + relay-auth endpoints. Ed25519 retained only as seed source + Solana wallet |
| Key rotation | ⚠️ | Dual-signed-certificate design existed for Ed25519; the relay `key_rotation` route/handler was **removed** in the PQ trim (v0.265.0). Re-verify before claiming an end-to-end rotation flow |
| BIP39 recovery phrase | ✅ | 24-word backup & restore (single seed derives Ed25519 + Dilithium3 + Kyber768) |
| Encrypted backup (web) | ✅ | AES-256-GCM + PBKDF2-SHA256, 600k iterations |
| Encrypted vault (native) | ✅ | AES-256-GCM + PBKDF2-SHA256, **600k iterations** (v0.277.0, was 100k); legacy vaults auto-re-encrypt on next unlock |
| Auto-unlock (native) | ✅ | 3 modes: AlwaysPrompt / OS-keychain / KeychainPin (v0.278.0) |
| Device management | ✅ | List, label, revoke devices; QR code linking |
| Vault sync | ✅ | Encrypted cross-device sync, auto-lock, timestamp freshness |
| Restore from recovery phrase | ✅ | "Restore from recovery phrase" button on login screen (v0.25.0) |
| Security hardening | ✅ | Error boundary, pagination guards, env validation, automated DB backups (v0.35.0) |

---

## Push Notifications

| Feature | Status | Details |
|---------|--------|---------|
| VAPID keys | ✅ | Server-side key pair configured |
| Service worker push handler | ✅ | Receives and displays push events |
| Subscription management | ✅ | Save, get, remove subscriptions |
| DM and @mention triggers | ✅ | Offline-only delivery to prevent duplicates |
| Stale subscription cleanup | ✅ | Auto-removes expired/invalid subscriptions |
| Notification preferences | ✅ | Per-user DM/mention/task/DND settings, server-side storage (v0.31.0); pushes honour them (2026-10-30) |
| Desktop notifications | ✅ rungs 1-2 | OS notices + sound for DMs and mentions, one rule on both apps, Mute server / room / everything, Settings > Notifications full set (2026-10-30, `docs/design/notifications.md`); rung 2 (2026-10-31): the in-app list, more kinds, conversation mutes, room levels, quiet-hours exceptions, the tray icon with its Mute menu, closing into the tray, a click on a notice opening its conversation, the in-world banner and the taskbar flash. Task, call and game-event kinds are rung 3 |
| Notification actions | ✅ | Reply and mark-read buttons on push notifications (v0.31.0) |

---

## Task Board

| Feature | Status | Details |
|---------|--------|---------|
| Kanban board | ✅ | Create, edit, move, delete tasks |
| Real-time updates | ✅ | WebSocket sync across clients |
| Task comments | ✅ | REST API + WebSocket + detail drawer UI |
| REST API endpoints | ✅ | GET/POST /api/tasks, PATCH/DELETE /api/tasks/{id}, comments |
| Fibonacci scope system | ✅ | Civilization-scale task scoping |
| Projects system | ✅ | Project CRUD, color/icon picker, task filtering by project (v0.25.0) |

---

## Marketplace

| Feature | Status | Details |
|---------|--------|---------|
| CRUD operations | ✅ | Create, read, update, delete listings |
| WebSocket real-time sync | ✅ | Live updates across clients |
| REST API | ✅ | GET/POST /api/listings, FTS5 search via ?q= parameter |
| Role-based access | ✅ | Verified+ users can create listings |
| Category filtering | ✅ | Search, sort, filter by category |
| Create/edit/delete modals | ✅ | Full UI for listing management |
| Image support | ✅ | Upload (drag-and-drop), carousel gallery, thumbnails (v0.25.0) |
| Full-text search | ✅ | FTS5 MATCH + LIKE fallback (v0.25.0) |
| Seller profiles | ✅ | Clickable seller names, profile modal with listings and ratings (v0.25.0) |
| Ratings and reviews | ✅ | Star ratings, review form, sort options, aggregate display (v0.25.0) |
| Buyer-seller messaging | ✅ | listing_messages table, WebSocket send/history (v0.31.0) |
| P2P trading with escrow | ✅ | Peer-to-peer trade system with escrow protection (v0.40.0) |

---

## Wallet & Funding

| Feature | Status | Details |
|---------|--------|---------|
| Solana wallet | ✅ | Balance, send, receive -- Ed25519 identity IS the Solana address (v0.25.0) |
| Token swaps | ✅ | Jupiter API integration, slippage settings, price impact warnings (v0.25.0) |
| Staking | ✅ | Validator picker, stake/unstake flows (v0.25.0) |
| NFT support | ✅ | Detection, Metaplex metadata, grid display with detail modals (v0.25.0) |
| Donation page | ✅ | The two ways to give (Sponsor-a-Can, tax-deductible; Patreon, not; 2026-10-04), direct links, dynamic multi-crypto address cards, funding goal (no progress bar: nothing tracks "raised"), FAQ; native and web read the same data files (v0.25.0, enhanced v0.73.0) |
| Server funding config | ✅ | data/server-config.json with flexible addresses array supporting unlimited networks (v0.25.0, enhanced v0.73.0) |
| Wallet settings | ✅ | Network selection, custom RPC URL, nav balance toggle (v0.25.0) |
| Wallet on profile | ✅ | Solana address and balance shown on profile cards (v0.25.0) |
| Wallet guide | ✅ | 9-section beginner guide: wallet basics, send, receive, buy, sell, swap, backup, glossary (v0.73.0) |
| Admin donation addresses | ✅ | Add/edit/remove/reorder donation addresses in native settings, dynamic rendering in web+native (v0.73.0) |

---

## Game Engine

| Feature | Status | Details |
|---------|--------|---------|
| Rust/wgpu renderer | ✅ | PBR-lite pipeline, depth buffer, mesh/material system |
| Dual-target compilation | ⚠️ | Native (winit) only today. A `wasm` feature remains in Cargo.toml, but nothing builds or ships a WASM target (checked 2026-12-11); the website is plain HTML/JS, not the engine. The plan: `docs/design/engine-wasm.md`. |
| Three-mode camera | ✅ | First-person, third-person, orbit with smooth transitions (v0.26.0) |
| Platform abstraction | ✅ | `crates/humanity-core/src/platform/`: what differs by platform (the Windows registry, autostart, the phone's device facts, key wrapping, the Android Java calls). The old native/WASM logging and timing helpers were removed in the KISS pass (checked 2026-12-11). |
| WGSL shaders | ✅ | 73 WGSL files under `assets/shaders/` (planets, PBR, procedural materials, particles, bloom); 37 are loaded by code and 36 by none (counted 2026-12-11). Which are live, by loader, and how the megashader is organised: `docs/design/materials-and-pipelines.md`. |
| Game data files | ✅ | ~215 data files across CSV/TOML/RON/JSON (run `just data-counts` for live figures) |
| Gardening activity | ✅ | Playable 2D canvas farming (6 crops, save/load) |
| Data loading (AssetManager) | ✅ | load_csv/toml/ron/json, FileWatcher, HotReloadCoordinator (v0.28.0) |
| ECS system runner | ✅ | System trait, SystemRunner, 20 game components, per-frame tick (v0.29.0) |
| Icosphere planet terrain | ✅ | Icosahedron subdivision, PlanetDef (RON), LOD levels, PlanetRenderer (v0.30.0) |
| Voxel asteroid system | ✅ | Sparse octree, greedy meshing, ore veins (C/S/M-type), mining (v0.31.0) |
| Rapier3d physics | ⚠️ | Set up (`crates/humanity-core/src/physics/`, v0.31.0) but dormant: the world is never stepped. Collision that runs is geometric (`crates/humanity-ship/src/wall_collision.rs`). See `docs/design/physics-and-collision.md` (checked 2026-12-11). |
| Player controller | ✅ | Registered + ticks; WASD look/move works (camera-driven). NOTE: the ECS physics path (gravity/jump/ground via a `PhysicsBody`) is inert, `physics_world` is never inserted into the DataStore and the player entity has no `PhysicsBody`. |
| Interaction system | ✅ | Raycast from camera, find interactables within range (v0.31.0) |
| Day/night cycle | ✅ | GameTime with seasons, sun direction/color (v0.31.0) |
| Inventory system | ✅ | ItemStack slots, add/remove/transfer (v0.31.0) |
| Crafting system | ✅ | Recipe matching from recipes.csv (v0.31.0) |
| Farming / gardening loop | ✅ | `FarmingSystem` registered + ticking: growth (game_time + water/health) **plus the full loop (v0.331.0)**, Plant a seed (Plant button → spawn CropInstance), Water, Harvest a mature crop → produce into inventory → despawn. Garden panel on the inventory page + a "Dev: grow all" affordance. Proven by `farming::gardening_tests`. **#4b** (first listed in gameplay-loops.md; current status in activities.md): data-driven `harvest_item` column (every plant resolves a produce item (all 164, enforced by every_shipped_plant_resolves_a_harvest_item since the 2026-07-31 fleet batches)), soil/irrigation entities, 3D crop placement/visuals. |
| InputState | ✅ | Cross-system input sharing (v0.31.0) |
| Ship interior system | ✅ | ShipDef/DeckDef/RoomDef from RON, room mesh generation, BFS pathfinding (v0.33.0) |
| AI behavior system | ⚠️ | `AISystem` (state machines) **registered** since v0.761 (`src/engine/sim_boot.rs`): predators hunt prey, the player included, and their bites ride the damage events. But no hostile creature spawns with the shipped data (wolves left the wild spawns in v0.1025.1), so in play it is quiet; `docs/design/creatures-and-combat.md` (checked 2026-12-11). The relay drives ambient NPC wander separately, server-side. |
| Vehicle/mech system | ✅ | `VehicleSystem` REGISTERED (v0.677, economy Phase 2): kit deploy, factory pad spawn (via CraftingSystem), Summon + self-drive routes all tick; the enter/exit/mech arms stay dormant until Stage 3 take-over wiring. |
| Ecology simulation | ⚠️ | `EcologySystem` implemented but **NOT registered**, never ticks. See `tests/engine_wiring_lint.rs::DEFERRED_SYSTEMS`. |
| Quest system | ✅ | **Registered + ticking since v0.342.0** (this row predated that; see the detailed "Quests" row further down). The relay still runs its separate authoritative chain for MMO, native-vs-relay reconciliation is the #8c-tail. |
| GLTF model loading | ✅ | Load .glb models via gltf crate, mesh caching in AssetManager (v0.34.0); skins, every skinned primitive and animations since 2026-11-08 (`src/assets/skin.rs`) |
| Character animation | ✅ (rungs 0, 1 and 2) | 2026-11-08, `docs/design/character-animation.md`: every humanoid a skinned, animated body (player in third person, other players, crew, showroom, dev crowd); compute skinning near, vertex-shader skinning middle; VRM 1.0 role standard with role maps (MakeHuman and SOMA 30 written), retargeting by role, idle/turn/walk/jog/sprint state machine (`crates/humanity-animation`). Since 2026-11-09 the real bodies: MakeHuman (CC0) female and male, converted by `scripts/gen-makehuman-body.js`, with shape targets the look height drives on the GPU and a skeleton that follows; Quaternius (CC0) clips retargeted by role; the Realistic (1.4 / 4 m/s) and Simplified (5 / 9.5 m/s) walking pace in Settings. The body sliders (2026-11-09): build, proportions and ancestry on the character page, each a row of the body file, carried to other players in the look, the height holding still and the skeleton following; crew of varied shape. Rung 2a (2026-11-09): feet on the world (two-bone leg IK on each person's reshaped skeleton, the pelvis offset, the foot turned to slopes, foot locking, stair footsteps onto tread middles; aboard the footing, on a planet the drawn terrain with map beds and pads), crouch (C) and jump through the graph, the stance over the network, Settings > Gameplay > Animation, height in metres on the character page, the foot probe. The look (2026-11-09, section 16): each near person's own mesh built when their look changes (shape and 248 face and body detail sliders, versioned, obeying the reuse switch), MakeHuman's clothes, shoes, hats, hair, brows and lashes fitted to it with the body hidden under them, soles measured with the shoes on, textured cloth and two-pass card hair with Karis's shading, the look over the network when Done is pressed (one clamping reader, at most once every 10 s, viewers only), Crouch: Hold or Toggle. Rung 2b (2026-11-10, section 17): interactions anchored to things as data (data/characters/interactions.ron rows that machines, structure types and opening styles name: sit on the chair, the couch and the bed's edge with motion warping onto THIS seat, lie in the bed, climb the ladder with hands and feet on its rungs, hands on a workbench, a hand on an opening swing door), E sits and lies the player (the capsule held, a movement key gets up), two-bone arm IK with a grip library blended per finger, two grip sockets for held things, look-at, true first person (the head folded away, the camera riding the head; Settings: Show my body in first person, Reduce motion), the pitch and the act over the network through one clamping reader, the interaction probe. Rung 3 (motion matching) and on: planned |
| Embeddable AI (talking characters, the helper, the computer voice) | 🟡 (rungs 1 and 2: the door, the catalog and downloads, llama.cpp and Granite 4.0 1B) | 2026-11-09, `docs/design/embeddable-ai.md` and `docs/reference/findings/2026-11-09-model-runtime.md`: optional, never required; no model and no runtime in the app; each a download chosen in Settings > AI, run by one separate AI engine program (llama.cpp, audio.cpp with only Pocket TTS, tract) over pipes with no network; starting set Ministral 3 3B, Granite 4.0 1B, Gemma 4 E2B/E4B, Pocket TTS. Characters keep their written lines without it. Rung 1 built 2026-11-09: the protocol crate, the engine program (its own workspace; `--fake` only), the app's client (pipes, a job object with a memory cap and kill on close, below-normal priority, idle stop, crash fallback, two failures stop restarts), Settings > AI ("No AI is installed", Your computer, each later choice's needs), Dev > AI, `tests/no_ai_in_app_lint.rs`. Rung 2 built 2026-11-09: llama.cpp in the engine (CPU, the `llama` feature, portable kernels), the compiled-in catalog (`data/ai/catalog.ron`, `just ai-catalog`, checked in preflight), Settings > AI downloads (size, source and licence before anything downloads; progress, resume, every file checked, parts joined and checked whole; Remove and Remove all AI), Dev > AI asking the installed Granite; the `assets-ai-1` files prepared for the top-level session to upload. Rung 3 next: talking characters |
| Instanced rendering | ✅ | GPU instancing through the slot-1 instance stream (grass strands). The v0.34.0 `InstanceBatch` / `render_instanced` path had no callers and was deleted 2026-09-27 |
| Scene target + present pass | ✅ | HDR scene target increments 1 and 2 (2026-09-27): the scene draws into `renderer/scene_target.rs`'s target and one present pass copies it to the display, bit-exact while the formats match. Increments 3 to 6 (Rgba16Float, one dither, linear radiance) in `docs/design/hdr-scene-target.md` |
| Global error boundary | ✅ | window.onerror + unhandledrejection, toast UI instead of white screen (v0.35.0) |
| Env var validation | ✅ | Fail-fast startup, clear messages for missing/invalid config (v0.35.0) |
| Automated DB backup | ✅ | SQLite backup every 6 hours, keep last 5, tokio background task (v0.35.0) |
| Weather system | ✅ | `WeatherSystem` **registered + ticking** (v0.337.0): 7 conditions, season-driven temperature, smooth transitions; exports `Weather` to the DataStore (Mutex). Real consumer: the survival layer uses its temperature as the **exposed-environment ambient temp** (winter/storms → faster hypothermia outside); the weather HUD bridge reads it. (Renderer/sky visual consumer still pending.) |
| Day/night sky renderer | ✅ | Procedural sky with stars, sun, moon, atmospheric scattering (v0.40.0) |
| Audio system | ✅ | kira crate, SFX (v0.39.0; spatial one-shots exist as `AudioManager::play_spatial` but no gameplay code calls them yet, checked 2026-12-11; sounds wired v0.960). **Music: composed live** (2026-11-06, `crates/humanity-music`, rungs 1 to 3 of `docs/design/music.md` plus genres (lo-fi and, since 2026-11-12, electro swing at 128 bpm) and the first rung of danger and action), the ship's hum, Settings > Music; the free instrument library (core set and twelve packs, the whole of VSCO 2, VCSL, the Karoryfer drums and guitars and the FreePats piano among them since 2026-11-13, Settings > Audio > Instruments, `src/instrument_packs/`) plays through the score by part, synthesis the fallback; menus, ducking and the website are later rungs |
| Multiplayer networking | ✅ | WebSocket client, ECS state sync, server authority (v0.39.0) |
| Construction system (ECS) | ⚠️ | `ConstructionSystem` is registered (2026-07-01, `src/engine/sim_boot.rs`) but ticks as a no-op because nothing calls `queue_build()`; `PlacementSystem` is not registered (both checked 2026-12-11). This is likely permanent now rather than pending: home building (walls, doors, zones, rail, utilities) shipped v0.463-0.637 on a completely separate, bespoke `HomeStructure` RON model + dedicated in-app editor instead of these two ECS systems. See "Construction/Build Editor" further down for the real, shipping system, and `tests/engine_wiring_lint.rs::DEFERRED_SYSTEMS`. |
| Skills progression | ✅ | **Skills rung 1 (2026-11-14):** the approved base set, 90 skills in 11 families with six named stages and no cap (`data/skills/`, docs/design/skills.md section 10 for what is built and the later rungs); every live verb trains its skill (`data/skills/practice.json`), weighed by difficulty and quality; the Skills page in both apps shows each stage in words with its "I can" list. **Rung 2 (2026-11-15):** practice quality, variety (the same task repeated loses value over an in-game day and recovers) and help (the Library guide for your stage, a crew teacher two stages above within reach), per Settings > Gameplay > Skill learning (`data/skills/practice_quality.json`, `data/skills/guides.json`); the Skills page says why each practice gave what it gave. Before it: `SkillSystem` **registered + ticking** (v0.340.0): `SkillRegistry` loads `data/skills/skills.csv` (then 20 skills, exponential `level^1.5` curve); `PlayerSkills` on the player; XP earned from actions via a shared `xp_grants` channel, **craft → the recipe's skill** (scaled by skill_level), **harvest → farming**, **mine-deliver → mining**; level-ups apply live. recipes.csv `skill_required` was reconciled to canonical skill ids (a non-canonical vocabulary would have silently no-op'd every craft XP) + locked by a drift lint (`skills::skill_tests::every_recipe_skill_is_a_real_skill`). Live levels + XP render in the profile **Skills** panel. **#8b tech-unlock ✅ (v0.341.0):** skills GATE crafting, `CraftingSystem` authoritatively rejects a craft when the crafter is under the recipe's `skill_level`; the crafting page shows "Requires {skill} Lv N (you: Lv M)" + locks the button; a **Dev: max skills** button preserves the 100%-unlocked testing posture. (v0.342.0 fixed a fresh-player deadlock: skill_level 0/1 recipes are the free starter tier; gating begins at level 2.) |
| Quests | ✅ | `QuestSystem` **registered + ticking** (v0.342.0): `QuestRegistry::from_ron_dir` loads `data/quests/*.ron`; the player auto-accepts the **Getting Started** chain. Gather objectives check live inventory; Craft/Harvest advance via a shared `quest_events` channel the action systems push to on completion; completion grants item rewards + **auto-accepts prerequisite-chained** quests. A profile **Quests** panel shows active steps + completed. (The older tutorial/farming/construction chains load but use Build objectives needing the deferred ConstructionSystem.) The relay runs a separate authoritative quest chain for MMO, native-vs-relay reconciliation is the #8c-tail. |
| Mod support framework | ⚠️ | Built (`crates/humanity-core/src/mods/`, v0.40.0: manifest, load order, data override) but never wired: nothing calls `ModLoader` (checked 2026-12-11). Modding today means editing `data/` in place. See `docs/design/mods.md`. |
| Heightmap terrain | ✅ | Procedural terrain generation with 16 biome types (v0.42.0) |
| Hydrological system | ⚠️ | `HydrologySystem` implemented but **NOT registered**, never ticks; operates on WaterBody entities not yet spawned. See `tests/engine_wiring_lint.rs::DEFERRED_SYSTEMS`. |
| Atmospheric system | ✅ | `AtmosphereSystem` **registered + ticking** (v0.617): a sealed home air space, occupancy + a powered air recycler, cut the power and O2 falls (power → air → Vitals). No longer in `tests/engine_wiring_lint.rs::DEFERRED_SYSTEMS` (corrected 2026-06-30, was stale since v0.617). |
| Plumbing system | ✅ | `PlumbingSystem` **registered + ticking** (v0.608): the live home water sim coupled to power, cisterns store, powered pumps/purifiers fill them, fixtures draw, per pipe island; cutting power stops the water. Operates on `WaterTank`/`WaterProducer`/`WaterConsumer`/`PlumbingCircuit` entities. No longer in `DEFERRED_SYSTEMS` (corrected 2026-06-30, was stale since v0.608). |
| Disaster system | ⚠️ | `DisasterSystem` implemented but **NOT registered**, never ticks; spawn is manual + operates on Disaster entities not yet spawned. See `tests/engine_wiring_lint.rs::DEFERRED_SYSTEMS`. |
| World persistence | ✅ | Save/load game world state, entities, terrain (v0.42.0) |
| Data-driven tools | ✅ | tools.rs loads from data/tools/catalog.json, not hardcoded (v0.90.7) |
| Data-driven sounds | ✅ | sounds.rs loads from data/sounds.toml, not hardcoded (v0.90.7) |
| Chat tint colors in theme | ✅ | Moved from hardcoded to theme.ron (v0.90.7) |
| Server config externalized | ✅ | Constants moved to data/server-config.json (v0.90.7) |
| 12 scaffolded system modules | ⚠️ | `aging`, `astronomy`, `creative_arts`, `docking`, `fire`, `genetics`, `geology`, `governance` (system, not the trust-layer governance), `oceanography`, `offline`, `transportation`, `waste`, implemented but **NOT registered, so they never tick**; with ecology, hydrology and disasters above they are the 15 of `DEFERRED_SYSTEMS`. Checked 2026-12-11: `manufacturing` has been registered since 2026-07-01 (a no-op until something spawns a production facility), `medical` was deleted 2026-10-12 (illnesses and wounds are status effects) and `hvac` no longer exists. The registered list with reasons: `docs/design/ecs-and-systems.md`. `plumbing` moved OUT of this list 2026-06-30 (registered since v0.608, see above). Deferred with reasons in `tests/engine_wiring_lint.rs::DEFERRED_SYSTEMS`. |
| ⚠️ SYSTEMS-TABLE ACCURACY (updated 2026-06-30, was 2026-05-29) | ⚠️ | **Checked 2026-12-11:** 24 systems are registered in `src/engine/sim_boot.rs` (they were in `src/lib.rs` until 2026-11-15) and 15 are deferred; the counts below are the 2026-06-30 record, and `docs/design/ecs-and-systems.md` lists each in tick order. Many ✅ rows above mean "implemented in code," NOT "registered + running." As of v0.637.0, `tests/engine_wiring_lint.rs::DEFERRED_SYSTEMS` confirms 17 systems actually tick (as of v0.677: +Vehicle): the original 12 (Time, PlayerController, Interaction, Farming, Inventory, ContainerCompatibility, Crafting, Food, Drone, Weather, Skill, Quest) **plus 4 added since the v0.437-0.628 home-power/utility-wiring arc**: Electrical, Solar, Plumbing (v0.608), Atmosphere (v0.617). The rest (ecology, hydrology, disasters, AI, construction + the 15 remaining scaffolds) compile but are unregistered, they never run. Separately, home construction/building itself (walls, zones, rail, utilities) does NOT run through `ConstructionSystem`/`PlacementSystem` at all, it ships on its own bespoke `HomeStructure` RON model + a dedicated in-app editor (v0.463-0.637), which is why those two ECS systems remain deferred despite construction being one of the most active, most-shipped feature areas in the project. **`tests/engine_wiring_lint.rs` is the authoritative registered-vs-deferred list** (build fails if a system is neither). |
| Electrical + Solar system | ✅ | `ElectricalSystem` + `SolarSystem` **registered + ticking** (in `src/engine/sim_boot.rs` since 2026-11-15; the live home power sim, v0.437-0.606): machines are live ECS power entities (generators/consumers/batteries) that load-shed by priority and charge/discharge with the solar day/night swing. No longer in `DEFERRED_SYSTEMS` (corrected 2026-06-30, this row was stale). |
| Psychology system | ❌ | Removed: `crates/humanity-systems/src/psychology.rs` (deleted) was deleted in the v0.674.0 dead-code sweep (it was partial and never registered). Needs live as side state, not an ECS component (checked 2026-12-11). |
| Nutrition / food system | ✅ | `FoodSystem` **registered + ticking** (v0.330.0): Eat → satiation/hydration from `food_system.ron` nutrition profiles, raw food rolls `raw_consumption_risk`→`food_poisoning`, full meal→`well_fed`; hunger/thirst decay → `hungry`/`thirsty` conditions → starvation/dehydration health drain; timed effects expire; plus the original spoilage. `Vitals`+`StatusEffects` ECS components; `StatusEffectRegistry` (status_effects.csv) keeps durations/mods in data. Inventory page shows vitals bars + effect chips. **#3b (v0.334.0):** SPEED modifiers now mechanically applied, the camera scales movement by the player's active effects (`well_nourished` +10% from a good meal, `thirsty`/`flu` −20%); `stamina_regen` + `vision_range` mods still pending (need a stamina system / renderer wiring). **#7a (v0.335.0):** `Vitals.energy` drains while awake → `fatigued` (−15% speed) below 25% → a **Rest** button refills it. **#7b (v0.336.0):** oxygen + body-temperature are environment-coupled, an `EnvironmentContext` from player-position-vs-homestead-AABB drives oxygen drain (hypoxia → suffocation) + body-temp drift (hypothermia / heat exhaustion) when exposed to vacuum/cold, with Health loss; re-entering recovers. Hunger is now tangible (speed) too. **#7c (v0.338.0):** sanitation, organic `waste` accrues → `unsanitary` debuff → **Compost** → `fertilizer_0` → a **Fertilize** crop action boosts growth (closes food→waste→compost→soil→food). Survival baseline = satiation + hydration + energy + oxygen + temperature + waste/sanitation (all 5 listed needs live). See `docs/design/activities.md` (the 2026-05-30 loop map, `gameplay-loops.md`, is a record). |
| Drone↔asteroid mining | ✅ | `DroneSystem` **registered + ticking** (v0.332.0): commission a drone for an ore → Outbound→Mining→Returning state machine → delivers mined ore to the player; an asteroid mined empty is deleted. `AsteroidBody` (finite multi-ore) + `Drone` ECS components; Mining panel on the inventory page. Proven by `mining::drone_tests`. **#5b** (first listed in gameplay-loops.md; current status in activities.md): server-authoritative MMO asteroids + swarm/abandoned-deletion, 3D voxel asteroid visuals + drone flight, nickel/platinum refine recipes. |
| Emissive materials | ✅ | PBR shader emissive support (params.w = emissive_strength) (v0.90.0) |
| 12 procedural materials | ✅ | Glass, ice, water, leather, crystal, rust, moss, lava + original brick, metal, wood, concrete (v0.90.0) |
| Particle system | ✅ | particles.rs + particles_gpu.rs, drawn by `particles.wgsl` (PLURAL; `particle.wgsl` is unused). `particles.ron` defines 15 emitters, but only leaf_drift, dive_bubbles, space_dust, rain, snow and the weather-event emitters (dust, sparks) are ever spawned. Fire, smoke and explosion are definitions nothing spawns. Checked against the code 2026-09-25. |
| Bloom post-process | ⚠️ | bloom.rs + bloom.wgsl built and allocated, but nothing calls `BloomPass::apply` (call site removed; `bloom_intensity` 0.0), so no bloom is drawn (v0.90.0, checked 2026-09-25) |
| Sun direction uniform | ✅ | Data-driven sun direction as shader uniform, not hardcoded (v0.90.8) |
| Planet registry | ✅ | Unified celestial body management for renderer and terrain (v0.90.8) |
| Pulleys (block and tackle) | ⚠️ | Rung 1 of 6 built 2026-11-13: the model and configurator (`humanity_systems::pulley`), the rows (`data/pulleys/pulleys.ron`), the Calculator's Pulleys mode with a schematic, the block geometry and collision generator. Planned: web mirror, the gear in the world, lifting through carry, failure (docs/design/pulleys.md, section 8) |

---

## Construction / Home-Building System (v0.437 to v0.637)

**Added 2026-06-30, this entire arc was previously undocumented here** (STATUS.md's
last full pass predated it; ROADMAP.md's "The simulation" section and FEATURES.md are
the other places this is tracked). This does NOT run through the ECS
`ConstructionSystem`/`PlacementSystem` rows above, those are a separate, still-deferred
approach that building superseded. What actually shipped and works:

| Feature | Status | Details |
|---------|--------|---------|
| In-app construction editor | ✅ | Build the homestead from inside the app: top-down plan, 3D astral camera + room grab, a three-column editor, doors/windows as placed objects (v0.463-471). |
| Construction editor v2 rebuild | ✅ | A fixed outer box + freely-placed interior walls (rooms emerge by flood-fill), data-driven wall materials/thickness/layers, mitred corners, animated doors/windows + locks + control panels, per-home lights, a unified object browser, move/duplicate gizmos, undo/redo, a CAD dimension overlay, a construction console (AI act surface) + live JSON introspection (AI read surface) (v0.532-0.603). |
| Structural pieces | ✅ | Data-driven stairs, ramps, ladders, elevators, teleporters, train rail, decks, and roads as a curved node graph, walkable in first person (v0.583-0.592). |
| Home power sim | ✅ | Runs on the registered `ElectricalSystem`/`SolarSystem` (see Game Engine table above), not a construction-specific system: machines are live ECS power entities, load-shed by priority, charge/discharge with the solar swing (v0.437-0.606). |
| Utility wiring | ✅ | Power, water, air, and data travel through rated cables/pipes with real AWG/ampacity/voltage-drop physics; machines declare IN/OUT ports rendered as real port-node gizmos with viewport drag-to-connect; a live water/plumbing sim runs on the registered `PlumbingSystem` (v0.604-0.628). |
| Mothership superstructure | ⚠️ | Zones (a labelled bounded volume, the macro analogue of a room) and a multi-stop rail node graph with animated cars both shipped (M1, M2/M2b, v0.629-0.637). Paused 2026-06-29 pending an operator decision on the zone-editor architecture, a civic mall design (M3), and multi-home grid tiers (S3); see ROADMAP.md "Right now". |

This is the single most active development area in the project's recent history
(v0.455-0.637) and, until this edit, was the largest gap between this document and the
actual binary.

---

## Ship homes: where you live aboard (docs/design/ship-homes-and-logistics.md)

**Added 2026-10-12, at ship homes increment 6.** Increments 1 to 5b (plots on one ship
frame, the relay handing out plots, the relay's world as the ship, moving aboard, building
only on your own plot, household permits) are recorded in the design doc's section 7, each
with an "as built" note or a build plan of its own, and in FEATURES.md; they are not
repeated here. Increment 6's Wave 0 and Wave 1 shipped in v0.1490.0; Wave 2 (one save per
world, the picker) merged after it on 2026-10-12. Its in-game proof, `just verify-starts`,
is not built yet.

| Feature | Status | Details |
|---------|--------|---------|
| Starts as data | ✅ | `data/homes/starts.ron` through `crates/humanity-ship/src/starts.rs`, read by the relay and the game alike: Cabin and Homestead offered (the Homestead the default), Apartment shown greyed until there is an apartment block. Each row names its design, plot kind, households (the old Family/Solo choice, now per start), kit, storage, opening quest, own air and homestead world content. |
| The Cabin and Cabin Block A | ✅ | One private room, 3.15 x 2.5 m (7.54 m2 inside its walls, England's single bedroom), `data/homes/shipped/cabin.ron`, furnished by `data/machines/cabin.ron`. Sixteen cabin plots (c1 to c16) on a glass-roofed hall east of First Street, with one shared washroom (no fixtures yet). The single bed and the serving counter are plain boxes until real models are exported. |
| Mess halls that serve | ✅ | E at a serving counter: Take a meal and Fill your bottles. On a server the meal is the server's, a line in your fleet ledger; away from one it comes from the ship's stores on this computer, one a meal time, counted in the save. A second mess hall, the South Commons, keeps every home within five minutes' walk of a meal; the Commons has a recreation room. `src/engine/mess_hall.rs`, `crates/humanity-systems/src/ship_meals.rs`, `src/gui/pages/hud.rs`, `data/machines/ship.ron`. |
| The relay gives the kind of home asked for | ✅ | `game_join` may carry `start`; a plot already held is always kept. `game_home_request` and `game_choose_home` answer with `game_home`: your own home there and how many of each kind are free, never who lives where. A guest is told which kinds are free. `src/relay/handlers/game_state.rs`, `src/relay/handlers/home_plots.rs`, `src/relay/storage/plots.rs`. |
| One save per world | ✅ | Your own home is `saves/offline_home.json`; each server keeps a save for you on this computer (`saves/servers/`), made fresh from the start you choose there, carrying only your name, look and outfit (the operator's rule of 2026-10-04). The home on a server is the shipped design on your plot; a cabin breathes the ship's air and has none of the homestead's herd, wilds or garden. An erased account's server save is set aside, never deleted. `src/engine/save_slot.rs`, `src/save_load.rs`, `crates/humanity-systems/src/persistence.rs`. Merged after v0.1490.0. |
| Choose where you live | ✅ | Settings > Gameplay "Where you live" (replaced Home Design; the household is the save's), the Home page's line, Characters (Play): "A new home" while your own home has no save yet, and the connected server's card with Choose (`src/gui/pages/where_you_live.rs`, `src/gui/pages/showroom.rs`). The website's chat mirrors the server card ("Where you live" in the command palette, `web/chat/chat-home.js`). The picker half merged after v0.1490.0. |
| The Cabin's opening | ✅ | "Settling In" (`gs_first_steps_cabin`): vitals, the mess hall, a meal, the recreation room, home. Places of a new kind, the nearest mess hall or recreation room (`NearestVolume`, `crates/humanity-systems/src/quests/mod.rs`). |
| The in-game proof | ❌ | `just verify-starts` (one game and one scripted walker: a Cabin chosen on the server, arriving fresh, a meal at the counter, home again) is planned, not built. The walker and the game's dev verbs it will drive exist. |
| Moving house | ❌ | Not built: one choice per server; an admin's release frees a home. Planned with shipments (increment 9). |

---

## Server & Infrastructure

| Feature | Status | Details |
|---------|--------|---------|
| Rust/axum/tokio server | ✅ | Production-ready relay, now part of unified binary |
| SQLite via rusqlite | ✅ | relay.db at /opt/Humanity/data/ on VPS |
| REST API | ✅ | 30+ endpoints (messages, tasks, projects, listings, reviews, members, etc.) |
| Federation Phase 1+2 | ✅ | Server registry, discovery, S2S WebSocket |
| Signed profile replication | ✅ | Working since v0.1490.0 (BUG-191, 2026-10-12). The copy of a profile that other servers keep is signed by the person's own app when the server asks, and holds only what anyone may see (fields kept for friends blank; every field blank, a withdrawal, when unlisted). The server checks and keeps it in `signed_profiles` and sends `profile_gossip` to every linked server; a receiver holds it to the save's limits, keeps it only when newer, and passes on its own accounts' copies; each side sends its accounts' copies when a link comes up. Your own erase withdraws it on linked servers; an admin's erase cannot. `crates/humanity-protocol/src/profile_copy.rs`, `src/relay/handlers/profile.rs`, `src/relay/handlers/federation.rs`, desktop `src/gui/pages/own_profile.rs`, web `web/shared/profile-copy.js` + `web/chat/chat-profile.js`. The table and the gossip existed since v0.27.0, but until 2026-10-12 no app signed a copy and every linked server refused unsigned ones, so this row's earlier ✅ was wrong. |
| Federated message persistence | ✅ | Messages persisted with origin_server tag, survive restarts (v0.27.0) |
| Profile lookup API | ✅ | GET /api/profile/{key} for public key lookup (v0.27.0). Since v0.1490.0 it answers not found for a withdrawn copy and for a key whose account here is unlisted here, and leaves out the fields a local account keeps for friends. It is the only reader of copies from other servers: no app shows one yet. |
| GitHub webhook | ✅ | Deploy bot announces in chat |
| Admin system | ✅ | Roles, verify, lockdown, wipe, garbage collection |
| Server→Services toggles | ✅ | Soft feature gate + allowlisted OS-daemon (coturn/transmission) start/stop from Server Settings, no SSH (v0.262.16) |
| nginx + VPS pipeline | ✅ | Push to main triggers build + deploy |
| Server membership | ✅ | Auto-join on identify, member roster, paginated search (v0.25.0) |
| Server-info endpoint | ✅ | Description, owner_key, funding, member_count (v0.25.0) |
| Server game state authority | ✅ | Authoritative server for game state validation (v0.40.0) |
| Admin analytics dashboard | ✅ | Server metrics, user activity, system health monitoring (v0.40.0) |
| ~~Guild system~~ | ❌ | **Retired into Organisations (2026-11-15).** Built v0.41.0; its member list sat in the clear on one server, so the pages, routes and tables were removed and `/guilds` redirects to `/orgs` (docs/design/organisations.md, "Decided") |
| Organisations | ✅ | Rung 1 (2026-11-14): members, roles, invitations, the directory, the signed record of changes, both apps, logs on members' devices only. Rung 2 (2026-11-15): every change delivered to the members as sealed-sender v2 DMs, held until what it follows arrives, checkpoints void backdated changes, handing the organisation on (docs/design/organisations.md section 8b). Rung 3b (2026-12-14): my own events between my own devices in both apps, sealed notes to myself, the calendar out of the website's old device Sync. Rung 3w (2026-12-10): the website's organisation engine shared (`web/shared/org-engine.js`), so the Calendar and Chat pages can keep, sign and send through it; any tab signs, the tab holding the lock sends. Rung 3c (2026-12-10): the fold learns `event` (needs calendar.edit) and `announce` (needs announce.post) in both apps, a field over its limit refused as over_limit, and Settings shows the changes used of the 10,000 cap. Rung 3d (2026-12-10): organisations' events in the one Calendar of both apps (ticks per calendar kept with my own events, read-only without calendar.edit, an organiser adds, edits and calls one off, signed and sent to every member; a Coming up card on the organisation's page opens that day; the event rules one set in `humanity_protocol::calendar`). Rung 3e (2026-12-13): answers, Going, Maybe or Can't go per occurrence on the event card of both apps, a light `rsvp` item in the sealed note taken only from members and my own key, counted and named as the directory allows, riding on a newcomer's pass note for coming events. Rung 3g (2026-12-14): the organisation's chat and announcements in the one Chat of both apps, a Groups row per organisation with an unread dot, lines a light `say` item sealed to every member and kept one record per line, the announcement tick and strip, the `org_line` and `org_news` notices, Latest announcement on the organisation page. The rest of rungs 3 to 9 planned |
| Reputation system | ✅ | Points, levels, leaderboard for community standing (v0.41.0) |
| Unified binary deploy | ✅ | systemd service uses `HumanityOS --headless`, relay.db at /opt/Humanity/data/ (v0.90.0) |

---

## Developer Tooling

| Feature | Status | Details |
|---------|--------|---------|
| Headless UI snapshots | ✅ | `src/gui/ui_snapshots.rs` renders native egui pages to PNGs via offscreen `egui-wgpu` + `wgpu` (no extra dependency; `egui_kittest` was rejected due to an accesskit / egui-winit 0.31.1 incompatibility). Output in `tests/snapshots/`, so the native UI can be reviewed without launching the app. (v0.485-495 arc tooling, no app/runtime change.) |
| `just verify` recipe | ✅ | Both feature builds (native + relay) + lib tests + lints in one command. |
| `just lints` recipe | ✅ | Runs the 4 `src/gui` file-scanner lints via standalone `rustc` (Windows-PDB-safe - dodges the `LNK1318` bin-link limit). |
| `just snapshots` recipe | ✅ | Renders the native UI PNGs (drives `ui_snapshots.rs`). |
| `just preflight` recipe | ✅ | Untracked source check + doc-link check + `just verify`. |

> **Deploy note (voice):** every release restarts the live relay (clears in-memory
> `voice_rooms` + drops all client WS) and the web force-reloads on the
> `server_version` change (the `app.js` peer_list handler). Frequent deploys break
> active voice/testing. No production users yet (voice coordination is over Discord),
> so full deploys are fine - but **batch them**. Graceful relay restart (so deploys
> don't drop voice) is a tracked TODO.

---

## Navigation & UX

| Feature | Status | Details |
|---------|--------|---------|
| shell.js hub navigation | ✅ | Injected on every page, 20+ nav links |
| Standalone pages | ✅ | 20+ pages (tasks, maps, wallet, donate, settings, etc.) |
| Mobile navigation | ✅ | Touch drawer menus |
| Light/dark theme | ✅ | Toggle in shell, persisted |
| PWA support | ✅ | Manifest + service worker |
| Keyboard shortcuts | ✅ | Global shortcuts via shell.js |
| Onboarding tour | ✅ | 8-step guided walkthrough for new users (v0.25.0) |
| Real/Sim context toggle | ✅ | Global mode switch between real-life tools and simulation (v0.38.1) |
| Color-coded nav groups | ✅ | Red (identity), green (context-sensitive), blue (system) nav groups (v0.37.2) |
| Localization | ✅ | 5 language translations (v0.40.0) |
| Accessibility | ✅ | High contrast, colorblind modes, reduced motion support (v0.40.0) |

---

## Native Desktop Client

| Feature | Status | Details |
|---------|--------|---------|
| Standalone Rust binary | ✅ | egui + wgpu, DX12 on Windows, unified binary with relay (v0.90.0) |
| egui GUI system | ✅ | Immediate-mode UI with theme.ron, reusable widgets (v0.36.0) |
| Settings page | ✅ | Theme, display, controls, security (key unlock button) (v0.36.0, v0.89.0) |
| Inventory page | ✅ | Item management UI (v0.36.0) |
| Chat page (3-panel) | ✅ | DMs (red), Groups (green cards), Servers (blue), message feed, input bar (v0.89.0) |
| HUD page | ✅ | Health, status, interaction prompts (v0.36.0) |
| Hot-reloadable theme | ✅ | theme.ron for colors, spacing, fonts; live reload (v0.36.0) |
| Deferred 3D loading | ✅ | Chat loads instantly; 3D world loads on Enter World (v0.89.0) |
| Zero-friction startup | ✅ | No passphrase prompt, no main menu; returning users go straight to chat (v0.89.0) |
| Config persistence | ✅ | config.json at %APPDATA%/HumanityOS/; panel widths, collapse state, server URL, key encryption (v0.89.0, v0.90.0) |
| 13 universal widgets | ✅ | badge, detail_row, search_bar, sidebar_nav, category_filter, stat_card, button, data_table, icons, item_list, modal, row, toolbar (v0.90.1) |
| 6 new theme colors | ✅ | bg_panel, bg_sidebar, bg_sidebar_dark, badge styling (v0.90.1) |
| Compact theme values | ✅ | All spacing/sizes halved for visual density (v0.90.3) |
| 35+ theme variables | ✅ | Editable in Settings > Widgets section (v0.90.3) |
| Slider widget | ✅ | Blue-green-red gradient + animated RGB knob (v0.90.1) |
| DMs/Groups cog menus | ✅ | Settings cog menus on DMs/Groups headers (v0.90.1) |
| Server header cog | ✅ | Cog replaces X disconnect button (v0.90.1) |
| All 27 pages refactored | ✅ | Every page uses theme + universal widgets consistently (v0.90.1) |
| ~~ECDH P-256 DM encryption~~ | ❌ | **Removed (v0.264.0).** Native DM now uses pure Kyber768/ML-KEM-768 (`src/net/dm_pq.rs`), byte-identical to web. The ECDH path and its Settings import UI were deleted in the PQ cutover |
| PQ DM (native) | ✅ | Kyber768 dual-seal `{v:1,r,s}` envelope via `src/net/dm_pq.rs`; recipient key deterministic from seed; KAT-locked with web (v0.264.0) |
| The base service (`HumanityOS --background`) | 🟡 rung 0, rung 1 pieces 1a to 1e and 1f step 1 (2026-12-15 and 16; 1f step 2 parked on a branch) | One exe, two programs: the base service (light, no world, no 3D) and the game (`--play`) beside it. A plain launch hands the game to it (1a); while it runs it alone writes `config.json` (1b) and holds the one unlocked copy of the identity (1c); with Stay connected on it keeps the person's servers connected while no game runs, woken only by what arrives, and shows their notices, a click opening the Chat window on the conversation (1d). Its tray icon (Play, Open Chat, Lock, Mute everything, Quit) replaced the game's, whose close button now quits it; "Keep HumanityOS running in the background" keeps it beside the clock (1e, steps 1 and 2); "When I sign in to this computer" chooses nothing, the background or open (step 3); a crashed game leaves the tray offering to start it again, its crash log, and after two in a row the simplest settings and Report this crash (step 4); the game is titled Project Universe (step 5); `just verify-tray` holds all of it, two crashes included (step 6). Next: the game without the key (1f), calls (1g). `docs/design/base-service.md`, section 8 |

> **Note:** Source code lives in `src/` at the repo root (unified binary). `native/` and `server/` directories no longer exist. Binary output is `target/release/HumanityOS.exe`.

---

## Web Tools & Utilities

| Feature | Status | Details |
|---------|--------|---------|
| Civilization dashboard | ✅ | Macro community/infrastructure view with live API data (v0.39.0) |
| File browser/editor | ✅ | Browse, view, and edit files with built-in viewers (v0.39.0) |
| Tools catalog | ✅ | 37 open-source apps across 11 categories, data-driven from catalog.json (v0.39.0, v0.90.7) |
| Calculator | ✅ | Basic, scientific, and unit converter modes (v0.39.0) |
| Calendar/planner | ✅ | Event creation, scheduling (v0.39.0). Since 2026-12-10 (organisations rung 3a): my own events on one record both apps share (`humanity_protocol::calendar`, `web/shared/calendar-event.js`), with place, repeat (until a day) and a reminder choice, edit and delete on both apps, kept per identity sealed (desktop `calendar/<name>.mine`, website the Tasks store); since rung 3b (2026-12-14) each change goes to my other devices, desktop or website, as a sealed note to myself (`[[hum:cal:v1]]`, the tasks' way), the ticks, reminder choices and what rang staying on each device, and the chat's old device Sync no longer carries the calendar. Since rung 3d (2026-12-10) the events of every organisation I belong to show beside mine, each calendar ticked to show or hide, organisers changing them from the Calendar; since rung 3e (2026-12-13) each member answers an organisation's event Going, Maybe or Can't go on its card, which counts and names the answers; since rung 3f (2026-12-14) reminders ring on the device, my own events' and those of an organisation's I answered Going or Maybe to, once each (the desktop once a minute, tray included; the website from an open Chat tab), no server told |
| Notes/journal | ✅ | Markdown preview, encrypted notes, daily log (v0.39.0) |
| Resources page | ✅ | 45 curated real-world resource links across categories (v0.39.0) |
| Glossary system | ✅ | 150+ terms with definitions, searchable overlay (v0.41.0) |
| Projects page | ✅ | Project Universe timeline (Dec 2017 ICU through Jan 2026 rename) (v0.90.0) |

---

## Local-First Storage

| Feature | Status | Details |
|---------|--------|---------|
| OS-standard data dir | ✅ | `%APPDATA%\HumanityOS\` with identity, saves, settings, cache, backups |
| Save slots | ✅ | One save per world (ship homes increment 6, 2026-10-12, merged after v0.1490.0): your own home is `saves/offline_home.json`, and each server you play on keeps its own save for you at `saves/servers/<server hash>-<identity>.json` (no address in the file name), made fresh from the start you choose there; only your name, look and outfit cross between them. Which one is live follows the pairing you made in Characters (Play) (`src/engine/save_slot.rs`). A save carries the backpack, skills, credits, quests, body, vehicles, crops, builds, asteroids, drone, machine levels, the start, household, plot aboard and the mess hall meter (`crates/humanity-systems/src/persistence.rs` `WorldSave`, applied by `src/save_load.rs` `apply_onto_running_world`). Each is snapshotted in `backups/saves/` (Settings > Data > Save snapshots). The older note here, that only inventory and skills persisted (v0.381), was long out of date. |
| Auto-rotating backups | ✅ | Keeps last 5 timestamped snapshots |
| USB drive detection | ✅ | Detects removable drives for export/import |
| Tiered sync config | ✅ | Configurable sync levels |
| Data management UI | ✅ | In-app (native Files/Data surfaces); the standalone web/pages/data.html was retired in the 2026-07-05 trim |

---

## Game Data

| Feature | Status | Details |
|---------|--------|---------|
| Chemistry database | ✅ | 118 elements, 59 alloys, 132 compounds, 35 gases, 52 toxins (v0.42.0) |
| Solar system database | ✅ | 70+ celestial bodies with orbital and physical data (v0.42.0) |
| Materials database | ✅ | 125 materials with properties (v0.42.0; 26 added 2026-12-08) |
| Components database | ✅ | 102 components for crafting/construction (v0.42.0) |
| Items and recipes | ✅ | ~1,530 items, ~393 recipes (`just data-counts`) |
| Plants database | ✅ | 164 plants with growth stages and requirements |
| Creatures database | ✅ | 99 creatures with behaviors and stats |
| Spells database | ✅ | 149 spells across multiple schools of magic (v0.90.0) |
| Structures database | ✅ | 163 structures for construction (v0.90.0) |
| Status effects | ✅ | 88 status effects (buffs, debuffs, conditions) (v0.90.0; 10 added 2026-12-08) |
| Enchantments | ✅ | 91 enchantments for equipment, tagged magic or tech (2026-12-08) |
| Trade goods | ✅ | 185 items with balanced pricing (v0.90.0) |
| Factions | ✅ | Faction definitions with relations and territories (v0.90.0) |
| Biomes | ✅ | Biome definitions with flora/fauna/climate (v0.90.0) |
| Tech tree | ✅ | Technology progression tree (v0.90.0) |
| NPCs | ✅ | NPC definitions with dialogue triggers (v0.90.0) |
| Dialogues | ✅ | Dialogue trees with branching choices (v0.90.0) |
| Particles | ✅ | 12 particle emitter definitions for effects (v0.90.0) |
| Sounds | ✅ | Sound configuration (sounds.toml) (v0.90.0) |
| Offline behaviors | ✅ | Autonomous agent presets for off-screen NPCs (v0.90.0) |
| Simulation systems | ✅ | electrical, plumbing, hvac, transportation, fire, docking RON files (v0.90.0) |
| Real-world systems | ✅ | governance, psychology, medical, food_system, economy, creative_arts, aging_fitness RON files (v0.90.0) |
| Science systems | ✅ | geology, oceanography, astronomy_tools, genetics, manufacturing, waste_management RON files (v0.90.0) |
| Data schemas | ✅ | 22 TOML schemas documenting all data formats (v0.90.0) |
| Platform brand SVGs | ✅ | Steam, Epic, GOG, PlayStation, Xbox icons (v0.41.0) |
| ~215 total data files | ✅ | thousands of entries across CSV/TOML/RON/JSON (`just data-counts`) |

---

## What to Build Next

**This section is a pointer, not a plan.** The authoritative ranked backlog is
**`docs/PRIORITIES.md`**, read it for the current top item and full ordering.
The summary below reflects PRIORITIES as of 2026-07-10; if it has drifted from
PRIORITIES.md, trust PRIORITIES.md.

- **The pivot (operator, 2026-07-08): VALIDATION + REAL CO-PRESENCE, not more
  breadth.** Get a second real human into the shared world and prove what
  exists holds up when a person touches it. The near-term bar is playable
  multiplayer on the VPS.
- **Active cadence:** unified chat (in-game panel shipped; view modes next),
  shared-world co-presence (mechanism live end-to-end; two-client proof is the
  open item), and the operator field-report loop (play, report, fix, ship -
  the corridor rework, uncapped lights, real constellations, save safety, dev
  travel, and the gameplay Settings section all came from it).
- **Queued:** corridor mouth door panels, NPC walk-up interaction, the big
  star-catalog ladder (binary format, ATHYG 2.5M, Gaia glow bake),
  Dev/Creative/Normal mode system, federation activation (built, fail-closed;
  live between united-humanity.us and public.guide since October 2026), mobile clients, P2P groups phases 3-5.
- **Standing mandates:** ELI5 accessibility (tooltips, onboarding,
  localization, WCAG audit) and the long horizon (LoRa mesh, STARK selective
  disclosure, deeper simulation, AI-agent governance enforcement).

---

## What's NOT done (corrective summary)

> **The previous version of this file claimed "0 missing" across every category.
> That was wrong and dangerously misleading**, it contradicted the live backlog.
> HumanityOS has a large amount of built infrastructure AND a large amount of
> remaining work. The honest high-level picture:

**Known partial / unverified (not "done"):**
- Native **voice is BUILT** (arc v0.485-495): the native client has a real WebRTC
  stack now (`str0m` Opus media), captures + plays live audio, joins per-channel
  voice rooms, and is audible to/from the web client. Remaining native voice tail
  is UI/infra only: per-peer volume/mute/squelch panel, a web transmit-mode UI
  (web parity debt), a two-`str0m` CI test harness, and graceful relay restart.
  Native **video, screen-share, and streaming are still missing** (web-only) -
  no native capture/transport for those yet. (PRIORITIES TIER 2 #2, #4, #6.)
- Native **trade UI** page exists but trade events aren't dispatched (TIER 2 #7).
- **Federation** is fail-closed (a server federates only with peers its admin trusts) and live
  between the operator's two servers, united-humanity.us and public.guide, since October 2026
  (corrected 2026-12-11: this line used to say "dormant"). An admin UI to add, trust and
  remove peers DOES exist now: native Server Settings has had one since v0.722,
  and the website's Server settings page gained the same controls on 2026-09-06 via
  POST /api/admin/federation, since 2026-11-21 the registry's federation.* actions through
  POST /api/admin/actions/run (the older route was deleted; the /server-* slash commands remain).
  What is still true: only two nodes have ever federated, both the operator's
  own, so the path has never been exercised by a third party (TIER 2 #5).
- **Bloom post-process** scaffolding built, render-loop integration unverified.
- **16+ scaffolded game systems** (aging, astronomy, fire, genetics, geology,
  hvac, manufacturing, medical, plumbing, transportation, waste, etc.) tick but
  have no real behaviour; **electrical** and **psychology** are partial. (These
  were flipped ✅→⚠️ in the v0.122 truthfulness pass; the "Game Engine" rows below
  still over-count them as built.)
- **Most ops/config is CLI/SSH-only** (alerts, backups, fail2ban, relay control,
  secrets), violates the GUI-first mandate; tracked as debt in
  `docs/design/in-app-ops.md` (TIER 2 #3).
- Many ✅ rows below predate v0.132 and have **not been re-verified** against the
  current binary.

**Known missing / not built:**
- An iOS app (iPhones use the website; the reason, Apple's paid program: docs/user/rights/laws_that_limit_this_software.md). The Android app is built and in testing (2026-12-01: its APK is on each release; docs/FEATURES.md, android/README.md).
- Device mesh (system-info reporting, designate-backup, restore, LAN sync), TIER 2 #6.
- Federated Library (files/software/web catalog), TIER 2 #7.
- P2P groups phases 3–5 (true P2P transport + relay-independence + serverless
  discovery), TIER 2 #8.
- The entire TIER 3 accessibility layer (tooltips, onboarding flow polish,
  expanded localization, WCAG audit, native glossary), mission-critical, mostly
  not started.

**Do not treat the per-category counts in old revisions of this file as a
completeness score.** Use `docs/PRIORITIES.md` for what remains.

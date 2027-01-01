# HumanityOS: Security Cadence

<!-- planned files: docs/threat-model.md -->

> **Security is not a thing you ship once; it's a posture you maintain.** This file is the calendar of mandatory exercises that keep the posture honest.
>
> **Update rule:** every completed exercise gets a row appended to its table. Overdue exercises are visible at a glance.
>
> **Checked against the code 2026-12-16:** the release steps (now `docs/ai/release.md`), the restore drill (now the continuous backup's `--restore-backup`), the secrets list (the backup and erased-accounts keys added; the relay also reads `GITHUB_WEBHOOK_SECRET`), the sign-in and flood limits (`src/relay/flood.rs`) and the admin log (`src/relay/storage/admin_log.rs`, since 2026-10-22). The logs below are records and were left as written. Nothing on the servers was checked from here.

## Cadence overview

| Exercise | Frequency | Effort | Owner |
|---|---|---|---|
| Dependency audit (`cargo audit` + `npm audit`) | **Monthly** | 30 min if green; hours if a CVE hits a load-bearing dep | Operator or scheduled AI session |
| Pre-release smoke test | **Every minor release** | 5-10 min | Operator (manual + the `just deliver` step) |
| Independent code review of recent diff | **Quarterly** | 1-2 hours (independent AI agent or trusted human) | Operator |
| Full pentest | **Annual** | days; budget-gated | Hired security firm if/when affordable |
| Backup-restore drill | **Quarterly** | 30 min on a staging VPS | Operator |
| Secrets rotation | **Annual** (or on suspected leak) | 15 min | Operator |
| Threat-model review | **Annual** or after major architectural change | 1 hour | Operator + AI session |

## 1. Dependency audit: monthly

### Procedure
```bash
cd /path/to/Humanity
cargo audit                              # Rust deps
cd web && npm audit --omit=dev 2>&1 | tail -20  # JS deps (when web has package.json)
```

**Since 2026-11-19 the same checks also run in CI** (`.github/workflows/advisories.yml`: `cargo audit`
over Cargo.lock, `npm audit` over the root package-lock.json and over the exact versions the vendored
post-quantum bundle was built from, `scripts/audit-vendored-js.mjs`), on every push and pull request
and daily, failing on any known vulnerability. The monthly check stays: it is where a red is weighed
and the log below is kept.

### Pass criteria
- `cargo audit` reports `Success No vulnerable packages found`.
- `npm audit` reports `found 0 vulnerabilities` for production deps.

### Fail handling
- **High/Critical CVE in a load-bearing dep**: stop, fix today. Patch version bump → test → deploy.
- **Low/Moderate**: schedule for the next regular release; document the deferral here.

### Log
| Date | `cargo audit` | `npm audit` | Notes |
|---|---|---|---|
| 2026-05-20 | _scheduled_ | _scheduled_ | First run pending. Set calendar reminder. |
| 2026-06-16 | 4 vuln -> **1 after fix** | not run (no package.json) | First actual run. **FIXED:** rustls-webpki 0.103.10 -> 0.103.13 cleared 3 TLS cert-validation advisories (RUSTSEC-2026-0098/0099/0104, incl. a reachable CRL-parsing panic) via `cargo update -p rustls-webpki`; both feature sets compile + 437 lib tests pass. **REMAINING (no upstream fix, accept+monitor):** rsa 0.9.10 RUSTSEC-2023-0071 (Marvin timing key-recovery) -- transitive via web-push-native -> jwt-simple -> superboring; the project uses NO RSA keys (identity = Ed25519/Dilithium/Kyber), so it is not exercised for our key material. Low exposure. Warnings (unmaintained/yanked, not vulns): core2, instant, paste, rand-unsound (only with a custom logger using `rand::rng()` -- not our usage). Re-audit when web-push-native updates or a fixed rsa ships. |
| 2026-11-06 | **3 vulnerabilities**, 7 warnings -> **0 after fix** (same day) | 0 vulnerabilities (root package.json: sharp, dev only) | The operator's SOP checkup. **crypto-bigint 0.5.5, RUSTSEC-2026-0387** (timing variability in constant-time operations; fix >= 0.7.6): via elliptic-curve 0.13, used by str0m 0.20's DTLS (calls; ecdsa via dimpl), jwt-simple for web-push-native (the relay's VAPID signing) and p256. Crypto-relevant: queued as the str0m 0.20 -> 0.25 and elliptic-curve upgrade. **ringbuf 0.3.3, RUSTSEC-2026-0293** (double free when an element's Drop panics; fix >= 0.5.2): via kira 0.9.6 (audio); our elements are f32 frames whose Drop cannot panic, so unreachable in practice: queued as the kira 0.9 -> 0.12 upgrade. **rsa 0.9.10, RUSTSEC-2023-0071**: unchanged since 2026-06-16, no fix, not used for our keys (accept + monitor). Warnings: unmaintained instant, paste, ttf-parser, zbus_names, zvariant, zvariant_derive; yanked async-executor 1.14.0. Dependabot alerts are disabled on the GitHub repo (the operator's setting). **FIXED the same day (the operator: crypto-bigint and ringbuf "These sound reasonable to fix now"; rsa: "Should we remove this since we don't use RSA keys? Why would we want to keep it?", so removed):** str0m 0.20 -> 0.25 (DTLS now on p256 0.14 / crypto-bigint 0.7.10; call code unchanged); kira 0.9 -> 0.12 (rtrb replaces ringbuf; volumes in decibels and panning -1..1 converted at the edge by `humanity_core::audio::{decibels, panning}`), with symphonia 0.6, cpal 0.18 and rtrb 0.4 moved alongside so each is in the tree once; web-push-native 0.4 REMOVED, Web Push now our own `src/relay/web_push.rs` (RFC 8291 aes128gcm + RFC 8292 ES256 VAPID on p256 0.14, hkdf 0.13, aes-gcm 0.10; checked against RFC 8291's worked example byte for byte and end to end; the key file format is unchanged, so subscriptions carry over), which took jwt-simple, rsa, k256 and elliptic-curve 0.13 out; the unused direct p256 0.13 went with it. Re-run: `cargo audit` "Scanning Cargo.lock for vulnerabilities (859 crate dependencies)", no vulnerabilities, the same 7 allowed warnings (instant, paste, ttf-parser, zbus_names, zvariant, zvariant_derive unmaintained; async-executor 1.14.0 yanked); `cargo tree -i rsa` and `cargo tree -i crypto-bigint@0.5.5` match nothing. The lock went from 895 packages to 859. One duplicate added: glam 0.34 (kira's) beside our 0.29. **Found by the same checkup, also fixed the same day (BUG-255):** the relay's Web Push subscriptions kept any endpoint, so a signed-in person could make the server POST to loopback or its own network (server-side request forgery); the subscribe signature did not cover the endpoint; and unsubscribe needed no signature. Now an endpoint must be https to a public name (no IP literal, every address public), checked at subscribe and again at every send through the push client's own resolver (no redirects, no proxy), subscribe is signed over the endpoint and keys, and unsubscribe by the subscription's owner (`src/relay/outbound.rs`, `push_routes.rs`); the not-yet-called link preview fetcher, which had the same hole (redirects followed unchecked, a second unchecked lookup), goes through the same guard. |
| 2026-11-19 | 0 vulnerabilities, 7 allowed warnings (database as fetched 2026-11-06, `--no-fetch`) | **1 high** (root lockfile, dev only); vendored bundle 0 | Run while adding the CI job (the post-quantum review's item 1b). Rust: 862 crates, the same 7 warnings as 2026-11-06. npm: **sharp 0.34.5** (the rigs' image scripts, a development tool; nothing the website or the app ships), GHSA-f88m-g3jw-g9cj (libvips), GHSA-rgj7-g3m4-5g8c (libheif), GHSA-wq5f-xc86-pv6w (librsvg); fix sharp 0.35.5, which npm calls "a breaking change"; not moved here, as it needs a download on the dev host (BUG-327). **Fixed 2026-11-20 on main** (9de7ba691, sharp 0.35.5): npm audit over the root lockfile then found 0 vulnerabilities. The vendored @noble/post-quantum 0.6.1 and @noble/hashes 2.2.0: 0 vulnerabilities. |
| 2026-11-20 | **1 vulnerability**, 17 allowed warnings -> **0 after fix** (same day) | not run (unchanged since the morning's 0) | The Advisories job red on main. **libsqlite3-sys 0.32.0, RUSTSEC-2026-0459** (CVE-2026-119375, medium 6.8: SQLite before 3.54.0 can return uninitialized page-cache memory when it opens a database with a `-wal` of a different page size; fix >= 0.39.0), via rusqlite 0.34, which r2d2_sqlite 0.27 pinned. **FIXED (BUG-334):** rusqlite 0.43.0 (libsqlite3-sys 0.40.0, bundled SQLite 3.54.1); r2d2_sqlite removed, the relay's read pool keeps r2d2 with our own 30-line adapter (src/relay/storage/pool.rs), so rusqlite no longer waits for an adapter release. Re-run (cargo-audit 0.22.2, database fetched the same day, 1,555 advisories): 862 crates, no vulnerabilities, 17 allowed warnings, each weighed: **unmaintained** instant 0.1.13 (notify-types 1, from notify 7: the hot reload; notify 8 takes notify-types 2, which uses web-time instead, so it leaves with that upgrade), paste 1.0.15 (a build-time macro of metal, pulp, simba and rav1d: no code of it runs in the programs), ttf-parser 0.25.1 (egui 0.31's font path, ab_glyph via epaint: re-check at the egui upgrade), zbus_names, zvariant and zvariant_derive (zbus 5, from tray-icon's Linux tray only; `cargo tree -i zbus` on Windows matches nothing; merged into zbus 6, so they leave when tray-icon takes it): no fix exists in the versions our direct dependencies take, so accept and re-check at those upgrades. **unsound** heapless 0.8.0, nine advisories (fix >= 0.9.4), via rstar 0.12 from parry3d 0.17 (rapier3d 0.22), which uses only heapless's binary heap, of distances and node references whose Drop cannot panic: none of the nine flagged functions (FindMutView, Spsc, IndexMap, SortedLinkedList, Deque, the Treiber stack) is reached; it leaves with a rapier upgrade (rstar 0.14 takes heapless 0.9). rustix 1.1.5, RUSTSEC-2026-0486 (xattr functions given a zero-length buffer; fix >= 1.1.6), Linux and macOS desktop only (winit, wayland, tempfile, zbus), and no xattr call of ours: `cargo update -p rustix` to 1.1.6 is a lockfile change, but the notices generator's offline `cargo metadata` then needs the new crate on the dev host, a download, so queued for the next quiet window. **yanked** async-executor 1.14.0 (zbus, from tray-icon): moves with zbus. Same day: tokio-stream (unused) removed, and gltf made native-only, so the relay builds neither. |

## 2. Pre-release smoke test: every minor release (0.X.0)

### Procedure
Releases are cut once or twice a day on the batch, through the `release` skill; the steps and
their checks are in `docs/ai/release.md` (the lib tests through `just test-lib`, never a bare
`cargo test --lib`; `just verify`; `node scripts/warnings-ratchet.js relay`; the release build;
`just verify-runtime` and the rigs; then `just tag`, which delivers before it tags). On top of
those, for a release that changes how people sign in, chat or keep their identity:
1. Launch the new exe (in the background, `just launch-bg`) and run the **smoke checklist** below.
2. Only THEN tag and release.

### Smoke checklist (manual, ~5 min)
- [ ] App opens, connects to relay, identifies successfully.
- [ ] Send a message in #global → it appears for self.
- [ ] Send a DM to a test recipient (different identity) → both parties see it.
- [ ] Open Settings → confirm no panic, sliders move, theme tokens render.
- [ ] Right-click a message → context menu shows expected entries for your role.
- [ ] Reload the app → identity persists, auto-unlock works if configured.

### Fail handling
Any step fails: do NOT release. File the failure as an incident in INCIDENT-PLAYBOOK.md, fix, retest.

### Log
Maintain in git history: every `v0.X.0` release implies a passed smoke test by definition (no half-baked tags). Add explicit notes here when something almost-failed.

| Release | Date | Notes |
|---|---|---|
| _none_ | _ongoing_ | Convention adopted v0.283.x. Prior releases relied on test suite + ad-hoc verification. |

## 3. Independent code review: quarterly

### Procedure
Spawn a dedicated **independent** AI session (or hire a human reviewer) with no context from the active development session. Provide:
- The diff range to review (e.g., `git log v0.X.0..HEAD`).
- A scope statement: "audit for security flaws, no feature work, no code rewrites without an identified flaw, report MUST/SHOULD/NICE findings with severity."
- Output expected: written report committed to `docs/security-reviews/<date>-<scope>.md`.

The reviewer must NOT have access to the development session's context, independence is the whole point. The PQ-cutover review captured in `docs/reference/cryptography.md` is the template.

### Pass criteria
- All HIGH and MEDIUM findings either fixed or explicitly accepted with documented rationale.
- LOW findings tracked in PRIORITIES.md.

### Log
| Date | Scope | Reviewer | Verdict | Findings |
|---|---|---|---|---|
| ~v0.266.x | Full v0.262.28..HEAD PQ-cutover diff | Independent AI agent | DM crypto SOUND; 1 HIGH + 1 HIGH + 1 MED + 1 LOW found, all subsequently FIXED | HIGH-1, HIGH-2, MED-1 ✅; LOW-1 ✅ (closed v0.279.0) |
| _next_ | post-v0.283 hardening sweep | TBD | _scheduled_ | _pending_ |

## 4. Full pentest: annual (budget-gated)

When operator can fund it (~$5-15K for a reputable boutique firm), hire one. Scope:
- All published REST endpoints.
- WebSocket protocol and all known message types.
- Web client auth flow (vault, key wrapping, DM E2EE).
- Native client (process inspection, memory dumps for key extraction).
- Federation protocol.

Until that's affordable: the quarterly independent review (item 3) is the substitute.

### Log
| Date | Firm | Cost | Findings |
|---|---|---|---|
| _none_ | _budget-gated_ | _-_ | _-_ |

## 5. Backup-restore drill: quarterly

### Why
A backup you never restore from is not a backup. Drills prove the system actually works.

### Procedure
The drill rehearses the real recovery, INCIDENT-PLAYBOOK.md's "Server lost, or its database gone"
(detail: `docs/admin/continuous-backup.md`, "Restoring"):
1. On a staging machine (a spare VPS or a local Linux VM, never a live server), install the
   release and put copies of the server's `backup.key` and `backup-destination.secrets.json` in
   `data/`.
2. `HumanityOS --restore-backup data/relay.restored.db` (add `--at YYYY-MM-DDTHH:MM:SSZ` to
   rehearse going back to a moment). It prints the time it restored to and checks integrity.
3. Move it into place as `data/relay.db`, start the relay with `BIND_ADDRESS=127.0.0.1`, and
   `curl` its `/health`.
4. Verify: restore a test identity from its recovery phrase and see the expected channels and
   messages.
5. Also rehearse the last resort once: `scripts/decrypt-backup.sh <file.db.aes> <backup.key>` on
   one of the half-hourly snapshots (`/opt/Humanity/backups/relay-*.db.aes`).
6. Pass = all steps complete in under 10 minutes from backup in hand.

### Pass criteria
- Restore completes without manual schema fixes.
- Test identity loads successfully.
- No data corruption visible in core tables.

### Log
| Date | Backup file | Time-to-restore | Issues |
|---|---|---|---|
| _none_ | _scheduled_ | _-_ | _-_ |

## 6. Secrets rotation: annual or on suspected leak

### What to rotate
- `API_SECRET` (relay `/opt/Humanity/.env`)
- `WEBHOOK_SECRET` (relay `.env` + GitHub repo webhook config; the relay reads `GITHUB_WEBHOOK_SECRET` first, then `WEBHOOK_SECRET`)
- The continuous backup's destination secrets, `data/backup-destination.secrets.json`
- Not rotated, only carried: `data/backup.key` (seals the backups; a new one cannot open the old ones) and `data/erased-accounts.key` (keys the erased-accounts list and the admin log's fingerprints). Losing either loses what it protects, so they move with `relay.db` (`docs/ai/storage.md`)
- The VAPID key, `data/vapid_private.key` (delete it and restart the relay to make a new one; invalidates Web Push subscriptions, users re-allow)
- SSH deploy keys (regenerate, update GitHub Secrets, remove old from `~/.ssh/authorized_keys`)
- Forgejo admin password
- Operator's GitHub access tokens (PAT in `GH_TOKEN`)
- Domain registrar password

### Procedure
For each, see BUS-FACTOR.md "Secrets, locations, not values" section. Rotate, restart, verify the affected feature still works.

### Log
| Date | Secrets rotated | Reason | Issues |
|---|---|---|---|
| _none_ | _annual_ | _baseline_ | _-_ |

## 7. Threat-model review: annual or post-architecture-change

### Procedure
Re-read `docs/reference/cryptography.md` + `docs/design/storage-architecture.md`. Ask:
1. What's our adversary model today? (Casual abuser? Nation-state? Operator-malicious?)
2. What's changed in the architecture since the last review?
3. Are there new attack surfaces?
4. Are the cryptographic primitives still NIST-approved / industry-standard?
5. What's the worst plausible incident in the next 12 months and what's our response?

Output: an updated `docs/threat-model.md` (or section in this file) capturing current adversary classes + their assumed capabilities + our defenses.

### Log
| Date | Trigger | Outcome |
|---|---|---|
| 2026-05-03 | PQ-cutover migration | Independent review captured in CLAUDE.md Cryptography section. |
| _next_ | Annual (2027-05) or earlier on architecture change | _scheduled_ |

## Threat model snapshot: current (2026-11-06; first written 2026-05-20)

Brought current on 2026-11-06: the 2026-05-20 snapshot predated the sealed-sender DM mailbox
(2026-08-23), the removal of the server-side follows graph and friendship passes held by the people
themselves (2026-08-24, withdrawal since v0.1466.0), key cards (2026-10-22: every key anything is
sealed to comes from that person's own signed card) and the mailbox kept by mailbox rather than by
arrival (2026-11-06, BUG-259). Algorithm names: `docs/reference/cryptography.md`, never this page.

### What a server can be made to hand over (the coercion and seizure view)

What the relay's database holds, so what a court order, a breach or a backup with its key reaches:
- each member's public key, display name, role and joining date, and what they chose to publish
  (a profile, public posts, channel messages, which whoever runs the server can read);
- sealed DM envelopes for at most the mailbox window (30 days by default): the recipient's key, a
  padded size, the day it arrived and its place in that mailbox's own mail that day. No sender
  column, no order across mailboxes (BUG-259), and the sender's own copy is sent 20 s to 2 min
  after the recipient's, so storage does not pair who wrote to whom;
- P2P groups: each group's name in plain text, its member list, and each message's author and
  time, beside messages it cannot read (BUG-261, open);
- no email, no phone number, no password, no friends or followers list; network addresses only in
  the web server's logs, kept at most three days.

What it cannot hide: at the moment of sending, the server sees which signed-in connection put an
envelope and whom it is addressed to (it does not record it, but a changed server could); and the
write-ahead log and the continuous backup keep the order pages were written in, which on a very
quiet server can still suggest a pair.

### Adversary classes we defend against

1. **Casual abuser** (script kiddie, troll). Wants to spam, harass, impersonate.
   - **Mitigations**: v0.279.0 + v0.280.0 anti-abuse gates, mute/ban/kick moderation tools, name registration (first-claim-wins), Inc3b challenge-response identity proof.
   - **Residual risk**: distributed scripts could circumvent per-IP caps. Defense: an L7 filter in front of the server (not in place).

2. **Network attacker** (intercepts traffic). Wants to read messages, modify them in flight.
   - **Mitigations**: TLS for all transports; DM E2EE via ML-KEM-768 + AES-GCM (server can't decrypt); identity sigs via ML-DSA-65 prevent in-flight modification.
   - **Residual risk**: TLS cert compromise via CA compromise. Defense: Let's Encrypt's monitoring + manual cert pinning for the chat client (deferred).

3. **Compromised operator** (someone gains VPS access). Wants to read users' data, impersonate users, plant backdoors.
   - **Mitigations**: DM E2EE means even root-on-VPS can't read DMs (Kyber sealed to user's seed-derived key). Identity = Dilithium with proof-of-possession at identify (Inc3b), operator can't log in AS a user without their seed. Since 2026-08-23 the mailbox stores no sender and since 2026-11-06 no arrival order (above); since 2026-10-22 the key a DM is sealed to comes only from the recipient's own signed key card, so a server cannot swap in a key of its own.
   - **Residual risk**: operator can rewrite the deployed binary to phish for seeds; the desktop app's release signature (hybrid, `docs/reference/cryptography.md`) covers the desktop updates, the website is served by whoever runs the server. A changed relay can log who sends to whom live, and learn a P2P group's name, members and who posts when (BUG-261). Federation gossip means other servers cache identities so a single-server compromise is less catastrophic.

4. **Quantum adversary** (future). Wants to forge identities or decrypt archived DMs.
   - **Mitigations**: identity = Dilithium3 (ML-DSA-65, NIST FIPS 204); DM = Kyber768 (ML-KEM-768, NIST FIPS 203). Both are post-quantum.
   - **Residual risk**: PQC primitives are new (< decade of cryptanalysis vs decades for Ed25519/X25519). We're in the best position the industry currently knows; that's still PQC's first generation.

5. **DDoS attacker** (wants to make the network unavailable).
   - **Mitigations**: flood defense (`src/relay/flood.rs`: sign-in attempts per connection, per-address allowances, set in Server Settings > Security, "For experts"), the new accounts an hour from one address (set in the same place), Fibonacci backoff, federation rate limit, connection caps.
   - **Residual risk**: no L7 filter in front of the server.

6. **Insider** (a future moderator turns hostile, an AI agent goes rogue).
   - **Mitigations**: admin/owner protection (a mod can't action an admin), role caps enforced server-side, name-only target gates fixed v0.247.0.
   - **Residual risk**: a malicious admin can do a lot of damage (mass-ban, delete-as-admin). Audit log review is the safety net: since 2026-10-22 the admin log (`src/relay/storage/admin_log.rs`, Server Settings) records every change made through the admin action registry, when and by which admin (a keyed fingerprint, shown by name while they hold the role), the newest 2,000 rows. Since 2026-12-17 it covers the same moderation typed as a chat command (`/kick`, `/ban`, `/mute` and their undoing, `/mod`, `/unmod`, `/verify`, `/unverify`, `/donor`, `/name-release`, `/name-unhold`) or clicked on a profile (BUG-535, `src/relay/admin/members.rs` `log_moderation`). Anyone with access to the server can still delete the log.

### Adversaries we explicitly do NOT defend against (yet)

- **Nation-state intercept with budget**: TLS + PQC are the best we have, but a sufficiently-resourced adversary breaks endpoints (compromised OS, supply-chain) before they break the wire.
- **Endpoint compromise**: stolen unlocked device = attacker has seed. This is documented in BUS-FACTOR + the INCIDENT-PLAYBOOK "Stolen recovery phrase" entry.
- **Operator coercion**: legal demands from a jurisdiction. The DM E2EE design means an operator can't comply with "show us their messages" for DMs or group chats. Since the sealed-sender mailbox (2026-08-23) and the mailbox kept by mailbox (2026-11-06) the stored data does not say who messaged whom; it says which key received sealed mail on which day. An operator CAN be made to hand over what the database holds (the list above, P2P groups' names, members and authors included) and can be ordered to watch live, which sealed sender does not prevent: at the moment of sending the server sees the sender's connection and the recipient's key. The architecture choice is to make E2E confidentiality non-circumventable even by the operator, and to keep as little as possible to hand over.

## Update log
- 2026-05-20, initial creation; quarterly cadences set, first independent review captured retroactively.
- 2026-11-06, the threat-model snapshot brought current (sealed sender, passes held by the people, key cards, the mailbox kept by mailbox, what a server can be made to hand over), found stale while fact-checking a privacy post (docs/outreach/posts/DRAFT-privacy-compared-notes.md, section B).
- 2026-12-07, the re-check of ttf-parser 0.25.1 that the 2026-11-20 audit row asked for at the egui upgrade (egui 0.31 to 0.38): egui no longer reaches it, because epaint 0.38 draws text with skrifa, harfrust and vello_cpu instead of ab_glyph. What is left is winit's Wayland title-bar drawing on Linux (ab_glyph via sctk-adwaita): `cargo tree -i ttf-parser --target x86_64-pc-windows-msvc` prints nothing, and neither does the relay build. The advisory warning stays until winit drops sctk-adwaita's ab_glyph.

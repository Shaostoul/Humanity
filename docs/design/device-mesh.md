# Device Mesh: design

<!-- planned files: src/gui/pages/devices.rs web/pages/devices.html -->

> **Status:** design (2026-05-20). The "immediate backup" stopgap is SHIPPED (`scripts/backup-relay-from-vps.ps1` + a Windows scheduled task pulling the relay DB to the operator's PC every 6h). The full feature below is TIER 2, phased, and mostly not built.
>
> **Checked against the code 2026-12-11:** what is built and what is not, by phase.
> - **Built before this design, still there:** the device registry and its wire messages (`DeviceInfo` in `src/relay/relay.rs`; `handle_device_list_request`, `handle_device_label`, `handle_device_revoke` in `src/relay/handlers/msg_handlers.rs`, kept working whatever features a server offers, `src/relay/features.rs`), shown in the desktop's own profile (`src/gui/pages/own_profile.rs`) and the web chat (`web/chat/app.js`); the link-code flow (`link_codes`, `redeem_link_code`).
> - **Phase A (system info, `device_report`, a My Devices page):** not built. There is no `device_reports` table, no `src/gui/pages/devices.rs` and no `web/pages/devices.html`.
> - **Phase B and C, the relay's half, by another route (2026-10-22):** the relay's continuous backup ships its database, sealed (AES-256-GCM under a key from the relay's `data/backup.key`, not from a person's recovery phrase), to a folder, an S3-compatible bucket or another HumanityOS server, and restores from it, with an in-app restore drill (`src/relay/backup_stream/`, Server Settings > ADMIN > Backups; runbook [docs/admin/continuous-backup.md](../admin/continuous-backup.md)). The relay pushes; no home device pulls, and a person's devices do not yet back each other up.
> - **What travels between my devices (planned 2026-12-14):** the section of that name; one way (notes to myself) and a list of kinds a person switches. Not built beyond the kinds that already travel.
> - **Phase D:** an Android app exists, with the key kept in the Android key store (`docs/reference/cryptography.md`, "Remembering the key on a phone"); LAN sync and remote wipe are not built.

## Origin

Operator framing (2026-05-20), verbatim intent:

> "My chosen devices with my key are configurably backups for each other and the relay. Technically it is *my* relay so it makes sense I'd back up my stuff on my devices. I'd like to review my local devices' system info (hardware, storage capacity) and my other devices from one device. My PC is my battle station. My phone is an accessory. The VPS is my static public-facing relay with the internet that doesn't require my home PC or phone to be one."

This is sovereignty tooling: your identity key already binds your devices into a trust set; the mesh makes that set *useful*, mutual backup, unified health/inventory view, no third-party cloud. It's the kind of feature the platform should give **every** user, not just the operator. Build it generic.

## The core architectural constraint: NAT

- Home devices (PC, phone) sit behind NAT, no public IP, no inbound reachability.
- The VPS is public + always-on.
- **Therefore traffic flows device -> VPS only. The VPS never initiates to a home device.**

This isn't a limitation to work around; it's the shape of the design:

- **The VPS is the rendezvous.** Every device reports its state *up* to the VPS. Any device reads *all* devices' state *from* the VPS. That's the "review all my devices from one device" dashboard, and it works precisely because the VPS doesn't depend on any home device being online (the operator's explicit requirement).
- **Backups are pull-based from home devices.** A home device pulls what it wants to back up from the VPS when it's online. Device-to-device backup (PC <- phone) routes through the VPS as a store-and-forward relay, or happens directly over LAN when the two devices are co-located.

This maps cleanly onto the existing federation model: the VPS is the hub, devices are spokes that sync through it.

## Device roles (data-driven, per infinite-of-x)

Roles are a data file, not hardcoded enums. Suggested archetypes (operator-editable):

| Role | Example | Characteristics | Default behaviors |
|------|---------|-----------------|-------------------|
| `battle-station` | Desktop PC | Always-capable, high storage, primary workstation | Backup target for relay + all other devices; full dashboard; can trigger restores |
| `accessory` | Phone, tablet | Intermittent, limited storage, companion | Reports health; light backup target (recent data only); read-only dashboard |
| `relay` | VPS | Always-on, public, no GPU/UI, headless | Rendezvous + aggregation point; source-of-truth for live data; backup SOURCE, not target |
| `archive` | NAS, old laptop | Rarely online, huge storage | Deep-history backup target; keeps more retention than battle-station |

A device's role drives sensible defaults but every behavior is individually overridable (which devices it backs up, retention depth, what it reports).

## What exists today

- `DeviceInfo { public_key, label, registered_at, is_current, is_online }`, thin registry (`src/relay/relay.rs`).
- `device_list` / `device_label` / `device_revoke` wire messages + the link-code flow (`link_codes` table, `redeem_link_code`) to bind a new device to an identity.
- Local-first storage per CLAUDE.md: native client uses an OS data dir with a `backups/` subtree.
- **SHIPPED stopgap:** `scripts/backup-relay-from-vps.ps1` + `humanity-backup-db.sh` (VPS-side) + the Windows scheduled task. This is the 3-2-1 backup the mesh's Phase B will eventually subsume.

## Phased roadmap

### Phase A: system-info reporting + "My Devices" dashboard
The smallest standalone-useful slice.

- Add a `sysinfo` crate dependency (native feature only). Read: OS + version, CPU model + core count, total/used RAM, per-disk total/free capacity, app version, uptime, last-boot.
- New wire message `device_report { public_key, role, hostname, sysinfo_json, reported_at }`, device pushes its state to the relay on connect + every N minutes.
- Relay stores the latest report per device (new `device_reports` table, keyed by public_key, last-write-wins like signed_profiles).
- Extend `DeviceInfo` with `role`, `last_report`, `sysinfo` fields.
- New native page **"My Devices"** (`src/gui/pages/devices.rs`) + web mirror: a card per device showing role, online status, hardware, storage bars, app version, last-seen. Viewable from any device because the relay aggregates.
- Web parity: `web/pages/devices.html`.

Acceptance: from the phone, the operator sees the PC's disk capacity + the VPS's uptime. From the PC, sees the phone's battery/storage. All without either home device being reachable from the other directly.

### Phase B: backup designation + execution + encryption
Subsumes the shipped stopgap into the app.

- Per-device config: "back up [relay] [device-X] [device-Y]" with retention depth + cadence.
- Pull mechanism in the native client (replaces the external PowerShell script): when a backup-target device is online, it pulls the designated sources' latest snapshots from the VPS over the authenticated WS/REST channel.
- **Encryption-at-rest**: snapshots are encrypted with a key derived from the operator's seed before they leave the source. A stolen backup device yields nothing without the seed. (The shipped stopgap relies on BitLocker; Phase B makes it explicit + portable.)
- Backup status surfaced on the My Devices dashboard: last backup time, size, which device holds which copy, staleness warnings.
- The VPS-side `humanity-backup-db.sh` + timer stay as the relay's own local snapshot layer (defense in depth).

### Phase C: restore flow
- From any device: "restore [relay | device-X] from [backup source]".
- For the relay: the chosen backup is shipped back to the VPS, verified (schema + row sanity), staged, and applied via an attended cutover (same care as `pq-wipe.sh`).
- For a device: pull + decrypt + apply locally.
- Dry-run / verify mode that checks a backup is restorable WITHOUT applying it (turns the SECURITY-CADENCE quarterly backup-restore drill into a one-click action).

### Phase D: stretch
- Device-to-device direct sync over LAN (mDNS discovery when co-located; skips the VPS round-trip for big transfers).
- Mobile clients (Android needs a keyring backend + JNI; iOS rides the existing `keyring` crate). Mobile devices become first-class mesh members.
- Remote wipe: revoke + remote-wipe a lost device's local data (best-effort; only fires when the lost device next connects).

## What travels between my devices (planned 2026-12-14)

The operator, 2026-12-14: "Should we have multiple types of syncs? Like contacts syncs, saves syncs,
device syncs, peripherals, etc?" The answer planned here: many KINDS a person can see and switch,
ONE way underneath. Nothing in this section is built yet beyond what "Today" lists.

### Today: two ways (checked against the code 2026-12-14)

1. **Notes to myself.** A signed v2 DM from me to me, sealed to my own key, in my own mailbox on
   every server the device is connected to. My other devices open it, merge it and never show it as
   a message. It works when my devices are never online at the same time. The kinds, by their
   markers in `src/net/dm_pq.rs`: each friend's choice (`CTL_CHOICE`), the always-allow list (`CTL_QUIET_ALLOW`), my own tasks (`CTL_TASK`), my own
   calendar events (`CTL_CAL`, organisations rung 3b), synced folders (`CTL_FILES`, desktop only;
   the website swallows them) and organisation changes (`CTL_ORG`, which also go to each member).
   A mailbox keeps mail for its server's TTL (30 days by default); a device away longer, or a new
   one, is what the book of [tasks.md](tasks.md) rung 2 closes.
2. **The website's Sync button** (`web/chat/chat-p2p.js`, `SYNC_STORES`). Website only: no
   `sync_offer` exists anywhere under `src/`. It runs by hand, over a direct WebRTC connection, so
   both devices must be online at that moment. It goes to my own devices only (since 2026-10-09)
   and asks before it merges anything. Most of what it carries sits unsealed in the browser's
   localStorage: homes, the home's to-dos and notes, skills, quests, map pins and map zones. The
   Notes page's notes and log go as one sealed record (`hos_notes_sealed`, since BUG-534). These
   are the website pages' own data (Profile, Tasks and Calendar read the skills and quests,
   Settings exports and clears the rest), so real life, not the game
   ([two-realities.md](two-realities.md)). The inventory and equipment left it on 2026-12-19
   with the website's editable game lists: the website's Play is a read-only example now. Checked
   against the code 2026-12-19 (`SYNC_STORES` and `NOTES_SYNC_KEY` in chat-p2p.js).

### The plan: one way, and a list of kinds

- **One way.** Every kind travels as notes to myself: records merged by id with `updated_at` and
  deletion markers, packed by `pack_notes` (`src/gui/mine_tasks.rs`, 19,000 bytes a note), each read
  by a strict reader in both apps held to one fixture, as tasks and calendar events are. Big things
  (files, saves) go the synced folders' way: versions and a manifest. No kind opens a channel of its
  own.
- **Game and real life stay apart** (the operator, 2026-12-14: "We want to keep game stuff separate
  from nongame stuff."): each kind is marked as the game's or real life's, and the list shows them
  in two groups. Saves are the game's; settings are marked one setting at a time (the game's key
  bindings and graphics are the game's); every other kind in the table below is real life's.
- **A kind is a data entry, not code** ([infinite-of-x.md](infinite-of-x.md)): one file under
  `data/` listing each kind, with its marker, its words and hint keys, its default (on or off), its
  realm (game or real life) and its size class (records or files). The code a kind needs is its merge and its reader.
- **One place to see and switch them,** no new page ([organisations.md](organisations.md) and
  CLAUDE.md, no duplicate pages): the My Devices page of Phase A once it exists, Settings > Data
  until then. Each kind shows a tick, what it holds in plain words, when it last went, what waits to
  go (rung 3b's `unsent` list is the model) and the 30-day limit.
- **Off** means this device stops sending that kind and ignores arriving notes of it. Nothing is
  deleted.

### The kinds

| Kind | What it holds | Way | Today |
|---|---|---|---|
| Calendar | my own events | notes | travels (rung 3b) |
| Contacts | the names I give people, the friends list, each friend's choice, blocks, always-allow | notes; blocks through one sealed list every server keeps (blocking-and-safe-mode.md 10d) | blocks, choices and always-allow travel; the rest is checked against the code when the rung is fenced |
| Folders | the folders I choose | files | travels (desktop) |
| Peripherals | each device's profile ([hardware-customization.md](hardware-customization.md), designed only), applied only where the same model is plugged in | notes | not built |
| Saves | my solo worlds' saves (a server world's save is the server's: [character-and-save-custody.md](character-and-save-custody.md)) | files | not built |
| Settings | the settings marked "travels" | notes | not built |
| Tasks | my own tasks | notes | travels |
| The Sync button's stores | each becomes a kind of its own (homes, inventory, the Notes page, the logbook, skills, quests, map pins) | notes | by hand, website only |

**Settings** need a mark on each setting: travels, or stays on this device. It belongs in the one
settings store the base service's prep is building ([base-service.md](base-service.md), seam 2), as
data beside each setting. Travels: theme, language, key bindings, notification rules, quiet hours.
Stays: graphics quality, the microphone and speakers chosen, the window's size and place, the data
folder, anything that names this machine's hardware.

### Rungs (each in both apps, every test seen red first)

1. The list and its place in Settings, showing the kinds that already travel, each with its tick.
2. Settings: the travels-or-stays mark in the settings store, and the settings kind.
3. The Sync button's stores moved onto notes one by one (each compared with its desktop twin
   first); then the button, `SYNC_STORES` and its channel code are removed.
4. Contacts: whatever of it does not travel yet.
5. Saves of solo worlds, the files' way.
6. Peripherals, once hardware-customization is built.

**Budget:** no work in a frame unless a change is made or a note arrives (as tasks). One sealed
note per change per connected server (16 or 32 KB with padding); saves and folders cost their size
once per change.

## Security model

- **Membership = the identity key.** A device is in your mesh iff it holds your seed (or a link-code-bound sub-device). Inc3b proof-of-possession at identify already gates this.
- **Reports are authenticated.** `device_report` is signed like every other identity-keyed message (Dilithium). The relay rejects reports for a public_key the socket hasn't proven possession of.
- **Backups are encrypted at rest** (Phase B). DMs inside them are already E2EE (Kyber); Phase B adds a wrapping layer so profiles/messages/etc. are also protected on a backup device.
- **The VPS sees metadata, not secrets.** It aggregates device reports (hardware, storage) + relays encrypted backup blobs. It cannot read backup contents (encrypted) or DM plaintext (E2EE). Consistent with the operator-can't-read-DMs posture in SECURITY-CADENCE.
- **Revocation** (`device_revoke`) drops a device from the mesh; Phase D adds best-effort remote wipe.

## Open questions for the operator (resolve before Phase B)

1. Encryption key for backups: derive from the seed (zero extra UX, but a seed compromise exposes all backups) vs. a separate backup passphrase (more secure, more friction)? (For message history, `docs/design/dm-forward-secrecy.md` section 8.3 recommends both together: the recovery phrase and a backup password; its question 1 asks the operator.)
2. Retention defaults per role, how many snapshots does a battle-station keep vs. an archive device?
3. Should the dashboard show *real-time* device health (requires devices to stay connected + stream) or *last-report* (cheaper, devices report-then-disconnect)? Last-report is the cheaper default; real-time is a Phase A+ toggle.
4. DECIDED (operator, 2026-12-14: "Agreed"): every kind is on by default except saves, which are large.
5. DECIDED (operator, 2026-12-14): the Sync button's stores move to the notes path, each a kind of its own, and the button goes once they have (nothing is left for it to carry). Verbatim: "Agreed. We want to keep game stuff separate from nongame stuff. The modularization seems to help us out with the infinite-of-x rule."

## Relationship to the shipped stopgap

`scripts/backup-relay-from-vps.ps1` is Phase B's job done by hand outside the app. When Phase B lands, the native client does the pull internally (authenticated, encrypted, dashboard-visible) and the PowerShell script + scheduled task can be retired. Until then, the script IS the off-site backup and should be kept working (it's in-repo + version-controlled for that reason).

# Retention and Deletion Semantics

## Purpose
Define what "delete" means in an immutable-object and replication-capable system.

(Checked against the code 2026-12-17 for "Hard-delete remnants" and "DM metadata and retention":
`secure_delete`, the ten manual copies, the continuous backup's 1 to 720 hours, the mailbox's
30-day default and `dm_purge` all hold. The later sections carry their own dates. The signed
moderation action named under "Policy deletion" is a design, not built:
`moderation_action_schema.md`.)

## Core constraint
If data is replicated to independent nodes, the platform cannot guarantee global deletion.
Deletion therefore means:
- removal from display by policy
- removal from indexes
- removal from centralized storage under platform control where possible
- prevention of future distribution where feasible

## Types of deletion

### Local deletion
A client may delete its local cached copy of content.
This does not affect other nodes.

### Central storage deletion
The platform may delete objects or blocks from platform-controlled storage.
This does not delete content from independent peers.

### Policy deletion (hide/quarantine)
A signed moderation action can hide or quarantine content.
Clients must not display hidden content.
Relays should not forward quarantined content where feasible.

### Cryptographic deletion
For private content, key rotation can prevent future access to content encrypted under new keys.
Previously distributed keys still allow decryption of old content.

## Retention policies
Spaces may define retention:
- retain forever
- time-limited retention (e.g., 90 days)
- message history limits per channel

Retention affects:
- what the server keeps
- what indexes keep
It does not guarantee deletion from peers.

## User expectations (must be stated)
- Public contributions may be retained even after leaving.
- Private spaces protect content via encryption and membership control.
- Replication reduces guarantees of deletion.

## Hard-delete remnants (WAL and backups)

When a message is hard-deleted, the row is removed from the live `messages` table,
but the content can briefly persist in two places. Both are readable only by the
server operator and root on the host, never by a chat client, a federated peer, or a
network attacker. DMs are unaffected either way, they are end-to-end encrypted
(Kyber768-sealed) and the server never holds their plaintext. The only content this
concerns is PUBLIC-channel messages, which were already broadcast to every connected
client at send time.

What we do to bound it (as of the 2026-06-12 security pass):
- `PRAGMA secure_delete=ON` on the writer connection zeroes the bytes of a deleted
  row in the main database file, so deleted content does not linger as free-page
  slack inside `relay.db`.
- A `wal_checkpoint(TRUNCATE)` runs after the bulk wipe paths so a wipe does not
  leave content in the `-wal` file.

The honest residual (NOT removed by code):
- Rotating backups still contain a deleted public message until they age out: the
  in-process snapshot (every 6h, keep 5), the VPS `.backup` (every 30 min, keep 15),
  and, when continuous backup is on (2026-10-22, `docs/admin/continuous-backup.md`), its
  history at the destination until retention removes it (72 hours by default, settable
  from 1 hour to 30 days in Server Settings > Backups). A message deleted at minute 5
  survives in every snapshot taken before it until that snapshot rotates, and in the
  continuous backup until the history that holds it falls out of the window. Those
  copies are sealed with the server's backup key; whoever keeps them cannot read them.
- The in-app "Back up now" copies (`manual-<ts>.db.enc` in the same backups folder)
  are capped by COUNT, not by age (since 2026-10-03): the server keeps the newest 10
  (`MANUAL_BACKUPS_KEPT` in `src/relay/storage/backups.rs`) and removes the oldest
  only when another press makes a new one. So a manual copy holds a deleted public
  message until ten more presses come after it, which on a server whose admin seldom
  presses the button can be months, or never. The chat confirmation for each press
  names any copy it removed. An operator who wants a particular copy gone sooner
  deletes it by hand. While a copy dated later than the current clock is in the
  folder (the host clock went back), presses remove nothing at all and say so.
- Rows deleted BEFORE `secure_delete` was enabled, and all existing backups, still
  hold their old bytes; an operator who wants to scrub historical slack from the live
  DB can run an offline `VACUUM` during maintenance.

This is by design in a replicated system (consistent with the rest of this document):
operators who need a tighter window can shorten the continuous backup's history and the
backup-keep counts (the manual-copy count of 10 is a fixed constant for now, not a
setting). This is operator-readable-by-design; note the old plaintext
`/dm` server command was removed in v0.279, so no server-mediated plaintext DM
path exists anymore.

## DM metadata and retention (sealed-sender cutover, 2026-08-23)

DMs moved from a conversation table to a sealed-sender mailbox (`dm_mailbox`).
What the server holds per DM is now exactly: `(rowid, to_key, sealed envelope,
arrival day)`. There is no sender column, no sender name, and no fine-grained
timestamp; the sender's identity travels Dilithium-signed INSIDE the ciphertext
and only the recipient can decrypt it. The legacy `direct_messages` table (which
stored from/to/timestamp in the clear and therefore constituted a subpoenable
social graph) is DROPPED by migration on first boot, with `secure_delete=ON`
zeroing the freed pages and a WAL truncate folding them out of the log.

Retention:
- Mailbox envelopes expire after `dm_mailbox_ttl_days` (server setting, default
  30, editable in Server Settings). The mailbox is a delivery window, not an
  archive. Saving a LOWER number deletes every envelope older than it at the
  moment of saving (the expiry pass runs after every saved settings change,
  storage/expiry.rs), and the Server Settings hint says so.
- A user can scrub their own queue immediately ("Delete my server mailbox" in
  both clients sends `dm_purge`).
- Long-term DM history lives ONLY on the users' own devices (native: encrypted
  file under the seed-derived key; web: encrypted IndexedDB records), plus
  whatever the users themselves export.

The honest residuals:
- Rotating backups taken BEFORE the cutover still contain the old
  `direct_messages` graph until they age out; an operator wanting it gone
  sooner deletes old backups by hand.
- The relay necessarily knows, in the moment, which authenticated socket
  deposits mail (needed for abuse gates); it does not write that to the
  mailbox. A hostile operator could log it going forward; that and transport
  IP visibility are wiretap-class exposures, not database-subpoena exposures.
- Live traffic analysis (who is online when mail for X arrives) remains
  possible for an active observer; mitigating that is mixnet territory and
  out of scope for now.

## Privacy-hardening sweep (2026-08-23, same day, second pass)

The stored-data classes removed or bounded after the sealed-sender cutover:

- **Marketplace buyer-seller threads**: the `listing_messages` table (plaintext
  content with sender identity, and every new message was broadcast to ALL
  connected clients) is DROPPED by migration. Marketplace contact now opens a
  sealed-sender E2EE DM with the seller; the relay stores no marketplace
  correspondence at all.
- **Legacy relay groups**: the `groups` / `group_members` / `group_messages`
  tables (plaintext rosters and messages) are DROPPED by migration. Groups are
  exclusively the E2EE P2P signed-object system (`groups_p2p.rs`); the relay
  stores opaque ciphertext plus signed membership objects.
- **Image metadata**: every uploaded JPEG/PNG/WebP is stripped of
  EXIF/XMP/IPTC/text metadata BEFORE touching disk (GPS coordinates in a phone
  photo were a publish-your-home-address bug nobody consented to). Lossless
  segment removal; see `relay/core/strip_metadata.rs`.
- **Presence**: members can hide presence entirely (`privacy_update`):
  never shown online, `last_seen` is not merely hidden but NEVER WRITTEN
  (and scrubbed when hiding is enabled), no join/leave announcements, no
  typing signals. New members start hidden until they choose a privacy tier
  (the onboarding default is maximum privacy). The member stays listed in
  the in-server roster (masked as offline) so friends can still reach them
  and DM keys distribute; the public web directory listing remains the
  separate `privacy.directory` opt-out.
- **Database backups**: encrypted at rest. The in-process 6-hour snapshots
  are sealed AES-256-GCM (`.db.enc`); the VPS 30-minute snapshots are sealed
  via openssl (`.db.aes`). The key (`data/backup.key`) deliberately lives
  OUTSIDE the backups directory, so backup copies that travel (rsync, the
  operator's off-box pull) are ciphertext. Crash recovery decrypts
  transparently; manual restores use `scripts/decrypt-backup.sh`. Keep a copy
  of the key somewhere safe: a backup without its key is unreadable by design.
- **Web-server IP logs**: nginx rotation cut from 14 days to 2 on the VPS and
  the accumulated history purged. The live log remains (fail2ban needs it to
  ban abusers); two days is ample for that and keeps no meaningful visit
  history. (CLI-configured; tracked as GUI-first debt in in-app-ops.)
- **Account sovereignty**: any member can self-service EXPORT what this server
  stores about them and ERASE it. Both are self-service; no admin is involved.
  - EXPORT is `POST /api/account/export`, Dilithium3-signed over
    `account_export\ntimestamp`, rate limited per key, and served as a JSON
    file download. It was a WebSocket message until 2026-09-06; the relay has
    no per-connection sender, so delivering it meant broadcasting the whole
    export to EVERY connected client task and filtering it down to one, against
    a 128 KB socket message ceiling.
  - ERASE is `account_delete` with typed-name confirmation: messages, uploads
    and their files on disk, profile, mailbox, vault, sealed block list, push subscriptions,
    listings, reviews, tasks, reactions, codes, membership, registered name,
    your progress in the shared world (quest, XP, reputation there), what you
    built in the shared world (every piece you put up, wherever it stands;
    your export lists them), and your home's plot on the ship (it goes to the
    next player; if you come back you get a free plot or a guest place; what
    stood on it comes down with it, whoever built it, so the next household
    does not move in among a stranger's walls). If you are in the shared world when you
    erase, you leave it in the same step the plot is freed, so nobody is handed
    a plot you still stand on; the server's stored copy of the world loses your
    figure in that step too, so a crash straight after cannot bring your
    progress back; and your game is told you left, with one sentence saying how
    to come back (open Chat and press Connect), and does not join again on its
    own. Every client of yours that is online at that moment leaves the server
    and does not reconnect by itself (BUG-135).
    Admins must hand off the admin role first so a server is never orphaned.
    secure_delete zeroes the freed pages and the WAL is truncated; rotating
    backups hold prior snapshots until they age out, as everywhere else here.
  - WHAT AN ERASE LEAVES BEHIND, FOR A WHILE (2026-10-04, BUG-135; the
    operator's decision, verbatim: "Let's go with option 2 that way we have a
    way to cull the list over a period of time. That way we don't end up with a
    massive log of all the accounts that erased themselves after many years or a
    malicious attack."). Before this, a device that was offline during the erase
    (a second computer with the app closed, a web tab between reconnects) came
    back later with the same key and was signed up again by itself. Now the
    server remembers that the account was erased, and only that:
    - as a ONE-WAY FINGERPRINT of the public key (BLAKE3 keyed with a 32-byte
      secret the relay creates once and keeps beside the live database, like
      `backup.key`, in `data/erased-accounts.key`), never the key itself, never
      the name; with the secret kept outside the database, a copy of the
      database alone cannot be checked against a list of known keys;
    - with the DAY of the erase and the number of days in force that day, and
      nothing else (table `erased_accounts (fingerprint, erased_day,
      ttl_days)`, WITHOUT ROWID, so not even the order of the erases within a
      day is kept);
    - for UP TO that many days: an entry is matched while it is younger than
      the smaller of its own number and the server's current
      `erased_accounts_ttl_days` (default 30), counted in whole UTC days, so a
      30-day entry is matched on the day of the erase and the 29 after it, and
      the number a person reads is never exceeded. The window is stored with
      the entry because it is what the person read before deciding: an admin
      who later RAISES the setting does not stretch earlier entries, while one
      who LOWERS it shortens every entry at once (review of 2026-10-04,
      finding 1). An entry dated after tomorrow (a clock that jumped forward)
      is not matched either;
    - deleted by the expiry pass as soon as it stops matching: at relay
      start, every six hours (before that pass's backup, beside the DM mailbox
      expiry), and straight after every saved change to the server settings
      (`run_expiry_sweeps`, storage/expiry.rs). So the row is on disk at most
      about six hours past its last day;
    - and never more than `erased_accounts_cap` rows (server setting, default
      100,000): when full, the oldest go first, so a flood of erases cannot grow
      it without bound.
    Both settings are in Server Settings > ADMIN > Server policy > Erased
    accounts. The person reads the real number of days before erasing (native
    Settings > Account, web Erase account) and again in the receipt:
    "After the erase this server remembers for up to 30 days that this account
    was erased, as a one-way fingerprint that is not your name or your data,
    so your other devices do not sign you up again by themselves; then the
    entry is deleted here, and a copy of it in this server's backups lasts
    until that backup is deleted."
    An app that has not received the server's number (a relay too old to have
    the setting) shows no such sentence at all rather than a promise the
    server may not keep.
    What it does: a device of the erased account that connects is told
    `account_erased` (with `partial` read from what the erase left: if it did
    not finish, the device is told to erase again, as the erasing device was)
    and the relay closes that connection; nothing is signed in (no name
    registered, no member row, no presence). The name registration, a link
    code and the member row on that path check the erase again in the same
    step as they write (a refusal there is told and closed before anything is
    bound), and a game join checks it again while it holds the game world's
    lock, so an erase that lands in the middle of either still wins. A game
    join from a device still connected from before the erase is refused.
    Pressing Connect (native) or Enter (web) under the erase note says
    `sign_up_again` in that connection's identify, which forgets the entry
    and signs the person up again as a new account; an automatic reconnect
    never says it. Bots are never affected. The entry is in the person's own
    export (`erased_here`: the day and the number of days); it is the one row
    an erase writes instead of deleting.
    Honest residuals, what outlives the entry:
    - **Backups.** A copy of the row is in every backup of the database taken
      while it existed, until that backup is deleted: the relay's own 6-hourly
      `.db.enc` (5 kept, so about 30 hours), the VPS 30-minute `.db.aes` (15
      kept, about 7.5 hours), the operator's off-box pull (60 kept), and the
      admin's "Back up now" copies (`manual-*.db.enc`), which are kept by
      count (`MANUAL_BACKUPS_KEPT`, 10) with NO age limit: one taken while the
      entry existed keeps it until ten newer manual copies replace it or the
      admin deletes it. Every one of them is sealed with `backup.key`, and
      none holds the fingerprint secret, so a backup on its own cannot be
      checked against a list of known keys.
    - **Server logs.** The relay logs that an erase happened (with the count
      of what went), that the account's figure left the shared world, that its
      socket closed (named "an erased account"), that an erased account
      reconnected, that one chose to sign up again, and that a game join from
      one was refused, each with the time and with NO key or part of one (until
      2026-10-04 these lines carried the first 12 hex characters of the key,
      enough to pick it out of a list of known keys, and the figure's and the
      socket's lines carried the whole key until the second review the same
      day). journald on the VPS, or game.log on a Host Node (and game.prev.log,
      the run before, until the next start replaces it; since 2026-12-05),
      keeps them on its own schedule, which has nothing to do with the window.
    - **The secret file.** If `data/erased-accounts.key` is lost (a server
      moved without it), the old fingerprints simply never match again and are
      culled on schedule, at the cost of the old behaviour (another device may
      sign up again). If it is there but damaged, it is never overwritten: the
      relay runs with a secret for that run only, and `/health` says
      `"erase_memory": "this_run_only"` (shown by `just brief`) until the
      operator fixes or removes the file. Moving a server: carry
      `data/relay.db`, `data/backup.key` AND `data/erased-accounts.key`.
    - **Desktop apps from before this (v0.1449.0 and older)** never send
      `sign_up_again`, so on a relay with this change an account erased from
      such an app can only come back from it once the window has passed; the
      web, served by the relay itself, always matches it.

  Two corrections to what this section said before 2026-09-06, both of which
  were live for months:

  1. The export and the erase each named two tables that DO NOT EXIST
     (`uploads` and `tasks`; the real names are `user_uploads` and
     `project_tasks`). Neither failed loudly: the export helper turns a bad
     table name into an empty array and the delete helper only logged. So the
     export reported the member had no uploads, and every uploaded FILE
     survived "erase everything" on disk and in the database while the receipt
     said otherwise. Guarded now by `tests/account_sql_lint.rs`.
  2. Erasure is deliberately NOT total, and saying "permanently" without
     saying what survives was itself misleading. Moderation records (bans,
     mutes, reports you filed) and reputation history are kept, because a
     record that exists to hold someone to account cannot be erasable by that
     person: otherwise deleting your account is a self-service unban, and
     `register_name` is a bare INSERT OR IGNORE with no ban check, so the same
     key would simply walk back in. Every one of those records IS in the
     export, so nothing is hidden from the person it concerns. The Settings
     page now states this before the button, not after.
## Privacy maximization (2026-08-24, the follow-up arc)

The remaining server-held data classes and length/transport leaks, closed:

- **Follows graph GONE.** The `follows` table was the last server-side social
  graph; it is DROPPED by migration. Following is now sealed client-to-client
  control messages (`[[hum:follow]]`/`[[hum:unfollow]]` over the DM mailbox),
  and each client keeps its own following/followers sets in its local
  encrypted store. Friendship is a client-held Dilithium CERTIFICATE (the
  recipient authorizes the sender) that the relay verifies statelessly at
  dm_put — no friends table exists. A subpoena of the server yields NOTHING
  about who follows or is friends with whom. Strangers without a certificate
  can still "knock" (sealed DMs, capped at 20 per sender per day) so cold
  outreach works without enabling floods.
- **Withdrawn friendship passes (2026-10-09).** Since passes v2 a pass can be
  taken back: the issuer's own signed-in socket sends `cert_revoke {serial}`
  and the relay keeps `friend_cert_revocations (issuer_fingerprint, serial,
  revoked_day)` so the pass stops counting at once. The fingerprint is BLAKE3
  keyed with the relay's machine-local secret (`data/erased-accounts.key`,
  the one the erased-accounts table uses, never in the backups) over
  `hum/withdrawn-pass/v1\n` plus the lower-cased key, so a copy of the
  database (a backup, a breach, a subpoena) cannot be checked against a list
  of known keys, and the two tables cannot be matched to each other. A row is
  that fingerprint, a random serial and the day; never who the pass was given
  to (only the two friends hold the pass). **Kept for good, account erase
  included:** a row names nobody, and deleting it would let someone who
  erased and signed up again with the same recovery phrase bring back every
  pass they had withdrawn. The person's own export still lists them (it
  computes their fingerprint). At most 4,096 per issuer. If the secret file
  is damaged, the relay records no withdrawal and counts every pass as
  withdrawn until it is fixed; if it is lost (a server moved without it), a
  new one is made and the earlier withdrawals stop matching, which brings
  those passes back, so it travels with `relay.db` and `backup.key`. A relay
  modified to log every pass presented could match a serial to its holder,
  but that same modified relay could log who writes to whom today, so this
  adds no new kind of exposure.
- **DM length no longer leaks.** Sealed DM plaintext is padded up to size
  buckets (256 / 1024 / 4096 / 16384 bytes) before encryption, so ciphertext
  length no longer distinguishes "ok" from a paragraph.
- **Message retention (server setting, and each room's own).** `message_keep_minutes`
  (default one year since 2026-12-24, BUG-469; 0 = keep forever; from one minute
  up) auto-expires public channel messages past the window, and a room an admin
  gave a time of its own (`channels.keep_minutes`, 2026-12-24) goes by that
  instead; #announcements comes set to forever, and pinned messages are always
  kept. Bounds how long even public history lingers, on the same maintenance
  sweep as the DM-mailbox TTL, which also runs at relay start and after every
  saved settings change, and every minute for rooms that keep a day or less:
  saving a shorter time deletes older messages at once and for good, as Server
  Settings says before you save. A sealed backup made earlier holds them until
  the backup is deleted, and a linked server keeps its copies by its own time
  (`docs/design/chat-channels.md` section 9).
- **The copy of your profile that linked servers keep shows only what anyone
  may see, and going unlisted withdraws it (2026-10-12, BUG-191).** Your own
  app signs the copy when the server asks, and a server keeps one only when
  that signature checks (`crates/humanity-protocol/src/profile_copy.rs`,
  `src/relay/handlers/profile.rs`). Pronouns, location and website are blank
  in it when you keep them for friends; name, bio, avatar, banner and links
  are public by design. No copy goes out until you list yourself (since
  2026-11-03, BUG-241: the directory switch is off until you turn it on).
  Going unlisted (the Private and Balanced tiers, or
  turning off the member-list choice on your profile) makes it a withdrawal,
  every field blank, signed by your app. It replaces the copy on every
  linked server that has it; a linked server that was down gets it when its
  link comes back; a server that never had your copy keeps no trace of it.
  Your key then answers "not found" at `/api/profile/{key}` there and here
  (here at once, before the withdrawal is even signed). Keeping a field for
  friends after it went out blanks it out there the same way. There is one
  copy per key across all linked servers, and the last one signed wins,
  wherever it was signed. Only your own key can sign, so a device that is
  offline signs at its next connect, and the desktop app signs nothing while
  its identity is locked. The copy never carries presence, IP addresses or
  DM metadata. Before 2026-10-12 no app signed a copy, so none ever left a
  server (every linked server refused unsigned ones); the unsigned copies a
  server stored then, which could hold fields kept for friends, are deleted
  when it first starts on the fixed build.
- **Erasing your account takes your profile off the linked servers (2026-10-12,
  BUG-191).** Your own erase carries a withdrawal of the copy of your profile
  that the servers this one is linked with keep, signed by your own app. The
  server passes it on before it erases (`handle_account_delete`, then
  `src/relay/handlers/profile.rs` `withdraw_on_erase`), and each linked server
  that holds your copy replaces it with the withdrawal: every field blank,
  nothing else. What it cannot reach, said plainly:
  - **An admin's erase.** Only your own key can sign a withdrawal, so when an
    admin erases your account (Server Settings > Members), your profile stays
    on the linked servers until you withdraw it yourself (go unlisted, or erase
    your own account, on a server where you still have one). The admin's
    confirm says so.
  - **A linked server that is not connected at that moment** keeps your copy:
    after the erase this server holds nothing of yours to send it when the link
    comes back.
  - **Your other devices' copies.** A device added with a link code has a key of
    its own, and its copy stays until that device withdraws it.
  - **An app that cannot sign** (the desktop app with its identity locked) sends
    the erase without a withdrawal; the erase still happens.
- **Transport IP privacy (opt-in).** An optional Tor v3 onion service
  (`scripts/tor-onion-setup.sh`, `docs/admin/tor-onion-service.md`) lets users
  reach the relay without revealing their IP at all — the honest answer to the
  wiretap-class exposure this document has flagged throughout. Additive; the
  clearnet endpoint is unchanged.

- **Encrypted DM attachments (2026-08-24).** A file or photo shared in a DM is
  now encrypted client-side (fresh AES-256-GCM key per file) BEFORE upload; the
  server stores only opaque ciphertext at a public URL (harmless without the
  key), and the key + nonce + metadata ride inside the sealed DM envelope as a
  `[[hum:file:v1]]` marker. The recipient decrypts the envelope, fetches the
  ciphertext, and decrypts it locally. This closes the gap where a "private" DM
  photo used to sit as readable bytes at a public URL, exposed to the operator,
  to anyone who obtained the URL, and to EXIF-style leakage. Public-channel
  uploads are unchanged (public is public). Web renders encrypted images inline;
  native encrypts on send and shows a labeled card on receive (full native
  inline decrypt is a tracked follow-up). Relay side: `?encrypted=1` upload
  mode stores an inert `.enc` blob, skipping format/EXIF handling on ciphertext.

Remaining honest limits after this arc: certificates in v1 didn't expire and
couldn't be server-side revoked (fixed 2026-10-09 by passes v2: still no end
date, by the operator's choice, but withdrawn at once on Unfollow); live traffic
analysis by an active wire observer on the clearnet endpoint is still a
mixnet problem the onion service sidesteps but doesn't universally solve;
group-chat attachments are not yet encrypted the way DM attachments are (a
follow-up once the pattern is proven on DMs).

## Game saves on your device: your own home, and one per server (2026-10-12)

Ship homes increment 6 gave every world its own game save (docs/design/ship-homes-and-logistics.md,
"Increment 6 as built"). All of them live on YOUR device, in the app's data folder
(`%APPDATA%\HumanityOS\` on Windows); no server keeps a copy.

- **Where they are.**
  - Your own home: `saves/offline_home.json`.
  - Each server you have played on, for each identity that played there:
    `saves/servers/<A>-<B>.json`, where A is the first 16 hex digits of the BLAKE3 hash of the
    server's address and B the first 16 hex digits of your public key (`crates/humanity-systems/src/persistence.rs`
    `slot_path`). The file NAME holds no address, so a listing of the folder does not say where
    you play. The file itself is plain JSON and does record the server's address (`server`) and
    where your home stood on its ship (`ship_place`: the ship's id and hash, and the plot), with
    everything else a save holds: your backpack, skills, credits, quests, body, crops, builds and
    so on. Anyone who can read your data folder can read it, as with every save.
  - Snapshots of each, as for every save: `backups/saves/<file name>/`, at most one every 15
    minutes, the newest ten kept, listed in Settings > Data > Save snapshots.
- **What the server keeps about your home there is unchanged:** the claim on your plot (the
  `game_plots` row, under your `did:hum:`), which a choice made with `game_choose_home` writes the
  same way a join does. Its answers to `game_home_request` name only your own plot and how many
  homes of each kind are free, and its log lines name the kind of home chosen or why a choice was
  refused, never a key or a plot.
- **The day you were last here, kept with your home (2026-12-24).** Beside the claim the server keeps
  the day, and nothing finer, on which you last signed in to it or were connected
  (`last_here_day`, `src/relay/storage/homes_away.rs`). It is there for one thing: when every home is
  taken and somebody asks for one, the home of whoever has been away longest goes to them, once that
  is more than the owner's number of days (30 unless they change it). It is kept also for somebody
  who hides their presence, is sent to nobody else and shown nowhere; your own export of your account
  has it. It goes with the home, and with your account.
- **If your home went to somebody else while you were away,** the server keeps that it did (what kind
  of home, and how many days the rule said) until you have one again, and what stood on it, whoever
  built it, packed for you with no end to the time. Erasing your account deletes all of it; so does
  the erase of whoever built a piece, for that piece.
- **Who may come into your home (2026-12-25).** If you open it to friends or to everybody, the server keeps that one word
  beside the claim (`game_home_guests`). It does not learn who your friends are: a friend's app shows the pass you gave them
  when it asks at the door, and the server remembers only until that friend leaves the shared world that they may step in. Homes open to
  everybody are named to everybody in the world, by address and never by whose they are. The word goes when you choose "Nobody", and with
  the home and the account. While it says "Everybody", the server also keeps the copy of your home that visitors are shown
  (`game_home_copies`): the house, what stands in it and what grows there, with no name of yours, nothing of what is in your cupboards
  and nothing of the rooms you keep closed. While it says "Friends", or somebody holds a permit of yours for it, that copy is sealed to
  those who may come in, and the server cannot read it. It is replaced when you change something, and deleted when you choose anew who may
  come in, when your app says that nobody is left whom it is for, when you lose or give up the home, and with the account.
- **That you ask to be let into the shared world** of a server that lets in verified people only (2026-12-31) is one `asks_in` row: your
  key, where you say you found the server, and when. The server's owner and admins read it with your name. It is deleted when you are let in,
  when an admin takes it off the list, when you are banned, when you erase your account, and after 30 days (`asks_kept_days` in
  `data/server/world_line.ron`). It is in your export.

- **Where your house stands on your plot (2026-12-31).** Gardens are open to walk through, so the server holds people who may not come in at the
  house. Your app tells it where the house stands, as rectangles on the plot and nothing about what is in it (`game_houses`). It is told to nobody,
  replaced when you build on, in your export, and deleted when you move, lose or give up the home, and with the account.
- **A bunk, or your place on the emergency transport list,** when no home is free, is one `game_waiting` row under the
  same id as a home's claim, deleted when you pick a home, leave the list or erase the account. `game_homes_by_day`
  keeps only each day's totals.
- **When your account on that server is erased** (by you or by an admin, finished or not), the app
  sets that server's save aside as soon as it is told: it renames the file beside itself to
  `<name>.erased-<yyyy-mm-dd>.json` (a second one the same day gets `-2`), and never deletes it
  (`crates/humanity-systems/src/persistence/live_save.rs` `set_aside_erased`, called from `src/gui/connections.rs`
  `account_erased_on_server`). Your own home becomes the live save, and signing up on that server
  again (Connect under the erase note) starts a fresh save there, because the old file no longer
  has the name the game looks for. Said plainly, what stays on the device:
  - **The set-aside file**, with everything it held, until you delete it yourself. The server's
    erase cannot reach it: the server never had it.
  - **Its snapshots**, which are not moved: they stay in `backups/saves/<name>/` until newer
    snapshots of a fresh save under the same name push them out (ten are kept), or you delete the
    folder.
  - **Your other devices.** Each sets aside its own copy only when it is told of the erase. The
    erasing device is told at once; another device is told when it next connects while that
    server still remembers the erase (up to `erased_accounts_ttl_days`, default 30; section
    "WHAT AN ERASE LEAVES BEHIND" above). A device that stays away longer is not told, and keeps
    its save for that server as it was.
  - **Your own home's save** is never touched by a server's erase.
- **A save this version cannot read** is set aside the same way (`<name>.unreadable-<ms>.json`) and
  a fresh one made; it is never deleted either.

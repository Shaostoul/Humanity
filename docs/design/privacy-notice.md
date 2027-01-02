# The privacy notice, the 404 page and the share previews

Status: built 2026-11-07 (operator, 2026-11-07, on the website checklist's four gaps: "Let's get
that done."). This document is the EVIDENCE behind the privacy policy people read: what the server
keeps, read from the code and the live server's configuration, with file and line, so the next
person who changes what is kept can see which sentence of the policy to change with it.

- The policy people read: [`docs/outreach/privacy_policy.md`](../outreach/privacy_policy.md), copied
  into the Library ("Your Privacy" shelf) by `node scripts/build-library.js`, and shown on the
  website at `/privacy` (`web/pages/privacy.html` renders the same file, `data/library/privacy_policy.md`).
- The law behind what it must say: [`docs/reference/findings/2026-11-07-privacy-notice.md`](../reference/findings/2026-11-07-privacy-notice.md).

**Checked against the code 2026-12-11:** every `path:line` citation in section 3 had drifted;
each now names its file and the function, constant or table instead (line numbers move with every
edit). Two cited files had moved (the old `src/relay/expiry.rs` is `src/relay/storage/expiry.rs`,
the old `src/relay/backups.rs` is `src/relay/storage/backups.rs`), and two facts changed: the per-address
connection count is now `src/relay/flood.rs`'s sign-in bucket, and "Body & Measurements" is kept
in a sealed file on the device since 2026-11-28 rather than only in memory (the policy already
says so). The values cited were re-read and still hold.

**Rewritten 2026-12-30** (the operator: "Review all the wording. Make sure the whos, whats, whys, wheres, and
hows are all explained."): every kept thing says what, why, who can see it and how long; calls, the shared
pages, votes, groups, copyright claims, the computer's parts, where the backups are, the desktop app's hourly
question to GitHub, and that a private message stays its 30 days after delivery (kept so by the operator the
same day) were missing. On a phone each table row is a card (`web/pages/privacy.html`). The emoji row left
section 3's list of outside services: they come from this server (`web/shared/emoji.js`).

## 1. Where it lives, in both apps

Native first: the desktop app's Library carries the policy on its "Your Privacy" shelf beside "Who
Can Read Your Messages" and "How Your Privacy Is Built". The website mirrors it: `/privacy` fetches
the same markdown file and draws it with `web/shared/markdown.js`, the renderer the website's
Library uses, so there is one text to keep true. The website links it from every page's footer
(`web/shared/shell.js`, the shared footer) and lists it in `/sitemap.xml`
(`data/site/public_pages.json`). A visitor without JavaScript gets a link to the plain text file.

## 2. The rule for changing what is kept

Any change to what the server or the website keeps, sends, or for how long, changes
`docs/outreach/privacy_policy.md` in the same piece of work, and the inventory below. The policy's
"Last changed" date moves with it, and the devlog says what changed (that is how the policy tells
people about changes, CalOPPA 22575(b)(3)).

## 3. The inventory (read 2026-11-07, at commit 8f3fe914c and on united-humanity.us, read only; the rows BUG-278 to BUG-285 changed brought up to date 2026-11-08)

### Logs on the server

| What | Where | Holds | Kept |
|---|---|---|---|
| nginx access log | `/var/log/nginx/access.log*` | The default "combined" format: IP address, time, the address asked for, status, size, referring page, browser name (no `log_format` anywhere in `/etc/nginx/`) | Rotated daily, 2 old files kept (`/etc/logrotate.d/nginx`: `daily`, `rotate 2`): about 3 days |
| nginx error log | `/var/log/nginx/error.log*` | Errors, with the IP address of the request | Same rotation, about 3 days; read by fail2ban |
| fail2ban | `/var/log/fail2ban.log*`, its database | The addresses it banned and why | Log rotated weekly, 4 kept (about 5 weeks); its database purges after 1 day; bans last 1 hour or 1 day (`/etc/fail2ban/jail.d/nginx.local`) |
| The relay's log (journald) | `/var/log/journal` | Since 2026-12-08: what happened, never who. No key, key prefix, name or IP address at sign-in, disconnect, joining, linking a device, calls or game joins; a refusal for too many identify attempts or new identities from one place carries a tag of the address under a random key kept in memory and replaced daily (`src/relay/client_addr.rs` `tag_for_log`; every line held to it by `tests/relay_log_privacy_lint.rs`). One exception: a game-world move correction names the first 16 characters of the player's key (`src/relay/handlers/msg_handlers.rs`, "Game: corrected"). Before 2026-12-08 it named keys and names on sign-in and disconnect and an IP address with a key prefix when a limit was hit | 14 days since 2026-12-09 (`/etc/systemd/journald.conf.d/90-humanity-retention.conf`, `MaxRetentionSec=14day`, installed by `scripts/provision-vps.sh` and checked at its end), and the disk guard still vacuums it to 200 MB (`scripts/humanity-disk-guard.sh`, `JOURNAL_MAX`); lines from before 2026-12-08 are gone by 2026-12-23 |

### The relay's database (`src/relay/storage/mod.rs`)

No table holds an IP address. The database, its log, the keys and every backup the relay makes are
readable by the relay's own account alone (0600, folders 0700), set at each start and by the unit's
`UMask=0077` (`src/relay/owner_only.rs`, BUG-285). Settings that drive expiry: `dm_mailbox_ttl_days` 30
(`src/relay/storage/server_settings.rs`, `default_dm_mailbox_ttl_days`), `message_keep_minutes` 525,600
(one year) since 2026-12-24, 0 = kept (`server_settings.rs`, `ROOM_MINUTES_DEFAULT`, BUG-469), and a room's own
time where an admin gave it one (`src/relay/storage/keep_time.rs`); the expiry pass runs at start, every 6 hours and after a settings
change (`src/relay/storage/expiry.rs`, its header and `run_expiry_sweeps_in`), and every minute for rooms that
keep a day or less.

| Data | About the person | Who can see it | Kept | Erase removes it |
|---|---|---|---|---|
| Membership, names, roles, status | Key, chosen name, role, joined, last seen, hide-presence | Members (hidden people shown offline, `src/relay/handlers/member_list.rs`, and left out of `/api/peers`, the live lists and the join announcement, BUG-278); the public directory only if listed (`src/relay/storage/members.rs` `MEMBER_DIR_VISIBLE`) | Until erased | Yes (`src/relay/storage/account.rs` `delete_account_in`) |
| Profile, signed profile | What the person fills in; friends-only fields kept back (`src/relay/storage/profile.rs` `public_field`) | Anyone, and copied to linked servers | Until changed or erased | Yes, and withdrawn from linked servers |
| Room messages, reactions | Key, name, text, time | Rooms open to anyone are public (`crates/humanity-protocol/src/chat_access.rs`, `ReadLevel::admits`); others members only | One year unless the owner set another time for the server or the room (0 = until deleted); pinned messages stay, and #announcements comes set to 0 (`src/relay/storage/keep_time.rs`) | Yes, and linked servers are asked to remove them |
| Pinned copies | A copy of the author's key, name and text | As the room | Until unpinned (`src/relay/storage/expiry.rs`, header: pins always kept) | Yes; a pin they made of another's message stays without their key (BUG-279) |
| Direct messages | Recipient key and a sealed blob; no sender (`src/relay/storage/dms.rs`, header) | Nobody; the server cannot open it | 30 days | Yes |
| Uploads | Key, file name, size; Files page title, description, licence, totals | Chat attachments: as the room they were posted in, a members-only room's to its readers alone (upload token or room ticket, `src/relay/upload_rooms.rs`, BUG-282), and every stored name carries 128 random bits; members-only Files: members; DM and group files sealed by the sender's app | Chat: until deleted or the role's keep count, and the picture and banner your own profile shows for as long as it does (`names_in_profile`, `src/relay/storage/uploads.rs`; drawn anew on your device before it goes, so without where it was taken); private sealed files: 30 days; unpublished Files: 1 day (`src/relay/storage/files.rs` `UNPUBLISHED_KEEP_MS`; private files by `dm_mailbox_ttl_days`, `expire_private_files_in` in `src/relay/storage/expiry.rs`) | Yes (`src/relay/storage/account.rs` `delete_account_in`) |
| Encrypted settings sync (`user_data`) | Notes, to-dos, garden, settings, sealed with a key from the recovery phrase; never sent or kept unsealed (`web/chat/app.js` `encryptSyncData`, the relay's `is_sealed_sync_blob`, BUG-283) | The person | Until erased | Yes, and exported (BUG-279) |
| Computer specs (`system_profiles`) | OS, CPU, GPU, memory, only when the person presses Save | The person | Until the person deletes it | Yes, and exported (BUG-279) |
| Vault backup | Sealed by the person's app | Nobody else | Until erased | Yes |
| Block list (`block_lists`, 2026-12-24) | Whom the person has blocked, sealed with a key from the recovery phrase; the server sees that there is a list, when it changes, and its size to the next power of two (`src/relay/storage/block_lists.rs`) | The person | Until erased | Yes, and exported |
| Push subscriptions | The browser's push address and keys (the `push_subscriptions` table in `src/relay/storage/mod.rs`) | The server | Until the push service says it is gone, a 404 or 410 (`src/relay/push_send.rs` `send_push_notification`) | Yes |
| Key cards | The public key others seal messages to | Anyone, and linked servers | Until erased | Yes here; linked servers keep theirs |
| Bans, mutes | Key, name, reason | Admins | Kept, on purpose (`src/relay/storage/account.rs`, the test `sanctions_are_visible_in_the_export_and_survive_erasure`) | No, by design |
| Reports, copyright requests | Who reported whom, why; a claimant's name and contact | Admins | 90 days after the decision (`src/relay/storage/reports.rs` `REPORT_KEEP_DAYS_AFTER_DECISION`, `takedowns.rs` `TAKEDOWN_PERSONAL_KEEP_DAYS`) | The reporter is blanked |
| Bug reports | Key, name, browser name and window size, page | The report: anyone (`GET /api/bugs`); who sent it and from where: admins and moderators alone (`POST /api/bugs/details`, signed; `src/relay/api.rs` `bug_to_json`, BUG-280) | Kept | Unnamed: key, name, browser and page taken out; their votes removed (BUG-279) |
| Boards (tasks, comments, listings, trades, streams, skills, reputation) | Keys, names; listings a place and payment methods | Mostly public | Kept | Yes: their tasks, comments, listings, reviews, trades and orders, skills and verifications, streams and stream chat, reputation; someone else's finished trade, project, room or reputation event stays without their key (BUG-279) |
| Signed objects, P2P groups, votes | Author key; for groups the name, members, who posted when (text sealed) | Other objects: anyone (`GET /api/v2/objects`). A group's objects and its projection: its members alone, each read signed (`POST /api/v2/groups...`, `src/relay/api_v2_objects.rs` `is_group_object`, BUG-284). The server and linked servers can read a group's name, members and posting times (BUG-261) | Kept | Yes here: their objects, a group they started (closed, with its messages), their place and messages in others' groups, votes on open decisions; votes on closed decisions and their proposals stay; linked servers keep their copies (BUG-279) |
| Game | Plots, built pieces, quests, progress | Other players | Until erased | Yes |
| Erase records | A keyed fingerprint (never the key) and a day | The server | 30 days (`src/relay/storage/erased_accounts.rs` `DEFAULT_TTL_DAYS`, the setting `erased_accounts_ttl_days`) | Written by erase |
| Federation outbox | Copies of frames sent to linked servers | The server, linked servers | 10,000 rows or 7 days | The person's frames are scrubbed |
| Who runs this server (`server_settings.operator`, 2026-11-30) | What the OWNER chose to publish: a name (theirs or a group's), one contact address, the country, the regulators, the day saved | Anyone (`GET /api/server-operator`, the privacy and rules pages) | Until the owner changes or clears it (`src/relay/storage/server_operator.rs`) | Not by an account erase (nobody can erase the owner); the owner clears it by saving it empty |

In memory only, never written: rate-limit buckets per address (`src/relay/ip_limit.rs`), sign-in
attempts and sockets opening per address (`src/relay/flood.rs`, `addr_sign_ins`, the bucket that
replaced the old 60-second count in relay.rs; an address's entry is swept once it has been quiet
for 2 minutes and the table is full), the keys made from one address for 1 hour
(`src/relay/handlers/sign_ups.rs` `NEW_ID_WINDOW_SECS`), the Files page's view and download marks (a keyed hash under a key drawn
fresh each day, forgotten at midnight; only the totals are written, `src/relay/files_counts.rs`, header), call
forwarding addresses for at most 12 hours (`src/relay/call_forwarder.rs` `MAX_ALLOCATION_AGE`).

### Copies

| Copy | How often | Kept | Where | Sealed |
|---|---|---|---|---|
| Database backup | Every 30 minutes | 15 (about 7.5 hours) | The server (`scripts/humanity-backup-db.sh`, `KEEP`) | Yes |
| The relay's own backup | Every 6 hours | 5 (about 30 hours) | The server | Yes |
| "Back up now" | When an admin presses it | 10, no age limit (`src/relay/storage/backups.rs` `MANUAL_BACKUPS_KEPT`) | The server | Yes |
| Continuous backup | Every 10 seconds | 72 hours by default | The linked server (public.guide) | Yes; that server sees only names, sizes, times |
| The operator's pull | Every 6 hours | 60 (about 15 days) | The operator's own computer | Yes, and he holds the key |

Erasure does not reach the copies; erased data leaves them as they rotate (about 15 days for the
pull, and never for an admin's manual copies until he deletes them). Uploaded files are not in any
copy (the scripts copy only the database).

### What the browser contacts besides this server

| Who | Pages | When |
|---|---|---|
| github.com (Releases) | Download | Only when a download button is pressed: the button is the release file's own address there (`web/pages/download-app.js`). The newest version, its files and their sizes come from this server's `/releases/manifest.json`; no page asks api.github.com (BUG-281, `scripts/tests/no-github-web.test.js`) |
| The browser maker's push service | Any page where the person turned notifications on | Each push (sealed; it sees size and time) |

**"Check a coin" goes through this server** (`src/relay/coin_check.rs`). So this server is told which coin is looked
at, and the Solana server it asks sees this server's network address, not the person's. Who asked is never written down.
A server whose owner named a Solana server of their own also keeps which coins were looked at in the last 30 days, with what
they traded for, so that a chart of their past can be drawn (`src/relay/coin_trades.rs`): the coin and the day, no person.

No cookies are set by the website, nginx or the relay. The browser keeps the person's own data in
its storage: the identity (`humanity_key_backup`, in plain form until a passphrase is set, and only
sealed with the passphrase from then on, `web/shared/key-store.js`), the private profile (`humanity_profile_full_v1`), DM history in IndexedDB
(sealed), notes and settings.

### The desktop app

By itself it sends: the update check to `api.github.com` (user agent `HumanityOS-Updater`, no
identity, hourly by default, `src/updater.rs` `fetch_releases`, the choices in `data/updater/check_every.json`) and whatever the person sends to the server(s) they
chose. No telemetry and no crash reports (none in `src/`). Off unless turned on: live weather from
NASA (`live_weather`, off by default in `src/gui/settings_state.rs`), Epic game covers, the readable web. On the device only: the
identity vault, DM history, notes, calendar, saves. **No health or body data leaves the device**:
"Body & Measurements" is kept only on the device, in a file sealed with a key from the recovery
phrase, never sent (`src/gui/private_profile.rs`, since 2026-11-28, BUG-427; until then it lived only
in memory); vitals and food in the game are the game character's.

### Calls

STUN and a room-scoped forwarder run inside the relay (`src/relay/call_forwarder.rs`, header);
credentials are scoped to one call and last an hour (`src/relay/call_credentials.rs` `CREDENTIAL_TTL_SECS`); the forwarder
relays sealed media and keeps addresses in memory only. The default call mode on both apps relays
through the person's own server; Google or Cloudflare are asked only when the person picks it
(`data/net/call_connection.json`).

## 4. Known gaps the policy names

The policy says these out loud, because it may say nothing the code does not back. Each is a bug
to fix; when one is fixed, the policy's line goes.

- BUG-261: the server that carries a P2P group, and its linked servers, can read the group's name, its
  members and who posted when (not what was said). Since BUG-284 (2026-11-08) only the group's
  members can ask for any of it.

## 5. The 404 page

`web/pages/404.html`: plain words for a newcomer ("This page is not here"), theme tokens only,
words by key, and a way on (the front door, the Library, How-to, Chat). nginx serves it for any
missing address (`error_page 404 /404.html;` in `scripts/nginx/humanity.conf`, the page `internal`)
and no longer names its version (`server_tokens off;` in every server block). nginx's own errors
from the relay's routes (`/api/`, `/uploads/`) pass through untouched: there is no
`proxy_intercept_errors`, so the apps keep reading the relay's JSON errors.

How the change reaches the live server: it does not, by itself. The deploy (`.github/workflows/deploy.yml`)
syncs the web root (`scripts/sync-web-root.sh`, which copies `404.html` with the other pages) but
never touches nginx; `scripts/provision-vps.sh` installs `humanity.conf` only when a server is first
set up. The live config is a hand-edited file (`/etc/nginx/sites-enabled/humanity` is a plain file,
not the usual link), so the operator applies the lines by hand (the commands are in BUG-277).

**The desktop app has no 404 page, and needs none:** it has no addresses to mistype. Its pages are
chosen from the menu, and a page that does not exist cannot be asked for. (Dual-UI parity: this is
the "no, and why" half.)

## 6. Descriptions and share previews

Every page people can reach carries a one-sentence description (what the page is FOR) and a share
preview (`og:title`, `og:description`, `og:image`, `og:url`, `og:type`, `twitter:card`), because
social sites and search engines read the page's HTML without running its scripts, so the tags
must be written into each page. One generator writes them: `node scripts/gen-page-meta.js` reads
`data/site/page_meta.json` (which pages, their address, their description key, a better picture if
a page has one) and `data/i18n/en.json` (the words), and rewrites the marked block in each page's
`<head>`. `scripts/tests/page-meta-web.test.js` fails when a page is missing from the list, when a
listed page lacks a title, a description or a share tag, or when a block differs from what the
generator would write. The desktop app has no equivalent: it is not crawled or shared by address.

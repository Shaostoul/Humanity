# The Files page's server half: what the relay stores, its limits, takedowns and resumable uploads

**Status (2026-12-11):** built. Increment 1 of the Files page (called the Media page until
2026-10-19) and resumable uploads on 2026-10-11, its follow-ups and round 3 and 4 fixes the same
week, round 5 (items of up to 20 files, licences, counters, each item's own page) on 2026-10-12,
"Report a copyright problem" and the public takedown log on 2026-10-13, video posters on
2026-11-06, members-only room files on 2026-11-07 (BUG-282). A setting that promised public
visitors previews only, and enforced nothing, was removed on 2026-12-15 (BUG-525, section 6).
Checked against the code 2026-12-15 for that setting. Pieces and swarms for big files are a
direction, mostly unbuilt (section 7).
**Code:** routes `src/relay/files.rs`, `files_edit.rs`, `files_ticket.rs`, `files_takedown.rs`,
`files_counts.rs`, `files_page.rs`, `files_licences.rs`, `files_wire.rs`, `resumable.rs`,
`upload_rules.rs`, `upload_limits.rs`, `upload_rooms.rs`, `poster.rs`, and `api.rs`
`upload_file`; storage `src/relay/storage/files.rs` (with its children `files_items.rs` and
`files_extra.rs`), `uploads.rs`, `upload_sessions.rs`, `upload_counts.rs`, `private_files.rs`,
`takedowns.rs`.
**Data:** `data/files/labels.json`, `data/files/licences.json`, `data/files/kinds.json` (the
desktop's); role limits and server settings in the relay database.
**Related:** [files-page.md](files-page.md) (the page itself, both apps),
[files-showcase.md](files-showcase.md) (the full design log, rounds 1 to 5, written before the
rename, so it uses the old Media names), [file-transfer-at-scale.md](file-transfer-at-scale.md)
(pieces, swarms and fair shares), [desktop-network-client.md](desktop-network-client.md),
[calls-and-voice-rooms.md](calls-and-voice-rooms.md) (the forwarder that carries device-to-device
files), [court-orders-and-removals.md](../admin/court-orders-and-removals.md),
[storage.md](../ai/storage.md) (the relay's schema).

## 1. What it is for

A server holds files people share with it: pictures and files posted in chat, the server's Shared
Files list, and the Files page, where people publish items (a title, a description, up to 20 files
and a cover, a licence) for the server's members or for everyone. The relay decides who may
upload, how much, where each file lives, who may read it, and how a rights holder gets an item
taken down, with every refusal said in words a person can act on.

It is not a general cloud drive: private files (from DMs and P2P groups) are sealed on the
sender's device and leave after the mailbox lifetime, and a big file between two people goes
device to device through the call forwarder without ever being stored.

## 2. How it works

### 2.1 Shelves and folders

Every stored upload is a row of `user_uploads` with a shelf number (`shared`):

| Shelf | What | Kept how long |
|---|---|---|
| 0, chat | a file posted in a chat line, and a private conversation's sealed `.enc` blob | public chat files: the newest `max_uploads_kept` per person (the keep-N FIFO, role setting, 4 by default); `.enc` files: out of the FIFO, deleted after `dm_mailbox_ttl_days` (default 30) |
| 1, Shared Files | a file shared to the server's list | until removed |
| 2, Media (`MEDIA_SHELF`) | a Files page upload, waiting or published | waiting: 24 hours (`UNPUBLISHED_KEEP_MS`), then deleted; published: until removed |

The files themselves sit in four folders (`storage/files.rs` `Folders`):

- `data/uploads`: public, served at `/uploads`. Since BUG-282 a stored name carries 128 random
  bits, and a file posted in a members-only room is bound to that room and served only to people
  who may read it (`upload_rooms.rs`, with `POST /api/uploads/room-ticket`).
- `data/media-members`: members-only items. Nothing serves it except `GET /api/files/file/{id}` to
  a member and the data-file routes to this server's admins (BUG-206).
- `data/media-waiting`: Media uploads not yet published, so nothing is at a public address before
  the person chose who sees it.
- `data/uploads-resume`: resumable uploads gathering their pieces (`<id>.part`); survives a restart.

None of these is tracked by git, so none reaches the website's copy (a test in
`storage/files_tests.rs`).

### 2.2 One upload, step by step

Two routes take files, `POST /api/upload` (`api.rs` `upload_file`, one request up to 1 GB,
`UPLOAD_HARD_CEILING`) and the resumable upload (2.4). Both call the same rules in
`upload_rules.rs`, so a file one refuses cannot slip in through the other:

1. `token_key`: the session's upload token (handed out in the person's own `peer_list` entry,
   sent in `X-Upload-Token`) names the person.
2. `uploader_role`: their role may upload at all.
3. `check_type`: the name and declared type against `ALLOWED_TYPES`, `ALLOWED_EXTENSIONS` and
   `BLOCKED_EXTENSIONS` (an encrypted blob skips the blocked-extension check: it is ciphertext).
4. `sharing_check`: the server's picture and file sharing switches, with the role's own.
5. The allowance (`upload_counts`): the role's bytes per UTC day (`max_upload_mb_per_day`) and
   uploads per clock hour (`max_uploads_per_hour`), answered with 429 and when it resets.
6. Room: the chat total (`max_total_upload_mb`, default 500), or the Media budget and the
   person's share (`media_room`), or the private files a person may hold (`private_room`,
   `max_private_held_mb`), checked under one lock in `store_upload`.
7. `finish_picture_as` / `finish_file_as`: a picture's magic bytes are checked and its hidden
   details (location, camera) stripped; where a video was filmed is removed in place (BUG-190).
   The person may keep a file's details only with a fresh signature over that very file (the
   upload's keep choice; algorithm in [cryptography.md](../reference/cryptography.md), "Keeping a
   file's hidden details").
8. A video posted in chat may carry a small JPEG poster in the same request (`poster.rs`), checked
   and cleaned, never with an encrypted upload.

### 2.3 Publishing, reading and editing an item

- `POST /api/files` publishes an upload as an item (`publish_core`): a title (120 characters), a
  description (2,000), a category, labels from `labels.json`, a licence (default
  `all_rights_reserved`) and who sees it. A chat or Shared Files file can be published too; the
  item remembers where it came from (`from_shelf`) and removing the item gives it back there.
- `GET /api/files` (or `POST /api/files/list`, because a signature in a URL is about 10 KB and a
  proxy refuses it) lists items: public ones to anyone while `media_visibility` is `public`;
  members-only ones, and everything on a members-only server, only to a signed request from a
  member (purpose `media_list`). Sort by newest, most picked or most downloaded, paged by cursor.
- A members-only video or download is reached through a ticket (`files_ticket.rs`): an address
  for one file that works for ten minutes (`TICKET_LIFE`) and says nothing about the session, so
  the upload token never lands in a browser's history or the server's logs.
- Items hold up to 20 files (`ITEM_FILES_MAX`) and a cover (`files_edit.rs`: add, remove, rename,
  cover); `POST /api/files/edit` changes the words, category, labels, licence and "Offer this for
  the game". Only the uploader changes a licence or the game tick (a licence is the rights
  holder's grant); an admin edits the rest; a moderator edits nothing. Each licence choice is kept
  with its signature (`media_licence_log`). Only CC0 and CC BY 4.0 let an item be offered for the
  game.
- People pick others' items (`media_picks`, 1,000 each); an admin features an item (main shelf or
  its category), and an admin or a moderator can keep one on the server.
- Views and downloads are counted once a person a UTC day (`files_counts.rs`): whether a person
  was counted is a keyed mark held only in memory, the key replaced at UTC midnight, and only the
  totals are written.
- `GET /files/{id}` serves the website's Files page with the item's Open Graph tags, and
  `/api/files/preview/{id}` the picture a social site shows, only for a public item on a public
  page; anything else gets the same bare page, so a crawler learns nothing more than a visitor.

### 2.4 Resumable uploads

`resumable.rs` (2026-10-11), the approach of the open tus protocol with a small wire format of our
own, so neither app needs a library:

- `POST /api/upload/resumable` starts a session (`{filename, size, content_type, media: 1,
  blake3?, keep_metadata?}`) after the same checks as a single upload, plus room in the Media
  budget counting uploads already in progress, and at most 3 open sessions a person.
- `PATCH /api/upload/resumable/{id}?offset=<n>` sends the next piece, at most 8 MiB
  (`CHUNK_MAX`). A piece is written and synced before the offset is stored, so after a crash the
  file can only be longer than the offset, and start-up reconciliation cuts it back.
- `GET` asks how far it got; `DELETE` cancels and removes everything.
- At the end: the role and switches again, the BLAKE3 hash if one was given, the picture strip,
  and the room under its lock. If the room has gone (an admin lowered the budget), the finish is
  refused (507) and the session is kept for a day, so the person does not send gigabytes twice.
- A session belongs to the person's key, not the connection (tokens change on every reconnect);
  another person's token gets 404, as if it did not exist. Idle sessions end after a day.
- The largest Media file is the role's `max_media_file_mb` (0 = up to the person's share), never
  over 64 GiB (`SIZE_CEILING`).

### 2.5 Takedowns

`files_takedown.rs` and `storage/takedowns.rs` (2026-10-13): anyone, signed in or not, can report
that an item is their work shared without permission (`POST /api/files/takedown`: optional name and
contact, a required statement, a ticked good-faith box), at most 3 a UTC day from one address and
100 from everyone. Admins see open reports through a signed read and decide once, removed or kept,
with a note (`POST /api/files/takedown/decide`); "removed" uses the page's own remove path. Every
decision goes into the public log (`GET /api/files/takedowns`, up to 500): the item, its title only
if it was public, the dates, the outcome and the note, never who reported. The reporter's name,
contact and statement are blanked 90 days after the decision (`TAKEDOWN_PERSONAL_KEEP_DAYS`).
Members can also use the in-app Report with the reason `copyright`.

### 2.6 What is not stored: big files device to device

A big file between two people is not uploaded. The sender mints a file pass, the receiver dials
the sender, both get forwarder credentials scoped to that one transfer, and the bytes go over a
WebRTC data channel in pieces of 256 KiB (`PIECE_SIZE`, `src/net/file_offer.rs`), each checked
against its BLAKE3 hash, resumable after a
drop (`src/net/file_transfer.rs`, `file_link.rs`). The server only forwards, counting each
person's bytes against their role's `max_forwarded_mb_per_day` (default 2048, Admin 0 = none) in
memory. The relay's half (2026-10-11) is the file-pass check in `handlers/reach.rs`
(`file_pass_of`) and `call_credentials.rs`; see [calls-and-voice-rooms.md](calls-and-voice-rooms.md)
section 2.3.

## 3. Data and modding

- **`data/files/labels.json`**: the content labels an item may carry (Spoiler, Flashing lights,
  Graphic); a labelled item stays hidden until clicked. Read once at relay start
  (`files.rs` `labels`): edit and restart the relay.
- **`data/files/licences.json`**: each licence's official name, deed link and one plain line,
  which licences allow "Offer this for the game", the facts shown before a Creative Commons
  licence is saved, and the hosting paragraph beside Add to Files. Read once at relay start
  (`files_licences.rs`, the data folder's copy first, else the copy built into the exe, with a
  log line); both apps take the words from the server's answer, so an operator edits them in one
  place. Facts behind them: [the licences finding](../reference/findings/2026-10-12-media-item-licences.md).
- **`data/files/kinds.json`**: the item kinds' names and marks, read by the desktop's Files page;
  the ids must match the relay's `KINDS` (`picture`, `video`, `model`, `home`, `file`), held by a test. `home` is a
  copy of a home (a `.home` file, 2026-12-25, [home-showcase.md](home-showcase.md)), taken only when it reads as one.
- **Role limits** (Server Settings, relay `roles` table, `storage/roles.rs`): `max_upload_mb`
  (chat file, default 5), `max_uploads_kept` (4), `max_media_file_mb` (0 = up to the share,
  at most 64 GiB), `max_private_file_mb` (6, between 1 and 1 GB), `max_upload_mb_per_day` (100;
  Admin 0 = none), `max_uploads_per_hour` (20), `max_private_held_mb` (30),
  `max_forwarded_mb_per_day` (2048). These are the fallback defaults for an unknown role; the
  built-in roles are seeded with their own values in `storage/mod.rs`.
- **Server settings** (`storage/server_settings.rs`): `media_visibility` (`public` or `members`),
  `media_budget_mb` (2,048), `media_per_person_mb` (512), `max_total_upload_mb` (500, chat files),
  `dm_mailbox_ttl_days` (30).

## 4. Interfaces

- **HTTP routes** (`src/relay/mod.rs:1440-1497`, all behind the `uploads` feature):
  `/api/upload`, `/api/upload/resumable[/{id}]`, `/api/uploads` (Shared Files list),
  `/api/uploads/delete`, `/api/uploads/room-ticket`, `/api/files` and `/api/files/list`,
  `/categories`, `/remove`, `/file/{id}`, `/ticket`, `/visibility`, `/pick`, `/unpick`,
  `/picks[/{key}]`, `/mine`, `/keep`, `/feature`, `/suggest`, `/suggestions[/decide]`, `/usage`,
  `/edit`, `/item-files/{add,remove,rename,cover}`, `/viewed`, `/download/{id}`, `/preview/{id}`,
  `/takedown`, `/takedown/decide`, `/takedowns`, `/takedowns/open`, and the page `/files/{id}`.
- **Signed writes** use the Dilithium3 request signature over a purpose naming the act and the
  item (`media_edit:<id>:<hash>`, `media_takedown:<id>:<outcome>` and so on), checked by
  `files.rs` `check_signed`.
- **Callers**: the desktop's Files page (`src/gui/pages/files/`, its HTTP in `api.rs` and
  `api_items.rs`) and chat attach step (`src/gui/pages/chat/attach_send.rs`); the website's
  `files.html` and its scripts. The page side is [files-page.md](files-page.md).
- **Background**: the expiry pass (`storage/expiry.rs`) deletes unpublished Media uploads, idle
  sessions, expired private files and takedown reporters' details.

## 5. Rules that must stay true

- **One set of upload rules for both routes** (`upload_rules.rs`). `upload_rules_tests.rs`,
  `api_upload_tests.rs`, `resumable_tests.rs` and the round files.
- **Nothing members-only is at a public address**, before or after publishing; tickets, never the
  token, in an address. `files_tests.rs`, `upload_rooms_tests.rs`, `scripts/tests/private-files-web.test.js`,
  `room-files-web.test.js`.
- **A licence is the rights holder's**: only the uploader changes it. `files_edit_tests.rs`.
- **The public takedown log never names or reaches the reporter.** `files_takedown_tests.rs`,
  `takedowns_tests.rs`, `scripts/tests/files-takedown-web.test.js`.
- **Nothing about who viewed outlives the day.** `files_counts_tests.rs`.
- **Every refusal says what to do** (`FilesError::Refused` with a `Refusal`).
- **A crawler learns nothing a visitor cannot.** `files_page_tests.rs`.

## 6. Limits and known gaps

- **Public visitors get the originals.** Whoever a page is public to gets each file whole from
  `/uploads/`; there are no smaller copies to give them instead. A "Public visitors get previews
  only" tick (`media_public_previews_only`, on by default) promised otherwise while no serving
  code read it; the tick and its stored setting were removed from both apps and the relay on
  2026-12-15 (BUG-525). Previews for the public wait on the smaller copies planned as increment 4
  in docs/design/files-showcase.md ("Increments", and B3 under "Increment 2 follow-ups").
- **The type lists are code**: `ALLOWED_TYPES`, `ALLOWED_EXTENSIONS` and `BLOCKED_EXTENSIONS` in
  `upload_rules.rs` are constants, so a server's operator cannot change what is accepted without a
  rebuild. Suggestion (mine): move them to a data file under the "Moddable with a text editor" rule.
- **The day counts of views, downloads and forwarded bytes live in memory**, so a restart can
  count a person twice that day (an overcount by one, never a record of who).
- **Storage is one server's disk.** Budgets cap it, but nothing spreads a popular file's traffic
  (the million-user question in file-transfer-at-scale.md).
- **files-showcase.md still names the pre-rename code paths** (`storage/media.rs`, old page file
  names); it is a design log and is not being rewritten.
- **The direct device-to-device path between friends is not built**: every transfer goes through
  the forwarder (`webrtc::DIRECT_CONNECTIONS` is false).

## 7. What is next

From [file-transfer-at-scale.md](file-transfer-at-scale.md), "Order of work" (a direction written
2026-10-11, not scheduled in PRIORITIES), with what is built now:

1. The near increments (per-person caps, the 30-day expiry of private files, the device-to-device
   transfer with the receiver accepting): **built** (2026-10-11).
2. Pieces checked one by one so a transfer can resume from anyone: **half built**. Device-to-device
   transfers already hash every piece and resume after a drop, but only from the one sender;
   resumable uploads check one hash at the end.
3. Group swarms, 4. fair shares that follow the pool, 5. public seeding and a contribution ledger:
   not built.

The page's own open work is in [files-page.md](files-page.md).

## 8. Where to look

- `src/relay/files.rs`: listing, publishing, removing, picks, features, keep, visibility,
  `store_upload`, `media_room`, `check_signed`.
- `src/relay/files_edit.rs`, `files_wire.rs`, `files_licences.rs`, `files_counts.rs`,
  `files_page.rs`, `files_ticket.rs`, `files_takedown.rs`: round 5, tickets, takedowns.
- `src/relay/upload_rules.rs`, `upload_limits.rs`, `upload_rooms.rs`, `poster.rs`, `api.rs`
  (`upload_file`, `list_shared_uploads`): the upload path.
- `src/relay/resumable.rs`, `src/relay/storage/upload_sessions.rs`: resumable uploads.
- `src/relay/storage/files.rs` (`Folders`, the six tables), `files_items.rs`, `files_extra.rs`,
  `uploads.rs`, `upload_counts.rs`, `private_files.rs`, `takedowns.rs`: storage.
- Tests: `src/relay/files_*_tests.rs`, `resumable_*_tests.rs`, `upload_*_tests.rs`,
  `poster_tests.rs`, `src/relay/storage/files_*tests.rs`, `takedowns_tests.rs`;
  `scripts/tests/files-web*.test.js`, `server-files.test.js`, `private-files-web.test.js`,
  `room-files-web.test.js`, `upload-clean-web.test.js`, `upload-keep-web.test.js`.

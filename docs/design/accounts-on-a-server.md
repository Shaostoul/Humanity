# Accounts on a server: a key you hold, a name the server remembers

**Status (2026-12-11):** built. The key is made and kept on the person's own device (post-quantum
identity live since 2026-05-20); signing in answers a challenge that names the server (the audience,
since 2026-11-21); the first proven sign-in makes the member row (an open server). New members are
hidden from presence lists (2026-08-23) and out of the public directory until they choose it (BUG-241,
2026-11-03). Export and erase are self-service (2026-08-23); an erase is remembered so an offline
device is not signed up again by itself (BUG-135, 2026-10-04); an admin can erase someone else
(2026-10-10). Several devices per account: the same recovery phrase on each, or a link code (both
older than the March 2026 restructure). Roles are data (v0.239). **Planned, not built:** keys of
their own per device ([dm-forward-secrecy.md](dm-forward-secrecy.md),
[client_side_identity_keys.md](client_side_identity_keys.md)), devices backing each other up
([device-mesh.md](device-mesh.md)).
**Checked against the code 2026-12-21** (sections 2.2 and 2.7: the name you go by, changing it and
replacing the account on a device).
**Code:** `src/relay/relay.rs` (the sign-in), `src/relay/handlers/sign_ups.rs`,
`src/relay/handlers/account_erase.rs`, `src/relay/storage/account.rs`,
`src/relay/storage/erased_accounts.rs`, `src/relay/storage/members.rs`, `src/relay/storage/roles.rs`,
`src/relay/handlers/names.rs`, `src/relay/storage/names.rs`; desktop `src/net/identity.rs`,
`src/gui/pages/settings.rs`, `src/gui/pages/own_name.rs`, `src/gui/pages/own_profile.rs`; website
`web/chat/crypto.js`, `web/chat/app.js`, `web/chat/chat-my-name.js`, `web/chat/chat-privacy.js`,
`web/pages/settings-account.js`.
**Data:** server settings (`erased_accounts_ttl_days`, `erased_accounts_cap`), the `roles` table,
`data/admin/actions.json` (the admin actions). **Related:** [server-owner.md](server-owner.md),
[roles-system.md](roles-system.md), [direct-messages.md](direct-messages.md),
[key-cards.md](key-cards.md), [privacy-notice.md](privacy-notice.md),
[blocking-and-safe-mode.md](blocking-and-safe-mode.md) section 10i,
[server_federation.md](../network/server_federation.md) (profile copies between servers). Replaces
`docs/design/server-membership.md` (deleted), which described routes and a "home server" that do not
exist.

## 1. What it is for

HumanityOS has no sign-up. Nobody hands a company an email address, a phone number or a password.
A person's account is a key on their own device, made from a 24-word recovery phrase; the recovery
phrase is the only way back in if every device is lost. A server is a place that person visits. It
remembers what they chose to leave there (a name, a profile, their posts) and forgets what it does not
need. There are no home servers: the same key signs in anywhere, and each server it signs in to is an
account on that server.

This document says what "an account on a server" means in the code: how the key is made, what
happens at the first sign-in, how several devices share one account, how roles work, and how a person
takes their data out or erases it.

## 2. How it works

### 2.1 The key, on the device

- The recovery phrase is BIP39, 24 words, 32 bytes of entropy (the "seed"). The chat identity is a
  Dilithium3 / ML-DSA-65 key pair derived from it, its public key (3,904 lowercase hex characters) is
  the account's name to every server, and the Kyber768 / ML-KEM-768 key DMs are sealed to is derived
  the same way (desktop `src/net/identity.rs`, website `web/chat/crypto.js`; the derivations and
  their domains are in [cryptography.md](../reference/cryptography.md)).
- The desktop keeps the seed in `identity.json` in its data folder, encrypted with the person's
  passphrase (the vault: AES-256-GCM, PBKDF2-SHA-256 at 600,000 rounds), and nothing derived from it
  is stored ([storage.md](../ai/storage.md), "The desktop's data folder"). The website keeps its own
  copy in the browser.
- "Restore from recovery phrase" makes the same key on any device. Friends can hold pieces of the
  phrase: [recovery-through-trusted-people.md](recovery-through-trusted-people.md).

### 2.2 Joining a server: the first sign-in

There is no join request and no `/api/join` route. Connecting is joining. The desktop keeps the
servers a person uses in its settings (`saved_servers`, `src/config.rs`); the website signs in to the
server that served it.

1. The app opens a WebSocket and sends `identify` (`RelayMessage::Identify`, `src/relay/relay.rs:673`):
   the public key, the display name, its key card, and optionally a `link_code`, an `invite_code` and
   `sign_up_again`.
2. The relay answers `identify_challenge` with a fresh 32-byte nonce (and, while it is busy, a puzzle
   for newcomers: [flood-defense.md](flood-defense.md)). The app signs `hum/identify/v2`, the address
   it opened, the nonce and its key, and returns `identify_response`. The relay checks it in
   `audience::verify_identify`. Until then the socket is nobody.
3. **An erased key** this relay remembers (section 2.6) is told `account_erased` and closed, unless the
   person pressed Connect (desktop) or Enter (website), which sends `sign_up_again`
   (`sign_ups::erased_at_identify`).
4. **New keys per address**: at most 5 new identities an hour from one connection's address
   (`sign_ups::new_identity_capped`, `NEW_ID_MAX_PER_IP`); a returning key is never counted.
5. **A link code** registers this new key under an existing name (section 2.4).
6. **The name**: 1 to 24 letters of any one alphabet, digits, `_` or `-` ([names.md](names.md), with
   lookalikes of a name held here refused); the app's and server's own names are reserved; a banned key is refused here. A free name is registered to this key (`registered_names`); a name
   another key holds is refused with words. While registration is locked (`/lockdown`, or the
   automatic lockdown when no moderator is online) a new name needs an `invite_code` from a moderator
   or admin. By default registration is open (`REGISTRATION_DEFAULT_OPEN`, on unless the server's
   environment turns it off; when on, a saved lockdown is cleared at start and the automatic one never
   happens). **An offered name only ever names a key that has none here.** A key this server already
   knows signs in under its own current name whatever the app offers (section 2.7), so an old name
   saved on a second device undoes nothing.
7. **The member row** (`sign_ups::join_as_member`): a first sign-in writes `server_members`
   (`joined_at`, `hide_presence = 1`); a returning member's `last_seen` is updated, and the row's name
   only when it holds none of theirs. Bots,
   viewers, test clients and placeholder names ("Anonymous", "Player") get no row.
8. **The key card** is kept if it checks out and names this key (`key_cards::keep_from_sign_in`).
9. The socket is bound, the person is listed (shown offline while presence is hidden), and the relay
   sends `owner_state`, the peer list (which tells the app the sign-in went through: a line of words
   from the server before it is a refusal), `my_name`, their own settings, and so on.

Leaving: there is no "leave" that keeps the account. A person stops connecting (their rows stay), or
erases their account (section 2.6). A kick by a moderator deletes the member row and the name
(`leave_server`, `delete_registered_name`).

### 2.3 What the server stores about a person

The canonical list is the export (`Storage::export_account`, `src/relay/storage/account.rs`): 82
labelled sections, every row keyed by the person's key or name. Grouped:

- **Who they are here:** their names and the keys under them, with device labels (`registered_names`);
  joined, last seen (cleared while presence is hidden), presence choice (`server_members`); their role
  (`user_roles`); their key card.
- **Their profile:** what they saved (`profiles`, with its privacy map), and the copy their own app
  signed for linked servers (`signed_profiles`).
- **What they did here:** room messages, reactions, pins, uploads and Files items, streams, tasks and
  projects, market listings, reviews and trades, votes and proposals, bug reports, reports filed, the
  game's plots, progress and world pieces.
- **Choices they asked the server to keep:** synced settings, notification choices and Web Push
  addresses, who may reach them, an encrypted vault backup (`vault_blobs`, opaque to the server), their sealed
  block list for their other devices (`block_lists`, opaque too),
  recovery pieces they hold for friends.
- **Sealed mail waiting for them** (`dm_mailbox`): ciphertext only, with no sender
  ([direct-messages.md](direct-messages.md)).
- **Kept under a keyed fingerprint, never the key:** an earlier erase here, friendship passes and
  organisation passes they withdrew.
- **Safety records:** a ban or mute on them.

What the server does not keep: a password (there is none), an email address or phone number, a friends
list, who wrote to whom, organisations (never on a server), and the Profile's private sections (kept on
the device only). Room retention and what each record is for: [privacy-notice.md](privacy-notice.md)
and [retention_and_deletion_semantics.md](../reference/retention_and_deletion_semantics.md).

### 2.4 Devices

Two ways, with different consequences:

- **The same key on several devices (the usual way).** Settings > Account > "Link a Device" shows a
  QR code carrying the seed, behind the passphrase (`net::identity::device_link_url`; the phone app
  scans it on its first screen since 2026-12-08), or the person types their recovery phrase. Every
  such device IS the same account: one key, one mailbox, one role.
- **A link code (a key of its own under the same name).** `/link` in the chat makes an 8-character
  code valid 5 minutes for the name the socket holds (`Storage::create_link_code`); a new device with
  its own key sends it in `identify`, and its key is registered under that name with the code
  maker's role copied (a linked device of the owner gets `admin`, never `owner`; the owner's own key
  cannot redeem a code). Its mailbox and key card are its own.

The relay's devices list (`device_list_request`, `device_label`, `device_revoke`;
`msg_handlers.rs:2032`) is the keys registered under the person's name, with a label of up to 32
characters, when each was registered and whether it is online. Revoking takes a key off every name the
person holds, former ones included (a device left holding one could sign in as them), and signs it out
(`profile_gate::revoke_command`, also `/revoke`). These frames are always on, whatever
features the owner switches off (`WS_ALWAYS_ON`).

### 2.5 Roles

Each key has at most one role in `user_roles (public_key, role)`; no row is an ordinary member. Roles
are data: the `roles` table holds each role's capabilities and limits, unknown roles resolve to the
safe `unverified` default (`src/relay/storage/roles.rs`). Admins set roles in Server Settings
(`set_user_role`) and with commands (`/mod`, `/verify`, `/donor`, `src/relay/handlers/role_commands.rs`);
`role_upsert` and `role_delete` edit the roles themselves. `admin` and `owner` count as admin
everywhere, `mod` and `moderator` as staff (`is_admin_role`, `is_staff_role` on the relay;
`src/net/roles.rs` and `web/shared/roles.js` in the apps). Admins at start come from the server's
`ADMIN_KEYS` environment variable, and a node the desktop hosts gives its host's key `admin`
(`HUMANITY_OWNER_ADMIN_KEY`). The `owner` role is different and has its own document:
[server-owner.md](server-owner.md). The full role model: [roles-system.md](roles-system.md).

### 2.6 Export and erase

- **Export:** `POST /api/account/export` (`api::post_account_export`), a signed request (purpose
  `account_export`), one a minute per key, answered as a file download of the JSON above. Desktop:
  Settings > Account (`src/gui/pages/settings.rs`); website: `exportMyAccountData` in
  `web/chat/chat-privacy.js`.
- **Erase:** the `account_delete` frame with the person's name typed exactly
  (`handle_account_delete`; desktop `own_profile::erase_frame`, website `chat-privacy.js`). With the
  identity unlocked it carries a signed withdrawal of their profile copy, which goes to linked servers
  first. The owner and admins are refused until they hand the role on, so a server is never orphaned.
  The erase itself is `account_erase::carry_out`: remember the erase, take the account out of the
  shared world, delete every row the export lists (`Storage::delete_account`, with `secure_delete`
  zeroing freed pages), send the member list again, tell the account's devices (`account_erased`).
  What stays on purpose, and is said in both apps' erase dialogs (`privacy.erase_what_stays`): a ban,
  a vote on a closed decision, a report for the admins with the name taken out. Other people's copies
  of public conversation, and sealed mail in other people's mailboxes, are theirs.
- **Erased here, remembered:** a BLAKE3 fingerprint of the key, keyed with the machine-local secret
  `data/erased-accounts.key`, with the day and the window in force (`erased_accounts`, default 30
  days, at most 100,000 rows), so a copy of the database alone cannot be checked against known keys.
- **An admin erasing someone else** (`admin_erase`, `src/relay/handlers/account_erase.rs`): admins
  and the owner only, with the person's name typed; never an admin or the owner, never oneself.

### 2.7 Who you are here: seeing it, changing it, replacing it

Decided 2026-12-21, after a tester (an AI signed in on the website) could not find its own name in the
chat, saved a new one in two places that both kept it and sent it nowhere, and could not start again
with another account. The same in both apps.

**The server holds the name; an app shows it.** Each server keeps one current name per person
(`Storage::current_name_for_key`). It tells every socket that signs in, with `my_name`, and an app
shows that name and keeps it as the one it offers a server that does not know this key yet. No page
keeps a name of its own.

**Seeing it.**
- In a room, the empty box you type in says where the line goes and under which name: "Post as
  Ada in #general". Someone with no name of their own yet sees no name there.
- On the website the account button at the top of the chat says the name, and its menu names it with a
  link to change it. Settings > Account shows the name, the public key and its fingerprint.
- The Profile page shows the name and links to Settings, where it is changed.

**Changing it.** One place, Settings > Account, or `/nick NAME` typed in a room, from the account's
first minute on (that minute holds back words, not commands: `chat_gate.rs`). The app sends
`name_change { name }` on its signed-in socket and the server answers `my_name { name, was, asked,
refused }` (`src/relay/handlers/names.rs`; the website's `web/pages/settings-account.js` and
`web/chat/chat-my-name.js`, the desktop's `src/gui/pages/own_name.rs`). The desktop asks every server
it is connected to, because a name is per server; each answers for itself, and the page says what each
one said.
- Spaces typed in a name become `-` ("Grok Bot" is saved as `Grok-Bot`). What a name may be made of,
  in any alphabet, and when two look alike: [names.md](names.md).
- A change is refused, **leaving the person exactly as they were**, when the name is not in that form,
  mixes two alphabets, is reserved, belongs to someone else or looks like a name that does, was taken from them by an admin within the day, would be the
  eleventh name they hold here, or is the sixth change in 24 hours. The answer carries a reason, and
  the app says it in words. A locked server still lets its own members change their name.
- Everyone sees it at once: the lists are sent again and the person's other devices are told.

**A name somebody else has, offered at a first sign-in.** The app keeps the name it was given, says it
was not taken, and signs in there without one, so the person can choose another. (Until 2026-12-21 the
desktop turned them into "DesktopUser_" and digits, and saved that for good.) Refused with no name
offered, a ban, it stops.

**What happens to the old name.** It stays theirs. Nobody else can take it, so nobody can pass as them
under the name people knew, and they can go back to it. It is not listed as a person, and looking it
up finds them under their current name. An admin's `/name-release` frees it, as it does any name.

**What others see on old messages: the new name.** The server rewrites the name beside what the person
posted here (room messages and the replies that quote them, reactions, pins, task comments, listings,
reviews, bug reports, stream chat), and their profile and status move with it, in one step
(`Storage::change_name`). A line is tied to a key, and the name beside it is only how that key is
called, so one person never reads as two. Two things keep the old name: words other people typed that
mention it, and room messages already sent to linked servers. The profile copy linked servers keep is
signed again with the new name, unless a newer one was saved on another server.

**Linked devices.** A device with a key of its own under the same name (a link code, section 2.4) is the
same person, so a change moves every key under the name together, and a link code made just before it
still works. A sign-in that began before a change goes on under the new name.

**Replacing the account on a device.** Settings > Account > "Generate New Identity (replace current)"
makes a new key and phrase on this device. It is for moving off an exposed key or starting again. It
always asks first, with the current account's own recovery phrase one press away and the plain fact
that without those words the old account cannot be brought back; on the website the button is held, not
clicked. The old account stays on every server it used until it is erased there (section 2.6), so the
page says to erase first if that is what the person wants. The new account has no name, and the old one's
is never offered under the new key; the website also forgets the old account's public profile, whom it
wrote to and its privacy level, and keeps what was the person's own (notes, garden, the Profile page's
private fields). Nothing else that clears data on the website touches the key, and each says so.

**Commands.** `data/chat_commands.json` lists every command once: what to type, who may use it, where it
runs and what it does (by word key). The help lists in both apps and the server's `/help` are drawn from
it (`crates/humanity-core/src/chat_commands.rs`, `web/shared/chat-commands.js`), and tests hold it, and
the website's palette (`data/commands.json`), to the commands the relay and the website answer. A command is never drawn as a
post and never leaves as one: in a room it goes to the server, which answers only the person; an
unknown one is answered on the spot; and in a DM or a group, where no server reads the words, any line
that starts with a command is stopped and says so. `/help` opens the help window in both apps, wherever
it is typed: the server's own answer is for bots, and reads as one long line, since nothing a server
writes may start a line of its own.

## 3. Data and modding

- **`data/chat_commands.json`**: every chat command (section 2.7).
- **`erased_accounts_ttl_days`** (server setting, days, default 30): how long an erase is remembered;
  lowering it shortens every entry at once, raising it never lengthens one already made. Set in Server
  Settings (`src/gui/pages/server_settings.rs`).
- **`erased_accounts_cap`** (server setting, rows, default 100,000): the most erases remembered.
- **The `roles` table**: edited in Server Settings (role list and limits, `role_upsert`). Its seeds and
  columns: [roles-system.md](roles-system.md).
- **`data/admin/actions.json`**: every admin action the registry offers, with the role each needs
  ([in-app-ops.md](in-app-ops.md)); a text editor can read it, and the relay checks every action
  again whatever the file says.
- **Environment at the relay's start:** `ADMIN_KEYS`, `REGISTRATION_DEFAULT_OPEN`,
  `HUMANITY_OWNER_ADMIN_KEY` ([SELF-HOSTING.md](../admin/SELF-HOSTING.md)).
- **Constants in code:** `NEW_ID_MAX_PER_IP` 5 and `NEW_ID_WINDOW_SECS` 3,600
  (`handlers/sign_ups.rs`); `NAMES_PER_PERSON` 10 and `NAME_CHANGES_PER_DAY` 5 (`handlers/names.rs`);
  link codes last 5 minutes (`storage/messages.rs`); names 1 to 24
  characters and 160 bytes (`crates/humanity-protocol/src/names.rs`).

## 4. Interfaces

| Surface | What |
|---|---|
| `identify`, `identify_challenge`, `identify_response` | sign-in (always on) |
| `account_erased`, `name_taken`, `name_held` | what a refused or erased sign-in is told |
| `my_name`, `name_change` | the name you go by here, and changing it (always on) |
| `device_list_request`, `device_list`, `device_label`, `device_revoke` | devices under a name |
| `/link`, `/revoke`, `/invite`, `/lockdown`, `/nick` | chat commands for devices, registration and your name |
| `privacy_update` | presence hiding (always on) |
| `account_delete`, `admin_erase`, `admin_erase_done` | erase |
| `POST /api/account/export` | export, a signed request |
| `role_upsert`, `role_delete`, `set_user_role`, `role_list` | roles (admins; always on) |
| `GET /health` `erase_memory` | whether erases are remembered across restarts |

Who calls it: the desktop's connection code (`src/net/ws_client.rs`, `src/engine/frame_ws_poll.rs`,
`src/engine/bg_connections.rs`), Settings > Account and Server Settings; the website's `web/chat/app.js`,
`chat-privacy.js` and the Settings page.

## 5. Rules that must stay true

- **No password, no sign-up record held for anyone.** A sign-in is a signature over a fresh nonce for
  this server's address; nothing else proves who someone is (`audience_tests.rs`).
- **The proof comes first.** The erase check, the new-key cap and every write happen only after the
  signature verifies, so nobody learns whether someone else's key erased here.
- **An erase wins every race**: the name, the link code and the member row each re-check it in the
  same step as they write (`register_name_unless_erased`, `redeem_link_code_unless_erased`,
  `join_server_unless_erased`). Tested in `src/relay/handlers/sign_ups.rs` and
  `src/relay/storage/erased_accounts.rs`; the clients in `scripts/tests/erase-sign-up-again.test.js`.
- **Logs name no key** for sign-ups and erases (`sign_up_logs_never_name_the_key`,
  `tests/relay_log_privacy_lint.rs`).
- **Fail private**: new members join hidden (`hide_presence = 1`) and unlisted (BUG-241).
- **Every gate reads the role through one helper** (`tests/role_gate_lint.rs`), and the owner counts
  as admin in each.
- **Signing in never renames anyone**, and a refused change changes nothing: `names_tests.rs`.
- **One person, one name in every list** (`list_all_users_with_keys` leaves former names out).
- **Export and erase cover the same tables**: `account_left_behind_tests.rs` (BUG-279, 2026-11-07),
  `an_erase_leaves_nothing_of_the_person_and_the_export_holds_what_it_missed`.

## 6. Limits and known gaps

- **Every device of an account is the same key.** Losing one device's control means changing the whole
  identity; there is no per-device key to revoke for the usual way of linking (only for link-code
  devices). Per-device keys are planned with forward secrecy.
- **A link-code device misses DMs sent to the main key** (its own mailbox), and other people seal to
  whichever key card they pinned.
- **An account is per server.** Erasing on one server erases nothing on another; the profile copy is
  withdrawn from linked servers only, and only when the identity was unlocked.
- **The export is one JSON file** of rows; files the person uploaded are listed, not included.
- **Rotating backups** keep erased rows until they age out (retention_and_deletion_semantics.md).
- **No in-app "leave this server"** short of erasing.

## 7. What is next

Names in any alphabet (decided 2026-12-22, being built): [names.md](names.md).

Written plans: per-device keys and the new-device alert in
[dm-forward-secrecy.md](dm-forward-secrecy.md) (sections 7.3 and 7.4); devices backing each other up
in [device-mesh.md](device-mesh.md). *Suggestion (not a written plan):* a "leave this server" that
deletes the member row and name without the full erase, for someone who wants to go but keep their
posts.

## 8. Where to look

- `src/relay/relay.rs`: `Identify` (:673), the sign-in steps (from about :3140 to :3430).
- `src/relay/handlers/names.rs`, `src/relay/storage/names.rs`: the name you go by, and changing it.
- `src/relay/handlers/sign_ups.rs`: the new-key cap, `join_as_member`, the erase memory at sign-in.
- `src/relay/handlers/account_erase.rs`: `carry_out`, `handle_admin_erase`.
- `src/relay/handlers/msg_handlers.rs`: `handle_account_delete`, the device handlers (:2032).
- `src/relay/storage/account.rs`: `export_account`, `delete_account`.
- `src/relay/storage/erased_accounts.rs`, `members.rs`, `roles.rs`, `messages.rs` (link codes).
- `src/relay/api.rs`: `post_account_export`.
- `src/net/identity.rs`, `src/net/roles.rs`, `src/gui/pages/settings.rs`, `src/gui/pages/own_profile.rs`.
- `web/chat/crypto.js`, `web/chat/app.js` (`sign_up_again`), `web/chat/chat-privacy.js`,
  `web/shared/roles.js`.
- Tests: `src/relay/storage/account_left_behind_tests.rs`, the tests in `sign_ups.rs` and
  `erased_accounts.rs`, `src/relay/audience_tests.rs`, `scripts/tests/erase-sign-up-again.test.js`,
  `scripts/tests/admin-erase-web.test.js`.

## Earlier documents this replaces

Deleted 2026-12-19 in the docs condense pass (CLAUDE.md, Keep It Stupid Simple); each can still be
read from git at the commit named, for example `git show 1e9c3e1c5:docs/design/server-membership.md`.

- `server-membership.md` (at 1e9c3e1c5): the member-tier model first proposed for a server (with `/api/join` and `/api/leave` routes that were never built).

# The server's owner: one key, claimed once, handed on deliberately

**Status (2026-12-11):** built 2026-11-20 (the claim code, the handover, the named successor; the
operator approved the claim code and, for the successor, said "Might as well, just in case."),
hardened by seven reviews through 2026-11-21 (the owner's changes became the desktop app's only that
day). The operator record that only the owner sets (`operator.set`) since 2026-11-30. **Planned:**
nothing further is written down. **Not built:** any way to move the role when the owner's key is lost
(section 6).
**Code:** relay `src/relay/handlers/owner.rs`, `src/relay/handlers/owner_accept.rs`,
`src/relay/storage/owner.rs`, `src/relay/storage/owner_handover.rs`; desktop `src/net/owner.rs`,
`src/engine/owner.rs`, `src/gui/pages/server_settings/owner.rs`; website `web/chat/chat-owner.js`.
**Data:** none (the role lives in the database; the claim code in a file only the server machine
reads). **Related:** [hide-and-keep.md](hide-and-keep.md) (why the owner matters, and the handover
in full detail), [key-cards.md](key-cards.md), [accounts-on-a-server.md](accounts-on-a-server.md),
[roles-system.md](roles-system.md), [SELF-HOSTING.md](../admin/SELF-HOSTING.md) ("Becoming the
server's owner"), the "Held copies" and "Signed requests" rows of
[cryptography.md](../reference/cryptography.md).

## 1. What it is for

Every server has at most one **owner**: the one key holding the role `owner`. The owner counts as an
admin everywhere, and is more than an admin in one way that shapes everything else. When a moderator
hides a reported post with "Hide and keep", the relay seals a copy for the legal hotline to the
owner's key card, and to nobody else's (plus a successor's, when one is named). The owner is the one
person whose device can ever open such a copy. So the role is never an admin's to grant: if any admin
could make someone owner, any admin could read every held copy.

The design answers three questions: how the first owner is set on a fresh server (the claim code),
how the role moves while the owner is alive (the handover), and what happens if the owner is gone
(the successor).

## 2. How it works

### 2.1 The claim code

1. At every start, `handlers::owner::mint_claim_code` (called from `src/relay/mod.rs`) asks whether any
   key holds `owner` (`Storage::has_owner`; a database that cannot answer counts as yes, so a broken
   database never mints a code). If one does, any old code file is deleted and nothing is minted.
2. If none does, it draws 64 bits from the operating system's generator and writes them as 16 hex
   digits: to the relay's own log (between lines of `=`, "SERVER OWNER SETUP") and to the file
   `CLAIM_CODE_FILE`, `data/owner-claim-code.txt`, relative to the relay's working folder. On Unix the
   file is written mode 0600, readable by the relay's own account alone; on Windows it takes the data
   folder's permissions. A new code is minted at every start while the server has no owner, so an old
   one stops working.
3. The code is in no message to any client and no answer of any route: the data-file routes refuse
   that file even to admins (`storage/data_files.rs` `SERVER_ONLY`, BUG-346). Only someone with access
   to the server machine can read it. That is the whole proof of being the operator.
4. While there is no owner, both apps offer **Claim ownership** in Server settings: the desktop app on
   Overview (`owner_state {has_owner: false}`), the website on the card somebody who is no admin meets
   there (`has_owner` of `/api/server-info`), whose button opens the window in the chat
   (`/chat#owner=claim`); `/claim` alone and the command palette open it too. Nothing about it is written
   in the chat (BUG-771): only one person can act on it, and the log says where to paste the code. The person pastes the code
   (`owner_claim {code}`) or types `/claim <code>` in the chat; both apps keep every line starting with
   `/claim` out of every message and send it to the server alone.
5. `handlers::owner::claim` compares the code in constant time, every time. Wrong codes are counted per
   key, per connection and for the whole server, logged with a short-lived tag of the key (never the
   key), and each costs that connection a pause (250 ms, 2 s past 10 wrong codes from one key). The
   counts only change the words and the pause: **no number of wrong guesses ever stops the right code**,
   so nobody can lock the real operator out. Guessing 64 random bits is hopeless (the module's header
   works it out at about 290 million years at a thousand guesses a second).
6. A right code also needs the claimer's key card to be on the server and to check out, since held
   copies will be sealed to it; without one the claim is refused with words, and the code still works.
7. On success (`Storage::claim_owner`, one transaction): the key gets `owner`, the claim goes into
   `owner_log`, any successor row is cleared, the code is burned and its file deleted. Everyone is told
   in a system line, and `owner_state {has_owner: true}` hides Claim ownership.

A fresh server's first claimer becomes its owner. There is no separate "first admin" claim any more.

### 2.2 What the owner can do

**As an admin** (the role counts as admin in every gate: `is_admin_role` matches `admin` and `owner`
on the relay, `src/net/roles.rs` and `web/shared/roles.js` in the apps): everything an admin does,
Server Settings and the website's Server settings pages included. The admin action registry ranks roles 4 for
the owner, 3 an admin, 2 a moderator (`src/relay/admin/mod.rs` `role_rank`).

**As the owner alone:**

- Open held copies, and act on them: legal hold, destroy now, export, restore
  (`Storage::check_held_action`, `src/relay/storage/moderation_held.rs`: "only this server's owner can
  do that"). Hiding a post is any admin's or moderator's; what happens to its sealed copy is the
  owner's. The full flow: [hide-and-keep.md](hide-and-keep.md).
- Say who runs the server: the operator record the privacy page shows (`operator.set`, the one
  registry action whose role is `owner`; `src/relay/admin/operator.rs` checks `is_owner` again).
- Hand the role over, and name, change or remove a successor (section 2.4).

**What nobody can do to the owner** (`storage/owner.rs`, "The guard"): grant the role (`set_role`
refuses `owner` in any spelling, `write_role_in`), change the owner's role, ban, mute, kick or game-ban
the owner, erase the owner's account (an admin's erase refuses; the owner's own erase is refused
until they hand the role on), release the owner's name, or link a device into the owner role (a linked
device of the owner gets `admin`; the owner's own key cannot redeem a link code). `ADMIN_KEYS` at start
never touches the owner.

### 2.3 How the role reaches the screens

The relay sends each person's role in the member lists, and `owner_state {has_owner}` to everyone.
The desktop's Server Settings shows the admin sections when `net::roles::is_admin_role` is true, and
the **Ownership** panel (Server Settings > Moderator, under Held copies) only when `is_owner_role` is.
The website's Server settings pages ask the relay, which checks the role on every request (`/api/admin/stats`
answers 403 to anyone not admin or owner). The apps only decide what to offer; the relay checks every
action again.

**Not the same thing:** a node hosted from the desktop's Host a node page gives its host's key the
`admin` role at start (`HUMANITY_OWNER_ADMIN_KEY`, `src/relay/mod.rs`) and opens the owner's door, a
second listener on `127.0.0.1` at the next port that takes only that key (`OWNER_PORT`,
`src/relay/audience.rs`). That makes the host an admin, not the owner: to hold `owner` they claim
with the node's code like anyone else (the page says so, `owner.node_claim_hint`).

### 2.4 Handing over, and the successor

Summary (every step, check and review finding is in [hide-and-keep.md](hide-and-keep.md), "Built",
the bullets on the handover, the named successor and the owner's screens):

- **The handover.** In the desktop app, the owner picks a member. The person is told apart by key, not
  by the name the relay lists: the owner's app draws four of the six groups of the person's key
  fingerprint at random, the person reads those groups from their own screen (Settings > Account) over
  a channel that does not pass through this server, and the owner types them; the change goes ahead
  only if they match (`key_card::judge_at`). The owner types the person's name and a reason and signs an
  `owner_handover`. Then two phases: the owner's device re-wraps every held copy's part keys for the new
  owner (headers only, never a body byte), and the new owner's device checks its own slot of every new
  header and signs an acceptance. Only when every recipient has accepted does the relay swap the copies
  and the role in one step; otherwise everything rolls back (30 minutes for the re-wrap, 60 for the
  acceptance: `HANDOVER_WINDOW_MS`, `ACCEPT_WINDOW_MS`). The old owner becomes an admin; the successor
  is cleared.
- **The successor.** The owner may name one member with a checked key card (`owner_successor`, the same
  flow), change them or remove them (`owner_successor_remove`). From then on every held copy is sealed
  to both cards. The successor has no powers while the owner holds the role; it matters only once they
  become owner, by a handover or by a claim code. Removing a successor is not a revocation: they could
  open the part keys when they checked the copies (said on the owner's screen,
  `owner.remove_successor_limit`).
- **The owner log** (`owner_log`): one row per claim, handover and successor change, with the signed
  object as it arrived. Never deleted; every admin sees it in Held copies, with who the successor is.
- **Desktop only, on purpose.** The website is served by the server being checked, so it cannot check
  that server; it keeps Claim ownership and read-only views, and says why the controls are not there
  (`chat_owner.desktop_only`). This is a written parity exception (hide-and-keep.md, key-cards.md).

## 3. Data and modding

No data file. The role is a row in `user_roles` (`role = 'owner'`); `owner_successor` holds at most
one row (`public_key`, `card_at`, `named_at`); `owner_log` is append-only. The claim code file is
written by the relay and deleted when used; never edit, copy or commit it. Constants in
`src/relay/handlers/owner.rs`: `MISSES_PER_CONNECTION` 5, `MISSES_PER_KEY` 10, `MISSES_OVERALL` 30
in `MISS_WINDOW_MS` (10 minutes), `MISS_KEYS_MAX` 4,096, `WRONG_CODE_PAUSE_MS` 250,
`WRONG_CODE_PAUSE_LONG_MS` 2,000, `HANDOVER_WINDOW_MS` 30 minutes, `ACCEPT_WINDOW_MS` 60 minutes.
Nothing here is meant to be modded: every limit protects the role.

## 4. Interfaces

| Frame or route | Direction | Purpose |
|---|---|---|
| `owner_state {has_owner}` | relay to everyone | show or hide Claim ownership |
| `GET /api/server-info`, `has_owner` | relay to anyone | the same, for the website's Server settings page |
| `owner_claim {code, typed?}`, `/claim <code>` | app to relay | the claim |
| `owner_reply {kind, ok, message}` | relay to the one who acted | the answer, in words |
| `owner_change_begin {action}`, `owner_change_ready`, `owner_change_finish {grant}`, `owner_change_cancel` | owner and relay | a handover or successor change, phase 1 |
| `owner_change_check`, `owner_change_accept`, `owner_change_decline` | relay and each recipient | phase 2 |
| `GET`/`PUT /api/held/{id}/{part}/header`, `GET .../rewrapped` | owner's or recipient's device | headers alone, every request signed (`hum/held-caller/v1`) |
| `held_act` (legal hold, destroy, export, restore) | owner to relay | acting on held copies |
| `POST /api/admin/actions/run`, action `operator.set` | owner to relay | the operator record |

Who calls it: Server Settings in the desktop app (`src/gui/pages/server_settings/owner.rs`, the jobs
in `src/engine/owner.rs`, the rules in `src/net/owner.rs`); the website's chat (`web/chat/chat-owner.js`,
Claim ownership and read-only views). What it calls: key cards, the held-copy seal
(`crates/humanity-protocol/src/held_seal.rs`), the signed moderation objects.

## 5. Rules that must stay true

- **The role changes only by a claim or a handover.** Pinned by
  `nobody_can_remove_demote_ban_mute_kick_or_game_ban_the_owner` (`src/relay/handlers/owner_tests.rs`)
  and the floor in `storage/owner.rs` `write_role_in`.
- **The code reaches no client and no route**:
  `the_code_is_minted_only_without_an_owner_and_reaches_no_client`, and the data-file route test in
  `src/relay/features.rs`.
- **Wrong guesses never stop the right code**: `wrong_codes_are_counted_but_never_stop_the_right_code`,
  `the_right_code_claims_after_ones_own_wrong_tries`; bounded memory:
  `the_wrong_codes_remembered_per_key_are_bounded`.
- **The file is the relay's alone**: `the_claim_code_file_is_written_for_the_relay_alone`.
- **A change keeps every body byte and changes nothing until all accept**:
  `a_handover_rewraps_every_header_and_keeps_every_body_byte`, `a_change_with_one_bad_header_changes_nothing`,
  `nobody_reads_a_body_during_a_change`, `rollback_and_carry_out_exclude_each_other`.
- **The successor has no powers**: `a_successor_is_sealed_to_shown_to_admins_and_has_no_powers`.
- **Every admin gate counts the owner**: `src/relay/owner_sweep_tests.rs` (BUG-332's sweep, each
  relay check driven with an owner and a key with no role), `tests/role_gate_lint.rs` (no role name
  compared on its own anywhere in the Rust sources) and `scripts/tests/roles-web.test.js`.
- **The website draws nothing a server wrote into a check prompt** (`scripts/tests/owner-chat-web.test.js`).

## 6. Limits and known gaps

- **A lost owner key cannot be replaced in the app.** A claim code is minted only while no key holds
  the role, and no code path clears the role (checked 2026-12-11). If the owner loses every device and
  the recovery phrase, the role stays with the lost key, held copies can be opened only by a successor
  who later holds the role, and nothing in the app gets them there. The way out would be outside the
  app (removing the role's row on the server machine so the next start mints a code), and no document
  describes it.
- **The claim proves access to the machine, nothing else.** Anyone who can read the relay's log or its
  working folder can claim an unowned server, so claim promptly after the first start.
- **The file sits in the relay's working folder**, not necessarily beside the database: on a node the
  desktop hosts (run inside the app, `src/gui/pages/host_node.rs`) that is the app's own working
  folder. The log line holds the same code.
- **The claim logs the full key** of the new owner in the relay's log (by design, said in the module
  header), unlike most relay log lines, which name nobody.
- **The handover's residuals** (a successor removal checked by the owner alone; part keys a decliner
  keeps): hide-and-keep.md, "Known limits".

## 7. What is next

Nothing is written down. *Suggestions (not written plans):* decide and document what an operator does
when the owner's key is lost (a recovery path that needs the server machine, like the claim, and
re-wraps nothing it cannot open); and add `data/owner-claim-code.txt` to `.gitignore`, since a relay run
from a checkout writes it there.

## 8. Where to look

- `src/relay/handlers/owner.rs`: the claim (`mint_claim_code`, `claim`, `CLAIM_CODE_FILE`,
  `has_owner`), the change flow and its slot, the minute's checks.
- `src/relay/handlers/owner_accept.rs`: a recipient's check and acceptance.
- `src/relay/storage/owner.rs`: `OWNER_ROLE`, `write_role_in`, `claim_owner`, `successor`, `owner_log`.
- `src/relay/storage/owner_handover.rs`: re-wrapping, the two phases, carrying a change out.
- `src/relay/storage/moderation_held.rs`: `check_held_action` (owner-only actions on held copies).
- `src/relay/admin/operator.rs`, `src/relay/server_operator.rs`: the operator record.
- `src/relay/audience.rs` (`OWNER_KEY_ENV`, `OWNER_PORT_ENV`), `src/relay/mod.rs` (the start-up grants).
- `src/net/owner.rs`, `src/engine/owner.rs`, `src/gui/pages/server_settings/owner.rs`, `src/net/roles.rs`.
- `web/chat/chat-owner.js`, `web/shared/roles.js`.
- Tests: `src/relay/handlers/owner_tests.rs`, `src/relay/storage/owner_tests.rs`,
  `src/net/owner_tests.rs`, `src/engine/owner_tests.rs`, `src/gui/pages/server_settings/owner_tests.rs`,
  `src/relay/owner_sweep_tests.rs`, `scripts/tests/owner-chat-web.test.js`.

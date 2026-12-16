# Organisations: a group that runs itself

<!-- planned files: src/engine/org_book.rs data/orgs/decisions.json crates/humanity-protocol/src/org_book.rs
web/shared/org-book.js scripts/tests/fixtures/org-book-v1.json
scripts/tests/fixtures/org-vote-v1.json -->

**Status: planned 2026-11-14; rung 1 (members, roles, invitations, the directory, the audit log,
both apps) built the same day; rung 2 (delivery as sealed DMs, handing the organisation on, the
order and checkpoint rules, guilds retired) built 2026-11-15 (section 8b); rung 3 (events in the one Calendar, announcements and the organisation's chat in the one Chat) planned 2026-12-10 (section 8c), its rungs 3w (the website's organisation engine shared), 3c (the fold learns `event` and `announce`) 3a (one event record, `crates/humanity-protocol/src/calendar.rs` and `web/shared/calendar-event.js`, and my own events kept per identity, sealed, in the one Calendar of both apps) and 3d (organisations' events in the one Calendar, the Coming up card, one set of event rules) built 2026-12-10, 3e (answers: Going, Maybe, Can't go) built 2026-12-13, 3f (reminders for Calendar events, both apps) built 2026-12-14, and 3g (the organisation's chat and announcements in the one Chat) built 2026-12-14.** Code: `crates/humanity-protocol/src/org.rs` (the signed log, its
fold, the directory and the audit log: the rules every app and every server agree on),
`src/gui/pages/orgs.rs` and `src/gui/orgs_store.rs` (the desktop page and the logs kept on the
device), `web/shared/org-log.js`, `web/shared/org-engine.js` and `web/pages/orgs-app.js` (the same rules, the shared engine and the page
on the website), `data/orgs/roles.json` (the roles a new organisation starts with, and every permission). Rung 2's
delivery: `src/gui/org_mail.rs` (the rules) and `src/engine/org_mail.rs` (the sockets) on the
desktop, `web/shared/org-mail.js` and the Delivery section of `web/shared/org-engine.js` on the website.
Algorithms: `docs/reference/cryptography.md` ("Organisations").

## Why, in the operator's words

On 2026-11-14 the gap analysis against Microsoft's services (`docs/design/everyday-suite.md`)
listed organisation tools: members, roles, directories and audit logs for the groups that run on
HumanityOS. The operator: "This definitely sounds high priority." The analysis puts them first in
its order (section 11 there), together with the shared calendar.

The mission's own unit is the group ("turn groups into cooperatives", ROADMAP). Most of the parts a
group needs exist already, scattered: chat servers with roles, guilds, P2P groups, the task board,
signed voting, the admin action registry, the calendar. What is missing is one place where a group
(a volunteer group, a club, a household, a cooperative, a school class, a small business) comes
together and runs itself, and that place must not hand a server the list of who belongs to what.

## 1. What an organisation is

An organisation is a group with:

| Part | What it means | Rung |
|---|---|---|
| Members | Who belongs. Joining is always the joiner's own signed act. | 1 |
| Roles and permissions | Who may do what. Owner, admin and member to start; custom roles as data. | 1 |
| Invitations | An organiser invites a person; only that person's acceptance makes them a member. | 1 |
| A directory | The member list, with a privacy level for the whole list and one for each member. | 1 |
| An audit log | Every membership and role change, each signed by the person who made it, readable by every member. | 1 |
| Delivery to members | Changes reach every member's devices without anyone copying text. | 2 |
| A shared calendar | Events in the one Calendar, with answers and reminders. | 3 |
| Announcements | Posts only organisers make, in the organisation's chat. | 3 |
| A chat for members | In the one Chat. | 3 |
| Sign-ups and bookings | Forms, surveys and a booking page, for members or the public. | 4 |
| Shared folders and shared tables | Documents; the Lists idea (a member list, an inventory, a delivery route). | 5 |
| Tasks | The task board, scoped to the organisation. | 5 |
| Decisions | Signed votes with the organisation's members as the electorate. | 6 |
| Printable material | Flyers and newsletters through Typst. | 7 |

### 1.1 Built on what exists, not beside it

- **Signed objects** (`docs/design/storage-architecture.md`): every change is a canonical-CBOR
  object signed by its author's Dilithium3 / ML-DSA-65 key, the same `ObjectBuilder` on the desktop
  and `buildSignedObject` (`web/shared/pq-object.js`) on the website. No new algorithm.
- **The P2P group's shape** (`docs/design/p2p-groups.md`): an object that founds the group, then an
  append-only log of signed entries whose deterministic fold is the current state, and "nobody is
  put in a group without asking to be". An organisation adds roles, permissions and a directory to
  that shape. A P2P group stays what it is (a sealed chat); rung 3's chat is not a P2P group, whose
  member list and keys are cached on the relay; it travels as sealed notes to each member (section 8c).
- **The certificate pattern** (`docs/ai/storage.md`): membership and roles are proven by signed
  entries the members hold and any app checks for itself, never by a row a server keeps.
- **The admin action registry** (`data/admin/actions.json`, `docs/design/in-app-ops.md`): every
  organisation action is listed there, category `orgs`, so the GUI and an AI can enumerate them. They
  run `"device"`: the person's own app signs the entry; no server runs them.
- **Sealed notes** (`docs/design/tasks.md`, "Shared with people I choose"): rung 2 carries each
  change to each member as a sealed-sender v2 DM, the way shared task lists travel.
- **Governance** (the Governance page, FEATURES "Governance"): rung 6 shows an organisation's votes
  there, as entries of the organisation's own log counted by its members' apps, never as a server's
  `proposal_v1` / `vote_v1` (section 8d).
- **The calendar, the task board, Files** (FEATURES "Calendar Page", "Task Board", "Files"): rungs 3
  to 5 give each an organisation scope rather than building a second one.

### 1.2 Guilds

Guilds (`src/relay/storage/guilds.rs` (removed 2026-11-15), FEATURES "Guild System") are a server's rows: `guild_members`
lists who belongs to which guild in the clear, on one server. That is the shape the privacy
hardening removed everywhere else (`groups`, `follows`). Organisations do everything guilds do
(create, invite, members, roles) without that list. **Retired 2026-11-15 (decided 2026-11-14):** the
Guilds page, its routes (`/api/guilds`, the web page `/guilds`, which now sends a browser to
`/orgs`), its words and its three tables are gone; the relay drops the tables from a database that
still has them (`the_live_database_sheds_the_guild_tables`), with no migration, since nobody used
them. `tests/guilds_retired_lint.rs` keeps them gone.

## 2. How membership and roles are proven

### 2.1 The objects

**`org_v1`, the founding.** Signed by the founder, who is the first owner. `created_at` required,
no references. Payload, canonical CBOR map:

| Field | Type | Meaning |
|---|---|---|
| `name` | text, 1 to 80 characters | The organisation's name |
| `about` | text, up to 500 | One paragraph about it |
| `directory` | text | Who may read the member directory: `members` (default), `organisers` (those with `directory.see_all`), `public` (anyone the log is shared with) |
| `roles` | array of role maps | The roles it starts with, copied from `data/orgs/roles.json` when it is founded |

A role map is `{id, name, rank, perms}`: `id` lowercase letters, digits and `_` (1 to 32),
`name` up to 40 characters, `rank` 0 to 100, `perms` an array of permission ids. The organisation's
id is the founding object's `object_id` (BLAKE3 of its canonical bytes): self-certifying, minted by
no server.

**One form only (BUG-516, 2026-12-10).** A payload is read only when its bytes are exactly the
canonical encoding of what they hold: a repeated key at any depth, unsorted keys, a longer integer or
length than needed, an indefinite length, a float, a tag, a key that is not text or bytes left over
make a founding found nothing and a change `malformed`, in both apps (the two used to read such bytes
differently, so one member's copy could fork from another's). An object's JSON fields are read alike
too: whole numbers up to 2^53 - 1 however written, base64 in its one form, no field defaulted, and a
carried text holding an object that cannot be read so is refused whole (`unreadable`).

**`org_entry_v1`, one change.** `references = [org_id, prev...]`, where `prev` (rung 2, at most 16,
sorted) names the entries its signer's log held as its heads when they signed it: the applied entries
no other applied entry follows (`OrgState::heads`). Payload `{act, ...}`:

| `act` | Fields | Who may sign it |
|---|---|---|
| `invite` | `who` (the invitee's public key), `role`, `until` (ms) | `members.invite`, and the role ranks below the signer's |
| `withdraw` | `invite` (the invite's entry id, or a handover's) | `members.invite`, or the inviter; a handover only by the owner who offered it |
| `accept` | `invite` | Only the invitee named in it, before `until`, once, if not withdrawn |
| `remove` | `who` | `members.remove`, and the member ranks below the signer |
| `leave` | (none) | Any member except an owner |
| `assign` | `who`, `role` | `roles.assign`; both the member's current role and the new one rank below the signer's |
| `role_set` | `role` (a role map) | `roles.define`; a custom role only (not owner, admin or member), ranked below the signer, granting no permission the signer lacks |
| `role_drop` | `role` (an id) | `roles.define`; a custom role ranked below the signer; its holders become members |
| `listing` | `name` (up to 60), `level` | The member themself: how they appear in the directory (`members` or `organisers`) |
| `settings` | any of `name`, `about`, `directory` | `org.settings` |
| `transfer` | `who`, `until` (ms) | The owner only, to another member: an offer, which changes nothing by itself; a newer one replaces an older one (rung 2) |
| `accept_transfer` | `transfer` (the handover's entry id) | Only the member it names, before `until`, while its giver is still the owner: they become the owner and the giver an admin (rung 2) |
| `event` | `event` (a map: section 8c.2) | `calendar.edit`; the first with an id creates the event, each later one replaces every field (rung 3c) |
| `announce` | `id`, `text`, `withdrawn` (only when true) | `announce.post`; a later one with the same id edits or withdraws it (rung 3c) |

### 2.2 The fold

Every app computes the current state the same way: drop entries whose signature does not verify or
that name another organisation; drop duplicates by `object_id`; HOLD any entry that follows (its
`prev`) an entry not here, or one itself held: it is counted, never applied and never refused, until
what it follows arrives (rung 2); order the rest so every entry comes after what it follows, the
earliest `(created_at, object_id)` first among those ready; apply each in turn, refusing any whose
signer lacks the permission at that point; then apply the checkpoint rule (section 2.5) and fold
again until it voids nothing new. Someone holding only an invitation folds it with
`fold_invitation`, which places an entry by what is there instead of holding it (an invitation
leaves out the entries the inviter's own entries follow) and voids nothing. A refused entry
stays in the audit log marked "not applied" with its reason, so nothing is hidden and nothing
changes. An entry dated more than five minutes ahead of the reader's clock waits until it is not.

### 2.3 Permissions

Enforced by the fold since rung 1: `members.invite`, `members.remove`, `roles.assign`,
`roles.define`, `org.settings`, `directory.see_all`; since rung 3c (2026-12-10): `calendar.edit`,
`announce.post`. Carried and shown from rung 1, enforced when their rung lands: `signups.manage`, `bookings.manage`,
`files.edit`, `tables.edit`, `tasks.edit`, `votes.open`. The catalogue, with each permission's words,
is `data/orgs/roles.json`. A role grants exactly the permissions it lists; the owner's role lists
all of them.

### 2.4 Rank

Every role has a rank. You can act only on people and roles ranked below your own, so an admin can
never remove or demote the owner or another admin, and nobody can hand out more than they hold.
The owner cannot leave or be removed; they hand the organisation on (rung 2): a `transfer` the owner
signs, then the named member's `accept_transfer`, both kept in the log; the owner role moves only when
both verify, and the giver becomes an admin.

### 2.5 Checkpoints (rung 2): a backdated change is voided

Rung 1's ordering trusted each entry's own `created_at`, so a removed admin could sign an entry
dated before their removal and an app that had not seen it would apply it. Rung 2 closes it with the
`prev` history every entry carries. A **checkpoint** is an applied entry that takes a role away: a
`remove`, an `assign` to a lower-ranked role, or an `accept_transfer` (for the giver). Every entry
by the person it takes the role from that would come before it in the order and is NOT in its
history (its signer had not seen it) is **voided**: refused, shown in the record of changes as "its
signer lost their role to a change made without seeing it". Removing someone therefore voids
whatever they did that the remover had not seen, which is also what a careful organiser would want.
The plan's earlier wording (the owner's app signing the set of ids it holds) became this: the
history is in every entry already, so nothing extra is signed.

## 3. What the relay stores and what stays on devices

| | Rung 1 | Rung 2 | Rung 7 (large organisations) |
|---|---|---|---|
| The log (who belongs, roles, names) | Each member's devices only | Each member's devices only | Each member's devices only |
| How a change travels | Signed text the person carries (copy, paste into any DM or message) | A sealed-sender v2 DM to each member (`[[hum:org:v1]]`), through their "who can reach me" | One sealed blob per change under an organisation key, in a mailbox named by an opaque id |
| What a server sees | Nothing | Sealed mail in each member's mailbox: how many, padded size, which day; no sender, no organisation, no word of it | Sealed blobs in one opaque mailbox: count, padded size, time |
| Server tables added | None. The relay refuses an `org_` object from a submission or from gossip (`put_signed_object`), so a log can never be stored in the clear by mistake | None | One mailbox table holding only ciphertext |

The relay holds no table the privacy hardening removed and no organisation table at all
(`organisations_leave_no_trace_on_the_relay`, `src/relay/storage/orgs_guard_tests.rs`).

**On the device:** the desktop keeps every organisation an identity belongs to in one encrypted
file, `<data folder>/orgs/<hash of the identity>.orgs` (AES-256-GCM under BLAKE3
`derive_key("hum/orgs/v1", seed)`, the pattern of Tasks of my own; a file that does not open is set
aside, never written over). Inside, each organisation's log is the same JSON the person carries
(section 3.1). The website keeps the same JSON in this browser's storage (`hos_orgs_v1:<did>`), encrypted
with AES-256-GCM under HKDF-SHA-256 of the seed (info `hum/orgs-web/v1`, `getPqOrgsKey`), said on
its page. A log never holds a private key.

### 3.1 The carried text

```
{"hum_org": 1, "org": "<org id, hex>", "objects": [<signed object>, ...]}
```

Each signed object is the JSON shape `POST /api/v2/objects` takes (`object_to_json` and
`object_from_json` in `crates/humanity-protocol/src/object.rs`: base64 key, payload and signature). Opening one merges its objects into the log by `object_id`, the
`applySyncBundle` pattern, so opening the same text twice changes nothing and texts can arrive in
any order.

**An invitation carries only what proves it:** the founding, the invite, and the entries that gave
the inviter their role (their own invite, acceptance and role changes, and so on back to the
founder). It never carries the member list of a private organisation to someone who has not
joined. After accepting, the new member receives the whole log from an organiser.

## 4. Privacy by default

- **The directory** is readable by members only (`members`, the default). An organisation can make
  it `organisers` (only those with `directory.see_all`) or `public`.
- **Each member chooses** how they appear: `members` (their name, to everyone who can read the
  directory) or `organisers` (named only to organisers; to other members they are counted, not
  named, in the directory and in the audit log).
- **A non-member** reads nothing of a private organisation: the apps refuse to draw its directory
  or log for them, and the invitation they hold names only the chain that proves it.
- **What this does not protect** (said on the page, in words): every member holds the log, so a
  member who reads the raw text can see every member's public key; the per-member level decides
  names on the screen, not secrecy from a determined member. Rung 2 keeps an organisers-only
  member's chosen name out of what is sent to other members.
- **Leaving** is one signed entry; nobody can stop it. Removing someone needs the permission and a
  higher rank, and is in the audit log with the remover's signature.

## 5. Federation

There is nothing for servers to federate in rungs 1 to 6: the log lives on members' devices, and
rung 2's sealed DMs already reach a member on any server their app uses. Members on different
servers are members of the same organisation, because membership is the signed log, not a server
row. Rung 7's mailbox lives on whichever server the owner picks, with a second server as a mirror;
losing both costs only delivery, never the organisation, because every member holds the log.

## 6. The real-life twin and the game twin

Every domain exists twice (`docs/design/two-realities.md`). **Real life:** a volunteer group, a
household, a club, a cooperative: the app's Organisations page, always real. **The game:** a ship's
crew and a cooperative aboard the fleet: rung 8 lets an organisation be a crew in the world, its
roles mapping to the ship ranks that already exist (`can_edit_ship`, household plot permits), with
the same signed log, so a crew's roster is as private as a club's. The game never needs a server
table for a crew either.

## 7. The rungs, each with its budget

Budgets: organisations are a page, not part of the 3D frame. Per-frame cost is the page's drawing
only, while it is open; the fold runs when the log changes, never per frame (in-memory, rebuilt on
every change of its source, and every frame with the reuse switch off).

| Rung | What it adds | Per frame (page open) | Fold, on a change | Network |
|---|---|---|---|---|
| **1** | The log, the fold, roles as data, invitations accepted by the invitee, the directory with privacy levels, the audit log, both apps, the registry's `orgs.*` actions | under 0.5 ms to draw 200 members | about 0.3 ms a signature checked: 200 entries in about 60 ms, on a change only | None: the person carries text (about 7 KB an entry) |
| **2** | Delivery as sealed DMs to each member and to your own devices; transfer of ownership; checkpoints; guilds retired (built 2026-11-15). Organisers-only names kept from members moves to rung 3 (section 8b) | unchanged | unchanged | One sealed DM per member per change (about 45 KB: an entry padded to 32,768 bytes, sealed, as base64); a 50-member group's change is about 2.2 MB in total, once |
| **3** | Events in the one Calendar with answers and reminders; announcements and the organisation's chat in the one Chat (section 8c) | under 1 ms (a month view) | unchanged | An entry about 45 KB a member; a line or answer about 23 KB a member, within the door's daily budget |
| **4** | Sign-up forms, surveys and a booking page (for members, or a public page through a server) | under 1 ms | unchanged | Replies travel as sealed DMs to the organisers; a public booking page is the one place a server sees a form, by the organisation's choice |
| **5** | Shared folders (the Files page with an organisation place) and shared tables; organisation-scoped tasks | under 1 ms | unchanged | Files by the existing file passes and transfers; table edits as sealed DMs |
| **6** | Decisions, brought forward to follow rung 3 (the operator's order for TIER 0 item 3) and planned in section 8d: proposals and votes as entries of the organisation's own log, ordered by the minute book, on the one Governance page; never a server's `proposal_v1` | under 1 ms (100 proposals on the Governance page) | the minute book and the count add under 20 ms at 10,000 entries | An entry about 45 KB a member (a proposal, vote, page or caught-up); about 30 entries a proposal for 10 members, 110 for 50 (section 8d.6) |
| **7** | Large organisations: an organisation key, one sealed blob per change in an opaque mailbox; public organisations listed by a server | unchanged | unchanged | One blob per change, about 8 KB, whatever the size |
| **8** | The game twin: an organisation as a ship's crew or cooperative, roles mapped to ship ranks | none in the 3D frame (ranks resolved on change) | unchanged | Only gameplay state, as today |
| **9** | Printable material through Typst | none | none | none |

Infinite-of-x: roles, permissions and every word are data (`data/orgs/roles.json`, `en.json`);
an organisation has as many custom roles and members as it likes (rung 1 caps a log at 10,000
entries to bound the fold; rung 7 lifts the cap with checkpoints).

## 8. Rung 1, as built (2026-11-14)

- **The rules** in `crates/humanity-protocol/src/org.rs`: building each object, the fold, the
  directory and the audit log views, the invitation's proof chain, the carried text. The website's
  `web/shared/org-log.js` folds the same frozen log to the same state
  (`scripts/tests/org-log-web.test.js` and `org::tests::the_frozen_log_folds_as_recorded`). The log,
  `scripts/tests/fixtures/org-log-v1.json`, was built and signed by the website's code
  (`scripts/gen-org-fixture.mjs`) with the expected state written by hand, so the desktop checks
  the website's signatures and encoding; it is also the saved shape's guard.
- **The desktop page** `src/gui/pages/orgs.rs` (Chat > Organisations): your organisations, start
  one, open a text (an invitation, an acceptance, an update), and per organisation the members
  (the directory), invite, roles, the record of changes (the audit log), settings and "me here",
  each control with its words by key and its hint. Logs kept by `src/gui/orgs_store.rs`.
- **The website** `web/pages/orgs.html` and `orgs-app.js`: the same page, signing with the
  person's key as the Governance page does.
- **The registry** (`data/admin/actions.json`, category `orgs`): `orgs.found`, `orgs.open`,
  `orgs.accept`, `orgs.invite`, `orgs.withdraw`, `orgs.remove`, `orgs.leave`, `orgs.assign`,
  `orgs.role_set`, `orgs.role_drop`, `orgs.listing`, `orgs.settings`, `orgs.directory`,
  `orgs.log`, `orgs.share`, `orgs.forget`, each `"run": "device"` with the `org_permission` it
  needs. The run endpoint refuses them; both apps' "Every admin action" lists say where they run
  (`every_organisation_change_is_a_registry_action_that_runs_on_the_device`).
- **The relay** refuses `org_` objects in `put_signed_object`, the one door for submissions and
  gossip (section 3), and keeps nothing about organisations.
- **Not wired yet:** an AI drives the page through the registry's list today, not yet through the
  dev IPC (the registry's own rung for device actions).

## 8b. Rung 2, as built (2026-11-15)

- **The rules** (`crates/humanity-protocol/src/org.rs`, twin `web/shared/org-log.js`): `prev`,
  holding, the causal order, checkpoints, `transfer` and `accept_transfer`, `fold_invitation`. The
  frozen log `scripts/tests/fixtures/org-log-v1.json` was rebuilt on purpose with `prev` (rung 1's
  entries had none) and now also holds a handover, a refused acceptance by the wrong member, a voided
  change by the old owner and a held entry; both apps fold it to the hand-written record.
- **Delivery** (`src/gui/org_mail.rs`, `src/engine/org_mail.rs`; website `web/shared/org-mail.js`
  and the Delivery section of `web/pages/orgs-app.js`): each signed change is queued at once, kept in
  the encrypted organisations file (desktop) or value (website) until sent, and sent as a sealed-sender
  v2 DM `[[hum:org:v1]]{carried text}` to every member of the organisation as it is after the change,
  to the person a removal names, and to my own mailbox (my other devices); an invitation also goes to
  the person invited as the invitation text. Sealing uses only the key on the member's own key card,
  checked and pinned (a member with no card yet is asked for one and waits). Sends go at the server's
  `dm_put` pace. The inviter's app, seeing an acceptance of its own invitation, forwards it to the
  other members and sends the new member the whole log.
- **Taking** a note: from my own key; from a member (or an open invitee or handover recipient) of an
  organisation I am in; or an invitation for me from its inviter. A note from someone this device
  does not yet know as a member waits in memory for the log that proves them; anything else is not
  merged, so a removed member's or a stranger's notes never fill the log. Whatever is taken, the fold
  checks.
- **Through "who can reach me"**: a member whose message setting keeps the sender out gets nothing
  (the relay refuses the note, reason `reach`); the page names them and offers Share the latest. The
  desktop's notes carry the friendship pass the member gave the sender, as every control message does;
  **the website's do not yet** (the passes live in the chat's own store), so from the website a member
  whose setting is "friends" is reached only through the fallback for now. **Since 2026-12-09 (rung 0,
  the organisation door) both apps' notes carry the member's organisation pass instead**, so a member
  who joined with the accept card's box ticked gets them whatever the setting (below, *Decided*).
- **Proof**: `org::tests` (held then applied, a backdated change voided, a handover needs both
  signatures, the frozen log), `org_mail_tests` in `src/gui` (whole notes, a removed member stops
  receiving, who is taken, the inviter forwards, the website's notes of one delivery applied here),
  `engine/org_mail_tests.rs` (two desktop apps: invitation, acceptance, the whole log, a change
  applied in the other app, the removal reaching the removed member and nothing after it; a forged or
  stranger's change never applied), `scripts/tests/org-log-web.test.js` and `org-mail-web.test.js`
  (the website's twins, the same note bytes `scripts/tests/fixtures/org-note-v1.json`).
- **Not in rung 2** (moved to rung 7, section 8c.9): keeping an organisers-only member's chosen name out of what is
  sent to other members. The name sits in a signed `listing` entry, and every member must hold every
  entry for `prev` to work, so this needs the name to travel apart from the entry (a commitment in
  the entry, the words sealed to organisers), a format change of its own.

## 8c. Rung 3, planned 2026-12-10: events, announcements and the organisation's chat, in the pages that exist

**Status:** 3w (the website's organisation engine shared) built 2026-12-10; 3b (my own events between my own devices, both apps: `[[hum:cal:v1]]` notes to myself packed, sealed and merged the tasks' way, held to `scripts/tests/fixtures/calendar-note-v1.json`, a change waiting in the sealed record until it went, `CTL_CAL` swallowed by both chats, the calendar out of `chat-p2p.js`, the page's one line with the 30 days) built 2026-12-14; 3a (one event record, `crates/humanity-protocol/src/calendar.rs` and `web/shared/calendar-event.js`, my own events kept per identity, sealed) built 2026-12-10; 3c (the fold learns `event` and `announce`, both permissions enforced, the limits, the two registry actions, the Changes used line, both apps) built 2026-12-10; 3d (organisations' events in the one Calendar of both apps: ticks per calendar kept with my own events, read-only without `calendar.edit`, Edit and Cancel event signed and sent to every member, the Calendar choice, the Coming up card and its fragment link, the month worked out once a frame inside 1 ms for 1,000 events (a median 0.40 ms in a release build, 2026-12-11, once the frame's zone remembered its span), the website Calendar on the shared engine and keeping the organisations once their keeping tab closes; one set of event rules, `calendar::Rules` `MINE` and `ORG`, used by `org.rs` and `org-log.js` with no format changed) built 2026-12-10; 3e (answers: the `rsvp` light item read strictly and alike in both apps, its outbox, the acceptance rule, counts and names on the event card of both apps, answers riding on the pass note to a newcomer for coming events, counted in the note's bytes, `orgs.answer` in the registry) built 2026-12-13; 3f (reminders: kind `event_reminder` and scope `device` in the data file and both rule twins, one set of due and rang-once rules in `crates/humanity-protocol/src/calendar_remind.rs` and `web/shared/calendar-remind.js` held to one fixture, the desktop's once-a-minute look in `src/engine/reminders.rs` (tray included), the website's in an open Chat tab, `web/chat/chat-reminders.js`, an organisation event's Remind me on its card, kept sealed with my own events) built 2026-12-14; 3g (the organisation's chat and announcements in the one Chat of both apps: the `say` light item read strictly and alike in both apps, one record per line on the device, the Groups row with its unread dot, the conversation under `org:<id>` with the ordinary rows and composer, the announcement tick and strip and the timeline's Announcement cards, the `org_line` and `org_news` notices, the conversation's menu with its download line, the accept card's words, the Latest announcement card on the organisation page, `orgs.say` in the registry) built 2026-12-14; the other rungs planned.

**The operator's rule** (2026-12-10, verbatim): "Is this going to result in a second calendar page or can we unify
them all? I want to avoid as many duplicate pages as possible." So rung 3 adds no page and no tab:

- **Events** go into the one Calendar (Apps > Calendar: `src/gui/pages/calendar.rs`, `web/pages/calendar.html` +
  `calendar-app.js`).
- **Chat and announcements** go into the one Chat (its Groups list: `src/gui/pages/chat/`, `web/chat/`).
- **The organisation's own page** (Chat > Organisations) shows two short summaries that open those pages.

Scope (operator, 2026-12-10): the first build has the minute book only and rung 1's cap of 10,000 changes; the
round-eight design (`docs/reference/research/2026-12-08-org-round8/design.md`) is frozen, and only its section 3
(the door) governs delivery.

### 8c.1 What a person sees and does

**The Calendar (both apps).**

- **Choosing calendars.** A row of ticks above the month: "Mine", then one per organisation I belong to. Each shows
  or hides its events, kept on the device. Events sit in the grid as today (dots on the desktop, chips on the
  website). A cancelled event is struck through.
- **An event's card.** Title, when (in my own time), place, details, and which calendar it belongs to.
- **On an organisation's event:** Going, Maybe and Can't go (one tap, changeable); a count such as "12 going, 3
  maybe" that unfolds into names (a member listed for organisers only is counted, not named, as in the directory);
  "Remind me": none, at the start, 10 minutes, 1 hour or 1 day before (the choices are data).
- **Who can change it.** Someone holding `calendar.edit` also gets Edit and Cancel event; everyone else reads "Only
  the organisation's organisers change this event."
- **Adding an event.** The desktop's Add event form and the website's + Event gain a "Calendar" choice: Mine, or an
  organisation where I hold `calendar.edit` (absent when there is none). The desktop also gains Place and Repeat
  (the website already has Repeat), and Edit and Delete for my own events (only the website has them today).
- **Phone** (412 points; the website at 375 px): the ticks wrap; the month grid comes first, then the day's events
  in one column; the card and the form fill the width. Today the desktop page puts two columns of 330 and 280
  points side by side, which does not fit a phone, so on a phone it stacks.

**The Chat (both apps).**

- **Where it is.** Each organisation I belong to is a row in the Groups list beside the P2P groups, with an unread
  dot. It opens in the ordinary message rows with the ordinary composer, so replies, emoji, the chat footer on other
  pages and the phone's one-column layout all come with it.
- **Announcements.** The newest sits in a strip at the top of the conversation, where the key-change notice goes
  (`chat/key_change.rs`); every announcement also appears in the timeline as a card marked Announcement. Someone
  holding `announce.post` sees one extra tick by the composer: "Post as an announcement".
- **Joining later.** Messages from before I joined are not there, and the conversation says so once at the top.
  Events and announcements are there, because they are in the log.
- **The conversation's menu:** mute (the existing conversation mute), Open the organisation, and how much the chat
  downloads (8c.3).
- **Blocking.** Lines from someone I blocked are hidden, as everywhere in Chat (the filter in `rows.rs`); their
  changes to the organisation still count.

**The organisation's own page (both apps).** Two short cards above the tabs: "Coming up" (the next three events with
their counts, and "Open in the Calendar", which opens that day with this organisation shown) and "Latest
announcement" (its first lines, and "Open the chat"). Settings gains one line: "Changes used: 312 of 10,000", so a
group sees the cap coming.

**The accept card and Me > Updates from members.** The box would read: "Let this organisation's members, now and
later, send my app its updates, events and group chat (never private messages). You can turn this off any time."
Turning the door off for a member, or for the whole organisation, stops all of it. (The operator approved a pass for
change notes on 2026-11-15, and on 2026-12-10, asked whether it should also carry events and group chat, answered:
"Agreed. We want to avoid silent failures.")

### 8c.2 The data: signed entries or light items, and why

**The rule.** Anything that decides who may do what, or that a newcomer must see, is a signed entry in the log.
Anything numerous, personal and short-lived is a light item in the organisation's sealed note. A signed entry is
about 8.5 KB: every member's fold checks it (about 2.3 ms a signature), every member holds it forever, and it counts
toward the 10,000-change cap. A light item is a few hundred bytes, riding in a note whose sealed-message signature
already proves who sent it.

| What | Travels as | Who may (roles as data, `data/orgs/roles.json`) | Why |
|---|---|---|---|
| Event: add, edit, cancel | signed entry, act `event` | `calendar.edit`, checked by the fold | A removed organiser's backdated event must be voided (section 2.5); newcomers need every event; there are few |
| Announcement: post, edit, withdraw | signed entry, act `announce` | `announce.post`, checked by the fold | Same reasons |
| Answer (Going, Maybe, Can't go) | light item `rsvp` | any current member | One per member per event: 30 members and 100 events a year would use 3,000 changes a year, the cap gone in about 3 years |
| Chat line | light item `say` | any current member | Hundreds a day |
| My own event | note to myself, `[[hum:cal:v1]]` (8c.6) | me | It is mine alone, like my own tasks |

`roles.json` needs no change: `calendar.edit` and `announce.post` are already listed with `enforced_from: 3` and
granted to owner and admin, and organisations founded earlier copied them into their founding. Chatting and answering
need only membership. Any holder of `calendar.edit` may edit or cancel any event; the record of changes shows who.

**`event`.** Payload `{act: "event", event: {...}}`, canonical CBOR; my own calendar uses the same fields as JSON.

| Field | Meaning |
|---|---|
| `id` | 32 lowercase hex, 128 random bits. The first `event` with an id creates it; each later applied one (in fold order) replaces every field |
| `title` | 1 to 120 characters |
| `day` or `at` (exactly one) | `day`: a date `YYYY-MM-DD` for an all-day event, with `last_day` for several days. `at`: the start in Unix ms, with `until` (ms, after `at`) |
| `repeat` | `daily`, `weekly`, `monthly` or `yearly`, with `repeat_until` (a date, on or after `day`; absent, it repeats with no end, as my own calendar's repeats do today). Occurrences step in the reader's own calendar from the first one's local date and time; monthly on the 31st skips shorter months; yearly on 29 February skips other years |
| `place` | up to 200 characters |
| `details` | up to 2,000 characters |
| `color` | `#rrggbb` |
| `cancelled` | true: shown struck through and never removed, so members see it was called off |

My own events also carry `remind` (minutes before), `updated_at` and `deleted` (the merge my own tasks use).

**`announce`:** `{act: "announce", id, text (1 to 4,000 characters), withdrawn?}`; a later one with the same id edits
or withdraws it. At the limits an `event` entry stays under about 22 KB and an `announce` under about 30 KB, so
either fits one note.

**As built in rung 3c.** Lengths count characters (Unicode scalar values), the same in both apps; `details` and an
announcement's `text` may hold line breaks and tabs but no other control character, `title` and `place` none at all;
the `id` is lowercase hex only, `color` either case. The fold checks the permission first, then the limits: an empty title, or a `title`, `place`, `details`
or `text` over its limit, is refused as `over_limit`, named in the record of changes; a field of the wrong kind, both
or neither of `day` and `at`, an `until` not after `at`, a `last_day` before `day`, or a date that does not exist, makes
the entry unreadable (`malformed`). Times are at most 2^53 - 1 ms, the largest the website reads exactly. The
shapes are `OrgEvent`, `event_problem` and `announce_problem` in `crates/humanity-protocol/src/org.rs` and their
twins in `web/shared/org-log.js`; the Calendar's own event record (rung 3a) can share `is_date` and the field rules.
Every change, an event or an announcement included, counts toward the 10,000 (`OrgState::changes_used`, shown in
Settings in both apps).

**Light items.** The organisation note (`[[hum:org:v1]]{"hum_org":1,"org":...,"objects":[...]}`) already carries
`passes` beside `objects`; it gains:

- **`"say"`:** `[{"id": "<32 hex>", "ts": <ms>, "text": "...", "re": "<line id>"?}]`, text up to 2,000 characters,
  so an ordinary line stays in the 16,384-byte padding size.
- **`"rsvp"`:** `[{"event": "<id>", "n": <occurrence number, 0 for a one-off>, "say": "yes"|"maybe"|"no", "at":
  <ms>}]`. Numbering occurrences gives the same answer in every time zone; per member, event and occurrence the
  larger `at` wins.

**How a light item is taken.** The sender is the sealed message's own signed `from`, which both apps already check
before reading. It is accepted only from a current member of my copy of the organisation (after the note's own
entries are merged) or from my own key (my other devices), and otherwise dropped unread; unlike entries from a key
not seen yet, light items are never set aside to wait. Lines are kept once by `id`; nobody edits or removes a line in
rung 3.

**As built in rung 3e (2026-12-13).** Checked against the code: `crates/humanity-protocol/src/org_answers.rs` and
its twin `web/shared/org-answers.js`.

- **Read strictly, as JSON.** `rsvp` is JSON in the note, not CBOR, so it has one strict field reader per app, held
  to each other by the shared fixture (`scripts/tests/fixtures/org-note-v1.json`, `answers.reads`): an answer has
  exactly the four keys; `event` is 32 lowercase hex; `say` exactly `yes`, `maybe` or `no`; `n` and `at` whole
  numbers from 0 to 2^53 - 1 (`2.0` and `1.8e12` read as whole, `1.5`, -1 and 2^53 refused). One bad answer, or
  more than 512, refuses the note's whole list; the note's entries and passes are taken as before. A repeated key
  reads as its last, in both.
- **Kept.** Per member, event and occurrence the larger `at` wins; on the same `at`, the larger word in byte order
  (`yes`, then `no`, then `maybe`), so every device keeps the same answer whatever order the notes came in. At most
  512 answers a member are kept, the oldest `at` dropped first. My own answer is dated now, or one past my last
  answer to that occurrence, so it always wins on my devices. The desktop keeps the answers in a sealed
  `<hash>.answers` file beside the organisations' records; the website in the store's `answers` part.
- **Taken.** From my own key always; otherwise only from a member of the fold after the note's entries are merged.
  A note set aside to wait keeps no answers; an answer from someone later removed is not counted once the removal
  is in (the count reads the members of my copy each time).
- **Counted and named.** The card counts current members' answers; a member's name shows when the directory lets me
  read it and `names` allows it, else "a member". Nothing of it is kept between frames.
- **Riding on the pass note.** When a delivery carries my own pass to a member (`from` and `to` both absent on the
  pass), my answers to occurrences that are not over, of events in my copy that are not called off, ride with it
  (`org_answers::coming`, the first occurrence that has not ended looked for over today to a year ahead, as Coming
  up does). Answers are packed after passes and before entries, each counted in the note's bytes with the list's
  own `,"rsvp":[]` and commas, at most 512 a note.
- **The reserve.** A delivery of answers alone waits in the door's reserve (section 8c.3); my own mailbox's copy
  never does. Answers riding with my own change or my pass go with it.

**As built in rung 3g (2026-12-14).** Checked against the code: `crates/humanity-protocol/src/org_chat.rs` and its
twin `web/shared/org-chat.js` (the rules), `src/gui/orgs_store_chat.rs` (the desktop's store),
`src/gui/pages/chat/org_chat.rs` and `web/chat/chat-orgs.js` (the conversation), `src/engine/org_chat.rs` (the
notices), the Chat section of `web/shared/org-engine.js`.

- **Read strictly, as JSON.** A line is `{"id", "re"?, "text", "ts"}`: `id` and `re` 32 lowercase hex, `ts` a whole
  number from 0 to 2^53 - 1 however written, `text` 1 to 2,000 characters with no control character but the line
  break and the tab (a carriage return is refused) and no unpaired surrogate. A key too many, or missing, or more
  than 512 lines, refuses the note's whole list; its entries, passes and answers are taken as before. Held to each
  other by the fixture's `say.reads` and its eight notes (`scripts/tests/fixtures/org-note-v1.json`).
- **Taken and kept.** From my own key always; otherwise only from a member of my copy once the note's entries are
  merged, never set aside. Kept once by writer and id, listed by the writer's date, then writer, then id, so every
  device shows one order. A line goes only to the members of the writer's copy when it is said, so a newcomer
  gets no earlier lines; the line at the top of the conversation says so ("You joined after this chat began"), or
  marks the start of the chat for someone there from the founding. A switched-off member's line is dropped on
  either path, as their changes are.
- **Kept on the device.** The desktop: one file per organisation beside the main file, each line and each read
  mark its own sealed record appended, nothing rewritten (section 8c.2's one record per line); forgetting the
  organisation deletes it. The website: one IndexedDB record per line (`s:<org tag>:<line tag>`), the read marks in
  the body. Lines said in another tab reach the keeping tab with its handoff.
- **Packed and paced.** Lines are packed after passes and answers and before entries, each counted in the note's
  bytes with the list's own `,"say":[]` and commas, at most 512 a note (five lines to one member share one note). A
  delivery of lines alone waits in the door's reserve; a `door_budget` refusal keeps the lines in the outbox and the
  composer says so ("waiting for tomorrow's allowance") until the relay's next day.
- **Seen.** The Groups list of both apps gains a row per organisation with an unread dot (lines from others got
  after my last read; my own never count). The conversation shows the newest 400 lines; every announcement is also
  a card in the timeline marked Announcement, and the newest not withdrawn stands in the strip at the top. The
  composer's "Post as an announcement" tick shows only with `announce.post` and signs an `announce` entry; a tick
  someone may not have sends a line. The menu holds mute, Open the organisation and the download line (lines from
  others got over the last 7 days, at about 23 KB each as they arrive: 200 a day is about 4.7 MB a day). A blocked
  person's lines are kept but hidden and ring nothing; their announcements, being changes, still show. Attachments
  and typing indicators are off in the conversation (an attachment would post in the open).
- **Notices.** `org_line` (a line from someone else; scope person, conversation `org:<id>`, so muting the
  conversation or the writer's notification level on their card applies) and `org_news` (an announcement posted or
  changed, or an event added, changed or called off, by someone else; level mentions). Only a live arrival rings;
  a mailbox page's lines show as unread.
- **Named by the directory's rules.** A line's writer shows as the directory lets me read them, else "a member"
  (`org_chat::writer`, `writer` on the website); a former member by their id.

### 8c.3 Delivery and its cost

**Nothing new on the relay, and no new transport.** Every entry already goes to every member and to my own mailbox
(`org_mail::deliveries`). Light items ride the same outbox, are packed by bytes with entries and passes (`pack_notes`
counts them the way it counts passes), and travel through the door or the ordinary path at the server's pace. Items
waiting for the same member share one note, so five lines typed in a row to 50 members make 50 notes, not 250; my
own copies go to my own mailbox free (self-copies cost nothing).

Before any text, a sealed note's inner part carries two keys and a signature (about 12.3 KB); it is padded to 256,
1,024, 4,096, 16,384, 32,768 or 65,536 bytes, sealed, and sent as base64.

| What | Padded to | Per member | 50 members, once | Counts toward |
|---|---|---|---|---|
| Event or announcement (one entry, about 8.5 KB) | 32,768 | about 45 KB | about 2.2 MB | one change of the cap, and the door budget |
| Chat line or answer | 16,384 | about 23 KB | about 1.15 MB | the door budget only |
| My own event (note to myself) | 16,384 or 32,768 | nothing to anyone else | none | nothing |
| A reminder | nothing sent | 0 | 0 | nothing |

- **The door's daily budget.** By default each sender may send 256 MiB of door mail a day (`door_day_mib`), with a
  quarter kept for signed changes and joins. Light items stop where answers and histories already stop
  (`waits_for_reserve`), and the composer says the rest goes tomorrow; a `door_budget` refusal waits in the outbox
  until the relay's next day. That leaves about 8,600 member-copies of lines and answers per sender per day: about
  175 lines a day in a 50-member organisation, about 450 in a 20-member one.
- **Speed.** The relay takes 8 notes at once from a sender, then 1 a second, so a line reaches the 49th member about
  40 seconds after the first. A chat of hundreds of people belongs to rung 7.
- **Download.** A member of a 50-member organisation whose members send 200 lines a day downloads about 4.7 MB a day
  for it; the conversation's menu says so.
- **Newcomers.** Events and announcements are in the log, so a newcomer receives them with the whole log (about 9 KB
  each). Members' answers for coming events ride on the note each member already sends a newcomer with its pass.
- **The cap.** Events, edits and announcements share the 10,000 changes with membership. A busy club (three events
  and two announcements a week, plus edits) uses about 400 a year; the Settings line shows the count.

### 8c.4 Reminders, through the existing notices

Worked out on the device only, from what it holds: never a web push, never a time sent to a server (the rule in
`docs/design/tasks.md` section 8). What rings: my own events that have a `remind`, and an organisation's events I
answered Going or Maybe to, at the time I chose on the card (default 1 hour, `org_remind_default` in
`data/calendar/event_form.json`, the file the form's other choices are in).
Where: the desktop's notice pump checks once a minute, including the tick that runs while the app is in the tray; the
website rings only from an open Chat tab, like every website notice. Each occurrence rings once; the device remembers
which have fired.

**As built (rung 3f, 2026-12-14).** Checked against the code 2026-12-14: the default lives in
`data/calendar/event_form.json` (there is no `data/calendar/calendar.json`; this section named one until today).

- **The rules, one set in both apps:** `crates/humanity-protocol/src/calendar_remind.rs` and
  `web/shared/calendar-remind.js`, held to `scripts/tests/fixtures/calendar-remind-v1.json`. An occurrence is due
  from its reminder's time (its start, timed or local midnight for an all-day one, less the minutes) until its start,
  or five minutes after the reminder's time when that is later (so one at the start rings, and a minute the device
  missed while asleep is caught); a cancelled event never rings.
- **What rang** is a list of `{cal, event, n, start}` (`cal` `mine` or the organisation's id) kept in my events'
  sealed record (desktop `calendar/<hash>.mine`, website the `humanity_dms` record), beside the reminder picked for
  each organisation event (`{cal, event, remind}`). Both are state, not a cache: what this device did and what I chose.
  An entry is forgotten a day after its occurrence started. Only a reminder that rang is remembered: one quiet hours
  hold back is looked at again each minute and rings when they end, while it is still due. Two website tabs saving
  take in each other's.
- **The kind:** `event_reminder`, scope `device`. The rule skips `not_loaded` for this scope (a server out of reach
  never silences a reminder); quiet hours apply once the switches are known, so each app's first look of a run waits
  a minute for them unless they are already here.
- **The website** rings from one Chat tab at a time (the Web Locks lock `calendar-reminders:<identity>`). It reads
  the organisations' store without keeping it (`HosOrgEngine.peek`), so an organisation's events and answers are
  as fresh as the Organisations or Calendar page last left them in this browser.
- **Rung 3g** adds `org_line` and `org_news` (below) with the organisation's chat.

New kinds in `data/notifications/notifications.json`, words by key, one sound each, set in Settings > Notifications >
Sounds: `event_reminder` (a new scope, `device`, a notice the device raises for the person; only Mute everything and
quiet hours stop it); `org_line` (a line in an organisation's chat; scope `person`, conversation `org:<id>`; muting
that conversation stops it, and the sender's own notification level applies); `org_news` (an announcement, or an
event added, changed or cancelled; same scope and conversation). As with every notice today, only live arrivals ring;
what a mailbox page brings on connecting shows as unread.

### 8c.5 Privacy

- **The relay** keeps no table, route or record for any of this (`organisations_leave_no_trace_on_the_relay` stays
  green). It sees what rung 0's D8 lists, only more often: bursts of sealed notes from one sender to the same
  members, padded to a fixed size. From that it can tell how often a group talks and the rough length of each line;
  it never sees an event, a word, a name or the organisation.
- **Members** see their organisation's events, announcements, answers and chat, named by the directory's rules (a
  member listed for organisers only appears to other members as "a member"). Section 4's "what this does not
  protect" applies: every member holds the raw notes.
- **Non-members and former members** get nothing new, because delivery goes only to current members; what a former
  member already received stays with them, and the page says so.
- **Newcomers** see every event and announcement but no earlier chat, the P2P groups' default.
- **Links between pages** carry the organisation in the fragment (`/calendar#org=<id>&day=2026-12-19`,
  `/chat#org=<id>`), never in a query, so a server's access log never learns which organisation someone opened.

### 8c.6 My own events between my own devices: decided yes

They travel exactly as my own tasks do (`docs/design/tasks.md` sections 2 to 4): `[[hum:cal:v1]]{"events":[...]}`,
an ordinary signed, sealed message from me to me, into my own mailbox on every server the device is connected to,
packing as many records as fit in 19,000 bytes. The merge: per id, the larger `updated_at` wins and a deletion wins a
tie; deleted events leave a small kept marker. Storage is per identity and encrypted like my own tasks: desktop
`calendar/<hash>.mine` under BLAKE3 `derive_key("hum/calendar-mine/v1", seed)`; website a record in the Tasks store,
scoped by SHA-256 of `<identity>\ncalendar-mine`, HKDF info `hum/calendar-mine-web/v1`. A file that does not open is
set aside and never written over. With no identity unlocked the Calendar says my events open with it (the website's
limit is the Tasks page's: it needs the identity Chat saved in this browser).

Why yes: today an event lives on one device only (the desktop's `personal.json`, the website's `hos_calendar_v1`),
so a person with a phone and a computer has two calendars, the duplication the operator asked to end; and notes to
myself already exist in both apps and pass every server limit free. Not the organisation log (an 8.5 KB signed change
against a cap, for one reader) and not the website's device-to-device sync (`chat-p2p.js`: website only, both devices
open at once, unencrypted), which stops carrying the calendar. A device away longer than the mailbox keeps mail (30
days) sees only the last 30 days of changes; the page says so.

**As built (rung 3b, 2026-12-14).** Checked against the code on 2026-12-14. The desktop: `src/gui/calendar_mine.rs`
(`note_texts`, `parse_note`, the `unsent` list) and `src/engine/calendar_notes.rs` (`pump` each frame after a
change, `flush` on every member list, `screens_dm` in `engine/dm.rs` `ingest_dm` and `engine/bg_connections.rs`
`bg_screen`); the website: `web/shared/calendar-mine.js` (`noteTexts`, `parseNote`, `notesOn`, the `unsent` and `hw`
lists) on the Calendar page's relay session, which the organisation engine now shares (`web/pages/calendar-app.js`
`startNotes`). The packing and the sealing are the tasks' own (`gui/mine_tasks.rs` `pack_notes`, `mine-tasks.js`
`packNotes`, `sealSelfNote` and `openSelfNote`). A note is read strictly, alike in both apps: strict JSON, exactly
`events`, each record exactly the event record's fields with `id` and `updated_at` always there and none written
null, then the record's rules. A change is kept before it is sent: its id waits in `"unsent"` in the same sealed text
(after `"rang"`, left out while empty, the same bytes in both apps) until its note went, so a closed app or page, or
no connection, loses nothing; the website also keeps its mailbox read position per server there (`"hw"`, as the
Tasks page does) and moves it by BUG-466's rule. ONLY the events travel, with their deletion markers: the ticks
(8c.1), the reminder chosen for each organisation's event and what rang (8c.4) stay on each device, so a calendar
ticked off on the phone still shows on the computer. Two limits, said here as the tasks' are: the website reads my
mailbox for these notes only while the Calendar page is open (the Chat tab swallows them), so on the website an event
made on another device rings its reminder once the Calendar page has been opened since; and two open website tabs
that both made changes with no connection may leave one change to go with that event's next change, as with tasks.

### 8c.7 Words, hints and the registry

Every word by key with `node scripts/i18n-add.js`, every control with a hint: `calendar.*` (the ticks, the Calendar
choice, place, answers, remind, cancelled, the read-only line), `orgs.*` (Coming up, Latest announcement, Open in the
Calendar, Open the chat, Changes used, the accept card, the newcomer line), `chat.org_*` (the announcement tick and
strip, the budget line, who gets these), `notifications.kind_*` (the three new kinds). The screen says Going, Maybe
and Can't go, never "RSVP". `data/admin/actions.json` (category `orgs`, run on the device) gains `orgs.event` (needs
`calendar.edit`), `orgs.announce` (needs `announce.post`), `orgs.answer` and `orgs.say` (membership only).

### 8c.8 Reused, not rebuilt

- **Calendar:** the grid and form in `calendar.rs`; the views and modal in `calendar-app.js`; `widgets::Button`,
  `card`, `form_row`, `dialog`; `hold_confirm`.
- **Organisations:** `humanity_protocol::org` (the fold, checkpoints, `OrgsPage::sign`); `org_mail::deliveries` and
  `pack_notes`; the outbox and its one-record-per-object store; the door's passes, budget and switches;
  `org_door::gate` and `ordinary_gate`, which now also gate light items.
- **Chat:** the P2P-group path, where a conversation's lines load into `chat_messages` under its channel name, here
  `org:<id>`; `rows.rs`, `composer.rs`, `is_private_channel`, `mute_menu.rs`, the strip from `key_change.rs`, the chat
  footer and the phone layout; on the website the list in `chat-groups-p2p.js` and the message view. New code in
  files of its own (`chat/org_chat.rs`, `web/chat/chat-orgs.js`), as `tests/file_size_ratchet.rs` requires.
- **Notes to myself:** `gui/mine_tasks.rs` and `web/shared/mine-tasks.js` (the sender, the unsent marks, the mailbox
  reader and the merge), reused for a second marker and record.
- **Notices:** `notifications::decide` with its website twin `notify-rules.js`, `engine/notify.rs`,
  `web/chat/chat-notify.js`.
- **The website's organisation engine:** rung 3w moves the store, delivery and door code (roughly the first 900 lines
  of `orgs-app.js`) into `web/shared/org-engine.js`, loaded by the Organisations, Calendar and Chat pages, using the
  page's `relay-session.js` connection when there is one. Only one tab sends and writes the state record, under a Web
  Lock; any tab may sign, adding its entries and outbox items to the store for the lock holder to send. **Built
  2026-12-10:** the other tab puts its entry's record and a handoff record (`h:<when>:<id>`: the entries, any outbox
  items, the accept card's box) in one transaction; the keeping tab, told over a BroadcastChannel and once a minute,
  queues each entry's deliveries from its own copy as for one it signed, writes them with the state record and
  deletes the handoff in one transaction, then sends: the change goes once (`scripts/tests/org-engine-web.test.js`).
  The Organisations page in a tab without the lock still says they are open in another tab, as before.

### 8c.9 Cut, or left for later

- **Cut:** a new page; a new tab on the organisation's page; a P2P group (its member list and keys are cached on the
  relay, `p2p_group_epochs`, the very thing rung 3 must not give a server).
- **Later:** editing or deleting a chat line, and an organiser removing someone else's line (removing the member is
  the tool); "leave the chat", so members stop sending you lines (phones on mobile data); members proposing events;
  skipping one occurrence of a repeat; events open to non-members (rung 4's public pages); event lines in the chat
  timeline; a time-zone database (a repeating event seen from another zone may be an hour off around a daylight-saving
  change, and the card says so); week and day views on the desktop (the website has them); loading chat older than the
  device kept; search in an organisation's chat; an organisation's chat as one sealed message for all members (rung 7).
- **Moved out of rung 3:** keeping a member's organisers-only name from other members (section 8b) needs the name kept
  apart from its signed entry, so it goes with rung 7's organisation key.
- **The Organiser idea** (tasks.md, not approved): if it lands, the event record here becomes its dated entry.
- **The minute book** (next, with votes) records `event` and `announce` entries like any other; nothing here depends
  on it.

### 8c.10 The rungs: one agent each, every test seen red first

3a, 3c and 3w can run at once (different files). 3w, and every rung touching `org_mail`, `org_door` or
`orgs-app.js`, waits until the door's finishing work has merged. Each rung updates FEATURES, STATUS, PAGES and this
section's status line in its own commit.

| Rung | What it builds | Needs | Proof (red first) |
|---|---|---|---|
| **3a** | One event record and its store, both apps: the 8c.2 fields; repeat expansion; the per-identity encrypted store (cryptography.md gets its two labels); desktop Edit, Delete, Place and Repeat; the phone stack; the website on the same record (Settings' export and clear lists updated) | none | `scripts/tests/fixtures/calendar-event-v1.json` read and written to the same bytes by both apps, repeats expanded (weekly across a daylight-saving change, monthly on the 31st, yearly on 29 February) and the merge cases; an event survives a restart; an unreadable file is set aside; edit and delete pass interaction tests; the Calendar's count in `tests/fixtures/phone-path-budget.txt` does not rise; snapshot |
| **3b** | My own events between my devices (8c.6), both apps; `CTL_CAL` swallowed by both chats; the calendar removed from `chat-p2p.js`. Built 2026-12-14 (8c.6, As built) | 3a | An event made on one device arrives on the other and never on another person's, across both apps (`calendar-note-v1.json`); the frames hold no word of it, only a sealed `dm_put` to my own key; a `[[hum:cal:v1]]` note from another key is dropped; neither chat shows one |
| **3c** | The fold learns `event` and `announce` (the shared crate and `org-log.js`): both permissions enforced, the limits, `OrgState.events` and `.announcements`, the two registry actions, the Changes used line | none | `org::tests`: a member's event refused, an admin's applied; a later entry replaces by id; a cancelled event kept and marked; an announcement needs `announce.post`; a removed admin's unseen event voided by the checkpoint; over-limit fields refused. The frozen log (`scripts/gen-org-fixture.mjs`) gains these and both apps fold it to the hand-written record; an event at the limits packs into one note |
| **3w** | The website's organisation engine shared (8c.8); the Organisations page runs on it unchanged | the door finished | Every existing `org-*-web` test unchanged; with two tabs open only the lock holder sends and writes the state record, and a change signed in the other tab is sent exactly once |
| **3d** | Organisation events in the one Calendar, both apps: the ticks, the Calendar choice, Edit and Cancel for `calendar.edit`, the read-only card, Coming up on the organisation page | 3a, 3c, 3w | Shows for a member, not a non-member; no Edit or organisation choice without `calendar.edit`; adding one signs an entry queued to every member and my own mailbox; two desktop apps end to end (`engine/org_mail_tests.rs`): made in A, shown in B's Calendar; Coming up opens the right day; the website link uses the fragment; phone budget held; snapshots |
| **3e** | Answers: the `rsvp` item, its outbox and acceptance rule, counts and names, answers riding on the pass note to a newcomer | 3d | `org-note-v1.json` gains a note with answers, taken the same way by both apps; answers from a removed member or a stranger dropped, from my own key taken, the larger `at` wins; an organisers-only member counted but not named; a newcomer gets answers for coming events with no extra note; answers counted in the note's bytes; two apps end to end |
| **3f** | Reminders (8c.4): the `event_reminder` kind and scope `device` in the data file and both rule twins (`org_line` and `org_news` come with 3g, the chat they ring for); the desktop's once-a-minute check; the website's while open. Built 2026-12-14 | 3a, 3e | A 10-minute reminder rings once at its time and not again after a restart; an organisation event rings only after Going or Maybe; quiet hours hold it back; no frame to any server carries its time; both twins load the new kind |
| **3g** | The organisation's chat and announcements in the one Chat, both apps: `say`, a store with one record per line, the Groups row, the conversation, the announcement tick and strip, unread marks, `org_line` and `org_news`, the accept card's words, Latest announcement on the organisation page | 3c, 3e, 3w | A member's line shows under `org:<id>`, never as a direct message; a non-member's or switched-off sender's line dropped on both the door and the ordinary path; a newcomer sees no earlier lines; five lines to one member share one note; a `door_budget` refusal keeps the line and says so; the tick appears only with `announce.post` and signs an `announce` entry; `is_private_channel("org:x")` is true; a blocked person's lines hidden; two apps end to end; the phone chat tests held |

**Budgets (section 7, row 3).** Each frame with the page open: the Calendar month under 1 ms with 1,000 events in view
(repeats expanded each frame for the 42 days shown; nothing reused between frames); chat rows cost what they cost
today. Fold: unchanged, on a change only. Network: as in 8c.3.

## 8d. Rung 6, planned 2026-12-14: votes with the minute book, on the Governance page

**Status:** planned 2026-12-14; nothing built. Rung 6 (Decisions, section 7) is brought forward to follow rung 3, in the
operator's order for TIER 0 item 3: "organize and vote (the orgvote redesign's written plan, with vote timers)". This
section is that written plan.

**The scope, decided.** On 2026-12-10, after 17 versions of the round-eight design, the operator said "I almost feel
like we're overcomplicating this" and accepted ("Yeah, let's do that.") dropping organisations without a minute book,
and volumes, from the first build. So every organisation keeps a minute book, rung 1's cap of 10,000 changes stays, and
the round-eight design (`docs/reference/research/2026-12-08-org-round8/design.md`, v17) is frozen as the record. This
plan takes its book rules (5.2, 5.5) and the answers in `operator-brief.md` as they stand, builds first what the pilots
need (that round's lesson) and lists the rest as later rungs; it reopens no rare hostile case. The page rule
(2026-12-10): "I want to avoid as many duplicate pages as possible."

### 8d.1 What each pilot needs first

| Need | Sponsor-a-Can (a volunteer board) | The village pilot (`mobile-pilot.md`, phones online every few days) | Rungs |
|---|---|---|---|
| Yes or no with a threshold | Budget approvals, motions, rule changes (two thirds) | Simple questions | 6c, 6d |
| Choose one of several | Officer elections | Where to dig the well | 6c, 6d |
| A window that opens and closes | A week, or minutes during a meeting | At least three days | 6c, 6d |
| A result nobody can quietly change | The board's minutes; the officers as co-founders | Trust in the count; co-founders from the village | 6a, 6b |
| A reminder before the close | Helpful | Essential: news fetched from a mailbox does not ring | 6e |
| Little data | Not a concern | Essential: the first build suits up to about 50 members on mobile data | 8d.6 |
| A minute keeper whose device is on every day | The president or the secretary | The local administrator's computer | 6b |

One member, one vote, no money in it (the operator, 2026-11-30, for the village: "That's good for now."). The first usable
build is 6a to 6d for Sponsor-a-Can, and 6e for the village.

### 8d.2 Not `proposal_v1`: the organisation's promise kept

Today's voting (FEATURES "Governance") is a server's: `proposal_v1` and `vote_v1` posted to `/api/v2/objects`, stored
in the clear, weighted by trust score (capped at 0.95), counted against the server's members. Right for a server's
community, wrong for an organisation, whose promise (sections 3 and 4) is that no server holds who belongs, let alone
what they decided; sections 1.1 and 7 used to plan exactly that. Instead:

- An organisation's proposal and each vote are **acts of its own signed log** (`org_entry_v1`), delivered as sealed
  notes like every change since rung 2, kept only on members' devices, refused by the relay like every `org_` object.
- **Never a `proposal_v1` or `vote_v1`**, never sent to `/api/v2/objects` or the tally: each member's app counts the
  result from its own copy, by the same rules in both apps.
- **The Governance page reads both**, the server's public proposals as today and my organisations' from this device,
  and says which is which.

### 8d.3 What a person sees and does

**Where, and why.** Votes go into the one Governance page (Humanity > Governance: `src/gui/pages/governance.rs`,
`web/pages/governance-app.js`), as events went into the one Calendar: it already lists proposals, shows the window,
draws the tally, casts votes and has a New proposal form in both apps, and building those on the organisation's page
would make a second voting page. The organisation's page gets one short card. No new page, no new tab.

**The Governance page (both apps).**

- **Whose votes.** A row of chips above the list: "Public" (today's feed, its Local and Civilization tabs and its Open
  and All filter), then one chip per organisation I belong to, with a dot while it has an open proposal I have not voted
  on. One is shown at a time, since public and organisation votes are counted by different rules. The choice is kept
  on the device; `/governance#org=<id>&p=<proposal id>` (a fragment, never a query) opens one proposal.
- **A proposal's card.** Title, kind ("Motion", "Election"), who proposed it (named by the directory's rules), the
  details, and the timer: "Opens in 3 hours", "Closes in 2 days", "Closed: waiting for the minute book". Under it the
  result line (the simple view; "Show votes" unfolds who voted how):
  - Open: "14 of 30 have voted (15 needed)", my choice, "You can change your vote until it closes", and while my vote
    is not yet in the minute book, "Not recorded yet: it counts once the minute keeper's app records it before the close".
  - Provisional: "Passed: 12 yes, 3 no, 2 abstained. Provisional: final once more than half of the members' apps have
    caught up (9 of 16 so far)."
  - Final: "Passed, final", "Not passed, final", "Not decided: 8 of 30 voted, 15 needed", or for a choice "Chosen: the
    north well (final)" and "Tied".
  - Disputed: "The minute book has two versions of page 12; results after page 11 wait", with Keep this page (8d.4).
- **Voting.** Yes, No, Abstain or one of the listed choices: one tap, changeable until the close, signed on the device and
  sent to every member. Only for members of the proposal's electorate; others read "You joined after this vote was put"
  or "Your role does not vote".
- **New proposal**, for members holding `votes.open` there: the kind (the organisation's own kinds), the title and how
  long (the data file's durations, the kind's default first); under "More options" the details, the choices (2 to 20,
  for a choose-one kind) and "Opens later". The form says "Votes are open: every member can see who voted and how" and
  "Members who open the app every few days need at least 3 days", and, when the minute keeper's app has written no page
  for a day, says that too.
- **Offline,** organisation votes are read and cast (sent when a connection returns); only Public needs a server.
- **Phone:** the chips wrap, each card fills the width; the page has no phone faults today (`phone-path-budget.txt`).

**The organisation's page.** A "Votes" card above the tabs, beside Coming up: the open proposals with their timers and
whether I voted, the latest result, and "Open in Governance". Settings gains the minute book: "Minute keeper: the
secretary (named by the owner)" with what a keeper can and cannot do (8d.7), "Last page: 40 minutes ago (page 37)",
the owner's Name the minute keeper, and for the keeper, "Write the minute book on this device".

**Starting an organisation.** The form gains "Co-founders (optional): people who start it with you" (people I know, or
a pasted key; three, an odd number, protect best). Co-founders are admins from the founding (round eight's B9) and
accept it as their invitation. The form says, as the operator accepted on 2026-12-09 (Q1, "I'm happy with your
suggestions"): until more than half of them accept, nothing is final and the organisation cannot be handed on; after
that the founder cannot rewrite its start without at least half of them.

**Starting alone** (the operator's choice, question 5) works at once: nothing waits, results can be final once members
catch up, and the organisation can be handed on. What it cannot promise is said before Create: "Only you witness the
start of the minute book. You, and only you, could later write a second version of its first pages, even after handing
the organisation on. Members' apps could not choose between them, so no result would be final again: Disputed, never a
different result. Two of your devices writing the book at once would do the same, so keep it on one. Co-founders
prevent this and can be named only now." Settings and the invitation show "Started alone" (or "Co-founders: 2 of 3
accepted") for good, so members see it before joining. Naming co-founders later or the first members joining cannot
remove it without new rules (6j); a solo founder who finds people early can start again.

**Notices.** A proposal opened and a result turned final ring as `org_news` (rung 3g's kind; only live arrivals ring).
Before a close, if I am in the electorate with no vote recorded, my device rings `vote_reminder` (6e; scope `device`,
as 3f's `event_reminder`), a day before by default: for a phone that connects every few days, the notice that rings.

### 8d.4 The minute book, in code terms

**What it is.** A numbered chain of pages the minute keeper's app signs into the log. A page records everything in
its past (what its `prev` follows, transitively), so the book puts every recorded change in one order that every member
agrees on, and a page's date is the witness of time: a vote counts when a page dated no later than the close records
it, whatever date the voter's device wrote. That is how a recorded close becomes final without trusting anyone's clock
(round eight, B1 to B9; no new algorithm or label, every new act is a signed entry like the others).

| Round eight | This build | What it is |
|---|---|---|
| `minute` (a page) | act `page {seq, after}` | Page `seq`; `after` names page `seq - 1`, which it follows; dated no earlier than it |
| `after` on every entry (B1a) | field `after` on every entry | The deepest page its signer's app followed; absent: the founding |
| `clerk` | act `keeper {who}` | The owner names the minute keeper |
| carry (P1 rule 8) | act `caught_up` | "This app has read up to page N": support for that page and those below |
| co-founders (B9) | founding field `cofounders` | None or more, by key; page 1 is signed with the founding |
| question | act `propose` | 8d.5 |

The names follow the screen's words (CLAUDE.md, the names rule).

**Who keeps it (B2).** The member the owner's latest `keeper` names, while still a member; otherwise the owner (two
applied at once naming different people: the owner). A page recording its writer's removal, or a newer `keeper` naming
someone else, is invalid: the new keeper writes the page that records their own appointment, and after the keeper's
removal the owner's app writes the page that records it.

**On the keeper's device** (desktop `src/engine/org_book.rs` beside the mail pump; website the keeping tab of
`web/shared/org-engine.js`). Pages are written only where "Write the minute book on this device" is on (the founding device
to start); turning it on elsewhere sends my own devices a light item, `"book_on": {"device": "<32 hex>", "at": <ms>}`,
taken only from my own key, which turns it off there (the id is random, kept in the sealed organisations file); a device
never writes a page while it holds a page of that number it did not write. At most one page a minute:

- within an hour when anything other than a vote waits unrecorded (a proposal, a membership, role or settings change,
  an event, an announcement, a caught-up);
- every six hours while only votes wait;
- half a minute before each closing time, dated no later than it, so every vote that has reached the keeper counts;
  and five minutes after it (round eight's `CLOSE_DELAY_MS`, the fold's `FUTURE_SLACK_MS`), the closing page.

It records at most 128 of one member's entries a day (round eight's `RECORD_DAY`). The hours and the 128 are data
(`data/orgs/decisions.json`, `book`): they are what an honest keeper's app does, and no verdict reads them. A page may
name up to 256 heads in `prev` (other entries keep `PREV_MAX`, 16), so one page records every vote cast at once without
round eight's merge entries (lesson 4 of the critics' rules, memory `feedback_signed_log_rules`); at 256 heads a page
is about 26 KB, one note.

**On every member's device.** Every entry names `after`. When the app shows the organisation (its page, its votes on
Governance, its chat) and holds a closing page it does not yet support and whose confirmation it does not yet hold, it
signs one `caught_up`, at most once in 12 hours (P1 rule 8). It is the only entry a member's app signs unasked.

**In the fold** (`crates/humanity-protocol/src/org_book.rs`, twin `web/shared/org-book.js`; new files, as
`tests/file_size_ratchet.rs` asks):

1. Find the valid pages (B1, B2) and, from page 1 up, the canonical chain (B5): at each number the confirmed version;
   with none confirmed and only one version, that one; with two confirmed, round eight's E_s (the version most of the
   other members support through their latest entries); otherwise the book stops at the page below.
2. **Confirmed:** a page is confirmed when the past of one stored entry (for honest members, the keeper's next page)
   shows support from more than half of its base: the members of the world of its `after`, other than its writer. An
   entry supports a page when the `after` it names has that page on its chain. Page 1's base is the co-founders (B9).
   **An empty base** (starting alone, each page up to the one recording someone else joining; or one member left)
   needs no support: the page is confirmed once the page below is (new here: round eight's page 1 always had a co-founder).
3. Give every entry its page: the first canonical page whose past holds it. Apply the log **page by page** (B3): an
   entry recorded on page s is judged against the world of page s-1 with its own past, so a removal voids nothing an
   earlier page recorded (section 2.5's checkpoint runs inside one page's batch, B4); date gates (an invitation's or a
   handover's `until`, a proposal's window) read the recording page's date (C1). Votes, acceptances, leaves, pages and
   caught-ups are never voided (C2').
4. Entries not yet recorded are applied last, in today's causal order, and shown as not recorded.
5. A handover's acceptance is refused while page 1 is unconfirmed (P1 rule 4; Q1); alone, page 1 is confirmed at once.

`OrgState` gains `book` (the canonical pages, how far confirmed, the keeper, the last page's date, any second version)
and each line of the record of changes its page. Events and announcements (8c) are judged in the book's order too: a
removed organiser's event on a page before the removal's stays, so 8c.2's "voided" now holds inside one page.

**Provisional and final on a phone (B6; the operator's Q3 answer).** A proposal's closing page is the first canonical
page holding it dated at least five minutes after its close; its result is the count in that page's world (8d.5). The
card says Provisional until that page is confirmed (more than half of its base have caught up, recorded by the keeper's
next page), then Final; Disputed when two closing pages give different results. A Final result never becomes a
different result, at worst Disputed. Round eight's "own anchor" (the confirmation inside an entry this install signed,
so a second caught-up) protects a store that drops entries, which only volumes bring; it returns with them.

**Keep this page (B5; P1 rules 1 and 9).** Two versions of one page arise only when two devices or two people write it at
once. An app whose person supports neither stays on the page below and the card asks them to choose; Keep this page
makes their app name the chosen version from then on (their earlier support still counts, as round eight says) and
re-signs their votes on proposals still open. Two first pages ask the co-founders. Two versions of a page with an empty
base tie for good (E_s is empty): the book stays below them, which is the solo start's weakness (8d.3).

**Organisations started before 6a** have no pages. The founding changes outright (no backwards compatibility before
launch): it always carries `cofounders`, empty when starting alone; without it a founding is malformed, and test
organisations are started again.

**Not taken from round eight** (8d.10): volumes (5.10), the no-book rules (5.4), the three-step handover (5.3; in the
book's order a handover applies one way on every phone), the store's buckets and trimming (5.6), and asking a member for
a missing entry (5.8): until then a phone missing an entry (a note refused, or past the mailbox's 30 days) holds every
later page, says "Waiting for an earlier change", and any member's Share the latest fills it.

### 8d.5 Proposals and votes: the data

| `act` | Fields | Who may sign it |
|---|---|---|
| `propose` | `kind`; `title` (1 to 120 characters); `details` (up to 2,000); `choices` (choose-one kinds only: 2 to 20, each 1 to 80); `opens_at` (optional, ms); `closes_at` (ms, 10 minutes to 366 days after `opens_at`, or after the entry's own date) | `votes.open` |
| `vote` | `proposal` (its entry id, which the vote's `prev` also follows); `choice`, a whole number: 0 abstain; 1 yes and 2 no, or the listed choice's number | a member of the proposal's electorate |
| `keeper` | `who` | the owner |
| `page` | `seq`, `after` | the keeper of the page's world |
| `caught_up` | none (its `after` says it) | any member |

**Kinds are data, copied into the founding.** `data/orgs/decisions.json`, beside `roles.json` and edited in any text
editor, holds each kind `{id, method, quorum_pct, pass_pct, default_minutes}`, the durations the form offers
(`durations_minutes`: 10 minutes, an hour, a day, 3 days, a week, 2 weeks, a month, 3 months), the reminder choices
and the keeper's `book` numbers. A new organisation copies the kinds (`{id, method, quorum_pct, pass_pct}`) into its
signed founding as `decisions`, as it copies roles; `org.settings` may replace them with a `settings` change. A proposal
is counted with its kind's numbers in the world of the page before its own, so editing kinds never moves an open vote.
Whole percentages, because a signed payload holds no float (BUG-516). Not `data/governance/proposal_types.ron`: the
server's file (fractions, read by the relay's tally), which the website cannot read; and numbers outside the signed log
would let two members with differently edited files count differently. Starting kinds: Motion and Budget (yes or no,
more than half, quorum half, a week), Rule change (more than 66%, two weeks), Election (choose one, the most votes, a
week), Poll (choose one, no quorum, 3 days).

**Methods.** What a method does is code; which kinds use it is data. 6c builds two, in whole-number arithmetic alike in
both apps. `yes_no` passes when yes x 100 > `pass_pct` x (yes + no): 50 is a simple majority, 66 two thirds, 99
unanimous. `one_of` chooses the choice with the most votes if it has more than `pass_pct` percent of the votes cast for a
choice (0: the most votes wins; 50: an absolute majority); a tie at the top is Tied. Quorum, for both: votes cast,
abstentions included, x 100 >= `quorum_pct` x the electorate. Ranked choice is a later method (6g).

**The electorate (B7).** The members, in the world of the page before the proposal's page together with the proposal's
own past, whose role grants `votes.cast`. It is fixed there: a later removal does not shrink it (the removed member stays
in the quorum's count), and someone who joins later votes on the next proposal. A co-founder who has not accepted the
founding by that page is not in it (the orchestrator's call, 2026-12-14): a named co-founder who never accepts must not
hold a quorum out of reach, nor count as a member who never agreed to belong.

**Which votes count (B3, B6).** Each electorate member's latest vote recorded on a canonical page dated from `opens_at`
(or the proposal's own page) to `closes_at`, at or below the closing page. A vote counts only if it is recorded on a page
before the one recording its voter's removal or leaving (Q2, which the operator accepted as written: "Dev's vote counts
only if the clerk recorded it before the page recording his removal"). A vote dated before the close but recorded
after it does not count, so a keeper's device that is off at the close costs those votes: the card tells a voter whose
vote is not recorded, and 8d.1 asks for a keeper whose device is on every day.

**The timer.** "Opens in", "closes in", the reminder and the keeper's closing pages read the device's clock; whether a
vote counts reads only page dates, signed fields against signed fields (C1). The operator's 2026-11-30 answer for a vote
nobody closed ("Let's go with not yet.") is now the closing page: until it comes, "Closed: waiting for the minute book".

**Permissions.** `votes.open` becomes enforced (`roles.json`, `enforced_from: 6`, in owner and admin). A new `votes.cast`
(enforced from 6), in owner, admin and member: every member votes by default, and a custom role without it (Sponsor-a-Can's
volunteers, say) does not (question 7, decided 2026-12-14).

**Votes are open.** Every member's app holds every vote, so who voted how is readable by members, named by the
directory's rules; there is no secret ballot in this rung (question 6, decided 2026-12-14).

### 8d.6 Delivery and its cost

**Nothing new on the relay, and no new transport.** Proposals, votes, pages and caught-ups are entries, each sent by its
signer to every member and my own devices (`org_mail::deliveries`), through the door or the ordinary path: about 8.5 KB,
so about 45 KB a member sealed and padded (8c.3); a page naming many heads about 88 KB.

| One proposal open a week, everyone voting | 10 members | 50 members | 200 members |
|---|---|---|---|
| Entries (proposal, votes, caught-ups from just over half, pages) | about 30 | about 110 | about 335 |
| Each member downloads | about 1.4 MB | about 5 MB | about 15 MB |
| Each voter uploads (one copy a member) | about 0.45 MB | about 2.2 MB | about 9 MB |
| The keeper's device uploads, over the week | about 5 MB | about 75 MB | about 300 MB |
| Twelve proposals a year, of the 10,000 changes | about 360 | about 1,300 | about 4,000 |

- **The cap.** All of it counts toward the 10,000 changes; round eight put pages and caught-ups at about a sixth of a
  group's life (Q4). A board with 8c.3's events uses about 800 changes a year; a 200-member village voting monthly
  reaches the cap in about two and a half years, where volumes come in. Settings' "Changes used" line shows it.
- **Size.** The first build suits up to about 50 members on mobile data; at 200, each voter uploads about 9 MB a vote,
  which rung 7 (one sealed copy per change, about 8 KB) fixes. The keeper's 300 MB a week is about 43 MB a day, within
  `door_day_mib` (8c.3).
- **Newcomers** receive the whole log with its pages (about 145 MB at the cap, Q8's figure) and see every result.

### 8d.7 Privacy, and what a minute keeper can and cannot do

- **The relay** keeps no table, route or record (`organisations_leave_no_trace_on_the_relay`); it sees what 8c.5 lists,
  now also a burst from each voter and the keeper, and never learns that a vote exists, what it asks, who voted, or the
  result.
- **Members** see every vote by name, by the directory's rules (an organisers-only member shows as "a member"), said on
  the form and the card. Former members keep what they received.
- **The minute keeper** sees nothing other members do not. Their app decides when pages are written, so it can delay a
  page or leave a member's entry out of one; it cannot sign, change or drop a vote already recorded, nor make a counted
  result different. A voter whose vote stays unrecorded sees it, and the owner can name another keeper. Settings says so
  beside the keeper's name.
- **Links** carry the organisation and the proposal in the fragment.

### 8d.8 Words, hints and the registry

Every word by key with `node scripts/i18n-add.js`, every control with a hint: `governance.org_*` (the chips, the card's
states, the timer lines, the open-ballot line, the form), `orgs.book_*` (minute book, minute keeper, last page, write on
this device, Keep this page, co-founders, started alone), `orgs.decision.<id>` (each kind in the data file),
`orgs.act.page`, `.keeper`, `.caught_up`, `.propose` and `.vote` (the record of changes folds a run of caught-ups into
one line), and `notifications.kind_vote_reminder`. Glossary terms marked `[[...]]`: minute book, minute keeper, co-founder, quorum,
provisional. The screen says Proposal, Vote, Minute book, Minute keeper, Caught up, Provisional and Final; never clerk,
carry, candidate or canonical. The two modes (CLAUDE.md): a simple result line and form by default, "Show votes" and
"More options" for the rest. `data/admin/actions.json` (category `orgs`, run on the device) gains `orgs.propose` (needs
`votes.open`), `orgs.vote` (`votes.cast`), `orgs.keeper` (the owner), `orgs.book_device` and `orgs.keep_page`;
`orgs.found` gains the co-founders.

### 8d.9 Reused, not rebuilt

- **The Governance page:** its card, chips (`widgets::tab_bar`), tally bars, `fmt_window` and form;
  `governance-app.js` loads `web/shared/org-engine.js` as the Calendar does (any tab signs, the keeping tab sends: 8c.8).
- **Organisations:** the fold, `OrgsPage::sign`, `org_mail::deliveries`, `pack_notes`, the outbox, the door;
  `gui/calendar_orgs.rs`'s way of reading organisations into another page (here `gui/governance_orgs.rs`); Coming up's card.
- **Reminders:** rung 3f's `calendar_remind::is_due` (the close as the start), scope `device`, the desktop's once-a-minute
  look and the website's one Chat tab; what rang kept in the organisations' sealed record.
- **Round seven's branch** (`worktree-agent-a767f697d305a0043`, never merged): its screens and words (`orgs/decide.rs`,
  `org-decision.js`) may be mined for the card and the form; its rules failed review.
- **Round eight's scripts** (`docs/reference/research/2026-12-08-org-round8/scripts/`): the book's attacks, as regressions.

### 8d.10 Cut, or left for later

- **Cut:** a `proposal_v1` scoped to an organisation (8d.2); a Votes tab or a decisions page; organisations without a
  minute book; a `close` act (B8: the closing page closes); weighted or paid votes.
- **Later:** rungs 6f to 6j (8d.11; 6f answers the operator's 2026-11-30 "A vote could be set to last minutes, hours,
  day, weeks, months, indefinitely"); volumes, with the own anchor; a secret ballot (question 6); withdrawing a
  proposal; proposals in the chat timeline; printing the minute book (rung 9, Typst); standing votes in the game,
  "where to focus efforts or spend resources" (rung 8).

### 8d.11 The rungs: one agent each, every test seen red first

6a and 6c change rules every member's app decides on: before each merges, the rules critic attacks it with hostile
entries (memory `feedback_signed_log_rules`: the convergence fuzz in both apps, `store(store(A) ∪ B) == store(A ∪ B)`,
the finality law). Every rung waits for 3g to merge, and updates FEATURES, STATUS, PAGES and this status line.

| Rung | What it builds | Needs | Proof (red first) |
|---|---|---|---|
| **6a** | The minute book's rules, both twins: `after`, `page`, `keeper`, `caught_up`, `cofounders` (none or more) with page 1; the canonical chain, confirmation (an empty base included), E_s and staying below a fork; the fold page by page; date gates by the page; P1 rule 4; `OrgState.book`. Both apps' founding form offers co-founders and says what starting alone cannot promise (8d.3), delivers the founding to co-founders as their invitation and accepts it | 3g | A frozen book log (`scripts/tests/fixtures/org-book-v1.json`, built by the website's code, its state written by hand) folds alike in both apps: a removal on page 3 refuses the removed member's change recorded on page 4 though dated earlier; a change on page 2 survives a page-3 removal that did not see it; a page by someone not the keeper, or recording its writer's removal, invalid; two unconfirmed versions of page 5 stop the book at 4; E_s decides two confirmed ones; page 1 unconfirmed until more than half of the co-founders accept, and a handover acceptance refused until then; a founding without the `cofounders` field malformed. **Starting alone:** page 1 confirmed at once, a handover accepted at once, a result Final once members catch up; the founder's second version of an opening page, with its own closing page, turns that result Disputed, never different, and no member's Keep this page moves the book past it. The law: a confirmed page stays confirmed and a canonical page changes only to disputed, whatever entries are added. The fuzz gives identical books in both apps. A fold of 10,000 entries with 1,000 pages, some of 256 heads, within budget. **The signature cost:** the build measures one Dilithium3 / ML-DSA-65 verification per entry on the desktop and on the website, and corrects whichever of section 7's "about 0.3 ms" and 8c.2's "about 2.3 ms" is wrong (neither cites a measurement) |
| **6b** | The book in both apps: the keeper's page writer and its schedule, the device switch, caught-ups, Settings' minute book and Name the minute keeper, Keep this page | 6a | Two desktop apps end to end (`engine/org_mail_tests.rs`) and the website's twin: page 1 confirmed once more than half of the co-founders accept, and at once when starting alone; a change recorded within the hour, votes within six hours; pages half a minute before a close and five minutes after; the keeper's second device writes nothing; a new keeper's first page records their appointment; one caught-up per closing page and none once it is confirmed; Keep this page moves support; no frame to the relay names the organisation |
| **6c** | Proposals and votes in the rules, both twins: `propose`, `vote`, `decisions.json` and the founding's `decisions`, `votes.open` enforced, `votes.cast`, the electorate, both methods, the result states | 6a | `scripts/tests/fixtures/org-vote-v1.json` folds alike: a vote recorded on a page dated after the close not counted though dated before; a removed member's vote recorded on or after the removal's page not counted; a later vote replaces an earlier one; a newcomer outside the electorate; `pass_pct` 66 passes 2 of 3 and 50 fails 5 to 5; a choose-one tie is Tied; a kind edited during a vote does not move it. **The finality law:** a result shown Final keeps its outcome or turns Disputed, whatever entries are added (late and backdated votes, removals from old copies, second versions of pages). 100 proposals of 200 voters counted within budget |
| **6d** | Votes on the Governance page and the organisation's page, both apps: the chips, the card and its states, voting, the form, the Votes card, the fragment link, `org_news` when a proposal opens and a result turns final, votes re-signed after Keep, the registry's actions, the words | 6b, 6c | A vote signs one entry queued to every member and my own mailbox; no form without `votes.open`, no buttons outside the electorate; Provisional then Final as caught-ups arrive (two apps end to end); the page reads and votes with no server; no organisation proposal or vote in any `/api/v2` request; the link opens the proposal; the phone budget held; snapshots |
| **6e** | Reminders before a close: `vote_reminder` (scope `device`) in the data file and both rule twins, the choice on the card, what rang kept sealed | 6d, 3f | Rings once at its time, not after a restart or after voting; never for a proposal outside my electorate; quiet hours hold it; no frame carries its time |
| **6f** | Standing proposals (no `closes_at`): each current member's latest recorded vote, never final | 6d | A changed vote moves the count; the card never says Final |
| **6g** | Ranked choice (`ranked`, instant runoff) | 6c | Known ballots give the published rounds |
| **6h** | Round eight's three-step handover (5.3) | 6a | Its scripts' handover traces |
| **6i** | Asking a member for a missing entry (round eight's 5.8; ask and answer members only) | 6b | A phone missing one vote gets it and confirms; a non-member's ask gets nothing |
| **6j** | Witnesses for a solo start: the first members settle two versions of the pages written while the founder was alone, or (after volumes) a new founding with co-founders carries the organisation over | 6a | It changes B5, so the rules critic first: a solo founder's second opening page settled by the first members' support, and no Final result turned into a different one |

**Budgets (section 7, row 6).** Each frame with the Governance page open on an organisation: under 1 ms for 100 proposals
(the counts come from the fold's state, rebuilt on a change, and every frame with the reuse switch off). Fold, on a
change only: the book and the count add under 20 ms at 10,000 entries on the desktop and under 100 ms on the website,
measured with the adversarial shapes (second versions of pages, 256-head pages, one member at 128 entries a day).
Network: as in 8d.6.

**Checked against the code 2026-12-14:** `src/gui/pages/governance.rs` (the scope tabs All, Local and Civilization, the
Open and All filter, `fmt_window`, a form offering three kinds from the code list `PROPOSAL_TYPES`, mirrored in
`governance-app.js`, the feed fetched only with a server connection); `src/relay/storage/governance.rs` (`index_vote`:
the trust weight capped at `MAX_VOTE_WEIGHT` 0.95, AI agents left out, a voter's first vote kept);
`src/relay/api_v2_governance.rs` (`ProposalTypeRegistry` reads `proposal_types.ron`, fractions, for each tally; the
electorate is `member_total`); `crates/humanity-protocol/src/org.rs` (`MAX_ENTRIES` 10,000, `merge` taking nothing past it,
`PREV_MAX` 16, `FUTURE_SLACK_MS` five minutes, no `propose` or `vote` act); `data/orgs/roles.json` (`votes.open`,
`enforced_from: 6`, in owner and admin; the member role grants nothing); `src/relay/storage/signed_objects.rs`
(`is_organisation_object`, refused in `put_signed_object`); `data/gui/navigation.json` (Governance under Humanity,
Organisations under Chat).

## Decided (operator, 2026-11-14)

Asked which real group goes first (recommended: Sponsor-a-Can, so every rung is tested by people
who need it: cart days on the calendar, sign-ups, the delivery route as a shared table) and whether
guilds retire into organisations once rung 2 lands (recommended: yes, guilds keep a member list in
the clear on one server), the operator answered: "Agreed." Sponsor-a-Can is the first real group,
and guilds retire into organisations.

Asked on 2026-11-15 whether joining an organisation lets its members reach you past a "friends
only" message setting (the rung 2 builder's recommendation: a box on the accept card, ticked by
default, giving each member a pass that carries only that organisation's change notes, never
ordinary messages, and that can be turned off later), the operator answered: "Yes." **Built
2026-12-09 as rung 0, the organisation door** (docs/reference/research/2026-12-08-org-round8/design.md,
section 3, D1 to D10), in both apps: the box on the accept card, the passes, the relay's door,
the gate on door mail, and the switches under Me > Updates from members. Not built in rung 0:
a catch-up for a removal row whose tag names an entry this device does not hold (X2; the row is
left and no pass is renewed under it), the volumes rung's newcomer stream, and snapshots of the
accept card and the switches.

## 9. Questions for the operator (each with a recommendation)

1. **Which real group goes first?** Recommendation: Sponsor-a-Can, the volunteer group you already
   help run, so every rung is tested by people who need it (members, a shared calendar for cart
   days, sign-ups, the delivery route as a shared table).
2. **Retire guilds into organisations once rung 2 lands?** Decided 2026-11-14 ("Agreed."); done
   2026-11-15 (section 1.2).
3. **Should a member be able to see other members' public keys?** Rung 1 cannot hide them (every
   member holds the log). Recommendation: accept it for organisations up to rung 7, say so on the
   page (done), and give organisations that need members hidden from each other rung 7's
   organisation key, where organisers can hold entries only organisers read.
4. **Should the owner be able to hand the organisation on?** Built in rung 2 as recommended: the
   owner's `transfer`, the new owner's `accept_transfer`, both in the log.
5. **Can someone start an organisation alone?** (Section 8d.3.) Decided 2026-12-14 in a question
   dialog: the operator picked "Allow starting alone" over the recommended "Need 1+ co-founder". Co-founders are
   optional. A solo start works at once (results can be final, the organisation can be handed on), and
   the founding form says before Create what it cannot promise: the founder alone could later write a
   second version of the minute book's first pages, which would leave every result Disputed (never a
   different result). Settings and the invitation show "Started alone" for good. Strengthening a solo
   organisation later needs new rules (rung 6j).
6. **Open ballots in the first build?** Decided 2026-12-14 in the same dialog: "Open ballots now", as
   recommended. Members see who voted how, said on the form and the card; a dated research scan of
   secret-ballot methods comes before the village votes on anything where pressure on voters matters.
7. **Every member votes by default, with roles that do not?** Decided 2026-12-14 in the same dialog:
   "Yes, add votes.cast", as recommended. The owner, admin and member roles hold it; a custom role
   without it (Sponsor-a-Can's volunteers, say) belongs without voting.
8. **Votes with no end (standing votes): first build or next?** Your 2026-11-30 idea: "A vote could be
   set to last minutes, hours, day, weeks, months, indefinitely." A standing vote is never final, and
   each change of mind is one of the 10,000 changes. Recommendation: right after the first build
   (rung 6f), once the pilots have voted with deadlines.

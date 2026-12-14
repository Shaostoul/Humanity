# Organisations: a group that runs itself

**Status: planned 2026-11-14; rung 1 (members, roles, invitations, the directory, the audit log,
both apps) built the same day; rung 2 (delivery as sealed DMs, handing the organisation on, the
order and checkpoint rules, guilds retired) built 2026-11-15 (section 8b); rung 3 (events in the one Calendar, announcements and the organisation's chat in the one Chat) planned 2026-12-10 (section 8c), its rungs 3w (the website's organisation engine shared), 3c (the fold learns `event` and `announce`) 3a (one event record, `crates/humanity-protocol/src/calendar.rs` and `web/shared/calendar-event.js`, and my own events kept per identity, sealed, in the one Calendar of both apps) and 3d (organisations' events in the one Calendar, the Coming up card, one set of event rules) built 2026-12-10, 3e (answers: Going, Maybe, Can't go) built 2026-12-13, and 3f (reminders for Calendar events, both apps) built 2026-12-14.** Code: `crates/humanity-protocol/src/org.rs` (the signed log, its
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
- **Governance** (`docs/design/governance-*`, `proposal_v1` / `vote_v1`): rung 6 scopes a proposal to
  an organisation and counts only its members' votes.
- **The calendar, the task board, Files** (FEATURES "Calendar Page", "Task Board", "Files"): rungs 3
  to 5 give each an organisation scope rather than building a second one.

### 1.2 Guilds

Guilds (`src/relay/storage/guilds.rs`, FEATURES "Guild System") are a server's rows: `guild_members`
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
| **6** | Decisions: `proposal_v1` scoped to an organisation, the roster as electorate | unchanged | unchanged | One proposal and one vote object each, as today |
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

**Status:** 3w (the website's organisation engine shared) built 2026-12-10; 3a (one event record, `crates/humanity-protocol/src/calendar.rs` and `web/shared/calendar-event.js`, my own events kept per identity, sealed) built 2026-12-10; 3c (the fold learns `event` and `announce`, both permissions enforced, the limits, the two registry actions, the Changes used line, both apps) built 2026-12-10; 3d (organisations' events in the one Calendar of both apps: ticks per calendar kept with my own events, read-only without `calendar.edit`, Edit and Cancel event signed and sent to every member, the Calendar choice, the Coming up card and its fragment link, the month worked out once a frame inside 1 ms for 1,000 events (a median 0.40 ms in a release build, 2026-12-11, once the frame's zone remembered its span), the website Calendar on the shared engine and keeping the organisations once their keeping tab closes; one set of event rules, `calendar::Rules` `MINE` and `ORG`, used by `org.rs` and `org-log.js` with no format changed) built 2026-12-10; 3e (answers: the `rsvp` light item read strictly and alike in both apps, its outbox, the acceptance rule, counts and names on the event card of both apps, answers riding on the pass note to a newcomer for coming events, counted in the note's bytes, `orgs.answer` in the registry) built 2026-12-13; 3f (reminders: kind `event_reminder` and scope `device` in the data file and both rule twins, one set of due and rang-once rules in `crates/humanity-protocol/src/calendar_remind.rs` and `web/shared/calendar-remind.js` held to one fixture, the desktop's once-a-minute look in `src/engine/reminders.rs` (tray included), the website's in an open Chat tab, `web/chat/chat-reminders.js`, an organisation event's Remind me on its card, kept sealed with my own events) built 2026-12-14; the other rungs planned.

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
| **3b** | My own events between my devices (8c.6), both apps; `CTL_CAL` swallowed by both chats; the calendar removed from `chat-p2p.js` | 3a | An event made on one device arrives on the other and never on another person's, across both apps (`calendar-note-v1.json`); the frames hold no word of it, only a sealed `dm_put` to my own key; a `[[hum:cal:v1]]` note from another key is dropped; neither chat shows one |
| **3c** | The fold learns `event` and `announce` (the shared crate and `org-log.js`): both permissions enforced, the limits, `OrgState.events` and `.announcements`, the two registry actions, the Changes used line | none | `org::tests`: a member's event refused, an admin's applied; a later entry replaces by id; a cancelled event kept and marked; an announcement needs `announce.post`; a removed admin's unseen event voided by the checkpoint; over-limit fields refused. The frozen log (`scripts/gen-org-fixture.mjs`) gains these and both apps fold it to the hand-written record; an event at the limits packs into one note |
| **3w** | The website's organisation engine shared (8c.8); the Organisations page runs on it unchanged | the door finished | Every existing `org-*-web` test unchanged; with two tabs open only the lock holder sends and writes the state record, and a change signed in the other tab is sent exactly once |
| **3d** | Organisation events in the one Calendar, both apps: the ticks, the Calendar choice, Edit and Cancel for `calendar.edit`, the read-only card, Coming up on the organisation page | 3a, 3c, 3w | Shows for a member, not a non-member; no Edit or organisation choice without `calendar.edit`; adding one signs an entry queued to every member and my own mailbox; two desktop apps end to end (`engine/org_mail_tests.rs`): made in A, shown in B's Calendar; Coming up opens the right day; the website link uses the fragment; phone budget held; snapshots |
| **3e** | Answers: the `rsvp` item, its outbox and acceptance rule, counts and names, answers riding on the pass note to a newcomer | 3d | `org-note-v1.json` gains a note with answers, taken the same way by both apps; answers from a removed member or a stranger dropped, from my own key taken, the larger `at` wins; an organisers-only member counted but not named; a newcomer gets answers for coming events with no extra note; answers counted in the note's bytes; two apps end to end |
| **3f** | Reminders (8c.4): the `event_reminder` kind and scope `device` in the data file and both rule twins (`org_line` and `org_news` come with 3g, the chat they ring for); the desktop's once-a-minute check; the website's while open. Built 2026-12-14 | 3a, 3e | A 10-minute reminder rings once at its time and not again after a restart; an organisation event rings only after Going or Maybe; quiet hours hold it back; no frame to any server carries its time; both twins load the new kind |
| **3g** | The organisation's chat and announcements in the one Chat, both apps: `say`, a store with one record per line, the Groups row, the conversation, the announcement tick and strip, unread marks, `org_line` and `org_news`, the accept card's words, Latest announcement on the organisation page | 3c, 3e, 3w | A member's line shows under `org:<id>`, never as a direct message; a non-member's or switched-off sender's line dropped on both the door and the ordinary path; a newcomer sees no earlier lines; five lines to one member share one note; a `door_budget` refusal keeps the line and says so; the tick appears only with `announce.post` and signs an `announce` entry; `is_private_channel("org:x")` is true; a blocked person's lines hidden; two apps end to end; the phone chat tests held |

**Budgets (section 7, row 3).** Each frame with the page open: the Calendar month under 1 ms with 1,000 events in view
(repeats expanded each frame for the 42 days shown; nothing reused between frames); chat rows cost what they cost
today. Fold: unchanged, on a change only. Network: as in 8c.3.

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

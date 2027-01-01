# Roles System (data-driven custom roles + per-role capabilities)

**Status:** Built. R1 to R3 on 2026-05-15 (v0.239.0, v0.241.0, v0.242.0), R4 in v0.262; per-role
upload limits added since (Server Settings > Roles, `src/gui/pages/server_settings/role_limits.rs`).
**Checked against the code 2026-12-11:** the status line and the phasing table (section 7) said
"Implementing" and "building"; the `roles` table and storage (`src/relay/storage/roles.rs`), the
WS messages `role_list`, `role_upsert`, `role_delete` and `set_user_role` (`src/relay/relay.rs`),
the user modal's role dropdown (`src/gui/pages/chat/modals.rs`) and the Roles editor
(`src/gui/pages/server_settings.rs`) all exist.
**Affects:** `src/relay/storage/roles.rs` (new), `src/relay/storage/server_settings.rs`,
`src/relay/relay.rs`, `src/relay/api.rs`, `src/gui/pages/chat.rs`
(user modal), `src/gui/pages/server_settings.rs`, `src/lib.rs` (WS parse)
**Supersedes:** the hardcoded 5-string role ladder
(`"" < verified < donor < mod < admin/owner`).

---

## 1. Why

Operator (2026-05-15): *"We also want to include additional ranks ...
Someone might have a server where they allow certain people to
livestream to their relay. Like my lil bro, big bro, dad, etc. should
be able to stream to our vps relay."*

The role system was a fixed ladder of magic strings checked with
`match role { "admin" => ... }` scattered across the relay. There was
no way to (a) define a new role, (b) grant a *capability* (like
streaming) to a subset of users without promoting them to mod/admin,
or (c) restyle role badges. This doc specifies a data-driven roles
model where roles are rows the operator can create/edit, each carrying
a capability set, and the 4 historical ranks become seed data.

Per the project **infinite-of-x** rule: anything that can exist more
than once is data, not code. Roles qualify.

---

## 2. Data model

New singleton-per-server table `roles` (one row per role):

```sql
CREATE TABLE roles (
    id          TEXT PRIMARY KEY,   -- stable key: "verified","family",...
    label       TEXT NOT NULL,      -- display name: "Verified","Family"
    color       TEXT NOT NULL,      -- badge color hex, e.g. "#4FC3F7"
    trust_level INTEGER NOT NULL,   -- ordering; higher = more trusted
    built_in    INTEGER NOT NULL,   -- 1 = seed role, cannot be deleted
    can_stream  INTEGER NOT NULL DEFAULT 1, -- may stream live video (Go Live)
    can_upload  INTEGER NOT NULL,   -- may upload files/images (legacy general)
    can_voice   INTEGER NOT NULL,   -- may create/use voice channels
    can_image_share INTEGER NOT NULL DEFAULT 1, -- v0.261: per-role image attach
    can_file_share  INTEGER NOT NULL DEFAULT 1, -- v0.261: per-role non-image file
    base_tier   TEXT NOT NULL,      -- which server_settings limit tier
                                    -- this role inherits (one of
                                    -- unverified/verified/mod/admin)
    sort_order  INTEGER NOT NULL DEFAULT 0
);
```

### Why `base_tier` instead of moving limits into this table

The per-role numeric **limits** (max_chars, max_upload_mb,
max_uploads_kept) already live as 4-column tiers on `server_settings`
(v0.201 + v0.238). Re-homing them into `roles` is a large migration
with no functional gain for the operator's stated need. Instead each
role declares which of the four existing limit tiers it inherits via
`base_tier`. A custom "Family" role can inherit `verified` limits while
also having `can_stream = 1`. The four built-ins set
`base_tier = <self>`.

**v0.261, per-role image/file sharing.** `image_sharing_enabled` /
`file_sharing_enabled` were server-wide booleans (and, until v0.261,
never actually enforced server-side, only the chat UI hid the button).
Now `roles.can_image_share` / `can_file_share` give the same
master∧capability model as streaming: an upload is allowed iff
`server_settings.<x>_sharing_enabled AND role.can_<x>_share`, enforced
in `api.rs::upload_file`. Migration seeds every existing/built-in role
to `1` so the upgrade is non-breaking (sharing stays gated only by the
server master exactly as before; the per-role denial is opt-in).

> **R4, BUILT (v0.262).** `roles` now owns `max_chars`,
> `max_upload_mb`, `max_uploads_kept` per-role. The "Per-role limits"
> matrix is gone; everything per-role lives in ONE cohesive Roles table
> (caps + numeric limits, all editable incl. built-ins). Enforcement
> reads `role_def(role).max_*` directly, no `server_settings` tier hop
> (`relay.rs` chat length, `api.rs` upload size + FIFO). This also
> closed a latent gap: per-tier `max_upload_mb` was never enforced
> server-side before R4 (only a hard const). Non-breaking upgrade: the
> migration backfills every existing role from the live
> `server_settings` value of its old `base_tier`, so effective numbers
> are identical post-upgrade. `base_tier` is retained ONLY as the
> migration source + the add-form "Prefill…" preset convenience; it is
> no longer a runtime indirection. The legacy
> `server_settings.max_*_{tier}` columns remain as inert back-compat
> shadows (still accepted by `server_settings_update`, unused by
> enforcement).

### Assignment

No schema change. The existing `user_roles (public_key, role)` table
already stores an arbitrary role string. Assigning the "family" role
to dad = `set_role(dad_key, "family")`. Unknown/legacy role strings
resolve to the implicit base role (empty string → "unverified"
behavior), so nothing breaks if a role is deleted while assigned.

---

## 3. Seed roles (built-in, `built_in = 1`, cannot be deleted)

| id | label | trust | can_stream | can_upload | can_voice | base_tier |
|----|-------|-------|-----------|-----------|----------|-----------|
| `unverified` | Unverified | 0 | yes | no  | no  | unverified |
| `verified`   | Verified   | 1 | yes | yes | yes | verified   |
| `mod`        | Moderator  | 3 | yes | yes | yes | mod        |
| `admin`      | Admin      | 4 | yes | yes | yes | admin      |

`donor` (trust 2, = verified caps) is also seeded for backward compat
with existing `user_roles` rows that say `"donor"`.

Streaming starts **on** for every role since 2026-12-23 (BUG-702), and so
does the server-wide `video_streaming_enabled`, the **master kill-switch**:
if it's off, nobody streams regardless of role; if on, the per-role
`can_stream` decides. Go Live asks both when a stream starts and every two
seconds while it runs, and says which of the two refused
(`live.rs` `stream_refusal`, asked by its `kept_off`). Until that day the two
started off, and only the older screen-sharing messages asked them, which no
app sent any more and which left the server on 2026-12-25.

Same kill-switch composition for upload (`image_sharing_enabled` /
`file_sharing_enabled`) and voice (`voice_channels_enabled`):

```
effective_can_X(user) = server_master_X_enabled
                        && role_of(user).can_X
```

---

## 4. Capability check API

`Storage::role_def(role_id) -> RoleDef` (falls back to the `unverified`
seed for unknown ids, safe default-deny). `RoleDef` has the bool
capabilities + `base_tier`. The scattered `match role { ... }` checks
become:

```rust
let rd = state.db.role_def(&role).unwrap_or_default();   // default-deny
let may_stream = settings.video_streaming_enabled && rd.can_stream;
```

`ServerSettings::max_chars_for_role` etc. take the role id, look up
`role_def(id).base_tier`, then index the existing tier columns. So a
custom role's *limits* follow its `base_tier` while its *capabilities*
are its own.

---

## 5. WS protocol

- `role_list` (server → client, on connect + after any role change):
  the full `Vec<RoleDef>` so clients can render badges + populate the
  assignment dropdown.
- `role_upsert` (admin → server): create or edit a role. Server
  validates admin, protects `built_in` ids from id/trust changes
  (capabilities still editable on built-ins), broadcasts new `role_list`.
- `role_delete` (admin → server): delete a custom role. Built-ins
  rejected. Any users holding the deleted role fall back to unverified
  behavior (no DB rewrite needed, `role_def` fallback handles it).
- `set_user_role` (admin → server): assign a role id to a user. This
  generalizes the existing `mod_action` "mod"/"unmod" actions (those
  remain as shortcuts).

---

## 6. UI

- **User-profile modal** (operator's chosen assignment path): admins
  see a role dropdown listing every `role_list` entry; selecting one
  sends `set_user_role`. Replaces/augments the mod/unmod buttons.
- **Server Settings → Roles** (checked against the code 2026-12-25): a list, "The whole server" and every role, and
  the one pressed beside it, each capability a switch that says in words what people with the role can do
  ([server-settings-page.md](server-settings-page.md), 2.3.3; `server_settings/roles.rs`). The rule is as below: effective =
  the whole server's switch ∧ the role's, and a switch that is on and does nothing says why. Until that day it was ONE
  cohesive table. The header was
  followed by a single **"Server master"** row (accent-colored, no
  swatch) carrying the 4 server-wide kill-switches in the
  Stream/Voice/Image/File columns (`Upload` is a dash, legacy general
  `can_upload` has no server-wide master); every row below is a role
  (add custom, edit label/color/capabilities + per-role numeric limits,
  delete custom). **v0.262.6:** the kill-switches were previously a
  detached "Sharing & policy toggles" checkbox group in *Server policy*;
  the operator read that as a *duplicate* of the per-role
  Stream/Voice/Image/File columns. They are not duplicates (effective =
  master ∧ role) but two detached checkbox groups looked redundant, so
  they were folded into this table's top row. Its Save sends those four
  fields alone (`settings_draft.rs`, `MASTER`; checked against the code
  2026-12-25, when each topic of Server Settings got its own Save).
- **Badges**: one badge everywhere a role is shown beside a name (the
  member list, a person's card, a chat line on the website): the first
  letter of the role's name, in `RoleDef.color`, with what the role is
  under the pointer (`chat.role_badge.*`). Custom roles get one
  automatically, and a built-in role an admin renamed goes by its new name.
  The owner is no row of `role_list`, so their O and its
  color (`badge_owner` in the theme) are the apps' own; the theme's other
  badge colors serve until `role_list` has come. Nobody is ever shown a
  "?" (BUG-766). Code: src/gui/widgets/role_badge.rs, and `roleBadgeOf` in
  web/chat/chat-ui.js, whose page asks for the list at its sign-in.
  *Checked against the code 2026-12-25.*

---

## 6.1 What the roles may read and post in chat (2026-11-02)

Each channel's read and post levels (docs/design/chat-access.md) are checked against a rank
worked out from the role: `admin` and `owner` are Admin, `mod` and `moderator` Moderator,
`verified` and `donor` Verified, and a role the admins made counts as Verified at a trust level of
1 or more (the built-in Verified role's own trust), a Member below it
(`humanity_protocol::chat_access::rank_for_member`). A key with no chosen name here, or a banned
one, is a Visitor whatever its role. Below Verified a line holds one link and no attachment; below
Moderator it holds no @everyone or @here. Becoming verified is section 11 of that design: an admin
vouches today (the Verify button), and the request queue, the record of who verified whom and
moderators verifying are its rung 3.

## 7. Phasing

| Phase | Scope | Status |
|-------|-------|--------|
| R1 | `roles` table + seed + storage CRUD + `role_def` + capability composition (streaming/upload/voice gates read it) + WS `role_list`/`role_upsert`/`role_delete`/`set_user_role` | built (v0.239.0, 2026-05-15) |
| R2 | User-modal role dropdown (assignment) + client `role_list` parse + badge color from RoleDef | built (v0.241.0, 2026-05-15) |
| R3 | Server Settings → Roles management section (add/edit/delete custom roles, capability toggles) | built (v0.242.0, 2026-05-15) |
| R4 | Consolidate per-role limits into `roles` (deprecate `base_tier`) | built (v0.262, the note in section 2 above) |

Defaults at every phase preserve current behavior: the 4 seed roles
keep their historical limits (via `base_tier`) and only mod/admin can
stream until the operator creates/edits a role to opt in.

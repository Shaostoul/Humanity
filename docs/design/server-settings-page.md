# The Server Settings page: one server's settings, in tiers by who may use them

**Status (2026-12-11):** built on the desktop, with the website's `/server-settings` page as its mirror. The
page dates from the role-tiered rebuild of 2026-05-08 (Channels and Reports merged into Overview);
its pieces carry their own dates: System health v0.720, Backups v0.938, Reports 2026-10-09, member
erase 2026-10-10, role upload limits 2026-10-11, the admin console on the server's action registry
(Every admin action, Alert channels, Federation, Continuous backup) 2026-10-22, Held copies and the
owner 2026-11-20, Gameplay rules 2026-11-21, The server's books 2026-12-22, Flood defense 2026-11-27,
Who runs this server 2026-11-30. Planned and not built: the relay to system bridge (restart,
fail2ban, secrets), listed in [in-app-ops.md](in-app-ops.md).
**Code:** `src/gui/pages/server_settings.rs` (164 KB) and `src/gui/pages/server_settings/` (14
files), plus sections drawn from `src/gui/pages/game_admin.rs`, `gameplay_rules_admin.rs`,
`world_clock_admin.rs`, `fleet_ledger.rs`; the website's
`web/pages/server-settings.html` with `server-settings-app.js`, `server-settings-console.js`, `backups-admin.js`
(its Admin map is on Ops, `ops-app.js`). **Data:** `data/admin/ops_registry.json` (the Admin map),
`data/admin/actions.json` (the server's action registry, read by the relay). **Related:**
[in-app-ops.md](in-app-ops.md), [hide-and-keep.md](hide-and-keep.md),
[blocking-and-safe-mode.md](blocking-and-safe-mode.md), [flood-defense.md](flood-defense.md),
[federation-ux.md](federation-ux.md), [server-rules.md](server-rules.md),
[files-page.md](files-page.md) (the Files page's own Admin place),
[settings-page.md](settings-page.md) (your own settings, a different page).

## 1. What it is for

Everything about ONE server that its people, its moderators and its admins can see or change, from
inside the app, so nobody running a HumanityOS server needs a terminal for the work the app can do
(CLAUDE.md, "GUI-first configurability"). The page names the server it acts on loudly: with several
servers connected at once, every action on it reaches exactly the server in its title, and the line
under the title shows the full address (`resolve_scope`, after federation-ux.md finding 3).

## 2. How it works

### 2.1 Reaching it

`GuiPage::ServerSettings` (`src/gui/dispatch.rs`), drawn by `server_settings::draw`
(src/gui/pages/server_settings.rs:103). People reach it from the cog on a server's row in the
chat's left panel (`chat/left_panel.rs:1103`, which first switches to that server) and from the
server menu's "Server Settings" for admins (`left_panel.rs:1552`); the navigation entry
`server_settings` sits under Settings in `data/gui/navigation.json`, with the website's `/server-settings`.
Both use `How::From`, so Escape returns to the chat.

### 2.2 Two tabs, three tiers

The page has two tabs (`state.server_settings_tab`): **Overview** (0) and **Members** (1).

The app reads the person's role from the chat's user list (`current_user_role`) and draws:

| Tier | Colour | Who sees it | Test |
|---|---|---|---|
| USER | red (`nav_legacy_red`) | everyone | always |
| MODERATOR | green (`success`) | moderators, admins and the owner | `net::roles::is_staff_role` (`mod`, `moderator`, `admin`, `owner`) |
| ADMIN | blue (`nav_legacy_blue`) | admins and the owner | `net::roles::is_admin_role` (`admin`, `owner`) |

**The relay decides; the app's tiers only decide what is drawn.** Every action is checked by the
relay against the sender's role on the server (for example a moderator still cannot act on an
admin, and Ban stays admin-only), so hiding a tier is honesty, not security.

Above the tiers, on Overview: **Claim ownership** (`owner::draw_claim`, for everyone signed in, only
while the server has no owner: paste the claim code from the server's log or
`data/owner-claim-code.txt` on its machine), a pending ownership check (`owner::draw_check`), and
**Who runs this server** (`operator::draw`: the owner's statement of who is responsible, a contact,
the country and regulators, and "What this server keeps about you", the same notice as the
website's privacy page, from `GET /api/server-operator`; for everyone, signed in or not; the owner
gets the form).

### 2.3 What each tier holds

**USER** (`draw_user_section`, line 246): the connected server, your identity (with a glossary
card for Dilithium3), network status and your role; Open Profile and Notification preferences;
the server's invite link with Copy; device and friend codes (Generate device link code, Generate
friend code, Redeem, Revoke); Disconnect from this server.

**MODERATOR** (`draw_mod_section`, line 426): muted users with Unmute (`draw_muted_admin`); channel
moderation (Pin); **Reports** (`server_settings/reports.rs`): Open and Decided lists, each report's
reason, source, who was reported, the note and its evidence with what the server could prove
("Signature checked" or "Not proven"), and the decision buttons. The reporter is named to admins
only; moderators see "a member". For admins only inside this tier: **Held copies**
(`server_settings/held.rs`: what was hidden and kept, its dates and the signed log, never an item's
contents) and the owner's **Ownership** (successor and handover, `owner::draw_owner`); the owner
alone gets Legal hold, Destroy now, Export and Restore.

**ADMIN** (`draw_admin_section`, line 709), top to bottom:

| Part | What it does | Code |
|---|---|---|
| System health | Status, build, uptime, messages, peers, from `/health` and `/api/stats` on a worker thread | `draw_system_health_admin` |
| Alert channels | Where the server's warnings go (ntfy, Discord, Telegram, webhook): list, add, change, test; secrets shown by host and last characters only | `server_settings/alerts.rs` |
| Flood defense | The attack state, the attack switch, shared limits, each tier's allowance | `server_settings/flood.rs` |
| Backups | The backup list and Back up now; continuous backup's status, Restore drill, destination editor, whose backups this server keeps | `draw_backups_admin`, `server_settings/continuous_backup.rs` |
| Registration | Toggle lockdown, Generate invite code | slash commands |
| Channels | The full channel spreadsheet: create, edit, delete and order in place. Since 2026-12-19 one Save at the end of the column titles saves every changed row (greyed while nothing has changed) and a line per row says what it saved or why not; the columns have fixed widths, each picker as wide as its longest choice, so every row lines up under its title. The website's Channels panel sets who can read and who can post only, in the same one-grid, one-Save table | `draw_channels_admin` |
| Server policy | Server-wide settings: name, description, upload caps and extensions, mailbox and retention days, the Files page's visibility and space | `draw_server_policy_admin` |
| Files page | One line pointing to the Files page's Admin place | (files/admin.rs) |
| Roles | Custom roles with their colours and limits (with a "Server master" row for the sharing, voice and streaming switches), and each role's upload limits | `draw_roles_admin`, `server_settings/role_limits.rs` |
| Services | Soft feature gates and the server's background services | `draw_services_admin` |
| User management, Banned users | Verify, promote, ban; the banned list with Unban | `draw_banned_admin` |
| Server maintenance | The maintenance commands as buttons | slash commands |
| Federation | Peer servers: add, trust, pause, resume, re-check, remove; which channels travel | `server_settings/federation.rs` |
| Game world | Game bans (which never touch chat: the operator, 2026-06-16, "Bans for characters shouldn't ban users from chat"), plot release, the shared world clock, the fleet ledger, gameplay rules | `pages/game_admin.rs` and the files it calls |
| The server's books | What running the server costs, what comes in and every payment, as its owner writes them, sees them as others will, and publishes them ([money-page.md](money-page.md)). The owner only: an admin reads one line saying so | `server_settings/books.rs`; web `server-settings-books.js` |
| Every admin action, and the log | Drawn wholly from the server's own registry: every action an admin or moderator can take, grouped, with the role it needs, its danger and a form for its inputs | `server_settings/all_actions.rs` |
| Admin map | Every server-owner action grouped by where it is done (the groups Server config file and VPS shell are done on the server machine itself; the others never need a terminal) | `draw_admin_map`, from `data/admin/ops_registry.json` |

**Members** (`draw_members_tab`, line 2854): the server's roster with each role and actions, a
search, and for admins **Erase their data** (`server_settings/admin_erase.rs`): nothing is sent
until the confirm's Erase is pressed with the member's exact name typed; the receipt is shown
above the list.

### 2.4 What it sends to the relay

Four routes, depending on how old the control is:

1. **Typed WebSocket messages** on the chat connection: `server_settings_update` (the policy
   draft, `settings_update_frame`, line 2632, sent only on Save Changes, never per keystroke),
   `role_upsert` (built by `role_limits::upsert_frame`, a role with its five upload limits) and
   `role_delete`, `service_control`, `channel_update`, `backup_list_request` and `backup_run`,
   `banned_list_request` and `unban`, `muted_list_request` and `unmute`, `admin_erase`.
2. **Slash commands**, sent as a chat line by `send_slash` (line 3047): `/lockdown`, `/invite`,
   `/link`, `/pin`, `/reports-clear`, `/channel-delete` (the relay never handled a
   `channel_delete` message, though the module header still names one), friend-code redeem and
   revoke, and the maintenance commands.
   The relay's slash-command handler runs before its chat signature check
   (`src/relay/relay.rs`, around line 4150), so these work unsigned.
3. **The action registry over HTTP** (`server_settings/admin_api.rs`): `GET /api/admin/actions`
   for the list and `POST /api/admin/actions/run` to run one, signed with this identity's
   Dilithium3 key over `relay::admin::run_purpose` (the "Admin actions" row of
   [cryptography.md](../reference/cryptography.md)). Alert channels (`alerts.*`), Federation
   (`federation.*`), Flood defense (`flood.*`) and Every admin action use it. Requests run on a
   worker thread and answers come back each frame (`admin_api::drain`).
4. **Other signed HTTP**: `POST /api/admin/backups` (continuous backup, shared with the website's
   `backups-admin.js`), the owner's and held copies' frames (`src/engine/owner.rs`,
   `src/engine/held.rs`), and the read-only `GET /api/server-operator`, `/health`, `/api/stats`.

A status line under the tabs (`state.server_settings_status`) says what was sent and what came
back; a line starting "Error" or "Failed" is shown as an error.

### 2.5 The website's mirror

`/server-settings` (`web/pages/server-settings.html`) asks for an admin's Dilithium3-signed authentication
(`server-settings-app.js`; anyone else sees why not, and Chat to sign in), then shows, in the order of the
ADMIN section and in its words: System health with the last day's activity (messages each hour, busiest
channels, newest members), Alert channels, Flood defense, Backups and continuous backup
(`backups-admin.js`), Channels (who can read, who can post, the longest line), the Files page's pointer,
Reports (a pointer: they are reviewed in Chat), Federation, Every admin action and the Admin log
(`server-settings-console.js`, over the server's registry). Remove, Pause and Stop keeping ask on the
button itself, as here. The Admin map is on Ops (`/ops`). It is an admins' page: the USER and MODERATOR
tiers have no website twin here, and a moderator's reports are reached from the web chat's command
palette.

Checked against the code 2026-12-22 (the page moved into the app's look that day, web-native-parity.md
rung 4; the Admin map had not been on it since Ops took it).

## 3. Data and modding

| File | Format | What it holds | Who reads it |
|---|---|---|---|
| `data/admin/actions.json` | JSON | The server's action registry: each action's id, group, role needed, danger, inputs | The relay (`src/relay/admin/`), served to both apps by `GET /api/admin/actions`; a new entry appears on the page with no code change |
| `data/admin/ops_registry.json` | JSON | The Admin map: every server-owner action, what it does, how, and on which surface | `src/gui/ops_registry.rs`, the website's Ops page (`ops-app.js`) |

A server's own settings (policy, roles, channels, rules) are rows in its database, edited here,
not files a modder edits. The relay side is described in [in-app-ops.md](in-app-ops.md) and the
relay crate card [humanity-relay.md](../crates/humanity-relay.md).

## 4. Interfaces

- **Reads** `state.server_settings` (the relay's broadcast of its settings), the chat's user list
  (roles), `state.admin_console` (registry answers), `state.admin_erase`.
- **Calls** `crate::net::roles`, `crate::net::admin_erase` (the erase rules, unit tested there),
  `crate::engine::owner`, `crate::engine::held`, `crate::gui::ops_registry`.
- **Is called by** the chat's left panel (the cog and the server menu).
- **Shares** with the Files page: the per-file and Media limits (`role_limits.rs`) edit the same
  working copy as the Roles table.

## 5. Rules that must stay true

- **The relay is the authority.** The page's tiers are a courtesy; every action is checked on the
  server.
- **The server's name is on the page**, and every action reaches that server only.
- **Server-wide settings are sent on Save, never per keystroke**, and the draft is made from the
  server's real settings only: until they arrive there is no form (`gui/connections.rs`
  `page_draft`).
- **Secrets are never shown back** (alert channels, backup destinations): typed once, then shown by
  host and last characters.
- **Nothing in a held copy is drawn**, for anyone, the owner included.
- **A registry action needs no page code**: `all_actions.rs` names no action.

Tests: `src/gui/pages/server_settings/held_tests.rs`, `owner_tests.rs`; the erase rules in
`src/net/admin_erase.rs`; the relay's own tests for each action. Snapshots:
`tests/snapshots/admin_alerts.png`, `admin_every_action.png`, `admin_federation.png`,
`admin_erase_confirm.png`, `server_settings_rules.png`.

## 6. Limits and known gaps

- **The relay to system bridge is not built**, so relay restart, fail2ban, secrets rotation and the
  deeper health readings (disk, certificate, watchdog) still need the server's shell
  ([in-app-ops.md](in-app-ops.md), "The relay to system bridge (designed 2026-10-22, not built)").
- **Older controls still go through slash commands and their answers arrive in the chat**, not on
  this page (Toggle lockdown, Generate invite code: "Code appears in the chat channel").
- **`require_pq_signatures` is a dead setting**: the policy frame still sends it and the relay
  still stores it (`src/relay/handlers/server_settings_update.rs`), but nothing enforces it (the
  relay requires every chat signature since Inc5b, per cryptography.md) and no control edits it,
  while the Server policy hint still names "the post-quantum-signature requirement". A KISS
  candidate.
- **The module's header comment is out of date**: it says "Server and group settings" reached
  from "a group row", but the page resolves a server only (`resolve_scope`).
- **One very large file**: server_settings.rs is 164 KB; the newer parts each have their own file
  under `server_settings/`.

## 7. What is next

Written plans, all in [in-app-ops.md](in-app-ops.md): the relay to system bridge (restart,
fail2ban, secrets, nginx log retention), an in-app "restore on next restart" for backups, the onion
door's status, the homepage flavour picker, and moving the remaining slash-command controls onto
the action registry (its "Build order").

### 7.1 A list of topics, one shown at a time (the operator, 2026-12-25; being built)

The operator, of a picture of the Channels part: "Can we figure out some way to clean this up too? Maybe
alternating bluish colors so the individual ones stand out better? We really should figure out some way to make
the server settings page better in general though I'm not sure how. It feels a bit overwhelming at the moment.
Maybe it needs a table of contents panel on the left? Like the apps page?" And of the two drawings: "Not that I can
think of. Just gotta make it tech illiterate friendly is the main thing." That is the measure for every line.

1. **The list at the left, one topic at a time at the right**, drawn by the Apps page's own list
   (`widgets/contents_list.rs`) and "Find a setting" over it, the one Settings has (one search for both pages).
   In a narrow window the list is a menu on top. The forty parts of today stand in 26 topics under six headings.
2. **The topics are data**, `data/gui/server_settings.json` (its heading, its words, its icon, who sees it, the settings
   in it): both apps read it, the search finds a setting in a topic that is not open, and a test draws every topic for
   every role and fails when a part has no topic, stands in two, or is listed and not drawn. So nothing gets lost.
3. **Nobody sees a topic they may not use**: everybody has three, a moderator four more, an admin the rest, the
   owner the books. A heading with nothing under it for you is not drawn. The relay still decides.
4. **What waits for you stands over any topic** while it waits: claiming a server with no owner, a change of owner to check.
5. **Save and Put back are the topic's own**: the server's settings are one record, and until now one Save sent all
   of it. A topic sends its own fields over what the server has, and leaves what was typed in another topic alone.
6. **Plain words**: a topic, a setting and a switch say what happens for people; the exact word stands in the hint
   and on its glossary card. A switch says its state in words beside it. No box without a name.
7. **"For experts" at a topic's end**, with one sentence about when somebody needs it; the search finds it too.
8. **What cannot be taken back asks first** and says in one sentence what is lost; everything else has Undo after saving.
9. **In steps**: the list with today's parts moved and otherwise as they are; then Channels as a list in two blues with
   only the chosen one open; then the first page (how the server does, "Needs you", the commonest jobs); then the
   plain words, the experts' parts and Undo, topic by topic. The website's page follows each step for the topics it has.
10. **Five jobs are a test of the page**, each from the first page in at most three presses: change a channel's text,
    mute somebody, make a backup, see whether all is well, hold a home for somebody.

| Heading | Topic | Who sees it | What is in it, by today's names |
|---|---|---|---|
| You | You on this server | everybody | Connected server, identity, role, Profile, Notifications, Disconnect |
| You | Invites and codes | everybody | The invite link; Device and friend codes |
| You | Who runs this server | everybody | Who runs this server and its form; Ownership (the owner's handover and successor) |
| Talking | Channels | moderators | Channels and New channel (admins); Channel moderation (pin) |
| Talking | Reports | moderators | Reports; clearing them all (admins) |
| Talking | Hidden and kept | admins | Held copies and their log |
| Talking | How long messages stay | admins | Rooms' keep time; DM mailbox; Organisation updates |
| People | Members | moderators | The Members tab, Erase their data; one person by name: mute, kick, and for admins User management |
| People | Roles | admins | Roles; Upload limits per role |
| People | Joining | admins | Registration: lockdown, invite codes |
| People | Muted and banned | moderators | Muted users; Banned users (admins) |
| The ship | Homes | admins | Homes on the ship; letting one home go |
| The ship | Waiting line | admins | The line for the shared world |
| The ship | Rules of the game | admins | Gameplay rules; Shared world clock; Fleet supply |
| The ship | Banned from the game | admins | Game world bans |
| The server | Name and welcome | admins | Server name; Server description |
| The server | Files and sizes | admins | Upload disk cap; Allowed extensions; the way to the Files page's Admin place |
| The server | Safety | admins | Flood defense; Erased accounts |
| The server | Linked servers | admins | Federation |
| Upkeep | Health | admins | System health; Services |
| Upkeep | Warnings | admins | Alert channels |
| Upkeep | Backups | admins | Backups; Continuous backup |
| Upkeep | Traffic | admins | Traffic this month |
| Upkeep | Books | the owner | The server's books |
| Upkeep | Clean up | admins | Server maintenance |
| Upkeep | Every action | admins | Every admin action; Admin log; Admin map |

**What the drawing did not have a place for** and has one now: a person's own part (You on this server, Invites and
codes), Who runs this server, Hidden and kept, How long messages stay, Rules of the game, Banned from the game,
Warnings and Clean up. **What the drawing had and the page has no part for**: Flood Day (the day people are invited).
Everything it needs stands under Homes, Waiting line and Safety, so it is a job on the first page, "Get ready
for Flood Day", that walks through the three. "Hold a home for somebody" comes to the server with the new ship
(`homes.hold`).

## 8. Where to look

- `src/gui/pages/server_settings.rs`: the page, tabs, tiers, policy, channels, roles, members.
- `src/gui/pages/server_settings/admin_api.rs`, `all_actions.rs`, `alerts.rs`, `federation.rs`,
  `flood.rs`: the registry panels.
- `src/gui/pages/server_settings/continuous_backup.rs`: continuous backup.
- `src/gui/pages/server_settings/reports.rs`, `held.rs`, `owner.rs`, `operator.rs`: moderation,
  held copies, ownership, who runs it.
- `src/gui/pages/server_settings/admin_erase.rs`, `role_limits.rs`: member erase, upload limits.
- `src/gui/pages/game_admin.rs`: the game parts.
- `src/gui/pages/server_settings/books.rs`: the server's books; `web/pages/server-settings-books.js` on the website.
- `src/gui/ops_registry.rs`, `data/admin/ops_registry.json`: the Admin map.
- `src/relay/admin/`, `data/admin/actions.json`: the registry on the server.
- `web/pages/server-settings.html`, `server-settings-app.js`, `server-settings-console.js`, `backups-admin.js`:
  the website's page.

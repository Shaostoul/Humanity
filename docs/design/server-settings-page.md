# The Server Settings page: one server's settings, a topic at a time

**Status (2026-12-25):** built on the desktop as a list of topics, one shown at a time (section 7.1 has the plan
and what is still to come); the website's `/server-settings` page mirrors an admin's part of it. The
page before was one long column in three tiers (2026-05-08);
its pieces carry their own dates: System health v0.720, Backups v0.938, Reports 2026-10-09, member
erase 2026-10-10, role upload limits 2026-10-11, the admin console on the server's action registry
(Every admin action, Alert channels, Federation, Continuous backup) 2026-10-22, Held copies and the
owner 2026-11-20, Gameplay rules 2026-11-21, The server's books 2026-12-22, Flood defense 2026-11-27,
Who runs this server 2026-11-30. Planned and not built: the relay to system bridge (restart,
fail2ban, secrets), listed in [in-app-ops.md](in-app-ops.md).
**Code:** `src/gui/pages/server_settings/contents.rs` (the page: list, search, topic), `topics.rs` (who sees what),
`settings_draft.rs` (each topic's own Save), `src/gui/pages/server_settings.rs` (most parts) and the other files of
`src/gui/pages/server_settings/`, plus sections drawn from `src/gui/pages/game_admin.rs`, `gameplay_rules_admin.rs`,
`world_clock_admin.rs`, `fleet_ledger.rs`; the website's
`web/pages/server-settings.html` with `server-settings-app.js`, `server-settings-console.js`, `backups-admin.js`
(its Admin map is on Ops, `ops-app.js`). **Data:** `data/gui/server_settings.json` (the topics), `data/admin/ops_registry.json` (the Admin map),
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
(src/gui/pages/server_settings.rs). People reach it from the cog on a server's row in the
chat's left panel (`chat/left_panel.rs:1103`, which first switches to that server) and from the
server menu's "Server Settings" for admins (`left_panel.rs:1552`); the navigation entry
`server_settings` sits under Settings in `data/gui/navigation.json`, with the website's `/server-settings`.
Both use `How::From`, so Escape returns to the chat.

### 2.2 A list of topics, one shown at a time

Checked against the code 2026-12-25, the day the page got its list. LEFT, "Find a setting" and the topics under
six headings (`widgets/contents_list.rs`, the Apps page's list), each heading in its color and folding. RIGHT, the
topic: its name, one sentence of what it is for, its parts, and one Save for its settings. In a window too
narrow for both, the topics are a menu on top. The arrow keys move through the list. Back and Forward go from topic
to topic (`contents::place`), and the pages that lead here open the topic they mean.

**The topics are data**, `data/gui/server_settings.json`: a topic's icon, its parts, who each part is for and the
settings it holds, by the keys of their words. Its name, its sentence and the other words people use for it are
`server_settings.topics.<id>` in the language files. The code holds what a part draws, by its id
(`server_settings.rs` `PARTS`); `topics_tests.rs` fails when the two lists differ.

**Who sees what** (`topics.rs` `Who`), by the person's role in the chat's user list (`current_user_role`):

| A part for | Who sees it | Test |
|---|---|---|
| everybody | everyone | always |
| a moderator | moderators, admins and the owner | `net::roles::is_staff_role` |
| an admin | admins and the owner | `net::roles::is_admin_role` |
| the owner | the owner | `net::roles::is_owner_role` |

A topic none of whose parts are yours is not in your list, nor is a heading without a topic. The page opens at the
first in the list: the Overview (2.3.2) for whoever looks after the server, You on this server for everybody else.

**"Find a setting"** finds a topic by its name and its other words, and a setting by the words it shows. A press
opens the topic, brings the setting into sight and marks it for a few seconds (`widgets/finder.rs`, shared with
the Settings page).

**Each topic saves its own settings** (`settings_draft.rs`). The server's settings are one record; until
2026-12-25 any Save sent all of it, with whatever was half typed elsewhere. Now a topic's Save sends its own
fields and leaves the others alone, a row with something not saved carries a dot, and when somebody else changed
one of a topic's fields meanwhile, that topic says so. "Revert to server state" is the topic's own too.

**The relay decides; the app only decides what is drawn.** Every action is checked by the
relay against the sender's role on the server (for example a moderator still cannot act on an
admin, and Ban stays admin-only), so leaving a topic out is honesty, not security.

Over whatever topic is shown, until it is dealt with: **Claim ownership** (`owner::draw_claim`, for everyone signed in, only
while the server has no owner: paste the claim code from the server's log or
`data/owner-claim-code.txt` on its machine) and a pending ownership check (`owner::draw_check`).

**Who runs this server** (`operator::draw`, a topic for everybody: the owner's statement of who is responsible, a contact,
the country and regulators, and "What this server keeps about you", the same notice as the
website's privacy page, from `GET /api/server-operator`; signed in or not; the owner
gets the form).

### 2.3 What the parts do

**For everybody** (`draw_here`, `draw_codes`): the connected server, your identity (with a glossary
card for Dilithium3), network status and your role; Open Profile and Notification preferences;
the server's invite link with Copy; device and friend codes (Generate device link code, Generate
friend code, Redeem, Revoke); Disconnect from this server.

**For moderators**: muted users with Unmute (`draw_muted_admin`); channel
moderation (Pin); **Reports** (`server_settings/reports.rs`): Open and Decided lists, each report's
reason, source, who was reported, the note and its evidence with what the server could prove
("Signature checked" or "Not proven"), and the decision buttons. The reporter is named to admins
only; moderators see "a member". For admins only: **Held copies**
(`server_settings/held.rs`: what was hidden and kept, its dates and the signed log, never an item's
contents) and the owner's **Ownership** (successor and handover, `owner::draw_owner`); the owner
alone gets Legal hold, Destroy now, Export and Restore.

**For admins**, by the names their parts have on the page:

| Part | What it does | Code |
|---|---|---|
| System health | Status, build, uptime, messages, peers, from `/health` and `/api/stats` on a worker thread | `draw_system_health_admin` |
| Alert channels | Where the server's warnings go (ntfy, Discord, Telegram, webhook): list, add, change, test; secrets shown by host and last characters only | `server_settings/alerts.rs` |
| Flood defense | The attack state, the attack switch, shared limits, each tier's allowance | `server_settings/flood.rs` |
| Backups | The backup list and Back up now; continuous backup's status, Restore drill, destination editor, whose backups this server keeps | `draw_backups_admin`, `server_settings/continuous_backup.rs` |
| Registration | Toggle lockdown, Generate invite code | `draw_joining`, slash commands |
| Channels | The channels as people see them, one open at a time (2.3.1). The website's Channels panel is still one table | `server_settings/channels.rs` |
| Name and welcome, Files and sizes, How long messages stay, Erased accounts | Server-wide settings: name, description, upload caps and extensions, mailbox and retention days (one part, "Server policy", until 2026-12-25) | `draw_name`, `draw_files_limits`, `draw_keep_rooms`, `draw_keep_mail`, `draw_keep_org_mail`, `draw_erased` |
| Files page | One line pointing to the Files page's Admin place | (files/admin.rs) |
| Roles | Custom roles with their colours and limits (with a "Server master" row for the sharing, voice and streaming switches), and each role's upload limits | `draw_roles_admin`, `server_settings/role_limits.rs` |
| Services | Soft feature gates and the server's background services | `draw_services_admin` |
| User management, Banned users | Verify, promote, ban; the banned list with Unban | `draw_manage`, `draw_banned_admin` |
| Server maintenance | The maintenance commands as buttons | `draw_cleanup`, slash commands |
| Federation | Peer servers: add, trust, pause, resume, re-check, remove; which channels travel | `server_settings/federation.rs` |
| Game world | Game bans (which never touch chat: the operator, 2026-06-16, "Bans for characters shouldn't ban users from chat"), plot release, the shared world clock, the fleet ledger, gameplay rules | `pages/game_admin.rs` and the files it calls |
| The server's books | What running the server costs, what comes in and every payment, as its owner writes them, sees them as others will, and publishes them ([money-page.md](money-page.md)). The owner only: an admin reads one line saying so | `server_settings/books.rs`; web `server-settings-books.js` |
| Every admin action, and the log | Drawn wholly from the server's own registry: every action an admin or moderator can take, grouped, with the role it needs, its danger and a form for its inputs | `server_settings/all_actions.rs` |
| Admin map | Every server-owner action grouped by where it is done (the groups Server config file and VPS shell are done on the server machine itself; the others never need a terminal) | `draw_admin_map`, from `data/admin/ops_registry.json` |

**Members** (`draw_members`): the server's roster with each role and actions, a
search, and for admins **Erase their data** (`server_settings/admin_erase.rs`): nothing is sent
until the confirm's Erase is pressed with the member's exact name typed; the receipt is shown
above the list.

### 2.3.1 Channels: a list, one open

Checked against the code 2026-12-25, the day it was built. LEFT, the channels in the order and under the headings
everybody has in the chat, on two blues in turn (`list_row_bg` and `list_row_alt_bg` of the theme, so they are on the
Theme page), each with its name, what it is about, and three small marks: who can read it, whether linked servers have
it, whether people can call there. The hover says the marks in words. RIGHT, the one chosen, and only that one: every box
has a word over it, every switch says what it does now ("Off: it stays on this server only."; `widgets/said_switch.rs`).

- **Save** stands beside the channel's name, only while something is changed, and the line under the page says what was
  saved. **"Put back as it was"** drops what is typed, and after a Save brings back what was there before it. What a
  shorter keeping time deletes, and that a channel opens to everybody on the internet, is said before Save.
- **A channel moves** by dragging it in the list, under another heading too, or with Move up and Move down in the
  channel (the way for a keyboard, a phone and a screen reader). The server is sent the whole order
  (`channels.order`), so what the admin saw is what everybody gets.
- **Delete** is at the end, apart, asks first and says what is lost. The main channel cannot be deleted and says so.
- **A new channel** is asked for its name and what it is about; the page shows the name as the server will take it
  before it is made, and opens the channel when it comes.
- **In a narrow window**, or with words at twice their size, there is the list, or the channel with "All channels" over it.

A moderator sees none of this: for them the topic holds the way to pin a message.

### 2.3.2 Overview: the first page

Checked against the code 2026-12-25, the day it was written (`server_settings/overview.rs`). It stands above the headings
and is what moderators, admins and the owner see first. Three things, top to bottom:

- **How the server does**: one sentence ("Everything is running well."), "Ask again", and a tile for each number a person
  would ask for: people here now, reports waiting, how full the disk is, what was sent this month, the time since the
  last backup and whether it is kept in two places. A press on a tile opens its topic. A moderator has the first two.
- **Needs you**: what is wrong, then what wants a look, then what would be good to have, each as a sentence, why it
  matters, and one button to the place: the server has trouble running, part of the shared world could not be read, the
  backups' second copy stopped, no backup, an old one (two days), the disk at 80 and at 95 percent, reports waiting,
  traffic that does not last the month, nobody told who runs the server (the owner), warnings that go nowhere,
  backups on this server only, a channel without a text at its top (one at a time, and only on a server where another
  channel has one).
- **What would you like to do?**: the commonest jobs, each opening its topic at the setting it is about. They are data
  (`jobs` in `data/gui/server_settings.json`).

Nothing is measured by the app: an admin's numbers are the server's own answers (`POST /api/admin/stats`,
`traffic.status`, `alerts.list`), asked for when the page opens and once a minute while it is shown. What the server
did not say is left out, never drawn as a zero. The tiles are `widgets/press_tiles.rs`: all as tall as the tallest, so
long words and words at twice their size keep even rows.

The operator's measure, "Just gotta make it tech illiterate friendly is the main thing", is held by a test
(`the_five_jobs_take_three_presses_at_most`): change a channel's text, mute somebody, make a backup, see whether all is
well. The fifth, hold a home for somebody, joins it with the new ship.

### 2.4 What it sends to the relay

Four routes, depending on how old the control is:

1. **Typed WebSocket messages** on the chat connection: `server_settings_update` (the policy
   draft, `settings_draft::update_frame`, a topic's own fields, sent only on Save Changes, never per keystroke),
   `role_upsert` (built by `role_limits::upsert_frame`, a role with its five upload limits) and
   `role_delete`, `service_control`, `channel_update`, `backup_list_request` and `backup_run`,
   `banned_list_request` and `unban`, `muted_list_request` and `unmute`, `admin_erase`.
2. **Slash commands**, sent as a chat line by `send_slash` : `/lockdown`, `/invite`,
   `/link`, `/pin`, `/reports-clear`, `/channel-create`, `/channel-delete` (the relay never handled a
   `channel_delete` message), friend-code redeem and
   revoke, and the maintenance commands.
   The relay's slash-command handler runs before its chat signature check
   (`src/relay/relay.rs`, around line 4150), so these work unsigned.
3. **The action registry over HTTP** (`server_settings/admin_api.rs`): `GET /api/admin/actions`
   for the list and `POST /api/admin/actions/run` to run one, signed with this identity's
   Dilithium3 key over `relay::admin::run_purpose` (the "Admin actions" row of
   [cryptography.md](../reference/cryptography.md)). Alert channels (`alerts.*`), a channel's place (`channels.order`), Federation
   (`federation.*`), Flood defense (`flood.*`) and Every admin action use it. Requests run on a
   worker thread and answers come back each frame (`admin_api::drain`).
4. **Other signed HTTP**: `POST /api/admin/backups` (continuous backup, shared with the website's
   `backups-admin.js`), the owner's and held copies' frames (`src/engine/owner.rs`,
   `src/engine/held.rs`), and the read-only `GET /api/server-operator`, `/health`, `/api/stats`.

A status line under the topic, in sight however far it is scrolled (`server_settings_status`), says what was sent and what came
back; a line starting "Error" or "Failed" is shown as an error.

### 2.5 The website's mirror

`/server-settings` (`web/pages/server-settings.html`) asks for an admin's Dilithium3-signed authentication
(`server-settings-app.js`; anyone else sees why not, and Chat to sign in), then shows, one under another
(its list of topics follows the desktop app's, section 7.1): System health with the last day's activity (messages each hour, busiest
channels, newest members), Alert channels, Flood defense, Backups and continuous backup
(`backups-admin.js`), Channels (who can read, who can post, the longest line), the Files page's pointer,
Reports (a pointer: they are reviewed in Chat), Federation, Every admin action and the Admin log
(`server-settings-console.js`, over the server's registry). Remove, Pause and Stop keeping ask on the
button itself, as here. The Admin map is on Ops (`/ops`). It is an admins' page: the topics for
everybody and for moderators have no website twin here, and a moderator's reports are reached from the web chat's command
palette.

Checked against the code 2026-12-22 (the page moved into the app's look that day, web-native-parity.md
rung 4; the Admin map had not been on it since Ops took it).

## 3. Data and modding

| File | Format | What it holds | Who reads it |
|---|---|---|---|
| `data/gui/server_settings.json` | JSON | The topics: heading, icon, parts, who each is for, the settings the search knows; and the first page's jobs | `server_settings/topics.rs`, each time the page opens |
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

- **The relay is the authority.** Which topics a person sees is a courtesy; every action is checked on the
  server.
- **The server's name is on the page**, and every action reaches that server only.
- **Server-wide settings are sent on Save, never per keystroke**, and the draft is made from the
  server's real settings only: until they arrive there is no form (`settings_draft.rs`
  `page_draft`).
- **Secrets are never shown back** (alert channels, backup destinations): typed once, then shown by
  host and last characters.
- **Nothing in a held copy is drawn**, for anyone, the owner included.
- **A registry action needs no page code**: `all_actions.rs` names no action.

Tests: `src/gui/pages/server_settings/contents_tests.rs` (the page), `overview_tests.rs` (the first page, the five jobs), `channels_tests.rs` (Channels), `topics_tests.rs` (nothing lost, who sees
what), `settings_draft_tests.rs` (each Save its own), `held_tests.rs`, `owner_tests.rs`; the erase rules in
`src/net/admin_erase.rs`; the relay's own tests for each action. Snapshots:
`tests/snapshots/admin_alerts.png`, `admin_every_action.png`, `admin_federation.png`,
`admin_erase_confirm.png`, `server_settings_rules.png`, `server_settings_topics*.png` (an admin, a moderator, a member, a light theme, words at
twice their size, a narrow window), `server_settings_overview*.png` (a good day, a bad one, a moderator's, light, twice the size, narrow), `server_settings_channels*.png` (one open, with changes, light, twice the size, narrow).

## 6. Limits and known gaps

- **The relay to system bridge is not built**, so relay restart, fail2ban, secrets rotation and the
  deeper health readings (disk, certificate, watchdog) still need the server's shell
  ([in-app-ops.md](in-app-ops.md), "The relay to system bridge (designed 2026-10-22, not built)").
- **Older controls still go through slash commands and their answers arrive in the chat**, not on
  this page (Toggle lockdown, Generate invite code: "Code appears in the chat channel").
- **`require_pq_signatures` is a dead setting**: the relay still
  stores it (`src/relay/handlers/server_settings_update.rs`), but nothing enforces it (the
  relay requires every chat signature since Inc5b, per cryptography.md) and no control edits it. A KISS
  candidate.
- **One very large file**: server_settings.rs still holds most parts; the newer ones each have their own file
  under `server_settings/`.

## 7. What is next

Written plans, all in [in-app-ops.md](in-app-ops.md): the relay to system bridge (restart,
fail2ban, secrets, nginx log retention), an in-app "restore on next restart" for backups, the onion
door's status, the homepage flavour picker, and moving the remaining slash-command controls onto
the action registry (its "Build order").

### 7.1 A list of topics, one shown at a time (the operator, 2026-12-25; its first three steps built that day)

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
3. **Nobody sees a topic they may not use**: everybody has three, a moderator five more, an admin the rest, the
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
| (above them) | Overview | moderators | New: how the server does, "Needs you", the commonest jobs (2.3.2) |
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
Everything it needs stands under Homes, Waiting line and Safety, so it becomes a job on the first page, "Get ready
for Flood Day", that walks through the three, once the new ship is in. "Hold a home for somebody" comes to the server with the new ship
(`homes.hold`).

## 8. Where to look

- `src/gui/pages/server_settings/contents.rs`: the page, its list, its search, one topic.
- `src/gui/pages/server_settings/topics.rs`, `data/gui/server_settings.json`: what is where, and for whom.
- `src/gui/pages/server_settings/settings_draft.rs`: the settings being edited, and each topic's Save.
- `src/gui/pages/server_settings/overview.rs`, `src/gui/widgets/press_tiles.rs`: the first page and its tiles.
- `src/gui/pages/server_settings/channels.rs`: Channels.
- `src/gui/pages/server_settings.rs`: most parts: roles, members, limits, health, backups.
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

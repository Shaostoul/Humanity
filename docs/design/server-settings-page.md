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
one of a topic's fields meanwhile, that topic says so. "Put back as it was" (`widgets/save_row.rs`) drops what is
typed, and after a Save brings back what stood there before it. Every topic with something to save has the same row.

**What everybody needs stands first; what only an expert touches stands last**, folded under "For experts"
(`widgets/experts.rs`) with one sentence about when somebody needs it (`server_settings.topics.<id>.experts`). A part
says so in the data file (`"experts": true`). The search finds those settings too, and unfolds them.

**What can't be taken back asks first** (`widgets/ask_first.rs`): where the button was, one sentence says what is lost,
with a yes that names it and "Leave it as it is".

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

**For everybody** (`draw_here`, `draw_devices`, `draw_invite_link`, `draw_friend_code`): the connected server, your identity (with a glossary
card for Dilithium3), network status and your role; Open Profile and Notification preferences;
the server's invite link with Copy; device and friend codes (Generate device link code, Generate
friend code, Redeem, Revoke); Disconnect from this server.

**For moderators**: Members, Muted and banned (who is muted) and a code for one person, all in 2.3.3; pinning a
channel's newest message (`cleanup::draw_pin`); **Reports** (`server_settings/reports.rs`): Open and Decided lists, each report's
reason, source, who was reported, the note and its evidence with what the server could prove
("Signature checked" or "Not proven"), and the decision buttons. The reporter is named to admins
only; moderators see "a member". For admins only: **Held copies**
(`server_settings/held.rs`: what was hidden and kept, its dates and the signed log, never an item's
contents) and the owner's **Ownership** (successor and handover, `owner::draw_owner`); the owner
alone gets Legal hold, Destroy now, Export and Restore.

**For admins**, by the names their parts have on the page:

| Part | What it does | Code |
|---|---|---|
| Health | Status, build, uptime, messages, peers, from `/health` and `/api/stats` on a worker thread | `draw_system_health_admin` |
| Tell me when something is wrong (Health) | Where the server's warnings go (ntfy, Discord, Telegram, webhook): list, add, change, test; secrets shown by host and last characters only | `server_settings/alerts.rs` |
| Security | What keeps the server safe from outside and from inside, a line each (2.3.4); for experts how many can be connected (`flood.rs` `room`, 2026-12-31), the exact numbers of the protection against attacks and each tier's allowance | `server_settings/security.rs`, `joining.rs`, `flood.rs` |
| Backups | The backups and Back up now, and what is not in them; the second copy somewhere else, Try whether it works, where it goes; for experts how the second copy is doing in numbers and whose backups this server keeps | `draw_backups_admin`, `server_settings/continuous_backup.rs` |
| Traffic, Waiting line | Their numbers and switches, each with its unit in words (`server_settings/numbers.rs`) | `server_settings/traffic.rs`, `world_line.rs` |
| All our servers | Every server the same people run (data/admin/servers.json), a row each: whether it answers, people in, version, disk, memory, certificate, names, last backup, and under the table what is wrong, a sentence each. The server asked looks at the others from outside (`system.servers`, src/relay/admin/servers.rs); what one tells only its own admins the app asks it for itself, and the website leads to that server's page | `server_settings/all_servers.rs` |
| Channels | The channels as people see them, one open at a time (2.3.1). The website's Channels panel is still one table | `server_settings/channels.rs` |
| Name and welcome, What the server keeps | Server-wide settings: name, description, how long rooms and mailboxes keep things, room for files, and for experts organisations' notes and how long an erased account is remembered (one part, "Server policy", until 2026-12-25) | `draw_name`, `draw_files_space`, `draw_keep_rooms`, `draw_keep_mail`, `draw_keep_org_mail`, `draw_erased` |
| Files page | One line pointing to the Files page's Admin place | (files/admin.rs) |
| Members, Roles, Inviting people, Muted and banned, Clean up | 2.3.3 | `server_settings/{members,roles,role_limits,joining,kept_out,cleanup}.rs` |
| Helper programs (Health, for experts) | The programs beside the server, each with a switch, Start and Stop | `draw_services_admin` |
| Linked servers | The other servers: ask one, trust, pause, start again, stop sharing; which channels travel; for experts linking one by its key | `server_settings/federation.rs` |
| Game world | Plot release, the shared world clock, the fleet ledger, gameplay rules | `pages/game_admin.rs` and the files it calls |
| The server's books | What running the server costs, what comes in and every payment, as its owner writes them, sees them as others will, and publishes them ([money-page.md](money-page.md)). The owner only: an admin reads one line saying so | `server_settings/books.rs`; web `server-settings-books.js` |
| Every action, and the log | Drawn wholly from the server's own registry: every action an admin or moderator can take, grouped, with the role it needs, its danger and a form for its inputs | `server_settings/all_actions.rs` |
| Admin map | Every server-owner action grouped by where it is done (the groups Server config file and VPS shell are done on the server machine itself; the others never need a terminal) | `draw_admin_map`, from `data/admin/ops_registry.json` |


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

### 2.3.3 People: Members, Roles, Inviting people, Muted and banned, Clean up

Checked against the code 2026-12-25, the day they were written. Until then these were one table of small buttons, one
box for a name, and buttons that typed a command into the chat, where the answer then stood.

- **Members** (`members.rs`). LEFT, everybody with "Find somebody", two blues in turn. RIGHT, whoever was pressed, with
  the words of what can be done and nothing that would be refused: nothing to yourself or to the owner, nothing to an
  admin by a moderator. **Writing and calls** is a switch (off means muted), **Put them out now** ends their
  connection, **Their role** is a row of buttons (an admin's asks first), and for admins there are **Playing**, a switch too (off keeps
  them out of the game, not out of the chat), **Ban them**, **Free their name**
  and **Erase their data** (`admin_erase.rs`: nothing is sent until the exact name is typed; the receipt stands over the
  list). Until somebody is pressed, the right side only says what can be done there, so nothing happens to whoever is first.
  Admins can list **Everybody** or only those **With powers** (2.3.4); of a key nobody goes by the name of any more only the
  role can be changed, and its short code is shown.
- **Roles** (`roles.rs`). LEFT, "The whole server" and the roles. RIGHT, one of them: six things it may do, each a switch
  that says in words what people with the role can do, the longest message, the biggest file, how many files are kept
  for each person; for experts the six upload limits (`role_limits.rs`). A switch that is on and does nothing says why ("On,
  but this is switched off for the whole server."). A new role starts as a copy of one that is there. Save sends the
  whole role, so that no limit falls back.
- **Inviting people** (`draw_invite_link`, `joining.rs`, `draw_friend_code`), under You, for everybody: the link; for admins
  whether anybody can join, with the button to Security, where that is set; for moderators a code for one person, shown on
  the page with a Copy button; and friend codes.
- **Muted and banned** (`kept_out.rs`): the names, since when, and one press to give it back; under them, for admins, who is
  not in the game, with why. Somebody with two devices is one row, and the press gives both back. Keeping somebody out of
  the game is a switch on their own page under Members ("Playing"), beside the one for writing, and neither touches the
  other (the operator, 2026-06-16: "Bans for characters shouldn't ban users from chat"). It runs `members.game_ban` by
  their name; until 2026-12-25 it was a form of its own that wanted somebody's public key.
- **Clean up** (`cleanup.rs`): empty one channel (which one is picked here, not whatever is open in the chat), empty every
  channel, free names nobody uses. Each says afterwards how many it was.

What was pressed is answered on this page (`doing.rs`), in this app's words when it was done and in the server's when it
was refused.

The operator's measure, "Just gotta make it tech illiterate friendly is the main thing", is held by a test
(`the_five_jobs_take_three_presses_at_most`): change a channel's text, mute somebody, make a backup, see whether all is
well. The fifth, hold a home for somebody, joins it with the new ship.

### 2.3.4 Security (2026-12-25)

The operator: "So, we'll want a dedicated like security section. Maybe like internal and external protections?"

`security::draw`, for admins, right under the first page. On top one sentence: "Well protected.", with how many things
want a look, or "Not protected against attacks now."; never either before the server has answered. Then two halves,
beside each other where there is room: **From outside** (strangers, robots and attacks) and **From inside** (people who
have powers here, or somebody who stole their key). Each line says in plain words how it stands and has one button, or
the few choices there are; a line that wants a look has a colored edge and says why.

| Line | What it says | Set |
|---|---|---|
| Who may join | Anybody, or only with a code; whether the server closed it by itself, and whether a start of the server opens it again | here (`registration.open`) |
| Protection against attacks | Wakes up by itself, always on, off, or awake now | here (`flood.attack`) |
| New accounts | How many an hour one place may make | this topic's "For experts" |
| Files people may send | Pictures, other files, both or none | Roles, the whole server |
| Muted and banned | How many of each | Muted and banned |
| Linked servers | How many | Linked servers |
| Who has powers here | Owner, admins and moderators, counted; and whether one of them has no name here any more | Members, "With powers" |
| Everything they do is written down | The last action and when | Every action, the log |
| If you ever lose your key (the owner's) | Who is chosen to take over, or that nobody is | Who runs this server, Ownership |

Which lines there are, their order and where each button leads is data (`security` in `data/gui/server_settings.json`);
what a line says is code, by its id (`security::now`). The server is asked when somebody comes, and once a minute while
they stay.

**Who has powers is one list nobody can hide from** (`members.powers`, `src/relay/admin/members.rs`,
`Storage::with_powers`): the owner first, then admins, then moderators, a person's devices as one. A key whose name was
freed keeps its role, and no list of names showed it; here it stands without a name, wants a look, and Members offers to
take its role away (`members.role` knows it by its short id).

**Three lines wait for the server to be able to do them** (the operator's drawing marks them "new"): tell me at once when
somebody gets powers, a brake on many bans or deletions by one person in an hour, two people for the biggest steps. Until
then the page does not speak of them.

**Which kinds of files may be sent is fixed in the server** (`src/relay/upload_rules.rs`: pictures, sound, video and
documents, never a program). A setting with a list of endings ("Allowed extensions") stood here until 2026-12-25 and
nothing ever read it; it is gone.

### 2.4 What it sends to the relay

Four routes, depending on how old the control is:

1. **Typed WebSocket messages** on the chat connection: `server_settings_update` (the policy
   draft, `settings_draft::update_frame`, a topic's own fields, sent only on Save, never per keystroke),
   `role_upsert` (built by `role_limits::upsert_frame`, a role with its six upload limits) and
   `role_delete`, `service_control`, `channel_update`, `backup_list_request` and `backup_run`,
   `banned_list_request` and `unban`, `muted_list_request` and `unmute`, `admin_erase`.
2. **Slash commands**, sent as a chat line by `send_slash`: `/link`, `/pin`, `/channel-create`,
   `/channel-delete` (the relay never handled a `channel_delete` message), and friend-code redeem and
   revoke.
   The relay's slash-command handler runs before its chat signature check
   (`src/relay/relay.rs`, around line 4150), so these work unsigned.
3. **The action registry over HTTP** (`server_settings/admin_api.rs`): `GET /api/admin/actions`
   for the list and `POST /api/admin/actions/run` to run one, signed with this identity's
   Dilithium3 key over `relay::admin::run_purpose` (the "Admin actions" row of
   [cryptography.md](../reference/cryptography.md)). Warnings (`alerts.*`), a channel's place (`channels.order`), Linked
   servers (`federation.*`), Security (`flood.*`, `registration.*`, `members.powers`), Traffic, Waiting line, Members (`members.*`),
   Clean up (`maintenance.*`) and Every action use it. Requests run on a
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
channels, newest members), Alert channels, Protection against attacks, Backups and continuous backup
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
  working copy as Roles.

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

Tests: `src/gui/pages/server_settings/contents_tests.rs` (the page), `overview_tests.rs` (the first page, the five jobs), `channels_tests.rs` (Channels), `members_tests.rs`,
`roles_tests.rs`, `joining_tests.rs`, `kept_out_tests.rs`, `cleanup_tests.rs` (2.3.3), `security_tests.rs` (2.3.4), `numbers_tests.rs` (every number: only what was
typed is sent, its bounds are the registry's), `topics_tests.rs` (nothing lost, who sees
what), `settings_draft_tests.rs` (each Save its own), `held_tests.rs`, `owner_tests.rs`; the erase rules in
`src/net/admin_erase.rs`; the relay's own tests for each action. Snapshots:
`tests/snapshots/admin_alerts.png`, `admin_every_action.png`, `admin_federation.png`,
`admin_erase_confirm.png`, `server_settings_rules.png`, `server_settings_topics*.png` (an admin, a moderator, a member, a light theme, words at
twice their size, a narrow window), `server_settings_overview*.png` (a good day, a bad one, a moderator's, light, twice the size, narrow), `server_settings_channels*.png` (one open, with changes, light, twice the size, narrow).

## 6. Limits and known gaps

- **The relay to system bridge is not built**, so relay restart, fail2ban, secrets rotation and the
  deeper health readings (disk, certificate, watchdog) still need the server's shell
  ([in-app-ops.md](in-app-ops.md), "The relay to system bridge (designed 2026-10-22, not built)").
- **A few controls still go through slash commands and their answers arrive in the chat**, not on
  this page: a new or deleted channel, a pin, and the device and friend codes.
- **`require_pq_signatures` is a dead setting**: the relay still
  stores it (`src/relay/handlers/server_settings_update.rs`), but nothing enforces it (the
  relay requires every chat signature since Inc5b, per cryptography.md) and no control edits it. A KISS
  candidate.
- **One very large file**: server_settings.rs still holds most parts; the newer ones each have their own file
  under `server_settings/`.

## 7. What is next

Written plans, all in [in-app-ops.md](in-app-ops.md): the relay to system bridge (restart,
fail2ban, secrets, nginx log retention), an in-app "restore on next restart" for backups, the onion
door's status, the homepage flavour picker, and moving the last slash-command controls (section 6) onto
the action registry (its "Build order").

### 7.1 A list of topics, one shown at a time (the operator, 2026-12-25; built that day but for Homes and the website)

The operator, of a picture of the Channels part: "Can we figure out some way to clean this up too? Maybe
alternating bluish colors so the individual ones stand out better? We really should figure out some way to make
the server settings page better in general though I'm not sure how. It feels a bit overwhelming at the moment.
Maybe it needs a table of contents panel on the left? Like the apps page?" And of the two drawings: "Not that I can
think of. Just gotta make it tech illiterate friendly is the main thing." That is the measure for every line.

1. **The list at the left, one topic at a time at the right**, drawn by the Apps page's own list
   (`widgets/contents_list.rs`) and "Find a setting" over it, the one Settings has (one search for both pages).
   In a narrow window the list is a menu on top. The parts stand in 23 topics: the first page and Security above the
   headings, 17 under six headings, and four folded away under a last one, "For experts", closed until somebody opens it or
   the search leads into it (26 under six until that evening; the Orchestrator: "26 entries is again a lot to look at, and
   'overwhelming' was the complaint").
2. **The topics are data**, `data/gui/server_settings.json` (its heading, its words, its icon, who sees it, the settings
   in it): both apps read it, the search finds a setting in a topic that is not open, and a test draws every topic for
   every role and fails when a part has no topic, stands in two, or is listed and not drawn. So nothing gets lost.
3. **Nobody sees a topic they may not use**: everybody has three, a moderator five more, an admin the rest, the
   owner the books. A heading with nothing under it for you is not drawn. The relay still decides. What
   only an admin has inside a part that moderators see too stands in the file as `for_admins`, so the search offers
   it to admins alone.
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
| (above them) | Security | admins | New (2.3.4): who may join, the protection against attacks, and a line and a button for everything else that keeps the server safe; the protection's limits (for experts) |
| You | You on this server | everybody | Connected server, identity, role, Profile, Notifications, Disconnect; another device of yours, a device you lost |
| You | Inviting people | everybody | The invite link; whether anybody may join, with the way to Security (admins); a code for one person (moderators); friend codes |
| You | Who runs this server | everybody | Who runs this server and its form; Ownership (the owner's handover and successor) |
| Talking | Channels | moderators | Channels and New channel (admins); Channel moderation (pin) |
| Talking | Reports | moderators | Reports; clearing them all (admins) |
| People | Members | moderators | The Members tab, Erase their data, and for whoever is picked what "User management" and the box for a name did |
| People | Roles | admins | Roles; Upload limits per role (for experts) |
| People | Muted and banned | moderators | Muted users; Banned users and Game world bans (admins) |
| The ship | Homes | admins | Homes on the ship; letting one home go |
| The ship | Waiting line | admins | Who may enter the shared world, and the line for it (its finer numbers for experts) |
| The ship | Rules of the game | admins | Gameplay rules; Shared world clock and Fleet supply (for experts) |
| The server | Name and welcome | admins | Server name; Server description |
| The server | What the server keeps | admins | Rooms' keep time; DM mailbox; Upload disk cap; the way to the Files page's Admin place; Organisation updates and Erased accounts (for experts) |
| Upkeep | Health | admins | System health; Alert channels as "Tell me when something is wrong"; Services as Helper programs (for experts) |
| Upkeep | Backups | admins | Backups; Continuous backup as the second copy, its numbers and other servers' backups for experts |
| Upkeep | Traffic | admins | Traffic this month |
| Upkeep | Books | the owner | The server's books |
| Upkeep | Goal and wishlist | the owner | What the Donate page says giving goes to: the monthly steps with their costs, and the wishlist (2027-01-01, `giving.rs`; [funding.md](funding.md)). On the website: the `giving.*` actions under Every admin action |
| For experts | Hidden and kept | admins | Held copies and their log |
| For experts | Linked servers | admins | Federation; linking by a key |
| For experts | Clean up | admins | Server maintenance |
| For experts | Every action | admins | Every admin action; Admin log; Admin map |

**Why who may join is not set under Inviting people:** it is a line of Security, and nothing is set in two places. Inviting
people says how it stands and has the button there.

**Still to come**: Homes in the same forms, with "Hold a home for somebody", once the new ship is in; then the website's
page in the same words, its boxes with their units.

**What the drawing did not have a place for** and has one now: a person's own part (You on this server, Inviting
people), Who runs this server, Hidden and kept, What the server keeps, Rules of the game and Clean up. **What the drawing had and the page has no part for**: Flood Day (the day people are invited).
Everything it needs stands under Homes, Waiting line and Security, so it becomes a job on the first page, "Get ready
for Flood Day", that walks through the three, once the new ship is in. "Hold a home for somebody" comes to the server with the new ship
(`homes.hold`).

## 8. Where to look

- `src/gui/pages/server_settings/contents.rs`: the page, its list, its search, one topic.
- `src/gui/pages/server_settings/topics.rs`, `data/gui/server_settings.json`: what is where, and for whom.
- `src/gui/pages/server_settings/settings_draft.rs`: the settings being edited, and each topic's Save.
- `src/gui/pages/server_settings/overview.rs`, `src/gui/widgets/press_tiles.rs`: the first page and its tiles.
- `src/gui/pages/server_settings/security.rs`, `flood.rs`, `src/gui/widgets/said_row.rs`: Security and its rows.
- `src/gui/pages/server_settings/channels.rs`: Channels.
- `src/gui/pages/server_settings/members.rs`, `roles.rs`, `joining.rs`, `kept_out.rs`, `cleanup.rs`: the people's parts.
- `src/gui/pages/server_settings/numbers.rs`, `doing.rs`, `src/gui/widgets/save_row.rs`, `ask_first.rs`, `experts.rs`:
  the pieces every topic is made of: numbers with their units, what a press came to, Save and Put back, the question
  before what can't be undone, the experts' part.
- `src/gui/pages/server_settings.rs`: the other parts: codes, limits, health, backups.
- `src/gui/pages/server_settings/admin_api.rs`, `all_actions.rs`, `alerts.rs`, `federation.rs`,
  `flood.rs`: the registry panels.
- `src/gui/pages/server_settings/continuous_backup.rs`: continuous backup.
- `src/gui/pages/server_settings/reports.rs`, `held.rs`, `owner.rs`, `operator.rs`: moderation,
  held copies, ownership, who runs it.
- `src/gui/pages/server_settings/admin_erase.rs`, `role_limits.rs`: member erase, upload limits.
- `src/gui/pages/game_admin.rs`: one home on the ship given back.
- `src/gui/pages/server_settings/books.rs`: the server's books; `web/pages/server-settings-books.js` on the website.
- `src/gui/ops_registry.rs`, `data/admin/ops_registry.json`: the Admin map.
- `src/relay/admin/`, `data/admin/actions.json`: the registry on the server.
- `web/pages/server-settings.html`, `server-settings-app.js`, `server-settings-console.js`, `backups-admin.js`:
  the website's page.

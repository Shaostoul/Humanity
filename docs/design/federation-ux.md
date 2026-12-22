# Federation UX: servers, the Commons, and how multi-server chat should feel

> Created 2026-08-14, the night the first two production servers federated
> (united-humanity.us <-> public.guide, BUG-071 repair) and the operator
> field-tested the client against a real multi-server world for the first
> time. Every confusion they hit is recorded here with its cause, because
> the design falls straight out of them. Decisions below were made jointly
> (operator taste calls, 2026-08-14).

**Checked against the code 2026-12-11:** the main room is #global (renamed from #general;
`MAIN_CHANNEL` in crates/humanity-protocol/src/chat_access.rs), and add-by-key checks for a
3,904-character Dilithium3 server key, not 64 hex.
**Checked against the code 2026-12-19:** a Commons room is made of my servers whose channel lists
bridge it, signed in at the moment or not (build order 7, BUG-553), in `src/gui/pages/chat/commons.rs`
`commons_carriers` (the build order below names chat.rs, where it lived before 2026-10-24).
**Checked against the code 2026-12-20 (BUG-570):** a Commons room's merged view is the active
carrier's lines and each parked carrier's from the active carrier's oldest line on, while the
active carrier has older posts to read (`commons_horizon` in `src/gui/pages/chat/commons.rs`,
applied in `src/gui/pages/chat/rows.rs` `in_conversation`), and it is read back through the active
carrier (`src/gui/pages/chat/room_history.rs`, READING BACK).
**Checked against the code 2026-12-21 (BUG-603, GitHub #84):** until the active carrier's first read
of the room has come, the view shows none of a parked carrier's lines and says it is loading
(`first_read_pending` in `src/gui/pages/chat/commons.rs`; the words in `rows.rs` `draw`).
**Checked against the code 2026-12-20 (BUG-580):** each server's history of a shared room serves the
copies of linked servers' posts with its own (`load_channel_page` in
`src/relay/storage/channels.rs`), bots' posts travel (`post_as_bot` in `src/relay/api.rs`), and a
link that comes up copies the room's earlier posts it lacks (`src/relay/handlers/federation_history.rs`).

## The mental model (canonical wording, reuse everywhere)

- A **server** is a place: its own channels, members, settings, operator.
- **Federation** is a bridge between the same room on two servers, opted
  into by BOTH operators (peer trust + per-channel toggle on each side).
- A **federated room** belongs to its mesh, not to any one server.

## Field-test findings (2026-08-14) and their causes

1. "united-humanity.us disappeared when I connected to public.guide."
   The client holds ONE live connection; switching disconnects the rest,
   and nothing says so.
2. "The channels seem universal across servers." Every server seeds
   default channels with the same names (#global, #announcements);
   same-named but independent rooms, with no per-server grouping cues.
3. "The servers inherit each other's settings." Server Settings silently
   edits whichever server is CURRENTLY connected; with switching itself
   invisible, it reads as one shared pane.
4. "The federation buttons don't do anything." The toggle marks a channel,
   but replication needs a peer relationship, and no UI anywhere showed
   peers, their status, or what a toggle was connected to. A control whose
   effect depends on an invisible precondition is a broken promise.
5. "Saved servers vanished on relaunch." chat_servers was runtime-only
   memory; nothing persisted it. FIXED v0.1125.0: AppConfig.saved_servers
   round-trips identity (name + url); connection state stays runtime.
6. "Host a node on this PC looks like a setting of whichever server is
   selected." It rendered at the bottom of every remote relay's page.
   FIXED v0.1125.0: permanent THIS PC rail entry with its own panel.

## Decisions (operator, 2026-08-14)

1. **Connected to all saved servers at once** (Discord-shaped). No more
   disappearing; the sidebar becomes per-server sections.
2. **A federated room renders ONCE, merged**, regardless of how many of
   your servers carry it, with a bridge badge listing carriers.
3. **One "Servers" concept everywhere**: the chat sidebar lists places you
   visit; the header page (rename from "Relays") manages the ones you run
   and administer, including a first-class Federation panel.

## The Commons (operator's insight, adopted)

A federated room does not belong exclusively to any server, so it does not
live under one in the sidebar. Structure:

```
DMs
Groups
COMMONS                        <- rooms bridged across >= 2 of YOUR servers
  # global         (bridge badge: carriers + live status on hover)
  # announcements
SERVERS
  united-humanity.us           <- each server: ONLY its local-only rooms
    # ops
  public.guide
  This PC (when hosting)
```

Rules:
- A room appears in the Commons when it is federated and at least two of
  the user's servers carry it; it then leaves the per-server
  lists (never duplicated). "Carry" is what each server's channel list last
  said, not whether its socket is up this moment (build order 7): a carrier
  that drops keeps the room in the Commons, its dot goes, and lines go by
  another.
- Federated on only ONE of your servers: stays under that server with a
  small bridge badge (bridged somewhere, but you have one door).
- **A Commons room says what it is about** (BUG-565, 2026-12-19). Its
  header holds the room's name, then the description its carriers' lists
  hold, cut short with an ellipsis, and at its end the servers that carry
  it ("Commons: united-humanity.us + public.guide"). Each server keeps its
  own description of a room it carries, so two may word it differently:
  the one shown is the active server's, else the first other carrier's that
  has one (`commons_description`, `src/gui/pages/chat/commons.rs`). On a
  phone the line under the room's name is the description (the carriers
  when no list describes the room), and About this room holds the
  description under Description and the carriers under Server. Until
  then a Commons room's header named only its carriers, and as every room
  the operator had open was a Commons room, no description showed anywhere.
  The website has no Commons view yet: each of its rooms is one server's,
  and its header shows that server's description.
- **Send routing = resilience made visible**: a Commons message is sent
  via any healthy carrying server; if one carrier dies mid-conversation,
  the next message routes through another. The room outlives any single
  server, which is the entire point of federation expressed at the level
  where users live.
- **One list in time order, read back through the active carrier** (BUG-570,
  2026-12-20). Each carrier holds a different depth of the room: the server
  the app is on holds its newest page and whatever was read back (scrolling
  to the top reads the page before, BUG-552), a parked carrier its newest
  fifty lines (`engine/bg_connections.rs`). The merged view shows the active
  carrier's lines and each parked carrier's from the active carrier's oldest
  line on, while the active carrier has older posts to read; a parked line
  older than that waits until reading back reaches its time, and then comes
  in at its place, above the reader, whose place is kept. When the active
  carrier has nothing older (its first post is shown), never says what is
  older, or is no carrier of the room, every parked line shows. Before, a
  parked carrier's older lines stood at the top above a gap of everything
  not read yet: the operator's #announcements showed public.guide's fifty
  Watchdog posts of 2026-11-04/05 at its top, united-humanity.us's changelog
  below them out of sight when the list was drawn at its top, and each page
  read back went in below that block, not above ("it keeps clearing").
- **Opened, a Commons room waits for the active carrier's first read** (BUG-603,
  GitHub #84, 2026-12-21). Until the server the app is on has answered its
  read of the room (three requests in a row, about a second), the view shows
  none of a parked carrier's lines and says it is loading. Before, there was
  no horizon until that answer, so the view was the parked carrier's kept
  lines alone, which may be old ones, then swapped for the newest page: the
  operator, opening Commons #global, "it starts with old messages seen here,
  then after a second or so it switches to the current but, flickers a bunch
  as it is doing so." A read that fails, or a server the app is on that is not
  connected, is not waited for: the parked carriers' lines show, so a room
  never stands empty because one of its servers did not answer.
- **A room's history holds every linked server's posts** (BUG-580,
  2026-12-20). Each server's history of a shared room serves the copies of
  its linked servers' posts with its own, a bot's post (Deploy Bot's release
  notes, the GitHub webhook's pushes) travels as a member's does, and a link
  that comes up copies the room's earlier posts it lacks
  (docs/design/federation-activation.md, "Filling in a shared room's
  history"). So the server the app is on reads back the whole room, every
  carrier's posts, to its first: the operator asked for public.guide's
  #announcements to "contain the full list of the HumanityOS updates as well
  like united-humanity", and it does once both run this version. A copy a
  server's moderators removed is never copied back. A room's pages go by the
  posts' time, so the copies read back where they were said.
- Dedup by (origin_server, sender, timestamp), the existing federated
  dedup key.
- KNOWN LIMIT (accepted for the operator-curated era): rooms are matched
  across the mesh BY NAME. Two unrelated meshes both federating a
  "#global" would collide if a user joined both. Real cross-mesh channel
  identity belongs to the signed-object space_id system; revisit when
  strangers can federate.

## Discovery, not auto-add (operator question answered, 2026-08-14)

The operator asked: should federated servers CHAIN into every user's list
automatically ("if Target.com joins, everyone's list grows"), since making
each user hand-add servers feels like a Discord server list when the
federation is meant to be a nexus?

Position adopted: **the nexus is delivered by the Commons, not by the
server list.** A federated room reaches you through ANY one door: connect
to a single server and every room it bridges is already in your Commons.
Users never need their server list to grow to get the mesh's content.
What auto-adding servers would actually do at scale:

- turn one operator's peering decision into every user's sidebar noise
  (fifty corporate servers materializing unasked is the exact pattern this
  project exists to oppose);
- conflate operator-to-operator trust with user choice;
- cost a live connection per listed server under the multi-connection
  model (a socket per row does not survive a 50-server mesh);
- hand any peer that reaches tier 2 anywhere a free advertising slot in
  every client.

What users DO need is **discoverability**: a Federation Directory. The
data already exists (GET /api/federation/servers); the app renders each
connected server's peer graph as a browsable directory: "united-humanity
.us federates with: public.guide, ..." with one-click "Add to my list",
including the extended graph ("via public.guide: ...") for depth. Autoyou
DISCOVER, you CHOOSE to join. Plus an opt-in per-user setting, default
OFF: "automatically follow my home server's federation" for people who
genuinely want the growing list.

Server-side trust stays **non-transitive** on purpose: A trusting B and B
trusting C does not make A trust C. Every operator picks their own peers;
one compromised hub cannot chain into everything. The directory shows the
graph; it never walks it for you.

## Build order

1. DONE v0.1125.0: saved-server persistence; THIS PC rail entry; the
   add-by-key pairing path (v0.1124.0) and the Federation config section
   opener already on the Relays page.
2. DONE v0.1128.0: **Multi-connection foundation**, as the hybrid the
   state survey recommended: the legacy active fields stay the ACTIVE
   connection (zero churn on the router and UI); `ServerConnection`
   parks every other server WITH its live socket; switching = park +
   unpark, not teardown; `engine/bg_connections.rs` dials all saved
   servers, answers their identify challenges, stores their traffic,
   marks unread, and redials with backoff. Sidebar rows show live
   link + unread dots.
3. DONE v0.1129.0: **Sidebar Commons**: bridged rooms (federated flag +
   carried by 2 or more of my servers, matched by name) render once in
   a COMMONS section with the both-ways badge and carrier count; they
   leave the per-server lists; background servers list their remaining
   channels, clickable (switch + open). The center view MERGES every
   carrier's copy of a Commons room: native lines beat federated
   echoes on (timestamp, content); federated copies collapse on
   (origin, timestamp, content). Still to do from the sidebar spec:
   the server settings header naming its server loudly.
4. DONE v0.1129.0/v0.1130.0: **Send routing + failover** for Commons
   rooms: a room the active server does not carry sends through a
   background carrier (never onto the active relay, which would fork a
   local unbridged room). Failover is inherent in the routing: carrier
   choice re-evaluates on EVERY send against live link state, and an
   offline active server automatically fails over to a healthy carrier.
   Per-connection link state + message counters live in the F3 overlay.
5. DONE v0.1130.0: **Servers admin**: nav renamed Relays -> Servers;
   Federation panel has peer list with status + trust tiers + remove,
   add-by-URL, and ADD BY KEY (NAT pairing, validated as a 3,904-character lowercase hex Dilithium3 server key, `SERVER_KEY_HEX_LEN` in src/relay/handlers/federation.rs, where this line first said 64-hex; + Pair
   button); the channel editor's Federated toggle names its live bridge
   peers ("Federated channels here bridge with: ...") or says there are
   no peers yet; the Server Settings header names its server loudly
   ("Server: <name>" + URL). Remaining niceties for later: per-channel
   per-peer bridge scoping, and a merged per-server admin panel layout.
6. DONE 2026-10-24: **A Commons room merges only servers that are linked.** Found on the
   operator's own app: his "Super Secret Invite Only Server" (a node on this PC,
   `http://127.0.0.1:3210`) marks its #general federated, so the desktop listed it as a third
   carrier of the public #general beside united-humanity.us and public.guide, though it is linked
   to neither. Matching by name alone (the KNOWN LIMIT above) merged two separate rooms into one
   view, and a message typed there could be sent through the private server. The rule, the same
   everywhere the app decides it (one function, `chat.rs` `commons_carriers`):
   - Two of my servers are LINKED when either one's federation list (GET /api/federation/servers,
     fetched by the app when it signs in to that server, kept per server address) names the
     other. Listed counts, whatever its momentary status (online, offline, unreachable): the
     status is reachability, the listing is the operator's decision to bridge.
   - A room's carriers are my connected servers that mark it federated. The Commons room is the
     group of carriers joined by links (a connected component) that holds the active server, or
     else the largest; it needs two or more. A carrier outside that group keeps the room in its
     own server list, with the bridge badge, as a room federated on one of my servers.
   - A server whose list has not arrived (or failed) is linked to nobody: safe by default, so
     the worst a slow fetch does is keep a room under its server for a moment.
   - The sidebar, the per-server lists' hiding, the merged view, the composer's hint and limit,
     read-only, and send routing all take the carriers from that one function, so they cannot
     disagree about which servers a Commons room is.
   Later rungs: per-channel per-peer bridge scoping (a room bridged with only some peers), and
   the extended graph for the Federation Directory, which reads the same lists.
7. DONE 2026-12-19 (BUG-553): **A Commons room outlives one carrier's socket, and a view of a room
   bridged no more is left.** Found in the operator's chat box: #fire-disciples, open as a Commons
   room, showed "No messages here yet" over a message box saying "#fire-disciples: no connected
   server carries this room". Two faults. The group was counted by who was signed in, so with two
   carriers the room stopped being a Commons room whenever either socket dropped or a switched-to
   server was signing in: it jumped to the other server's own list and the open view had no route,
   though the other server carried it (the failover promised above never happened with two). And
   a Commons view whose room stopped being bridged (he had deleted #fire-disciples on
   united-humanity.us, then on public.guide) stayed open with no carrier, as nothing ever left it.
   - A room's carriers are my servers whose channel list marks it federated (the list each last
     sent: a dropped socket leaves it as it was), grouped by links as in 6. A server with no list
     yet (not signed in this run) carries nothing. Who is signed in now decides only the dots, the
     count shown beside the room is how many servers bridge it, and the send goes by a carrier
     whose socket is up (`commons_route`).
   - Every frame, a Commons view whose room fewer than two of my servers bridge is left
     (`leave_if_unbridged`, called from engine/bg_connections.rs): for the same room on the active
     server when it lists it, else #global, else its first room, as a deleted room's reader lands
     in #global. The room, where it still exists, is in its server's own list. The Chat page and
     the chat box draw the same conversation, so both are covered.

## Related

- docs/BUGS.md BUG-071 (the seven-defect federation repair)
- docs/admin/site-resilience.md (why federation is the anti-single-point
  strategy; Cloudflare declined)
- tests/federation_two_relays.rs (the definition of federation working)

## Earlier documents this replaces

Deleted 2026-12-19 in the docs condense pass (CLAUDE.md, Keep It Stupid Simple); each can still be
read from git at the commit named, for example `git show 1e9c3e1c5:docs/network/unified_comms_sidebar_plan.md`.

- `network/unified_comms_sidebar_plan.md` (at 1e9c3e1c5): the first plan for a left and right collapsible chat sidebar; the chat page today is described in [chat-layout.md](chat-layout.md).

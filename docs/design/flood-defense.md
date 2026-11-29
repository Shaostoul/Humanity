# Flood defense: doors by role, room kept for known members, and a puzzle under attack

**Status: built 2026-11-27, revised 2026-11-28 after three rounds of a critic's review (all four
layers, both apps, Server Settings in both).** The operator, 2026-11-22, asked whether different doors by role would
stop a flood, and approved the answer: "Sounds like a worthwhile addition. Small addition, big
impact." This document is the whole plan; the code follows it rung for rung. The puzzle's
algorithm was chosen by the comparison in
[`docs/reference/research/2026-11-27-proof-of-work/`](../reference/research/2026-11-27-proof-of-work/README.md).
Section 13 lists what the review found and how each was fixed.

## 1. What it protects, in one paragraph

A relay has three things a flood can use up: **connection slots** (`max_connections`, 500 by
default), **sign-in work** (each sign-in costs a Dilithium3 signature check, 214 microseconds
measured, about four hundred times a puzzle check, and up to two database reads), and **what a
signed-in person may send** (until this, nothing limited how fast a signed-in socket sent anything
but chat lines). The defense keeps a flood of strangers from using up any of the three for the
people a server already knows, without locking out a newcomer who shares an address with a bad
neighbour.

## 2. The four layers

1. **Before sign-in: a small allowance per address.** Everyone at one address shares it (30
   sign-in attempts a minute, the number the relay has used since v0.279; 8 sockets opening at
   once from one address, past which the address's own oldest socket still signing in is closed to
   make room). EVERY sign-in claim is charged to it, including the claim of a known member's key: a
   claim proves nothing, and members' keys are on every member list. A flood from one address can
   only use up this part. Nothing here refuses a person's socket or sign-in for its address, because
   an address can be many people (section 5): past each limit there is a puzzle or a closed oldest
   socket, never a locked door. (A bot answers no puzzle, so a bot past the allowance is refused.)
2. **After the proof: an allowance by role, counted by key.** Sign-ins a minute and messages a
   minute, by tier (section 3), counted against the person's key, never their address, and only
   once their signature has verified. A known member's verified sign-in gives its address the
   token back, so a member never spends the allowance its neighbours share, and a stranger
   flooding sign-ins from the same address (a school, a phone network, a Tor exit) cannot use up a
   moderator's allowance: a failed proof never costs the key anything.
3. **Room kept for known members.** Newcomers and sockets that have not signed in yet hold at most
   the open share (80% by default). Signed-in sockets (newcomers and known members) and the open
   share's sockets still signing in hold at most `max_connections`; the rest is kept for known
   members. Two rules make that hold against a flood from any number of addresses:
   - **Nothing is refused for capacity before the defense decides.** When the open share is full
     (or its sockets and every signed-in person together reach `max_connections`), a new socket
     may still open into a small **proving pool** (a twentieth of `max_connections`, at least 4,
     never more than the room kept: 25 by default), an overdraft past `max_connections`, and has
     10 seconds to prove a known key (60 once it is asked a puzzle). When the pool is full its
     OLDEST socket is closed to make room, whoever holds it. An address may hold two sockets there
     at once; past that, its own oldest there is closed instead. A mark on the address (section 4)
     is no bar: it adds a puzzle at the claim. A newcomer's claim in the pool is told there is no
     room for newcomers.
   - **A known member's verified sign-in at capacity closes the oldest socket that has not signed
     in**, never the other way round. Only when every place is a signed-in person's is a known
     member told the server is full.

   A socket closed to make room is closed without a word, and cannot sign in afterwards even if its
   proof was already being checked. So a socket that never signs in can never take a known member's
   place. In all the relay holds at most `max_connections` sockets plus the proving pool (25 by
   default), the owner's door (32) and its peer relays (a backstop refuses new sockets past that plus
  half `max_connections` again, section 3), and the relay's systemd unit allows it 65,536
   open files for them and its database (`LimitNOFILE`, scripts/systemd-dropins/
   humanity-relay-open-files.conf; systemd's default of 1,024 would refuse sockets first). With no
   room kept (0%) there is no pool, and a socket past a full open share is told the server is full.
   The owner's own door is never refused for capacity at all (section 2's last paragraph).
4. **Under attack, a puzzle for newcomers.** When the server is under heavy load, a newcomer's
   sign-in challenge carries a small puzzle: their device spends about a second on it at most (a
   desktop about a tenth of that), a flood spends that much per try. A known member's claim is not
   asked while its address is in good standing (allowance left, not under watch). The relay checks
   the answer (0.5 to 0.8 microseconds) before the signature (214 microseconds), so a flood of
   wrong answers costs the relay next to nothing. The puzzle is also **the way in for anyone behind
   a busy shared address**: when the address's allowance is spent, an attempt is not refused; it is
   asked for a puzzle instead, a little harder each time the address's attempts double.

The owner's own door (127.0.0.1 at port+1, signed requests v2, `audience::door_key`) keeps its own
counts under the door's keys, is never refused for capacity (at most 32 of its sockets at once), and
the owner's allowance is no limit, always: no admin can throttle the owner.

## 3. The numbers (defaults; the settable ones are set in Server Settings, section 7)

**Tiers.** A person's tier comes from their role here and, for people with no role, the age of
their account here. It is looked up from the CLAIMED key at the gate, but nothing is granted for it
until the signature verifies.

| Tier | Who | Known? |
|---|---|---|
| new | no role (or Unverified, or a custom role below Verified's trust), account here younger than 30 days; and a bot until its secret checks out | no |
| member | the same, with an account here at least 30 days old | yes |
| verified | Verified or Donor (or a custom role at their trust) | yes |
| mod | Moderator (and a custom role at a moderator's trust or above: never higher) | yes |
| admin | Admin, and a bot once it has signed in with the server's bot secret | yes |
| owner | the server's owner | yes |

The **member** tier is this design's one addition to the five roles the operator named: most real
people on a server are never verified, and without it every long-standing regular would be treated
as a stranger under attack. An attacker cannot make a 30-day-old account during an attack, and
making many in advance runs into the new-account cap per address an hour (sign_ups.rs). Setting
"An account counts as known after (days)" to 0 turns the tier off (roles only).

**Allowances by tier** (0 means no limit):

| Tier | Sign-ins a minute | Messages a minute |
|---|---|---|
| new | 10 | 1,800 |
| member | 20 | 3,600 |
| verified | 20 | 3,600 |
| mod | 30 | 6,000 |
| admin | 60 | 12,000 |
| owner | no limit, always (not settable) | no limit, always (not settable) |

Each allowance is a bucket that refills at its rate: sign-ins hold a full minute's worth at once,
messages a tenth of a minute's worth (at least 60). 1,800 messages a minute is 30 a second: twice
what the game sends while walking (positions at 15 a second, `net/sync.rs SEND_INTERVAL_S`) with
room for chat, calls and the rest. A message over the allowance is dropped and the sender is told,
once per wait, how long to wait; the socket stays open. The chat send limiter (handlers/chat_rate.rs,
Fibonacci per sender) still applies to chat lines on top of this.

**Per address, before sign-in** (none of these turns a person away; section 5 says why):

| | Default | Set in Server Settings |
|---|---|---|
| Sign-in attempts a minute, every claim (a bucket of 30 that refills at 30 a minute); past it, a puzzle | 30 | yes |
| Sockets opening at once (not signed in yet); past it, the address's own oldest is closed to make room | 8 | yes |
| Of those, in the proving pool at once; past it, the address's own oldest there is closed | 2 | no |
| Sign-in attempts on one socket before it is closed | 5 | no |

**Time a socket has to sign in** (fixed): 30 seconds; 10 in the proving pool; 5 for a socket that
opened while its address already had 8 opening (it closed the oldest of them, so it is given only a
member's round trip); and, once a challenge carries a puzzle, at least the puzzle's 60 seconds from
that challenge, wherever the socket is, but never past 90 seconds from its opening (asking for a
fresh puzzle just before each deadline once kept a socket some 300 seconds). A first puzzle within
the usual 30 seconds always gets its whole 60.

**Before sign-in, every reply and close has a 3-second limit** (fixed). A socket closed to make room
leaves every count at once, so its task must really end: one stuck sending to a reader that never
reads would otherwise keep its socket, its buffers and its file handle for ever, uncounted. An
answer sent with no challenge waiting counts as one of the socket's 5 sign-in attempts. And a
backstop counts every socket the relay holds, those still closing included: past the counted ceiling
(`max_connections`, the proving pool, the owner's door's 32) plus half of `max_connections` again
(807 with the defaults), a new socket is told "This server is full right now"; the owner's door
never is.

**The room kept:** 20% of `max_connections` (100 of the default 500), from 0% to 90%. **The
proving pool:** a twentieth of `max_connections`, at least 4, at most the room kept (25 of 500); 0
when no room is kept.

**The attack state.** On automatically (the "Auto" setting) when either
- sign-in claims in the last minute reach **300** (5 a second; every claim counts, whoever's key it
  names), or
- the open share is 90% full;

and off again once neither has been true for **5 minutes**. "On" forces it on (a server an admin
knows is being targeted). "Off" stops the attack state from asking anyone, but the puzzle is still
asked where it replaces a refusal: of an address that used up its own allowance, and of a known
key's claim from an address under watch.

**The puzzle's difficulty.** Eight parts; each part needs **12 leading zero bits** at the first
level by default (32,768 tries in all: about 10 ms in a desktop browser), **one more bit each time
the claim rate doubles** past the threshold (600 a minute: 13; 1,200: 14; ...), one more when the
open share is 90% full, and never more than **16 bits** (524,288 tries: 0.09 to 0.16 s in a desktop
browser, 30 to 42 ms in the desktop app, about 1 to 1.6 s on a low-end phone's browser, by the
assumption in the research scan). An admin may set the first level and the largest anywhere from 1
to 16 bits; nobody can raise the cap of 16 bits in 8 parts, which is one constant both the relay
and the apps read (`humanity_protocol::puzzle::CAP_BITS` and `CAP_PARTS`; the website's twin is
held equal by a test). An app refuses a puzzle past the cap, and every solver gives up after 64
times a part's average tries and after 60 seconds, so a hostile server can never keep a device
busy. For a spent address allowance: the first level plus one bit per doubling of the address's
attempts past its allowance, the same cap. The answer must come within **60 seconds** of the
challenge.

## 4. What is per address and what is per key

| | Counted by |
|---|---|
| Sockets opening, sockets in the proving pool | address (past either limit, the address's own oldest is closed to make room) |
| Sign-in claims, every one, before the proof | address (a known member's verified sign-in gives its token back) |
| A failed signature for a known member's key (a signature that does not match; a right signature sent by the wrong door is the key's own holder, misdirected, and counts for nothing; a wrong bot secret is a newcomer's failure) | the address (under watch for 10 minutes) and the key (under watch after 3 in 10 minutes) |
| A known member's verified sign-ins | key |
| Messages after sign-in, everyone | key (shared by that person's sockets) |
| The attack state, the open share, the room kept, the proving pool | the whole server |

An address is an IPv4 address or an IPv6 /64, decided by the edge from the connection itself
(client_addr.rs: a header is believed only from a trusted proxy), the same reading every other
per-address limit uses. A key is checked for its shape (a full Dilithium3 key in lowercase hex, or
a bot's name of at most 64 characters) before anything at all is kept for it, and the tables keep a
16-byte BLAKE3 digest of it, never the text sent.

**An address under watch**: every known key's claim from it is asked for the puzzle, so a bad
neighbour pretending to be a moderator costs the real moderator at that address a second of
puzzle, never a lockout. That is all a mark does: it never refuses a socket or a sign-in, the
proving pool included, and the member's verified signature then signs them in (anyone can mark a
shared address with one failed signature for a member's public key). Only a failed signature marks;
a socket that runs out its time marks nothing. **A key under watch** (three failed signatures in 10
minutes): claims of it are asked for the puzzle from any address. Failures are recorded only for
keys that are members here, so that table cannot be grown by inventing keys.

## 5. Tor and shared addresses

Many people can share one address: a household, a school, a phone network's carrier-grade NAT,
every Tor user leaving through the same exit, and every visitor to the server's own onion address.
Every per-address limit counts that address as one person, so each one here slows a shared address
and never locks its members out (the lesson of the review's third round: a per-address limit needs
scaling, a member override, or its promise taken out of this document):

- **Sign-in attempts (30 a minute).** A known member's verified sign-in gives its address the token
  back (section 4), and anyone at that address, once the allowance is spent, is asked for a puzzle
  instead of being refused. The puzzle gets harder as the address's attempts double, so the bad
  neighbour's flood costs them more and more while a person's single sign-in costs about a second.
- **Sockets opening at once (8), and in the proving pool (2).** Past either, the address's OWN oldest
  socket still signing in is closed to make room, without a word, and a socket that opened while its
  address was busy has 5 seconds to sign in (a puzzle's 60 once one is asked). Nothing is refused
  for its address. A member behind a busy shared address gets in unless 8 newer sockets arrive from
  that address during its one round trip. So merely HOLDING sockets locks nobody out any more (it
  did: one Tor client holding 8 silent sockets shut out every onion visitor, members included);
  keeping a member out takes opening 8 new sockets within each member's round trip, for as long as
  it is kept up. And that can be kept up. The edge lets an ordinary address open 60 sockets at once
  and 2 a second after that (ip_limit.rs, the Socket class), and at 2 a second, 8 new sockets close
  any socket from that address within about 4 seconds. A member's sign-in usually takes less, but
  a bad neighbour can make it take more: by spending the address's 30 sign-ins a minute, or by
  failing one member's signature to mark the address, it gets every member there asked for a
  puzzle. And a socket closed without a word is still visible to the one it is taken from: when one
  of the bad neighbour's own sockets is closed at a moment it opened none itself, someone else at
  the address has just opened one. So **one bad neighbour at an ordinary shared address can keep a member there
  out, for as long as it keeps at it.** What bounds it: it needs 8 sockets opening at that address
  the whole time, and the open share holds about 50 such busy addresses at once (400 places, 8
  each), so it can target about 50 shared addresses at a time, never a server's members as a whole,
  and members at any other address are untouched. The remedies are later rungs (section 11): an
  address per circuit for the onion service (below), and an answer per member for an ordinary
  shared address, so that a member's proven key, not its address, keeps its place.
- **A mark** (someone failed a known key's signature from there): members there are asked for the
  puzzle, never refused, and their verified signature signs them in.
- **Bots** answer no puzzle, so a bot past its address's sign-in allowance is refused, as before
  this design (a bot's address is its operator's own server).

**The onion service today: every onion visitor is one address.** Tor reaches the relay over
loopback (`scripts/tor-onion-setup.sh`: `HiddenServicePort 80 127.0.0.1:$PORT`) and says nothing of
the visitor, so the relay counts every onion visitor as one address in every limit above. Holding
sockets there no longer locks anyone out, and a spent allowance or a mark there costs a member a
puzzle, never a refusal. What is still open: the edge counts that address as a trusted proxy's own
and gives it ten times an address's socket allowance (600 at once, 20 a second), so someone who
keeps opening sockets through the onion at that rate can close each onion member's socket before
its sign-in finishes (8 newer sockets come within half a second, and a sign-in over Tor takes longer
than that), for as long as they keep it up. The next rung below is what ends that: with an address
per circuit, a socket can only close sockets of its own circuit. Visitors by the server's ordinary
address are not affected either way.

**The next rung, not built yet: an address per Tor circuit.** Tor's manual (tor(1), Debian trixie's
0.4.9.15 package, read 2026-11-28 at https://manpages.debian.org/trixie/tor/tor.1.en.html; the
site's robots.txt answers 404, which allows reading) describes `HiddenServiceExportCircuitID
haproxy`:

> The onion service will use the given protocol to expose the global circuit identifier of each
> inbound client circuit.

Tor then writes one PROXY protocol version 1 line before each connection's own bytes, its example
being `PROXY TCP6 fc00:dead:beef:4dad::ffff:ffff ::1 65535 42\r\n`, and "We encode the "global
circuit identifier" as the last 32-bits of the first IPv6 address." Using it takes three pieces:
(1) that torrc line beside `HiddenServicePort`; (2) something that reads the line before the relay's
web server does: an onion listener of the relay's own, or nginx in front with its PROXY protocol
support handing the address on in the header the relay already believes from a trusted proxy;
(3) client_addr.rs counting the range fc00:dead:beef:4dad::/64 by the whole address (today an IPv6
address counts as its /64, which would merge every circuit back into one). One caution for when it
is built: a circuit is cheap to make, so one Tor client could then look like many addresses; the
per-address limits would bound each circuit, and the room kept and the per-key allowances (which
never look at addresses) would still hold. `docs/admin/tor-onion-service.md` carries the same plan.

## 6. What an attacker can still do

Honestly, and so nobody mistakes this for more than it is:

- **A graphics card solves the puzzle far faster than a phone.** At 16 bits a GPU spends
  microseconds per answer. The puzzle only buys a newcomer's place in line; a flood that solves it
  still fills only the open share, and the room kept still holds for known members.
- **A flood from many addresses can fill the open share**, so newcomers may be told "This server has
  no room for newcomers right now" during a large attack. Known members still get in. That is the
  promise; a server that wants to stay open to newcomers through a large attack needs more
  capacity or an outer defense (nginx `limit_req` and fail2ban on the deployed servers, an upstream
  DDoS service), which this does not replace.
- **Keep members out by holding the open share and churning the proving pool.** It takes two
  things at once. First the open share held full: with the defaults, 400 sockets that never sign
  in, at most 8 from any one address (a ninth closes the address's own oldest), so about 50
  addresses, each reconnecting as its 30 seconds run out. Then the proving pool turned over faster
  than a member can sign in: a member's socket waits there for its one round trip and is closed if
  25 newer pool sockets arrive in that time. A socket closed to make room hears no word, but its
  owner sees it close, so an attacker can react at once. A new pool socket closes the pool's oldest
  only when its own address holds fewer than two there (past two it closes its own), so the pool's
  25 places are turned over by about 13 addresses opening at the edge's steady 2 sockets a second
  each, enough for a member whose round trip is about a second, and more for a faster one. Some 63
  addresses in all, then, can keep members out while they keep it up; a member's app keeps trying.
  The earlier figure here, about 750 addresses, held only while each address could start just two
  pool sockets a minute, and that limit refused shared addresses, so it was dropped (the review's
  third round). Against an attacker of that size the remedies are a larger `max_connections` or a
  larger share kept (the pool is a twentieth of `max_connections`, up to the room kept, and grows
  with both) or an outer defense.
- **Keep the members behind one shared address out**, for as long as it is kept up (section 5): at
  an ordinary shared address one bad neighbour opening 2 sockets a second (and asking its members
  for a puzzle by spending the address's allowance or marking it), through the onion address 20 a
  second, since every onion visitor is one address until the next rung gives each circuit its own.
  About 50 shared addresses can be held so at once (the open share); members anywhere else are
  untouched.
- **HTTP routes stay per address** (ip_limit.rs): a known member behind a flooded shared address can
  still be asked to wait on an HTTP read. The socket, where chat and the game live, is covered by
  key. Counting signed HTTP requests by key is a later rung (section 11).
- **Learn whether a key is a known member here**: under attack a known key's claim is spared the
  puzzle, and a failed signature for a known key puts its address under watch. Roles are shown on
  every member list anyway; an account's age is the only thing this adds, and only as "30 days or
  more".
- **Network-level floods** (SYN floods, bandwidth) never reach this code.

## 7. Server Settings (GUI-first, both apps)

Every number in section 3 and the attack switch are set by an admin or the owner in Server Settings
> ADMIN > Flood defense (native) and on the website's admin page (the same panel), with each word
from `data/i18n/en.json` (`flood.*`) and a hint on every control. Both run four actions of the
server's action registry (`data/admin/actions.json`), so an AI or a script can run them too:

| Action | Danger | What it does |
|---|---|---|
| `flood.status` | read | The settings in force and what the server sees now: the attack state and why, the puzzle's size, the open share, the room kept and the proving pool in use, sockets opening, puzzles asked and answered, sockets closed to make room, refusals |
| `flood.attack` | safe | The attack switch: auto, on, off |
| `flood.limits` | safe | The share kept, the per-address numbers, the account age that counts as known, the attack threshold, the puzzle's first and largest size (1 to 16 bits) |
| `flood.allowance` | safe | One tier's sign-ins a minute and messages a minute (new, member, verified, mod or admin; the owner's is no limit and has no setting) |

The settings live in the relay's database (`server_state`, key `flood_defense`, JSON), are kept
in range when saved, and take effect at once. With nothing set, the defaults above apply.

## 8. What a person sees

Someone asked for the puzzle sees, in place of the usual "connecting" line:

> This server is under heavy load. Your device is doing a short calculation to show it is a
> person's device. About N seconds.

with a progress bar and a **Cancel** button (which closes the connection; trying again later is
always possible). N is measured on the device itself: the website times its own solver for 40 ms
first; the app knows its own speed. The website solves in a Web Worker (`web/shared/puzzle-worker.js`)
and the desktop and phone app on a thread of their own (`src/net/puzzle_solve.rs`), so nothing
freezes; a background connection solves quietly, within the same 60-second limit. Refusals say what
happened in words: "This server has no room for newcomers right now. Known members can still sign
in. Try again in a few minutes." (only a newcomer hears it, so the second sentence is true for
everyone who does), "This server is full right now. Try again in a few minutes." (every place is a
signed-in person's, or the server keeps no room and its open share is full), and "Too many sign-ins
for this account. Try again in N seconds."; the owner's own door at its 32 sockets says "Too many
connections are opening from your address. Try again in a moment." A socket closed to make room is
closed without a word (words told an attacker the moment someone got in), and its app connects
again as after any closed connection. The website's chat waits three minutes after "no room for
newcomers" and a minute after "full" before connecting again.

## 9. Cost on the relay, measured

| Step | Cost |
|---|---|
| A socket opening (the slot table: one lock, counters; when its address is busy or the pool is full, one pass over the sockets still signing in, at most `max_connections` plus the pool, to find the oldest) | microseconds |
| A sign-in's tier (up to two indexed database reads: role, account age), after the key's shape is checked | tens of microseconds (the same reads chat already does) |
| Checking a puzzle answer, eight parts | 0.49 to 0.77 us good, 0.08 us wrong (release, `puzzle_tests.rs`) |
| What it stands in front of: one Dilithium3 check | 214 us (measured beside it, the same test) |
| A signed-in message's allowance | one lock and a bucket, well under a microsecond |
| Memory | per table, at most 50,000 entries of a few dozen bytes (addresses as short text, keys as 16-byte digests): a few MB in all; each table sweeps its own quiet entries, and when still full new addresses share one stricter entry, as ip_limit.rs does |

## 10. What it replaces, and what stays

- **Replaced:** `RelayState::identify_rate` (the sliding 60-second list per address, 30 attempts);
  its allowance lives on as layer 1, a bucket of the same size, with the puzzle beyond it instead of
  a refusal. **Replaced too:** the plain `connection_count >= max_connections` refusal at the top of
  `handle_connection`, which refused members and the owner's door whenever unsigned sockets filled
  the server; the count stays for the stats.
- **Kept as is:** the HTTP edge (ip_limit.rs, per address, every route), the new-account cap per
  address an hour (sign_ups.rs), the chat send limiter, the DM limiter, the owner's door,
  `max_connections` in `data/server-config.json`.
- **The older per-message stamp design** (it was `docs/reference/proof_of_work_stamps.md`, a puzzle on
  every post, never built): **removed**. A stamp per message makes every honest person pay for
  every line, all the time, to slow a spammer that the per-key allowance and the chat limiter
  already slow for free. The puzzle at sign-in, asked only under load, does the useful part of it.
  Keep It Stupid Simple: one puzzle, one place.

## 11. Rungs, and what comes later

Built: the rule (crates/humanity-protocol/src/puzzle.rs, web/shared/puzzle.js), the relay's slot
table, allowances, attack state and puzzle (src/relay/flood.rs), the clients' solving and notice
(web chat, the shared web pages' sign-in, the desktop and phone app), Server Settings in both apps.

Later, when needed:
- An answer per member at a shared address (section 5): today one bad neighbour at an ordinary
  shared address can keep a member there out while it keeps at it. A way for a member's proven key
  to keep its place (for instance a short-lived pass from this relay, given at a sign-in, that keeps
  a socket presenting it out of its address's opening count) would end that. Not designed yet.
- An address per Tor circuit for the onion service (section 5).
- Signed HTTP requests counted by key as well as address (section 6).
- A real measurement on a low-end phone, to confirm or lower the 16-bit cap.
- If GPU floods are ever seen: HashWX (the successor Equi-X's author names), after asking whether the
  site may allow WebAssembly (the research scan).

## 12. Tests (each seen red first; the evidence is in each test's comment)

- `src/relay/flood_tests.rs`:
  - a flood from fourteen addresses (the open share held silently, the proving pool churned) cannot
    take a known member's place: five members sign in, the pool's two oldest and one silent socket
    are closed to make room without a word, and a newcomer is told there is no room;
  - shared addresses (the third round): a member signs in from an address (standing in for the
    onion service) holding 8 silent sockets, closing only that address's oldest, without a word; a
    busy address is never refused and its new socket has 5 seconds; the pool's two per address close
    the address's own oldest there, with no limit a minute on starting; a marked address's member
    gets in, with a puzzle, while the open share is full; with no room kept a full server says it
    is full;
  - eviction by age, in the pool and for a member past the room kept; a socket closed to make room
    cannot sign in, a peer relay's neither; a puzzle in the proving pool gets its 60 seconds; a pool
    socket that runs out its window marks nothing; `max_connections` caps the sockets again; a
    poisoned lock shuts nobody out, the owner's door least of all;
  - the final look: a send before sign-in gives up within its limit; a client that never reads and
    floods answers with no challenge waiting leaves no live socket behind once its address closes
    it to make room; past the live ceiling a socket is refused, never the owner's door; a puzzle
    never keeps a socket past 90 seconds;
  - a stranger's sign-in flood from a moderator's own address does not spend the moderator's
    allowance;
  - a known member's verified sign-ins give its address's tokens back;
  - only a failed signature puts an address under watch, not a right one at the wrong door;
  - a claim of a known key pays its address's allowance and counts toward the attack state;
  - nothing is kept for a claim that is not a key (a message-sized string, a long bot name), and a
    bot's claim is a newcomer's until its secret checks out;
  - a mark adds a puzzle, never a refusal (the pool included), and the owner's door is never
    refused for capacity;
  - the owner's allowance is no limit and cannot be set;
  - under attack a newcomer without an answer is refused with the puzzle and with one gets in, and
    known members in good standing are not asked; a replayed or late answer is refused; the attack
    state follows the load and stops at the cap; a spent address allowance asks for the puzzle; the
    per-key message allowance; tiers; the settings round trip and ranges.
- `crates/humanity-protocol/src/puzzle_tests.rs`: the rule, the known answer both sides share, the
  cap (nothing past 16 bits or 8 parts is made), a solve that always ends, the check's cost.
- `scripts/tests/puzzle-web.test.js`: the website's solver finds the same known answer, its cap is
  the Rust one, a solve gives up rather than spin, the worker runs, and a page's sign-in sends the
  answer.
- `src/net/puzzle_solve.rs` tests: the app's solver answers a challenge on its thread, stops on
  Cancel and by itself after 60 seconds, and refuses a puzzle past the cap.

## 13. The review of 2026-11-28, and what changed

A critic's review before merge held up the puzzle itself (a fresh nonce per challenge, single use,
checked before the signature, a CSP-clean worker, settings admin-only and clamped) and found:

1. **The reserved room reserved nothing**: it was filled first come by sockets that never sign in,
   and a plain capacity check refused even the owner's door. Now: the proving pool with eviction,
   watch honoured there, members' sign-ins closing unsigned sockets at capacity, and no capacity
   refusal before the defense decides (section 2, layer 3).
2. **Memory**: a `bot_` prefix granted a tier with no check, and a failed bot secret stored the
   whole claimed text (up to 128 KB). Now: the key's shape is checked before any state, a bot is a
   newcomer until its secret checks out, and the tables keep 16-byte digests, each table sweeping
   on its own.
3. **Claiming a member's key skipped layer 1.** Now every claim is charged to its address and
   counted toward the attack state; a member gets the token back after its signature verifies.
4. **Apps took puzzles past the relay's cap** (up to 32 bits and 64 parts, where a part may have no
   answer at all). Now one cap both read, solvers that give up, and a 60-second limit on every solve.
5. **Smaller things**: bots answer no puzzle, so a bot past its address's allowance is refused (the
   old 30-a-minute cap on guessing the bot secret); the words that said members are never asked now
   say when they are; the Dilithium3 cost is the measured 214 microseconds everywhere; the bits
   admins may set are 1 to 16; and the owner's allowance is not settable.

**The third round (2026-11-28).** The critic re-checked the fixes above and found they all held,
but that the design now counted a SHARED address (the server's own onion address, a Tor exit, a
carrier's NAT, a school) as one person. Its lesson, kept in section 5: every per-address limit
needs scaling, a member override, or its promise taken out of this document. Found and fixed, each
held by a test seen red first (section 12):

1. **A busy address was refused** (a regression from before this design): 8 silent sockets from
   one address refused every other socket from it for 30 seconds, so one Tor client locked out every
   onion visitor. Now the address's own oldest socket still signing in is closed to make room, the
   new one has 5 seconds, the pool's two per address work the same way, and the limit on pool starts
   a minute (which refused a shared address after two) is gone.
2. **A mark refused the proving pool**, and anyone can mark a shared address; the refused member
   was told "Known members can still sign in" and the website waited three minutes. Now a mark only
   adds a puzzle; only newcomers hear "no room for newcomers"; a server keeping no room says it is
   full, and the website waits a minute for that.
3. **The pool's figure (about 750 addresses) held only for blind churn**: "gave way" told an
   attacker the moment someone got in, and eviction picked the address holding the most, which hit
   shared addresses first. Now eviction is by age, closed without a word, a pool socket that runs out
   its time marks nothing, and section 6 gives the honest figure (about 63 addresses).
4. **A socket closed to make room could still sign in** when its proof was already being checked,
   breaking the shares' sums. Now it cannot, and neither can a peer relay's.
5. **A puzzle in the pool had only the pool's 10 seconds**, short of a slow phone's solve, and the
   timeout marked the member's own address. Now a socket asked a puzzle has its 60 seconds.
6. **`max_connections` no longer capped the sockets** (members past the room kept let them reach
   about 1.9 times it), and the relay's unit set no open-file limit (1,024 by default). Now the open
   share counts the signed-in members too, the ceiling is stated (section 2, layer 3), and the unit
   sets `LimitNOFILE=65536`.
7. **A poisoned lock refused every socket**, the owner's door included. Now the lock is recovered.

Not done in this round, and said so in section 5: an address per Tor circuit, so the onion's
visitors stop sharing one address.

**The final look (2026-11-28)** held the seven fixes and found one blocker and two things the
document said wrong:

1. **A socket closed to make room could stay open for ever** (a regression: before this design,
   the live socket count capped sockets, because it fell only when a socket's task ended). The
   sign-in loop checked its deadline and its kick only between messages, every reply and close
   waited without a limit, and an answer with no challenge waiting got a reply every time,
   uncounted: a client that never read could fill the relay's send buffer, leave its task stuck in a
   send, then have its own address close it to make room. It left every count and kept its file
   handle and buffers. Now every reply and close before sign-in has a 3-second limit, such an
   answer counts as a sign-in attempt, and a backstop on the live socket count refuses new sockets
   past the counted ceiling plus half `max_connections` again (section 3).
2. **"Only in bursts" was wrong**: one bad neighbour at an ordinary shared address can keep a
   member there out while it keeps at it (section 5 now says so, with what bounds it and the rungs
   that would end it).
3. **A puzzle could keep a socket some 300 seconds** (a fresh one asked just before each deadline).
   Now never past 90 seconds from opening.

Its lesson, for every count of this kind: a counter decremented when a socket is closed to make
room bounds the live sockets only if the close cannot block; any wait between the decision and the
actual close needs a time limit.

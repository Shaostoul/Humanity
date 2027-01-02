# Flood defense: doors by role, room kept for known members, and a puzzle under attack

**Status: built 2026-11-27, revised 2026-11-28 after three rounds of a critic's review (all four
layers, both apps, Server Settings in both); the onion door, an address per Tor circuit, built
2026-11-29 and revised after its review the same day (sections 5 and 13).** The operator, 2026-11-22, asked whether different doors by role would
stop a flood, and approved the answer: "Sounds like a worthwhile addition. Small addition, big
impact." This document is the whole plan; the code follows it rung for rung. The puzzle's
algorithm was chosen by the comparison in
[`docs/reference/research/2026-11-27-proof-of-work/`](../reference/research/2026-11-27-proof-of-work/README.md).
Section 13 lists what the review found and how each was fixed.

## 1. What it protects, in one paragraph

A relay has three things a flood can use up: **connection slots** (as many as the
server has room for, or the owner's own number: section 24; called `max` below), **sign-in work** (each sign-in costs a Dilithium3 signature check, 214 microseconds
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
   share's sockets still signing in hold at most `max`; the rest is kept for known
   members. Two rules make that hold against a flood from any number of addresses:
   - **Nothing is refused for capacity before the defense decides.** When the open share is full
     (or its sockets and every signed-in person together reach `max`), a new socket
     may still open into a small **proving pool** (a twentieth of `max`, at least 4,
     never more than the room kept: 25 of 500), an overdraft past `max`, and has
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
   place. In all the relay holds at most `max` sockets plus the proving pool (25 of
   500), the owner's door (32) and its peer relays (a backstop refuses new sockets past that plus
  half `max` again, section 3), and the relay's systemd unit allows it 65,536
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
room for chat, calls and the rest. A message over the allowance waits for its turn, and the socket is not
read further until then, so a burst (an app that catches up as it signs in) loses nothing. What comes after
ten seconds of that without a break (`SLOWED_AT_MOST`), or has its turn more than a second off (`TURN_AT_MOST`:
many sockets of one key at once, or an allowance of a few messages a minute), is dropped and the sender is told,
once per wait, how long to wait; the socket stays open. (Until 2027-01-01 every message over it was dropped, and with it the request to
enter the shared world: BUG-921.) The chat send limiter (handlers/chat_rate.rs,
Fibonacci per sender) still applies to chat lines on top of this.

**Per address, before sign-in** (none of these turns a person away; section 5 says why):

| | Default | Set in Server Settings |
|---|---|---|
| Sign-in attempts a minute, every claim (a bucket of 30 that refills at 30 a minute); past it, a puzzle | 30 | yes |
| Sockets opening at once (not signed in yet); past it, the address's own oldest is closed to make room | 8 | yes |
| Room for many people behind one address (since 2027-01-01, section 5): 150 connections at once and then 5 a second instead of 60 and 2, and 20 opening at once | off | yes |
| Of those, in the proving pool at once; past it, the address's own oldest there is closed | 2 | no |
| Sign-in attempts on one socket before it is closed | 5 | no |
| New accounts an hour before each further one is asked for a puzzle (since 2026-12-24; the sixth was refused before) | 5 | yes |
| New accounts an hour at the most, puzzle or not | 100 | yes |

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
(`max`, the proving pool, the owner's door's 32) plus half of `max` again
(807 of 500), a new socket is told "This server is full right now"; the owner's door
never is.

**The room kept:** 20% of `max` (100 of 500), from 0% to 90%. **The
proving pool:** a twentieth of `max`, at least 4, at most the room kept (25 of 500); 0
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

**New accounts, an address's hour** (2026-12-24, `handlers/sign_ups.rs`). A phone company, a school or a village
can put hundreds of people behind one address, and the sixth of them in an hour used to be refused. Now that one, and
each after them, answers the puzzle and is in: the first level up to twice the five, one more bit each time the count
doubles, the same cap. Somebody with an account here is never asked for this, whoever else is at their address. An
account counts once its key is proven, never when it is claimed, or a neighbour could spend the hour with names alone;
and the count is read again after the proof, because a hundred sockets asked for theirs at the same moment would all
have been too early for the puzzle. Whoever loses that race is asked once more, on the same socket.

What it costs to know: the puzzle is cheap, about a second on a slow phone at its hardest, so it slows a program and
stops none. **What limits accounts made in bulk from one address is the hundred**, twenty times what it was. That was
weighed: what an account can take is limited by its address as well (its share of the world's places and of the line,
section 15), an account counts as known only after 30 days, and whoever has many addresses was never held by the five.
Nothing is told by the asking that is not public: a puzzle asked of a key says that it has no account here, which the
member list says too.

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
per-address limit uses; by the onion door it is the Tor circuit's whole address (section 5). A key is checked for its shape (a full Dilithium3 key in lowercase hex, or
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
  and members at any other address are untouched. For the onion service an address per circuit
  (below, built 2026-11-29) ends it; for an ordinary shared address the remedy is a later rung
  (section 11), an answer per member, so that a member's proven key, not its address, keeps its
  place.
- **Connections (60 at once, then 2 a second, ip_limit.rs): the one limit here that refuses for an address, and each refusal makes
  everybody there wait longer.** Right for a script, wrong for a crowd, in which each refusal is another person. Measured on 2026-12-31 on
  a server of our own, 300 newcomers arriving behind one address: 74 got in. With 150 at once, 5 a second and a wait for the next free one
  only, all of a crowd of 100 did. So an owner whose server is for a school or a phone company's customers can turn on **"Room for many
  people behind one address"** (Server Settings, Security, For experts; `crowd_at_one_address`, off as shipped, in force at once). It also lets 20
  sockets open at once instead of 8, because at five new ones a second eight would leave a member there 1.6 seconds to sign in; with 20 it
  stays at four. **What it costs:** the places for people who have not signed in yet are filled from 2.5 times fewer addresses (500
  places: 20 addresses instead of 50). Members' places stay out of reach, and the puzzles work as before. The 20 is reckoned, not
  measured. Two limits stay beside it: 100 new accounts an hour from one address, which the owner sets in the same panel, and, on a server behind
  nginx, its own limit on five read pages (`api_read_limit`, 10 a second and 10 at once), which the server's keeper raises in nginx.
- **A mark** (someone failed a known key's signature from there): members there are asked for the
  puzzle, never refused, and their verified signature signs them in.
- **Bots** answer no puzzle, so a bot past its address's sign-in allowance is refused, as before
  this design (a bot's address is its operator's own server).

**The onion service before 2026-11-29: every onion visitor was one address.** Tor reached the
relay's own port over loopback (`HiddenServicePort 80 127.0.0.1:$PORT`) and said nothing of the
visitor, so the relay counted every onion visitor as one address in every limit above, and the edge
counted that address as a trusted proxy's own, with ten times an address's socket allowance (600 at
once, 20 a second). Holding sockets there locked nobody out, but someone who kept opening sockets
through the onion at that rate could close each onion member's socket before its sign-in finished
(8 newer sockets come within half a second, and a sign-in over Tor takes longer than that), for as
long as they kept it up.

**The onion door: an address per Tor circuit (built 2026-11-29, src/relay/onion.rs).** Tor's manual
(tor(1), Debian trixie's 0.4.9.15 package, read 2026-11-28 and again 2026-11-29 at
https://manpages.debian.org/trixie/tor/tor.1.en.html; the site's robots.txt, which redirects to
dyn.manpages.debian.org/robots.txt, answers 404, which allows reading) describes
`HiddenServiceExportCircuitID haproxy`:

> The onion service will use the given protocol to expose the global circuit identifier of each
> inbound client circuit.

Tor then writes one PROXY protocol version 1 line before each connection's own bytes, its example
being `PROXY TCP6 fc00:dead:beef:4dad::ffff:ffff ::1 65535 42\r\n`, and "We encode the "global
circuit identifier" as the last 32-bits of the first IPv6 address." So every circuit's address is in
`fc00:dead:beef:4dad::/96`. The three pieces, as built:

1. **The torrc**: `HiddenServicePort 80 127.0.0.1:<ONION_PORT>` and `HiddenServiceExportCircuitID
   haproxy` (scripts/tor-onion-setup.sh writes both, checks them with `tor --verify-config`, and sets
   `ONION_PORT` in the relay's `.env`).
2. **The onion door**: with `ONION_PORT` set, the relay also listens on 127.0.0.1 at that port (never
   another address, not configurable) for connections that begin with a valid PROXY line, and only
   those. The line is read strictly (the PROXY protocol's own specification, haproxy.org's
   proxy-protocol.txt dated 2020/03/05, the version tor(1) points to, read 2026-11-29): US-ASCII, at
   most 107 bytes with its CRLF, read a byte at a time so nothing past it is taken, within 5 seconds
   of the connection opening, exactly `PROXY TCP6 <source> <destination> <port> <port>`, single
   spaces, no leading zeros, no lone CR or LF, the source in Tor's circuit range. TCP4, UNKNOWN and
   everything else close the connection without a word, and at most 256 connections may wait for
   their line at once. The relay's own port never reads a PROXY line (the specification: a receiver
   "MUST not try to guess whether the protocol header is present or not"); one sent there is a broken
   HTTP request, answered 400 before anything is counted.
3. **Counting by circuit** (client_addr.rs `decide`, `bucket`): what comes in by the onion door is
   counted by its circuit's whole address in every per-address limit (the edge's allowances, the
   sign-in allowance and sockets opening here, new accounts an hour), where any other IPv6 address
   counts as its /64. Nothing else is believed there: no
   forwarding header is read, the edge's tenfold allowance for a trusted proxy never applies, and the
   connection is never "this computer" or "this local network" for a name's reach (audience.rs).
   And only the onion door produces such an address: at the relay's own port an address in Tor's
   range, a connection's own or a trusted proxy's header, counts as no address at all (the shared
   "unknown"), never a circuit.

So a socket can now close only sockets of its own circuit: a churner on one circuit no longer closes
another onion visitor's socket (onion_tests.rs, seen red with the circuits merged). Two counts keep
every onion visitor as one person (files_counts.rs `counted_address_of`): views and downloads on
the Files page, and the copyright form's three reports a day (files_takedown.rs). A new circuit is a
click in Tor Browser, so counting each would let one visitor count again and again, or, through the
form, spend the whole server's 100 reports a day in 34 circuits, each report pinging every admin (the
review of 2026-11-29); as one, the onion undercounts and shares three reports a day. A circuit being
cheap has its own cost, said in section 6. The door is optional: a server without Tor needs none
of it, and without `ONION_PORT` nothing listens. `docs/admin/tor-onion-service.md` is the
operator's side.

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
  third round). Against an attacker of that size the remedies are a larger `max` (more memory) or a
  larger share kept (the pool is a twentieth of `max`, up to the room kept, and grows
  with both) or an outer defense.
- **Keep the members behind one shared address out**, for as long as it is kept up (section 5): at
  an ordinary shared address one bad neighbour opening 2 sockets a second (and asking its members
  for a puzzle by spending the address's allowance or marking it). About 50 shared addresses can be
  held so at once (the open share); members anywhere else are untouched. Through the onion door this
  no longer works (2026-11-29): each circuit is its own address, so a churner closes only its own
  circuit's sockets. A server whose Tor still points at the relay's own port (the setup before the
  onion door) keeps the old weakness, 20 sockets a second through the onion, until it moves to it.
- **Be many addresses through the onion door.** A circuit is cheap to make, and each is a fresh
  address: a fresh sign-in allowance (30 a minute), 8 sockets opening, 2 in the proving pool, the
  edge's allowances, a hundred new accounts an hour (five of them without a puzzle). So one Tor client can do through the onion what a
  flood from many addresses does (the bullets above), bounded by how fast it makes circuits rather
  than by how many addresses it holds, and it can make accounts in bulk: under the attack state's
  threshold (300 claims a minute) no puzzle is asked at all, so some 18,000 new accounts an hour
  through the onion, where before the whole onion shared five an hour (and one bad neighbour spent
  them for every onion newcomer). Those accounts are newcomers for 30 days; made in advance and kept
  30 days, they would count as known members (the member tier, section 3), the way accounts made
  from many clearnet addresses would (an IPv6 /48 holds 65,536 /64s). What still holds: the room
  kept and every allowance by key never look at an address, so circuits alone, without accounts
  aged 30 days, never take a known member's place; every table counted by address has a
  cap (the edge's and this design's at 50,000 entries, past which newcomers share one stricter
  entry; new accounts an hour at 50,000 addresses since 2026-11-29, handlers/sign_ups.rs
  `NEW_ID_TABLE_CAP`, past which the least recently active address is dropped for each newcomer,
  never a shared count: a shared count there let one holder of 50,000 addresses refuse every
  newcomer on the relay, clearnet ones included, and dropping costs only that holder's own limits;
  the drops are counted in `flood.status` under `new_accounts`); the copyright form counts the whole
  onion as one (section 5); an admin can set "An account counts as known after (days)" to 0 so only roles count as
  known; and Tor has its own lever against a flood of circuits, `HiddenServicePoWDefensesEnabled`
  ("proof-of-work based service DoS mitigation", tor(1)), which the setup script leaves to the
  operator.
- **HTTP routes stay per address** (ip_limit.rs): a known member behind a flooded shared address can
  still be asked to wait on an HTTP read. The socket, where chat and the game live, is covered by
  key. Counting signed HTTP requests by key is a later rung (section 11).
- **Learn whether a key is a known member here**: under attack a known key's claim is spared the
  puzzle, and a failed signature for a known key puts its address under watch. Roles are shown on
  every member list anyway; an account's age is the only thing this adds, and only as "30 days or
  more".
- **Network-level floods** (SYN floods, bandwidth) never reach this code.

Floods too big for the server itself (a full line, a host cutting the server off), and the choices
for an outer defense, are compared in the
[DDoS shield research scan](../reference/research/2026-12-23-ddos-shield/README.md).

**Checked 2026-12-23:** the repo's nginx files limit API reads and uploads only (no limit on `/ws`),
and `scripts/provision-vps.sh` turns on fail2ban for SSH only; what the live servers carry was not
looked at.

## 7. Server Settings (GUI-first, both apps)

Every number in section 3 and the attack switch are set by an admin or the owner in Server Settings
> Security (native: the switch is the line "Protection against attacks", the numbers stand under "For
experts" at the topic's end) and on the website's Server settings page, with each word from
`data/i18n/en.json` (`flood.*`) and a hint on every control. People never read "flood": Flood Day is
the day everybody is invited, a feast (2026-12-25). Both run four actions of the
server's action registry (`data/admin/actions.json`), so an AI or a script can run them too:

| Action | Danger | What it does |
|---|---|---|
| `flood.status` | read | The settings in force and what the server sees now: the attack state and why, the puzzle's size, the open share, the room kept and the proving pool in use, sockets opening, puzzles asked and answered, sockets closed to make room, refusals |
| `flood.attack` | safe | The attack switch: auto, on, off |
| `flood.limits` | safe | The share kept, the per-address numbers and the switch for many people behind one address, the account age that counts as known, the attack threshold, the puzzle's first and largest size (1 to 16 bits) |
| `flood.allowance` | safe | One tier's sign-ins a minute and messages a minute (new, member, verified, mod or admin; the owner's is no limit and has no setting) |

The settings live in the relay's database (`server_state`, key `flood_defense`, JSON), are kept
in range when saved, and take effect at once. With nothing set, the defaults above apply.

## 8. What a person sees

Someone asked for the puzzle sees, in place of the usual "connecting" line:

> To keep out floods of fake accounts, this server asks your device for a short calculation. About
> N seconds.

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
| A socket opening (the slot table: one lock, counters; when its address is busy or the pool is full, one pass over the sockets still signing in, at most `max` plus the pool, to find the oldest) | microseconds |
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
  `max_connections` in `data/server-config.json` (which went on 2026-12-26: section 24).
- **The older per-message stamp design** (it was `docs/reference/proof_of_work_stamps.md` (removed), a puzzle on
  every post, never built): **removed**. A stamp per message makes every honest person pay for
  every line, all the time, to slow a spammer that the per-key allowance and the chat limiter
  already slow for free. The puzzle at sign-in, asked only under load, does the useful part of it.
  Keep It Stupid Simple: one puzzle, one place.

## 11. Rungs, and what comes later

Built: the rule (crates/humanity-protocol/src/puzzle.rs, web/shared/puzzle.js), the relay's slot
table, allowances, attack state and puzzle (src/relay/flood.rs), the clients' solving and notice
(web chat, the shared web pages' sign-in, the desktop and phone app), Server Settings in both apps.
And (2026-11-29) the onion door, an address per Tor circuit (section 5: src/relay/onion.rs, the
counting in src/relay/client_addr.rs, scripts/tor-onion-setup.sh), with the new-account table
bounded (handlers/sign_ups.rs).

Later, when needed:
- An answer per member at a shared address (section 5): today one bad neighbour at an ordinary
  shared address can keep a member there out while it keeps at it. A way for a member's proven key
  to keep its place (for instance a short-lived pass from this relay, given at a sign-in, that keeps
  a socket presenting it out of its address's opening count) would end that. Not designed yet.
- The onion door in Server Settings: `ONION_PORT` and the torrc are set from a shell today (the
  setup script); showing whether the door is open and the onion address in the app is GUI-first
  debt, logged in docs/design/in-app-ops.md.
- If bulk accounts through the onion are ever seen (section 6): a ceiling on new accounts an hour
  for the onion door as a whole, above one circuit's hundred, or Tor's own proof of work
  (`HiddenServicePoWDefensesEnabled`) turned on by the setup script.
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
- `src/relay/onion_tests.rs` (the onion door, 2026-11-29), through a relay served as `run_relay`
  serves it: a PROXY line at the relay's own port is a 400 that counts nothing, and nine "circuits"
  there are one address; the door closes without a word a plain request, an oversized line, a TCP4
  line, a source outside Tor's range and a silent connection (after 5 seconds), and a visitor's own
  line after Tor's is a 400; a churner on one circuit cannot close another circuit's socket; a
  circuit has an address's allowance at the edge, never the tenfold one, and its own; the reader
  takes exactly one line and nothing past it, and refuses every malformed or oversized line; the
  setting and the loopback-only listener; at most 256 connections wait for their line (the one past
  them closed at once, the places coming back); run_relay opens the door from its setting (that one
  reads run_relay's source: booting run_relay in a test opens a real database and a Ctrl+C handler).
  `src/relay/client_addr.rs`: the /64 merge does not apply to Tor's circuit range; only the onion
  door counts by circuit, and there no header is believed. `handlers/sign_ups.rs`: the new-account
  table is bounded and, full, drops its oldest and locks nobody out; `admin/flood.rs`: `flood.status`
  shows it. `files_takedown_tests.rs`: the whole onion sends three copyright reports a day.
  `scripts/tests/tor-onion-setup.test.js`: the setup script, run under bash on the review's torrc,
  keeps every line it did not write, updates an old block in place, runs twice to the same file, and
  refuses a port the relay already uses before changing anything.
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
visitors stop sharing one address (built 2026-11-29: the last part of this section).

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

**The onion door (2026-11-29), before its review.** The rung the third round left open (section 5):
each Tor circuit to the onion service is now its own address. Written down for the critic, the
threat model as checked, each point held by a test seen red first (section 12) or said as a limit:

1. **A PROXY line at the relay's own port** is never read: a broken HTTP request, a 400, nothing
   counted. Only the onion door reads one, and it reads nothing else.
2. **An address in Tor's range at the relay's own port** (a client on a network that routes
   fc00::/7, or a trusted proxy's header naming one) counts as no address, the shared "unknown",
   never as a circuit: whole-address counting belongs to connections the onion door let in.
3. **An onion visitor's own PROXY line or forwarding header**: Tor's line comes first and the door
   reads exactly one, so a second line is the HTTP layer's 400; no header is read by the door, even
   where `TRUSTED_PROXIES` would trust the range.
4. **A malformed, oversized, slow or silent line**: closed without a word at the first byte that
   cannot match, at byte 107 without a line end, or after 5 seconds; at most 256 wait at once, and
   each waits in a task of its own, so one never holds up the next.
5. **TCP4 and UNKNOWN** are refused, though the specification asks a receiver to take UNKNOWN with
   the connection's own address: here that would be 127.0.0.1, every onion visitor as one again.
6. **A program on this computer** can connect to the door and name any circuit. It already could do
   as much at the relay's own port, where loopback is a trusted proxy whose `X-Real-IP` is believed;
   the door trusts this computer and no more, and is bound to 127.0.0.1 alone.
7. **The edge's tenfold allowance** never applies to a circuit, and a circuit is never "this
   computer" or "this local network" for a name's reach.
8. **A circuit is cheap** (section 6): every table counted by address has a cap (the new-account
   table had none, and has one now), the room kept and the allowances by key never look at an
   address, and the Files page's views and downloads and the copyright form count the whole onion
   as one person. Bulk accounts through the onion are the honest cost, said in section 6 with what
   bounds them.
9. **Tor misconfigured fails closed**: the export line with the old target makes every onion request
   a 400; the onion door without the export line closes every connection.

**The onion door's review (2026-11-29).** The critic found the core sound: no route from the
relay's own port to per-circuit counting, to loopback's trust or to the tenfold allowance; the
PROXY reader and its 256 places hold. Around it, five defects, each fixed with a test seen red first:

1. **A full new-accounts table locked every newcomer out** (MEDIUM): its newcomers shared one
   overflow count, so 50,000 Tor circuits (about an hour at 14 a second), or the /64s of one free IPv6
   /48 at the relay's own port, then left five new accounts an hour for the whole relay, clearnet
   included. Now a full table drops its least recently active address for each newcomer: the worst
   case is a weaker limit for whoever holds that many addresses, never a lockout of anyone else. The
   drops are counted and shown in `flood.status` (`new_accounts`), and said in the log once a minute.
2. **The bounded table could still reach about 1 GB** (50,000 addresses times five Dilithium3 keys
   kept as 3,904 hex characters each). It keeps 16-byte BLAKE3 digests now: a few MB.
3. **The setup script deleted the operator's own Tor options and the next onion service** (every
   `HiddenService` line after its mark), and `tor --verify-config` passed, so nothing was put back.
   It now rewrites only the three lines it owns, in place under this service's `HiddenServiceDir`,
   and keeps every other line where it is; running it twice gives the same file.
4. **One onion visitor could spend the copyright form's day for the whole server** (34 circuits,
   each report pinging every admin). The form counts the whole onion as one now (section 5).
5. **The setup script wrote an `ONION_PORT` equal to the relay's `PORT` or `OWNER_PORT`**, which
   keeps the relay down at its next start. It refuses such a port now, before changing anything.

And the two notes: the 256 places now have a test; the test that run_relay opens the door still
reads its source, because a socket test would boot run_relay whole (a real database, a Ctrl+C
handler).

## 14. A real crowd at once: what one server holds, measured 2026-12-23

The operator wants to post an invitation to join: "There could be a huge flood, so we need to aim
for a potential maxxing out of the server day one." Sections 1 to 13 keep attackers from using a
server up. This one is about people who are welcome, all arriving in the same minutes and in the
same town square.

**How it was measured.** `just load-test` (`scripts/load-test.js`) starts a relay of its own on
127.0.0.1 with an empty database and brings in scripted people, 10 a second, each with an identity
and an address of their own. They sign in, read a channel, one in twenty writes, and in the walking
crowd all of them join the world and walk in the town square. It then holds them for 65 seconds. It
takes no server address and refuses one, because aimed at a live server it would be an attack. The
runs were on GitHub's 4-core machines (Actions, "Load test"): one run before the fixes, two or three after. "Position age" is how
long after somebody moved another person's app was told.

**What gave way first, and what holds now.** Everybody walking in the town square:

| People | Position age, before | now | From the server, before | now | Processor cores, before | now | Memory, before | now |
|---|---|---|---|---|---|---|---|---|
| 25 | 7 ms | 21 ms | 23 Mbit/s | 5 Mbit/s | 0.11 | 0.04 to 0.06 | 58 MB | 58 MB |
| 50 | 11 ms | 23 ms | 93 Mbit/s | 15 Mbit/s | 0.34 | 0.07 to 0.12 | 81 MB | 76 MB |
| 100 | 6 ms | 26 ms | 376 Mbit/s | 40 Mbit/s | 1.25 | 0.15 to 0.24 | 144 MB | 123 MB |
| 200 | 22.6 s | 32 ms | 730 Mbit/s | 119 Mbit/s | 2.33 | 0.37 to 0.54 | 490 MB | 263 MB |
| 400 | 54 s | 75 ms in one run, 4.1 s in the next | 714 Mbit/s | 319 and 247 Mbit/s | 2.30 | 1.21 and 1.16 | 1,350 MB | 727 MB |

**In one line: 200 people in one square hold, every time it was run; 400 are past the edge.** 400 who only
chat hold easily.

Of 600, 400 get in, and since the fixes the other 200 are all told "This server has no room for
newcomers right now": 500, the fixed number of that day, less the 20% kept for known members (section 3).

1. **The member list, at about 100 people.** Every sign-in and sign-out sent the whole list, about
   4 KB a member, to everyone: 1.4 GB while 100 people arrived who only used the chat, 97 GB for 400.
   **Now** the list is sent whole once to each person, and then only what changed, gathered for a
   second (`handlers/member_list.rs`): 42 MB and 652 MB.
2. **Movement, between 100 and 200 people.** Each step of each person was a message of its own, 311
   bytes, to everyone within 250 m, so the traffic grew with the square of the crowd. At 200 everyone
   was drawn where they had been 23 seconds before. **Now** each person is sent one message about 30
   times a second with a row of about 67 bytes for each mover: the 30 nearest whenever they moved, the
   others at most four times a second (`src/relay/crowd/beat.rs` since section 21; the numbers are in
   `data/ship/shared_world.ron`). The price is the 12 to 20 ms more that a move waits for the next message.
3. **The relay's queue, past 256 people in the world.** Every socket reads one queue of 256 messages.
   The building check every 5 seconds put in a message a player, so past 256 players everybody skipped
   messages, private ones and chat lines perhaps among them. **Now** what goes to many players at once
   is one entry in the queue (`handlers/game_interest.rs` `send_all`), a wave of attackers' news with the rest. The first build of fix 1
   made this worse, which only the run with 400 showed: it answered each skip with the whole list, and
   that made the socket skip again. It comes ten to twenty seconds after a skip now, and once.

**What gave way next: one thing at a time in the relay, between 200 and 400 people in one square** (mended 2026-12-26, section 21). At 400
it sent 23 of its 30 messages a second to each person in the better run and 15 in the other, where the
chat was 4 seconds late too, with only 1.2 of the 4 cores busy. So it is not short of processor: something
that only one task may do at once is full. Most likely it is what is done while the world is locked (400
people's moves, and the building of everyone's message), which is read from the code and not measured. The
two runs differ in the processor (the slower one lagged) and in what main had added meanwhile (attacks on a
ship, trading), and nothing here tells those apart.

**And the server's line.** 400 people in one square need about 320 Mbit/s without a break, and 376 while
they arrive. Nobody has measured what the live server's line carries,
and it has to be known before an invitation. By these figures 100 Mbit/s holds about 175 people in
the square and 200 Mbit/s about 280. People who only chat cost almost nothing: 400 of them took
4 Mbit/s and a hundredth of a core.

**How far to trust it.** Up to 200 people the bytes came out the same, to 1%, in three runs (two for 50 and
100), and the position ages within a millisecond or two. The processor figures are for GitHub's
machine, which also ran the crowd, and one of its processor types took half as much again as another;
the live server's cores were not compared. Fix 3's cause was read from the code and held by a test; it went
in together with the correction to fix 1, so no run shows what each did alone. There is no real network
in any of it: nobody had a slow phone line, there was no TLS and no nginx in front, and nobody was in a
call.

**Settings that help on the day** (no new build): `others_every_s` up to 0.35 and `nearest` down to
15 in `data/ship/shared_world.ron` lower the traffic of a crowd (read when the relay starts); the
most connections in Server Settings > Security, For experts, sets how many get in at all, at once (section 24).

**Two limits that are not the machine.** One address could make five new identities an hour
(`handlers/sign_ups.rs`), and a phone company or a school can put hundreds of people behind one
address: the sixth newcomer from it was refused. **Since 2026-12-24 they answer a puzzle and are in**, up to 100 an
hour (section 3). The crowd here had an address each, so the runs do not show it. And the ship has 12 homes, so most newcomers are guests in the town square, where the
crowd costs the most.

**Where people download the app** (checked 2026-12-23): from GitHub, not from our server. The website's
buttons point at GitHub's release files (the Windows zip is 646 MB). The app updates itself from GitHub
too, and turns to our own server (`data/updater/mirrors.json`) only when GitHub fails. What our line
does carry is the website: about 0.7 MB for a first look at the home page and 1.6 MB for the chat, by
the size of the files after compression. A thousand visitors who open both are about 2.3 GB.

**Proposed that day, the most useful first**, and what became of it by 2026-12-24:

1. Measure the live server's line, and choose the most connections from it. *The server finds that number itself since 2026-12-26 (section 24). The month's traffic is counted and kept
   within what the host allows (section 17); the line's speed is not measured.*
2. *Built, section 15.* A limit of about 200 on people in the shared world, apart from the one on connections, with the chat open
   to the rest: a person walking in a crowd of 400 is sent eighty times what one who chats is, and past 200
   nobody has seen it hold twice.
3. *Done 2026-12-26, section 21.* Find what fills up between 200 and 400 (a profile of the relay with 400 walking) and do less of it while
   the world is locked. The cheapest thing to try is `batch_every_s` at 0.066, half as many messages.
4. *Built, section 15.* A queue with a place number instead of "no room for newcomers", so that nobody has to guess when to
   try again.
5. *Built, section 3.* The new-identity limit made a server setting, or replaced past five by the puzzle (section 3), so
   people who share an address can join.
6. *Built, section 19.* The member list without each member's whole key (3,904 of a row's 4,100 bytes): it holds every account
   ever made here, so with 2,000 members each sign-in is sent 8 MB.
7. *Built, section 16.* Movement rows in binary, about half the size.

## 15. The line for the shared world (planned 2026-12-23, built in rungs)

**Who may enter it at all (2026-12-28).** The operator: "Only verified users get in. That's the hardlock. No spam accounts get into the
MMO." `who` in data/server/world_line.ron, `verified` as shipped; Server Settings > Waiting line changes it. Four positions: `verified` (people
the owner checked), `visitors` (everybody, and whoever is not verified as a visitor, below), `everybody` (as people who live here: a server
hosted for friends) and `nobody` (closed for now: staff alone). `GET /api/server-info` says which one holds as `world_for`, so a page can tell
people before they fetch the app. The rule for verified people is the one of a chat channel for verified people (`ReadLevel::Verified` on
`chat_access::rank_of`), so moderators, admins and the owner may enter too. The server asks it (`world_line::locked_out`) before a
place in line is given (`POST /api/world-line`), at every `game_join` before anything of the world is touched, for every other
`game_*` message of somebody who is not in the world (all but the few that only read or leave, `OUTSIDE_TOO`), and every ten seconds of
everybody inside: whoever lost the badge leaves. Whoever stands in line without the badge when the world is locked hears it the next time
their app asks for their place. Playing in one's own world, the chat and the website stay open.

**Visitors (2027-01-01).** The operator: "What if we allow unverified people in? No one can claim a home at the moment but, they can all get in to
test server load. They still have to load the app onto their device and launch the game. That's a significant step." Switched on by nobody but
the owner. What a visitor is, all of it in `src/relay/visitors.rs`:

- **One list says what they may do** (`MAY`): come and go, walk, look about, change their look, ride, and ask what only reads. Every other
  message about the world is refused before its handler runs, so a new kind is not for visitors until it is named there, and a test reads the
  kinds from relay.rs itself (`features/tests/visitors.rs`). So no home, no bunk, no moving house, no building, nothing put down, picked up, held out
  or given to the ship, nobody let in, shown out or knocked for, no work at the ship's machines and guns, no blow at
  another person. (Against an attack on the ship they may defend themselves.) Each refusal is the one their game
  knows, so a wall or a rope comes back to the backpack. A home stays shut to them as to anybody it is not open to.
- **They eat at the food hall, free (2027-01-02),** one of a newcomer's first steps. The meal is eaten on the spot, so nothing is carried off. It takes nothing from the stock
  of a fleet whose stores can run out, and no line of it is written in the ledger: a limit for each visitor would not hold, because anybody may come back under a new key.
  Once a meal time, as for everybody (`ship_stores.rs` `draw_meal`).
- **They may go everywhere anybody may.** The operator, the same day: "Can we have people explore everywhere? I want people a chance to explore everywhere. That way we
  make sure we design everywhere sensibly." The server's look at a step (`handlers/move_check.rs`) asks how fast it was and whether it goes into a house somebody was not let
  into, and never whether they are a visitor. So no door, hall or lift is to ask that either. What keeps a place safe is that a visitor takes, moves and leaves nothing there.
- **Nothing they bring can be a link or a picture.** The shared world carries neither, and no written words: their name is the one this server
  knows them by, never one their game sent, and none with a dot, a colon or a slash in it.
- **Everybody who sees them sees that they are one** (`visitor` beside their look, for somebody who hides their name too), and can switch
  visitors off for themselves: Settings > Safety, "See and hear visitors". That is the app's alone; they are not told.
- **They keep nobody out who lives here.** Together they hold at most `visitors_share_percent` of the places (80); whoever is verified stands before
  all of them in line; and while only visitors wait for a visitor's place, only a visitor who does nothing is asked to make room. The limits for each
  address and each key (sections 3 and 15) are the same for everybody.
- **A moderator has three buttons on their card** (Use in front of them, then the button): mute, send out (out now, back after `sent_out_minutes`, 60,
  kept in memory alone), keep out (a game ban, which an admin lifts). Actions `members.visitor_mute`, `members.visitor_send_out` and `members.visitor_keep_out`; none works on somebody
  who is verified.
- **Verified meanwhile, they live here from then on**, where they stand, within ten seconds, and whoever sees them hears of it. They ask for it on
  the Game page, with the same form as below.

**Their game offers them nothing they would be refused** where it can know: the map in the square says that homes are for people this server has verified
instead of naming a key, and at a closed home there is nothing to press. Everything else they try is answered in words.

**Looked at with the game itself (2027-01-01),** a visitor beside a verified person on a server of our own: in after two minutes from the start of the program,
each sees the other walk, "Visitor" under the name, the chat both ways, the lift and the tram, a closed house stays closed, the three buttons, verified
within seven seconds; five times out and in, two seconds out and five in; back twelve seconds after a lost line, on the same spot.

There is no talking to those nearby in the world yet, so a visitor talks in the chat, where the rules are each channel's own.

**Ask to be let in (2026-12-31).** The operator: "People can bother me directly to get verified. I mostly just want to know where they came
from, like X, reddit, youtube, pumpfun, wherever it is they had an account." The answer is `game_line {verified_only, owner, asked, days}`: on
the Game page, in the app and on the website, they say in a line where they found the server (200 characters), and read first who
will see it and for how long. `POST /api/world-line/ask-in` (`src/relay/world_asks.rs`) is signed for `world_line_ask_in`, a line feed and the
words themselves. The list is one row for each person (`asks_in`: key, words, when), shown to admins in Server Settings with
"Mark verified" (`line.let_in`) and "Take off the list" (`line.ask_away`) beside each; the owner gets one message when somebody is the first on it.
Whoever gets the badge by any door, or when the world is opened to everybody, is told at once (`game_line {let_in: true}`) and is off the list. A
row also goes when they are banned, with their account (and is in its export), and after `asks_kept_days` (30). Limits, all in
`data/server/world_line.ron`: `asks_kept` on the list and taken in a day, `asks_an_address_a_day` from one address (counted in memory, under a
secret drawn anew each day). Only an account with a name on the server may ask, since the badge goes to a name.

**Said before the download (2027-01-01).** A newcomer read only after 750 MB and "Take a place in line" that the shared world is for
verified people. Now the front page, the Download page and the Game page say it over their way to the download, and the app's Game page before
anybody tries to go in, in the same two sentences: what anybody can do right away (`line.right_away`), and who may come into the shared world. No
date and no promise. The second one follows `who`, which `/api/server-info` tells anybody as `world_for`: "verified", a small group first, with
the way to ask (`line.small_group`, `line.how_to_ask`); "visitors", anybody may look round, is seen to be a visitor, and asks to be verified once they are in
(`line.as_a_visitor`); "nobody", closed for now (`line.world_shut`). With "everybody", and where there is no shared world (no `world_for`), there is no
second sentence. The website has it in `web/shared/world-for.js`; the words stand in the pages, and the first of them is there without a script and
without an answer. In the app (`draw_who_may_enter`, `src/gui/world_line.rs`) they are gone for whoever can simply go in, and the way to ask opens the question on the page, without
a world loaded: the app asks `POST /api/world-line` and shows the answer (`Ask::HowToAsk`). The website's card on the Game page starts with how to ask
on such a server, not with the line, and offers no line while the world is closed.

**How old (2027-01-02, GitHub #285).** The operator: "Let's start with 18 just as a precaution. If/when we can tailor for a younger audience we
will but, we gotta get the game working before we bother with that." The number is `data/rules/age.json`, and joining under the sentence at the
first window is the yes. Whoever has an account without having said it is asked once before the shared world: in the app by the join gate
(`JoinStep::AskAge`, `src/engine/home_plot.rs`), which opens the line's own window (`Wait::Age`) in place of a join, and on the website's Game page
before a place in line is asked for (`web/shared/world-line.js`). After No they stay in their own world, and may ask again. Kept on the person's device alone:
`said_old_enough` in the app's config.json, `humanity_old_enough` in the browser. The server is not told and checks nothing. A rig's autopilot says yes by itself.

The operator, 2026-12-23: "Can we add a join queue where people can sit and wait for their spot in line to
join? So they could see like I'm spot 1,356 in line and it might take X minutes to join." Section 14 says
why there has to be one: every server carries only so many people in one crowd. Files:
`data/server/world_line.ron` (every number and time), `src/relay/world_line.rs` (the line),
`src/relay/world_line_api.rs` (its requests), `src/relay/admin/world_line.rs` (the owner's settings).

**What it is for.** The shared world alone, when more people come than the server carries; how many that is it finds by itself
(section 22; until 2026-12-26 it was 200, set by hand), and an owner may set the most there may ever be. The chat, the website and the map
of the ship never have a line, and playing in your own world goes on meanwhile.

**The order.** One place a person, by the key they prove. Fair by address: each address's first person
stands by when they came, its second one round later, and so on, so a thousand people behind one address
move up as one person does, and somebody who came first is never overtaken by a later newcomer from an
address of their own. An address holds at most a tenth of the world (never fewer than 5 people); its next
ones wait for one of their own to leave, and are told that is why. The line takes 5,000; when it is full the
address with the most waiting loses its last one to somebody from an address with fewer. Moderators, admins
and the owner go in at once (a setting). Members go before newcomers only if the owner says so.

**A friend goes ahead** (2026-12-24) only where the owner allows it (`friends_share_percent`, 0 as shipped). Somebody
in the world presses "Bring into the shared world" on a friend's card, and that friend goes before everybody nobody
brought, now or when they come within the hour; two an hour each (`friends_an_hour`). People brought in this way never
hold more of the places at one time than that share, so the rest always go to the line, and friends of friends cannot
keep the world to themselves; the limit for one address holds for them too. The server is told by whom and for whom,
keeps it in memory for the hour and nowhere else, and gives the same answer whether or not the friend is waiting, so
nobody learns that somebody who hides their presence is there. The website shows whoever waits that a friend can do
this, or did; it brings nobody itself, because the game does not run there.

**Waiting costs next to nothing.** Nobody holds a connection to wait. The app asks with a small request:
first a signed one that gives a ticket, then `?ticket=` every five seconds at the front and once a minute far
back. People at one address ask further apart the more of them there are, so an address stays under its
allowance (`ip_limit.rs`). 5,000 waiting are about 100 small questions a second.

**What a person sees.** "You are number 1,356 in line" and "about 25 minutes", or a range, worked out from
the places that really came free in the last quarter of an hour: the count n and what chance alone does to
it (its square root). When none came free: "we can't tell yet". Never a made-up number.

**Their turn.** A sound and a notice, and two minutes to say yes; then the next one gets it. A missed turn
keeps the place once, the second one loses it. Whoever is away (the connection dropped, the app restarted)
is passed by and keeps the place five minutes. The line itself is kept over a restart of the server.

**Standing in line while the app downloads** (2027-01-01). Somebody on the website cannot say yes before their app runs, and it
takes minutes to an hour to get. So they are told "You are next" instead of being given a turn, and for how long
(`app_minutes`, 60, from when it was first their turn, with the page open or closed). No seat is held for them: everybody
with the app goes in past them. Once their app asks, they have the first free place, ahead of whoever came after them.

What somebody could do with it: stand there with many accounts and no app. They hold no seat, no connection, and put nobody
out of the world who does nothing in it; the places of one address come a round apart as always, no address ever holds
more than its share of the world, and after the hour they are gone. What they keep is their place before those who came
later, as anybody in any line does. Turning it round, a seat held empty until the app is there, would let a few hundred
accounts keep the world empty.

**So that places come free.** Somebody who does nothing in the world for 15 minutes while others wait is
asked whether they are still there, and a minute later steps out of it; the game goes on in their own world.
With nobody waiting nobody is asked (a second setting asks always, off as shipped). Staff are not asked.

**When the server has no connection left** (500 as shipped). Everybody in line may have the app open and sit in
the chat, so the chat fills first, and an app that gets no connection asks for its place by the signed request
(ten seconds without one, then every half minute). While anybody waits, the open share of connections (section 2)
keeps one free for each free place in the world, but never more than half the share. Whoever holds a place or a
turn gets in where a newcomer is refused, and may use up to half the room kept for members (`flood.rs`
`world_has`).

| Rung | What | State |
|---|---|---|
| 1 | The line, its requests, turns, idling, the settings' actions, the tests | built 2026-12-23 |
| 2 | The app and the website: the place, the time, "Go in", leaving; Server Settings in both | built 2026-12-23 |
| 3 | The connection at your turn; the load test with 2,000 waiting (`--waiting`, `--world-people`) | built and measured 2026-12-23 |
| 4 | Sending less for each player (section 16) | built 2026-12-24 |
| 5 | The month's traffic (section 17) | built 2026-12-24 |
| 6 | New accounts an hour as a setting, with a puzzle past it instead of a refusal (section 3) | built 2026-12-24 |
| 7 | A friend in the world brings one ahead, if the owner's setting says so | built 2026-12-24 |

**Measured (2026-12-23, GitHub's 4 cores, run 51533870320).** With 200 people in the world and 2,000 in line, all 2,000
had a place; their 6,335 questions in 90 s were answered in 0 ms (the slowest twentieth in 3), and the server used
0.30 of a core and 346 MB. Five people left the world, and five were told that it was their turn and went in. With 400
connected, the chat full and 300 in line: 300 of 300 a place, 1,960 questions in 0 ms (2), and again five turns and
five in, some 3 seconds from "it is your turn" to standing in the world.

**The tests were seen red** the same day (run 51533794115): nineteen breaks put in on purpose, one at a time for each
test, and every one was caught by the test that names it.

## 16. Sending less for each player (built 2026-12-24)

Why: united-humanity.us may send 3,000 GB a month (read from the host's panel, 2026-12-23), and 200 people
walking in one square send about 53 GB an hour, so a month's allowance is gone in some 56 hours. Everybody
hears of everybody, so it grows with the square of a crowd: 50 people together around the clock would be some
2,400 GB a month. **The goal: a tenth of today's bytes at 200 people, and nobody sees a difference.**

What there is to try, each step measured with the load test at 50, 200 and 400 (bytes a person a second,
before and after) and kept only if it is worth its code:

1. Compression of the connection as it is, the smallest change, if its processor time is small.
2. Fewer messages by distance: people near you at the full rate, further off fewer times a second, very far,
   on another deck or in another town centre once every few seconds.
3. Only what changed, and nothing for somebody who stands still.
4. Small numbers instead of text: places to the centimetre from a corner, angles in one byte.
5. The app fills the gaps between messages smoothly, so that a lower rate does not show.

How "no difference" is checked: the path the app draws for a walking person, computed by the app's own code
from what it is sent, against the path they really walked: the largest distance off and the largest jump
between two pictures, before and after, no worse than today.

### What was built, and what it gave

| Step | KB a second for each person, 200 in one square |
|---|---|
| Before (one message a move, text) | could not be sent: people were 23 s behind (section 14) |
| One message a beat, the 30 nearest at the full rate (section 14) | 74.7 |
| Fewer rows by distance, nothing about somebody who stands still, packed rows (steps 2, 3, 4) | 10.8, a seventh |

The same run (51536184565) at 50, 200 and 400 people, all in one crowd:

| People | KB/s for each | The server sends | Processor | Memory | How old a position is (middle, slowest twentieth) |
|---|---|---|---|---|---|
| 50 | 6.8 | 2.7 Mbit/s | 0.08 of a core | 98 MB | 28 ms, 66 ms |
| 200 | 10.8 | 17.2 Mbit/s | 0.36 of a core | 309 MB | 33 ms, 71 ms |
| 400 | 16.4 | 52.4 Mbit/s | 1.03 cores | 793 MB | 45 ms, 86 ms |

A tenth would have been 7.5 KB a second. The step from a seventh to a tenth means drawing the people in the middle
distance twice a second instead of seven times, and that is the part one can see, so it was left (coordinator, 2026-12-24:
"a seventh with walks that look right is better than a tenth that stutters").

**Compression of the connection (step 1) was not built.** The rows are packed already, and what is left is numbers that
differ in every row; a compressor would keep a window of memory for each connection and save next to nothing.

**How the smoothness was checked** (`src/net/sync_pace_tests.rs`): a person who walks, turns, stops and runs is drawn by
the app's own code from the updates it would be sent, and compared with where they really were. The old code gave the
numbers in the middle column (run 51536252019; it never sent at the second pace, so that row is what it would have
drawn); the new code is held to the ones on the right, at every pace, and never waits in place for news of somebody who
walks. Ten walks of a minute each, with 20 to 50 ms of internet on either side.

| How often a row comes | Before: farthest off; largest change of speed in one picture | Now, at the most |
|---|---|---|
| Every move | 0.03 m; 5.4 m/s | 0.05 m; 5.4 m/s |
| 7.5 a second (the middle distance) | (0.15 m; 7.7 m/s) | 0.20 m; 5.4 m/s |
| The rest: 4 a second before, 1.7 now | 0.95 m; 15.3 m/s | 0.90 m; 5.4 m/s |

**What an arrival costs.** Until 2026-12-26 whoever came into the world was sent everybody in view with their whole key, and all
of them were sent the newcomer's: with 200 in view 950 KB for the newcomer and 850 KB for the others together, 3.9 KB of each
person being the key. *Now the short id of section 19 stands in its place*, with the first 8 letters of the key (`WhoIs`,
section 21), and only for whoever may know who that person is ([names-in-the-world.md](names-in-the-world.md)).

**On the ring** the floor's numbers run half way round each way and then start again (`humanity_core::round_the_ring`), some
14,364 m on the shipped ship. A packed place says only where in a stretch of 1,024 m it is, so every message of movement
begins with how far it is right round, and places are packed counting on from it: two people a step apart over that line are read a
step apart, and are as near as they are when the relay chooses whom to send how often.

One thing changes that nobody sees: people farther off are drawn a little later (0.13 s in the middle distance, 0.6 s
beyond), so that there is always a next place to go to. The server judges hits by where people really are.

### Does it all have to go through the server? (operator, 2026-12-23)

The question: "Could we do something like P2P based on radius or something for some of it or does it all have to
go through the server? Is there anything we could handle off server via P2P or some other way the reduces
bandwidth?" The answer, in the order it is worth building:

| | What | What it gives | Where it stands |
|---|---|---|---|
| 1 | Smaller rows (67 bytes of text to about 14 packed) and a lower rate, with the app filling in smoothly | A seventh by itself | Built 2026-12-24: the steps above |
| 2 | What follows a rule is worked out on each computer from the same clock and seed, and never sent | Little more: most of it is done | The list below |
| 3 | Movement sent straight between players who are near each other | The server's part of those two people's movement, no more | Not planned. Possible (the app has WebRTC data channels), but off for strangers |
| 4 | Several servers, each carrying a town centre of its own | The only way past what one server holds | A plan of its own, later |

**2, checked against the code 2026-12-23.** Worked out on each computer already: the trams (from the relay's
wall clock), the time of day, and flames, smoke and particles. The relay sends no weather at all. Still sent:

| Message | What it is | Follows a rule? |
|---|---|---|
| `game_time_sync` | The world's clock and the wall clock, to everybody, every 5 s | It is the clock the rules run by. Every 5 s is more than a steady clock needs |
| `game_npc_update` | Each crew member's walk and chore, to everyone with them in view | Yes, but for one thing: which chore comes next is decided as the relay runs. Sending "sets off for X at time T" once instead of every few steps would do |
| `game_ambient_chatter` | A crew member's remark, drawn by chance | It could be drawn from the clock and a seed. Rare and small |
| the building check | What each player should have in view, every 5 s | No: it is how a lost message is noticed |
| `game_attack` | An attack's steps | No: people change how it goes |

**3, why not for strangers.** Each of the two would learn the other's internet address. Some networks refuse
direct links, and those would fall back to this server. And the server must see every move anyway, to judge hits,
giving and building. So at most a choice for people who trust each other, such as friends who already call each
other directly.

**4, what it asks of what we build now.** A town centre must be able to live on another server without a person
noticing more than a moment at the edge. So: a player, their home and their name are known by their key and never
by a number of this one server's (the numbers in movement rows are only ever good for one connection); places are
counted from a town centre's own corner, which the packed rows need anyway; a message is about one square and
never about "everybody in the world"; the line, its places and the limit of people are each server's own; and
what a person carries over an edge (what they hold, what they are doing) can be put in one signed message.
Nothing in sections 15 to 17 may assume that there is one world on one server.

## 17. The month's traffic (built 2026-12-24)

Some hosts switch a server off for the rest of the month when its traffic allowance is used up. So the owner types in the allowance ("Traffic this month", in GB;
empty: no limit) and the day the month begins, and the server spends it so that it lasts.

**What is counted.** On Linux the network cards' own counters (`/sys/class/net/*/statistics`; where there are real
cards, only those, as a bridge or a tunnel counts the same bytes again), which hold everything the machine sends: this server, nginx, the website and downloads. Elsewhere only
what this server sends over its connections. The page says which one the number is. Kept over a restart of the
server and of the machine (a card's counter that went back to zero counts on from there). It starts when it is
first switched on, so the owner can type in what the host says was already used. Hosts differ in whether they
count what comes in too, so that is a setting of its own.

**What it shows.** Used, allowed, and "at this rate it lasts until the 23rd", from the last day's pace (from
the hours there are while there is less than a day, and "we can't tell yet" in the first hour).

**What it does.** The numbers are data (`data/server/traffic.ron`):

1. Staff get a notice at half, three quarters and nine tenths, once each a month.
2. When the pace would use it up before the month ends, the shared world takes fewer people at once: as many
   as the days that are left can carry, from what a person in the world really cost over the last day. Nobody
   inside is put out; places that come free are not given again until the number fits, so the line grows
   instead of the server going dark. Never fewer than a floor (20) until step 3.
3. Near the end (95%) the shared world takes nobody new but staff, and people are told why and until when.
   The chat and the website keep the rest.

## 18. The shared world on another server than the chat (planned 2026-12-23, not decided)

Why: our second server, public.guide, has by its host's own pages no monthly traffic limit, protection against
floods that is always on, and game servers allowed. The world is nearly all of the traffic, so the world could run
there while the website, the chat and the accounts stay on united-humanity.us.

**What stands in the way today.** The app has one connection it plays and chats on: a join, every move and
everything else in the world go over the chat's connection (some 15 places in `src/engine/`). Every other saved
server already has a signed-in connection beside it, for messages only (`src/engine/bg_connections.rs`).

**Who holds what, and none of it moves by itself:**

| | Held by | With the world on public.guide |
|---|---|---|
| Your account | Your own key, on your device | The same on both. The first sign-in makes you a member there. No new sign-up, but your name must be free there |
| Your character and what they carry | A save on your device, one for each server, starting fresh | A fresh one for public.guide. There is nothing to move |
| Home plots, what is built, crew, the fleet's ledger | The server the world runs on | public.guide's. What stands in united-humanity.us's world stays there |
| The line and the limit of people | Each server its own (section 15) | public.guide's |
| Moderators, admins and the ban from the world | Each server its own; only a ban from the shared chat rooms counts on both | Given again on public.guide. A ban from the world has to be made there |
| The owner | Each server its own | One person here, but the app must never assume so |

**The smallest honest version: the app plays on public.guide, and says so.** Nothing is hidden behind one name.

1. A setting for the owner, "Our shared world is on another server", with its address, told to everybody by
   `/api/server-info`. The game is switched off on united-humanity.us, so that there are not two half-empty worlds.
2. Play in the app reads it: "The shared world of HumanityOS is on public.guide", with one button, "Go there". It
   adds that server and makes it the one the app is on, which the app can do already. united-humanity.us stays
   connected beside it: its messages and private messages keep coming, and #announcements, #global and #feedback
   are the same conversation on both.
3. The website's Avatar page links to `https://public.guide/avatar`, where the line is. (Standing in line from
   united-humanity.us itself would need a signature made for the other address and that server's leave to ask it
   from another site. That can come later.)
4. The staff are named on public.guide by hand.

What a person notices: Chat opens at public.guide's rooms first. What gets simpler: public.guide runs the release,
as people's apps do, while united-humanity.us runs every push, and a world refuses an app whose ship is another
one. What gets worse: calls that need forwarding over TLS have that only on united-humanity.us so far.

**The whole version, later:** a connection of its own for the world beside the chat's, so the server you chat on
and the one you play on are two choices. The world's messages then need a sender of their own instead of the
chat's, with its own sign-in, reconnect, rules and roles; the people list and "who is staff" must say which server
they mean. It is also the first step to several servers with a town centre each (section 16, row 4).

**Do its 2 cores and 4 GB carry 200?** By the measurements of section 14 (all 200 walking in one square):

| | 200 people need | public.guide has |
|---|---|---|
| Processor | 0.4 to 0.5 of a core of GitHub's test machine | 2 cores; how fast they are was not compared |
| Memory | about 260 MB | 4 GB |
| The line | 119 Mbit/s, all the time they walk | **Not known.** On a 100 Mbit/s line about 180 people would fill it |
| A month | about 38 TB if it never stopped | "Unmetered" by the host's page. Its terms on fair use have not been read |

So the processor and the memory carry 200, and by the same table 400 (1.2 cores, 727 MB). The line decides, and
nobody has measured it: one ordinary download from public.guide answers it. After section 16, at a tenth of the bytes,
200 people need about 12 Mbit/s and the question is gone.

**The proposal:** section 16 first, since it helps on either server. Then the smallest version above, if the invitation
is to bring more than united-humanity.us's allowance carries: it is small, the setting, the button, the link and their
tests.

## 19. Who is here: short rows, and only the people you look at (built 2026-12-24)

**Why.** Every sign-in was sent a row for every account ever made here, and a row was some 4,100 bytes because
it held the member's whole key (3,904 letters). Then everybody was told of every person who came or went, with
the whole key again, twice. For invite day, thought of as 10,000 accounts, 500 people online and 500 sign-ins an
hour, that is:

| For one sign-in | Before | Now |
|---|---|---|
| The list of everybody | 41,000 KB | a page of 100 short rows, about 10 KB, and only when the list is on the screen |
| The people who are online, again, as devices | 2,000 KB | your own row, and the owner's: 1 to 8 KB |
| Telling the others that you came, and later that you left | 8 KB to each of the 500: 4,000 KB, twice | one short row (about 0.1 KB) to those who have the list open or know you: at most 60 KB, twice |
| **Together** | **about 51,000 KB** | **about 140 KB**, a three-hundred-and-fiftieth |

At 500 sign-ins an hour that is 25 GB an hour before, of the 3,000 GB a month, and 70 MB after.

**A person's short id** is what stands after `did:hum:` in their DID, about 22 letters: 16 bytes of their key's hash
(`flood.rs` `key_id`, which the relay counts people by already, and the code in their add link). Whoever has the whole key can work it out, and whoever is given a whole key for an
id can check that it is the right one, so the id is never something to take the server's word for.

**What is said.**

| Message | From | What |
|---|---|---|
| `peer_list` | server, at sign-in | You are signed in: your own row (with your upload token and limits) and the owner's |
| `members_list` | app | I have the list open (or closed it): `{open, search, from}`. The answer is `members_page`: 100 rows, how many members there are, how many are online, and whether there are more |
| `members_watch` | app | The people I am looking at: `{ids, more}`. Their friends, the people they write with, a group's members, whoever wrote what is on the screen. The answer is `members`, and from then on so is every change to one of them |
| `members_named` | app | Who goes by these names (a mention), or whose name starts like this (writing one) |
| `member_key` | app | This id's whole key, when it is needed: to open a person's card, to write to them, to give them a role |
| `members` | server | Rows that are new or changed, the ids of people who are no longer members, and the two counts |

A row is `{id, name}` and whatever else is not as usual: `role`, `online`, `status`, `status_text`, `live`, `card` (the
time on their key card), `devices`.

**Rules.**

1. *A key to seal with still comes only from the person's own signed key card*, checked by the app that seals
   (`docs/design/key-cards.md`). `member_key` gives an identity key, which is a person's public name, and the app
   refuses one that is not the id's.
2. *Who hides their presence stays hidden*: one builder makes every row, in the list, in an answer and in a change.
   Their coming and going is told to nobody.
3. *Nobody can make the server send much by asking little*: a page is 100 rows, a socket watches 400 people at
   most, one question holds 60 names, and each counts as a message of the person's allowance (section 2).
4. *What is true of one person is said once*: the database is read for the one who came or left, and never the whole
   list of 10,000.
5. *An app that asks for nothing is sent nothing*: the Files, Market, Settings and Tasks pages sign in too, and were
   each sent the whole list.

**What a person sees** is the same list, sorted the same way, with the next hundred coming as they scroll; a
search looks through everybody, on the server. A mention finds people who are not on the page.

**What the server learns by it.** An app names the people it looks at: friends, the people it writes with, the
members of a group on the screen. The server knew most of that from what it carries (it is asked for their key cards
and handed their letters), and since a friend is watched before anything is written, it can now see a friendship that
has been silent. It holds the names in the connection's own memory while it lasts; they are never stored, never logged
and never told to anyone. A name inside a private message, a group's line or a note is not asked about: the app says
only what the list on this device says. Whoever wants no server to know their friends at all is served by none of it:
that needs the friends asked for among a crowd of others, which nothing here does.

**How it is checked.** `just load-test` prints what an arrival costs, by message; a relay test
(`what_one_sign_in_costs`) holds 10,000 accounts and 500 sockets and fails outside 60 to 150 KB a sign-in. The red
run of 2026-12-24 (51548917872) broke the member list, the packed movement and the month's traffic in 39 places; 38
were caught. The one that was not (a relay telling of each arrival at once) was a test that could not fail, and is
mended.

## 20. A mailbox for every connection, and a phone with a slow line (built 2026-12-24, mailboxes 2026-12-26)

What the relay says goes into the mailbox of whoever it is for (`src/relay/post.rs`): a chat line for everybody into all of
them, somebody's welcome or a private answer into theirs alone. One mailbox holds 256 messages, and 2 MB of what is for that
person alone (`waiting_messages` and `waiting_mb` in `data/server-config.json`). When more waits the oldest goes, and the app
is told so (`resync`) and asks for what it missed.

**Until 2026-12-26 it was one queue for everybody**, which every connection read whole to pick out its own. With 1,600 people
coming, 20 a second, the answers each of them gets while signing in (some 15) went past all the others: 300 a second, each
copied 1,600 times. Whoever was a second behind missed 256 of them, and their welcome with them: 162 of 1,600 stood before a
world that never opened. Being told of the skip made it worse, since every app then asked for its lists again. Now what others
are told never costs anyone anything.

**How fast that one queue filled.** Read from the code, with 15 moves a second from everyone who walks; the crew's
share is from the load test. The run in section 16 with 200 and with 400 people skipped nothing, but every
reader in it was a fast one, on the same machine.

| Messages a second in the one queue | Before section 14 | With sections 14 and 16 |
|---|---|---|
| Moves, 200 walking | 3,000 (each move one message) | 30 (each beat one message, with everybody's rows in it) |
| Moves, 400 walking | 6,000 | 30 |
| Crew | 5 | at most 2 |
| The building check, 200 / 400 | 40 / 80, all in the same instant every 5 s | 0.2 |
| Somebody comes into view of 200 others | 200 | 1 |
| Your own buildings coming into view as you walk | up to 100 a move with 12 columns of homes open | 1 a move (`game_view`, Colony, 2026-12-24) |
| **Together, 200 / 400** | **about 3,050 / 6,100** | **about 33, whatever the crowd** |
| **256 messages are** | **0.08 s / 0.04 s** | **about 8 s** |

So the walkers no longer overran it, and since the mailboxes the arrivals do not either. What is left is one connection whose own line stops for longer than that:
its frames wait in the system's buffers first (tens of KB, some seconds of a crowd), then in its mailbox,
and past 256 messages it skips.

**What a phone on a slow line loses then.**

- *Moves*: nothing worth having. A beat older than a second is dropped and never sent (`TOO_OLD`), so people
  stand still and then go on from where they are, not through the last ten seconds.
- *Private messages, the open room, the server's board, who is here*: the app reads them again when it is told it
  skipped.
- *What came into view and went out of view meanwhile*: until 2026-12-24 this was lost and nothing repaired it.
  Somebody who walked up during the gap was not drawn; somebody who left stood there until they came and went again.
  **Now the app names whom it draws, five seconds after it was told that it skipped, and is sent only what is not
  so** (`game_view_again`, `handlers/game_interest.rs` `view_again`): for 200 people a question of 1 KB, where their whole
  view would be 800 KB, the last thing a slow line needs. When the welcome itself was among what it missed, the app
  joins again after 20 seconds.
- *A crew member's walk that was missed* is drawn right from the next one on, some seconds to a minute later. Buildings are
  compared every 5 seconds and mend themselves.

**In order.**

1. *Seen by the owner (built)*: how many messages the slowest connection is behind, of how many, and how many times in the last
   hour one missed some, in Server Settings, System health (the website) and Servers you run, Health (the app). It is the
   first figure to look at when a crowd says the server is slow (`queue_watch.rs`).
2. *Measurable (built)*: `scripts/load-test.js --slow N` gives N of the walkers a line that stops for 5, 10 and
   20 seconds, as a phone's does in a lift, and says how long after it they are told of the present again, how often the
   relay skipped, and how many comings and goings that had cost them.
3. *Built 2026-12-26 for the shared world's movement, comings and goings (section 21); not built for the rest*: a queue for each
   connection, holding only what is meant for that person. For the rest it is worth its code if there are skips at 400 or slow readers holding the rest up. One task then reads the shared queue, decides once for whom
   a message is (the conditions that now stand in every connection's loop, some thirty of them), writes it out
   as text once instead of once a reader, and puts it in those queues. Two things come with it: 400 connections are
   no longer woken 33 times a second each for what is not theirs, and a full queue is that person's alone. It goes in
   the place of "what the one busy task does at 400" and before invite day.

## 21. A crowd on every core (built 2026-12-26)

The operator, on a server that stood still past 400 people in one square: "We need to fix that. We need to use all cores on CPU
and GPU." And on a first plan that named four cores and a thousand people: "Why not max on 1 core on all cores? Why set an
arbitrary value like 4 and 1,000?" So there is no number of cores and no number of people in the code or in what it is held
to: the server uses every core it finds, and what counts is what each added one carries.

**What was wrong**, measured that day on 4 cores with everybody walking in the square:

| People | Position age, middle | World locked, of each second | Steps let through a second (15 a person are walked) | Cores busy |
|---|---|---|---|---|
| 300 | 48 ms | | 4,500, all | 1.2 |
| 400 | 1,774 ms | 0.81 s | 6,314 | 1.2 |
| 800 | 5,902 ms | 0.87 s | 2,624 | 1.1 |
| 1,200 | 6,276 ms | 0.88 s | 1,310 | 1.2 |

One lock stood round the whole world. Every step took it alone, and under it looked at every other person to see who came into
view, so a step cost more the more people there were (0.08 ms with 400, 0.57 with 1,200). Every beat took it too and wrote
everybody's message under it. Two or three of the four cores had nothing to do.

**How it is now** (`src/relay/crowd/`):

1. *A step takes no lock that anybody else needs.* Each person has a cell of their own (`walker.rs`: where they are, how far they
   may still go, their newest row). The task of their own connection judges the step there, by what is the same for everybody
   and hardly ever changes (`ground.rs`: the ship, the rules, the doors of the homes). It looks at nobody else.
2. *The ring is cut into stretches* of 300 m (`stretch_m`), each with a beat of its own, 30 a second. A beat copies where the people in
   its stretch and the two beside it are, some tenths of a millisecond, and works from the copy without a lock (`beat.rs`): who
   came into each person's view and who left it, the rows that are due, the news about those they see.
3. *As many workers as the server uses cores* do that, 32 people at a time, the stretches in turn (`turns.rs`). So a crowd in one
   stretch never slows another, and a private message waits for a core no longer than 32 people take.
4. *What a person is sent goes to their own connection* on a line of its own, beside their mailbox (section 20). When their
   line has no room they are not looked at until it has, and are then sent what is true at that moment, so nothing is lost
   and nothing old is sent.
5. *A welcome lists the 64 nearest people and crew*, and the next beat brings everybody else in view, in messages that are made once
   for all who see them (`game_interest.rs` `movers_to_welcome`). With everybody in it a welcome was 740 KB for each of 2,000 people,
   made while the world stood still.
6. *Whatever else happens in the world* (the crew, building, trading, joining and leaving) still takes the world's lock, but not one
   step and not one beat waits for it.

**Order and fairness** are as they were: nobody is skipped, whoever has the longest to go is not put behind, and nothing about
somebody reaches a person after that one went out of their view, since the beat of the stretch they are in is the only
writer of it. What was put into their mailbox before a beat (the welcome, above all) arrives before what that beat says.

**How many cores.** All there are. Whoever runs a server on the computer they also use holds some back
(`cores_held_back` in `data/server-config.json`, 0 as shipped; `src/relay/cores.rs`), read when the server starts.

**Short names in place of whole keys.** A person comes into view as `is`: their id (some 22 letters, section 19) and the first 8 letters of their
key, where the whole key's 3,904 letters stood. Since 2026-12-28 only whoever may know their name is sent that; everybody else is sent a code
([names-in-the-world.md](names-in-the-world.md)). So a beat writes what is the same for all who see somebody once, and puts who
they are into it for each of them. An app asks for the whole key (`member_key`) only of whoever needs one: the
person you face near by, whoever stands in your home, and somebody whose key begins like that of a person you blocked, who
is not drawn until the key has said whether it is them (`src/engine/whose_key.rs`). The app checks that a key is the id's before it uses it.
Nobody learns more about anybody than before: the id and those letters can be worked out from the key that was sent until then.

**What each core carries** (2026-12-26, GitHub run 51938329652: the relay held to 1, 2 and 3 cores one after the other on the same
computer, 20 people arriving a second, everybody walking; "late" is how old the latest 1 of 100 positions is when it arrives):

| Everybody in one square | 1 core | 2 cores | 3 cores |
|---|---|---|---|
| People with the latest 1 of 100 under 100 ms, quick computer (AMD EPYC 9V45) | 720 | 1,035 | 1,260 |
| Pairs of people each core carries then | 520,000 | 535,000 | 530,000 |
| The same people on a slow one (EPYC 7763) | about 560 | 760 | 830 |
| 1,400 people, quick computer: middle / late | 77 / 256 ms | 57 / 135 ms | 50 / 116 ms |
| 1,400 people, slow computer: middle / late | 153 / 447 ms | 75 / 215 ms | 74 / 198 ms |

In one square everybody sees everybody, so the work grows with the square of the people, and four cores carry twice as many people as one.
Counted in pairs an added core carries what the first does. (On the slow computer less: GitHub's four cores are threads, two to a real
core as far as we can tell, and the people of the test run on the same ones, so 3 is more than half of what there is.)

| Spread over their homes, 2 km of the ring, slow computer | 1 core | 2 cores | 3 cores |
|---|---|---|---|
| 1,000 people: middle / late | 51 / 199 ms | 43 / 117 ms | |
| 1,400, 1,600, 1,600 people | 77 / 325 ms | 49 / 178 ms | 57 / 183 ms |
| 2,200 people | | 77 / 275 ms | 91 / 282 ms (the test's own computer full) |

**Where it ends, and why.** It does not break any more, it slows: with every core full (1 core from about 1,200 people in one square) positions
come later, and still everybody got in, up to 2,800 people, nobody missed a message and nobody was put out. Until that day 162
of 1,600 were never answered (section 20). What a full core does with 1,000 people in one square, before the three savings below: 28% who sees whom, 24%
handing messages to the network, 19% reading what people's apps send, 9% the attacks' step.

**The next limit is the line to the internet**, not the processor: 1,000 people in one square are 256 Mbit/s, 1,800 are 741 (32 to 52 KB/s
a person); spread over their homes 7 KB/s a person, 157 Mbit/s for 2,800. Two things would lower it: showing the people further off more seldom in a
large crowd (most of what is sent are the positions of people past the 24 nearest, every 0.6 s; every 1.2 s would nearly halve
it), and fewer of them (the nearest few hundred). And the arrival: everybody who comes is told of everybody there and they of them,
some 400 bytes each time, 1.7 GB for 1,200 people in a minute (6.3 GB before the short names).

**Three savings the profile showed** (`--profile` of the load test names whose function the time is): the WebSocket library cleared a
buffer of 128 KB before every read (4 KB now, which also is 120 MB less memory for 1,000 people); the attacks' step compared everybody with
everybody by their whole keys ten times a second, with no attack on; and whoever walked 2 m was looked at again against every home
within 300 m (10 m now). Together, on the same kind of computer: 1,400 people over their homes on 1 core late by 325 ms where it was 568,
and 2,200 on 2 cores by 275 where it was 560.

**Could a graphics card help the server?** Hardly: the sums that a card is good at are the smaller part of the work, the rest is handing
each person's message to the network, and carrying a crowd's places to a card and the answers back 30 times a second would cost
about as much as working them out.

**Held by** `relay::crowd::tests` (each seen red once, with the fault named in it), among them `nobodys_step_waits_for_the_world`,
`a_step_looks_at_nobody_else` (a step's cost may not grow with how many people there are),
`a_crowd_in_one_place_holds_up_nobody_in_another`, `nobody_vanishes_where_one_stretch_ends`,
`a_slow_line_loses_nothing_and_holds_up_nobody`; `relay::cores::tests`; `engine::whose_key::tests`.

## 22. The world finds its own limit (built 2026-12-26)

The operator, on a number set by hand: "Why set an arbitrary value like 4 and 1,000?" So no number of people is shipped
(`people: 0` in `data/server/world_line.ron`). The server lets people in as long as movement reaches them on time and the month's
traffic lasts (section 17), and holds the others in the line (section 15). An owner's own number, when they set one, is the most it
ever takes.

**What it goes by** (`src/relay/world_room.rs`, `Trip`). While somebody is sent movement, a WebSocket ping goes out to them every
two seconds, behind what the crowd's beat had for them, and their app's answer comes back by itself, in every browser and in the desktop app. How much longer
that takes than the quickest there ever was on that connection is how late they see the others. It counts whatever made it late: a
full processor, a full line to the internet, the web server in between. Somebody far away is not late, they are far away. Where
nobody moves nobody is asked, and an answer older than ten seconds says nothing: an app that is sent nothing looks at its
connection only every 100 ms, and that wait would be taken for the server's.

**When it is too much** (`Room`). More than 25 of 100 people, and five of them at least, are over 100 ms late at one look. One phone in a lift says
nothing about the server, nor do two slow computers among six people; a quarter of everybody at once does. Then nobody new goes in; nobody is put out. After 10 seconds on time the places that
come free are given again, two at first and twice as many at every look. More people than it was too much with come only after a
wait: 10 seconds the first time, because a rush of sign-ins is over soon and says little about how many it carries afterwards; twice
as long each time about the same number is too much again, at most 10 minutes. So one late moment costs seconds, and a server that is
truly full is not made late every minute to find that out again. While all is well it takes 10 of 100
more than are inside, and at least 50, every 3 seconds, so a rush of 600 is in within a minute and never far past what it carries.
The server's log says when it was full, with how many inside and how many of them late, and when it had room again.

**What made it late with the processor idle** (found with the clock of section 21 on the database's lock too). A change counts only when it is safely on
the disk, up to 157 ms for one chat line where this was measured, and the processor core that waited for the disk did nothing else
meanwhile: with as many threads as cores, everybody's movement on that core stood still. And some 250 times a second somebody's role
or the server's settings were looked up on the same connection, in line behind that line of chat; whoever entered the world looked up their home there with the whole
world in their hand. Now whoever waits for the database hands the rest of their core's work to another thread
(`src/relay/storage/conn_lock.rs`, `aside`), and what is looked up all the time or under the world's lock is read beside whoever writes
(`Storage::look_up`). A change is written down as safely as before.

**Held by** `relay::world_room::tests`, `the_world_takes_as_many_as_the_server_has_room_for` and
`the_server_measures_whether_people_are_on_time`, each seen red once with its own fault.

**What nobody can do with it.** Each app answers only for its own connection, and an answer without a ping on its way is ignored. To
shut the world a quarter of everybody in it would have to answer late on purpose, and one address holds at most 10 of 100 of the places
(at least 20 people while the world fills).

**Where it ended, measured** (2026-12-26, GitHub's machines, everybody in ONE square and moving, the dearest place there is; more people
came than fit, and nobody told the server a number):

| The server | Came | It let in | Others seen moving, middle / latest 5% / latest 1% | What was full |
|---|---|---|---|---|
| 1 core (EPYC 9V74) | 2,000 | 1,118 | 85 / 256 / 349 ms | the core, 93% |
| 3 cores (EPYC 9V74) | 2,500 | 2,003 | 109 / 229 / 290 ms | the cores, 85%; the crowd's own computer 88% |
| 2 cores with a line of 100 Mbit/s | 1,000 | 435 | 41 / 231 / 508 ms | the line, at 51 Mbit/s on average |

The first try, with a minute's wait after every late moment and the database holding cores up, let in 296 and 908 on the same processor.
The line of 100 Mbit/s is full in moments long before its average is: whoever comes in is sent some 280 KB at once. A server with one
core still had one gap of 1.3 seconds between two beats in four minutes. What comes next after these: memory, up to 1 MB for each
person connected (2.5 GB with 2,500). The world does not look at it; the room for connections does (section 24).

## 23. A person's whole key goes over a connection once (built 2026-12-26)

Found while the world looked for its own limit (section 22) over a line of 100 Mbit/s: with 148 people walking and 1,000 in the
chat, movement came 384 ms late at the latest 5%, though the line was a third full. Every chat line named its writer by their whole
key, 3,904 letters, so ten words were 4 KB to each person there: 4 MB to a thousand, a third of a second of that line, with
movement behind it. Of all the relay sent in that minute, three quarters was chat, and nearly all of that was keys.

**What is sent now** (`crates/humanity-protocol/src/keys_once.rs`, the website's side `web/shared/keys-once.js`). The first time a
connection is sent somebody's whole key it comes with a number, and after that the number stands for it, in every kind of message.
It is done to the finished text on its way out (the one place in `relay.rs` every message of a signed-in connection passes) and
undone where it comes in, so no message, and nothing that reads one, knows of it.

**Who gets it.** An app that says so when it signs in (`identify`, `keys_once: true`): the desktop app and the website's chat. A
small program that does not say so gets every key whole, as before.

**What nobody can do with it.** The marks around a number are a control character that JSON never holds as it is, so nothing a person
writes can be taken for one. A number that never came with a key makes the message unreadable and it is dropped, and a key can never
take the place of another. Nobody learns more than before: the same keys go to the same people. At most 2,000 keys get a number on one
connection; the rest go whole.

**What it saves** depends on who talks. A line from somebody this connection has not heard yet still brings their whole key, because the
app needs it once to check who wrote it: 4 KB. Every further line of theirs is some 300 letters. So a room where a few talk and
many read gets less than a tenth of what it did, and one where every line comes from somebody new saves nothing.

**Measured** (2026-12-26, one in a hundred talks every twelve seconds): a chat line was 291 letters on average with 2,500 people on the
server, the first ones with their whole key counted in, and 463 with 1,000. Before, or when every line has a new writer, it is 4,063.

**Held by** `keys_once::tests` and `scripts/tests/keys-once.test.js` (both on `crates/humanity-protocol/tests/keys_once.json`) and
`a_writers_whole_key_comes_once` on a real relay, each seen red once with its own fault.

## 24. How many can be connected: the server finds it, or the owner fixes it (built 2026-12-26)

Until now a number in `data/server-config.json` said how many connections a server takes: `max_connections`, 500, on a computer that
holds thousands as on one that does not hold 500, read once at the start. Asked for by the operator: "Yes, make it automatic", and
"Once it figures out what the hardware can handle then the server own could be like I want this number."

**What it goes by** (`src/relay/connections.rs`). Once a second: everybody who is connected now, and as many more as fit in the memory
that is still free, less what is kept free for the rest of the computer. Two numbers in `data/server-config.json` say how much that is:

| Setting | As shipped | What it means |
|---|---|---|
| `memory_a_person_mb` | 0.5 | What somebody connected ends up taking. Measured: 0.49 MB with 2,500 people in one square of the shared world, 0.24 at most where people only chat |
| `memory_kept_free_mb` | 1024 | What stays free: the database's own cache, the backup, everything else that runs there. On a computer with less than 4 GB a quarter of its memory |

Somebody who has just come takes little, and more while they are here. So everybody counts with what a person ends up taking, also
while they do not take it yet: otherwise a crowd that arrives within a minute would be let in on memory it needs a minute later. If
people take more than that, they leave less memory free, the next look finds less room, and when only what is kept free is left, nobody
new fits. So the number moves a little, and it is shown in two figures ("about 4,000").

Two things besides memory. Each connection is an open file, and the system lets a program have only so many open (65,536 as
`provision-vps.sh` sets it up): five eighths of those, so that the sockets closing at that moment fit too. And 50 people always get in,
25 MB, however little memory is free: a few friends on a computer that is busy with something else. Where the computer does not say how
much memory is free (a Mac), it takes 500.

**The owner's own number** (Server Settings > Security, For experts, the desktop's and the website's; the action `flood.connections`). It holds
exactly as typed, fewer than the server found or more, at once and after a restart, until they let the server work it out again. Beside
it stays what the server found and why, and past that it says plainly what happens if so many come: the memory runs out and everybody
is disconnected. One button fixes the number that was found. The fewest is 10: with one or two the owner might not get in to change it.

**What stays as it was.** The room kept for known members, the proving pool and the attack state all go by the number in force, whoever
set it (section 3). When there is less room than people, nobody is put out: nobody new gets in until some leave or memory is free
again. The shared world has its own limit (section 22), which goes by whether people see each other move on time.

**What nobody can do with it.** A flood of sockets takes memory, and that is counted as it is taken, so it ends where the number says,
with the memory kept free still free. It cannot talk the server into a higher number: sockets that hold no place are not counted as
people who are here. And people who are in and then stop reading cannot fill the memory with what waits for them (section 20: at
most 2 MB each, which was 1 GB when 500 could be here, and more than a server has with thousands). When it gets short, less waits for
each: half of what is free, shared among everybody here, so all of it together never takes more than a third of what was free. Whoever
loses the oldest of it is told and asks again, as before.

**nginx in front has a limit of its own**, and it has to be the higher one. A person takes four connections there: in at the front door on port 443 and out of it, in at the website's own door
and out to the relay. `scripts/nginx/room.sh` sets both of its numbers (connections and open files for each process);
`provision-vps.sh` runs it on a new server, and an older one needs it once by hand.

**What else a server sets outside the relay** (live on both project servers since 2026-12-27, in the repo since 2026-12-31) is in one
script, `scripts/server-settings.sh`. `apply` writes it, and `provision-vps.sh` runs that on a new server: a steady line for phones and
people far away (bbr with fq), room for 4,096 who knock in the same moment, one connection for each browser instead of six (`http2 on;`,
where nginx is 1.25.1 or newer), three tries at the ssh door and no windows through it. `check` changes nothing and names each one the
running server lacks; `just server-files` and `just brief` ask both servers over ssh. The room at the website's doors (`backlog=4096`) is
in the site's own files in `scripts/nginx/`.

**Measured** (2026-12-26, GitHub, 4 cores, the crowd's own program on the same computer; run 52065632620):

| Free at the start | Who came | Let in | The server at its largest | Never less free than |
|---|---|---|---|---|
| 2,600 MB | 4,000, all walking in one square | 2,526 | 1,238 MB | 1,261 MB |
| 2,600 MB | 4,000 who chat | 2,592 | 341 MB | 2,017 MB |
| 5,000 MB | 5,000 who chat | all | 594 MB | 3,648 MB |

Whoever was not let in was told that there is no room for newcomers; known members still had theirs, a fifth of all places. A server where
people only chat could take twice as many. It does not count on that: the same people can walk into the shared world a minute later.

**What a person takes was three times as much until that day:** 2,256 MB for 2,000 people walking in one square, 942 MB since. A profile of
the memory (jemalloc's, run 52062358277) named one cause for two thirds of it. The WebSocket library writes what it sends into a buffer of the
connection's own, which grows to its longest message and keeps that size until the connection ends, and the longest was the welcome
(section 21, point 5). Now welcomes are short, and what is sent at once is written in pieces of 16 KB.

**Held by** `connections::tests`, `memory::tests` (humanity-core), `the_owners_number_wins_over_the_one_found`, `less_room_puts_nobody_out`,
`the_owner_fixes_the_most_connections` and `scripts/tests/nginx-room.test.js`, each seen red once with its own fault.

**Measured with nginx in front** (`scripts/load-test.js --front`, or `front` in the Load test on GitHub: nginx set up by the lines of
`provision-vps.sh`, everybody from an address of their own), 2026-12-27, guests in the town square, 3 in 10 standing still, 1 in 20
talking, 4 cores shared by the relay, nginx and the crowd itself:

| | People let in | Position age, ms (middle / latest 5% / latest 1%) | Relay, cores | nginx, cores | nginx, MB | Processor left |
|---|---|---|---|---|---|---|
| 1,000, no nginx | 1,000 | 40 / 75 / 114 | 1.1 | - | - | 37% |
| 1,000 through nginx | 1,000 | 47 / 100 / 177 | 1.2 | 0.9 | 191 | 31% |
| 2,000 through nginx | 2,000 (59 in line for the world) | 172 / 647 / 925 | 1.6 | 1.25 | 314 | 2% |
| 300 in one minute, each opening the website first | 300 | 32 / 69 / 76 | 0.3 | 0.5 | 223 | 78% |
| 300 in ten seconds, the same | 300 | 31 / 69 / 75 | 0.3 | 0.5 | 244 | 78% |

nginx takes nearly as much processor as the relay, since everything passes it twice (the front door, the website's own door) and is encrypted
there, and some 0.13 MB a person, which the relay sees as memory that is no longer free. At 2,000 the processor is what is full.
Whoever opens the website held up to 22 of nginx's connections for a minute in this test: six of the browser's, three of nginx's to each,
and the four of the chat. Over HTTP/2 a browser opens one and not six, which makes seven (counted, not measured).

## 25. Is anybody still there (built 2026-12-31)

A connection can die without either end hearing of it: a laptop is shut, a router forgets a quiet line, something between cuts it and
tells one side only. Each side now asks a connection that has gone quiet, and closes one that gives no sign of life.

| Who asks | After | Waits | Then |
|---|---|---|---|
| The server (`src/relay/still_there.rs`) | 60 s in which they said nothing (`quiet_ask_secs`) | 60 s (`quiet_answer_secs`) | Closes it: off the list of who is here and out of calls; their place in the shared world is held for `reconnect_grace_secs` as after any dropped line |
| The server, somebody in the shared world | its pings every 2 s (section 22) count as asking | the same | the same |
| The app (`src/net/ws_client.rs`) | 45 s in which nothing went out, or nothing came in | 15 s | Dials again after 0.75 s |

- The question is a WebSocket ping, which every browser and WebSocket library answers by itself, so the website needed no change. Anything at all
  that comes is an answer.
- The app asks sooner than the server, so the server hears from an app in use without asking. That matters on a slow line, where the server's
  question waits behind everything else it is sending.
- A minute is less than what the strictest routers, and services that stand in front of a server, allow a quiet line.
- When the line drops while somebody is in the shared world, the app takes the other people and the pieces the server keeps out of its world,
  dials, joins again, and the server puts them where they were. That is a second or two of an emptier world.

**Left open.** Keeping that world standing for those two seconds instead of taking it down and up again. A phone that runs the app with no window
is woken by the question once in 45 seconds.

## 26. A whole ring, and everybody to one square (measured 2027-01-01)

The operator: "Well, we're not running a single ship at full human player capacity. But, what if we do? The mothership with mostly human players
would be crazy." The ship has 32,010 homes, 16,005 a ring. So the load test learned to fill a whole ring (`--all-round`: every person walks at a home of
their own, one in five homes of the first ring, from one side of the ring to the other) and then to send everybody to the town square at once (`--to-square 18`, 18 m
a second, so the last arrive after eight minutes). One home in ten on both rings would be the same 3,200 people with half as many near each: this is the
harder one. (Nobody can live on the second ring yet.)

**What came of it**, with the server on 2 of a GitHub computer's 4 cores. Position age is how old somebody's place is when it reaches another person,
in milliseconds: middle / latest 5 of 100 / latest 1 of 100.

| People | The server's computer | In | At home, all round the ring | All of them in one square | To everybody there | Memory | GitHub run |
|---|---|---|---|---|---|---|---|
| 3,200 | quick (AMD EPYC 9V45) | all | 58 / 150 / 224 | 275 / 527 / 719 | 1,083 Mbit/s | 3.1 GB | 53190626533 |
| 1,600 | slower (AMD EPYC 9V74) | all | 37 / 72 / 95 | 85 / 163 / 211 | 421 Mbit/s | 1.3 GB | 53193614176 |
| 3,200 | slower (AMD EPYC 9V74) | 2,949; 80 had no answer | 4,226 / 10,700 / 12,300 | 567 / 1,057 / 1,245 | 628 Mbit/s | 2.8 GB | 53193610830 |
| 3,200, with the first fixes below | middling (Intel Xeon 8573C) | all | 70 / 242 / 400 | 441 / 797 / 973 | 952 Mbit/s | 2.6 GB | 53194293805 |
| 3,200, with every fix below | slower (AMD EPYC 9V74) | all | 69 / 217 / 339 | 356 / 643 / 767 | 1,006 Mbit/s | 2.5 GB | 53198072897 |

- **Nobody lost their connection** in any of them, and nobody was put back.
- **With 1,600 people everything is on time**, at home, on the way and in the square.
- **3,200 is what two cores can just carry.** At home that is fine. In one square their steps are a third to half a second old, which one sees.
- **Before the fixes a slower computer did not carry them.** Once its cores are full, whatever waits for a turn waits behind all the rest, so it does
  not get a little late but seconds late at once. It let nobody more in from that moment (section 22), and a minute later it was back to half a second.
- **The line:** 2.5 KB a second for each person at home, 43 in the one square.

**What gives way first is the world's one lock** (joining, building, trading, the crew's clock, and saving take turns at it), then the cores,
then the line. Under the lock, much of the work went past everybody aboard each time it was done, so twice the people made each of these twice as long:

| What takes the lock, for how long each time | How often | 1,600 people | 3,200 people | 32,010, if it goes on like that | 3,200 people, now |
|---|---|---|---|---|---|
| The world's clock | 20 a second | 2 to 3 ms | 5 to 6 ms | 50 to 60 ms, and there are only 50 | 1 ms, however many there are |
| Saving the world | every 30 s | 190 ms | 430 to 970 ms | 4 to 10 s | 8 ms, however many there are |
| The check of what is built | every 5 s | 50 to 60 ms | 140 to 150 ms | 1.5 s | 2 ms at a time, 100 in all |
| Who sees which plots, on the way to the square | up to 10 a second | 19 ms | 52 ms | 0.5 s | 7 ms |
| Who is still in the world | once a second | 7 to 10 ms | 25 ms | 250 ms | 8 ms |
| Giving out a home | each newcomer | 7 to 11 ms | 25 ms | see 6 below | 18 ms |
| Somebody comes in | each person | 2 to 4 ms | 9 ms | | 6 ms |

(All on the AMD EPYC 9V74, so that they can be compared. The times are by the clock, so some of each is waiting for a core.)

So a full ship would have stood still. What was changed is BUG-928 in [BUGS.md](../BUGS.md). BUG-929 came out of the same runs: whoever signed out made the server send
everybody the list of who is in voice.

**What still grows with everybody aboard**, and has to be looked at before a ship is full:

1. **One chat channel that everybody reads.** Every line goes to everybody: with 3,200 people 21 to 27 Mbit/s, with ten times as many, writing as much each, a
   hundred times that: more than the people's own movement. Done: section 27, with a channel for each place ([place channels](chat-channels.md)).
2. **Everybody in one square.** Each is sent all the others, so it grows with the square of the people. 32,010 in one place is not possible on any machine:
   each has to be sent the nearest and the rest less often, or not at all. Done: section 27.
3. **The pieces people build:** a ship held 4,096 of them, which is one for every eight homes. Done: section 27.
4. **Coming in.** The line lets some 16 people a second in, so a full ship takes 35 minutes to fill. Each is sent 150 KB to begin with.
5. **The look ten times a second at who stands where, for an attack on the ship:** 1 ms with 3,200 people, so 10 with 32,010. Nobody waits for it but whoever wants
   the world alone.
6. **Moving in for the first time.** Giving out a home goes past every home of the ring a few times, 18 ms each. At 16 newcomers a second that is over a quarter of
   the lock's time, for as long as the line of newcomers lasts. Whoever has a home already does not cost that.
7. **Everybody on a journey at once.** Which plots each of them has in view is looked at again every 25 m. With 3,200 on their way that took 6 hundredths of
   the lock's time, so with 32,010 it would take six tenths.

**What one full ship needs** is worked out from this in [servers by region, section 4](../reference/research/2027-01-01-servers-by-region/README.md): 36 to 45 cores, 16 to 32
GB of memory and a line of 5 Gbit/s, once the first three of these are dealt with. It is an estimate: nothing above 3,200 people was measured.

The same again: `gh workflow run load-test.yml -f steps=3200 -f rate=14 -f homes=3180 -f columns=256 -f all_round=true -f to_square=18 -f cores=2 -f crowd_threads=2 -f world_people=100000`.
Always against a server of its own on the same computer.

## 27. Room for a full ship: the nearest, a readable room, and what people build (built 2027-01-01)

The first three points that section 26 named as growing with everybody aboard.

**Everybody gets the nearest.** Until now each person in a square was sent everybody else in it, all equally often but for the nearest 32: with 3,200
there 5,580 rows a second each, and that again for each of the 3,200. Now (`data/ship/shared_world.ron`, `delivery`):

| Those nearer to you | Their steps come |
|---|---|
| the nearest 8, within 25 m | each one, some 15 a second |
| the next 24, up to 80 m | 7 a second |
| up to the 120th | every 0.6 s, as everybody did |
| up to the 400th | every 1.2 s |
| up to the 1,000th (`most_in_view`) | every 2.4 s |
| further | not at all, and they are not drawn |

So with more than a thousand in one place nobody is sent more, however many come: some 930 rows a second. With up to 120 people near, nothing is different. Whoever is at the edge
goes only when a quarter more than the thousand are nearer, so nobody flickers in and out; the crew are not counted and stay.

**Who somebody is, is said once.** In a square where everybody walks about, some 90 others a second come among each person's nearest thousand, and as many go: in
the densest crowd the thousand reach about 20 m, and the quarter more only 2 m further, which is two steps. With a word for each (500 bytes for who they are and how they look, 90 for their going) that was
1.4 Gbit/s for 3,200 people, 33 times their steps. So whoever the crowd takes out of view goes as a number in the message of steps (three bytes), the app
keeps in mind who they are, and they are back with their next step (14 bytes). The server keeps in mind whom each app knows (`View::met`, four bytes each) and
says it whole again when it changed meanwhile, when they really left the view, and when that app's connection missed something. At most 64 new people a beat
are told of, the nearest first (`meets_a_beat`), so coming into a full square is half a second of messages and not half a megabyte at once.

The app
draws somebody as much later as their next step may take (section 21), so those far off in a crowd are drawn up to 2.4 s late. Whoever walks on moves as smoothly as anybody;
whoever turns round at a run is up to 2.5 m from where they went if they are past the 120th nearest, and up to 10 m past the 400th, for a moment (`src/net/sync_pace_tests.rs`).
They catch up a quarter faster than they walk as they come near (`src/net/sync.rs`).

**Measured 2027-01-01** (GitHub's 4-core machine, two of them for the server; 3,200 people who arrive at their homes round the ring and then all walk to one square; runs
53198072897 and 53212069943):

| | Before | Now |
|---|---|---|
| All 3,180 in the one square: age of a position, half / 1 of 20 / 1 of 100 | 356 / 643 / 767 ms | 245 / 464 / 576 ms |
| at its worst on the way there | not kept | 399 / 698 / 821 ms, with 2,762 there |
| the line, all of them there | 1,006 Mbit/s | 216 Mbit/s (340 at its most, while they come) |
| memory | 2,497 MB | 1,786 MB |
| cores | 1.9 of 2 | 2.0 of 2 |
| Everybody at home: age of a position | 69 / 217 / 339 ms | 56 / 137 / 217 ms |

So a crowd is held up by the processor and no longer by the line. In the chat alone, 3,200 people and two lines a second from the room for everybody: 79 ms for a line, 24 Mbit/s.

**A room as fast as one can read** (`src/relay/handlers/room_pace.rs`). Every chat line goes to everybody who is connected. With 32,010 aboard and one
in a hundred writing, that is 25 lines a second and 2.1 Gbit/s, more than all their steps, for a room nobody could follow. Now a room has a share of the line to the
internet, `chat_mbit` in `data/server-config.json` (20):

- While its lines fit into that, everybody has every line. That is 140 lines a second with 50 people, 7 with 1,000.
- Past it, as many go to everybody as fit, and never fewer than two a second. On a full ship that is 180 Mbit/s instead of 2.1 Gbit/s.
- A line past that still goes at once to who wrote it, whom it names and whom it answers.
- Everybody else reads "23 more messages came faster than anybody can read", every ten seconds while it lasts. The room keeps them all, and whoever opens it again has them.
- "Somebody is typing" has a quarter of that share, and is not told at all past it.

A room for each place ([chat-channels.md](chat-channels.md) section 10) is the other half: people who talk in their town's room leave the big one readable. The rooms of the ship,
its two rings and its first town are there.

**What people build** has as much room as the server's memory gives it: a twentieth, a kilobyte each (`memory_for_pieces_percent`), so 200,000 pieces with 4 GB and 1.6 million
with 32. It was 4,096 on any computer. Whatever looked through all of them, at each build and each take-down, finds them at once now
(`standing_pieces.rs`; in the database two indexes). And each person's check of what is built names the plots in their view once a minute, or at once when their
connection missed something, instead of every five seconds: 13 KB each time where something stands on every plot.

**What still grows:**

- **Reactions** go to everybody too: an announcement that 10,000 people answer with a heart is 10,000 messages to each of them. They have to become counts before such a day.
- **The steps themselves come in one by one**, 15 a second from everybody who walks: with a full ship 480,000 messages a second to read, which is most of its 36 to 45 cores. An
  app could send several steps in one message while nobody is near enough to see each of them. Not built; the largest saving left.
- Coming in, giving out homes, and everybody on a journey at once: section 26, points 4, 6 and 7.
The app says the same of itself while the files of the game's world are still coming (the small first download, `src/updater/world_files.rs`).
It asks only when the person presses for a place on the Game page; pressing Play while files are missing waits for the files, and takes no place yet.

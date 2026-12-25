# Tor Onion Service for a HumanityOS relay

**Status:** optional operator infrastructure (2026-08-24). Closes the one
privacy gap the application layer cannot: transport-level IP address exposure.

**Checked against the code 2026-12-16:** `scripts/tor-onion-setup.sh` (the onion door on
127.0.0.1:3212, `tor --verify-config`, `PUBLIC_HOSTS` and `ONION_PORT` in the relay's `.env`) and
the relay's own door (`src/relay/onion.rs`, which refuses an `ONION_PORT` the relay already listens
on) are as this page says. **Again 2026-12-23:** the relay can serve the website itself
(`src/relay/website.rs`), so the onion door can too.

## Why

Everything above the socket is now sealed: messages are end-to-end encrypted,
the server stores no DM social graph, no follows graph, no readable marketplace
or group chat, and presence can be hidden. But any server on the internet sees
the IP address of a socket connected to it in the moment. We don't tie IPs to
identity or retain them (nginx keeps today's log and 2 rotated ones, about 3 days, for fail2ban only), and
that is a real minimization, but it is not zero.

A Tor onion service makes it zero for users who want it. When a user reaches the
relay over its `.onion` address, the relay literally never learns their IP:
Tor's rendezvous circuit means neither end knows the other's network location.
This is the honest answer to "can a wiretap or a hostile operator see who
connected" — over the onion service, there is nothing to see.

This is optional and additive. The clearnet `https://` endpoint keeps working
exactly as before; the onion address is a second door for people who want
transport anonymity, and it costs the operator nothing but a few minutes. A
server without it loses nothing else: no other part of HumanityOS needs Tor.

## Setup (Debian VPS, ~10 minutes)

```bash
sudo scripts/tor-onion-setup.sh          # the onion door on 127.0.0.1:3212
sudo systemctl restart humanity-relay    # so the relay opens it
```

The script first refuses, before changing anything, an onion port the relay
already uses (its `.env`'s `PORT`, 3210 when unset, or `OWNER_PORT`): the relay
would refuse to start with it. Then it installs Tor if it is missing, backs up
`/etc/tor/torrc`, and sets this service's own lines in place: under its
`HiddenServiceDir` it rewrites only the three lines it owns (the virtual port
80, the version, the circuit line), and keeps every other line where it is,
your own options for this service (`HiddenServicePoWDefensesEnabled`,
`HiddenServiceMaxStreams`) and any other onion service included. Without the
service in the file, it adds the block below at the end. Running it again
changes nothing more. It checks the file with `tor --verify-config` the way
Debian's tor service does before every start (putting the backup back if Tor
refuses it), restarts Tor, prints the onion address, and sets `PUBLIC_HOSTS`
and `ONION_PORT` in the relay's `.env` (backed up first). (The first version
of 2026-11-29 deleted every `HiddenService` line after its block, your own and
the next service's; the review found it the same day.) By hand, the block is:

```
HiddenServiceDir /var/lib/tor/humanity/
HiddenServicePort 80 127.0.0.1:3212
HiddenServiceVersion 3
HiddenServiceExportCircuitID haproxy
```

and the relay's `.env` gets `ONION_PORT=3212` (any free port that is not the
relay's `PORT` or `OWNER_PORT`; the relay refuses to start with either, and
with anything that is not a port). Then:

```bash
sudo systemctl restart tor
sudo cat /var/lib/tor/humanity/hostname   # your <56-char>.onion address
sudo systemctl restart humanity-relay
```

Publish that `.onion` address alongside the clearnet URL.

**The onion door (2026-11-29).** `ONION_PORT` opens a listener of the relay's
own, on 127.0.0.1 and nowhere else (it is not configurable, so it never
raises a firewall prompt and nothing from the network reaches it), that takes
only Tor's connections: each must begin with the PROXY protocol line Tor
writes when `HiddenServiceExportCircuitID haproxy` is set, naming the
connection's circuit. Anything else is closed without a word. The relay then
counts each circuit as its own address (next section). The two lines go
together:

- the export line with the onion still pointed at the relay's `PORT` (the
  setup before 2026-11-29): every onion request is answered 400, because the
  relay's own port never reads a PROXY line (on purpose: there it would let
  anyone name any address);
- the onion pointed at `ONION_PORT` without the export line, or a relay
  without `ONION_PORT`: onion visitors reach nothing.

Both fail closed, and the relay's log says "Onion door: 127.0.0.1:3212" at
start when it is open. (Port 3210 is the relay's main listener: its `PORT`.
This page said 8080 until 2026-10-03; until 2026-11-29 it pointed the onion at
3210 itself. Onion services are already end-to-end encrypted by Tor, so TLS in
front of the onion door is not needed.)

Tor reaches the relay over loopback, so the onion service works whether the
relay's main port listens on every interface (the default) or on this machine
only (`BIND_ADDRESS=127.0.0.1` in its `.env`). The second is the tighter setup
when the onion address and nginx are the only ways in; see "Who can connect"
in `SELF-HOSTING.md`.

**The relay must be told the onion name (2026-11-21).** Every signed request and sign-in
names the address the person's app connected to, and the relay refuses a name it was not
given (`src/relay/audience.rs`). Add the address to `PUBLIC_HOSTS` in the relay's `.env`
(no port: Tor's port 80 is the default) and restart the relay; the helper script does this
when it finds `/opt/Humanity/.env` (or `$HUMANITY_REPO/.env`). A connection by the onion
door is never "this computer" or "this local network" to the relay (Tor stands between), so
an onion visitor can use only the relay's public names. (A forwarder pointed at the relay's
main port instead hands every visitor over as this computer: that is why the relay takes no
loopback name unless the dev switch says so.)

## What the user does

Open the relay's `.onion` address in Tor Browser (or any Tor-enabled client).
A user can keep the same identity across the clearnet and onion doors, because
identity is a key, not an account tied to an address, and the relay cannot see
where an onion visitor is.

**The website needs one more step (checked against the code 2026-12-23).**
With the onion pointed at the relay as above, it reaches the relay itself,
which answers `/health`, the API (`/api/...`) and the WebSocket (`/ws`). The
website behind it is a `client/` folder in the folder the relay runs in
(`/opt/Humanity/client` for a server set up by the provision script). That
folder does not exist until you make it, because on such a server nginx
serves the pages from `/var/www/humanity`, so without it Tor Browser gets a
404 at `/`. Lay it out from the repo there (about 700 MB):

```bash
cd /opt/Humanity
bash scripts/sync-web-root.sh "$PWD" "$PWD/client"
```

Since 2026-12-22 the relay finds each page in it by name as nginx does
(`src/relay/website.rs`), so the site's own links work. Run the same line
after every update, or the pages stay the old ones. Nobody has tried the site
in Tor Browser yet, calls least of all: a browser gives a page the microphone
and the camera only where it counts the connection as secure. Tor is not
installed on the VPS today, so nothing live depends on this. (An nginx server
block in front of the onion would also serve the site, but would need nginx's
own PROXY protocol support to keep each circuit's address, and is not set up.)

## Each Tor circuit is its own address to the relay (2026-11-29)

Before the onion door, Tor handed the relay every onion visitor over loopback
with nothing about who they were, so the relay's per-address limits (the flood
defense's sign-in allowance and sockets opening at once, the edge's
per-address allowance, new accounts an hour) counted every onion visitor
together, as one address, and the edge gave that address ten times an
ordinary one's allowance as a trusted proxy's own. None of those limits
refused a member for it, but someone who kept opening sockets through the onion
fast enough could close each onion member's socket before its sign-in
finished.

With `HiddenServiceExportCircuitID haproxy` (tor(1), Debian trixie's 0.4.9.15
package, read 2026-11-28 and 2026-11-29 at
https://manpages.debian.org/trixie/tor/tor.1.en.html), Tor writes one PROXY
protocol version 1 line before each connection, carrying an address in
`fc00:dead:beef:4dad::/96` whose last 32 bits are the circuit's number (the
manual: "We encode the "global circuit identifier" as the last 32-bits of the
first IPv6 address."). The onion door reads that line, and from then on:

- **Every per-address limit counts each circuit on its own**, at an ordinary
  address's allowance (never the trusted proxy's tenfold). A socket can close
  only sockets of its own circuit, so churning sockets on one circuit no longer
  closes another visitor's. A visitor's connections to the onion ride its
  rendezvous circuit, so a circuit is usually one person (and one person may
  hold several over time).
- **Nothing an onion visitor writes changes that**: the door reads no
  forwarding header (`X-Real-IP`, `X-Forwarded-For`), and a PROXY line of the
  visitor's own after Tor's is a broken request. The relay's main port never
  reads a PROXY line at all, and an address in Tor's range arriving there (a
  header, a network that routes the range) counts as no address of its own.
- **Views and downloads on the Files page, and the copyright form's three
  reports a day,** still count every onion visitor as one person (a new circuit
  is a click in Tor Browser, so counting each would let one visitor count again
  and again, or spend the whole server's 100 reports a day in 34 circuits).
- **What a circuit being cheap means**: one Tor client can make many circuits,
  and each is a fresh address: a fresh sign-in allowance, eight sockets
  opening, a hundred new accounts an hour (each past the fifth with a short
  calculation). A Tor client already gets something like
  it at the server's ordinary address through Tor's exits, each exit its own
  address, but there it runs out at the number of exits, and circuits do not
  run out. Every table that counts by address has a cap, and the room
  kept for known members and the allowances by key (the flood defense's
  layers 2 and 3) never look at an address. Tor's own lever against a flood of
  circuits is `HiddenServicePoWDefensesEnabled`, which the manual describes as
  "proof-of-work based service DoS mitigation"; the setup script does not turn
  it on (an operator under a circuit flood may).

The full reasoning, figures and threat model are in
`docs/design/flood-defense.md`, sections 5, 6 and 13, and at the top of
`src/relay/onion.rs`.

## Honest limits

- The onion service protects the connection to THIS relay. Federated servers a
  user's data reaches by other paths are separate.
- Running Tor on the VPS adds a background daemon; it is lightweight but it is a
  moving part to keep patched.
- Onion latency is higher than clearnet. That is the trade for location privacy;
  most chat interactions are well within tolerance.
- This does not anonymize the operator or the server, only the users connecting
  in over the onion address.

## GUI-first debt

Surfacing the `.onion` address in the app (Server Settings, and the launcher's
server-detail pane) so users can copy it without SSH is tracked in
`docs/design/in-app-ops.md`. The relay could read
`/var/lib/tor/humanity/hostname` through the sudo-gated system bridge and expose
it as a read-only server-info field.

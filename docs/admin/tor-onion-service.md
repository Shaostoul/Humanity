# Tor Onion Service for a HumanityOS relay

**Status:** optional operator infrastructure (2026-08-24). Closes the one
privacy gap the application layer cannot: transport-level IP address exposure.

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

This is opt-in and additive. The clearnet `https://` endpoint keeps working
exactly as before; the onion address is a second door for people who want
transport anonymity, and it costs the operator nothing but a few minutes.

## Setup (Debian VPS, ~10 minutes)

```bash
sudo apt-get install -y tor
```

Add to `/etc/tor/torrc`:

```
HiddenServiceDir /var/lib/tor/humanity/
HiddenServicePort 80 127.0.0.1:3210
HiddenServiceVersion 3
```

(Port 3210 is the relay's local listener: its `PORT`, default 3210. This
page said 8080 until 2026-10-03, and so did the helper script's default,
which would have pointed the onion at a port nothing listens on. If you
terminate TLS at nginx, point the onion service at nginx's plain-HTTP upstream
instead; onion services are already end-to-end encrypted by Tor, so a second
TLS layer is optional.)

Tor reaches the relay over loopback, so the onion service works whether the
relay listens on every interface (the default) or on this machine only
(`BIND_ADDRESS=127.0.0.1` in its `.env`). The second is the tighter setup
when the onion address and nginx are the only ways in; see "Who can connect"
in `SELF-HOSTING.md`.

```bash
sudo systemctl restart tor
sudo cat /var/lib/tor/humanity/hostname   # your <56-char>.onion address
```

Publish that `.onion` address alongside the clearnet URL. The
`scripts/tor-onion-setup.sh` helper does the above and prints the address.

**The relay must be told the onion name (2026-11-21).** Every signed request and sign-in
names the address the person's app connected to, and the relay refuses a name it was not
given (`src/relay/audience.rs`). Add the address to `PUBLIC_HOSTS` in the relay's `.env`
(no port: Tor's port 80 is the default) and restart the relay; the helper script does this
when it finds `/opt/Humanity/.env` (or `$HUMANITY_REPO/.env`). Tor reaches the relay over
loopback without the visitor's address, so every onion visitor looks like this computer:
that is why the relay takes no loopback name unless the dev switch says so.

## What the user does

Open the relay's `.onion` address in Tor Browser (or any Tor-enabled client).
A user can keep the same identity across the clearnet and onion doors, because
identity is a key, not an account tied to an address, and the relay cannot see
where an onion visitor is.

**Known gap: the website does not load over this setup yet (checked
2026-10-03).** With the onion pointed at port 3210 as above, it reaches the
relay itself, which answers `/health`, the API (`/api/...`) and the
WebSocket (`/ws`), but not the website. The site's pages are served by nginx
from `/var/www/humanity`, and the relay's own fallback serves a `client/`
folder beside its working directory (`/opt/Humanity/client`), which does not
exist on the VPS, so Tor Browser gets a 404 at `/`. Until the onion points at
an nginx server block that serves the site and passes `/api` and `/ws` to
3210, or the relay is given a `client/` copy of `web/` (what
`CONTRIBUTING.md` describes for local use; not yet tried over Tor), the onion
door is for programs that talk to the API, not for a person in Tor Browser.
Tor is not installed on the VPS today, so nothing live is broken; this note
exists so it is not switched on in the belief that the page works. (Changing
the port from 8080 to 3210 on 2026-10-03 made the onion reach the relay at
all; it did not close this gap.)

## Every onion visitor is one address to the relay (checked 2026-11-28)

Because Tor hands the relay each visitor over loopback with nothing about who
they are, the relay's per-address limits (the flood defense's sign-in
allowance and sockets opening at once, and the edge's per-address allowance)
count every onion visitor together, as one address. Since 2026-11-28 none of
those limits refuses a member for it: a spent allowance asks for a short
calculation, and an address with too many sockets opening closes its own
oldest one. But someone who keeps opening sockets through the onion fast
enough can still close each onion member's socket before its sign-in
finishes, for as long as they keep it up; visitors by the server's ordinary
address are not affected. The full reasoning and figures are in
`docs/design/flood-defense.md`, section 5.

**The next step, not built yet: an address per Tor circuit.** Tor can tell
the relay which circuit each connection came by: the torrc option
`HiddenServiceExportCircuitID haproxy` (tor(1), Debian trixie's 0.4.9.15
package, read 2026-11-28 at
https://manpages.debian.org/trixie/tor/tor.1.en.html) makes Tor write a PROXY
protocol version 1 line before each connection, carrying an address in
`fc00:dead:beef:4dad::/64` whose last 32 bits are the circuit's number. Using
it needs that line in the torrc beside `HiddenServicePort`, something in front
of the relay that reads the PROXY line (an onion listener of the relay's own,
or nginx with its PROXY protocol support passing the address on as the header
the relay believes from a trusted proxy), and the relay counting that range by
the whole address rather than by its /64. Until it is built, do not add the
option: the relay would read the PROXY line as a broken request.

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

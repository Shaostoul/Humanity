# The call forwarder and our own STUN

**Checked against the code 2026-12-16:** the three files named below, every setting in the
Settings section and the later ones (`TURN_*`, `HUMANITY_CALL_*`, `HUMANITY_TURN_TLS_DOMAIN`), the
default port 3478 (`call_forwarder.rs` `DEFAULT_PORT`) and `scripts/provision-vps.sh`'s
`HUMANITY_OPEN_CALL_PORT` switch are as this page says. What the live servers carry was not
re-checked from here.

Since 2026-10-09 the relay answers STUN itself and carries calls and voice rooms through
itself, on one UDP port (3478 by default). People in a call then see only the server's
address, never each other's, and nobody asks Google for their own address any more. The
design is `docs/design/blocking-and-safe-mode.md` sections 7 and 10f; the code is
`src/relay/call_forwarder.rs`, `src/relay/call_credentials.rs` and `src/relay/stun_wire.rs`.

## Opening the port (the operator's decision)

**Opened on both live servers on 2026-11-20** (operator: "Let's get that open"): united-humanity.us and public.guide each carry `HUMANITY_OPEN_CALL_PORT=1` in `/opt/Humanity/node.env` and the rule in `/etc/nftables.conf`, and each names itself in `TURN_PUBLIC_HOST` (BUG-322: without it a relay told callers to use united-humanity.us; since the fix it offers no forwarder at all). Checked from outside with a STUN Binding request to UDP 3478. `just brief`'s SERVERS row (`just server-upkeep`) warns when a server's call port is open and its `.env` names no `TURN_PUBLIC_HOST`.

**Until you open it, nothing listens publicly.** The relay listens on UDP 3478, but the
firewall that `scripts/provision-vps.sh` writes lets in only TCP 22, 80 and 443, so the
port is closed to the internet and calls cannot use the forwarder yet (the apps say "this
server is not set up for that yet").

The exact command, on the VPS as root:

```bash
echo 'HUMANITY_OPEN_CALL_PORT=1' >> /opt/Humanity/node.env && bash /opt/Humanity/scripts/provision-vps.sh
```

The `node.env` must also name the node's domain and mail address (`HUMANITY_DOMAIN`,
`HUMANITY_CERT_MAIL`): since 2026-11-28 the script has no built-in identity and refuses to start
without them. The project's own two servers keep their domain in the repo, `ops/vps/node.env.<server>`
(it already carries the open call port); the mail line is set on each server by hand, since a
personal address never goes into the repo.

The provision script then writes `udp dport 3478 accept` into `/etc/nftables.conf`, loads
it, and checks at the end that the rule is there and that the relay, and nothing else,
listens on UDP 3478. Because the rule lives in the script's own firewall definition, it
survives a reboot and every later provision run.

To open it at once without re-running the whole script (it lasts until the next reboot or
provision run, so do the line above as well):

```bash
nft add rule inet filter input udp dport 3478 accept
```

To close it again:

```bash
sed -i '/^HUMANITY_OPEN_CALL_PORT=/d' /opt/Humanity/node.env && bash /opt/Humanity/scripts/provision-vps.sh
```

Before opening it, the refusal checks should pass on the code being deployed:
`cargo test --features relay --no-default-features --lib call_` (the forwarder, its
credentials, and the test that listens at outside addresses and proves nothing is sent to
them). On the box, `ss -Hulnp 'sport = :3478'` should show one line, the HumanityOS relay.

## Why this is not the 2026-08-07 incident again

That incident was coturn with a static password from the public repo, which let anyone
relay traffic to any address on the internet (`docs/INCIDENT-PLAYBOOK.md`). This forwarder
cannot send to an address a client names:

- Relayed addresses are virtual: the server's IP with a port that is never bound.
- A permission, a channel or a Send is accepted only toward another live allocation of the
  same voice room or call. Anything else is refused, and the data goes to that allocation's
  own client, inside the relay.
- Credentials come only over the signed-in socket, to someone in that room or call, for
  that room only, from a secret made when the relay starts and never stored. A restart ends
  every credential.
- Answers to strangers (STUN, challenges, errors) are limited to 20 a second per address
  and 1,000 a second in total, and are never much larger than the request.

## Settings

| Setting | Default | What it is |
|---|---|---|
| `TURN_PORT` | 3478 | The UDP port. The provision script sets it from `HUMANITY_CALL_PORT`. |
| `TURN_BIND` | the relay's `BIND_ADDRESS` | The address the port is bound to. A development relay on 127.0.0.1 keeps the forwarder on 127.0.0.1 too (no firewall prompt on Windows). A value that is not an IP address stops the forwarder (never widens it). |
| `TURN_PUBLIC_HOST` | `TURN_SERVER_HOST`, else the bind address if it is one address, else none: the forwarder is not started | The host the apps are told to reach. Its IPv4 address is the IP of every relayed address. The provision script sets it from `HUMANITY_CALL_HOST` (default the node's domain). A server bound to every interface (`0.0.0.0`) with neither setting does not know its own name, so it opens no call port, its calls say "this server is not set up for that yet", and its log says `Call forwarder NOT started` and names this setting. Until 2026-11-20 it told callers to use united-humanity.us instead, whose forwarder refuses other servers' credentials (BUG-322). |
| `HUMANITY_OPEN_CALL_PORT` | 0 | In `node.env`, read by the provision script only: 1 lets UDP `TURN_PORT` through the firewall. |
| `TURN_TLS_HOST` | none: calls over TLS are not offered | The name callers reach the forwarder by over TLS on port 443 (such as `turn.united-humanity.us`), offered as `turns:<name>:443?transport=tcp`. Set, the relay also takes TURN over TCP on 127.0.0.1 (`TURN_TCP_PORT`) for nginx to pass to. A value that is not a host name (an IP address, no dot) is refused and the relay says so in its log. The provision script sets it from `HUMANITY_TURN_TLS_DOMAIN`. Section "Calls over TLS on port 443" below. |
| `TURN_TLS_PORT` | 443 | The port the `turns:` address names: where nginx's front door listens. |
| `TURN_TCP_PORT` | `TURN_PORT` | The relay's TURN-over-TCP listener, always on 127.0.0.1 (never reachable from outside: nginx is its one door). |
| `HUMANITY_TURN_TLS_DOMAIN` | none | In `node.env`, read by the provision script only: the TURN name (it must point to the server in DNS; it is added to the certificate). |

The forwarder starts only when the owner offers voice (`features.voice` in
`data/server-config.json`); with voice off the port is not opened at all and
`call_credentials` is refused like any voice message. If the port is taken by another
program, the relay keeps running without the forwarder and says so in its log.

Limits (constants in `src/relay/call_forwarder.rs`): 2,000 allocations in total, 32 per
credential (a browser makes one per person it is connected to and per address it was offered, so
two each since the TLS address, 2026-12-08), 64 per source address,
lifetimes of 10 minutes by default and an hour at most (refreshed by the apps), 8 KiB a
packet and 1.25 MB a second per allocation.

A self-hoster opens the same UDP port on their own firewall or router, the same way.

## Direct calls and the STUN responder (2026-10-22)

Since 2026-10-22 each person chooses how their own calls and voice rooms connect (Settings >
Privacy in the desktop app, Settings > Safety in the web chat; the design is
`docs/design/blocking-and-safe-mode.md` 10p):

- **Private** (everyone's default): only the forwarder's relayed address is offered, as above.
- **Direct**: the person's own addresses are offered too, so two Direct people can talk device to
  device (less of the server's bandwidth, a little less delay). Their app learns its public address
  from **this server's own STUN responder**, which is the same UDP port as the forwarder.
- **Direct, also asking a public service**: as Direct, and a public STUN server the person picks
  (`data/net/call_connection.json`: Google's or Cloudflare's) is asked as well. Your server is not
  involved in that; the person chose to let that company see their address.

Each person's choice covers only their own address. A Direct person still asks this server for
call credentials and still gets an allocation, so a call between a Private person and a Direct
person connects through the forwarder on the Private side. Nothing about the forwarder's rules
changed: it still passes data only between its own allocations of one room or call.

**What it needs from the server: the same one port, nothing more.** The STUN responder answers on
`TURN_PORT` (3478) whenever the forwarder runs, and `/api/turn-credentials` names it
(`stun:<TURN_PUBLIC_HOST>:3478`) only while it does. It answers a Binding request with the address
it came from and nothing else, never larger than the request plus a few dozen bytes, at most 20 a
second per address and 1,000 a second in total. There is no separate switch for STUN: opening the
call port opens both.

Until the port is open, Direct people can still reach each other device to device where their
networks allow it (on one home network, say, or when they also ask a public service), and their
apps tell them the server cannot carry calls yet. Private people's calls still cannot connect.

### The operator's steps to open it (your call; nothing here touches the live servers)

1. Deploy a release that has this change (the version after v0.1543.0 that carries 10p). Check
   the refusal tests on that code first:
   `cargo test --features relay --no-default-features --lib call_`
2. On the VPS, as root, open the port the way the section above describes (it survives reboots
   and later provision runs):
   ```bash
   echo 'HUMANITY_OPEN_CALL_PORT=1' >> /opt/Humanity/node.env && bash /opt/Humanity/scripts/provision-vps.sh
   ```
   The provision script ends by checking that the firewall lets UDP 3478 in and that the relay,
   and nothing else, listens on it; it says `!!` and fails if not.
3. Check on the box: `ss -Hulnp 'sport = :3478'` shows one line, the HumanityOS relay, and
   `curl -s https://united-humanity.us/api/turn-credentials` lists
   `{"urls":"stun:united-humanity.us:3478"}`.
4. Check from outside, from your own PC: in the desktop app choose Settings > Privacy > Calls and
   voice rooms > Direct, join a voice room with someone, and look in
   `%APPDATA%\HumanityOS\logs\game.log` for `WebRTC: learned server-reflexive address ... (via STUN`
   naming the server: that is the STUN responder answering through the firewall. Set it back to
   Private afterwards if you prefer.

To close it again, the same line as above: remove `HUMANITY_OPEN_CALL_PORT` from `node.env` and
run the provision script. Closing it stops calls for Private people and the server's STUN for
Direct people; Direct people on networks that allow it keep reaching each other.

A self-hoster does the same: open UDP `TURN_PORT` on their own firewall or router.

## Files sent device to device

Since 2026-10-12 the same forwarder carries big files sent straight from one person's device to
another's (`docs/design/files-showcase.md`, "Device-to-device big files"). The file never lands on
the server: it passes through the forwarder encrypted, as a call does, and both people see only
the server's address (unless they are friends who both turned on direct connections, when it may
go straight between them). What that means for an operator:

- **It runs only with voice on.** With `features.voice` off the forwarder does not start, a file's
  credentials are refused, and the person sending it is told so in plain words ("its owner turned
  off voice, and the same call relay carries both").
- **Who can get credentials for a file.** Someone holding a file pass for that one transfer (a
  signed permission the SENDER's app puts in its offer, letting the receiver reach the sender for
  that one file, good for at most 7 days), for
  a person this server knows (a registered name, or signed in now). The credentials work for that
  transfer only, and the forwarder passes packets only between the two people's allocations of it.
  A pass is not the other person's consent to be sent anything: what bounds use is the next two
  limits.
- **A day amount per person.** Each role has `max_forwarded_mb_per_day` ("Forwarded a day" in the desktop
  app's Server settings, Roles; the website has no Roles editor). Default 2048 MB for every
  role; 0 = no limit, the built-in Admin role's default. The forwarder counts what each person's file
  allocations send in a UTC day and stops passing their file traffic past it until the next day.
  Calls and voice rooms are never counted. The count lives in memory: a restart starts the day
  again.
- **At most 32 file allocations per person at once** (`MAX_FILE_PER_PERSON`), across all their
  devices. One connection between two people carries any number of files, and a browser takes one
  allocation per address the server offers (UDP, and TLS where offered), so this is 16 people
  sending to or receiving from them at the same moment.
- Asking for credentials of any kind counts toward 20 a minute per person, refused requests
  included.

## Calls over TLS on port 443 (2026-12-08)

Some networks block UDP, or let nothing out but web traffic (TCP to port 443): some phone plans,
captive portals, school and office Wi-Fi. A call from such a network cannot reach UDP 3478. Since
2026-12-08 the same forwarder can also be reached as **TURN over TLS on port 443**, the way every
browser and the desktop app can speak TURN (RFC 8656 section 3.1). Why this shape and not another,
with the sources: `docs/reference/research/2026-12-08-calls-over-443/README.md`.

**How port 443 is shared.** nginx's stream module listens on 443 and reads the name each TLS
connection asks for, without decrypting it (`ssl_preread`). `turn.<domain>` goes to a second
stream server on 127.0.0.1:5349, which ends the TLS with the site's certificate and passes plain
TURN over TCP to the relay on 127.0.0.1:3478 (`src/relay/call_stream.rs`); every other name goes
to the website's http blocks, which listen on 127.0.0.1:8443. Each hop adds a PROXY protocol header
naming the caller, so the website and the relay see real addresses, not 127.0.0.1. The files:
`scripts/nginx/humanity-stream.conf` (the front door), `scripts/nginx/humanity.conf` and
`scripts/nginx/git.united-humanity.us.conf` (their https blocks on 127.0.0.1:8443), and
`scripts/provision-vps.sh` (installs all of it; `HUMANITY_TURN_TLS_DOMAIN`).

**Who uses it.** The relay offers the `turns:` address after its UDP addresses. Browsers try every
address at once and prefer UDP when both work; the desktop app tries UDP first and opens the TLS
route after three seconds without an answer. Over the TLS route both apps say so once ("your call
goes through the server over a web connection instead"), and the call bar keeps the line. The
sound may lag a little more: TCP holds back the packets behind a lost one.

**The cost** (computed, to be measured once it runs): about 30% more bandwidth than the same call
over UDP (about 94 kbit/s each way per caller instead of 73) and an estimated 0.1% of one core per
caller for nginx's TLS and the extra system calls. At most 4,000 stream connections at once and 64
per caller address (`call_stream::MAX_CONNECTIONS`, `MAX_PER_IP`); an idle one closes after two
minutes.

### Turning it on (the operator's steps; a dispatched agent only reads the servers)

**Live on united-humanity.us since 2026-12-09** (done by hand, step 4, and checked from outside as below:
the turn host answers a STUN Binding over TLS on 443). public.guide follows releases, so it gets the relay
that reads `TURN_TLS_HOST` with the next release, and then these steps. Two lessons from that day: the
front door first failed `nginx -t` with "could not build map_hash" (fixed in the repo: `map_hash_bucket_size
64;` in the stream block), and united-humanity.us's live `sites-available/humanity` has drifted from
`scripts/nginx/humanity.conf`, so only its two `listen 443 ssl;` lines were changed there (to the four lines
the repo file uses), never the whole file copied.

Nothing in this section is live on a server until someone does these steps on it. It changes how the
whole website reaches nginx, so do it in a quiet moment, from a shell that stays open, with the
rollback below at hand.

1. **DNS (the operator, at the domain registrar):** an A record `turn.united-humanity.us` →
   203.161.61.222 (and `turn.public.guide` → 208.113.211.244 for the second server). Wait until
   `nslookup turn.united-humanity.us` answers from outside.
2. **The relay binary** must be from this change or later (it reads `TURN_TLS_HOST`): the deploy
   that ships it.
3. **On the server, as root:** add the name to the node's settings and run the provision script,
   which installs `libnginx-mod-stream`, adds the name to the certificate (stopping nginx for about
   30 seconds while certbot answers on port 80, then switching renewals back to webroot through
   the running nginx, so later renewals never stop it), installs the front door and the moved https blocks,
   sets `TURN_TLS_HOST` in the relay's `.env`, and checks the result:

   ```bash
   echo 'HUMANITY_TURN_TLS_DOMAIN=turn.united-humanity.us' >> /opt/Humanity/node.env && bash /opt/Humanity/scripts/provision-vps.sh
   ```

   On united-humanity.us the git mirror's site (`/etc/nginx/sites-available/git.united-humanity.us`,
   not installed by the script) must move behind the front door in the same step, or nginx cannot
   take port 443 (the script's assertions name it): copy `scripts/nginx/git.united-humanity.us.conf`
   over it before the script's `nginx -t`, or re-run the script after copying it. Then
   `systemctl restart humanity-relay` if the script left the relay running from before (it reads
   `TURN_TLS_HOST` at start).
4. **By hand instead of the whole script** (the same changes, each checked): back up
   `/etc/nginx`; `apt-get install -y libnginx-mod-stream`; `systemctl stop nginx`,
   `certbot certonly --standalone --expand --cert-name united-humanity.us -d united-humanity.us -d
   chat.united-humanity.us -d turn.united-humanity.us`, `systemctl start nginx`; install the three
   nginx files (the stream file to `/etc/nginx/humanity-stream.conf`, with
   `include /etc/nginx/humanity-stream.conf;` appended to `/etc/nginx/nginx.conf`); `nginx -t`;
   `systemctl reload nginx`; `certbot reconfigure --cert-name united-humanity.us --webroot
   --webroot-path /var/www/letsencrypt -n` (after the reload, so the new port-80 server answers its
   test: the `--expand` wrote standalone back into the renewal file, and a standalone renewal would
   need nginx stopped); add `TURN_TLS_HOST=turn.united-humanity.us` to `/opt/Humanity/.env`;
   `systemctl restart humanity-relay`.

### Checking it from outside

- The website still answers, and still sees visitors' addresses:
  `curl -sSI https://united-humanity.us/ | head -1` (200), and the next line in
  `/var/log/nginx/access.log` names your own address, not 127.0.0.1.
- The certificate names the TURN host:
  `openssl s_client -connect turn.united-humanity.us:443 -servername turn.united-humanity.us </dev/null 2>/dev/null | openssl x509 -noout -ext subjectAltName`.
- The relay offers the address: the credentials a call gets carry
  `turns:turn.united-humanity.us:443?transport=tcp` (the website's console:
  `requestCallCredentials({ call: '<a key>' })` while in a call, or the relay's log line
  "Call forwarder also takes TURN over TCP on 127.0.0.1:3478").
- A TURN answer over TLS from outside: `printf '\x00\x01\x00\x00\x21\x12\xa4\x42123456789012' | openssl s_client -quiet -connect turn.united-humanity.us:443 -servername turn.united-humanity.us 2>/dev/null | head -c 20 | od -An -tx1`
  prints a reply beginning `01 01` (a STUN Binding success).
- On the server: `ss -Htlnp 'sport = :443'` shows nginx; `ss -Htlnp 'sport = :3478'` shows the relay on
  127.0.0.1 only; the provision script's assertions pass.
- A real call: a phone on mobile data with Wi-Fi off calls a computer on a network that blocks UDP
  (or a laptop with UDP blocked in its own firewall for the test); the call connects and the call bar
  says it goes over a web connection.

### Rollback

`cp` the backed-up `/etc/nginx` files back (or check out the previous `scripts/nginx/` files and
remove the `include /etc/nginx/humanity-stream.conf;` line from `nginx.conf`), `nginx -t`,
`systemctl reload nginx`; remove `TURN_TLS_HOST` from `/opt/Humanity/.env` and
`HUMANITY_TURN_TLS_DOMAIN` from `node.env`; `systemctl restart humanity-relay`. Calls over UDP work
throughout; only the TLS route goes away.

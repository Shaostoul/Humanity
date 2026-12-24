# Protecting the one public server from a large DDoS (read 2026-12-23)

The question: what should a small, non-commercial, open-source project with one main server do about
a large flood of traffic (a DDoS) before it publicly invites people? What the relay already does
against floods is in [flood-defense.md](../../../design/flood-defense.md) sections 1 to 6. This scan
is about the part it cannot do: traffic big enough to fill the server's line or make the host cut it
off. It is a record of what was read on 2026-12-23, not a decision. Nothing was changed, and no
server was contacted, scanned or tested.

How to read this scan:

- **Provider pages are summarised in plain words**, with the address and the date, as the other
  scans do; their exact wording lives at the address. One sentence is quoted, in section 1.
- **robots.txt was read before the pages on each host.** `us.ovhcloud.com` disallows Anthropic's
  crawler, so it was not read (the worldwide `www.ovhcloud.com` allows it). Vultr's and Namecheap's
  product pages answered 403 to the fetch, so those pages are unread.
- **Prices are list prices on the day read**, without tax. "From" prices may need a longer term.

## 0. The short answer

1. **The first defence is where the server sits.** Protection that the hosting company includes is
   free or nearly free, shows nobody anything new, works for UDP calls and Tor, and needs no code.
2. **Ask the main server's host two questions before the invitation** (section 4). If it cuts the
   server off under attack, or suspends it when a traffic allowance runs out, move to a host that
   does not, while nothing is on fire.
3. **Keep a written, rehearsed way to rebuild the server elsewhere.** That is the plan for the day.
4. **A proxy that reads the traffic (Cloudflare and the like) stays the last resort.** The operator
   declined Cloudflare on 2026-08-13 ([site-resilience.md](../../../admin/site-resilience.md)). It is the
   only free service read here that claims unmetered cover against both kinds of flood, so the
   choice is written out honestly, but it is his.

## 1. What matters most, found on the way

- **The main server may be suspended by its own traffic.** [site-resilience.md](../../../admin/site-resilience.md)
  says Namecheap took the server down once, so this takes Namecheap to be the main host. Its hosting
  acceptable use policy, VPS section (<https://www.namecheap.com/legal/hosting/aup/>, read
  2026-12-23), says each VPS plan has a monthly traffic limit, extra costs $10 per 100 GB, and at
  the limit "Your account will be suspended until the beginning of the next month." The same policy
  says built-in limits against attacks may interrupt service. Its uptime guarantee
  (<https://www.namecheap.com/legal/hosting/uptime-guarantee/>) does not count attacks on their
  servers as their downtime. The plan's actual allowance is not in the repo. For scale: 200 people
  at 74 KB/s is about 53 GB an hour.
- **The server's address is already public.** It is written in several files of the public repo, in
  git history, in DNS, and it is handed to every caller by the call forwarder. Hiding it now means
  getting a new one (section 3, e).
- **The incident playbook is out of date** ([INCIDENT-PLAYBOOK.md](../../../INCIDENT-PLAYBOOK.md),
  "DDoS in progress"): it says the longer-term step is a Cloudflare proxy, which was declined, and it
  uses `iptables` on a server set up with `nftables`. Corrected the same night (`iptables` isn't even
  installed there).

## 2. The comparison

"Big flood" means traffic that fills the line (network and transport layers). "Clever flood" means
many real-looking web requests or sign-ins (application layer).

| Choice | Cost a month | WebSocket at our volume | Who can read public chat and account traffic | Stops a big flood | Stops a clever flood | Calls (UDP) | Tor | Set up | Undo |
|---|---|---|---|---|---|---|---|---|---|
| (a) Host's included protection | $0, or the price of a new host | Yes | Same as today (the host owns the machine) | Yes, up to the host's limit | No | Covered at network level | Unchanged | 0 to half a day | Move back |
| (b) Cloudflare free proxy | $0 | Offered; no volume term found | Cloudflare, all of it | Yes | Partly | No | Works, with Onion Routing on | A day with preparation | Switch records to DNS only |
| (c) Bunny | $0.01/GB, $1 minimum | Yes, priced | Bunny, all of it | Claims yes | Partly | No | Not checked | A day with preparation | Point DNS back |
| (c) Fastly, open-source programme | $0 if accepted | A paid add-on | Fastly, all of it | Claims yes | Partly | No | Not checked | Weeks (application) | Point DNS back |
| (c) Deflect | $0 if eligible | Not said | eQualitie, all of it | Claims yes | Partly | No | Not checked | Days (sign-up) | Point DNS back |
| (c) Project Galileo | $0 if sponsored | Offered; no volume term found | Cloudflare, all of it | Yes | Better than free | No | As Cloudflare | Weeks | As Cloudflare |
| (d) Cloudflare Spectrum | Enterprise add-on for HTTPS | Carries TCP | Only encrypted bytes | Yes | No | Enterprise only | Unchanged | Not realistic | Point DNS back |
| (d) Own pass-through VPS | From about $4.54 | Yes | Only encrypted bytes | Only if its host does and the origin is hidden | No | Needs extra, unproven work | Unchanged | A day or two | Point DNS back |
| (e) Rebuild and switch when attacked | $0 until used | Yes | Same as today | As the new host does | No | Comes back with the server | Onion keys can move | Rehearsal, an afternoon | Point DNS back |
| (f) Several federated servers | A second server's price | Yes | Each server's owner | Only spreads the harm | No | Each server's own | Unchanged | Done in part | Nothing to undo |

## 3. The choices, one by one

### (a) Protection included by the hosting company

Ask or look up, at any host: Is DDoS filtering included, for this product and this location? Up to
what size? What happens past it (a "null route" or "blackhole" throws away ALL traffic to the
address, real people included) and for how long? Are UDP and long-lived connections affected? Is
there a traffic allowance, and what happens when it runs out? Does it cover the application layer
(usually not)?

| Host | What its own pages say (read 2026-12-23, summarised) | Page |
|---|---|---|---|
| Namecheap | Nothing found promising filtering for a VPS. Traffic is limited by plan; see section 1. Product and guide pages unread (403). | pages in section 1 |
| OVHcloud | Anti-DDoS on every product by default at no extra cost, multi-terabit, for as long as the attack lasts. VPS from $4.54 (2 cores, 4 GB, 500 Mbit/s) and $8.50 (4 cores, 8 GB, 1 Gbit/s), unlimited traffic except in Asia-Pacific. Application attacks need something more. | <https://www.ovhcloud.com/en/security/anti-ddos/>, <https://www.ovhcloud.com/en/vps/> |
| Hetzner | Automated protection free for all customers. Cloud servers in the EU include 20 TB of outgoing traffic (0.5 to 5 TB elsewhere); more is billed, not cut off. | <https://www.hetzner.com/unternehmen/ddos-schutz/>, <https://docs.hetzner.com/cloud/billing/faq/>, <https://docs.hetzner.com/robot/general/traffic/> |
| DreamHost | VPS pages list automatic, always-on protection against volumetric attacks and unmetered bandwidth. No size or null-route policy found. From $8.99 for 3 months, then $15.99. | <https://www.dreamhost.com/hosting/vps/> |
| Vultr | An add-on at $10 per server per month, 10 Gbit/s of capacity, network and transport layers only. | <https://docs.vultr.com/ddos-protection>, <https://docs.vultr.com/support/platform/billing/how-much-does-ddos-protection-cost> |
| DigitalOcean | Free and always on, network and transport layers only. Past its capacity it blackholes all incoming traffic to the address until the flood drops. | <https://docs.digitalocean.com/platform/ddos-protection/> |

WebSocket, UDP and Tor: an ordinary VPS carries all three; no term read here forbids a chat and game
server. Undo: it is just a server.

### (b) Cloudflare's free plan as a proxy

- **Cost and cover:** unmetered DDoS protection at network and application layers on all plans
  (<https://developers.cloudflare.com/ddos-protection/about/>).
- **What it sees:** everything a browser or app sends the website. It presents its own certificate
  to visitors and opens a second encrypted connection to the server
  (<https://developers.cloudflare.com/ssl/concepts/>). Direct messages stay sealed end to end;
  public chat, account traffic and visitors' addresses do not.
- **WebSocket:** on every plan (<https://developers.cloudflare.com/network/websockets/>). Its servers
  restart at times, dropping connections, and a silent connection is closed. The page shows no volume
  limit. **Unsure:** whether 120 Mbit/s of game traffic over WebSocket on the free plan would ever be
  treated as abuse; no sentence read allows or forbids it.
- **Files:** the CDN terms let Cloudflare limit a site that uses it to serve mostly video, pictures,
  audio or other large files without the paid products
  (<https://www.cloudflare.com/service-specific-terms-application-services/>). Release downloads
  should come from GitHub while proxied.
- **Its discretion:** the general terms let it suspend the service at any time, with or without a
  reason (<https://www.cloudflare.com/terms/>).
- **Not covered:** only web ports are proxied
  (<https://developers.cloudflare.com/fundamentals/reference/network-ports/>), so the call
  forwarder's UDP 3478 goes straight to the server, and so does anything "DNS only".
- **Tor:** free "Onion Routing" lets Tor Browser arrive without an exit node
  (<https://developers.cloudflare.com/network/onion-routing/>); a site's rules can also block or
  challenge Tor. Our own onion service does not pass through Cloudflare at all.
- **"Under Attack mode" would break the desktop app.** It shows a page that needs a full browser with
  JavaScript (<https://developers.cloudflare.com/fundamentals/reference/under-attack-mode/>,
  <https://developers.cloudflare.com/cloudflare-challenges/reference/supported-browsers/>). Never
  turn it on for `/ws` or `/api`.
- **Set-up:** the domain's nameservers move to Cloudflare. Verification can stay pending up to a day
  (<https://developers.cloudflare.com/dns/proxy-status/>). Proxied records have a fixed 5-minute TTL
  (<https://developers.cloudflare.com/dns/manage-dns-records/reference/ttl/>).
- **Traps in our own setup** (read from `scripts/nginx/` and `scripts/provision-vps.sh`, not tried):
  nginx and the relay would see Cloudflare's addresses as the visitors', so the per-address limits
  would be shared by everyone behind one Cloudflare node until nginx is taught to read the real
  address safely. `TURN_PUBLIC_HOST` defaults to the site's name, which would then point at
  Cloudflare and break calls. SSH and the deploy need a name or address that is not proxied.
- **Undo:** set records to "DNS only" (minutes), or move the nameservers back (up to a day or two).

### (c) Other services of the same kind

All of them read the traffic, none carries our UDP calls, and each needs the same nginx work as (b).

- **Bunny** (<https://bunny.net/pricing/>, <https://bunny.net/docs/cdn/websockets>,
  <https://bunny.net/shield/>): pay as you go, $0.01 per GB in Europe and North America ($0.03 to
  $0.06 elsewhere), $1 a month minimum. WebSocket is a switch; 500 connections by default, up to
  25,000, $0.235 per million connection-minutes plus the bandwidth. Bunny Shield has a free tier and
  claims HTTP and volumetric DDoS filtering. One whole day at our peak would be about 1.3 TB, roughly
  $13. Terms let it suspend at its discretion (<https://bunny.net/tos/>). The most plausible paid
  alternative.
- **Fastly Fast Forward** (<https://www.fastly.com/fast-forward>): free services for eligible
  open-source projects, by application. WebSocket is a separate purchase
  (<https://www.fastly.com/documentation/guides/real-time-communication/websockets/working-with-websockets-passthrough/>);
  whether the programme includes it is not said.
- **Deflect** (<https://deflect.ca/non-profits/>, <https://deflect.ca/privacy-notice/>), run by the
  Canadian non-profit eQualitie on open-source software: free for those who defend human rights, run
  a civil society organisation, make independent media, or work with them; others are encouraged to
  pay. Whether HumanityOS qualifies is Deflect's call. Visitor logs are kept 13 months unless a free
  tier subscriber opts out, and blocked addresses indefinitely. **Unsure:** its pages read here say
  nothing about WebSocket, UDP or Tor, and the terms of use link did not resolve.
- **Project Galileo** (<https://www.cloudflare.com/galileo/>): Cloudflare's Business features free
  for at-risk human rights, civil society, journalism and democracy sites, entered through a partner
  organisation that sponsors the site. Still Cloudflare.

### (d) Passing the connection through without reading it

- **Cloudflare Spectrum:** for an ordinary HTTPS or TCP server it is an Enterprise add-on; Pro and
  Business allow only a few named protocols and a beta for programs running on Cloudflare
  (<https://developers.cloudflare.com/spectrum/protocols-per-plan/>). Not for us.
- **Our own small VPS in front**, at a host with included protection, running HAProxy (or nginx) in
  TCP mode: it copies encrypted bytes and adds a PROXY protocol line naming the visitor, which the
  web server already reads from its own front door. It never holds a certificate. The origin needs a
  second listener that trusts only the front's address, and a firewall rule to match. **It protects
  nothing while the attacker knows the origin's address**, so it needs a new origin address too.
  WireGuard between the two is tidier for hiding the origin and is more to set up. Calls would need
  UDP forwarding and a different public name; not designed, not tried. It is one more machine to
  look after: if the main server can move to a protected host, that is simpler.
- **Moving hosts** is (a). Do not put the second community server in front: an attack would take
  both.

### (e) Only when attacked: ready to switch

- **DNS:** lower the TTL of the site's records to 300 seconds (or the lowest the panel offers) days
  before it matters. A new address then reaches most people within minutes. Changing NAMESERVERS is
  slow, so do not plan on it. If the DNS panel belongs to the same company as the server, a
  suspension could lock both; moving DNS elsewhere is a separate, optional step. deSEC, a free
  open-source DNS host, sets a minimum TTL per domain and grants lower ones on request
  (<https://desec.readthedocs.io/en/latest/dns/domains.html>).
- **A secret origin address** is only worth having behind a proxy or front. What gives ours away
  today: the public repo and its history; `git.`, `turn.` and the SSH host name in DNS; old DNS
  records others have saved; the call forwarder, which hands the address to every signed-in caller;
  and connections the server itself makes (link previews, federation). Certificate logs publish every
  name a certificate covers (<https://letsencrypt.org/docs/ct-logs/>), which leads to the address.
  **Unsure:** internet-wide scanners that match certificates to addresses (general knowledge, not
  read for this scan). So a secret origin means: a NEW address, never written anywhere public, a
  firewall that only lets the front in, and no calls from that address.
- **A front does not follow the name, an origin does.** If the server simply moves and DNS says so,
  the attacker can follow. That is fine when the new host filters, and useless when it does not.

### (f) Several federated servers

Free in software, already running as two servers. Identities travel (signed profiles, recovery
phrase), and the app can pick another server. It does **not** protect the attacked server, and today
only #global and #announcements are shared between the two
([site-resilience.md](../../../admin/site-resilience.md)); other channels and the game world live on
one server. Worth doing for resilience; not a shield. Tor and privacy: unchanged.

## 4. Recommendation: before the invitation

Cost: the rehearsal server (step 5), and a new host if step 3 says move. Time: about half a day of
the operator's and an agent's work.

1. **Operator: look up the allowance.** Log in to the hosting panel, open the server, and write down
   the monthly traffic allowance, the amount used last month, and whether there is a usage warning
   or a way to buy more in advance.
2. **Operator: send the host this ticket** (no personal details needed beyond the account):

   > 1. Does my VPS plan include DDoS filtering? Up to what size, and at which layers?
   > 2. When my server is attacked, do you filter, or null-route the address? For how long?
   > 3. If the monthly traffic limit is reached, is the server suspended? Can I set automatic
   >    purchase of more traffic, or a warning, instead?
   > 4. During an attack, do you count the attack's traffic against my allowance?
   > 5. Can you give me a new IP address if the current one is being attacked?

3. **Operator decides: stay or move.** Stay if the answers are written, say filtering (not a long
   null route), and say the server is not suspended without warning. Otherwise move the main server
   now. The fitting choice read here is OVHcloud's 4 core, 8 GB VPS from $8.50 (the 4 GB one from
   $4.54 is smaller than today's 6 GB), with Hetzner in the EU as the other. It replaces the present
   bill rather than adding to it. Undo: keep the old server a month and point DNS back.
4. **Operator: lower the DNS TTL** to 300 seconds, or the lowest offered, on the `@`, `www`, `chat`
   and `turn` records. Undo: put the old number back.
5. **Agent: rehearse the rebuild** on a throwaway server the operator rents for the
   shortest time sold: `scripts/provision-vps.sh`, then restore the newest database backup with the key files and
   `data/held/` ([storage.md](../../../ai/storage.md)). Write down how long it took and what was
   missing. The operator rents and deletes it; the agent does the rest.
6. **Agent: write a one-page switch sheet** (where the backup is, the commands, which DNS records,
   the rehearsal's time), keep a copy off the server, and correct the incident playbook.
7. **Agent: check that release downloads can point at GitHub** with one change, so they can be taken
   off the server quickly.

## 5. Recommendation: the day an attack comes

**Step 0, find out which kind (operator or agent, 10 minutes).** Open the hosting panel and the
e-mail for a notice from the host. Try the panel's console.

**If the server answers but is slow or full (a clever flood):**

1. Operator or admin, in the app: Server Settings, ADMIN, Flood defense, set the attack state to
   **On**. Members keep getting in. Put it back to Auto afterwards.
2. Agent, with the operator's go-ahead: read the web server's log, find the addresses or the one
   page being hammered, and block or limit those. Undo: remove the rule.
3. If downloads are the load, point them at GitHub.

**If the server cannot be reached at all (a big flood or a null route):**

1. Operator: open a ticket, "my server is under a DDoS attack, please filter it", and ask how long.
2. Tell people where to go: the mirror site and the second server.
3. If the host filters, wait. Changing things mid-attack adds risk.
4. If it null-routes for hours or cannot filter: operator rents a server at a host with included
   protection; agent rebuilds from the switch sheet; operator changes the DNS records to the new
   address. Undo: point them back.

**Last resort, only if a clever or huge flood follows to the protected host (operator only, since it
reverses his 2026-08-13 decision):** Cloudflare's free proxy. It will read public chat and account
traffic while it is on; say so on the site.

1. Operator: create the account, add the domain, check every DNS record it copied, set SSL/TLS to
   **Full (strict)**.
2. Agent, before anything is proxied: make nginx and the relay read real visitor addresses safely,
   give `TURN_PUBLIC_HOST` a name that stays "DNS only" (or turn calls off), and check SSH and deploy
   names are "DNS only". This is the part to prepare in advance if he ever wants this door ready.
3. Operator: change the nameservers at the registrar; then switch `@`, `www` and `chat` to proxied.
   Turn on Onion Routing. Leave Under Attack mode off for `/ws` and `/api`.
4. If the old address is being hit directly, the server also needs a new one and a firewall that
   accepts only Cloudflare.
5. Undo when the attack ends: set the records to "DNS only", then move the nameservers back.

**Unsure how long this takes:** a nameserver change can take hours. Moving the nameservers there in
advance with everything "DNS only" would make the day faster, at the price of depending on
Cloudflare for DNS. That is his to weigh.

## 6. What only the operator can decide or do

- Move the main server, and to which host. All payments, accounts, tickets and DNS changes.
- Whether Cloudflare (or another proxy that reads traffic) is ever acceptable, even for a day.
- Whether to apply to Deflect, Fastly's programme or Project Galileo.
- Whether calls may be switched off during an attack to keep an address hidden.

## 7. What is uncertain or was not read

- ~~Which plan and allowance the main server has~~ **Known since the same night** (the operator's hosting
  panel): Namecheap's Quasar VPS, 4 cores, 6 GB, 120 GB, **3,000 GB of traffic a month**, about half of it used
  by the 23rd. By the policy in section 1 the server stops for the rest of the month past that, so on invite
  day the allowance is a nearer limit than an attack: 200 people walking would use it up in about 56 hours at
  the 74 KB/s each measured that day (`docs/design/flood-defense.md`).
- The second server (public.guide, DreamHost) has no monthly allowance by its plan page and always-on
  protection, and is nearly idle. Unread there: whether running our call forwarder is allowed, since DreamHost's
  policy forbids "proxy software" on its platforms. Ask them before leaning on it.
- Nothing else on a live server was looked at for this scan (the repo's script turns on fail2ban for SSH only).
- No host's protection was tested. "Included" says little about how well it keeps WebSocket and UDP
  game traffic alive during filtering.
- OVHcloud's US pages, Vultr's and Namecheap's product pages, Google's Project Shield (its page did
  not give readable text) and Deflect's terms of use were not read.
- The size of attack a small project like this would actually draw is unknown. Most are small; no
  source was read for that.

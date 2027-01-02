# Self-Hosting a Humanity Server

Run your own Humanity Network server in under 10 minutes. Single binary, zero external dependencies, SQLite built-in.

**Checked against the code 2026-12-11:** where the owner claim code file lives (the relay's working folder, not beside the database), and what turning `voice` off refuses (`call_credentials` and the call forwarder's UDP port too). **Again 2026-12-21:** what a linked server copies of a shared room's earlier posts (`src/relay/handlers/federation_history.rs`). **Again 2026-12-26:** what turning `game` and `market` off refuses (`src/relay/features.rs`), what a crowd needs, claiming the server, the sections on rooms, on attacks and on a crowd (`data/admin/actions.json`, `data/i18n/en.json`, `data/server/`, `data/attacks/schedule.ron`).

## What you get (in plain words)

Running a server means **your computer hosts its own copy of the HumanityOS
website and chat network** -- the same thing you see at united-humanity.us,
but yours. Your friends and family connect to YOUR address, your messages
live on YOUR machine, and nobody can take it away from you. "Relay" and
"server" mean the same thing in these docs: the program that stays on and
passes messages between people.

You do NOT need to be a programmer. If you can download a file and paste a
few commands, you can run a server.

---

## Requirements

Measured on united-humanity.us on 2026-11-28, with the handful of people who use it today (more
people connected at once need more memory):

- **Processor:** 64-bit, either **x86-64** (most PCs and rented servers) or **arm64** (a
  Raspberry Pi 3, 4 or 5 with a 64-bit system, or an Arm server such as Ampere or Graviton).
  One core is enough: the relay used about one percent of one core. A 32-bit system (32-bit
  Raspberry Pi OS, armhf, i386) cannot run it, and the setup scripts say so in words.
- **Operating system:** Linux with glibc 2.35 or newer: Debian 12 or newer, Ubuntu 22.04 or
  newer, Raspberry Pi OS (64-bit) from the Debian 12 "bookworm" release on. Releases carry the
  server for Linux only; on Windows or macOS build it from source (Option B) or host from the
  desktop app (below).
- **Memory:** 512 MB at the least, 1 GB comfortable. The relay itself held about 80 MB after 40
  minutes on united-humanity.us; the operating system, nginx and fail2ban take the rest.
- **Disk:** the program alone is about 50 MB. A node set up with `scripts/provision-vps.sh` or the
  Production Setup below keeps a copy of the repository (2.8 GB on united-humanity.us: the
  website, the game's data and the project's history) and the website's own folder (about
  0.7 GB), so plan on about 4 GB for HumanityOS on top of the operating system (and 4 GB more
  for the swap file `provision-vps.sh` makes). Then it grows with use: the database (14 MB on
  united-humanity.us in November 2026), uploaded files (35 MB there; the cap is yours, in Server
  Settings) and backups (206 MB there, snapshots taken every 30 minutes and rotated). 16 GB of
  disk is the floor, 20 GB or more leaves room to grow.
- **No graphics card, sound or screen.** The server build links none of them.
- **Domain + TLS:** Required for production (Let's Encrypt is free); NOT
  needed to try it out on your own machine first
- **Rust compiler:** only if you choose to build from source (Option B
  below) -- the normal path is a ready-made download, no compiler needed.
  Building needs 1 to 2 GB of memory, which is why the download exists: a
  small Pi or a 1 GB server runs a node it could never compile.

**For a crowd in the shared world.** What costs is people who walk about together in one place, because each of
them is told of all the others: twice the crowd costs almost four times as much. Measured with everybody in one town
square (2026-12-26):

| People in one square | The server sends, all together |
|---|---|
| 200 | about 15 Mbit/s |
| 400 | about 50 Mbit/s |
| 800 | about 160 Mbit/s |

The server uses every processor core it finds. One core carried about 1,100 people in one square before anybody new had to
wait, and three cores about 2,000; on a line of 100 Mbit/s it was 435, so the connection is often full first. People who are
spread over the ship cost far less, and people who only chat next to nothing. The people in these tests were
played by a program, on rented computers, so leave some room above these figures.

**How many can be connected at once**, people who only chat included, the server works out by itself from the memory that is
free: it counts half a megabyte for each, and leaves 1 GB (on a small computer a quarter of its memory) for everything
else. To fix a number of your own,
open **Server Settings > Security**, **For experts**, **How many can be connected**. Some of the places are kept for people the
server knows. In `data/server-config.json`, `cores_held_back` leaves that many processor cores to the other programs on the
computer (0 as shipped; 1 or 2 is right for a computer you also work on), and `waiting_messages` and `waiting_mb` are
the most that waits for one person whose connection is slow for a moment. What a crowd costs depends most on
`others_every_s` in `data/ship/shared_world.ron`, how often each person is sent the people farther off; the file explains
its numbers. The server reads both files when it starts. How it was measured: `docs/design/flood-defense.md`, sections 16 and
21 to 24. To measure your own
computer, run `just load-test 25,50,100` in a copy of the repository: it starts a server of its own there, and never
touches a live one. How the server handles more people than fit: "When a crowd comes", below.

---

## Quick Start

### Option A: download the ready-made program (recommended)

Every release ships prebuilt binaries -- no compiler, no build step.

**Take the relay binary, not the desktop one.** Each release publishes both, and
they are different builds. `HumanityOS-relay-linux-x64` and `HumanityOS-relay-linux-arm64`
are compiled `--no-default-features` with only the relay feature, which is what drops the GPU
and windowing stack. The platform binaries named `HumanityOS-linux-x64`,
`-windows-x64.exe` and `-macos-*` are the desktop app: they link winit, wgpu,
egui and cpal, so on a minimal VPS without libasound and libudev they fail in the
dynamic linker before printing anything useful. Passing `--headless` to the
desktop build does not change what it linked against.

**Two machines, one program each** (arm64 since 2026-11-28): `-x64` for an x86-64 computer
(most PCs and rented servers), `-arm64` for an arm64 one (a Raspberry Pi with a 64-bit system,
an Arm server). Both run on Linux with glibc 2.35 or newer (Ubuntu 22.04 and later, Debian 12
and later, Raspberry Pi OS (64-bit)): each is built on Ubuntu 22.04, on a processor of its own
kind, and the release refuses one that needs a newer glibc (it needed 2.39 until 2026-10-30,
when it was built on a newer Ubuntu). Each release also runs the relay's tests on both kinds
of processor before publishing them. A 32-bit system has neither: it needs a 64-bit one.

```bash
# Which one is yours: uname -m names the processor, getconf LONG_BIT says whether the
# system itself is 64-bit (a 32-bit Raspberry Pi OS can run on a 64-bit Pi).
case "$(uname -m)/$(getconf LONG_BIT)" in
  x86_64/64)  RELAY=HumanityOS-relay-linux-x64 ;;
  aarch64/64) RELAY=HumanityOS-relay-linux-arm64 ;;
  */32|arm*)  echo "This is a 32-bit system: the server needs a 64-bit one (on a Raspberry Pi, Raspberry Pi OS (64-bit))" ;;
  *)          echo "No ready-made server for $(uname -m): build it from source (Option B below)" ;;
esac

# The server and its checksum
wget https://github.com/Shaostoul/Humanity/releases/latest/download/$RELAY
wget https://github.com/Shaostoul/Humanity/releases/latest/download/$RELAY.sha256
sha256sum -c $RELAY.sha256
chmod +x $RELAY
./$RELAY --headless
```

There is no relay artifact for Windows or macOS today, only Linux (x86-64 and arm64). To
host on either of those, build from source with Option B, which produces the same
headless binary on any platform. The Windows and macOS downloads on the releases
page are the desktop app for playing, not for serving.

### Option B: build from source (for developers)

```bash
git clone https://github.com/Shaostoul/Humanity.git
cd Humanity
cargo build --release --features relay --no-default-features
./target/release/HumanityOS --headless
```

Either way, that's it. The relay starts on `http://localhost:3210` and serves:
- WebSocket at `/ws`
- Bot API at `/api/`
- Uploads at `/uploads`
- SQLite database auto-created at `data/relay.db`

The relay also has a static fallback at `/` that serves a `client/` directory,
but **no build step populates `client/`** -- so on a bare relay `/` returns 404.
The website is served **separately** (nginx over the `web/` files), which the
Production section below sets up. To serve the site from the relay itself
instead, lay it out in a `client/` folder in the folder the relay runs in (about
700 MB). From a checkout of the repo there:
`bash scripts/sync-web-root.sh "$PWD" "$PWD/client"`. A browser gives a page the
microphone and the camera only over https, or at `http://localhost`.

---

## Run your own node from your PC (no rented server needed)

You do not need to rent anything. The app you already downloaded IS the server:
the desktop build and the server are the same program, so any PC that can run
HumanityOS can host a node for other people. A household, a classroom, a
community center, or a food bank with a donated laptop can be part of the
network at no cost. That is the point - a hosting bill should never be the
barrier to helping.

### The one command

```
HumanityOS --headless
```

That starts the relay (chat, and whatever else you enable) with no window and
no GPU. Three knobs, all optional:

```
PORT=3210                      # which port to listen on (default 3210)
DATABASE_PATH=data/relay.db    # where to keep the data (default data/relay.db)
BIND_ADDRESS=0.0.0.0           # who can connect (default 0.0.0.0, see below)
```

For example, on Windows: `set PORT=4000 && HumanityOS --headless`. On macOS or
Linux: `PORT=4000 HumanityOS --headless`.

**Who can connect (`BIND_ADDRESS`).** The default, `0.0.0.0`, listens on every
network interface, so other devices on your network can reach the node: that
is what the LAN case below, a router port forward, and friends connecting
straight to a Tailscale address all need (for Tailscale, also say the node is
on a tailnet: `ON_TAILNET=1`, under Configuration). `127.0.0.1` (or `localhost`) listens
on this computer only: nothing else can reach it, which is right for trying a
node out by yourself, and for a server where nginx or a tunnel on the same
machine (Cloudflare Tunnel, `tailscale serve`, a Tor onion service) passes
people through to it. Any one of the machine's own addresses works too. The
value is an address only; the port stays in `PORT`. Something that is not an
address stops the relay with a message, rather than quietly listening
everywhere.

On Windows, the first time a node listens on the network, Windows Defender
Firewall asks whether to allow HumanityOS. Allow it on private networks, or
other devices cannot get in. With `BIND_ADDRESS=127.0.0.1` Windows never asks,
because nothing from the network can reach it anyway. Every development tool
in this repository starts its relays that way (`docs/INCIDENT-PLAYBOOK.md`
says why).

In the app, the same choice is **Who can connect** under **Servers you run > Host a
node on this PC**: "Devices on my network" is `0.0.0.0`, "Only this computer" is
`127.0.0.1`.

It is featherweight. Measured on the live server (2026-11-28), the relay uses about **80 MB
of memory and about one percent of one CPU core** - it will not slow your machine
down.

### The genuinely easy case: a LAN-only node

If everyone who connects is on the SAME network as you - a home, a school, a
shared building - you need nothing else. No domain, no port forwarding, no
certificate. Start it, find your machine's local address (something like
`192.168.1.42`), and other people on your Wi-Fi connect to
`http://192.168.1.42:3210`. This works today and is the right first step. It
needs the default `BIND_ADDRESS` (every interface); a node started with
`127.0.0.1` answers this computer only.

For a household, a class or friends who want to play together, decide two things in **Server Settings >
ADMIN**: who may enter the shared world (a new server lets in verified people only), and whether homes are
open (a new server gives out none yet). Both are under
[When a crowd comes](#when-a-crowd-comes-the-line-the-months-traffic-the-homes). The chat works without either.

### Reaching the wider internet (the honest version)

Letting people OUTSIDE your network connect is harder, and it is not HumanityOS
that makes it hard - it is how home internet works. Be aware of all of it before
you start:

- **Your router hides you.** Home routers use NAT, so the internet cannot reach
  your PC until you set up **port forwarding** on the router, or use a **tunnel**
  (Cloudflare Tunnel and Tailscale are the two easiest, and they avoid touching
  router settings at all).
- **Your address probably changes.** Most home internet has a *dynamic* IP that
  changes without warning. A **dynamic DNS** service (many are free) gives you a
  name that follows it.
- **Some ISPs block inbound ports** (especially 80 and 443) on home plans, or
  put you behind carrier-grade NAT where port forwarding is impossible. A tunnel
  is the way around this; if that fails too, a cheap VPS is the honest answer.
- **HTTPS needs a domain.** A browser will not make a secure connection to a
  bare IP address. If you want `https://` you need a domain name pointed at your
  node.

None of this is unique to us - it is the same for anyone self-hosting anything.
If it sounds like a lot, the LAN-only case above skips every bit of it, and the
VPS path below skips most of it.

### When to graduate to a VPS

If you want a node that is always on and reachable from anywhere without
fighting your router, a small rented server is the simplest path. The floor is
low: **1 GB RAM, 1 core, 20 GB disk** - the cheapest tier most hosts sell,
often a few dollars a month, x86-64 or Arm alike. `scripts/provision-vps.sh` builds the whole thing
from a bare Debian 12 or 13 install (it fetches the prebuilt relay binary for the server's
processor rather than compiling, so even a 1 GB box provisions in minutes, and it refuses a
32-bit system in words before changing anything), and
`scripts/node.env.example` is the short config you copy to `/opt/Humanity/node.env` and edit
for your own domain. See "Production Setup" below.

**What `provision-vps.sh` does with SSH, and with your identity.** It needs `HUMANITY_DOMAIN` and
`HUMANITY_CERT_MAIL` in `node.env` and refuses to start without them: nothing in it names any
other server or person. It never removes an SSH key and never adds one you did not name: root's
`/root/.ssh/authorized_keys` stays exactly as it is, unless `HUMANITY_SSH_KEYS` in `node.env`
names a file of public keys, which it then adds (each one not already there). Once root has a
key it turns password login off (key-only SSH, in `/etc/ssh/sshd_config.d/harden.conf`); while
root has none it leaves password login as it is and says so, rather than lock you out. Taking a
key away is yours to do: delete its line from `/root/.ssh/authorized_keys`.

**Seeding your release downloads is your choice, off by default.** With `HUMANITY_SEED_RELEASES=1`
in `node.env`, `provision-vps.sh` also installs transmission to share this server's release
downloads over BitTorrent: TCP only, its control port on loopback behind a password it makes, its
upload capped, and its peer port (51413, from `scripts/vps/release-seeding.json`) opened in the
firewall. That port is open to anyone, and every byte it uploads comes out of your server's monthly
transfer allowance, up to the cap in that file. Even installed, nothing seeds until **Server
settings, Services, Release seeding** is switched on. Without the line, nothing is installed and no
port opens, and the desktop app's Server page says the seeder is not installed on this server.
Details: [torrent-infrastructure.md](/library#torrent-infrastructure).

**Ran it before 2026-11-28?** Until then it defaulted to the project's own server: without a
`node.env` it set up united-humanity.us's domain and the project operator's mail address, and on
every machine it REPLACED root's `authorized_keys` with the project operator's two keys, which let
the project operator log in to your server as root and removed your own keys. In
`/root/.ssh/authorized_keys`, delete the keys listed in
[`ops/vps/operator-pubkeys.txt`](https://github.com/Shaostoul/Humanity/blob/main/ops/vps/operator-pubkeys.txt)
(compare the key text; keep yours, and add your own key first if those were the only ones), and check that
`ALLOWED_ORIGINS`, `PUBLIC_HOSTS` and `TURN_PUBLIC_HOST` in `/opt/Humanity/.env` name your own
domain.

## Run a node on a Raspberry Pi

A Raspberry Pi makes a quiet, always-on node for a household, a classroom or a club, on a few
watts. Everything that is not the game runs on it: the server (chat, calls, the Market, files,
backups, federation with other servers) and the website it serves, which works in the Pi's own
browser and in every browser on your network. What does not run on a Pi is the desktop app:
there is no build of it for a Pi (it is built for Windows, x86-64 Linux and macOS), and its 3D
world is made for a desktop graphics card. Your PCs and phones connect to the Pi as they would to
any server.

**Which Pi.** Any model Raspberry Pi OS (64-bit) supports: the Pi 3 (3B, 3B+, 3A+), Pi 4, Pi
400, Pi 5, Pi 500 and 500+, the Zero 2 W, and the Compute Modules 3, 3+, 4, 4S and 5 (the list on
raspberrypi.com, read 2026-11-28). A Pi 4 or 5 with 2 GB of memory or more is the comfortable
choice; a Pi 3 or a Zero 2 W (1 GB or 512 MB) runs a small node. The first Pi, the Pi 2 and the
first Zero are not on that list, so they cannot run the server.

**The system.** Raspberry Pi OS (64-bit), the Lite edition is enough (no desktop needed for a
server), written with Raspberry Pi Imager; Ubuntu Server 22.04 or newer for the Pi (64-bit) works
too. **Not the 32-bit Raspberry Pi OS**, even on a Pi 4 or 5: there it can run a 64-bit kernel, so
`uname -m` says `aarch64`, while every program is 32-bit. `getconf LONG_BIT` must print `64`. The
setup scripts and the release follower check both and say so plainly.

**Storage: an SSD rather than a microSD card.** The database writes all the time (every message,
every sign-in, a backup every 30 minutes), and microSD cards wear out under that and can corrupt
data when they fail or the power is cut mid-write. Boot from a USB SSD (on a Pi 5, an NVMe SSD on
an M.2 HAT works too), 32 GB or more. If a card is all you have: a good one (A2 rated), the
official power supply (a supply that sags can corrupt the card), no swap file on it, and backups
kept off the Pi (continuous backup, under Backups and restore below).

**Install it and run it as a service.** First `sudo apt install git curl sqlite3` (Lite leaves
out git). Then the Production Setup below, unchanged: its step 2 fetches the arm64 program for
the Pi by itself, step 3 runs it as a systemd service that starts at boot and restarts if it
stops. On a Pi at home add `PUBLIC_HOSTS=<the Pi's address>:3210` to `.env` (`192.168.1.42:3210`,
or `raspberrypi.local:3210`; Configuration, below, explains why) and skip nginx and TLS until you
want it reachable from outside your network. The website needs nginx in front (step 4) or the
site laid out in a `client/` folder in `/opt/Humanity` (Quick start, above); the desktop app connects to the
relay directly. Install the release follower too (Updating, below), and the Pi keeps itself on
the newest release, picking the arm64 build each time. `scripts/provision-vps.sh` is written for
a rented server with its own domain name (it also sets up the firewall, SSH, swap and
certificates for one), so on a Pi follow the steps instead.

## Becoming the server's owner (claim code)

While no one holds the server's OWNER role, the relay prints a one-time claim
code to its log (`journalctl -u humanity-relay` on a systemd install) and saves
it to `data/owner-claim-code.txt`, a fixed path inside the folder the relay
runs in (its working folder), wherever `DATABASE_PATH` puts the database (with
the default `data/relay.db` the two sit side by side). Only someone who can
read the server machine can see it: no app, page or route ever shows it, not
even to an admin. Sign in with the desktop app or the website once (that sends
your key card to the server), then open **Server settings**. While the server
has no owner, **Claim ownership** stands at the top of that page: in the
desktop app paste the code there and press **Claim**; on the website the
button opens a window that takes it. The chat says nothing about it by itself.
You can also type the code in the chat (a line that starts with `/claim` is
never sent to anyone):

```
/claim <code>
```

You are now the server's owner, which counts as an admin (the code burns on
use and the file is deleted). The owner is the one person every kept copy of a
reported post is sealed to (hide and keep), and nobody can ban, demote or erase
the owner. The owner can later hand the role to another member, and name one
successor, from Server Settings. Grant further admins and moderators in-app or
with `/mod <name>`. Setting `ADMIN_KEYS` in the environment (comma-separated
Dilithium3 public keys) still makes those keys admins at startup, useful for
scripted deployments; it never makes an owner.

**A new server starts careful.** Only verified people enter its shared world, and nobody can pick a home on its
ship yet. Both are switches of yours: see **Who may come in** and **Homes on the ship** under
[When a crowd comes](#when-a-crowd-comes-the-line-the-months-traffic-the-homes).

## Backups and restore

**Taking backups never needs the shell.** In the app: Server Settings >
Backups lists every snapshot in the server's `backups/` folder and "Back up
now" takes a consistent snapshot of the live database (SQLite `VACUUM INTO`)
without stopping the server. It holds the messages, the members and the settings, not the pictures and
files people sent (`data/uploads/`): copy that folder too. Scheduled rotations (cron or a systemd timer
calling the same folder) simply appear in the list alongside manual ones.

**Continuous backup (recommended).** The snapshots above are taken every few
hours (every 30 minutes with the VPS timer), so a dead disk loses everything
since the last one. Continuous backup copies every change within seconds,
sealed with the server's backup key, to a place you choose: another disk or a
mounted share, an S3-compatible bucket (any provider, or your own Garage or
MinIO), or another HumanityOS server you trust (each keeps the other's
ciphertext, with a size limit you set; a server that keeps another's copies behind
nginx needs `client_max_body_size 6m` on `location /api/backup-host/`, as
`scripts/nginx/humanity.conf` has it, or every piece is refused with 413). Turn it on in Server Settings >
Backups > Where the second copy is kept (in the desktop app; on the website's page, Backups >
Change where the copies go). The same page shows how old the newest copy is and
what can be brought back, and **Try whether it works** (on the website, Restore drill) brings a copy
back into a scratch file and compares it with the live database, which it only reads. A lost
server is rebuilt with `HumanityOS --restore-backup <new-file>` on the new
machine, to the newest state or any moment inside the history kept. Everything,
including the exact steps for two servers backing each other up and a PC that
drills them monthly: [continuous-backup.md](/library#continuous-backup).

**Restoring IS an attended shell step**, deliberately: swapping the live
database out from under a running relay is not a button. To restore:

```bash
systemctl stop humanity-relay
cp backups/<chosen>.db data/relay.db
systemctl start humanity-relay
```

Copy the backup elsewhere first if you want to keep the pre-restore state.

**Moving the server to another machine** (or restoring onto a fresh one): carry
three files from `data/` together, not just the database: `relay.db`,
`backup.key` (without it, every encrypted backup is unreadable) and
`erased-accounts.key` (the secret the server remembers erased accounts under;
without it, the accounts erased in the last few weeks stop being recognised, so
a person's other devices can sign them up again by themselves). The two keys
are deliberately kept out of `backups/`, so copying the backups alone does not
carry them. With continuous backup on, also carry
`backup-destination.secrets.json` (where the copies are, and the key that may
read them from another server): `backup.key` and that file are all a restore on
a new machine needs. `GET /health` answers `"erase_memory": "this_run_only"` when
`erased-accounts.key` is there but damaged (the relay never overwrites it); fix
or remove it and restart.

## What can I do from the app vs the shell?

Almost all day-to-day administration happens INSIDE the app: open **Server
Settings** in the HumanityOS desktop app for moderation (mute/kick/ban),
badges, channels, registration lockdown and invites, federation trust, health,
reports, continuous backup, who runs this server (the privacy page's first
section), and more. The complete map - every admin action, what it does, and whether it
lives in the app, a /chat-command, a config file, or the server shell - is in
`data/admin/ops_registry.json`, rendered in the app as **Server Settings >
Admin map**. Only the actions it lists under **Server config file** and **VPS
shell** are done on the server machine itself; the others never require a
terminal.

## Your server's rooms (what they say, and how long they keep messages)

Every server starts with #announcements, #local, #global, #feedback, #help and #showcase, and, under the heading
"The ship", #ship, #ring-1, #ring-2 and #town-1. Each has a few lines at its top that say what it is for. All of it
is set in **Server Settings > Channels**, in the desktop app or on the website's Server settings page. Each room
has:

- **Pinned text**: the lines at the room's top, at most 1,000 characters. Everybody sees them above the messages, and
  each person can fold them to one line. Write your own, or empty the box to take them away; a later release then
  leaves yours as it is. People who may not read a room can still see its text, so put nothing private in it.
- **Keep messages**: how long this room keeps them. Choose minutes, hours or days and a number, **forever**, or
  **as the server**. #announcements comes with forever, because the front page and the Devlog show the releases from there.
- **Heading**: the words the room stands under in the list of rooms, at most 40 letters. Rooms with the same heading
  stand together, below the rooms without one.

Press **Save** at the top of the table; a line then says for each room what was saved.

**The server's own time** counts for every room set to **as the server**. It is one year until you change it, anything
from a minute to ten years, or forever: in the desktop app under **How long rooms keep their messages**, further down in
the ADMIN section (then **Save Changes**); on the website right under the rooms.

**A shorter time deletes at once.** Before you save, the page says what will go, and it cannot be undone. Messages that
someone pinned stay. Older messages leave everybody's screen, with their reactions and the files that came with them.
Three copies stay out of reach: a backup made before then holds them until that backup is deleted, a linked server
keeps its copies for as long as it chooses, and whoever read a message may have kept it. Each room says its own
time, above the box people type in.

**A new room:** type its name under **+ New channel** and press **Create**. If you make a room that comes with
HumanityOS again after deleting it, it has its settings and its text again.

**#ama** ("ask me anything") is not there by itself, because its text says that Shaostoul, who started HumanityOS,
answers there. Make a room named `ama` only if that is true on your server. If somebody else answers, change its pinned text as well.

An AI or a script can do the same with `channels.pinned_text`, `channels.keep` and `channels.heading`
(`data/admin/actions.json`). How it works: `docs/design/chat-channels.md`, sections 8 to 10. (Checked against the
code, 2026-12-26.)

## Your server's gameplay rules (Forgiving, Realistic or Custom)

Everyone in your server's shared world plays by the same gameplay rules: body heat, illness and
injury, farm animals, carrying weight, death, the mining drone, the walking pace, hostile
wildlife, the vitals drain, the garden's and the ship's levels, skill learning, cooking and
preserving. A
player's own Settings > Gameplay still applies when they play alone; while they are in your world
it shows your rules, greyed, marked "this server's rules", and leaving gives them their own back.

- **A new server plays Forgiving**: every setting at the level a new player gets (softened, death
  keeps what you carry, no predators in the wilds). You do not need to set anything for that.
- **A new server is Peaceful.** No fight can hurt anybody there, people cannot hurt each other, and the ship never loses
  its air. The other choice is **Combat**, where a fight can wound and kill. It stands at the top of the same panel and
  stays as you set it whichever preset you pick. People read it on your server's card before they join. Nobody can take
  another player's things in either (`docs/design/game-modes.md`, section 7).
- To change it, open **Server Settings > Rules of the game** in the desktop app (or the web
  chat's Game Admin window), pick **Forgiving**, **Realistic** (every setting at its full,
  real-world level) or **Custom** (choose a level for each setting), and press **Apply to the
  shared world**. Only an admin or the owner can change it. It reaches every player in the world
  at once, with no restart, and is kept across restarts.
- The rules are stored in your relay's database (`server_settings.gameplay_preset`, and
  `gameplay_levels` for Custom). That same panel says which rules the server plays now. Never open
  a running server's `relay.db` with `sqlite3`, not even to read: on 2026-11-22 that deleted the
  database's log files, and every save failed until the server restarted.
- The presets themselves are data: `data/gameplay/presets.json`. A server owner who wants another
  preset (a "Hardcore", a "Classroom") can add one there; it then shows in the panel.

Why the rules are the server's, and what comes next: `docs/design/server-rules.md`.

## Air drills aboard the ship

In your server's shared world, each ring of the ship has air of its own, worked out from its plants,
people, animals and machines, and it is the same for everyone. It never fails by itself. An admin or the
owner can make one thing fail on purpose, as a drill:

1. Open **Server Settings > Every action** (in the desktop app, or on the website).
2. Choose **Start an air drill**. Under **What**, pick what stops: `lamps_out` (the lamps that light the
   plants), `condensers_down` (the machines that dry the air), `scrubbers_down` (the ones that take out
   carbon dioxide), `crop_failure` (the garden beds' crop) or `flock_lost` (the hens). Then type which
   ring, counted from 1 at the ship's bow, and run it.
3. The ring's air changes slowly, over hours, days or weeks. Everyone aboard can watch it on the Colony
   page's card **The ship's air**, which names what failed.
4. **End an air drill**, with the same two choices, mends it. Machines work again at once; a crop takes
   about 80 days of the world's clock to grow back, and a flock about 19 weeks. **See what has failed in
   the ship's air** lists every failure and when it was mended.

**To hole the ship as a drill,** choose **Make a hole in the ship** instead (on a Combat server only: on a Peaceful one the
ship keeps its air, and any hole closes when you choose Peaceful): in a hangar hall (`hall`) or a strip
between two halls (`strip`), on which ring, which one counted from 1 at the bow, and how wide in metres. The ring's
air feeds that hall, so nobody has to run, but the ring loses air until the hole is patched. The ring's spare air
makes it up first; when that is gone the pressure falls. A hole 4 m wide uses the spare up in about three hours and
thins the whole ring over days. (That is with the world's clock at its ordinary speed. A faster clock brings new air
in faster too, and the pressure may never fall.) The same card on Colony says where the hole is, how much goes out an hour and how
much spare air is left. **Patch a hole in the ship** takes the hole's number from **See what has failed in the ship's
air**. New air then brings the ring back, 7,000 tonnes a day of the world's clock.

What people feel depends on the server's gameplay rules (above): with Ship life support on its softened
level they get a warning only. The numbers are in `data/ship/air.ron`, and how it all works is in
`docs/design/ship-life-support.md`, sections 12 and 13. (Checked against `data/admin/actions.json`, 2026-12-22.)

## Attacks on the ship, and drills to practise for them

In your server's shared world, attackers sometimes try to break in at one place on the ship, the mall's goods door.
Everybody aboard has the same attack at the same moment: a warning first, then people can brace the door, fight,
or treat the crew who were hurt. Nobody has to go, a home is never the target, and it always ends by itself. On a
Peaceful server nobody can be hurt in it.

**How often** is part of your gameplay rules (above): **Custom**, then **Attacks**. A new server has **Few**, about
once in 16 to 28 hours; **Normal**, which the Realistic rules have, is about once in 5 to 10; **Drills only** has only
practice, where crew in bright tops play the attackers and everything is left as it was; **Off** has none. Those hours
count only while at least two people are in the shared world, and a drill comes before the first real one.

**To start one yourself,** open **Server Settings > Every action** (in the desktop app, or on the
website) and find **Attacks on the ship**:

- **Hold a drill** sounds the alarm for everyone in the shared world, about a minute before it begins.
- **Start an attack** starts a real one, with its ten minutes of warning first. A door that was broken stays broken until
  somebody or the crew mend it.
- **See how things stand** says what is under way, which door is broken and how many of the crew are hurt.
- **End it** stops whatever is under way at once and leaves nothing broken.

Both starts need somebody in the shared world, and Attacks not on Off; Start an attack is also refused on Drills only,
and Hold a drill while the door is really broken.

**To have none come by itself, and still start your own:** open `data/attacks/schedule.ron` in a text editor on the
server's computer, set `enough_on: 0`, and restart the server. The same number says how many people have to be on
before one can come (2 as shipped). How it all works: `docs/design/alien-invasions.md`, section 10. (Checked against
the code, 2026-12-26.)

## When a crowd comes (the line, the month's traffic, the homes)

Four topics of **Server Settings**, in the desktop app and on the website, are for the day when many people come at
once. You do not have to set any number: each works with those it comes with. Two switches are for you to decide, who may
come in and whether homes are open. The chat and the website never have a line.

**Who may come in.** **Only verified people may enter**, the first switch of the topic **Waiting line**, is on for a
new server: the shared world is open to the people you marked as verified, and to moderators, admins and you. Everybody
else plays in their own world, and is told to write to you in the chat. To verify somebody, press **Verify** in the
menu on their name in the chat, or type `/verify <name>`. Whoever loses the badge leaves the shared world within ten
seconds. On a server for your family or friends, turn the switch off: then everybody with an account there may come in.

**The line for the shared world** (the topic **Waiting line**). The server finds by itself how many people the shared world has room for: it lets more in
as long as everybody sees the others move on time. When it is full, whoever comes next stands in a
line, sees their place and about how long it takes, and plays in their own world meanwhile; at their turn they press
**Go in**. The page says how many it has room for now.

- **The most people in the shared world at once** is a limit of your own; 0, as shipped, means you set none. A smaller number puts nobody out. The
  table under Requirements says what more people cost.
- **People from one internet address** (For experts): the most of the places that people behind one address may hold (10%, never fewer
  than 5 people). Raise it for a school or an office where everybody shares one address.
- **Moderators and admins do not wait** (on), and **Members go before newcomers** (off).
- **Friends brought ahead of the line** (For experts) is 0: nobody goes ahead. Above 0, somebody in the shared world can press
  **Bring into the shared world** on a friend's card.
- The rest, For experts too, say how long a turn is held (120 seconds), how long a place is kept for somebody whose connection dropped (5
  minutes), and after how long without doing anything somebody is asked whether they are still there (15 minutes while
  others wait).

**Traffic.** Some hosts switch a server off for the rest of the month once it has sent more than the plan
allows. The server cannot know what yours allows, so type it in: **Your host allows**, the day your host's
month begins, what your host's own page says is used so far, and whether it counts what comes in too. When the month
would not last, the shared world takes fewer people at once; at 95% it takes nobody new, and the chat and the website
keep the rest. Staff are told at 50, 75, 90 and 95%. With 0 (as shipped) it only counts.

**Homes on the ship.** Joining gives nobody a home. People come in as guests, in the first town's square, and pick one
themselves: on the map laid in the ground there, or on the Home page with **Live here**. Until homes are open, they are told so.

- **Homes are open** is off on a new server. Turning it on also turns on **Show the map of homes**, which shows, in the app and
  on the website, which homes are free and which are taken, never who lives where. The first time homes are open, the
  number of every home is written down, and from then on none changes.
- **Homes may still be reset** is on. It tells people, wherever they pick a home, that homes may be reset later. It resets
  nothing by itself. Turn it off once homes are there to stay.
- **Homes held for somebody** keeps a home for one person. They can take it at any time, before homes are open too, and to
  everybody else it reads as taken.
- **Home numbers kept aside** go to nobody until you hold one for somebody, so you can give them as gifts and prizes. The list
  comes filled in. 1 is the home nearest to the first town hall.
- **Who may visit a home** is not yours to set: each person chooses it for their own (nobody, as every home starts, friends, or
  everybody). For an open home your server keeps a copy for visitors (`game_home_copies`): the house and what stands and grows in
  it, with no name. You could read the copy of a home open to everybody; one open to friends, or to somebody with a permit, is
  sealed to them, and you cannot. It is deleted when the home is shut or given up, and with the account.
- **Days a home is kept** is 30. Nobody loses a home while any is free. Once every home is taken and somebody asks for one,
  the home of the person away longest goes to them, if that person has not signed in here for more than 30 days. What
  they had built is packed and kept, and is put up again on their next home. 0 keeps every home for good.
- **Let every home go**, under **Every action**, frees the homes given out so far, so that everybody starts even on the day you
  open them. Only a person who lives in a home you hold for them keeps it. What was built is kept. The server refuses it while homes are open.

**New accounts**, under **Security**, For experts. When many people sign up from one address in the same hour (a class, a
village behind one phone mast), the first 5 get in as usual and each further one's device does a short calculation
first: **New people from one place, without the puzzle**. Past 100 nobody new gets in from there until the hour is over:
**New people from one place, at most**. Raise that on the day of a big event in one place.

**Is the server keeping up?** Look at **Slowest connection**, under **System health** on the website's Server settings page (in
the desktop app on the page **Servers you run**, with the server's health): how many messages the slowest one is behind, and
how many times somebody missed some in the last hour. If it stays near zero, the server keeps up.

All of these but the new accounts are files too: `data/server/world_line.ron`, `data/server/traffic.ron` and
`data/server/homes.ron`, each number explained beside it. The server reads a change within ten seconds, with no
restart. A number changed in Server Settings wins over the file. How it works: `docs/design/flood-defense.md`, sections 15
to 24. (Checked against the code, 2026-12-26; the line and the number connected again on 2026-12-29, who may come in and the homes on 2026-12-31.)

## Your server's books (what it costs, and what comes in)

You can show everyone what running your server costs, what comes in, and every payment you made. It is
all on the Donate page of your server, and it has an address of its own that is easy to share:
`https://your-server/money`. Nothing is shown until you publish something, and only you, the server's
owner, can. An admin cannot.

1. Open **Server Settings > Books**, in the desktop app or on your server's website
   (`/server-settings`).
2. Press **Add a book**. The first one is called "Running this server". Give a separate thing its own book, so
   its money is never added to the server's.
3. Press **Add a regular cost** for each bill (who is paid, what it is for, how much, every month or every
   year, and the next day it is due), and **Add regular income** for money that comes in regularly.
4. **Write down a payment made** adds one line to the history. When a regular bill falls due, it waits at the
   top with **Paid** and the usual amount filled in. Nothing is written down until you say it happened.
5. Press **See it as others will**, read it, and press **Publish**. Until then, everything stays on your
   own device.

Good to know:

- **Leave out people's names, home addresses, order numbers, and card or account numbers.** Once a line is
  published it stays for good: you can mark it as wrong, but you cannot remove it.
- An amount in another money keeps what it was worth in US dollars that day.
- If you run two servers, you write your books once. Servers that are linked pass them on. On one that is not
  linked, open the same page there and press Publish.
- If your books include a coin, tick nothing and fill in the coin's short name: it is kept apart from the
  server's money, and its own rules are shown as you write.
- What the Donate page says giving goes to (the costs of each month, in steps, and the wishlist) is yours to change in the
  app: Server settings, Goal and wishlist. Until you change it, your server shows the lists that ship with HumanityOS, which
  are HumanityOS's own costs: change them, or take the steps out, if people on your server give to you.
- The address list stays in `data/server-config.json` as before.

How it works, and its limits: `docs/design/money-page.md`. (Checked against the code, 2026-12-22.)

## Say who runs your server (the privacy page's first section)

In many countries the law asks whoever runs a server to tell people, before collecting anything,
who is responsible for it, how to reach them, and where they may complain (the Philippines' Data
Privacy Act, Section 16(b); Singapore's PDPA; the dated findings in `docs/reference/findings/`,
2026-11-30). Every HumanityOS server's privacy page (`/privacy`) opens with a section about that
server; until you fill it in, it says "This server's operator has not said who they are yet."

- Open **Server Settings** in the desktop app and pick **Who runs this server** in the list at the
  left. As the owner (the one who claimed the server, above) you get its form: who is
  responsible (your name or your group's), one address for privacy questions and legal notices (an
  email or postal address that works without an account here), the country the server's computer
  is in, and the regulators people may complain to (tap a country: the Philippines' National
  Privacy Commission, Singapore's PDPC; the list is `data/server/regulators.json`). **Save**. Only
  the owner can; an admin cannot put another name there. On the website, the same action is
  `operator.set` under the Server settings page's Every admin action.
- The privacy page then shows it with what the server keeps, why, how long (your own settings: the
  private-message mailbox days, how long rooms keep their messages (one year unless you change it,
  in "Your server's rooms", above), the erased-account record), who sees it,
  people's rights and where to complain. The rules page gives your address for legal notices.
- Stored in your relay's database (`server_settings.operator`), served to anyone at
  `GET /api/server-operator`.

Two short plans to read before you open a server to other people:

- **[breach-plan.md](https://github.com/Shaostoul/Humanity/blob/main/docs/admin/breach-plan.md)**: what to do if someone gets at what your server keeps: what
  to check, how to stop it, the clocks the law sets ("promptly" in the Philippines, the exact hours
  still to be read from its Implementing Rules; three calendar days in Singapore once you decide it
  must be reported), and who to tell.
- **[court-orders-and-removals.md](https://github.com/Shaostoul/Humanity/blob/main/docs/admin/court-orders-and-removals.md)**: how your server answers a court
  order, a preservation order or a removal notice: what it holds, that it cannot open sealed
  messages, the 24-hour removal of child sexual abuse material under the Philippines' RA 11930, and
  who decides.

**Not settled:** whether a free, volunteer-run server must keep connection logs for six months
under Philippine law is a question for a Philippine lawyer. Until it is answered, a server keeps
what it keeps today (web logs about 3 days; see Privacy, below), and its privacy page says the
question is open.

## Your own homepage (per-node website differentiation)

Every node serves the same web app, but the FRONT DOOR is yours. nginx
prefers `/var/www/humanity-site/index.html` (a directory deploys never touch)
over the stock landing page; delete the file to fall back. Ready-made flavors
ship in the repo under `web/home/`:

- `web/home/technical.html`: the engineer-facing intro (architecture, crypto,
  federation, self-hosting, the Market as signed objects). This is what
  public.guide runs, while united-humanity.us keeps the mission-first page:
  two front doors, one platform.

```bash
# pick a flavor, LINKED so it follows every update (the release refreshes
# /var/www/humanity/home/, and the link always shows the current page):
sudo ln -sfn /var/www/humanity/home/technical.html /var/www/humanity-site/index.html
# or write your own page as a plain file there; /shared/theme.css and
# /shared/shell.js keep working, so a custom page inherits the site nav and
# theme. Extra assets go in /var/www/humanity-site/site/ and are served under /site/.
```

**Link, do not copy, a stock flavor.** A copy is frozen at the day it was made:
deploys never touch `/var/www/humanity-site/`, which is what keeps a custom page
safe, so a copied flavor never gets the release's fixes. public.guide ran an
August 15 copy of `technical.html` until 2026-12-21, still saying "seed phrase"
and "no accounts" months after the page itself was corrected, and giving search
engines CC0 as the licence (GitHub #77); it is a link now. nginx follows
the link by default. There is no in-app control for the front page yet: it is
logged in `docs/design/in-app-ops.md`.

Nodes provisioned before this seam existed need the updated nginx config once:
copy `scripts/nginx/humanity.conf` over `/etc/nginx/sites-available/humanity`,
re-run the domain substitution from `provision-vps.sh` step 11, then
`nginx -t && systemctl reload nginx`.

## Choosing what your server hosts (the capability manifest)

One binary can be a chat server, a shared game world, a market directory, and a
backup service for other people's encrypted data. You probably do not want all
of that. Maybe you only want the chat. Maybe you want the market but not the
game. Maybe you are happy to host conversations but not to have strangers
storing their backups on your disk.

That choice lives in the `features` block of `data/server-config.json`:

```json
"features": {
  "chat": true,
  "game": true,
  "market": true,
  "vault_backup": true,
  "uploads": true,
  "tasks": true,
  "voice": true,
  "live_video": true,
  "federation": true,
  "push": true,
  "wallet": true,
  "wallet_payments": false
}
```

**Every feature is on unless you switch it off, except `wallet_payments`,** which
is off until you switch it on (below the table). A server with no `features`
block at all, or one that is missing a key, uses those defaults. Change a feature
and restart the relay.

| Feature | What it means for you | What is refused when it is off |
|---|---|---|
| `chat` | Hosting conversations: public channels and direct messages | `/api/send`, `/api/messages`, `/api/search`, `/api/reactions`, `/api/pins`; the `chat`, `dm*`, `edit`, `delete`, `reaction`, `typing`, `search` and `pin_request` socket messages |
| `game` | Running the shared game world (a 20-per-second simulation that runs whether or not anyone is playing) | Every `game_*` socket message. The simulation, world save, ambient chatter and time-sync loops never start at all |
| `market` | The market between real people: offerings, listings, reviews and seller ratings | `/api/listings*`, `/api/sellers/*`, and the `listing_*` and `review_*` socket messages |
| `vault_backup` | Letting other people store their encrypted backups on your disk | `/api/vault/sync` (read, write and delete) and the `sync_save` / `sync_load` socket messages |
| `uploads` | Being a file host: uploads, the shared-file library, the asset library, the Files page (`/files`; the Media page at `/media` until 2026-10-19) | `/api/upload` (resumable uploads included), `/api/uploads*`, `/api/assets*`, `/api/files*`, and serving `/uploads/*` |
| `tasks` | The task board and projects | `/api/tasks*`, `/api/projects*`, and the `task_*` socket messages |
| `voice` | Voice channels and calls | `/api/turn-credentials`; the `voice_*`, `webrtc_signal` and `call_credentials` socket messages; and the call forwarder, whose UDP port (3478 by default, `TURN_PORT`) is never opened |
| `live_video` | Live video fanout | `/api/live` and `/ws/live/*` |
| `federation` | Talking to peer servers | `/api/federation/*`, and no outbound connections to peers are made at startup |
| `push` | Web push notifications | `/api/push/*`, `/api/vapid-public-key` |
| `wallet` | Asking Solana for the Wallet page: a wallet's balances, history, stakes and NFTs, and what can be read about any coin ("Check a coin") | `/api/v2/solana/read` |
| `wallet_payments` | Passing on to Solana the payments people make and sign on their own devices. **Off by default** | `/api/v2/solana/pay`; the Wallet page then says why nothing can be sent |

**Before you turn `wallet_payments` on:** your server would never hold anyone's money or
keys, but in some places passing payments on for other people may need a licence. What was
found, and what was not looked into, is in
`docs/reference/findings/2026-12-22-passing-on-payments.md`. It is not legal advice, and the
decision is yours. Nobody has made a real payment through this yet: `docs/design/wallet.md`, "Before an
owner turns payments on", says what to try first. Both features ask Solana's public servers. Those let one address ask only so much, and
all your people share your server's address, so on a busy server the Wallet page will at
times say that Solana did not answer. `SOLANA_RPC_URL` in `.env` names another Solana server,
one of your own or a provider's. Only with one does "Check a coin" list which accounts hold the most of a coin:
Solana's public servers refuse that question.

Three things worth knowing:

1. **Off means refused, not hidden.** A disabled feature answers HTTP `403` with
   a body that names the feature, and its socket messages are rejected with a
   message explaining why. It is not merely missing from a client's menu. This
   matters most for `vault_backup`: if it were only hidden, anyone with a
   slightly modified client could still fill your disk.
2. **You cannot lock yourself out.** `/health`, `/api/stats`, `/api/peers`,
   `/api/members`, `/api/names`, `/api/server-info`, `/api/profile`, and everything to do with
   identity and moderation are always served, no matter what you switch off. So
   are your own database backups (`backup_run` and friends) - those are you
   acting on your own machine, not a stranger spending your disk.
3. **Your visitors are told.** The live manifest is published on
   `/api/server-info` as a `features` object, so a client can hide what it
   cannot use instead of showing a page that errors, and a federation peer can
   see what your node offers before trying to use it.

The relay prints the switched-off list at startup, so `journalctl -u
humanity-relay` (or `just logs`) answers "why is the market page empty" in one
line. A typo in a feature name, or a value that is not `true`/`false`, leaves
that feature as it is by default: a misconfiguration should never quietly turn something
off, or start passing payments on.

Turning `game` off is the biggest saving on a small box: it stops a simulation
tick loop, a 30-second world save, and two broadcast loops that otherwise run
forever whether or not anyone is playing.

## Configuration

All configuration is via environment variables. Create a `.env` file or set them directly:

```bash
# Required for production
ADMIN_KEYS=your_dilithium3_public_key_hex # Comma-separated admin public keys (Dilithium3 / ML-DSA-65 hex)
API_SECRET=generate_a_random_64_char_hex  # For bot API authentication

# The websites whose pages may call this relay (v0.1139+). The relay's
# WebSocket Origin check, CORS, and CSP all build from this one list. Without
# it the relay names only itself: https://<TURN_PUBLIC_HOST> (below), and for
# chat, any page it served itself over https; never another server's address
# (until 2026-11-20 an unset list meant united-humanity.us's, BUG-329). Its
# log says so at start. Set it when pages on other addresses must reach it.
# The desktop app and the node's own localhost web client are always allowed.
# scripts/provision-vps.sh writes it for you from HUMANITY_DOMAIN.
ALLOWED_ORIGINS=https://your-domain.example,https://chat.your-domain.example

# The names people's apps reach this relay by, comma-separated, each a host name or
# address with :port when people type one (2026-11-21). Every request and sign-in a
# person's app makes names the address it connected to, and the relay refuses a
# signature made for any name it does not answer to, so a server cannot pass on what
# someone signed for it. The relay also answers to every https:// origin in
# ALLOWED_ORIGINS and to TURN_PUBLIC_HOST, so a node on its own domain needs nothing
# more; add an onion address (scripts/tor-onion-setup.sh writes it), a second domain,
# or an address and port people type (203.0.113.9:3210). A name that means "this
# computer" (127.0.0.1, localhost) is taken only from this computer, and a local
# network name (192.168.1.5:3210, mypc.local) only from that network, judged by the
# connection's own address. A connection carrying a forwarding header (X-Real-IP,
# X-Forwarded-For, Forwarded, Via: nginx sends one) is never local. But a forwarder
# that adds NO header (Tor, frp, ngrok, playit, a Whonix gateway) hands every visitor
# over from its own address: on this computer that is 127.0.0.1, and on another device
# of your network (Tor on a router, a Raspberry Pi or a NAS) a local address, so its
# visitors would count as this computer or as your household. So point every
# forwarder at 127.0.0.1 on THIS computer, at PORT, and beside a public name list no
# loopback name and no local-network name (2026-11-21; the log warns when the list
# mixes a public name with a local one). With no name at all the relay refuses every
# signed request and sign-in, and its log says so at start. scripts/provision-vps.sh
# writes your domains here; the desktop's Host a node section has a Public address
# field for it, and lists your local address beside it only when you tick "Also
# answer on my local network".
PUBLIC_HOSTS=your-domain.example,chat.your-domain.example

# The owner's door (optional, 2026-11-21): a second port the relay listens on at
# 127.0.0.1 only, the way the owner's own app reaches the node. Its names
# (127.0.0.1, localhost and [::1] at that port) are taken there alone, and only for
# HUMANITY_OWNER_ADMIN_KEY's key, so it is no address to share, and a forwarder
# pointed at it by mistake hands over nothing anyone else signed. The desktop's Host
# a node section always opens one, at the node's port and one.
# OWNER_PORT=3211
# HUMANITY_OWNER_ADMIN_KEY=<your key, lowercase hex>

# The onion door (optional, 2026-11-29): a port the relay listens on at 127.0.0.1
# only, for your Tor onion service, which must point at it with
# `HiddenServicePort 80 127.0.0.1:3212` and send each connection's circuit with
# `HiddenServiceExportCircuitID haproxy` (scripts/tor-onion-setup.sh writes both and
# this line). It takes only connections that begin with Tor's PROXY line, and counts
# each Tor circuit as its own address, so onion visitors stop sharing one. Not PORT,
# not OWNER_PORT; without it there is no onion door. docs/admin/tor-onion-service.md.
# ONION_PORT=3212

# The node is on a Tailscale network (optional, 2026-11-21): 1 lets a client with any
# address in 100.64.0.0/10 use the node's Tailscale address and its MagicDNS
# one-word name. Without it an address in that range counts as its own network,
# because internet providers give the same range to their customers.
# ON_TAILNET=1

# Where it listens (both optional; "Run your own node" above explains them)
PORT=3210                                  # Port (default 3210)
BIND_ADDRESS=0.0.0.0                       # Address (default 0.0.0.0, every interface;
                                           # 127.0.0.1 = this computer only, enough when
                                           # nginx on the same box is the way in)

# Required for CALLS through your server when it listens on every interface:
# the name callers are told to reach its call forwarder at (UDP 3478 by default,
# docs/admin/call-forwarder.md). Without it the forwarder is not started and
# calls say the server is not set up for them; the log names this setting.
TURN_PUBLIC_HOST=your-domain.example

# Optional
WEBHOOK_URL=https://your-webhook-endpoint # Notified on new messages
WEBHOOK_TOKEN=your_webhook_bearer_token   # Auth for webhook calls
WEBHOOK_SECRET=random_hex_for_github      # HMAC-SHA256 for GitHub webhooks
RUST_LOG=info                              # Logging level (trace/debug/info/warn/error)
```

### Generate Secrets

```bash
# Generate a random API secret
openssl rand -hex 32

# Your admin key is your Dilithium3 / ML-DSA-65 public key from the chat client
# (visible in sidebar after connecting)
```

---

## Production Setup (Linux + nginx)

### 1. Create a dedicated user

```bash
sudo useradd -r -s /bin/false humanity
sudo mkdir -p /opt/Humanity
sudo chown humanity:humanity /opt/Humanity
```

### 2. Get the code and the program

The repository (the website's files, the data the relay reads, the scripts), then the ready-made
program for this machine's processor, checked against its `.sha256`:

```bash
cd /opt/Humanity
git clone https://github.com/Shaostoul/Humanity.git .

case "$(uname -m)/$(getconf LONG_BIT)" in
  x86_64/64)  RELAY=HumanityOS-relay-linux-x64 ;;
  aarch64/64) RELAY=HumanityOS-relay-linux-arm64 ;;
  */32|arm*)  echo "This is a 32-bit system: the server needs a 64-bit one (on a Raspberry Pi, Raspberry Pi OS (64-bit))" ;;
  *)          echo "No ready-made server for $(uname -m): build it from source (below)" ;;
esac
mkdir -p target/release && cd target/release
wget https://github.com/Shaostoul/Humanity/releases/latest/download/$RELAY
wget https://github.com/Shaostoul/Humanity/releases/latest/download/$RELAY.sha256
sha256sum -c $RELAY.sha256 && mv $RELAY HumanityOS && chmod 755 HumanityOS && rm $RELAY.sha256
cd /opt/Humanity
```

Or build it from source instead (1 to 2 GB of memory and a long wait; not on a small Pi):

```bash
cargo build --release --features relay --no-default-features
```

### 3. Create systemd service

```ini
# /etc/systemd/system/humanity-relay.service
[Unit]
Description=Humanity Network Relay
# Start once the clock is set (2026-11-21): the relay refuses a signed request made before
# its own start, so a relay that starts on a clock still wrong at boot refuses everything
# until the clock catches up. Enable systemd-time-wait-sync.service for this to wait for a
# real time sync (scripts/provision-vps.sh does, with a 90-second limit).
After=network.target time-sync.target
Wants=time-sync.target

[Service]
Type=simple
User=humanity
Group=humanity
WorkingDirectory=/opt/Humanity
ExecStart=/opt/Humanity/target/release/HumanityOS --headless
EnvironmentFile=/opt/Humanity/.env
Restart=always
RestartSec=5

# Security hardening.
#
# ProtectSystem=strict mounts the whole filesystem read-only, so every directory
# the relay writes to has to be listed in ReadWritePaths. `backups/` is resolved
# relative to WorkingDirectory (src/relay/storage/backups.rs), so it is
# /opt/Humanity/backups, and leaving it out makes the in-app "Back up now"
# button fail on every click while the backup list just looks empty.
ProtectSystem=strict
ProtectHome=true
ReadWritePaths=/opt/Humanity/data /opt/Humanity/backups
NoNewPrivileges=true
PrivateTmp=true
# Every file the relay makes (its database, log, backups and keys) readable by its own
# account alone. The relay also tightens what is already there at every start.
UMask=0077
# Every socket is an open file, beside the database, the log and the uploads. The default
# soft limit (1024) would refuse sockets before the relay's own limits decide; the relay
# goes by this number too when it works out how many people it has room for
# (docs/design/flood-defense.md, section 24).
LimitNOFILE=65536

[Install]
WantedBy=multi-user.target
```

```bash
# Create .env with secrets.
#
# Note the heredoc delimiter is UNQUOTED. With <<'EOF' the shell suppresses
# command substitution and writes the literal characters $(openssl rand -hex 32)
# into the file, so every node that followed this recipe would share one
# publicly documented API_SECRET. Unquoted, the command actually runs.
sudo tee /opt/Humanity/.env > /dev/null << EOF
ADMIN_KEYS=your_public_key_here
API_SECRET=$(openssl rand -hex 32)
RUST_LOG=info
EOF
sudo chmod 600 /opt/Humanity/.env

# ALREADY RAN THIS WITH THE OLD QUOTED HEREDOC? Your .env holds the literal
# text "$(openssl rand -hex 32)" rather than a secret, and so does every other
# node provisioned from that version of this guide. Rotate now:
#   sudo sed -i "s|^API_SECRET=.*|API_SECRET=$(openssl rand -hex 32)|" /opt/Humanity/.env
#   sudo systemctl restart humanity-relay

# Confirm you got a real secret and not the literal text. This must print 64
# hex characters; if it prints "$(openssl rand -hex 32)", the heredoc was
# quoted and the secret is not secret.
sudo grep API_SECRET /opt/Humanity/.env

# Enable and start
sudo systemctl daemon-reload
sudo systemctl enable humanity-relay
sudo systemctl start humanity-relay
```

### 4. Set up nginx with TLS

**nginx must pass the Host on WITH its port** (`proxy_set_header Host $http_host;`, as
every block below does, never `$host`): every signed request names the address the
person's app connected to, port included when it is not 443, and the relay checks it
against the Host it receives. `$host` drops the port, so on a non-default port every
signed request would be refused while sign-in still worked; the refusal says "a
different port, or none" when this is the cause.

```bash
# Install nginx and certbot
sudo apt install nginx certbot
```

**The certificate comes first, then nginx; renewals never stop nginx** (checked against
`scripts/provision-vps.sh` step 11 and `scripts/nginx/humanity.conf` on 2026-12-18). The shipped
config names the certificate's files, so nginx cannot start until they exist. Get the first
certificate with certbot answering on port 80 by itself, once, with nginx stopped. After that every
renewal goes through the running nginx ("webroot": its port-80 server answers Let's Encrypt's check
from `/var/www/letsencrypt`), and a hook reloads nginx when a certificate is renewed. Put your own
domain and email in:

```bash
# 1. The first certificate (nginx stopped, this once)
sudo systemctl stop nginx
sudo certbot certonly --standalone -n --agree-tos -m you@example.com \
    -d your-domain.com -d chat.your-domain.com
# 2. Once nginx runs the shipped config (the steps below), renewals go through it,
#    with a reload after each one (reconfigure tests a renewal, so nginx must be up)
sudo install -d /var/www/letsencrypt /etc/letsencrypt/renewal-hooks/deploy
printf '#!/bin/sh\nsystemctl reload nginx\n' | sudo tee /etc/letsencrypt/renewal-hooks/deploy/reload-nginx.sh
sudo chmod +x /etc/letsencrypt/renewal-hooks/deploy/reload-nginx.sh
# ...after nginx has started:
sudo certbot reconfigure --cert-name your-domain.com --webroot --webroot-path /var/www/letsencrypt -n
```

The shipped config also includes `/etc/letsencrypt/options-ssl-nginx.conf` and
`/etc/letsencrypt/ssl-dhparams.pem`, which only certbot's nginx plugin makes; `provision-vps.sh`
writes both (certbot's standard TLS options and the RFC 7919 ffdhe2048 group), and you can copy
them out of it. Once nginx is running (the next steps), check renewal with
`sudo certbot renew --dry-run`. Never add hooks that stop and start nginx around a renewal: until
2026-12-17 this project's servers did, which took the site down for seconds twice a day and made a
webroot certificate beside it fail to renew.

**The shortest correct path is to install the config this repo already ships**,
which is what `scripts/provision-vps.sh` does and what the live node runs:

```bash
sudo cp scripts/nginx/humanity.conf /etc/nginx/sites-available/humanity
sudo sed -i 's/united-humanity\.us/your-domain.com/g' /etc/nginx/sites-available/humanity
sudo ln -sf /etc/nginx/sites-available/humanity /etc/nginx/sites-enabled/humanity
sudo bash /opt/Humanity/scripts/nginx/room.sh
sudo nginx -t && sudo systemctl restart nginx
```

The script in the middle raises how many connections nginx itself takes, so that it is not full before
the relay is (a server set up before 2026-12-26 needs it once; nobody is disconnected by it).

The annotated version below explains what that config does. Two things in it are
easy to get wrong by hand, and both have bitten this project:

**Rate-limit zones are declared at `http` scope, not inside `server`.**
`limit_req_zone` is only legal in `http{}` (only `limit_req`, the consumer, is
legal in `server` and `location`). Put the declarations in the vhost and
`nginx -t` fails with `"limit_req_zone" directive is not allowed here`, so a
`systemctl restart nginx` takes the site down and it does not come back:

```nginx
# /etc/nginx/conf.d/humanity-limits.conf  <-- a separate file, http scope
limit_req_zone $binary_remote_addr zone=general:10m rate=10r/s;
limit_req_zone $binary_remote_addr zone=upload:10m rate=2r/m;
limit_req_zone $binary_remote_addr zone=resumable:10m rate=120r/m;
```

**Compress the text files.** Debian's nginx has `gzip on`, but its default type list is HTML only,
so scripts and styles go out at full size (the chat's `app.js` was 197 KB where 63 KB does; a phone
on prepaid data pays the difference on every first visit). `provision-vps.sh` writes this snippet;
on a server set up by hand, add it, `nginx -t`, then `systemctl reload nginx`:

```nginx
# /etc/nginx/conf.d/humanity-gzip.conf  <-- http scope
gzip_vary on;
gzip_comp_level 5;
gzip_min_length 1024;
gzip_types text/css text/plain text/xml text/javascript application/javascript application/xml image/svg+xml application/wasm application/manifest+json;
```

JSON is left out on purpose: API answers carry per-person data, and compressing a secret beside text
a visitor controls can leak it a byte at a time (the attack class called BREACH). The one place it is
compressed is `location /data/` in `scripts/nginx/humanity.conf`: the public data files, the same for
every visitor, where a translation of the website is over 1 MB plain and about a third of that packed.

**nginx serves the website from disk; the relay is not a web server.** The relay
only falls back to a `client/` directory that no build step populates, so a vhost
that proxies `/` to it returns 404 for the homepage and every page. `root` and
`try_files` are what serve `web/`.

That means something has to put the site in `/var/www/humanity` first. One
script owns that layout, and both CI's deploy step and `provision-vps.sh` call
it rather than re-implementing it (a second copy of the layout logic is what
served a 404 homepage once already):

```bash
sudo bash scripts/sync-web-root.sh /opt/Humanity /var/www/humanity
```

Re-run it after every update. An empty `/var/www/humanity` with a correct vhost
still gives you a 404.

```nginx
# /etc/nginx/sites-available/humanity
server {
    listen 80;
    server_name your-domain.com;
    return 301 https://$host$request_uri;
}

server {
    listen 443 ssl http2;
    server_name your-domain.com;

    ssl_certificate /etc/letsencrypt/live/your-domain.com/fullchain.pem;
    ssl_certificate_key /etc/letsencrypt/live/your-domain.com/privkey.pem;
    ssl_protocols TLSv1.2 TLSv1.3;

    # Security headers
    add_header X-Content-Type-Options nosniff;
    add_header X-Frame-Options SAMEORIGIN;
    add_header Referrer-Policy strict-origin-when-cross-origin;
    add_header Strict-Transport-Security "max-age=31536000; includeSubDomains" always;

    # The website itself, served from disk. The zones used below are declared
    # in /etc/nginx/conf.d/humanity-limits.conf, NOT here.
    root /var/www/humanity;
    index index.html;

    # WebSocket proxy
    location /ws {
        proxy_pass http://127.0.0.1:3210/ws;
        proxy_http_version 1.1;
        proxy_set_header Upgrade $http_upgrade;
        proxy_set_header Connection "upgrade";
        proxy_set_header Host $http_host;
        proxy_set_header X-Real-IP $remote_addr;
        proxy_read_timeout 86400;
    }

    # API proxy. X-Real-IP is the visitor's address as nginx saw the connection; the Media page's
    # view and download counts tell people apart by it, once a person a day, without keeping it.
    location /api/ {
        limit_req zone=general burst=20 nodelay;
        proxy_pass http://127.0.0.1:3210/api/;
        proxy_set_header Host $http_host;
        proxy_set_header X-Real-IP $remote_addr;
    }

    # Upload proxy. The size limit is the relay's: each role's limit in Server Settings > Roles,
    # at most 1 GB per file. nginx only stops anything past that, and passes the body through as
    # it arrives (no buffering) so the relay can refuse an oversize upload at once. A request
    # over the rate is answered 429 (Too Many Requests) rather than nginx's default 503, which
    # the apps would take for the server being down: on a 429 they wait and try again.
    location /api/upload {
        limit_req zone=upload burst=5 nodelay;
        limit_req_status 429;
        client_max_body_size 1025m;
        proxy_request_buffering off;
        client_body_timeout 300s;
        proxy_send_timeout 900s;
        proxy_read_timeout 900s;
        proxy_pass http://127.0.0.1:3210/api/upload;
        proxy_set_header Host $http_host;
        proxy_set_header X-Real-IP $remote_addr;
    }

    # Resumable Media uploads: a big Media file arrives as many pieces of at most 8 MiB, so this
    # allows many small requests a minute where /api/upload allows a few big ones. nginx picks
    # the longest matching prefix, so this block takes /api/upload/resumable.
    location /api/upload/resumable {
        limit_req zone=resumable burst=20 nodelay;
        limit_req_status 429;
        client_max_body_size 9m;
        proxy_request_buffering off;
        client_body_timeout 300s;
        proxy_send_timeout 300s;
        proxy_read_timeout 900s;
        proxy_pass http://127.0.0.1:3210;
        proxy_set_header Host $http_host;
        proxy_set_header X-Real-IP $remote_addr;
    }

    # Serve uploads
    location /uploads/ {
        proxy_pass http://127.0.0.1:3210/uploads/;
        proxy_set_header X-Real-IP $remote_addr;
        add_header X-Content-Type-Options nosniff;
    }

    # One item's own page on the Files page, /files/12: the relay answers it, with the item's
    # title, description and picture written in for social sites, and with nothing about the item
    # when it is members only or not there. A regular-expression location wins over `location /`
    # below, so /files itself stays the static page from disk. (A regular-expression location's
    # proxy_pass cannot carry a path, so it names the relay alone.) It replaces the static
    # stand-in `location ~ ^/files/[0-9]+$ { try_files /files.html =404; }` on a server that has
    # one: keep only one location for this pattern (see "A server set up before 2026-10-12").
    location ~ ^/files/[0-9]+$ {
        limit_req zone=general burst=10 nodelay;
        limit_req_status 429;
        proxy_pass http://127.0.0.1:3210;
        proxy_http_version 1.1;
        proxy_set_header Host $http_host;
        proxy_set_header X-Real-IP $remote_addr;
        proxy_set_header X-Forwarded-For $proxy_add_x_forwarded_for;
        proxy_set_header X-Forwarded-Proto $scheme;
    }

    # The website, from disk. Clean URLs: /library serves library.html.
    # Proxying this to the relay instead is the mistake that makes every page
    # 404, because the relay's only static fallback is a client/ directory
    # that no build step populates.
    location / {
        try_files $uri $uri.html $uri/ /index.html;
    }
}
```

```bash
# Enable the site (the certificate already exists: see "The certificate comes first" above)
sudo ln -s /etc/nginx/sites-available/humanity /etc/nginx/sites-enabled/
sudo nginx -t && sudo systemctl start nginx
sudo certbot reconfigure --cert-name your-domain.com --webroot --webroot-path /var/www/letsencrypt -n
sudo certbot renew --dry-run
```

**Post-quantum TLS for visitors (checked 2026-12-06).** On Debian 13, whose OpenSSL is 3.5, nginx
offers browsers the hybrid post-quantum key exchange X25519MLKEM768 with no setting at all: leave
`ssl_ecdh_curve` unset, as the config above does (its default, `auto`, takes OpenSSL's own list,
which puts the hybrid first). Debian 12's OpenSSL 3.0 has no ML-KEM, so its visitors get the
classical X25519 instead; do not name `X25519MLKEM768` in `ssl_ecdh_curve` there, because an
OpenSSL that does not know the name stops nginx starting. To see which you have, from any computer
with Node 26 (Node 24 works too; put your domain in both places):

```bash
node -e "require('tls').connect({host:'your-domain.com',port:443,servername:'your-domain.com',ecdhCurve:'X25519MLKEM768'},function(){console.log('hybrid accepted',this.getProtocol());this.end()}).on('error',e=>console.log('refused',e.message))"
```

The relay's own outbound connections (federation, backups to another server, link previews) and
the desktop and phone apps offer the hybrid whatever your server's OpenSSL is: they use the TLS
built into HumanityOS ([cryptography.md](https://github.com/Shaostoul/Humanity/blob/main/docs/reference/cryptography.md), the Transport row).

**A server set up before 2026-10-19** has this location for `^/media/[0-9]+$`: the Files page
was the Media page at `/media` until then, and its item pages moved to `/files/<number>` with
it. Change the pattern in that location to `^/files/[0-9]+$` (the block is otherwise the same),
then `sudo nginx -t && sudo systemctl reload nginx`. Until then an item's page at
`/files/<number>` reaches the site's catch-all location (`try_files $uri $uri.html $uri/ =404`),
which has no such file and answers with nginx's own "404 Not Found" page. The old `/media`
addresses are not kept: nobody used them yet.

**A server set up before 2026-10-12** needs two edits to its nginx config for
the Files page's item pages and counts. Make them by hand in the config the
server runs (`/etc/nginx/sites-enabled/humanity` or wherever yours is). If that
config has ever been changed by hand, do not copy `scripts/nginx/humanity.conf`
over it: the copy would throw those changes away.

1. In the `/api/` location, add `proxy_set_header X-Real-IP $remote_addr;`.
   Without it every visitor counts as the same one person, so the view and
   download counts read low.
2. Add the `location ~ ^/files/[0-9]+$ { ... }` block shown above, inside the
   `server` block that serves the website. If the config already has the static
   stand-in for item pages, `location ~ ^/files/[0-9]+$ { try_files /files.html =404; }`,
   replace that line with the block rather than adding the block beside it:
   nginx uses the first regular-expression location that matches, so with both
   in place one of them is never reached, and if it is the relay's, social sites
   never see an item's title or picture.
3. `sudo nginx -t && sudo systemctl reload nginx`. `nginx -t` checks the file
   before anything changes, and a reload keeps the site up throughout.

**A server set up before 2026-10-22** may be missing `proxy_set_header X-Real-IP
$remote_addr;` in the locations that pass uploads and files to the relay. The
relay limits requests per visitor address from then on, so every location
that passes requests to it needs the header (see "How the relay knows who a
request comes from" under step 5). To see which ones lack it, without changing
anything:

```bash
sudo nginx -T 2>/dev/null | grep -n -E "location |proxy_pass http://127.0.0.1:3210|X-Real-IP"
```

Every `location` whose block has a `proxy_pass http://127.0.0.1:3210` line
needs an `X-Real-IP` line in the same block. Add it by hand (the guide's
example config above has it in all of them: `/ws`, `/api/`, `/api/upload`,
`/api/upload/resumable`, `/uploads/` and the `/files/<number>` block), then
`sudo nginx -t && sudo systemctl reload nginx`.

### 5. Open firewall ports

```bash
sudo ufw allow 22    # SSH
sudo ufw allow 80    # HTTP (redirects to HTTPS)
sudo ufw allow 443   # HTTPS
sudo ufw enable
```

Do NOT expose port 3210, nginx handles all public traffic.

Optionally, add `BIND_ADDRESS=127.0.0.1` to `/opt/Humanity/.env` (then
`sudo systemctl restart humanity-relay`). nginx reaches the relay over
loopback, so nothing changes for users, and the relay then does not listen on
the network at all, so 3210 stays closed even if the firewall is ever changed
by mistake.

**How the relay knows who a request comes from (2026-10-22).** Every request
the relay sees through nginx comes from nginx itself, on 127.0.0.1. The
visitor's own address arrives in the `X-Real-IP` header nginx writes from the
connection (`proxy_set_header X-Real-IP $remote_addr;`), which a visitor
cannot change, since nginx replaces whatever they sent. The relay believes that
header ONLY when the connection comes from a trusted proxy: loopback by
default, or the addresses and networks in `TRUSTED_PROXIES` in
`/opt/Humanity/.env` (for example `TRUSTED_PROXIES=127.0.0.1,10.0.0.0/8` when
nginx runs on another machine of yours; `TRUSTED_PROXIES=none` for a relay
that faces the internet with no proxy). From anyone else every such header is
ignored and the connection's own address counts. Without `X-Real-IP` it reads
`X-Forwarded-For` from the right (the last entry is the one nginx appended; a
visitor can write anything to the left of it). That address COUNTS requests; it
never decides that a visitor is on this computer or this local network (whether a
signature made for a loopback or LAN name is taken): only the connection's own
address does, and a connection carrying any forwarding header is never local
(2026-11-21, `src/relay/client_addr.rs` `direct_peer`). A forwarder that adds no
header is a different case: its visitors arrive from the forwarder's own address,
which is why every forwarder points at 127.0.0.1 on this computer and a relay with
a public name lists no loopback or local-network name (`PUBLIC_HOSTS`, above).

The relay uses that address for its own per-address limits on every route
(`src/relay/ip_limit.rs`): the bot API's `/api/send` and the other routes
authenticated by a shared secret (20 at once, then 1 a second), costly public
reads such as search (the same), other writes (30, then 2 a second), a
member's signed reads of a conversation (120, then 10 a second), uploads,
reads, sockets and files (more generous). Over a limit the answer is `429 Too
Many Requests` with `Retry-After`, and an address that keeps asking anyway
waits longer each time (1, 1, 2, 3, 5, 8, 13, then 21 seconds). It also uses it for
the WebSocket's limits (sign-in attempts a minute, new accounts an hour) and
for the Files page's view and download counts, which hold an address in memory
for the day only and write nothing about who looked, only the numbers.

So **every location that passes requests to the relay needs `proxy_set_header
X-Real-IP $remote_addr;`**. A location without it sends every visitor as
nginx's own address: they then share one allowance (ten times a single
address's, so the site stays usable, but one heavy visitor can use it up for
everyone) and count as one person on the Files page. If nginx itself sits
behind another proxy or a CDN, set nginx's real-IP module up for it first, or
every visitor arrives as that proxy's address. A config from before 2026-10-12
lacks the header in `/api/`, and one from before 2026-10-22 in the upload
locations and `/uploads/`: see "A server set up before 2026-10-22" under step 4.

---

## Federation

### What federation means (in plain words)

Federation is servers agreeing to talk to each other. Without it, your
server is a private island: only people who connect directly to your
address can see each other. With it, your server and another server
exchange **signed profiles** (so people on both servers can recognise each
other) and discover one another's existence. Your messages and data stay
on your server, except in the rooms you mark **Federated** (Server
Settings > Channels): those rooms are shared, so what is said there is
also kept by the linked servers that share them. That goes for what was
said before the link too: once two servers are linked, each copies the
other's own earlier posts in the shared rooms that are open to Anyone
(not posts older than your server keeps messages), and a copy your
moderators remove is not copied again. In a shared room, the
server a message was posted on decides its edits and deletes everywhere,
and a person banned on one server cannot post in the rooms it shares
(each server's own rooms stay its own call). The details are in
`docs/design/federation-activation.md`; to check a live pair end to end,
follow [federation-live-check.md](https://github.com/Shaostoul/Humanity/blob/main/docs/admin/federation-live-check.md).

You do not need federation to use your server. A family server that never
federates works fine forever. Federate when you want your community to be
visible to the wider network.

### The technical part

Your server automatically generates a Dilithium3 / ML-DSA-65 keypair on first run (federation object signing and profile gossip are Dilithium3). Other servers can discover yours via:

```
GET https://your-domain.com/api/server-info
```

### Joining the Federation

1. Run your server publicly with a domain and TLS (the Production Setup
   section above).
2. Ask an existing server's admin to add you. **The easiest first partner
   is united-humanity.us itself**: join its chat at
   [united-humanity.us/chat](https://united-humanity.us/chat), say hello
   in `#global`, and ask Shaostoul (the operator) to federate with your
   domain. There is no application form and it costs nothing.
3. They run `/server-add https://your-domain.com` on their side. You can
   also add THEM from your side the same way -- federation links are
   per-direction.
4. **Check that it worked:** open
   `https://your-domain.com/api/federation/servers` in a browser -- the
   other server should be listed. On theirs, yours should appear the same
   way. Profile gossip then flows automatically; there is nothing else to
   switch on.
5. Trust tiers are assigned based on verification and Accord adoption:
   - **Tier 3 (🟢):** Verified identity + publicly adopted the Humanity Accord
   - **Tier 2 (🟡):** Verified identity only
   - **Tier 1 (🔵):** Unverified + Accord adopted
   - **Tier 0 (⚪):** Unverified

To earn the highest trust tier, publicly adopt the [Humanity Accord](/library#humanity-accord) and verify your server identity with an existing trusted server admin.

---

## Admin Commands

Once connected with your admin key, you have access to:

| Command | Description |
|---------|-------------|
| `/verify <name>` | Give somebody the verified badge (on a new server only verified people enter the shared world) |
| `/mod <name>` | Promote user to moderator |
| `/kick <name>` | Disconnect a user |
| `/ban <name>` | Ban a user, until an admin types `/unban <name>` (admins only) |
| `/mute <name>` | Mute a user, until you type `/unmute <name>`: a mute has no end time of its own |
| `/lockdown` | Close the server to new people, or open it again (in the app: Server Settings > Security, "Who may join") |
| `/invite` | Make a code that lets one person in while it is closed, for 24 hours; admins and mods (in the app: Joining, "A code for one person") |
| `/channel-create <name>` | Create a new channel |
| `/channel-delete <name>` | Delete a channel |
| `/wipe` | Delete all messages in the CURRENT channel, without asking first (admin only; in the app: Clean up, where you pick the channel and it asks) |
| `/wipe-all` | Delete all messages in every channel, without asking first (admin only; in the app: Clean up) |
| `/server-add <url>` | Add a federated server |
| `/server-trust <server_id> <0-3>` | Set federation trust tier |

**What a mute takes away.** A muted person still reads everything they could before, can take down what
they wrote, and can write to your admins and moderators. They can't post, change an old message,
react, comment, write a review, call anyone else, speak in a voice room or go live, and a stream or a
voice room they are already in ends for them. **What a ban takes away:** they are
disconnected at once, and their key is refused whenever it connects again. **Either one** also takes their shops, offers and listings out of your server's
market and turns away anything they send to it. Nothing is deleted: all of it is back when
you lift the ban or the mute. They can still take down an offer of their own meanwhile, and votes and
account recovery work as before. Other servers decide for themselves.

**Who may go live** is a separate choice: Server Settings > Roles has the switch **Going live with video**. Off under
**The whole server**, nobody can go live on your server; off for a role, nobody with that role
can. Both start on for every role. Turning one off ends a stream that is already going within
seconds, and tells the person which of the two it was.

Since 2026-12-18 (BUG-535) a kick, ban or mute and their undoing, whether typed here, pressed on a
profile's buttons or decided on a report, and the typed `/verify`, `/unverify` and `/donor`, each
write a row in **Server Settings > Every action**: what was done, never to
whom. Before that, only what Server Settings itself ran was logged.

---

## Updating

```bash
cd /opt/Humanity
git pull
cargo build --release --features relay --no-default-features
sudo systemctl restart humanity-relay
```

That is the build-from-source way. With the ready-made program, fetch the release's program
again as in Production Setup step 2 (the same lines pick x86-64 or arm64) and restart; or let the
release follower below do all of it every hour.

Clients auto-detect the server update and reload automatically.

### Staying current by itself (recommended for any node besides the main one)

A relay that nobody updates falls behind, and when the protocol changes it can stop talking to the
others: public.guide sat on a two-month-old version and was cut off from united-humanity.us for five
weeks that way (BUG-192). `scripts/relay-follow-releases.sh` keeps a node on the latest release by
itself, every hour: it downloads the release's relay for this machine (`-x64` or `-arm64`, by
`uname -m`; on a 32-bit system it says that a 64-bit one is needed and changes nothing) and
checks its sha256, backs up the database
and the running program, checks the repo out at the release, restarts, and waits for `/health`.
If the relay does not come back healthy within about a minute it puts everything back (program,
files, database) and waits for a newer release.

What it takes care of, so you do not have to:

- **It only goes forward.** It installs a release only when it is newer than the one running, so a
  "Latest" release on GitHub that is older (it has happened) is ignored.
- **Your edits to tracked files stay.** If you changed `data/server-config.json` (or any other file
  the repo carries), the edits are carried onto each release. If a release changed the same lines,
  it does not update at all: nothing is touched, the journal names the files, and that release is
  skipped. Merge by hand, then delete `/var/lib/humanity-follow/skipped_tag` to let it try again.
  A changed executable bit is not counted as an edit. A file of your own at a path a release
  starts carrying is copied to `/var/lib/humanity-follow/local-files.before-*` first, and the
  journal says so.
- **A roll back leaves the relay able to run.** The database goes back with the owner and mode the
  live file had (the relay's own user must be able to write it), and the watchdog script stays
  executable.
- **An interrupted update is undone.** If a run is stopped partway (its time limit, a reboot), the
  next run finds the record it left in `/var/lib/humanity-follow/pending`, rolls that update back
  and skips the release. If even a roll back cannot finish, the record becomes `pending.failed`
  and nothing more happens until you have looked at it and deleted it.
- **Backups are root-only.** `/var/lib/humanity-follow` (the database backups, the previous
  program, your saved edits) is readable by root alone. It keeps the newest three of each.

The script runs from `/usr/local/lib/humanity/`, outside the checkout, because a roll back to an
older release would delete a copy inside it. After each successful update, and on every hourly
run that finds the node already current, it runs the release's `scripts/install-server-files.sh`,
which installs the release's copy of every file the node runs from outside the checkout (listed in
`scripts/server-files.txt`: this script, the backup script in `/usr/local/bin`, and the units of
the backup, the disk guard, the watchdog and the follower). Each one goes in by rename, the journal
names every file it replaced, and a changed unit is followed by a `systemctl daemon-reload`. So
fixes to any of them arrive with the releases, and a copy installed by hand is put right within the
hour: public.guide restarted every 30 minutes for two days in November 2026 because its backup
script was a stale hand-installed copy that nothing refreshed (BUG-252).

Install it from `main`, not from your checkout: the checkout is at the release you run, which
may carry an older copy (or none).

```bash
sudo git -C /opt/Humanity fetch -q origin main
sudo install -d -m 755 /usr/local/lib/humanity
sudo git -C /opt/Humanity show origin/main:scripts/relay-follow-releases.sh | sudo tee /usr/local/lib/humanity/relay-follow-releases.sh >/dev/null
sudo chmod 755 /usr/local/lib/humanity/relay-follow-releases.sh
sudo git -C /opt/Humanity show origin/main:scripts/systemd/humanity-relay-follow.service | sudo tee /etc/systemd/system/humanity-relay-follow.service >/dev/null
sudo git -C /opt/Humanity show origin/main:scripts/systemd/humanity-relay-follow.timer | sudo tee /etc/systemd/system/humanity-relay-follow.timer >/dev/null
sudo systemctl daemon-reload
sudo systemctl enable --now humanity-relay-follow.timer
journalctl -u humanity-relay-follow   # what it did, run by run
```

If an older copy of the unit pointed into `/opt/Humanity/scripts/`, run these lines again: the
unit now runs the copy in `/usr/local/lib/humanity/`. While it rolls back it pauses the watchdog's
timer (`humanity-relay-watchdog.timer`, set another with `WATCHDOG_TIMER`). Do not install it on a server that a deploy
pipeline updates from `main` (the pipeline owns that checkout). It needs `curl`, `git` (2.32 or
newer), `sqlite3` and `flock`, all packaged in Debian and Ubuntu.

---

## Troubleshooting

**Server won't start:**
- Check logs: `journalctl -u humanity-relay -f`
- Ensure the data directory is writable by the humanity user
- Verify `.env` file exists and has correct permissions (chmod 600)

**WebSocket won't connect:**
- Ensure nginx is proxying `/ws` correctly
- Check that `proxy_read_timeout` is set high (86400 for 24h)
- Verify TLS certificate is valid

**Users can't register names:**
- Check whether joining is closed (Server Settings > Security, "Who may join", or `/lockdown` to turn it over)
- Check server logs for rate limiting messages

**Uploads failing:**
- Ensure nginx's `client_max_body_size` for `/api/upload` is at least the largest role limit (the relay's own ceiling is 1 GB), with `proxy_request_buffering off`: a smaller nginx limit refuses big uploads before the relay sees them
- Check the role's upload limit and the server-wide upload storage cap in Server Settings
- Check data/uploads/ directory permissions
- Users must be verified to upload
- A big upload to the Files page that stalls with 503 errors from nginx (not the relay's own words): the
  `/api/upload/resumable` location is missing `limit_req_status 429;`, so a refused rate looks like
  a server that is down. With it, the apps see 429 and wait before trying again. The relay's own
  429s (a role's day or hour allowance) carry when the allowance resets.

---

## Architecture

```
Browser ↔ nginx (TLS) ↔ Relay (port 3210)
                              ↓
                         SQLite DB
                         data/uploads/
```

- **Single binary**, no external dependencies
- **SQLite**, embedded database, no setup needed
- **WebSocket**, real-time bidirectional communication
- **Dilithium3 / ML-DSA-65** (FIPS 204), post-quantum cryptographic identity (derived from the BIP39 seed), no passwords
- **Kyber768 / ML-KEM-768** (FIPS 203), end-to-end encrypted DMs (pure ML-KEM to BLAKE3-KDF to AES-256-GCM)

> Cryptography here is summarized. The canonical, always-current crypto inventory lives in the "Cryptography" section of `CLAUDE.md`. Read it before quoting any algorithm.

---

## Privacy

By default, the relay:
- Stores no IP address in its database, and its log names nobody (since 2026-12-08): a sign-in,
  a disconnect, a member joining, a device being linked, a call or a game join is logged as what
  happened, with no key, name or address. A refusal for too many identify attempts or too many new
  identities from one place carries only a short tag of the address (`a-` and 8 hex digits), made
  under a key that is random, lives only in memory and changes every day, so it shows that the
  refusals keep coming from one place and can never be turned back into the address
  (`src/relay/client_addr.rs` `tag_for_log`; `tests/relay_log_privacy_lint.rs` holds every log line
  under `src/relay/` to this). The one exception: when the game world corrects a move no honest app
  makes, the line names the first 16 characters of that player's key (abuse an admin acts on, and
  the multiplayer test rigs count corrections by it). The system log that holds it (journald) is
  kept 14 days and no longer: `scripts/provision-vps.sh` installs
  `/etc/systemd/journald.conf.d/90-humanity-retention.conf` (`[Journal]`, `MaxRetentionSec=14day`)
  and its final checks fail without it (the operator's choice, 2026-12-09; united-humanity.us has it
  since that day). On a machine you set up by hand, put the same two lines in that file and run
  `systemctl restart systemd-journald`. Lines an older relay wrote go as they pass 14 days. nginx in
  front of it keeps access logs
  with addresses; the provisioned rotation keeps today's file and 2 older ones, about 3 days, for
  fail2ban (`/etc/logrotate.d/nginx`, `daily`, `rotate 2`; checked on united-humanity.us 2026-10-12
  and 2026-11-07).
- Runs no analytics, ads or tracking scripts, and sets no cookies (bug reports, with the browser
  name sent with them, are public until BUG-280 is fixed)
- Does NOT require email or phone
- Stores messages in SQLite; direct messages only as sealed ciphertext in a mailbox with no sender
  column, removed after `dm_mailbox_ttl_days` (30 by default)
- Stores uploaded files in data/uploads/, within each role's limits (Server settings, Roles: the
  largest file, a day's total, an hour's count, and how much private files one person may keep).
  Files from direct messages and groups arrive already encrypted by the sender's app, so the server
  cannot open them, and leave after the DM mailbox lifetime.

You control your server. You control the data. Deleting the database file removes what it holds;
its backups, the uploaded files and the logs are separate and go when you delete them too.

The full list of what a server keeps, for how long and who can see it, with the code behind each
part, is [`docs/design/privacy-notice.md`](https://github.com/Shaostoul/Humanity/blob/main/docs/design/privacy-notice.md); the privacy page
united-humanity.us publishes from it is [`docs/outreach/privacy_policy.md`](/library#privacy-policy)
(the website's `/privacy`). A server of your own is yours to describe: its privacy page opens with
a section that names you and uses your own settings once you fill in Who runs this server (above,
"Say who runs your server"); for anything else that differs (your log settings, your linked
servers), copy the page, change it, and link it from your front door.

---

*Public domain. No permission needed. Run your own server and join the federation.*

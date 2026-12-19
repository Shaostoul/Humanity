# BitTorrent Seeder + Magnet URIs

> Status: REBUILT IN THE REPO, NOT SERVING (2026-12-19, rung 1 of GitHub issue 6).
> Step 4 of the [distribution-sovereignty](/library#distribution-mirrors) plan.
>
> **Decision 2026-12-17: keep the seeder and restore it, not retire it.**
> The operator, verbatim: "I want to keep torrent seeding. It'll be useful
> later when millions of people are using it."
>
> **Rung 1, built 2026-12-19 (the repo only; nothing changed on a server).** The seeder of
> v0.129.0 rested on a helper, `/usr/local/bin/torrent-create-and-seed`, that lived only on the
> old server and was lost in the August 2026 rebuild, and on a transmission install that nothing in
> git made. Both are in the repo now:
> - `scripts/vps/regen-releases-manifest` is the whole seeder, the helper folded in. It seeds only
>   where transmission is installed AND the server's own switch is on (Server settings, Services,
>   "Release seeding", default off). It reads the switch from the relay's `/api/server-info`
>   (`release_seeding`) on loopback, never from the database, and no answer counts as off.
> - `scripts/vps/release-seeding.json` holds what a person may change with a text editor: which
>   files are seeded (the `.tar.gz` archives, as before), the trackers, the upload cap and the
>   peer port. The script reads it in the server's checkout, which every deploy updates.
> - `scripts/provision-vps.sh` installs and configures transmission, and opens its TCP peer
>   port, only with `HUMANITY_SEED_RELEASES=1`, and its assertions check both ways.
> - `scripts/tests/release-seeding.test.js` runs the real script against stand-ins for
>   transmission and the relay; `server_info_says_whether_this_server_seeds_releases`
>   (`src/relay/services.rs`) holds the relay's side.
>
> **Rung 2 and after wait for the operator.** Turning seeding on opens a public TCP port and
> spends the server's monthly transfer allowance, so the choices are his: the upload cap (the
> rules file's 512 KB/s is a placeholder), every file or the archives only, and which servers. Then
> a server is provisioned with `HUMANITY_SEED_RELEASES=1`, the switch turned on, and the next
> manifest checked for magnets, and this block and `distribution-mirrors.md` step 4 say it serves.
>
> **Checked against the live server 2026-12-19:** transmission is not installed, and the manifest
> lists ten releases, 150 assets and no magnet. Until rung 2, HTTPS is the only working path: do
> not point a user at a magnet from here. The data-pack pieces this page names
> (`scripts/gen-data-manifest.js`, `scripts/lib/release-files.js`, `src/updater/data_sync.rs`)
> exist as described.

The design below is what a server runs once seeding is on: an
always-on BitTorrent seeder for every release archive, with magnet URIs
published in the manifest at
[united-humanity.us/releases/manifest.json](https://united-humanity.us/releases/manifest.json).
Client devices that download a release become seeders themselves, so the
swarm scales with users, exactly the architecture
[`distribution-mirrors.md`](/library#distribution-mirrors) describes.

## What's running

| Component | Where | Notes |
|-----------|-------|-------|
| `transmission-daemon` | systemd unit, installed by `scripts/provision-vps.sh` only with `HUMANITY_SEED_RELEASES=1` | Seeds each release archive in place, from `/var/www/humanity/releases/<tag>/`: no copy. Its control port (RPC) listens on `127.0.0.1:9091` only, behind a password. Upload capped; it never downloads. Runs as `debian-transmission`. Started and stopped from Server settings, Services (`src/relay/services.rs`). |
| `/etc/transmission-daemon/settings.json` | config | Written by provisioning while the daemon is stopped (it writes its settings back when it stops). The password is generated on the server at install and kept in `/root/.transmission-rpc-password` (mode 600, never in git); scripts hand it to `transmission-remote` through `TR_AUTH` (`-ne`), never on a command line, where any user could read it. |
| Peer port | `51413`, TCP only | Opened in nftables only with `HUMANITY_SEED_RELEASES=1`. DHT, uTP and local peer discovery are off, so the seeder needs no public UDP port: the 2026-08-07 null-route came from a UDP service on the server (coturn) used to flood others. Turning DHT or uTP on would need a UDP rule, a policy choice for the operator. |
| `/usr/local/bin/regen-releases-manifest` | script, installed by every deploy (`scripts/server-files.txt`) | Each run, with transmission installed and the switch on: makes a `.torrent` beside each file the rules name (WebSeed and trackers set; written under a temporary name and renamed when whole), hands any new one to the daemon with its release folder as the download folder, and takes out torrents whose file is gone. With the switch off it takes every release torrent out of the daemon (the files stay: they are the HTTPS downloads). Then it writes manifest.json, listing the `.torrent` files and magnets only while seeding. Idempotent. Without transmission it writes the HTTPS-only manifest it always did. |
| `scripts/vps/release-seeding.json` | rules, read in the checkout (`/opt/Humanity`) | Which files are seeded, the trackers, the upload cap and the peer port: a text file a person can change. Provisioning writes the cap and port into transmission's settings. |
| `.torrent` files | `/var/www/humanity/releases/<tag>/*.torrent` | Beside each seeded file. Downloadable over HTTPS like any other asset, and listed only while seeding. |

## Public tracker layer

For coordination only, peer-to-peer transfer is direct between peers.
Trackers used, the `trackers` list in `scripts/vps/release-seeding.json` (URL-encoded into every
magnet URI):

- `udp://tracker.opentrackr.org:1337/announce`
- `udp://open.demonii.com:1337/announce`
- `udp://open.tracker.cl:1337/announce`
- `udp://exodus.desync.com:6969/announce`

The 2026-04 list also named `tracker.openbittorrent.com`, offline for years; rung 1 dropped it.
Trackers are how peers find the seeder, since it runs without DHT (above); peer exchange (PEX) is
on, so peers pass each other along and the swarm survives any one tracker going down. A self-hosted tracker (opentracker on the VPS) is a
sensible follow-up but not required: the **WebSeed** below makes the
critical path tracker-independent.

## WebSeed fallback

Every torrent the script makes includes a WebSeed
URL (`-w`) that points back at the file's HTTPS URL on the VPS mirror.
Result: even with **zero peers and every tracker down**, BitTorrent
clients fall back to plain HTTPS GETs from `united-humanity.us/releases/`
and the download still completes. BitTorrent becomes a P2P amplification
layer on top of HTTP, not a replacement.

## How the manifest exposes torrents

`manifest.json` lists every release version's assets. While the server seeds, each file the
rules name (the `.tar.gz` archives) that has a sibling `.torrent` on disk carries a `magnet`
field with a one-click magnet URI, and the `.torrent` files are listed too; switched off, the
manifest lists neither:

```json
{
  "tag": "v0.128.3",
  "assets": [
    {
      "name": "HumanityOS-windows-x64.tar.gz",
      "size": 38625582,
      "url": "https://united-humanity.us/releases/v0.128.3/HumanityOS-windows-x64.tar.gz",
      "magnet": "magnet:?xt=urn:btih:60e9381fc949dfb10af4b69440e5bc0cf12afde0&dn=HumanityOS-windows-x64.tar.gz&tr=..."
    },
    {
      "name": "HumanityOS-windows-x64.tar.gz.torrent",
      "size": 24200,
      "url": "https://united-humanity.us/releases/v0.128.3/HumanityOS-windows-x64.tar.gz.torrent"
    },
    ...
  ]
}
```

Three ways for clients to fetch a release, in order of bandwidth-friendliness:

1. **Magnet URI**, paste into any BitTorrent client. Joins the swarm,
   pulls from peers + WebSeed simultaneously.
2. **`.torrent` file**, HTTPS-download the torrent file from the URL,
   load it in a BitTorrent client. Same effect as the magnet but works
   with clients that prefer files.
3. **Plain HTTPS**, direct download via the `url` field. Always works,
   no peer-to-peer involvement.

The auto-updater currently uses #3. A follow-up will let it pick #1
when a `magnet` field is present (BitTorrent for the bulk download,
HTTPS for the version manifest).

## Operations

| Action | Command |
|--------|---------|
| Install the seeder (the operator's call: rung 2) | `HUMANITY_SEED_RELEASES=1` when running `scripts/provision-vps.sh` |
| Turn seeding on or off | Server settings, Services, the Release seeding row's switch; it takes effect at the next manifest run |
| Start or stop the daemon | the same row's Start and Stop, or `ssh humanity-vps 'systemctl stop transmission-daemon'` |
| List active torrents | `ssh humanity-vps 'TR_AUTH="humanity:$(cat /root/.transmission-rpc-password)" transmission-remote -ne -l'` (the password through the environment, never the command line) |
| Seed status of one torrent | the same, with `-t <id> -i` in place of `-l` |
| Regenerate manifest + seed new releases | `ssh humanity-vps /usr/local/bin/regen-releases-manifest` |
| Seed more kinds of file | add their ending to `seed_suffixes` in `scripts/vps/release-seeding.json`, then regenerate |
| Show magnet URI for a .torrent | `ssh humanity-vps 'transmission-show -m <torrent-path>'` |

## CI integration

No workflow change was needed for v0.129.0, `mirror-to-vps` already
calls `/usr/local/bin/regen-releases-manifest` after the files land
(since 2026-11-09, BUG-288, `/usr/local/bin/humanity-mirror-release`
pulls them from the GitHub release and runs it; it was an scp upload
before), and that script does both seeding (while the switch is on) and manifest generation. New
releases get torrents within seconds of the binaries landing on the VPS. The disk guard runs it
too after deleting old releases, which takes their torrents out of the daemon. It seeds and lists published release folders only,
never the puller's hidden `.<tag>.partial` staging folder.

## Backfill

v0.122.0 → v0.128.3 release bundles were seeded retroactively at the
v0.129.0 install, 36 torrents totalling ~1.4 GB, all the historical
`.tar.gz` files from the period before the BitTorrent layer existed.
Future releases extend this automatically.

## Layered architecture (Step 4.5, v0.130.0)

A single 38 MB whole-bundle is wasteful when most updates are 4 KB
data tweaks. The layered model ships three tiers per release:

| Tier | Asset | Size | Update cadence |
|------|-------|------|-----------------|
| 1. Whole-bundle | `HumanityOS-<platform>.tar.gz` | ~38 MB | First-install convenience |
| 2. Layered packages | `HumanityOS-<platform>.exe` (binary only) + `HumanityOS-data-<version>.tar.gz` (data + assets, no binary) | ~33 MB + ~25 MB | Day-2 updates: pull only the layer that changed |
| 3. File-level manifest | `data-manifest-<version>.json`, per-file size and SHA-256 hash | ~1 MB | File-level delta sync, fetch only files whose hash differs (the phone app does, since 2026-11-29) |

The `data-manifest-<version>.json` lists exactly the files the data archive
carries (since 2026-11-10: both are made from one list,
`scripts/lib/release-files.js`, which also feeds the platform bundles: `data/`,
`assets/icons/`, `shaders/`, `models/`, `textures/` and `audio/`, and the licence
files, less its left-out rules, such as the garments' source PNGs the app never
reads; before that the manifest walked only `data/`, `assets/icons/` and
`assets/shaders/`, so it named none of the models, textures or sounds), each with:

- relative path (POSIX)
- byte size
- SHA-256 hash (hex)
- `world: true` when only the 3D world reads it (the phone app, which has no 3D world yet, skips it)
- `compiled_in: true` when the program carries it too (its data folder refresh writes it)

THE PHONE APP SYNCS FROM IT (2026-11-29, `src/updater/data_sync.rs`, docs/design/platforms.md rung
A2 "Smaller updates"): the release's SIGNED manifest lists this file's SHA-256, so every file hash is
vouched for by the release keys; the app compares the files it holds with the list and fetches only
the ones that differ, from GitHub's raw file host at the release's tag, each checked against its hash.
Until that day each entry also carried a per-file URL on the Forgejo mirror (1.2 MB of the 2.1 MB
file, which nothing read); the app knows where files are, and the hash decides what is kept, so any
host serves.

> **Why the app does not fetch files from Forgejo (history, updated 2026-12-18).** On 2026-09-14
> the certificate served for `git.united-humanity.us` did not name it (it covered only
> `united-humanity.us` and `chat.united-humanity.us`), so every client that checks TLS refused the
> per-file URLs the manifest then carried. Both halves are settled: the manifest no longer names
> Forgejo (above), and the git mirror has its own certificate, which renews by webroot through
> the running nginx like every certificate on the servers since 2026-12-17
> ([forgejo-setup.md](https://github.com/Shaostoul/Humanity/blob/main/docs/admin/forgejo-setup.md), `scripts/provision-vps.sh` "RENEWAL").

Generated by `scripts/gen-data-manifest.js` (Node, stdlib only, no
extra deps). Runs automatically in the `bundle-data` CI job and is
backfilled to `/var/www/humanity/releases/<tag>/` for v0.122.0 onward.

## Future work

- **Self-hosted tracker** (opentracker on the VPS) for full sovereignty
  on the coordination layer. Not blocking, the WebSeed makes the
  critical path tracker-independent.
- **Auto-updater integration**, let the in-app updater prefer the
  `magnet` URI over the plain HTTPS `url` when a torrent client
  capability is detected.
- **File-level delta sync in the desktop's auto-updater**: the phone app
  does it since 2026-11-29 (`src/updater/data_sync.rs`); the desktop still
  replaces only its exe (docs/design/platforms.md, "Smaller updates", rung S5).
- **Update preview UI**, `/download` page on the website and `/updates`
  page in the native app, showing exactly which files will change before
  the user clicks Apply.
- **Forgejo CI runner**, eventually seed via Forgejo's CI instead of
  GitHub Actions, so the seeder lifecycle is fully sovereign.
- **Torrent for Internet Archive** (Step 5), uploading each release
  to Internet Archive automatically generates an additional permanent
  free seeder. Adds resilience without extra VPS bandwidth.
- **Binary deltas** (bsdiff/courgette) so even the binary-layer updates
  shrink to kilobytes between releases.

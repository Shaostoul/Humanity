# BitTorrent Seeder + Magnet URIs

> Status: BUILT but NOT CURRENTLY SERVING (checked 2026-09-14).
> Step 4 of the [distribution-sovereignty](/library#distribution-mirrors) plan.
>
> The seeder and the manifest wiring shipped in v0.129.0, but the live
> manifest carries no magnets today. Fetched on 2026-09-14 it lists ten
> releases, v0.1296.0 through v0.1304.0, with 140 asset entries and ZERO
> `magnet` fields, and the `.torrent` sibling of a release archive
> returns 404 while the archive itself returns 200. So the two
> bandwidth-friendly fetch methods described below do not currently
> exist, and HTTPS is the only working path. Do not point a user at a
> magnet from here until the manifest carries one again.
>
> **Decision 2026-12-17: keep the seeder and restore it, not retire it.**
> The operator, verbatim: "I want to keep torrent seeding. It'll be useful
> later when millions of people are using it." So the torrent layer stays
> in the design, and this page stays the description of what the VPS runs
> once seeding is back. Restoring it is work for a session with server
> access (tracked in GitHub issue #6): put transmission back in
> `scripts/provision-vps.sh` with its RPC bound to `127.0.0.1:9091` and
> peer port 51413 open, install it on the server, and check that the next
> `regen-releases-manifest` run writes magnet fields and `.torrent`
> siblings. Then update this status block and `distribution-mirrors.md`
> step 4 to say the layer is serving.
>
> **Checked against the code 2026-12-16: why it is not serving.** `scripts/provision-vps.sh`, which
> built today's servers after the August 2026 rebuild, does not install transmission (its header
> lists it as "reinstate later"), and `scripts/vps/regen-releases-manifest` skips its seeding half
> when `transmission-remote` is absent and still writes a complete HTTPS-only manifest. So no magnet
> appears until transmission is installed on a server again; the next manifest run then picks the
> torrents up by itself. The data-pack pieces this page names (`scripts/gen-data-manifest.js`,
> `scripts/lib/release-files.js`, `src/updater/data_sync.rs`) exist as described.

The design below is what the VPS runs when the seeder is active: an
always-on BitTorrent seeder for every release bundle, with magnet URIs
published in the manifest at
[united-humanity.us/releases/manifest.json](https://united-humanity.us/releases/manifest.json).
Client devices that download a release become seeders themselves, so the
swarm scales with users, exactly the architecture
[`distribution-mirrors.md`](/library#distribution-mirrors) describes.

## What's running

| Component | Where | Notes |
|-----------|-------|-------|
| `transmission-daemon` | systemd unit | Seeds every release bundle. RPC locked to `127.0.0.1:9091`. Runs as `debian-transmission`. |
| `/etc/transmission-daemon/settings.json` | config | RPC password generated at install, stored at `/root/.transmission-rpc-password` for scripts. |
| Peer port | `51413` (TCP + UDP) | Opened on ufw. |
| `/usr/local/bin/torrent-create-and-seed` | script | Creates a `.torrent` for a single file and adds it to transmission. Multi-tracker (5 public trackers) + WebSeed pointing back at the HTTP mirror. |
| `/usr/local/bin/regen-releases-manifest` | script | Two phases: (1) seed any unseeded `.tar.gz` in the release tree, (2) regenerate manifest.json with magnet URIs. Idempotent. |
| `.torrent` files | `/var/www/humanity/releases/<tag>/*.torrent` | Sibling to each `.tar.gz`. Downloadable via HTTPS like any other asset. |

## Public tracker layer

For coordination only, peer-to-peer transfer is direct between peers.
Trackers used (URL-encoded into every magnet URI):

- `udp://tracker.opentrackr.org:1337/announce`
- `udp://open.demonii.com:1337/announce`
- `udp://open.tracker.cl:1337/announce`
- `udp://tracker.openbittorrent.com:6969/announce`
- `udp://exodus.desync.com:6969/announce`

Plus DHT and PEX are enabled, so the swarm is resilient to any one
tracker going down. A self-hosted tracker (opentracker on the VPS) is a
sensible follow-up but not required: the **WebSeed** below makes the
critical path tracker-independent.

## WebSeed fallback

Every torrent created by `torrent-create-and-seed` includes a WebSeed
URL (`-w`) that points back at the file's HTTPS URL on the VPS mirror.
Result: even with **zero peers and every tracker down**, BitTorrent
clients fall back to plain HTTPS GETs from `united-humanity.us/releases/`
and the download still completes. BitTorrent becomes a P2P amplification
layer on top of HTTP, not a replacement.

## How the manifest exposes torrents

`manifest.json` lists every release version's assets. For each `.tar.gz`
that has a sibling `.torrent` on disk, the manifest entry includes a
`magnet` field with a one-click magnet URI:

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
| List active torrents | `ssh humanity-vps 'RPC=$(cat /root/.transmission-rpc-password); transmission-remote --auth "humanity:$RPC" -l'` |
| Seed status of one torrent | `transmission-remote --auth "humanity:$RPC" -t <id> -i` |
| Restart daemon | `ssh humanity-vps 'sudo systemctl restart transmission-daemon'` |
| Regenerate manifest + seed new releases | `ssh humanity-vps 'sudo /usr/local/bin/regen-releases-manifest'` |
| Create a torrent for one file by hand | `ssh humanity-vps 'sudo /usr/local/bin/torrent-create-and-seed <full-path>'` |
| Show magnet URI for a .torrent | `ssh humanity-vps 'transmission-show -m <torrent-path>'` |

## CI integration

No workflow change was needed for v0.129.0, `mirror-to-vps` already
calls `/usr/local/bin/regen-releases-manifest` after the files land
(since 2026-11-09, BUG-288, `/usr/local/bin/humanity-mirror-release`
pulls them from the GitHub release and runs it; it was an scp upload
before), and that script now does both seeding and manifest generation. New
releases automatically get torrents within seconds of the binaries
landing on the VPS. It seeds and lists published release folders only,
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

> **Why the app does not fetch files from Forgejo. BROKEN AS OF 2026-09-14: the Forgejo host fails TLS hostname
> verification.** The certificate served for `git.united-humanity.us` has
> `CN=united-humanity.us` and a SAN list of `united-humanity.us` and
> `chat.united-humanity.us` only. The git subdomain is not in it, so
> every client that validates TLS refuses the connection: curl returns
> status 000 and connects only with `-k`. Each shipped data manifest
> carries hundreds of per-file URLs pointing at that host, so the
> delta-sync path is dead for any correct client. The fix is on the
> server, not here: reissue the certificate with the subdomain included,
> for example
> `sudo certbot --nginx -d united-humanity.us -d chat.united-humanity.us -d git.united-humanity.us`
> then reload nginx. If the Forgejo mirror is no longer meant to be the
> per-file CDN, change the base URL in `scripts/gen-data-manifest.js`
> instead and rewrite this section.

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

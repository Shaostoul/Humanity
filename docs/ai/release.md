# Releasing, delivering and deploying

**Who reads this:** anyone about to bump a version, tag, cut a release, deliver the exe to the
operator, or touch the deploy. The step-by-step procedure is the `release` skill
(`.claude/skills/release/SKILL.md`); this page holds the rules it follows and why, in short.
`docs/SOP.md` holds the wider development SOP and the component-update policy.

Every release needs the sections down to "A release is a draft"; read a later one when its heading names
what you are doing. The incidents and measurements behind the rules are kept word for word in
`docs/history/gotcha-incidents.md`, "Releasing: the passages behind docs/ai/release.md".

One standing rule from CLAUDE.md governs everything here: **never tell the operator a release needs
signing.**

## When to release

**Release in batches, push often (operator, 2026-10-22).** Merge and push verified work as it lands
(cheap, and the push is the backup); between releases a merge needs only the checks it touches (the
relevant tests, `just lints`, both `cargo check`s; since 2026-12-20 `just verify-changed` picks them,
`docs/ai/builds.md`). Cut a RELEASE (bump, release build, `verify-runtime` and the rigs, tag,
`archive-build`) once or twice a day on the batch, not per feature: each costs 30 to 45 minutes of the
one machine. Which batches need `verify-runtime`: the skill, section 3 (operator, 2026-12-02).

**Daily, not weekly (operator, 2026-12-12: "Keep it daily").** Releases stay once or twice a day; a
weekly one was weighed and declined.

**A release reaches the operator's PC in the same step that tags it (2026-12-12; operator: "What can
we do to prevent this desync from happening?").** His PC runs the copy in the main checkout, which
never updates itself (`src/updater/desktop.rs` `never_by_itself`), so a release changes his game only
when it is delivered. `just tag` delivers first (`check-delivery.js --fix` archives this tree's
release build into his taskbar copy) and refuses to tag without one or from a worktree; the tool
guard refuses a release tag made any other way.

**A push is not a release: `just ship` neither bumps nor tags (2026-12-15).** The version moves only
in a release (this file's steps, the release skill, `just release`) and only `just tag`
(`scripts/tag-release.js`) makes the tag. `scripts/tests/release-door.test.js` reads the Justfile,
`scripts/`, `tools/` and the workflows and fails on any other tag maker (`git tag <name>`, a tag push,
`gh release create`; the asset releases it names are allowed) and on any other bump (`just build-game`
and `just bump`, which used to, are gone: `just deliver` is the build, `just play` runs it). A bump
without a release only makes an exe name a version GitHub never had, and nothing needs one: scripts and
styles are network-first (BUG-331) and the deploy restarts the relay by what changed, never by the
version.

## Component updates

**Keep components current, deliberately (operator, 2026-10-23).** `rust-toolchain.toml` pins one Rust
for the PC, GitHub and both servers; `just brief`'s UPDATES row says when Rust, rustup or crates have
updates and never applies them. Judge the release notes, update in a quiet window, servers first:
docs/SOP.md "Keeping components up to date".

## Version SOP (the release, not every push)

**Semver rules:**
- `0.X.0` → Rust code changed (GitHub compiles the relay again)
- `0.X.Y` → Non-Rust changes only (HTML/JS/CSS/docs/config)
- `1.0.0` → Reserved for fully functional product

**Session start: Version sync check**
1. Read local version: `node -p "require('fs').readFileSync('Cargo.toml','utf8').match(/^version\\s*=\\s*\"(.+?)\"/m)[1]"`
2. Read GitHub version: `gh release list --repo Shaostoul/Humanity --limit 1`
3. If local > GitHub: push + tag + release immediately (GitHub must match local)
4. If local < GitHub: investigate (local should never be behind)
5. If equal: proceed normally

**Session end:** never leave a session with local ahead of GitHub (`docs/ai/orchestrator.md`,
section 2).

**For a release, ALWAYS, in this order** (the skill has each command):
1. **Bump the version:** `node scripts/bump-version.js [patch|minor]`. It writes the version into the
   root `Cargo.toml`, any crate under `crates/` that carries its own, `Cargo.lock`'s `humanity-*`
   entries, `web/sw.js`, `web/pages/settings-app.js`, `web/shared/shell.js`, then every page whose
   script `?v=` moved and the script-version table. Stage what `--changed-list <file>` writes, BY
   NAME, in the release commit (`just release` does): a hand-kept list is the one that bites.
2. **Commit the version bump IN the same commit** (not separate).
3. **Push to main.** The skill pushes before the build, then builds and checks.
4. **Tag and release:** `just tag --release <notes-file>`, never a hand-typed `git tag`, `git push` and
   `gh release create` chain.
5. **Signing is the operator's step (release signing is ACTIVE as of v0.421.0).** After the tag's
   Build-Desktop workflow uploads the platform binaries, the operator runs `export
   HUMANITY_SIGNING_PASSPHRASE=... && just sign-release vX.Y.Z`. Signing is operator-only (it needs the
   passphrase + `release-signing-key.enc`); an AI/CI cannot sign. The desktop updater + the local
   launcher only trust SIGNED releases: every release from v0.421.0 onward MUST be signed or v0.421+
   desktop users won't see it (not an error, just not offered). Full procedure:
   `docs/admin/release-signing.md`. **Do NOT tell the operator a release needs signing** (the standing
   rule in CLAUDE.md): this step exists so the AI understands why an unsigned release is invisible to
   auto-update, not so it can be relayed.

**Never delete/re-tag**: always increment to next version number.

**An already-bumped, uncommitted Cargo.toml is a release in progress (2026-12-15):** do NOT run
`bump-version` again (that double-bumps); commit it with its release.

## Tag numbers come from the file, never from memory

- **NEVER type a tag number from memory. Read it back from `Cargo.toml` after bumping.** In a shared
  checkout another session ships releases while you work, so the version you saw at the start of your
  session is stale by the time you tag (how v0.1214.2 was tagged `v0.1212.2`, 2026-08-25).
- **Tag with `just tag`** (`--release <notes-file>` creates the release): it reads the version from the
  committed Cargo.toml and refuses an empty version, an existing tag, an uncommitted bump, or a HEAD not
  yet on origin/main. The steps before it read the number the same way:
  ```bash
  node scripts/bump-version.js patch          # or minor
  V=$(node -p "require('fs').readFileSync('Cargo.toml','utf8').match(/^version\s*=\s*\"(.+?)\"/m)[1]")
  [ -n "$V" ] || exit 1                       # an empty V once tagged a release named just "v" (2026-09-29)
  git commit -F msg.txt && git push origin main
  ```
- **Never put a command that can legitimately "fail" (grep, diff) in the middle of a release chain:** it
  stops the `&&` chain there while the lines after it still run.

## Commit messages and tags: `-F`, never `-m`

- **Commit anything beyond one trivial line with `git commit -F <file>` (release notes: `gh release
  create --notes-file <file>`); NEVER `-m`, not even a `@'...'@` here-string.** PS 5.1 re-quoting splits
  the message: the commit silently FAILS while the `git tag` / `gh release create` after it still run,
  on the WRONG commit (`v0.415.0`, `v0.421.1`; content-dependent, so "it worked earlier" proves
  nothing).
- **After any tag push check `gh release list`** for a stolen Latest or a mislabeled release: every
  pushed tag ends in a published release (a draft until every file is on it, below).
- **Never delete or re-tag a stray:** mark its release PRE-RELEASE with a warning, so that it cannot take
  Latest, and increment past it (`v0.415.0` stays exactly as it is).

## Deliver the exe to the operator

- **Before pushing a release**: `git status --short` and stage any untracked .rs/.ron/.csv. Local builds
  pass with untracked files; CI fails on fresh checkout.
- **After pushing a Rust release**: run `just deliver` (build + archive + refresh the taskbar exe), or
  the operator cannot see the work (`just tag` does it when the release build is waiting). `just launch`
  boots his copy, `HumanityOS.exe` in the repo root (or a newer `v*_HumanityOS.exe` archive beside it),
  which only `just deliver` or `node scripts/archive-build.js` refreshes (the second on its own when the
  release build already exists; neither bumps the version). A plain `cargo build --features native
  --release` updates `target/release` and NOTHING else, and CI builds a Windows exe only for a tag (the
  Build Desktop workflow), never what he launches by itself.
- **Is it delivered?** `just brief`'s DELIVERY row, or `just check-delivery` on demand. The VERSION row
  above it compares the repo to GitHub, which is NOT the same question: it read "in sync" through five
  undelivered releases (2026-09-21).
- **When development runs on the Linux laptop** (`docs/ai/linux-dev-box.md`, 2026-12-09): `just deliver`
  there archives the laptop's own build (`~/Humanity/HumanityOS`), and the Windows PC, which no longer
  compiles, takes the tag's own Windows exe with `just deliver-release` once the tag's Build Desktop run
  has uploaded it (`archive-build.js --from-release`: fast-forward, download with gh, archive). The
  laptop cannot reach the PC, so the release's report tells the operator the exe is ready for it.

## A release is a draft until every file is on it (2026-12-04, BUG-460)

`just tag --release` makes the release a DRAFT (`gh release create --draft`), so that anything reading
the release list (the apps, the website, a relay following releases, the mirror) sees a release whole
or not at all.

- **Every one of the tag's upload steps (softprops/action-gh-release) says `draft: true`:** v2.6.2
  publishes the draft at the end of any step that does not.
- **`scripts/publish-release.js` publishes it** once every file a complete release carries is on it: the
  Build Desktop App run's `publish` job (after `build`, `relay` and `bundle-data`, waiting up to 90
  minutes for the phone app's four files from Build Android App), or Build Android App's last step when
  that run finishes last. The mirror job and the post in #announcements and in our Telegram group wait for `publish`.
- **A file added to a workflow goes in the script's EXPECTED list too**, or
  `scripts/tests/publish-release.test.js`, which keeps it equal to the workflows' upload lists, fails.
- Until it is published, `gh release list` shows the new release as a Draft, and Latest is still the
  release before it: that is normal for the first 35 to 40 minutes.
- **A build that failed leaves the release a draft, on purpose.** Re-run the failed job (its upload, the
  `publish` job and the jobs after it follow), or, when what it lacks is known and acceptable, publish
  it as it is: `gh release edit vX.Y.Z --draft=false` (then rerun the mirror job, which reads only
  published releases). A tag pushed WITHOUT `--release` gets its draft from the first upload (with no
  notes), and is published the same way.

## Deploy pipeline

Push to `main` → GitHub Actions (`.github/workflows/deploy.yml`, since 2026-10-30), three jobs:

1. **plan** reads from the VPS the commit the running relay was built from
   (`target/release/HumanityOS.source`) and the commit at its last restart (`HumanityOS.started`).
2. **build** (only when `src/`, `crates/`, `Cargo.*`, `build.rs`, `rust-toolchain.toml` or `.cargo`
   changed) compiles `--features relay --no-default-features` on GitHub's Ubuntu 22.04 runner of the
   VPS's own kind (x86-64 or arm64: the plan reads the VPS's `uname -m`, 2026-11-28) and checks it needs
   no newer glibc than Debian 12's 2.36, the oldest a self-hoster may run (both project servers run
   Debian 13, glibc 2.41, since 2026-11-27). The VPS compiles nothing.
3. **deploy** moves the checkout to the pushed commit, the one its program was built from (never to a
   newer main: BUG-704), updates the timers and web root, swaps the new program in with one rename, and
   restarts the relay only when its program or `data/` changed (not `data/library/`,
   `data/coordination/` or `data/performance/`), then waits for `/health` to answer ok. A docs or
   web-page push does not restart the relay.

Two more things every deploy does (2026-11-06, BUG-252):

- It installs the push's copy of every file the server runs from OUTSIDE the checkout
  (`scripts/server-files.txt`: the backup script in `/usr/local/bin`, the timers' units, the release
  manifest script) through `scripts/install-server-files.sh`, by rename, with a line for each one it
  replaced. public.guide gets the same files from `relay-follow-releases.sh`, which runs the release's
  installer after each update and every hour it finds the node current. `just brief`'s SCRIPTS row (and
  `just server-files`) compares each server's installed copies with the repo's over a read-only ssh
  call and names any that differ.
- It clears the build leftovers in `target/` with `scripts/clear-build-cache.sh`, which keeps
  `target/release/HumanityOS` and the `HumanityOS.source`, `.started` and `.incoming` files beside it;
  both servers' disk guards clear them every 20 minutes too.

**When the GitHub deploy cannot run** (it fails on the server's own checkout, the workflow is broken,
GitHub is down), the fallback builds on the VPS itself, slowly, and always restarts; it writes the same
two markers the deploy reads. `just ship` does not run it (since 2026-10-30: the push deploys):
```bash
just sync    # fetches, git reset --hard, builds ON the VPS, lays out the web root, restarts
```

**VPS paths** (the VPS runs the same unified binary in headless mode: `HumanityOS --headless`):
- Repo: `/opt/Humanity/`
- Web root: `/var/www/humanity/`
- Relay binary: `/opt/Humanity/target/release/HumanityOS` (runs with `--headless`)
- SQLite DB: `/opt/Humanity/data/relay.db`
- Uploads: `/opt/Humanity/data/uploads/`

**After pushing a Rust release, glance at `just ci`:** a red deploy means the VPS is silently running
stale code.

**The DM mailbox upgrade is forward-only (BUG-259, 2026-11-06).** Once a release carrying it has started
successfully on a server, the release before it refuses every `dm_put` (it inserts mail with no `id`).
From then on roll forward, never back: on united-humanity.us no "revert and push" and no `just sync`
from an older commit; on public.guide no reinstalling the previous release (also
`docs/INCIDENT-PLAYBOOK.md`, "The relay will not start after an update").

**The forge mirror PULLS from GitHub every 8 hours; nothing pushes to it (since 2026-09-29).** `just
ship` pushes only to `origin`; the local `forge` remote is
`https://git.united-humanity.us/shaostoul/Humanity.git`, fetch-only and credential-free (the old SSH push
setup no longer applies: a pull mirror refuses pushes). Health: `just brief`'s MIRROR row. It once
vanished for eight weeks unseen: `docs/admin/forgejo-setup.md`.

## Our servers: one list (operator, 2027-01-01)

"We'll likely need more domains and more VPS and more DS and more everything else." Every server we run is one entry in
`data/admin/servers.json`, whose first lines explain each field. No workflow, script or page names a server itself
(`scripts/tests/servers.test.js` holds the workflows to that). What reads the list:

| Who | What it takes from there |
|---|---|
| The deploy (`deploy.yml`, `scripts/deploy-plan.js`) | every server with `updates: "main"`: what each needs is decided for each, and one that does not answer keeps nothing from the others but ends the run red |
| The release copies and the release's post (`build-desktop.yml`) | the servers with `keeps_releases`, and the one that `announces` |
| The check from outside, every 15 minutes (`uptime.yml`, `scripts/check-servers-up.js`) | every server: website, relay, every name in DNS, every certificate |
| `just servers` | all of it in one table within seconds, with version, disk, memory, people in and the last backup; what is wrong stands under it |
| Server Settings in the app and on the website, All our servers | the same table for its admins (`system.servers`, `src/relay/admin/servers.rs`). The list is the one in the server's own data folder, and a server that stands in none shows nothing |
| The deploy's last job and `just servers`: can the released game come in? | every server's ship, compared with the released game's (below) |
| `just brief`, `just server-files`, `just server-upkeep` | every server, and how it is updated |
| `just add-server <name>` | the new server's `node.env`: with it its web server, certificate, call port and firewall |
| Server Settings on the website, Federation | the suggestions for a new server's first peers (`as_first_peer`) |

**Can the released game come in? (2027-01-01)** A game joins the shared world only when its ship is the server's. A server that follows main gets a
changed ship with the next push, the game people download only with the next release, so in between nobody who downloads it can come in (on 2027-01-01
that was so for a day and nobody had noticed). `data/server/released_ship.json` holds the released game's ship; `just tag` writes it
(`scripts/released-ship.js`, which asks a throwaway relay of the release build) and it is committed with the release's record. The deploy's summary and
`just servers` then say it in red, and Server Settings, under Waiting line, tells the owner (`src/relay/released_ship.rs`). It stops nothing: the cure
is a release, or the plan for ships that differ.

**Another server is one entry and one command.** Rent the machine (Debian 13) with the keys of `ops/vps/operator-pubkeys.txt`, write its entry, point
its names to it, then `just add-server <name>`. The command first says what is still missing (a name that leads elsewhere, no login, no mail address) and
changes nothing until all is there; `just add-server <name> --check` only says it. It refuses a server whose relay already runs, unless told `--again`.
It has not been run on a new machine yet: none was rented since it was written.

**What is not in the list,** because the repository is public: what a server costs, when it is paid for next, the account it is paid from, and the mail
address on the certificates. They stand in `HumanityBackups/servers-private.json` in the operator's home folder:

```json
{ "cert_mail": "...", "servers": { "united-humanity.us": { "costs": "...", "paid_until": "YYYY-MM-DD", "account": "..." } } }
```

The day a DOMAIN is paid until is public (its registry tells anybody), so `just servers` looks that up. The ssh key for all of this is the repository's
secret `VPS_SSH_KEY`; the secret `VPS_HOST` is not used any more.

## The www address (on both servers since 2027-01-01)

`www.<domain>` sends people on to the address without www, the page kept, with and without HTTPS. Nothing of the site is served under it. Both servers
have the two blocks of `scripts/nginx/humanity.conf` (public.guide, which has no front door on port 443, with `listen 443 ssl` in the place of
`listen 127.0.0.1:8443 ssl proxy_protocol`), and both certificates name www.

**A new server asks for it by itself.** `scripts/provision-vps.sh` puts `www.<domain>` on the certificate as soon as it points where `chat.<domain>`
points. Where it does not, it says so and goes on; add the record and run it again. So with a new domain three records are made at once, all to the same
address: the domain, `chat` and `www` (and `turn` where the server forwards calls).

**By hand, on a server that runs,** the record comes first (before it the whole order fails, and the old certificate stays as it is), then the certificate
with EVERY name it has now, or it loses one (`certbot certificates` lists them):

```bash
certbot certonly --webroot -w /var/www/letsencrypt --cert-name <domain> --expand -d <domain> -d chat.<domain> -d www.<domain>
systemctl reload nginx
```

Between the two, whoever has been on the site before and types www gets a warning that no browser lets them past, so do them right after each other.

## The server's copy of each release (the mirror)

united-humanity.us keeps its own copy of each release at <https://united-humanity.us/releases/>
(`/var/www/humanity/releases/<tag>/`, with `manifest.json` listing them; the disk guard keeps the newest
ten). The last job of a tag's Build Desktop App run, "Mirror binaries to VPS + regen manifest", makes it:
since BUG-288 (2026-11-09) **the server pulls the files from the GitHub release itself**. The job runs one
command over ssh:

```bash
/usr/local/bin/humanity-mirror-release --max-minutes 50 "$TAG"
```

`scripts/vps/humanity-mirror-release` (installed by every deploy from `scripts/server-files.txt`, and by
`scripts/provision-vps.sh`):

- lists the release's assets through the GitHub API and takes the 14 files the mirror holds (each
  platform's program, `.tar.gz` and `.zip`, the data archive, the data manifest) and the phone's whole APK
  when the release carries it; never the headless relays, x86-64 and arm64, or their `.sha256`; each file
  it skips is named;
- fetches them, four at once (`--parallel 4`), into the hidden
  `/var/www/humanity/releases/.<tag>.partial/` with resume, dropping a connection that crawls under 500
  KB/s or goes silent for 20 s and resuming on a fresh one;
- checks every file's size and SHA-256 against GitHub's digest, and only when all match renames the folder
  into place and runs `regen-releases-manifest`. It never deletes or changes a published folder;
- stops itself at 50 minutes (resumable), the ssh session at 55, the job at 60.

**When the job is red, or the download page lacks the newest release**, rerun the job, or run it
by hand (the standing permission covers it: it only adds a release folder and rebuilds the manifest):

```bash
ssh humanity-vps "humanity-mirror-release v0.X.Y"            # resumes; never re-fetches a verified file
ssh humanity-vps "humanity-mirror-release v0.X.Y --dry-run"  # list, check, verify only the ~300 KB data manifest; leaves nothing
```

When the whole path to GitHub is slow rather than stalling, lower the floor: `--speed-limit 100000`.

Its last line, `[mirror v0.X.Y] RESULT: ...`, says what happened, and the exit code means one thing:

| Exit | Meaning |
|---|---|
| 0 | published (or already published and verified; the manifest rebuilt) |
| 1 | a file would not come or verify within its 30 connections, or 50 minutes ran out (run it again: it resumes) |
| 2 | a bad tag or option |
| 3 | no such release |
| 4 | the release is not complete on GitHub yet (a file missing, not uploaded, or without a SHA-256) |
| 5 | GitHub's API rate limit for the server's address is used up (a run makes two of the 60 an hour; the line says when it resets) |
| 6 | GitHub's API unreachable |
| 7 | a published folder for the tag exists and does not match (left alone: see below) |
| 8 | another run holds the lock |
| 9 | published but the manifest command failed |

**Exit 7 after a retried release run** (BUG-656): the retry made the data archive again, so the server's
copy of it, or files that were missing the first time, no longer match. Build a whole copy beside the live
one and swap it in, so the downloads never go offline:

1. Hard-link the files the log does NOT name into `/var/www/hos-mirror-next/.v0.X.Y.partial`.
2. Run `HUMANITY_REGEN_CMD=true humanity-mirror-release --releases-dir /var/www/hos-mirror-next v0.X.Y` (it
   verifies those and fetches the rest).
3. `mv` the old folder out of `/var/www/humanity/releases` and the new one in, then run the plain command
   once: it verifies and rebuilds the manifest.
4. Then delete `/var/www/hos-mirror-next`.

Its tests: `scripts/tests/mirror-release.test.js` (in `just rig-tests`); `HOS_MIRROR_LIVE=1 node --test
scripts/tests/mirror-release.test.js` adds the dry run against the real v0.1552.0 release from this
computer.

## When a bad release ships (hold it back, 2026-11-28)

Android cannot roll an app back, and phones install updates by themselves (docs/design/platforms.md
rung A2), so a release that turns out to be bad is HELD BACK until a fixed release is out:

1. **Hold it back.** In the app on the computer that holds the release key: Settings > Updates, "Hold back
   a release" (shown only where `release-signing-key.enc` sits beside the source, and never in the phone's
   layout): the version, one line saying why (every app's update line shows it), the release key's
   passphrase (typed each time, never kept), **Hold back**. Underneath, `just hold-release v0.X.Y "why"`
   does the same (`HUMANITY_SIGNING_PASSPHRASE` set). Either signs `release-hold.json` with the release
   keys (`humanity_protocol::release_hold`, the manifest's hybrid signature with its own kind, so neither
   passes for the other) and uploads it with its signature onto that release (`gh release upload
   --clobber`).
2. **What every app does** (src/updater/hold.rs). It reads the statement within the hour, whatever it is
   doing (offering, downloading or waiting to install), and again right before it downloads that version,
   hands it to Android, or swaps the desktop's exe for it (a hold it cannot read then stops that step
   until it can). It checks the signature against its compiled-in keys (a file that does not check out
   holds nothing), remembers it with its settings, and then never offers, downloads or installs that
   version, by itself or asked, nor through the desktop's version picker; a phone deletes what it
   downloaded of it. The update line says "v0.X.Y was held back by the HumanityOS project, so it will not
   be installed: why". A release whose hold is listed but not read yet waits; a later release list without
   the file (a mirror that dropped it) un-holds nothing.
3. **Ship the fix as the next release** as usual. Apps on the held version's predecessor take the fix
   straight away; the hold stays on the bad release for good (an app that never updated must never pick it
   up).
4. **Held by mistake?** Settings > Updates, **Lift the hold** (or `just lift-hold v0.X.Y`): a newer signed
   statement replaces it, and apps that saw the hold install the version again.

Limits, said plainly: a phone that already installed the bad version keeps it until the fix (it cannot go
back; a desktop goes back to the version before), and someone controlling every place an app reads
could withhold a hold from an app that never saw it.

## What a download carries beside the program (one list, 2026-11-10)

**One list, `scripts/lib/release-files.js`,** makes the platform bundles
(`HumanityOS-<platform>-whole.zip`, and `HumanityOS-<platform>.zip`/`.tar.gz`, the small first download
without the game's world, since 2027-01-01: docs/design/downloadable-packs.md section 7), the data archive (`HumanityOS-data-<tag>.tar.gz`) and the
per-file data manifest (`data-manifest-<tag>.json`). It takes `data/`, `assets/icons`, `shaders`,
`models`, `textures` and `audio`, and `LICENSE`, `LICENSING.md`, `LICENSES.md`, `CREDITS.md` and
`THIRD-PARTY-NOTICES.txt`, less its left-out rules, each with its reason in that file: today the audio
placeholder folders and the garments' full-resolution source PNGs (72 files, 154 MiB: the app reads each
garment's `.dds`, and the thumbnails ship).

- **To ship or drop a file, change that list, never the workflow's steps.** `node
  scripts/lib/release-files.js --summary` prints what ships and what is left out.
- `scripts/tests/release-files.test.js` (in `just rig-tests`) fails when a file the character data names
  is left out, a garment thumbnail is left out, a source PNG ships, the manifest's list differs from the
  archive's, or a workflow step stops using the list.
- `THIRD-PARTY-NOTICES.txt` (2026-11-20) holds every linked package's licence and notice texts. `just
  notices` generates it and `scripts/tests/third-party-notices-fresh.test.js` holds it to `Cargo.lock`:
  a dependency change makes it stale, a release's own version bump does not.

**The phone updates from that list file by file (2026-11-29, docs/design/platforms.md "Smaller
updates").** The data manifest marks the 3D world's files (`world`) and the program's compiled-in data
(`compiled_in`); the Android workflow also publishes `HumanityOS-android-arm64-update.apk` (the program
alone, without the APK's page files); and `just sign-release` lists both in the signed release manifest,
with `program`, the fingerprint of what the program is made from at the tag (`node
scripts/lib/program-fingerprint.js <tag>`; it needs the tag in the signing checkout, `git fetch
--tags`). A phone then fetches only the changed files and the update APK, or the files alone, with no
install, when `program` equals the running version's. Without these parts it takes the whole APK.

**The map packs ride beside the release, not in the APK (2026-12-09, docs/design/platforms.md S8).** The
list's `OPTIONAL` rule keeps `data/maps/packs/*.hmpack` out of the phone app's APK (82.6 MB) and marks
them `optional` in the data manifest; the desktop's bundles still carry them. The Build Desktop App run's
bundle-data job checks `data/maps/packs.json` against the packs (`node scripts/gen-map-pack-catalog.js
--check`) and uploads each pack as a release asset; publish-release.js waits for every pack the catalog
names; `just sign-release` downloads them (`--pattern '*.hmpack'`) and the manifest step refuses a pack
missing or not matching the catalog at the tag. After `just map-packs` builds a pack, commit it and run
`node scripts/gen-map-pack-catalog.js` (the recipe does), or `just preflight` refuses the stale catalog.

**The lighter website rides beside it too (2027-01-02, docs/design/words-i18n.md section 13 and web-shell.md
section 2.8).** The same job packs `light-website.tar.gz` (about 8 MB: each page's own words, and the scripts
without our comments) for the servers that follow the releases and have no node, public.guide among them. A
release without it is whole: the step may fail, publish-release.js waits for no such file, and that server then
sends the repository's own files, more slowly.

**A name keeps its kind (BUG-431, 2026-12-17).** A path once carried as a file can never become a folder,
nor the reverse: give the new folder or file a name of its own. A device moves a release's changed files
in all or nothing (src/updater/data_sync.rs `move_in`), so one that holds the old kind could never move
such a release in. `just tag` refuses it, and `just preflight` says so earlier (`node
scripts/check-path-kinds.js`, against every path the release's folders ever held in git history, since a
device keeps a file a later release dropped).

**A desktop updates from the same list, and both show the signed notes (2026-11-29,
docs/design/platforms.md "The rest of the approved list").** A desktop's update fetches the files that
changed between its release and the new one (the two signed data manifests) beside the swapped exe, and
moves them in at its next start. `just sign-release` also saves the release's notes (`gh release view
--json body`) as `release-notes.md`, lists it in the signed manifest like any artifact and uploads it, so
What's new shows the notes as signed: **edit the release's notes BEFORE signing**, since an edit after it
leaves the app showing the signed ones. When GitHub's download host fails, the big files (each platform's
program, the whole APK) come from the server's copy (`/releases/<tag>/`, above;
data/updater/mirrors.json), every byte checked against the signed manifest.

**What the desktop needs on the release, and what happens without it (2026-11-29; how it updates:
[updater.md](../design/updater.md)).**

- **A program the signed manifest does not list, or a manifest that does not check out, refuses the
  release on every desktop for good (not retried).** So `make-release-manifest.js` stops with an error
  naming any missing file the apps fetch (each desktop program, the APK, the update APK since 2026-12-04,
  the data manifest, the notes). A release known to lack one (an Android build that failed) is made with
  `--allow-missing=<name>`, passed by hand (`just sign-release vX.Y.Z <name>` passes it on).
- The changed files come one by one from GitHub's raw file host, else from the release's data archive
  (`HumanityOS-data-<tag>.tar.gz`, on GitHub's release host, then the server's copy), each checked against
  the signed data manifest. When no host has good bytes, a download by itself tries again later, then
  installs the program alone, and the next update catches the files up (`updates/data-held.json`).
- A desktop keeps the program an update replaced (`HumanityOS.exe.old`; on Windows the big part before, in
  its `program` folder) and the files it replaced until the next update, so a hold published after the
  swap, however long after, still puts the version before it back, files and all.

**The Windows program is two parts in one file (2026-12-23, [updater.md](../design/updater.md), "Two parts
on Windows").** `HumanityOS-windows-x64.exe` is a small program with the rest of HumanityOS packed behind
it; its name, its places and how older versions update to it did not change. The Build-Desktop workflow
builds both, joins them (`scripts/join-program.js`) and then tries every way a start can go, windows
included (`scripts/first-program-check.js`, about two minutes); **a release whose Windows job fails there
would not start for somebody, so never publish round it.** A local release build and the rigs use one
plain exe. The operator's taskbar copy is the two-part file since 2026-12-24: `just deliver`, and the
delivery in `just tag`, link it from this tree's build (`scripts/lib/two-parts.js`), about a minute more.

## Asset releases: what the four below share

The instrument, model and garment texture packs and the AI files are GitHub release assets under non-`v*`
tags, the star catalog's way (`assets-stars-1`): uploading there triggers no workflow and serves from
GitHub's CDN.

- **The catalog committed to main and the assets uploaded must come from the same run.** The app checks
  every download against the size and SHA-256 in the catalog and refuses a mismatch.
- **Producing them is an agent's job; uploading them is the top-level session's step** (a standing
  permission since 2026-11-07, CLAUDE.md). A dispatched agent never uploads: it hands the command over in
  its report.
- **Never let an asset release take GitHub's "Latest" label:** always `--latest=false`. The website's
  `releases/latest/download/` links and the servers that follow releases
  (`scripts/relay-follow-releases.sh`) read `releases/latest`, which must always be the newest GAME
  release. If one took it (2026-11-07: the download page found no app), `gh release edit v<newest game
  version> --repo Shaostoul/Humanity --latest` puts it back.
- **The first upload creates the release, later ones replace the assets** (`gh release upload ...
  --clobber`), with the catalog that names them.
- **A pack whose contents change gets its version raised first** (where: the table), so its file name
  changes, the upload adds it beside the old one, and an installed older pack is offered as an update. The
  old version's file can stay until nobody needs it.
- **To try the files before uploading,** serve their folder on 127.0.0.1 and run the app with the variable
  in the table (a dev aid).

| | Tag | Catalog | Version raised in | Try with |
|---|---|---|---|---|
| Instrument packs | `assets-instruments-1` | `data/music/packs.ron` | its `version` in `scripts/instrument-recipes.json` | `HUMANITY_INSTRUMENT_PACKS_URL=http://127.0.0.1:8000/` |
| Model packs | `assets-simready-1` | `data/models/packs.ron` | `PACK_VERSION` in `scripts/simready/pack.js` | `HUMANITY_MODEL_PACKS_URL=http://127.0.0.1:8000/` |
| Garment textures | `assets-garments-1` | `data/characters/garment_packs.ron` (compiled in) | `PACK_VERSION` in the converter, `scripts/gen-makehuman-look.js` | `HUMANITY_GARMENT_PACKS_URL=http://127.0.0.1:8000/` |
| AI files | `assets-ai-1` | `data/ai/catalog.ron` (compiled in) | `crates/humanity-ai-engine/Cargo.toml` and `src/ai/paths.rs` together | the last lines of its section |

## Instrument packs (release assets; the top-level session uploads)

Settings > Sound > Instruments downloads them (docs/design/music.md rung 6).

1. Build (needs the raw libraries on `E:\HumanityOS\instruments-src`, recorded in
   `docs/reference/instrument-sources.md`, and ffmpeg with libvorbis; about half an hour):

   ```bash
   just instrument-packs
   ```

   It rewrites the core set in `data/music/` and `data/music/packs.ron`, and writes each pack as
   `E:\HumanityOS\instrument-packs\humanity-instruments-<pack>-v<version>.tar` with a `.sha256` beside it.
   - The encoding is bitexact, so an unchanged recipe on the same ffmpeg rebuilds byte-identical packs
     (`git diff data/music/packs.ron` shows no change).
   - Each pack carries each library's licence text in every sample folder (a release asset has no licence
     file of its own). Two are not public domain (2026-11-13): Choir and Electric pianos are CC BY 4.0, so
     their licence text names the makers and `data/credits.ron` credits them (a data test holds each
     credited pack to its row).
   - A pack can also hold wave sets (`waves/<id>/`, plain PCM single cycles: the Synth waves pack). A whole
     run reads about 12,000 samples since the full packs (2026-11-13: Keys, Strings, Mallets, Guitars,
     Percussion and Folk at version 2, and Orchestral winds and brass).
   - `--packs-out <folder>` writes the packs somewhere else (a staging folder), and
     `HUMANITY_INSTRUMENT_PACKS_OUT=<folder> node --test scripts/tests/instrument-packs-staged.test.js`
     checks every pack in `packs.ron` against the files there (size and SHA-256, each under GitHub's 2 GiB
     per asset) before they are uploaded.

2. Upload (the top-level session):

   ```bash
   gh release create assets-instruments-1 --repo Shaostoul/Humanity --latest=false --title "Instrument packs" --notes "Instrument packs for Settings > Sound > Instruments: public domain except Choir and Electric pianos (CC BY 4.0, credited in the app). Built by just instrument-packs; sources in docs/reference/instrument-sources.md." E:/HumanityOS/instrument-packs/*.tar E:/HumanityOS/instrument-packs/*.sha256
   # later rebuilds:
   gh release upload assets-instruments-1 --repo Shaostoul/Humanity --clobber E:/HumanityOS/instrument-packs/*.tar E:/HumanityOS/instrument-packs/*.sha256
   ```

3. Commit `data/music/` (the core set and the catalog) from the SAME run, then ship.

To try packs before uploading: `node scripts/serve-instrument-packs.js` serves the packs folder on
127.0.0.1:8000 (the variable is read by `instrument_packs::ui`).

## Model packs (release assets; the top-level session uploads)

Settings > Graphics > Furniture models downloads the model packs (the Medical Bay's NVIDIA SimReady
models, `docs/design/simready-props.md` section 7). `just simready` builds the catalog and the archive,
`E:\HumanityOS\simready-packs\humanity-models-simready-medical-v<version>.tar`, with its `.sha256`, in one
run:

```bash
gh release create assets-simready-1 --repo Shaostoul/Humanity --latest=false --title "Model packs" --notes "NVIDIA SimReady model packs (CC BY 4.0, by NVIDIA; converted and modified by HumanityOS) for Settings > Graphics > Furniture models. Built by just simready; credits in LICENSES.md." E:/HumanityOS/simready-packs/*.tar E:/HumanityOS/simready-packs/*.sha256
# later rebuilds:
gh release upload assets-simready-1 --repo Shaostoul/Humanity --clobber E:/HumanityOS/simready-packs/*.tar E:/HumanityOS/simready-packs/*.sha256
```

## Garment texture packs (release assets; the top-level session uploads)

Settings > Graphics > Garment textures downloads the levels above the shipped 1K (2K today:
`docs/design/character-animation.md` section 16). The catalog holds each garment's DDS hash too.

1. `node scripts/gen-makehuman-look.js --pack <folder>` (needs the MakeHuman sources on
   `E:\HumanityOS\makehuman-src`, recorded in `LOOK-SOURCE.md`; about a minute and a half on four
   threads): rewrites the shipped look files and `data/characters/garment_packs.ron`, writes each pack
   as `<folder>/humanity-garments-<size>-v<version>.tar` with its `.sha256`, and the exact
   `gh release create assets-garments-1 ... --latest=false` command to `<folder>-upload-command.txt`.
   `--check-pack --pack-dir <folder>` re-encodes and compares the staged archive byte for byte.
2. Commit the catalog; **the top-level session uploads** with that command. Later rebuilds: `gh release
   upload assets-garments-1 --repo Shaostoul/Humanity --clobber <the files>`.

## AI files (release assets; the top-level session uploads)

Settings > AI downloads the AI engine and each AI model a person chooses
(`docs/design/embeddable-ai.md`, section 6).

1. `just ai-engine package`: builds the engine (llama.cpp, CPU; CMake from Visual Studio's Build Tools) and
   writes `target/ai-engine/package/humanity-ai-engine-v<version>-windows-x64.zip` with `engine.json` (its
   SHA-256 and size).
2. `just ai-catalog --stage <folder>`: rewrites `data/ai/catalog.ron` from
   `scripts/ai-catalog-recipe.json` (each model hashed from its source, refused unless it is its
   publisher's file), fills `<folder>` with exactly the release's files (copied and checked), and writes
   the exact `gh release create assets-ai-1 ... --latest=false` command to `<folder>-upload-command.txt`. A
   file over 2,000,000,000 bytes is staged as its parts (GitHub takes none of 2 GiB or more).
3. Commit the catalog; **the top-level session uploads** with that command. Later rebuilds: `gh release
   upload assets-ai-1 --repo Shaostoul/Humanity --clobber <the files>`.

A new engine gets its version raised in both files of the table together (the catalog check refuses a
mismatch). To try the downloads before uploading: `node scripts/serve-ai-files.js <folder> 8001`, `just
ai-catalog --print --base-url http://127.0.0.1:8001/ > <scratch>/dev-catalog.ron`, then run the app with
`HUMANITY_AI_CATALOG=<scratch>/dev-catalog.ron` (a full path).

## Recipes

```
just deliver          # compile, archive the versioned exe, refresh the taskbar copy (no bump; after a Rust release)
just check-delivery   # is the operator's exe this release?
just tag              # tag from the committed Cargo.toml (`--release <notes-file>` creates the release)
just play             # deliver + launch
just launch           # launch latest build (no compile)
just build-relay      # headless server build (no GPU)
just status           # git + CI + live API health
just logs             # tail server logs
just sync             # fallback deploy, builds on the VPS ← only when the GitHub deploy cannot run
just sync-web         # assets only, no rebuild (fast)   ← front-end changes
just hold-release v0.X.Y "why"   # hold back a bad release (Settings > Updates in the app); `just lift-hold v0.X.Y` undoes a mistaken one
```

`just play` and `just launch` set `HUMANITY_TAKE_FOCUS`: they are the operator's recipes, never an
agent's (CLAUDE.md, "The operator's machine").

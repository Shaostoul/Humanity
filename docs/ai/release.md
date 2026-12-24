# Releasing, delivering and deploying

**Who reads this:** anyone about to bump a version, tag, cut a release, deliver the exe to the
operator, or touch the deploy. The step-by-step procedure is the `release` skill
(`.claude/skills/release/SKILL.md`); this page holds the rules it follows and why. `docs/SOP.md`
holds the wider development SOP and the component-update policy.

These rules lived in `CLAUDE.md` until 2026-10-23, when it was split by audience; their wording is
unchanged. One standing rule from CLAUDE.md governs everything here: **never tell the operator a
release needs signing.**

## When to release

**Release in batches, push often (operator, 2026-10-22).** Merge and push verified work as it
lands (cheap, and the push is the backup); between releases a merge needs only the checks it
touches (the relevant tests, `just lints`, both `cargo check`s). Cut a RELEASE (bump, release
build, `verify-runtime` and the rigs, tag, `archive-build`) once or twice a day on the batch, not
per feature: each release costs 30 to 45 minutes of the one machine, which ten releases in a day
took from the agents' builds. The steps below are the release, not every push.

**Daily, not weekly (operator, 2026-12-12: "Keep it daily").** A weekly release was weighed that
day (one deeper check a week, fewer phone updates) and declined: releases stay once or twice a day.

**A release reaches the operator's PC in the same step that tags it (2026-12-12).** His PC runs
the copy in the main checkout, which never updates itself (`src/updater/desktop.rs`
`never_by_itself`), so a release changes his game only when it is delivered. `just tag` now
delivers first (`check-delivery.js --fix` archives this tree's release build into his taskbar
copy) and refuses to tag without one or from a worktree; the tool guard refuses a release tag made
any other way. Why: v0.1589.9 and v0.1589.10 were tagged around the release skill and never built
on his PC, and he kept launching the build from before both, 174 files behind (operator: "What can
we do to prevent this desync from happening?").

**A push is not a release: `just ship` neither bumps nor tags (2026-12-15).** The hole the guard
above could not see: `ship` bumped the patch version and its `_commit` recipe then ran `git tag`
and pushed the tag inside a `node -e`, where the tool guard never looks. Every patch release from
v0.1589.1 to v0.1589.10 was made that way, four days of them, none through `just tag`. Now the
version moves only in a release (this file's steps, the release skill, `just release`) and only
`just tag` (`scripts/tag-release.js`) makes the tag. `scripts/tests/release-door.test.js` reads the
Justfile, `scripts/`, `tools/` and the workflows and fails on any other tag maker (`git tag <name>`,
a tag push, `gh release create`; the asset releases it names are allowed). Why no bump either: a
bump without a release only makes the version drift, an exe naming a version GitHub never had;
the web stays fresh without one (scripts and styles are network-first since BUG-331) and the deploy
restarts the relay by what changed, never by the version.

## Component updates

**Keep components current, deliberately (operator, 2026-10-23).** `rust-toolchain.toml` pins one Rust for the PC, GitHub and both servers; `just brief`'s UPDATES row says when Rust, rustup or crates have updates and never applies them. Judge the release notes, update in a quiet window, servers first: docs/SOP.md "Keeping components up to date".

## Version SOP (the release, not every push)

*Note (2026-10-23):* this section was headed "MANDATORY before every push" until the 2026-10-22
batching rule above; these are the steps of a RELEASE.

**Semver rules:**
- `0.X.0` → Rust code changed (requires recompile on VPS)
- `0.X.Y` → Non-Rust changes only (HTML/JS/CSS/docs/config)
- `1.0.0` → Reserved for fully functional product

**Session start: Version sync check**
1. Read local version: `node -p "require('fs').readFileSync('Cargo.toml','utf8').match(/^version\\s*=\\s*\"(.+?)\"/m)[1]"`
2. Read GitHub version: `gh release list --repo Shaostoul/Humanity --limit 1`
3. If local > GitHub: push + tag + release immediately (GitHub must match local)
4. If local < GitHub: investigate (local should never be behind)
5. If equal: proceed normally

**Before tagging a release, ALWAYS:**
1. Bump version: `node scripts/bump-version.js [patch|minor]`
   - It writes the version into the root `Cargo.toml`, any crate under `crates/` that carries its own, `Cargo.lock`'s `humanity-*` entries, `web/sw.js`, `web/pages/settings-app.js`, `web/shared/shell.js`, then every page whose script `?v=` moved and the script-version table. Stage what `--changed-list <file>` writes, BY NAME, in the release commit (`just release` does): a hand-kept list is the one that bites (the v0.1316.0 commit missed a file because the list here was short, and this list still named `ops.html` after the stamp moved to `ops-app.js`). Checked against `scripts/bump-version.js` on 2026-12-21 (the Ops page reads the shell's stamp now).
2. Commit the version bump IN the same commit (not separate)
3. Push to main
4. Tag and release: `git tag vX.Y.Z && git push origin vX.Y.Z && gh release create vX.Y.Z --title "vX.Y.Z" --notes "..."`
5. **SIGN THE RELEASE (release signing is ACTIVE as of v0.421.0).** After the tag's Build-Desktop workflow uploads the platform binaries, the operator runs `export HUMANITY_SIGNING_PASSPHRASE=... && just sign-release vX.Y.Z`. The desktop updater + the local launcher only trust SIGNED releases: an unsigned release is invisible to auto-update (not an error, just not offered). So every release from v0.421.0 onward MUST be signed or v0.421+ desktop users won't see it. Signing is operator-only (needs the passphrase + `release-signing-key.enc`); an AI/CI cannot sign. Full procedure: `docs/admin/release-signing.md`. **Do NOT tell the operator a release needs signing** - see the standing rule in CLAUDE.md; this step exists so the AI understands why an unsigned release is invisible to auto-update, not so it can be relayed.

*Superseded in part (2026-10-23 reading):* tag with `just tag --release <notes-file>` rather than
step 4's hand-typed chain. It reads the version from the committed `Cargo.toml` (the next
section) and takes the notes from a file (inline `--notes` is what the `-F`, never `-m` rule
below forbids). The `release` skill does exactly that.

## A release is a draft until every file is on it (2026-12-04, BUG-460)

`just tag --release` makes the release a DRAFT (`gh release create --draft`). Every one of the tag's
upload steps (softprops/action-gh-release) says `draft: true`, which keeps it one: v2.6.2, read
2026-12-04, publishes the tag's draft at the end of any step that does not say so, and leaves a
release already published as it is. It is published by
`scripts/publish-release.js` once every file a complete release carries is on it: the Build Desktop
App run's `publish` job (after `build`, `relay` and `bundle-data`, waiting up to 90 minutes for the
phone app's four files from Build Android App), or Build Android App's last step when that run
finishes last. The mirror job and the #announcements post wait for `publish`. The script's EXPECTED
list is kept equal to the workflows' upload lists by `scripts/tests/publish-release.test.js`: a file
added to a workflow goes in that list too, or the test fails.

- WHY: GitHub listed each release at its first upload, so for half an hour a release was listed with
  files missing (the APKs came about 12 minutes later, the data manifest about 35), and a phone that
  looked then downloaded the whole 162.6 MiB APK instead of the 42.1 MiB update APK and the changed
  files. Anything reading the release list (the apps, the website, a relay following releases, the
  mirror) now sees a release whole or not at all.
- Until it is published, `gh release list` shows the new release as a Draft, and Latest is still the
  release before it: that is normal for the first 35 to 40 minutes.
- A build that failed leaves the release a draft, on purpose. Re-run the failed job (its upload, the
  `publish` job and the jobs after it follow), or, when what it lacks is known and acceptable, publish
  it as it is: `gh release edit vX.Y.Z --draft=false` (then rerun the mirror job, which reads only
  published releases). A tag pushed WITHOUT `--release` gets its draft from the first upload (with
  no notes), and is published the same way.

**Session end:** never leave a session with local ahead of GitHub (`docs/ai/orchestrator.md`,
section 2).

**Never delete/re-tag**: always increment to next version number.

**Nothing but a release moves the version (2026-12-15).** `just build-game` used to bump the patch version at its start (and `just play` ran it), which left a bumped, uncommitted Cargo.toml for the next release to trip over: v0.705.1 landed Cargo.toml at 0.705.2 under a v0.705.1 tag that way. `build-game` and `just bump` are gone (`just deliver` is the build, `just play` runs it); the release skill and `just release` are the only bumps, and `scripts/tests/release-door.test.js` fails on any other. So an already-bumped, uncommitted Cargo.toml is a release in progress: do NOT run `bump-version` again (that double-bumps); commit it with its release.

## Tag numbers come from the file, never from memory

- **NEVER type a tag number from memory. Read it back from `Cargo.toml` after bumping.**
  In a shared checkout another session ships releases while you work, so the version you
  saw at the start of your session is stale by the time you tag. This produced a
  mislabeled tag on 2026-08-25: a session that began at 0.1211.0 ran `bump-version.js
  patch`, which printed `0.1214.1 -> 0.1214.2` because a concurrent session had shipped
  three releases in between, and then tagged the commit `v0.1212.2` from its own stale
  arithmetic. Per the never-delete/never-re-tag rule the stray tag was kept, the correct
  `v0.1214.2` was tagged forward at the same commit, and the stray release was marked
  pre-release so it could not take the Latest pointer. The safe pattern:
  ```bash
  node scripts/bump-version.js patch          # or minor
  V=$(node -p "require('fs').readFileSync('Cargo.toml','utf8').match(/^version\s*=\s*\"(.+?)\"/m)[1]")
  git commit -F msg.txt && git push origin main
  [ -n "$V" ] || exit 1                       # an empty V tags a release named just "v"
  git tag "v$V" && git push origin "v$V"      # the number comes from the file, not from you
  # `just tag` does the read-back, the guard and the tag push
  ```
  That guard line exists because it happened (2026-09-29): a `grep -c` with no
  matches exits 1, which stopped an `&&` chain before the bump and the `V=`
  line, while the tag and release steps after a newline still ran. The result
  was a tag named just `v` and a release marked Latest (now a pre-release with
  a warning; the build it triggered was cancelled). Never put a command that
  can legitimately "fail" (grep, diff) in the middle of a release chain.

## Commit messages and tags: `-F`, never `-m`

- **Commit anything beyond one trivial line with `git commit -F <file>` (release notes: `gh release create --notes-file <file>`); NEVER `-m`, not even a `@'...'@` here-string.** PS 5.1 re-quoting splits the message: the commit silently FAILS while the `git tag` / `gh release create` after it still run, on the WRONG commit (`v0.415.0`, `v0.421.1`; content-dependent, so "it worked earlier" proves nothing). Every pushed tag ends in a published release (a draft until every file is on it, the section above), so after any tag push check `gh release list` for a stolen Latest or a mislabeled release. Never delete or re-tag a stray: mark its release PRE-RELEASE with a warning and increment past it (`v0.415.0` stays exactly as it is). Tag with `just tag` (`--release <notes-file>` creates the release): it reads the version from the committed Cargo.toml and refuses an empty version, an existing tag, an uncommitted bump, or a HEAD not yet on origin/main.

## Deliver the exe to the operator

- **Before pushing a release**: `git status --short` and stage any untracked .rs/.ron/.csv. Local builds pass with untracked files; CI fails on fresh checkout.
- **After pushing a Rust release**: run `just deliver` (build + archive + refresh the taskbar exe), or the operator cannot see the work. `just brief` now prints a DELIVERY row that answers this directly, and `just check-delivery` answers it on demand; the VERSION row above it compares the repo to GitHub, which is NOT the same question and read "in sync" through five undelivered releases. Detail follows. CI builds a Windows exe only for a tag (the Build Desktop workflow), never what he launches by itself, and **`just launch` boots the operator's copy, `HumanityOS.exe` in the repo root** (or a newer `v*_HumanityOS.exe` archive beside it), which only `just deliver` or `node scripts/archive-build.js` refreshes. A plain `cargo build --features native --release` updates `target/release` and NOTHING else, so an agent can ship five tagged releases while the operator keeps launching the build from before them (this happened 2026-09-21: he was on v0.1326 at v0.1331). Use `node scripts/archive-build.js` on its own when the release build already exists; neither bumps the version (only a release does, since 2026-12-15).
- **When development runs on the Linux laptop** (`docs/ai/linux-dev-box.md`, 2026-12-09): `just deliver` there archives the laptop's own build (`~/Humanity/HumanityOS`), and the Windows PC, which no longer compiles, takes the tag's own Windows exe with `just deliver-release` once the tag's Build Desktop run has uploaded it (`archive-build.js --from-release`: fast-forward, download with gh, archive). The laptop cannot reach the PC, so the release's report tells the operator the exe is ready for it.

## Deploy pipeline

Push to `main` → GitHub Actions (`.github/workflows/deploy.yml`, since 2026-10-30): **plan** reads from the VPS the commit the running relay was built from (`target/release/HumanityOS.source`) and the commit at its last restart (`HumanityOS.started`); **build** (only when `src/`, `Cargo.*`, `build.rs`, `rust-toolchain.toml` or `.cargo` changed) compiles `--features relay --no-default-features` on GitHub's Ubuntu 22.04 runner of the VPS's own kind (x86-64 or arm64: the plan reads the VPS's `uname -m`, 2026-11-28) and checks it needs no newer glibc than Debian 12's 2.36, the oldest a self-hoster may run (both project servers run Debian 13, glibc 2.41, since 2026-11-27); **deploy** moves the checkout to the pushed commit, the one its program was built from (never to a newer main: BUG-704), updates the timers and web root, swaps the new program in with one rename, and restarts the relay only when its program or `data/` changed, then waits for `/health` to answer ok. A docs or web-page push no longer restarts the relay. The VPS no longer compiles at all (it took 10 to 11 minutes on its two cores, beside the live relay).

Two more things every deploy does (2026-11-06, BUG-252): it installs the push's copy of every file the server runs from OUTSIDE the checkout (`scripts/server-files.txt`: the backup script in `/usr/local/bin`, the timers' units, the release manifest script) through `scripts/install-server-files.sh`, by rename, with a line for each one it replaced; and it clears the build leftovers in `target/` with `scripts/clear-build-cache.sh`, which keeps `target/release/HumanityOS` and the `HumanityOS.source`, `.started` and `.incoming` files beside it (29 GB of leftovers from the VPS's own builds were still there on 2026-11-06). public.guide gets the same files from `relay-follow-releases.sh`, which runs the release's installer after each update and every hour it finds the node current; both servers' disk guards clear the leftovers every 20 minutes. `just brief`'s SCRIPTS row (and `just server-files`) compares each server's installed copies with the repo's over a read-only ssh call and names any that differ.

The VPS runs the same unified binary in headless mode: `HumanityOS --headless`

When the GitHub deploy cannot run (the server has local changes, the workflow is broken, GitHub is down), the fallback builds on the VPS itself, slowly, and always restarts; it writes the same two markers the deploy reads. `just ship` no longer runs it (since 2026-10-30: the push deploys):
```bash
just sync    # fetches, git reset --hard, builds ON the VPS, lays out the web root, restarts
```

**VPS paths**:
- Repo: `/opt/Humanity/`
- Web root: `/var/www/humanity/`
- Relay binary: `/opt/Humanity/target/release/HumanityOS` (runs with `--headless`)
- SQLite DB: `/opt/Humanity/data/relay.db`
- Uploads: `/opt/Humanity/data/uploads/`

- After pushing a Rust release, glance at `just ci`: a red deploy means the VPS is silently running stale code.
- **The DM mailbox upgrade is forward-only (BUG-259, 2026-11-06).** Once a release carrying it has
  started successfully on a server, the release before it refuses every `dm_put` (it inserts mail
  with no `id`). From then on roll forward, never back: on united-humanity.us no "revert and push"
  and no `just sync` from an older commit; on public.guide no reinstalling the previous release.
  The incident playbook says the same (`docs/INCIDENT-PLAYBOOK.md`, "The relay will not start
  after an update").
- Deploy `git pull` fails if server has local changes -> `just sync` fixes it

## What a download carries beside the program (one list, 2026-11-10)

The platform bundles (`HumanityOS-<platform>.zip`/`.tar.gz`), the data archive
(`HumanityOS-data-<tag>.tar.gz`) and the per-file data manifest (`data-manifest-<tag>.json`) are all
made from ONE list, `scripts/lib/release-files.js`: `data/`, `assets/icons`, `shaders`, `models`,
`textures` and `audio`, and `LICENSE`, `LICENSING.md`, `LICENSES.md`, `CREDITS.md` and
`THIRD-PARTY-NOTICES.txt` (2026-11-20: every linked package's licence and notice texts, generated
by `just notices` and held to `Cargo.lock` by `scripts/tests/third-party-notices-fresh.test.js`; a
release's own version bump does not make it stale, a dependency change does), less its left-out
rules, each with its reason in that file. Today it leaves out the audio placeholder folders and the garments'
full-resolution source PNGs (72 files, 154 MiB: the app reads each garment's `.dds`, and the
thumbnails ship), so a download is that much smaller. To ship or drop a file, change that list,
never the workflow's steps: `node scripts/lib/release-files.js --summary` prints what ships and what
is left out, and `scripts/tests/release-files.test.js` (in `just rig-tests`) fails when a file the
character data names is left out, a garment thumbnail is left out, a source PNG ships, the manifest's
list differs from the archive's, or a workflow step stops using the list.

**The phone updates from that list file by file (2026-11-29, docs/design/platforms.md "Smaller
updates").** The data manifest marks the 3D world's files (`world`) and the program's compiled-in
data (`compiled_in`); the Android workflow also publishes `HumanityOS-android-arm64-update.apk` (the
APK without its page files, the program alone); and `just sign-release` lists both in the signed
release manifest, with `program`, the fingerprint of what the program is made from at the tag
(`node scripts/lib/program-fingerprint.js <tag>`; it needs the tag in the signing checkout,
`git fetch --tags`). A phone then fetches only the files that changed and the update APK, or, when
`program` equals the running version's, the files alone with no install. A release whose signed
manifest lacks these parts updates phones with the whole APK, as before.

**The map packs ride beside the release, not in the APK (2026-12-09, docs/design/platforms.md S8).**
The list's `OPTIONAL` rule keeps `data/maps/packs/*.hmpack` out of the phone app's APK (82.6 MB) and
marks them `optional` in the data manifest; the desktop's bundles still carry them. The Build
Desktop App run's bundle-data job checks `data/maps/packs.json` against the packs (`node
scripts/gen-map-pack-catalog.js --check`) and uploads each pack as a release asset; publish-release.js
waits for every pack the catalog names; `just sign-release` downloads them (`--pattern '*.hmpack'`)
and the manifest step refuses a pack missing or not matching the catalog at the tag. After `just
map-packs` builds a pack, commit it and run `node scripts/gen-map-pack-catalog.js` (the recipe does),
or `just preflight` refuses the stale catalog.

**A name keeps its kind (BUG-431, 2026-12-17).** A device moves a release's changed files in all or
nothing (src/updater/data_sync.rs `move_in`), and a file cannot take a folder's place nor a folder's
file be written over a file, so a release that made a path once carried as a file into a folder (or
the reverse) could never be moved in by a device that holds the old one. `just tag` refuses such a
release, and `just preflight` says so earlier (`node scripts/check-path-kinds.js`, against every path
the release's folders ever held in git history, since a device keeps a file a later release
dropped). Give the new folder or file a name of its own.

**A desktop updates from the same list, and both show the signed notes (2026-11-29, docs/design/
platforms.md "The rest of the approved list").** A desktop's update fetches the files that changed
between its release and the new one (the two signed data manifests) beside the swapped exe, and
moves them in at its next start. `just sign-release` also saves the release's notes (`gh release view
--json body`) as `release-notes.md`, lists it in the signed manifest like any artifact and uploads it,
so What's new shows the notes as signed; edit the release's notes BEFORE signing, since an edit after
it leaves the app showing the signed ones. The release's big files (each platform's program, the whole
APK) also come from the server's copy (`/releases/<tag>/`, the next section) when GitHub's download
host fails (data/updater/mirrors.json), every byte checked against the signed manifest.

**What the desktop needs on the release, and what happens without it (2026-11-29, the critic's third
look).** The desktop takes its changed files one by one from GitHub's raw file host, else from the
release's data archive (`HumanityOS-data-<tag>.tar.gz`, the Build-Desktop workflow's, from GitHub's
release host then the server's copy), each file checked against the signed data manifest as it is
unpacked; one host's bad bytes send it on to the next host, and when none can, a download by itself
tries again later and then installs the program with the files left as they were (the desktop's record
of what its folder holds, `updates/data-held.json`, lets the next update catch them up). A program the
signed manifest does not list, or a manifest that does not check out, refuses the release on every
desktop for good (not retried), so `make-release-manifest.js`
now stops with an error naming any missing file the apps fetch (each desktop program, the APK, the data
manifest, the notes) instead of warning and writing a manifest without it; since 2026-12-04 the update
APK too (it was optional until then; every release carries it). A release known to lack one (an Android build that failed) is made with
`--allow-missing=<name>`, passed by hand. A desktop keeps the program an update replaced (`HumanityOS.exe.old`;
on Windows the big part before, in its `program` folder), and the copies its files replaced, until the next update replaces them, so a
hold published after a desktop swapped, however long after, still puts the version before it back,
files and all.

**The Windows program is two parts in one file (2026-12-23, [updater.md](../design/updater.md), "Two parts on
Windows").** `HumanityOS-windows-x64.exe` is a small program with the rest of HumanityOS packed behind it. Its name, its
place in the release, the mirror and the download page are what they were, and every version before it updates to it the
way it always did. The Build-Desktop workflow builds both, joins them (`scripts/join-program.js`) and then tries every
way a start can go, windows included (`scripts/first-program-check.js`, about two minutes); a release whose Windows
job fails there would not start for somebody, so never publish round it. A local release build and the rigs use one
plain exe as before. The operator's taskbar copy is the two-part file since 2026-12-24: `just deliver`, and the delivery in
`just tag`, link it from this tree's build (`scripts/lib/two-parts.js`), about a minute more.

## The server's copy of each release (the mirror)

united-humanity.us keeps its own copy of each release at <https://united-humanity.us/releases/>
(`/var/www/humanity/releases/<tag>/`, with `manifest.json` listing them; the disk guard keeps the
newest ten). The last job of a tag's Build Desktop App run, "Mirror binaries to VPS + regen
manifest", makes it: since BUG-288 (2026-11-09) **the server pulls the files from the GitHub
release itself**. The job runs one command over ssh:

```bash
/usr/local/bin/humanity-mirror-release --max-minutes 50 "$TAG"
```

`scripts/vps/humanity-mirror-release` (installed by every deploy from `scripts/server-files.txt`,
and by `scripts/provision-vps.sh`) lists the release's assets through the GitHub API, takes the 14
files the mirror holds (each platform's program, `.tar.gz` and `.zip`, the data archive, the data
manifest; never the headless relays, x86-64 and arm64, or their `.sha256`, and each file it skips is named), fetches them
into the hidden `/var/www/humanity/releases/.<tag>.partial/` with resume, dropping a connection
that crawls under 500 KB/s or goes silent for 20 s and resuming on a fresh one, checks every file's
size and SHA-256 against GitHub's digest, and only when all match renames the folder into place and
runs `regen-releases-manifest`. It fetches four files at once (`--parallel 4`, 2026-11-09): the
first workflow run, v0.1553.0, fetched one at a time and measured about 1 MB/s per connection from
the server to GitHub's CDN (1.0 MB/s for a 540 MB archive, up to 2.8 MB/s at a connection's start),
so its 5.3 GB ran out of the 50 minutes with 11 of the 14 files verified and was finished by hand. The script stops itself at
50 minutes (resumable), the ssh session at 55, the job at 60. Until then the job pushed 4.4 GB to the server
with `appleboy/scp-action`, which for v0.1552.0 hung for 1 h 42 min, twice.

**When the job is red, or the download page lacks the newest release**, rerun the job, or run it
by hand (the standing permission covers it: it only adds a release folder and rebuilds the manifest):

```bash
ssh humanity-vps "humanity-mirror-release v0.X.Y"            # resumes; never re-fetches a verified file
ssh humanity-vps "humanity-mirror-release v0.X.Y --dry-run"  # list, check, verify only the ~300 KB data manifest; leaves nothing
```

Its last line, `[mirror v0.X.Y] RESULT: ...`, says what happened, and the exit code means one thing:
0 published (or already published and verified; the manifest rebuilt), 1 a file would not come
or verify within its 30 connections, or 50 minutes ran out (run it again: it resumes), 2 a bad tag
or option, 3 no such release, 4 the release is not complete on GitHub yet (a file missing, not
uploaded, or without a SHA-256), 5 GitHub's API rate limit for the server's address is used up
(a run makes two of the 60 an hour; the line says when it resets), 6 GitHub's API unreachable,
7 a published folder for the tag exists and does not match (left alone: see below), 8 another run holds the
lock, 9 published but the manifest command failed.

**Exit 7 after a retried release run** (BUG-656): the retry made the data archive again, so the server's copy
of it, or files that were missing the first time, no longer match. Build a whole copy beside the live one
and swap it in, so the downloads never go offline. Hard-link the files the log does NOT name into
`/var/www/hos-mirror-next/.v0.X.Y.partial`, run `HUMANITY_REGEN_CMD=true humanity-mirror-release
--releases-dir /var/www/hos-mirror-next v0.X.Y` (it verifies those and fetches the rest), `mv` the old folder out of
`/var/www/humanity/releases` and the new one in, then run the plain command once: it verifies and rebuilds the
manifest. Then delete `/var/www/hos-mirror-next`.

When the whole path to GitHub is slow rather
than stalling, lower the floor: `--speed-limit 100000`. It never deletes or changes a published
folder. Its tests: `scripts/tests/mirror-release.test.js` (in `just rig-tests`);
`HOS_MIRROR_LIVE=1 node --test scripts/tests/mirror-release.test.js` adds the dry run against the
real v0.1552.0 release from this computer.
- **The forge mirror PULLS from GitHub every 8 hours; nothing pushes to it (since 2026-09-29).** `just ship` pushes only to `origin`; the local `forge` remote is `https://git.united-humanity.us/shaostoul/Humanity.git`, fetch-only and credential-free (the old SSH push setup no longer applies: a pull mirror refuses pushes). Health: `just brief`'s MIRROR row. It once vanished for eight weeks unseen: `docs/admin/forgejo-setup.md`.

## Instrument packs (release assets; uploading is the operator's step)

Settings > Audio > Instruments downloads the instrument packs (docs/design/music.md rung 6) from
GitHub release assets under the non-`v*` tag `assets-instruments-1`, the star catalog's way
(`assets-stars-1`): uploading there triggers no workflow and serves from GitHub's CDN. The app checks
every download against the SHA-256 in `data/music/packs.ron` and refuses a mismatch, so **the catalog
committed to main and the assets uploaded must come from the same run**. Producing the packs is an
agent's job; **uploading them is the top-level session's step** (a standing permission since
2026-11-07, CLAUDE.md); a dispatched agent never uploads.

1. Build (needs the raw libraries on `E:\HumanityOS\instruments-src`, recorded in
   `docs/reference/instrument-sources.md`, and ffmpeg with libvorbis; about half an hour):

   ```bash
   just instrument-packs
   ```

   It rewrites the core set in `data/music/` and `data/music/packs.ron`, and writes each pack as
   `E:\HumanityOS\instrument-packs\humanity-instruments-<pack>-v<version>.tar` with a `.sha256`
   beside it. The encoding is bitexact, so an unchanged recipe on the same ffmpeg rebuilds
   byte-identical packs (`git diff data/music/packs.ron` shows no change). Each pack carries each
   library's licence text in every sample folder (a release asset has no licence file of its own).
   Two packs are not public domain (2026-11-13): Choir and Electric pianos are CC BY 4.0, so their
   licence text names the makers and `data/credits.ron` credits them (a data test holds each credited
   pack to its row). Since 2026-11-13 a pack can also hold wave sets (`waves/<id>/`, plain PCM single
   cycles: the Synth waves pack). Since the full packs (2026-11-13: Keys, Strings, Mallets, Guitars,
   Percussion and Folk at version 2, and Orchestral winds and brass) a whole run reads about 12,000
   samples; `--packs-out <folder>` writes the packs somewhere else (a staging folder), and
   `HUMANITY_INSTRUMENT_PACKS_OUT=<folder> node --test scripts/tests/instrument-packs-staged.test.js`
   checks every pack in `packs.ron` against the files there (size and SHA-256, each under GitHub's
   2 GiB per asset) before they are uploaded. A pack at a new version is a new file name, so the
   upload adds it beside the old one; the old version's file can stay until nobody needs it.

2. Upload (the top-level session; the first time creates the release, later times replace the assets):

   ```bash
   gh release create assets-instruments-1 --repo Shaostoul/Humanity --latest=false --title "Instrument packs" --notes "Instrument packs for Settings > Audio > Instruments: public domain except Choir and Electric pianos (CC BY 4.0, credited in the app). Built by just instrument-packs; sources in docs/reference/instrument-sources.md." E:/HumanityOS/instrument-packs/*.tar E:/HumanityOS/instrument-packs/*.sha256
   # later rebuilds:
   gh release upload assets-instruments-1 --repo Shaostoul/Humanity --clobber E:/HumanityOS/instrument-packs/*.tar E:/HumanityOS/instrument-packs/*.sha256
   ```

   **Never let an asset release take GitHub's "Latest" label** (`--latest=false` above). The
   download page, `web/shared/shell.js`'s version check and the relay's `releases/latest/download/`
   links all read `releases/latest`, which must always be the newest GAME release. On 2026-11-07
   the first upload was made without the flag and became Latest, so the download page found no
   app; `gh release edit v<newest game version> --repo Shaostoul/Humanity --latest` put it back.

3. Commit `data/music/` (the core set and the catalog) from the SAME run, then ship. A pack whose
   contents change gets its `version` raised in `scripts/instrument-recipes.json` first, so its file
   name changes and an installed older pack is offered as an update.

To try packs before uploading, serve the folder on this computer and point the app at it:
`node scripts/serve-instrument-packs.js` (127.0.0.1:8000, the packs folder) and run the app with
`HUMANITY_INSTRUMENT_PACKS_URL=http://127.0.0.1:8000/` (a dev aid, `instrument_packs::ui`).

## Model packs (release assets; the top-level session uploads)

Settings > Graphics > Furniture models downloads the model packs (the Medical Bay's NVIDIA SimReady
models, `docs/design/simready-props.md` section 7) from GitHub release assets under the non-`v*` tag
`assets-simready-1`, the instrument packs' way: `data/models/packs.ron` carries each pack's size and
SHA-256, and the app refuses a download that does not match, so the catalog committed and the archive
uploaded must come from the same `just simready` run. Building is an agent's job (the archive lands
in `E:\HumanityOS\simready-packs\humanity-models-simready-medical-v<version>.tar`, with its
`.sha256`); **uploading is the top-level session's step**, as for the instrument packs:

```bash
gh release create assets-simready-1 --repo Shaostoul/Humanity --latest=false --title "Model packs" --notes "NVIDIA SimReady model packs (CC BY 4.0, by NVIDIA; converted and modified by HumanityOS) for Settings > Graphics > Furniture models. Built by just simready; credits in LICENSES.md." E:/HumanityOS/simready-packs/*.tar E:/HumanityOS/simready-packs/*.sha256
# later rebuilds:
gh release upload assets-simready-1 --repo Shaostoul/Humanity --clobber E:/HumanityOS/simready-packs/*.tar E:/HumanityOS/simready-packs/*.sha256
```

`--latest=false` as above, for the same reason as the instrument packs. A pack whose contents change
gets `PACK_VERSION` raised in `scripts/simready/pack.js` first. To try a pack before uploading, serve
its folder on 127.0.0.1 and run the app with `HUMANITY_MODEL_PACKS_URL=http://127.0.0.1:8000/`.

## Garment texture packs (release assets; the top-level session uploads)

Settings > Graphics > Garment textures downloads the levels above the shipped 1K (2K today:
`docs/design/character-animation.md` section 16) from GitHub release assets under the non-`v*` tag
`assets-garments-1`. The app compiles in `data/characters/garment_packs.ron` with each pack's size and
SHA-256 (and each garment's DDS hash), and refuses a download that does not match, so **the catalog
committed and the archive uploaded must come from the same converter run**:

1. `node scripts/gen-makehuman-look.js --pack <folder>` (needs the MakeHuman sources on
   `E:\HumanityOS\makehuman-src`, recorded in `LOOK-SOURCE.md`; about a minute and a half on four
   threads): rewrites the shipped look files and `data/characters/garment_packs.ron`, writes each pack
   as `<folder>/humanity-garments-<size>-v<version>.tar` with its `.sha256`, and the exact
   `gh release create assets-garments-1 ... --latest=false` command to `<folder>-upload-command.txt`.
   `--check-pack --pack-dir <folder>` re-encodes and compares the staged archive byte for byte.
2. Commit the catalog; **the top-level session uploads** with that command (a dispatched agent never
   does). Later rebuilds: `gh release upload assets-garments-1 --repo Shaostoul/Humanity --clobber
   <the files>`, with the catalog that names them; a pack whose contents change gets `PACK_VERSION`
   raised in the converter first, so its file name changes.

`--latest=false` as for the other asset releases. To try a pack before uploading, serve its folder on
127.0.0.1 and run the app with `HUMANITY_GARMENT_PACKS_URL=http://127.0.0.1:8000/`.

## AI files (release assets; the top-level session uploads)

Settings > AI downloads the AI engine and each AI model a person chooses
(`docs/design/embeddable-ai.md`, section 6) from GitHub release assets under the non-`v*` tag
`assets-ai-1`. The app compiles in `data/ai/catalog.ron` with every file's size and SHA-256 and refuses
a download that does not match, so **the catalog committed and the files uploaded must come from the
same run**:

1. `just ai-engine package`: builds the engine (llama.cpp, CPU; CMake from Visual Studio's Build
   Tools) and writes `target/ai-engine/package/humanity-ai-engine-v1-windows-x64.zip` with
   `engine.json` (its SHA-256 and size).
2. `just ai-catalog --stage <folder>`: rewrites `data/ai/catalog.ron` from
   `scripts/ai-catalog-recipe.json` (each model hashed from its source, refused unless it is its
   publisher's file), fills `<folder>` with exactly the release's files (copied and checked), and
   writes the exact `gh release create assets-ai-1 ... --latest=false` command to
   `<folder>-upload-command.txt`. A file of 2 GiB or more is staged as its parts.
3. Commit the catalog; **the top-level session uploads** with that command (a dispatched agent never
   does; it hands the command over in its report). Later rebuilds: `gh release upload assets-ai-1
   --repo Shaostoul/Humanity --clobber <the files>`, with the catalog that names them.

`--latest=false` as for the other asset releases. A new engine gets its version raised in
`crates/humanity-ai-engine/Cargo.toml` and `src/ai/paths.rs` together (the catalog check refuses a
mismatch). To try the downloads before uploading: `node scripts/serve-ai-files.js <folder> 8001`,
`just ai-catalog --print --base-url http://127.0.0.1:8001/ > <scratch>/dev-catalog.ron`, then run the
app with `HUMANITY_AI_CATALOG=<scratch>/dev-catalog.ron` (a full path).

## When a bad release ships (hold it back, 2026-11-28)

Android cannot roll an app back, and phones install updates by themselves (docs/design/platforms.md
rung A2), so a release that turns out to be bad is HELD BACK until a fixed release is out:

1. **Hold it back.** In the app on the computer that holds the release key: Settings > Updates, "Hold
   back a release" (shown only where `release-signing-key.enc` sits beside the source, and never in
   the phone's layout): the version,
   one line saying why (every app's update line shows it), the release key's passphrase (typed each
   time, never kept), **Hold back**. Underneath, `just hold-release v0.X.Y "why"` does the same
   (`HUMANITY_SIGNING_PASSPHRASE` set). Either signs `release-hold.json` with the release keys
   (`humanity_protocol::release_hold`, the same hybrid signature as the release manifest, its own kind
   so neither passes for the other) and uploads it with its signature onto that release (`gh release
   upload --clobber`).
2. **What every app does** (src/updater/hold.rs): it reads the statement within the hour, whatever
   it is doing (offering, downloading or waiting to install), and reads the release's hold again right
   before it downloads that version, hands it to Android, or swaps the desktop's exe for it (a hold
   it cannot read then stops that step until it can); it
   checks the signature against its compiled-in keys (a file that does not check out holds nothing),
   remembers it with its settings, and then never offers, downloads or installs that version, by
   itself or asked, nor through the desktop's version picker; a phone deletes what it downloaded of
   it; the update line says "v0.X.Y was held back by the HumanityOS project, so it will not be
   installed: why". A release whose hold is listed but not read yet waits; a later release list
   without the file (a mirror that dropped it) un-holds nothing.
3. **Ship the fix as the next release** as usual. Apps on the held version's predecessor take the fix
   straight away; the hold stays on the bad release for good (an app that never updated must never
   pick it up).
4. **Held by mistake?** Settings > Updates, **Lift the hold** (or `just lift-hold v0.X.Y`): a newer
   signed statement replaces it, and apps that saw the hold install the version again.

Limits, said plainly: an app that already installed the bad version keeps it until the fix (a phone
cannot go back); a desktop whose exe was swapped before it read the hold keeps the swapped exe (the
version picker installs an earlier one); and someone controlling every place an app reads could
withhold a hold from an app that never saw it.

## Recipes

```
just sync             # fallback deploy, builds on the VPS ← only when the GitHub deploy cannot run
just sync-web         # assets only, no rebuild (fast)   ← front-end changes
just deliver          # compile, archive the versioned exe, refresh the taskbar copy (no bump)
just play             # deliver + launch
just launch           # launch latest build (no compile)
just build-relay      # headless server build (no GPU)
just status           # git + CI + live API health
just logs             # tail server logs
just deliver          # build + archive + refresh the taskbar exe (after a Rust release)
just check-delivery   # is the operator's exe this release?
just tag              # tag from the committed Cargo.toml (`--release <notes-file>` creates the release)
just hold-release v0.X.Y "why"   # hold back a bad release (Settings > Updates in the app); `just lift-hold v0.X.Y` undoes a mistaken one
```

`just play` and `just launch` set `HUMANITY_TAKE_FOCUS`: they are the operator's recipes, never an
agent's (CLAUDE.md, "The operator's machine").

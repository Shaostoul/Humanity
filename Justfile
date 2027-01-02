# HumanityOS — dev command runner
# Install: winget install Casey.Just
# Usage:   just <recipe>   (run from anywhere inside the repo)
#
# ── QUICK REFERENCE ──────────────────────────────────────────────────────────
#   just ship "msg"     Commit + push + force-sync VPS  ← use this every day
#   just sync           Force-sync VPS now (no commit)  ← when CI breaks
#   just sync-web       Sync HTML/JS/CSS only, fast     ← for front-end only
#   just logs           Tail live server logs
#   just status         Git + CI + live API health
#   just ping           Is the site alive?
#   just tasks          List tasks from live API
#   just check          Catch Rust errors before shipping
# ─────────────────────────────────────────────────────────────────────────────

# bash everywhere. On Windows, Git for Windows' bash by its full path (a bare "bash" there can be
# WSL's); edit this line if Git is installed elsewhere. macOS and Linux use their own bash
# (2026-11-16: the Windows path alone stopped every recipe off this machine, a contributor found).
set shell := ["bash", "-c"]
set windows-shell := ["C:/Apps/Git/usr/bin/bash.exe", "-c"]

# Git's own tools first on the search path (2026-11-07). Started from PowerShell, the bash above
# inherits the Windows PATH, which does not hold Git's usr\bin, so sed, grep, head and the rest
# were "command not found" (`just mine` failed for the operator). From Git Bash they were already
# there, which is why it only broke in his terminal.
# Windows only: elsewhere PATH is kept as it is (a ";" there would fuse the first real folder into a
# junk entry). HOS_GIT_USR_BIN overrides the folder for a Git installed elsewhere.
# The game binary's file name (2026-11-20, docs/design/cross-platform-dev.md): HumanityOS.exe on Windows,
# HumanityOS on Linux and macOS (scripts/lib/platform.js EXE_NAME is the scripts' copy of this).
game_exe := if os_family() == "windows" { "HumanityOS.exe" } else { "HumanityOS" }

export PATH := if os_family() == "windows" { env_var_or_default('HOS_GIT_USR_BIN', "C:\\Apps\\Git\\usr\\bin") + ";" + env_var('PATH') } else { env_var('PATH') }

# List all recipes
default:
    @just --list

# ══════════════════════════════════════════════════════════════════════════════
# VERSION — moves only in a release
# ══════════════════════════════════════════════════════════════════════════════

# There is no `just bump` (2026-12-15). The version moves in a release and nowhere else: the
# release skill and `just release` run scripts/bump-version.js, and `just tag` tags what they
# bumped. A bump anywhere else made a version GitHub never had: `just ship` bumped every push,
# `just build-game` (and `just play`, which ran it) every build, and the exe then named a version
# with no release behind it (operator, the same day: "Can we permanently prevent the drift?").
# scripts/tests/release-door.test.js fails on any recipe but `release`, or any script, that runs
# the bump. Which build a copy holds is told by its source fingerprint (check-delivery.js), never
# by its version number.

# ══════════════════════════════════════════════════════════════════════════════
# DEPLOY — getting code to production
# ══════════════════════════════════════════════════════════════════════════════

# THE ONE COMMAND: regen theme + bundle web + commit + push. The push deploys itself:
# .github/workflows/deploy.yml builds the relay on GitHub, swaps it in and restarts only when
# needed. Until 2026-10-30 this also ran `just sync`, which rebuilt the relay ON the VPS (10 to 11
# minutes on its two cores) and restarted it, on top of the deploy the push had already started.
#
# A push is not a release (2026-12-15). Until then ship bumped the patch version and `_commit`
# tagged it, so every ship cut a release: v0.1589.1 to v0.1589.10 were all made that way in four
# days, none through `just tag`, so none was delivered to the operator's PC first and he kept
# launching a build 174 files behind (operator: "What can we do to prevent this desync from
# happening?"). Now the version moves only in a release (the release skill, `just release`), and
# only `just tag` (scripts/tag-release.js) makes the tag; scripts/tests/release-door.test.js
# refuses any other tag maker. A bump without a release would only make the version drift: the exe
# would name a version GitHub never had. The web needs no bump to stay fresh: scripts and styles
# are network-first in sw.js since BUG-331 (2026-11-20), and the deploy restarts the relay by what
# changed, never by the version.
ship msg="chore: update":
    @if git diff --cached --quiet; then just _nothing-staged; exit 1; fi
    @just theme
    @just bundle-web
    @just _stage-generated
    @just _commit "{{msg}}"
    @echo "→ Pushed. GitHub deploys it to the VPS (just ci shows the run; just sync only if that deploy cannot run)."
    -@node scripts/check-delivery.js --warn

# Internal: stage the files `ship` itself generates (theme CSS, the bundled app/web tree). These
# are ship's own output, so they belong in the commit, but they must be added by NAME rather than
# by `git add -A`, which would also sweep in whatever the other sessions have open.
#
# No version stamps since 2026-12-15: ship no longer bumps (see `ship`), so staging Cargo.toml or
# the web stamps here would only sweep another session's pending release bump into this commit.
_stage-generated:
    -@git add -- web/shared/theme.css 2>/dev/null
    -@git add -- app/web 2>/dev/null

# Same as `ship`, but stages EVERYTHING in the tree first (the pre-2026-07-30
# behaviour). Only correct when you are the only one working in this checkout.
# With several Claude sessions sharing the directory this commits their
# half-finished work under your message, so reach for plain `just ship` and
# stage your own files instead.
ship-all msg="chore: update":
    git add -A
    @just ship "{{msg}}"

# Print the lane map: who owns what while multiple sessions share this checkout.
# Read this before editing outside your lane, and before staging anything.
lanes:
    @node scripts/lanes.js

# Stage exactly the paths you name, show what you staged, and stop. Commit with
# `just ship "msg"` afterwards. The safe way to prepare a commit in a shared tree.
mine +paths:
    git add -- {{paths}}
    @echo "staged:"
    @git diff --cached --name-only | sed 's/^/  /'
    @node scripts/lanes.js --check-staged

# Internal: the message shown when `just ship` finds nothing staged.
# NOTE: single quotes only. Backticks inside a double-quoted echo are COMMAND
# SUBSTITUTION, so an earlier version of this help text containing `just ship`
# actually RAN just ship, recursively, bumping the version five times before it
# was caught.
_nothing-staged:
    @echo ''
    @echo 'x Nothing staged, so there is nothing to ship.'
    @echo ''
    @echo '  just ship commits only what YOU staged. It does not stage the whole'
    @echo '  tree, because other Claude sessions share this checkout and a blanket'
    @echo '  add would sweep their in-flight work into your commit.'
    @echo ''
    @echo '  Stage your own files, then ship:'
    @echo '      just mine src/gui/pages/library.rs web/pages/library.html'
    @echo '      just ship "what you changed and why"'
    @echo ''
    @echo '  Truly want everything in the tree? just ship-all "msg"'
    @echo ''

# Regenerate data/stars.bin (compact binary star catalog, ~1.8 MB) from
# data/stars.csv (HYG, 34 MB). The native renderer parses the .bin at startup;
# the CSV stays as the human-readable source of truth. Self-verifying: the
# script cross-checks sampled stars against the CSV before reporting success.
# Run after ANY edit to data/stars.csv and commit the regenerated .bin.
build-stars:
    node scripts/build-stars-bin.js

# Regenerate data/stars-map.bin (galactic-cartesian star positions in light-years,
# ~2.1 MB) from data/stars.csv. This is the Maps page GALAXY VIEW catalog, distinct
# from data/stars.bin (skybox directions, `just build-stars`). Self-verifying: the
# script re-opens the file it wrote and runs 31 structural + astronomical checks
# (Sirius/Polaris/Rigil Kentaurus positions, sort order, galactic-plane sanity).
# Run after ANY edit to data/stars.csv and commit the regenerated .bin.
build-stars-map:
    node scripts/build-stars-map-bin.js

# Regenerate web/shared/theme.css from data/gui/theme.ron and the light theme of
# data/gui/looks/themes.json (one-source theme rule).
# Idempotent — running twice produces no diff. Wired into `just ship`.
theme:
    node scripts/gen-theme-css.js

# Words (the ELI5 mandate, 2026-10-22): regenerate the website's English
# (web/shared/i18n-en.js) from data/i18n/en.json and rewrite every static
# data-i18n element of the website from it. Add words with
# node scripts/i18n-add.js; scripts/i18n-web.js --list <file> shows what a page
# still writes into itself.
i18n:
    node scripts/gen-i18n.js
    node scripts/i18n-web.js --html-write

# Cross-language post-quantum known-answer test: the vendored chat
# bundle MUST derive the same Dilithium3 identity as the Rust relay.
# Run before shipping any PQ-touching change.
pq-kat:
    node scripts/pq-kat.mjs

# Cross-language canonical-CBOR / signed-object KAT: asserts the web encoder
# (web/shared/canonical-cbor.js) builds byte-identical objects to the Rust relay
# for a fixed group_v1 input. Run before shipping any signed-object change.
group-kat:
    node scripts/group-object-kat.mjs
    node scripts/object-verify-kat.mjs

# Cross-language vote_v1 KAT: the web governance page's Dilithium-signed votes
# (web/pages/votes.html via pq-object.js buildVoteV1) must be byte-identical
# to the Rust relay encoder. Pairs with object.rs::vote_v1_cross_language_kat.
vote-kat:
    node scripts/vote-object-kat.mjs

# Cross-language moderation KAT: mod_action_v1 + space_policy_v1. The MODERATOR'S
# CLIENT signs these (the relay cannot hold a moderator key), so a browser and the
# Rust relay must encode them byte-identically or browser-signed moderation is
# unverifiable. Pairs with moderation.rs::cross_language_kat.
mod-kat:
    node scripts/mod-object-kat.mjs

# Rebuild the vendored same-origin post-quantum bundle (pins versions,
# bundles with esbuild, verifies the KAT). Needs network for npm.
pq-vendor:
    node scripts/build-noble-bundle.mjs

# Commit + push only — waits for CI to deploy (~5 min)
deploy msg="chore: update":
    @just _commit "{{msg}}"
    @echo ""
    @echo "✓ Pushed. CI deploy triggered — watch with: just ci"

# Internal: commit what is ALREADY STAGED, then push (skips if nothing staged).
#
# This deliberately does NOT `git add -A`. Several Claude sessions share this one
# working directory, so a blanket add sweeps every other session's in-flight work
# into your commit. That happened three times on 2026-07-30: another lane's edits
# shipped under an unrelated commit message, and one of those sweeps came within a
# minute of committing a renderer mid-refactor that did not compile. Stage your own
# files (`git add <paths>`), then ship. Use `just ship-all` if you genuinely want
# everything in the tree.
# Pushes to `origin` (GitHub: visibility, CI, releases API). The self-hosted
# mirror at git.united-humanity.us is a PULL mirror since 2026-09-29: it fetches
# from GitHub every 8 hours by itself and refuses pushes, so nothing here pushes
# to it (the old push-with-errors-ignored let it sit dead for eight weeks;
# `just brief`'s MIRROR row shows its last sync). It makes no tag (2026-12-15): a
# v* tag starts the Build Desktop App workflow, which is a release, and only
# `just tag` makes one, after delivering the build to the operator's PC. Until
# then the last line here tagged every new Cargo.toml version, so each `just ship`
# cut a release around that step (see `ship`).
#
# bug-numbers:off (this passage explains the placeholder, so scripts/bug-numbers.js leaves it alone)
# BUG numbers are given here, between the commit and the push (2026-12-20, scripts/bug-numbers.js):
# the commit says BUG-NEW for a new bug (BUG-NEW-2 for a second), and the script swaps in the next
# free numbers from main as it is now. Seven parallel sessions each took "the next free number"
# when they STARTED a fix, and in one afternoon 570, 571 and 578 were each claimed two or three
# times. If the push is rejected because main moved, bring your commit onto main, run `just
# bug-numbers` again (it moves any number main took meanwhile), then `git push origin main`.
# bug-numbers:on
_commit msg:
    @if git diff --cached --quiet; then just _nothing-staged; exit 1; fi
    @node scripts/lanes.js --check-staged
    @node scripts/lanes.js --check-push
    @printf '%s' "{{msg}}" > .git/COMMIT_HUMANITY_MSG
    git diff --cached --quiet || git commit -F .git/COMMIT_HUMANITY_MSG
    @rm -f .git/COMMIT_HUMANITY_MSG
    @node scripts/bug-numbers.js || { echo 'x Committed, NOT pushed: fix what bug-numbers says, then: just bug-numbers && git push origin main'; exit 1; }
    git push origin main || { echo 'x Push refused (main moved?): bring your commit onto origin/main, then: just bug-numbers && git push origin main'; exit 1; }

# bug-numbers:off (this passage explains the placeholder)
# Give the BUG placeholders (BUG-NEW, BUG-NEW-2; BUG_NEW and bug_new in names) in the commits about
# to be pushed their numbers, from main as it is now. `just ship` runs it before its push; run it
# yourself before any `git push` by hand, and after each merge of an agent's branch or a pull
# request (number each merge before the next: two changes that each wrote BUG-NEW are two bugs).
# --dry-run says what it would assign; --check is the guard `just lints` runs. scripts/bug-numbers.js.
# bug-numbers:on
# Number the BUG placeholders in the commits about to be pushed (before any push by hand)
bug-numbers *ARGS:
    node scripts/bug-numbers.js {{ARGS}}

# Full-PQ cutover: WIPE the live relay DB to a fresh schema (backs up
# first; everyone re-onboards from seed). Guarded — must pass `yes`:
#   just pq-wipe yes
# DO NOT run until the full-PQ stack is shipped + security-reviewed.
pq-wipe CONFIRM="no":
    @if [ "{{CONFIRM}}" != "yes" ]; then echo "Refusing. Run: just pq-wipe yes  (irreversible-ish; backs up first)"; exit 2; fi
    ssh humanity-vps 'cd /opt/Humanity && git fetch origin main -q && git reset --hard -q origin/main && bash scripts/pq-wipe.sh --yes'

# THE FALLBACK DEPLOY: build and start origin/main ON the VPS, for when GitHub's deploy cannot run
# (docs/INCIDENT-PLAYBOOK.md, "CI broken"). An ordinary push deploys itself and needs none of this.
# Slow (10 to 11 minutes on the VPS's two cores with a warm cache, beside the live relay; it starts
# cold since 2026-11-06, because the deploy and the disk guard clear the build leftovers, and it
# clears what its own build left before restarting) and always restarts. It
# writes the same two markers the GitHub deploy reads (HumanityOS.source and .started), so the
# next deploy knows what is running. The web root is laid out by the one shared script, and the
# files the server runs from outside the checkout are installed by the deploy's own installer
# (scripts/install-server-files.sh and its list, scripts/server-files.txt; BUG-252).
sync:
    @echo "→ Fallback deploy: building on the VPS (slow; an ordinary push deploys itself)..."
    ssh humanity-vps " \
        set -e -o pipefail && \
        cd /opt/Humanity && \
        git fetch origin main && \
        git reset --hard origin/main && \
        git clean -fd --exclude=backups/ --exclude=data/ --exclude=target/ && \
        ( bash scripts/clear-build-cache.sh /opt/Humanity; chmod +x scripts/humanity-disk-guard.sh scripts/humanity-relay-watchdog.sh; bash scripts/install-server-files.sh /opt/Humanity main; systemctl daemon-reload; systemctl enable --now humanity-disk-guard.timer humanity-backup-db.timer humanity-relay-watchdog.timer humanity-reboot-if-needed.timer; if visudo -cf scripts/sudoers.d/humanity-relay-services >/dev/null 2>&1; then install -m 0440 -o root -g root scripts/sudoers.d/humanity-relay-services /etc/sudoers.d/humanity-relay-services; fi; ) || true && \
        export PATH=\$HOME/.cargo/bin:\$PATH && \
        cargo build --release --features relay --no-default-features 2>&1 | tail -4 && \
        bash scripts/clear-build-cache.sh /opt/Humanity && \
        bash scripts/sync-web-root.sh /opt/Humanity /var/www/humanity && \
        systemctl restart humanity-relay && \
        sleep 2 && systemctl is-active humanity-relay && \
        git rev-parse HEAD > target/release/HumanityOS.source && \
        git rev-parse HEAD > target/release/HumanityOS.started \
    "
    @echo "✓ Fallback deploy done: built on the VPS and restarted."

# Web assets only, no relay build or restart: the fallback for the web half of a deploy (an
# ordinary push lays out the web root itself). The layout is the one shared script's.
sync-web:
    @echo "→ Syncing web assets only..."
    ssh humanity-vps " \
        set -e && \
        cd /opt/Humanity && \
        git fetch origin main && \
        git reset --hard origin/main && \
        git clean -fd --exclude=backups/ --exclude=data/ --exclude=target/ && \
        bash scripts/sync-web-root.sh /opt/Humanity /var/www/humanity \
    "
    @echo "✓ Web assets synced (relay not restarted)."

# ══════════════════════════════════════════════════════════════════════════════
# STATUS — know what's happening
# ══════════════════════════════════════════════════════════════════════════════

# Full status: recent commits + CI runs + live API health
status:
    @echo "── Recent commits ───────────────────────────"
    @git log --oneline -5
    @echo ""
    @echo "── CI deploy runs ───────────────────────────"
    @gh run list --repo Shaostoul/Humanity --workflow "Deploy to VPS" --limit 5
    @echo ""
    @node scripts/check-release-signing.js 6 || true
    @echo ""
    @echo "── Live site ────────────────────────────────"
    @just ping

# One-shot ORIENTATION for a fresh session (AI or human): local version vs the latest
# release (LOCAL AHEAD flag), the last CI deploy status, release-signing state, and the
# newest journal decision + a session-data staleness check. Run this FIRST -- it
# surfaces in one screen the things the START-HERE reads check for one by one.
brief:
    @node scripts/brief.js

# Is this computer ready to develop HumanityOS? Toolchains, sign-ins, the build slot, the disk and
# share guards, the graphics driver, downloaded game files, Claude's memory, work only here
# (2026-12-16; scripts/lib/doctor-checks.js). Read-only; exits 1 when anything is MISSING. Run it
# on a new computer (the Linux laptop first) and whenever the machine seems off.
doctor *args:
    @node scripts/doctor.js {{args}}

# What in this checkout GitHub does not have: branches the landed ledger does not prove merged,
# unpushed main commits, stashes, uncommitted files (2026-12-16). Read-only. --worktrees checks
# every worktree too; `just brief` prints the one-line form as its ONLY HERE row.
local-work *args:
    @node scripts/local-work.js {{args}}

# Each server's files outside its checkout (scripts/server-files.txt: the backup script in
# /usr/local/bin, the timers' units, the follower) against the repo's copies, read over ssh and
# changing nothing; `just brief` prints the same as its SCRIPTS row (BUG-252, 2026-11-06).
server-files:
    @node scripts/check-server-files.js

# Are the shaders right? All of them, or the files named, read by the game's own shader library without the game: the first run builds that (under
# a minute), the next ones take seconds. GitHub's test of every shader (src/renderer/all_shaders_tests.rs) stays the judge (2026-12-31).
check-shaders *files:
    @node scripts/check-shaders.js {{files}}

# All our servers in one table, within seconds: up, people in, version, disk, memory, certificate, names in DNS, last backup, and what is wrong
# (data/admin/servers.json is the list; docs/ai/release.md, "Our servers: one list"; 2027-01-01). Changes nothing.
servers *args:
    @node scripts/servers.js {{args}}

# Set up a new server from its entry in data/admin/servers.json, once its names point to it. Says first what is missing; `--check` only says it.
add-server name *flags:
    @node scripts/servers.js add {{name}} {{flags}}

# Each server's upkeep, read over ssh and changing nothing: waiting security updates (a warning
# past 5, BUG-321), stale package lists, and an open call port with no TURN_PUBLIC_HOST in its
# .env (BUG-322); `just brief` prints the same as its SERVERS row (2026-11-20).
server-upkeep:
    @node scripts/check-server-upkeep.js

# The code map (docs/ai/code-map.md, 2026-10-18): one line per source file under src/ and web/,
# what it is and its main items, with a folder index first. Generated; `just brief` refreshes it.
# Then the crate cards' generated blocks (docs/crates/, 2026-10-31: each planned crate's paths,
# size, test line and interface, from scripts/crate-layers.json); the hand-written text around them
# is never touched. `just brief` refreshes those too.
code-map:
    @node scripts/code-map.js
    @node scripts/crate-cards.js

# Clear build output before it fills C: (2026-09-29; C: reached 91% with 1.13 TB
# of cargo caches). Old builds of our crates in every target folder, always: per
# unit the newest six stay and the rest untouched for 12 h go (cargo 1.100's
# build/<package>/<hash>/ folders and the old deps/; scripts/lib/stale-artifacts.js);
# beside cargo 1.100's layout, the whole old layout (deps/, build/<name>-<hash>/,
# .fingerprint/, dependencies' files too) untouched for 7 days, which cargo 1.100
# never reads (BUG-582; never the profile folder's own HumanityOS.exe and the rest);
# worktree targets idle 48 h by their own files; incremental caches untouched for
# 12 h at 75% full; the whole main target at 85%. Every step runs beside running
# builds and skips any folder a build is using (its cargo lock held, or a running
# program naming it).
# Prune old build output (runs hourly by itself); add --dry-run to only report.
disk-guard *args:
    @node scripts/pc-disk-guard.js {{args}}

# Install (or replace) the hourly, silent "HumanityOS Dev Disk Guard" task. One UAC prompt.
install-disk-guard:
    powershell -NoProfile -Command "Start-Process powershell -Verb RunAs -ArgumentList '-NoProfile -ExecutionPolicy Bypass -File \"{{justfile_directory()}}\scripts\install-pc-disk-guard.ps1\"'"

# The Windows PC takes each new release by itself (2026-12-15; docs/ai/linux-dev-box.md, "Delivering
# to the Windows PC"): every hour, `archive-build.js --from-release --when-idle` fetches the newest
# release's exe when it is newer than the copy you launch and no HumanityOS game runs from this
# folder. It never closes a program and never compiles. Install it when development moves to the
# laptop. Log: %LOCALAPPDATA%\HumanityOS\release-pickup.log.
# Install (or replace) the hourly, silent "HumanityOS Release Pickup" task. One UAC prompt.
install-release-pickup:
    powershell -NoProfile -Command "Start-Process powershell -Verb RunAs -ArgumentList '-NoProfile -ExecutionPolicy Bypass -File \"{{justfile_directory()}}\scripts\install-pc-release-pickup.ps1\"'"

# The PC share guard (2026-10-22, operator: "1 CPU core ... to whatever I want to do on my PC"):
# development builds, test programs and rig copies of HumanityOS run at below-normal priority and
# off the last physical CPU core, which stays the operator's. `just share-guard` runs it here
# (Ctrl+C stops); `--Once` makes one pass. Status: %LOCALAPPDATA%\HumanityOS\share-guard.json.
share-guard *args:
    powershell -NoProfile -ExecutionPolicy Bypass -File "{{justfile_directory()}}\scripts\pc-share-guard.ps1" {{args}}

# Install (or replace) the "HumanityOS PC Share Guard" task: starts at every logon, hidden. One UAC prompt.
install-share-guard:
    powershell -NoProfile -Command "Start-Process powershell -Verb RunAs -ArgumentList '-NoProfile -ExecutionPolicy Bypass -File \"{{justfile_directory()}}\scripts\install-pc-share-guard.ps1\"'"

# The build slot (2026-10-23, scripts/build-slot/hos-build-slot.rs): one memory budget for the
# machine's compiles of our crate. Installs C:\Humanity\.cargo\hos-build-slot.exe and the
# machine-local .cargo\config.toml that runs every compile of our crate (main checkout and every
# worktree under it) through it: a compile waits until free physical memory has room for its
# expected peak plus 2 GB, and one that dies of memory is retried. Dependencies are not gated.
# HUMANITY_BUILD_SLOT=off skips it for one command. Built from the MAIN checkout's source.
# `--sccache` (2026-12-20, the operator's go-ahead to try it) also routes the DEPENDENCY crates'
# compiles through sccache via .cargo\hos-sccache.exe (our own crates never), so a fresh worktree
# reads most of its ~700 dependencies back instead of compiling them (measured, not yet any faster:
# `just sccache-measure`); HUMANITY_NO_SCCACHE=1 or
# HUMANITY_NO_REUSE=1 leaves it out of one command, `--no-sccache` takes it out for the machine, and
# a plain `just build-slot` keeps the machine's choice. docs/ai/builds.md, "sccache, measured 2026-12-20".
# Install the build slot: compiles of our crate take turns for memory, machine-wide
build-slot *args:
    node scripts/build-slot.js install {{args}}

# sccache (when `just build-slot --sccache` turned it on): on or off for this machine, the off
# switches set in this shell, the cache folder's size against its cap, and sccache's own counts
# (hits, misses, and why a compile was not cached). Zero the counts: sccache --zero-stats. With no
# server running sccache prints zeros as if one had seen nothing, so this says when none runs.
# Whether sccache is on, its cache size, and its hit and miss counts
sccache-status:
    node scripts/build-slot.js sccache-status

# Empty sccache's cache: stops its server and deletes the cache folder, so every dependency compiles
# from its source on the next build. The off switch (HUMANITY_NO_SCCACHE=1) rules sccache out for one
# command; this rules out anything it kept.
# Empty sccache's cache (every dependency compiles from source next time)
sccache-clear:
    node scripts/build-slot.js sccache-clear

# Measure what sccache does for a fresh worktree's cold build: three builds of a shadow of the
# workspace (the real manifests and lockfile, our sources stubbed, so nothing waits in the build
# slot), one after another: no sccache, sccache with an empty cache, sccache warm at a second path.
# About 30 minutes and 4 cargo jobs; a private sccache server and cache, all deleted at the end
# (the log stays in target\sccache-measure.log). Run it before turning sccache on, and after any
# change meant to make it pay. docs/ai/builds.md, "sccache, measured 2026-12-20".
# Measure sccache on a fresh worktree's cold build (about 30 minutes)
sccache-measure *args:
    node scripts/sccache-measure.js {{args}}

# Who is compiling through the slot, who waits, the memory, and the peaks it has learned.
build-slot-status:
    node scripts/build-slot.js status

# Ten minutes (30 at most) in which no new compile begins on this PC, whoever asks, while you measure the
# game: `just measuring 10 [who]`. It ends by itself at its time or when the game closes, or with
# `just measuring off`; the same one may ask again before that, for as long from then. Alone it says who measures. What compiles already goes on, and it names that.
measuring *args:
    @node scripts/build-slot.js measuring {{args}}

# Exit 1, naming the fix, when the slot is installed but its exe is missing or older than its source.
build-slot-check:
    node scripts/build-slot.js check

# Delete what test runs left in the temp folder (BUG-159, 2026-10-05): the `hum_*`
# files and folders nothing has touched for a day. The tests delete their own now
# (crates/humanity-core/src/test_temp.rs), and no run writes there any more (scripts/lib/scratch.js);
# this sweeps what older checkouts leave.
# Refuses while cargo, rustc or a test binary runs. Prints the count and the space.
# --dry-run only reports; --dir <folder> sweeps another folder; --days <n> the age.
clean-test-temp *args:
    @node scripts/clean-test-temp.js {{args}}

# Rotate the orchestrator journal: archive decisions older than the recent `keep` tail
# into docs/history/journal-archive-<month>.md so the session-loaded JSON stays small.
# Order is preserved (newest stays at the bottom). Run at session end when it has grown.
rotate-journal keep="40":
    @node scripts/rotate-journal.js {{keep}}

# Check whether recent releases are signed (the desktop auto-update gate). An unsigned LATEST
# means the updater offers nothing -- fix with `just sign-release vX.Y.Z` (operator only).
check-signing:
    @node scripts/check-release-signing.js

# The latest runs on main: the tests (Verify) first, then the deploys
ci:
    gh run list --repo Shaostoul/Humanity --branch main --workflow verify.yml --limit 5
    gh run list --repo Shaostoul/Humanity --branch main --workflow "Deploy to VPS" --limit 5

# Watch the most recent deploy in real time (a test run: gh run watch <id> -i 120)
ci-watch:
    gh run watch -i 60 --repo Shaostoul/Humanity $(gh run list --repo Shaostoul/Humanity --workflow "Deploy to VPS" --limit 1 --json databaseId --jq '.[0].databaseId')

# Check if the live site and API are responding
ping:
    @curl -sf https://united-humanity.us/api/tasks \
        | grep -o '"tasks":\[' \
        && echo "✓ API alive" \
        || echo "✗ API unreachable"

# Show git diff of what's staged (about to be committed)
diff:
    git diff --cached --stat

# ══════════════════════════════════════════════════════════════════════════════
# SERVER — ops and monitoring
# ══════════════════════════════════════════════════════════════════════════════

# Tail live server logs (Ctrl+C to stop)
logs:
    ssh humanity-vps "journalctl -u humanity-relay -f --no-pager"

# Show last 80 log lines (non-streaming)
log-tail:
    ssh humanity-vps "journalctl -u humanity-relay -n 80 --no-pager"

# Show only errors from server logs
log-errors:
    ssh humanity-vps "journalctl -u humanity-relay -n 200 --no-pager -p err"

# Open SSH session on the VPS
server:
    ssh humanity-vps

# Restart relay without rebuilding (instant)
restart:
    ssh humanity-vps "systemctl restart humanity-relay && sleep 1 && systemctl is-active humanity-relay"

# Show relay service status
relay-status:
    ssh humanity-vps "systemctl status humanity-relay --no-pager"

# Run a SQL query on a private copy of the server's database, deleted afterwards. Never on the live
# file: on 2026-11-22 a read-only sqlite3 check deleted relay.db's -wal and -shm under both running
# relays, and every save failed until they restarted (docs/ai/storage.md). `just db`, which opened the
# live file in a shell, was removed for the same reason (2026-12-22).
# Usage: just sql "SELECT count(*) FROM messages"
sql query:
    ssh humanity-vps 'D=$(mktemp -d) && trap "rm -rf $D" EXIT && cp /opt/Humanity/data/relay.db /opt/Humanity/data/relay.db-wal $D/ && sqlite3 $D/relay.db "{{query}}"'

# Disk and memory usage on VPS
vps-health:
    ssh humanity-vps "df -h / && echo '' && free -h && echo '' && uptime"

# ══════════════════════════════════════════════════════════════════════════════
# TASKS — manage project tasks via API
# ══════════════════════════════════════════════════════════════════════════════

# List all tasks (id, title, status, priority)
tasks:
    @curl -sf https://united-humanity.us/api/tasks \
        | grep -o '"id":[0-9]*,"title":"[^"]*","[^}]*"status":"[^"]*","priority":"[^"]*"' \
        | sed 's/"id":\([0-9]*\),"title":"\([^"]*\)".*"status":"\([^"]*\)","priority":"\([^"]*\)"/  #\1  [\3] \4  \2/' \
        || echo "Could not fetch tasks"

# The newest #feedback lines from united-humanity.us (2026-11-02, docs/design/chat-channels.md):
# read as any visitor reads them, no key. The operator says "check that channel": this is how.
#   just feedback        the newest 20
#   just feedback 50     the newest 50
feedback count="20":
    @node scripts/feedback.js {{count}}

# Show tasks grouped by status using jq (requires jq installed)
tasks-board:
    curl -sf https://united-humanity.us/api/tasks | jq -r '.tasks[] | "[\(.status)] \(.priority) — \(.title)"' | sort

# ══════════════════════════════════════════════════════════════════════════════
# RUST — local build and check
# ══════════════════════════════════════════════════════════════════════════════

# Check for errors (fast, no binary output)
check:
    cargo check --features native

# The library's unit tests, all or filtered: `just test-lib`, `just test-lib net::webrtc`,
# `just test-lib dm_store --nocapture`, `just test-lib --crate humanity-core`. Use this rather
# than a bare `cargo test --features native --lib`: it builds and runs EVERY workspace member's
# test program (the crate split, rung 1), and should the linker hit LNK1318 again (BUG-174) it
# links the engine's program once more without a debug file.
# The policy (2026-10-23): a full run on a tree that already passed it is refused (exit 0,
# `--force` runs it); output is -q (`--verbose` for one line per test); one to five failures are
# each run again alone, and one that passes alone is reported FLAKY, recorded in
# data/coordination/flaky-tests.jsonl, and does not fail the run.
test-lib *args:
    node scripts/lib-tests.js {{args}}

# One-shot DATA validation (~0.2 s once built): every data-file loader +
# data-wiring test in the lib suite -- item/recipe/plant/skill/blueprint/kit
# registries, RON/CSV parsers, shipped-data lints (recipes reference real items,
# kits resolve, machines exist). Run after editing anything under data/ for a
# fast signal without the full verify. The filters are OR'd libtest substrings.
# The top menu (data/gui/navigation.json, 2026-11-03): the desktop's reader is the lib test
# `the_shipped_navigation_file_parses`; the website's is the menu written into shell.js, which
# `gen-navigation.js --check` refuses when the file (or a word it names) changed without it.
# The home files (2026-12-12): `the_repo_home_files_read_and_fit` reads every home design, the
# ship file and every machine file as the live home rebuild does (engine/home_reload.rs) and names
# each one the game would refuse: the offline check for building the home by editing its files.
validate-data:
    node scripts/build-how-to.js --check
    node scripts/gen-navigation.js --check
    node scripts/gen-icons.js --check
    node scripts/lib-tests.js registry parses data_is_wired shipped from_csv from_ron xp_curve the_repo_home_files_read_and_fit

# Take in something a person gave to HumanityOS from the app (the Donate page's "Give something you
# made", 2026-12-11, docs/design/contributions.md). Save the file from the chat first: Save writes
# <file>.given.json beside it. `just intake <file>` unpacks it into .intake/<id>/ (git ignores it),
# checks its BLAKE3 and agreement, and writes INTAKE.md: binaries, scripts and build hooks, dependencies,
# licences, possible secrets and web addresses, for a person to read BEFORE anything is built.
# Nothing from the archive is ever run. Once the work has landed:
#   just intake --accept .intake/<id> --commits <sha>[,<sha>] [--release vX.Y.Z]
# logs it in data/contributions.json (Settings > Credits, "People who built it"); work sent through
# GitHub: just intake --accept-pr --title "..." [--name "..."] --commits <sha>.
# Unpack something given from the app for review (nothing runs); --accept logs it once it lands
[positional-arguments]
intake *ARGS:
    node scripts/intake-contribution.js "$@"

# Build the free instrument library (docs/design/music.md rung 6): the raw CC0 libraries on
# E:\HumanityOS\instruments-src (docs/reference/instrument-sources.md) become the core set in
# data/music/ and one archive per downloadable pack in E:\HumanityOS\instrument-packs, with
# data/music/packs.ron rewritten (sizes, SHA-256). Uploading the packs is the operator's step:
# docs/ai/release.md, "Instrument packs". Needs ffmpeg with libvorbis. Extra args pass through
# (--only id,id --no-catalog to try one instrument).
instrument-packs *args:
    node scripts/instrument-packs.js {{args}}

# The AI engine, humanity-ai.exe (docs/design/embeddable-ai.md, section 7.1; docs/crates/humanity-ai-engine.md):
# a program of its own that HumanityOS.exe never depends on, with its own [workspace] and Cargo.lock, so
# no build of the app (and not `just verify`) ever builds it. Rung 2 (2026-11-09) builds llama.cpp into
# it (CPU, the `llama` feature) from the pinned source in crates/humanity-ai-engine/llama-src/, with the
# CMake inside Visual Studio's Build Tools when none is on PATH (scripts/ai-engine.js says how).
#   just ai-engine           build target/ai-engine/release/humanity-ai.exe, the real engine (Dev > AI finds it)
#   just ai-engine test      its tests: pure Rust, then llama (a real model if one is on this PC, else SKIPPED)
#   just ai-engine check     type-check both builds, warnings as errors (budget 0)
#   just ai-engine package   the zip assets-ai-1 carries, with its licences; SHA-256 and size in target/ai-engine/package/engine.json
# The app's client tests (src/ai/client_tests.rs, in `just test-lib`) build the pure-Rust debug copy themselves.
ai-engine mode="build":
    node scripts/ai-engine.js {{mode}}

# The AI catalog the app compiles in (docs/design/embeddable-ai.md 6.2): data/ai/catalog.ron, written
# from scripts/ai-catalog-recipe.json with every file's size and SHA-256 (the engine zip from `just
# ai-engine package`, each model from its source, refused unless it hashes to its publisher's). Never
# edit the catalog by hand. `just ai-catalog --stage <folder>` also fills <folder> with exactly what the
# assets-ai-1 release carries and writes the `gh release create` command beside it (the top-level
# session uploads, never a dispatched agent). scripts/check-ai-catalog.js (in preflight) checks it.
ai-catalog *args:
    node scripts/ai-catalog.js {{args}}

# The ai-talk rig (docs/design/embeddable-ai.md 12.1, rung 3): BOOTS the release game in its own portable
# rig (.probe-rig/ai-talk; one instance machine-wide, and a TIMING rig, so it waits for the operator's
# GPU-heavy programs rather than run in low impact), opens a talk card with a crew member, and sends a
# fixed battery of questions through the real engine and each installed brain (the rig's own ai/ folder:
# the engine from `just ai-engine package`, the models copied once from E:\HumanityOS\ai-src). Records the
# warm-up, reply times, tokens a second and the game's frames idle and while the engine writes (9.5: at
# most 5%), and checks every reply passed the fixed shape and the filter or fell back in words. Exit 2 when
# a check fails. --models granite,ministral, --crew "<name>". Evidence: .probe-rig/ai-talk/runs/<stamp>/.
[positional-arguments]
ai-talk *ARGS:
    node scripts/ai-talk-rig.js "$@"

# Build whole-Earth map packs (docs/design/whole-earth-maps.md 8.2, rung 2): our own Rust builder
# reads the OSM extract, GEDTM30 and WorldCover on E:\HumanityOS\maps-src and ETOPO from
# ext_data\etopo2022_15s, and writes data/maps/packs/<tile>.hmpack, each built twice and checked
# byte for byte, every chunk decoded, every named place's gates passed (data/maps/places.ron).
# --tiles home (the default: the packs the app ships), washington, or pack names (f00-320230).
# Developer tooling; its in-app button is CLI debt in docs/design/in-app-ops.md.
# Then rewrites data/maps/packs.json, the catalog the phone app checks a fetched pack against
# (2026-12-09, docs/design/platforms.md S8); it lists only committed packs, so run it again after
# committing a new one (just preflight and the release's bundle-data job refuse a stale catalog).
map-packs *args:
    cargo run --release -p humanity-terrain --features map-build --example build_map_packs -- {{args}}
    node scripts/gen-map-pack-catalog.js

# NVIDIA SimReady props (docs/design/simready-props.md): extract, bake and pack the starter set from
# the downloaded originals in E:\HumanityOS\simready-src (fetched once with
# node scripts/simready/fetch.js --pass 1, then --pass 2, exactly as scripts/simready/starter-set.json
# pins). --asset <folder> rebuilds one (repeatable); the pack step always writes the whole set.
# Needs Blender (scripts/simready/find-blender.js finds the installed one).
simready *args:
    node scripts/simready/build.js all {{args}}

# Build the machine models our own scripts describe (scripts/blender/models/*.py), in the person's own
# Blender running in the background: no window, no add-on, nothing sent anywhere. With no name it lists
# them and says which are out of date; `--stale` builds those; `--preview` also draws a quick picture.
# Without Blender it says so plainly, and the game never needs it (docs/design/blender-models.md).
# Build our own machine models in Blender: `just blender-models washer --preview`
blender-models *args:
    node scripts/blender/build.js {{args}}

# Rebuild the SimReady outputs from the build folder in memory and compare every byte with what is
# committed (the byte-stable gate); says so plainly when Blender or zlib changed version.
simready-check *args:
    node scripts/simready/build.js check {{args}}

# Measure every shipped sound's loudness (ITU-R BS.1770) into data/audio/measured_loudness.toml,
# which "Even out loudness" levels each sound by (docs/design/loudness.md). Run after adding or
# replacing a sound file under assets/audio/ or a path in data/sounds.toml: the lib test
# `the_measured_loudness_data_matches_the_shipped_sounds` (in validate-data) fails until you do.
# Measure the shipped sounds' loudness into data/audio/measured_loudness.toml
loudness:
    HUMANITY_WRITE_LOUDNESS=1 node scripts/lib-tests.js --crate humanity-core the_measured_loudness_data_matches_the_shipped_sounds --nocapture

# Render the game's live music offline with the real engine (crates/humanity-music) to a WAV in the
# temp folder or --out (never into the repo), and report its BS.1770 loudness, true peak, loudness
# range, tuning and the audio thread's cost per block (docs/design/music.md, section 16). Moods and
# styles are the ids in data/music/. Options: --a4 440, --seed N, --out PATH, --blend STYLE:T,
# --intensity V, --ramp "S:V,S:V" (the danger intensity over time), --hum, --breach, --stems.
#   just music-render mothership_calm mothership_calm 90
#   just music-render mothership_calm mothership_calm 80 --ramp "0:0,20:0,32:0.95,55:0.95,62:0" --breach
# Render the live music offline to a WAV and report how it measures
music-render mood genre seconds *args:
    cargo run -q -p humanity-music --example music-render -- {{mood}} {{genre}} {{seconds}} {{args}}

# The music budgets only a quiet machine can judge (2026-11-15): builds the music tests, waits (up to
# --wait-min N, 60) for no build and no game to be running, runs the ignored `quiet_*` tests (the
# streamed notes' quarter over notes held whole; the timing yardstick still reading its quiet figure,
# which every music budget scales by), and fails if a build arrived during the run.
# Why the suite cannot judge them beside builds: scripts/music-quiet-budgets.js.
# Judge the music budgets that need a quiet machine
music-quiet-budgets *args:
    node scripts/music-quiet-budgets.js {{args}}

# Before a push (operator, 2026-12-20: "Yeah, let's try it and see how things go"): only the checks
# the change touches, against the merge base with origin/main (commits, staged, unstaged and
# untracked files alike). It prints first what it will run and which changed paths triggered each:
# always the doc checks, CI's quick node checks and `just lints`; the relay's warnings ratchet when the
# change can add a warning (the app's own count is GitHub's, on Windows, on every push); the lib tests of the workspace members that changed, or whose sources name a changed data/ file or read
# its folder whole, and every member depending on them (from cargo metadata); validate-data for
# data/, rig-tests for web/ or scripts/ or a data/ file a script reads, the KATs when a file they
# read changed, the Library check
# when a Library document changed. GitHub's Verify runs the full
# suite on every push, so watch it (`just ci`); `just verify` below stays the whole battery, for a
# release. `--plan` prints the plan and runs nothing; `--paths <p>...` plans for given paths.
# scripts/verify-changed.js; docs/ai/builds.md, "Before a push: just verify-changed".
# Run the checks this change touches (before a push), measured against origin/main
verify-changed *args:
    node scripts/verify-changed.js {{args}}

# Full local verification: both feature builds + lib tests + the GUI lints. The release runs it;
# a push needs only `just verify-changed` above (operator, 2026-12-20).
# Mirrors what CI cares about (the relay build is the one CI deploys with).
# just aborts the recipe on the first failing line, so this fails fast.
#
# STATIC ONLY: nothing here boots the app, and nothing here can (CI runs it
# headless with no GPU). Every failure that only appears once the process is
# running - device-limit rejections at startup (v0.782-784), a bind-group panic
# on world entry (v0.1029-1038) - lives past the last line of this recipe.
# `just verify-runtime` is the half that boots. Run both before a renderer push.
#
# The WARNINGS RATCHET (2026-11-01, PRIORITIES TIER 0 item 14): the native check here and the
# relay check in verify-relay-compiles run through scripts/warnings-ratchet.js, which counts our
# crate's rustc warnings (the library, the binary and every test target) and fails when either
# count is over scripts/warnings-budget.json (0 and 0). It also fails, loudly, when anything hides
# warnings (RUSTFLAGS=-Awarnings and the like), so a 0 read through a hidden count never passes:
# this PC's user environment had exactly that until 2026-11-01. docs/ai/builds.md.
#
# Static gate: both feature builds + lib tests + the relay test build + every lint in `just lints`. Boot half: verify-runtime.
verify:
    # The unreferenced-pub-item ratchet first (2026-12-07): it is pure node and takes seconds, but
    # inside `just lints` it ran only after the 40-minute library tests, so a helper a rewrite
    # orphaned failed the verify at the very end (round six of organisation decisions). It runs
    # again inside `just lints`, a second at most.
    node scripts/check-unreferenced.js
    # The doc checks CI's check + lints job runs (2026-12-18): twice in one day a landing passed
    # `just verify` and still turned CI's Verify red on a doc naming a moved or deleted file
    # (8fa8949e9, 1e61cea78), because they ran only in `just preflight`. Pure node, a few seconds.
    node scripts/check-doc-paths.js
    node scripts/check-doc-links.js
    # The headless walk's route from the home's data (CI's "native build + headless sim runs" job):
    # 1e61cea78 replaced the homestead and CI's walk found none of the rooms it walks. The route half
    # is pure node and fails here first; the walk itself needs the exe (`just sim-walk`).
    node scripts/sim-walk-route.js --out target/sim-walk-route.json
    node scripts/warnings-ratchet.js native
    # A time limit (2026-10-03): one library test hung during a combined
    # verify overnight (the run normally takes about 3 minutes once built) and
    # held the night's release for hours. 40 minutes covers a full rebuild;
    # past it the verify FAILS, naming the stall, instead of waiting forever.
    timeout 2400 node scripts/lib-tests.js || { echo "FAILED: the library tests failed or ran past 40 minutes (a hung test: rerun and look for 'has been running for over 60 seconds')"; exit 1; }
    just verify-relay-compiles
    just lints
    just rig-tests
    @echo "-- cross-language KATs: a browser and the relay must encode identically --"
    just vote-kat
    just mod-kat
    just pq-kat
    @echo "OK: verify passed"
    @echo "   (static only - nothing booted the app. For renderer/shader/world changes run: just verify-runtime)"

# The RELAY test target must at least COMPILE. This is not a formality: it had
# not compiled for some time before 2026-09-19 and nobody noticed, because
# `verify` only ever built the NATIVE test target. Twenty errors had piled up -
# test modules reaching for `pollster`, `crate::config` and the renderer's
# `Vertex` without a native gate - so the feature set CI deploys and the live
# server runs had no working test battery at all, and 1,508 tests were dark.
#
# COMPILE ONLY, deliberately, and here is the arithmetic. Running them costs
# about 200 s on top of the 53 s compile (measured 2026-09-19), and it would be
# re-running tests that finished minutes earlier in the same recipe: `native`
# IMPLIES `relay` in Cargo.toml, so every one of these 1,508 tests already ran
# in the library-test line above (scripts/lib-tests.js), over the same code.
# There are ZERO `cfg(feature = "native")` branches anywhere under `src/relay/`,
# so no relay test can take a different path under the two feature sets; what
# the relay build changes is which code EXISTS, and that is a compile question.
#
# So: `verify` pays 53 s for the gate that catches the real failure class, and
# the full run lives in `verify-relay` below for when relay code actually
# changed. If a relay-only behavioural difference ever does appear, move the
# full run up into `verify` and delete this paragraph.
#
# Build the relay test target (~53s): prove the server build's tests still exist.
# One check for the relay feature set (2026-10-24, scripts/build-ab/relay-gate.js): the library,
# the binary and the test modules together. It caught both injected failures the old pair caught
# (a relay test module reaching for native-only code; a relay-only error in the binary) and costs
# 21 s against the pair's 50 s after a touch (82 s against 372 s warm). It replaced `cargo check
# --features relay --no-default-features` followed by `cargo test ... --lib --no-run` in verify.
# Since 2026-11-01 it runs through the warnings ratchet (scripts/warnings-ratchet.js, the same
# check with its warnings counted against scripts/warnings-budget.json), as CI's relay step does.
verify-relay-compiles:
    @echo "-- the relay feature set must build, its tests included (CI deploys it) --"
    node scripts/warnings-ratchet.js relay

# Worth doing after any change under src/relay/, and before a release, since
# this is the binary the VPS runs.
#
# RUN the relay test battery (~200s): the server build's own lib tests, every workspace
# member's (since the crate split's rung 1, 2026-11-01, the core's and the protocol's are
# programs of their own: --workspace runs them too; 3,201 tests on 2026-11-01).
verify-relay:
    node scripts/lib/scratch.js cargo test --workspace --features relay --no-default-features --lib

# The calls' and the device-to-device files' WebRTC against a REAL browser (2026-11-07, after the
# str0m 0.20 -> 0.25 move put a different DTLS stack, dimpl 0.9, under both, and every other test
# was str0m against str0m). A headless Chromium (Chrome, else Edge; HOS_BROWSER names another) on a
# throwaway profile runs the WEBSITE'S own call and file scripts (scripts/browser-webrtc/), and the
# desktop app's own WebrtcManager and FileLink answer, through the relay's own forwarder on
# 127.0.0.1 (src/gui/crossing_tests/webrtc_browser.rs, the judge; scripts/browser-webrtc.js, the browser).
# Four shapes: the browser calls the desktop, the desktop calls the browser (each judged on the
# browser's own getStats, DTLS connected and audio energy rising, and on the desktop decoding sound
# that is not silence), and a file each way (the far end's bytes and BLAKE3). About 30 s once
# built; no game boot, no GPU. Everything listens on 127.0.0.1, the browser is headless and never
# takes focus, its microphone and camera are the browser's fake ones, and every process of it is
# gone at the end. Run it before a release whenever str0m, its DTLS (dimpl and the RustCrypto
# crates under it) or the call or file WebRTC code changed since the last tag (the release skill).
# HOS_BROWSER_WEBRTC_BREAK=fingerprint|forwarder|hash|silence breaks one thing to see it fail.
# docs/ai/builds.md, "The check against a real browser".
#
# Prove the desktop app's calls and files against a real browser (Chromium, headless)
verify-browser-webrtc:
    node scripts/lib-tests.js --crate humanity-engine crossing_tests::webrtc_browser:: --ignored --nocapture --test-threads=1

# The website at the operator's phone size (2026-11-27, docs/design/phone-tester-path.md): each page a
# tester walks (scripts/lib/phone-path.json) in a headless Chromium emulating his OnePlus 9 Pro (412 x
# 915, touch), upright and sideways: what does not fit, what a finger cannot hit (44 x 44), words cut
# off, and a text box the keyboard hides. The pages are served on 127.0.0.1 by the script (no server
# reached); the browser runs on a throwaway profile, never the operator's. Fails when a held page has
# a fault. `--shots <dir>` also writes each page's picture. The native app's twin is
# src/gui/phone_path_tests.rs (in `just test-lib`).
#
# Check every page a tester meets on a phone, on the website
verify-phone-web *args:
    node scripts/phone-web.js {{args}}

# The BOOT half of verification, and the answer to "ten releases panicked on
# world entry while verify stayed green". Boots target/release/HumanityOS.exe in
# a portable probe rig, enters the world through autopilot, and visits three
# vantages picked from real incidents (full-disc Earth, a textured forest
# ground, a low storm sea). FAILS if any vantage cannot be reached or captured,
# or if the run log holds a single PANIC.
#
# Refuses before booting anything when:
#   - target/release/HumanityOS.exe is missing
#   - it was not built from THIS tree's sources: build.rs stamps a fingerprint
#     of every compiled-in source into the exe and scripts/check-fresh-exe.js
#     compares it with the tree (BUG-133: the old date-only check let a build of
#     main pass a feature worktree's check). Edited-after-the-build and
#     built-in-another-checkout both refuse, naming the files that differ.
#   - another verify-runtime probe is already running
#   - the machine never went quiet in --wait-min (see TWO CLOCKS below)
#   - an argument it does not know
#
# A red check against an old or other build on purpose:
#   just verify-runtime --exe v0.1444.0_HumanityOS.exe --allow-other-build "red check: <why>"
# passes the gate loudly and records other_build in the sweep manifest. The
# same flag works on every script that boots the game (BUG-133): probe-sweep,
# verify-screens, verify-live-screen, verify-copresence, photograph-home,
# make-clips (just clips) and boot-timing. Each also checks, after copying the
# exe into its rig, that the copy is byte-identical to what the gate judged,
# and starts the game with HUMANITY_NO_HANDOFF=1 so it cannot hand itself to a
# newer v*_HumanityOS.exe (src/program.rs find_newer_exe).
#
# NOT in `just verify` and never will be: verify runs headless in CI with no
# GPU. This needs the dev machine. Takes ~3 minutes. Run it before pushing
# anything renderer, shader, world or asset shaped. Pass driver args through,
# e.g. `just verify-runtime --exe v0.1069.1_HumanityOS.exe --allow-other-build "<why>"`
# (an archive is another tree's build, so it needs the reason).
#
# `just verify-runtime --operator-config` runs the gate at the operator's LIVE
# graphics settings instead of the rig's (heavier on every axis: render_distance
# 2000 vs 500, tree_model_distance 300 vs 120). Either way the verdict now
# prints WHICH settings it is a verdict about.
#
# TWO CLOCKS (2026-10-21). Before the boot the sweep waits for a quiet machine
# (other games, another rig's machine-wide boot lock, and since 2026-10-23 free
# physical memory rather than the absence of builds) for up to
# --wait-min N (60); if it never comes: "REFUSED: the machine never went quiet
# in N min; nothing was booted", exit 1, which is not a verdict on the build.
# The gate's own --timeout-min N (12) starts when the GAME starts and times
# boot, world entry and the vantages, so a timeout is a real hang. (The clock
# used to start with the recipe: twice on 2026-10-21 it ran out during the
# wait for other agents' builds and printed a false "boot or world-entry hang".)
# --wait-builds waits for builds too (it used to be the default, and --game-only
# turned it off; this gate reads panics and captures, not timings, so it rarely
# wants it). An argument the gate does not know is refused, never ignored.
# While one of the operator's GPU-heavy programs runs
# (scripts/lib/operator-apps.json) the gate does not wait for it: the game boots
# in LOW IMPACT beside it (scripts/lib/rig-needs.js), and its PASS says which
# passes that run did not cover; --full-graphics waits for his program instead
# (the check to run before a release), --low-impact asks for it anyway.
#
# Boot the real binary, enter the world, fail on any panic or missed capture.
[positional-arguments]
verify-runtime *ARGS:
    node scripts/verify-runtime.js "$@"

# The in-world SCREENS gate: boots target/release/HumanityOS.exe in its own
# portable rig (.probe-rig/screens, readable_web written on before boot),
# enters the world, parks in the great room's screens den, and proves with nobody at the
# keyboard that the wall screens are interactive: a click on the inventory
# wall's "Home" header (found by its drawn text) changes the screen, a click
# on the web wall's first link navigates to a new page (our own site only),
# the tasks wall drew a page, and game.log holds no PANIC. Every event goes
# through debug/screen_request.json into the same event API the look ray
# uses. Refuses while ANY HumanityOS.exe is running (one GPU) or the exe is
# stale. Exit 0 pass / 1 refused / 2 failed; evidence (PNG pairs, viewport,
# manifest, log) under .probe-rig/screens/runs/<stamp>/.
#   just verify-screens --dry-verdict <manifest.json>   re-judge without booting
#   node scripts/verify-screens.js --self-test           the verdict on the fixtures (no GPU)
# Boot the real binary, click the wall screens through the dev IPC, judge.
[positional-arguments]
verify-screens *ARGS:
    node scripts/verify-screens.js "$@"

# The `watch:` wall screen, end to end, against a relay this rig starts itself.
# There is no third-party stream this feature can watch (it watches our own
# relay), so the rig publishes one: a local headless relay on a spare port with
# a fresh database, scripts/live-publish.js pushing a moving test pattern, the
# game pointed at THAT relay. Proves the picture moves (two snapshots a second
# apart, against a static screen over the same second), then that a stopped
# stream says so, then that a session with NO SERVER says so and opens no
# socket at all (read out of game.log, not taken on trust). Never touches
# united-humanity.us. Refuses while ANY HumanityOS.exe is running (one GPU) or
# the exe is stale. Exit 0 pass / 1 refused / 2 failed; evidence under
# .probe-rig/live-screen/runs/<stamp>/.
#   just verify-live-screen --dry-verdict <manifest.json>   re-judge without booting
[positional-arguments]
verify-live-screen *ARGS:
    node scripts/verify-live-screen.js "$@"

# Publish a test pattern to a LOCAL relay by hand, to watch a wall screen play
# something while you work on it. Start a relay first, e.g.
#   BIND_ADDRESS=127.0.0.1 HUMANITY_DEV_LOOPBACK_NAMES=1 PORT=3399 DATABASE_PATH=.probe-rig/live-screen/relay/relay.db \
#       target/release/HumanityOS.exe --headless
# (BIND_ADDRESS=127.0.0.1 keeps Windows from raising a firewall prompt for it;
# HUMANITY_DEV_LOOPBACK_NAMES=1 makes it answer to 127.0.0.1, src/relay/audience.rs.)
# then point the app at http://127.0.0.1:3399 and run this. It refuses any
# server that is not loopback unless given --allow-remote.
live-publish *ARGS:
    node scripts/live-publish.js {{ARGS}}

# The std-only file-scanner lints (the loop below is the count): no em dashes, theme
# tokens, theme-editor coverage, tofu glyphs, engine wiring, the page registry,
# page parity, settings persistence, the monolith size ratchet, the focus opt-in
# allowlist, account SQL, and the rig determinism pins (rig_pin_lint, added
# 2026-09-18 after the hi-res capture path was found about to ignore the new
# anim_clock pin). The NAMES DO NOT ALL MATCH `*lint*` - file_size_ratchet and
# theme_editor_coverage are required checks that a `tests/*lint*` glob would
# silently skip, so this list is the authority, not a wildcard.
# scene_format_lint (2026-09-27, the HDR scene target): every scene pipeline is
# built for the scene format, never the display's; see its header.
# schema_alter_order_lint (2026-10-19, BUG-046): nothing in Storage::open names a
# column before the ALTER TABLE that adds it (the v0.675.0 index and the v0.262.2
# seed INSERT, each of which stopped the live relay at startup with every test green).
# bind_group_entry_lint (2026-10-19, the v0.1029-1038 world-entry panic): every
# create_bind_group in src/ gives its layout exactly the layout's bindings, the
# lazily built ones included; a site it cannot read fails rather than passes.
# admin_action_coverage (2026-10-22, docs/design/in-app-ops.md): every /api/admin
# route and every chat command the relay answers is in data/admin/actions.json (the
# registry both apps and an AI read) or named as a member command with its reason.
# reuse_switch_lint (2026-11-13, CLAUDE.md's reuse rule): every reuse-shaped field or static
# (a cache, a memo, a dirty flag, a last_* holding built data) is in
# crates/humanity-core/src/reuse.rs's list of sites or says in a `reuse:` comment why it is not
# a reuse; the sites found unanswered when it was built are its backlog, which only shrinks.
#
# Compiled standalone with rustc so they never link the native bin, which dodges
# the Windows LNK1318 PDB limit (see CLAUDE.md gotcha).
# One bash line so the loop + the CARGO_MANIFEST_DIR env share a shell.
#
# After the loop, one node check (2026-10-19, the PowerShell round trip in
# CLAUDE.md): no tracked file holds a byte-order mark, UTF-16 or Windows-1252
# mojibake. About 1.5 s over the whole tree; see scripts/check-encoding.js.
lints:
    # GitHub's "check + lints" job runs every command of this recipe too (.github/workflows/verify.yml; a check
    # added here is added there, or scripts/tests/verify-workflow.test.js fails).
    # scripts/run-lints.js (2026-10-23): each lint compiled once per content into this checkout's
    # target/lint-cache/ (never a shared /tmp name: on 2026-10-20 two sessions overwrote each other's
    # programs), four compiled and four run at a time, and EVERY lint runs: a red one no longer hides
    # the ones behind it. 32.7 s before, 7.4 s cold and 3.9 s warm after (measured 2026-10-23).
    # DISCOVERY (2026-11-14): --all runs every tests/*.rs, minus scripts/test-discovery.json's
    # excludes (each with its reason). The hand-kept line of names before it was a merge-conflict
    # magnet, and on 2026-10-30 two sessions had each copied it, so 19 lints ran twice. Add a lint
    # by adding its file.
    node scripts/run-lints.js --all
    @node scripts/check-encoding.js --all > /dev/null && echo ">> lint ok: check-encoding --all" || { echo "LINT FAILED: check-encoding --all"; node scripts/check-encoding.js --all; exit 1; }
    # The How-to data (docs/design/how-to.md): every how-to through the checker, every gate seen red
    # on its fixture (tests/fixtures/how_to/broken.json), the index current. A second of node, no compile.
    node scripts/build-how-to.js --check
    # The crate split's ratchet (docs/design/crate-split.md, rung 0): no new wrong-way reference
    # under scripts/crate-layers.json while the rest are being moved (part B's, after rung 0's
    # part A of 2026-10-31). Since rung 1 (2026-11-01) it also reads the cut crates (crates/<name>/src,
    # named by their library name) and holds each member's Cargo.toml to the plan. A second of node.
    node scripts/check-crate-layers.js
    # The crate cards (docs/crates/, 2026-10-31): every crate in scripts/crate-layers.json has a
    # card, no card names a crate the plan does not, and each has its six headings and one generated
    # block. It never compares the generated numbers (every code edit moves them). Under 0.1 s.
    node scripts/crate-cards.js --check
    # The run catalogs' sources (spline routing rung 0, 2026-11-02): every row of data/piping's
    # catalogs names a finding the 2026-11-01 findings documents define (read from their numbered
    # paragraphs), or Ours with a reason. The typed loaders' tests hold the same in validate-data;
    # this is the half CI runs, which runs no lib tests. Under 0.2 s.
    node scripts/check-run-sources.js
    # The Keep It Stupid Simple ratchet (docs/design/kiss-pass.md, 2026-11-29): no NEW pub item that
    # nothing in the code names (rustc never warns about a pub item in a library crate, and every
    # crate of ours is one). Kept ones carry a reason in scripts/unreferenced-keep.json. About a second.
    node scripts/check-unreferenced.js
    # The held-key lint (2026-12-15): every i18n key a Rust literal names exists in en.json, also
    # the ones held in label_key() fns and data arrays, which tests/i18n_lint.rs does not see (it
    # checks only keys passed straight to t()). Under half a second.
    node scripts/check-held-i18n-keys.js
    # BUG numbers (2026-12-20, scripts/bug-numbers.js): main (origin/main as last fetched; the
    # checked-out commit on GitHub) holds no BUG placeholder, and docs/BUGS.md heads no two
    # entries with one number. A placeholder in your own unpushed work is fine: the push numbers it.
    node scripts/bug-numbers.js --check
    # The relay's locks (2026-12-26, scripts/relay-locks.js): no two of them are waited for in two orders.
    # `--show` lists every pair that is held together.
    node scripts/relay-locks.js

# Text garbled by a PowerShell round trip (Get-Content/Set-Content, > or Out-File):
# a byte-order mark a file did not have, UTF-16, or Windows-1252 mojibake ("the em
# dash came back as three characters"). With no arguments it checks your changes
# against HEAD (staged, unstaged, untracked) without a commit; the pre-commit hook
# runs `--staged`; `--all` reads every tracked file; `--fix <file>...` repairs.
#   just check-encoding
#   just check-encoding --fix src/gui/pages/chat.rs
# Refuse (or --fix) text garbled by a PowerShell round trip: byte-order mark, UTF-16, mojibake
check-encoding *ARGS:
    node scripts/check-encoding.js {{ARGS}}

# The RIG's own tests and every other pure-node test: the measuring instruments, the
# web mirrors' checks, the judges the rigs grade with, checked the way the code they
# measure is checked. Nothing booted, no GPU, so it runs inside `just verify`.
#
# DISCOVERY (2026-11-14): it runs EVERY scripts/tests/*.test.js. This was one hand-kept
# line of 174 names (and 195 lines of comments above it) that every agent adding a test
# edited, so parallel merges conflicted on it, and hurried conflict fixes dropped names:
# seven tests whose headers said "in `just rig-tests`" ran nowhere. Add a test by adding
# its file; its own header says what it proves. A test that must NOT run here (it boots
# something) goes in scripts/test-discovery.json with its reason. `node scripts/rig-tests.js
# --list` prints the set. Other --flags pass to node --test (--test-name-pattern=...).
# Every pure-node test, scripts/tests/*.test.js found by discovery (scripts/rig-tests.js)
rig-tests *ARGS:
    node scripts/rig-tests.js {{ARGS}}

# The load test (scripts/load-test.js): a scripted crowd against a throwaway relay of its own on
# 127.0.0.1. It takes no server address, and refuses one. The real runs are on GitHub (4 cores, as
# the live server has): `gh workflow run load-test.yml`, then the table on the run's page; here, one
# small step shows that it works (`just load-test 25 --hold 10`). NOT in `just verify`: it is
# minutes long, eats every core it is given, and answers a question rather than guarding one.
# How many people one server holds at once, and what gives way first (flood-defense.md section 14)
load-test *ARGS:
    node scripts/load-test.js {{ARGS}}

# The scripted second player (scripts/second-player.js) against a REAL relay.
# NOT pure node, so NOT in rig-tests or `just verify` (rig-tests keeps the
# script's no-relay checks: paths, facing, step cap, clock, names). It BOOTS a
# throwaway relay: a COPY of target/release/HumanityOS.exe, run --headless
# (no window, no GPU) from a temp folder on a free port with its own database,
# killed by PID at the end, also on Ctrl+C. Why boot one: whether a scripted
# player is seen walking, chatting and leaving can only be told by a relay.
# Checks the exe with scripts/check-fresh-exe.js first and SKIPS, printing the
# verdict, when the build is older than the source. SECOND_PLAYER_RELAY_EXE=
# <path> tests another build (a relay-only debug build will do). About 20 s.
verify-second-player:
    node --test scripts/tests/second-player-relay.test.js

# A newcomer joins a fresh throwaway relay by the website's chat (a headless Chromium), speaks, erases the account,
# and nothing of them is left in that relay's database. GitHub runs it on every push (verify.yml, native-linux).
# Needs this tree's built program in target/debug or target/release; NEWCOMER_RELAY_EXE=<path> names another. About 1 min.
verify-newcomer-web:
    node --test scripts/tests/newcomer-real-server.test.js

# Proves in the REAL game that a second player is drawn and walks smoothly.
# BOOTS TWO THINGS: a throwaway relay (a COPY of target/release/HumanityOS.exe,
# --headless, temp folder, free port, own database; scripts/lib/throwaway-relay.js)
# and ONE game instance in its own portable probe-rig sandbox (.probe-rig/copresence,
# background, never focused, silent) pointed at that relay by the autopilot. It
# stands the camera on the open floor of its own plot (planned from what the game
# reports, scripts/lib/copresence-stage.js), has scripts/second-player.js walk a
# straight line across the view, records where the game DREW the figure on every
# frame (debug/remote_players_request.json, src/engine/ipc.rs), takes two
# screenshots, and judges it (scripts/lib/copresence-judge.js): seen, never
# backwards, per-frame speed near the walker's by the recorded frame times, no
# jump, on its line, in view, and VISIBLE in both screenshots (its teal body
# counted under its nameplate). Refuses (exit 1) while ANY HumanityOS.exe runs (one
# GPU) or when the exe is older than the source; exit 2 = a check failed; exit 3 =
# CONTAMINATED: nothing failed, but the walk's speed could not be judged because the
# machine was starved (frames over 150 ms, every off-pace frame right after one;
# BUG-161). That is NOT a pass: run it again on a quieter machine. For the length of
# each recording it judges, every cargo, rustc, link and cl on the computer is held
# at BelowNormal priority and put back after (the manifest's builds_held). About a
# minute. Evidence in .probe-rig/copresence/runs/<stamp>/.
#   just verify-copresence --plots    homes on plots (increments 1b and 2 of
#     docs/design/ship-homes-and-logistics.md): runs, walker first then game
#     first, each with its own relay and boot. At home: the two plot ids differ by
#     the join order, the game's camera is inside the plot it should hold after
#     joining, every position the game drew for the walker is inside the
#     walker's plot, and one forward leg of the walk is smooth. Then the two MEET
#     in the shared place both homes reach soonest, the town square today (meet_*
#     checks): the game reports its door points and walks there from its door, and
#     the walker walks out of its home through its own corridor to the place and
#     across the game's view; the view, the smoothness and both screenshots (its
#     teal body counted) are judged there. The game then tries a jump nobody could
#     make (jump_*) and looks at the crew at work in the Commons (crew_*). Then it steps out of the shared world and back,
#     moved over 100 m from its door while out: it must stand where the relay
#     respawns it, and its next move must reach the walker; Respawn and the build
#     editor the same way. Last the game boots a SECOND time against the same
#     relay: it must build its home on the plot it held before joining (reboot_*).
#     A third run, the GUEST (guest_*): scripted players take every home plot and the
#     game comes in after them; its home is put away with none of its things on a plot,
#     it stands in the Commons and respawns in General Services, B opens no editor and says why,
#     stepping out brings the home back on the default plot, and a dropped
#     connection that comes back inside the relay's grace stands it off the plot
#     its home came back on. --order walker-first|game-first|guest runs one, both
#     the first two, all (the default) all three. game-first comes into the world
#     the way a returning player does: connected and identified on the title screen
#     first, then the menu's Enter World pressed (the join gate then runs before
#     the world has loaded); walker-first by the autopilot. --entry
#     menu|autopilot picks one for every order. The walks on the ring are longer than
#     the seed ship's were (3 minutes an order there): each order gives up after 30.
#   just verify-copresence --dry-verdict <manifest.json>   re-judge without booting
[positional-arguments]
verify-copresence *ARGS:
    node scripts/verify-copresence.js "$@"

# Proves in the REAL game that building in the shared world keeps the rules of ship homes
# increment 5, "building only on your own plot" (docs/design/ship-homes-increment-5-plan.md,
# section 5): `verify-copresence --build`. BOOTS TWO THINGS, like verify-copresence: a throwaway
# relay (loopback only, its own database, its admin the rig's rank holder through ADMIN_KEYS) and
# ONE game in the .probe-rig/copresence sandbox (background, never focused, silent), plus two
# scripted builders (scripts/second-player.js --path still). The plain builder holds p1, the game
# p2, the rank holder p3. Judged (scripts/lib/shared-build-judge.js): the builder's pieces drawn in
# the game in time, where built, as scaffolds finishing on the relay's clock and never in its save;
# the game's own piece spent once and seen by the builder; each one's build inside the other's
# plot refused (by the relay for the builder, at the game's own crosshair for the game); only the
# plot's holder takes its pieces down, the planks coming back once; the Commons built only with
# the rank, the rank holder's wall drawn and counted in a picture; ship editing off while joined
# and back offline, the same pieces returning by the same ids. Refuses (exit 1) while ANY
# HumanityOS.exe runs (one GPU) or when the exe is older than the source; exit 2 = a check failed.
# Needs a build with increment 5's Wave 2 (the relay's game_build and the game's `place`,
# `take_down` and `stock` verbs and `shared` recorder rows). Evidence in
# .probe-rig/copresence/runs/<stamp>-build/.
#   just verify-shared-build --dry-verdict <manifest.json>   re-judge without booting
[positional-arguments]
verify-shared-build *ARGS:
    node scripts/verify-copresence.js --build "$@"

# Proves in the REAL game that a player who chooses a Cabin on a server starts there fresh, eats at
# the mess hall and finds their own home untouched (ship homes increment 6, "the starts as data, the
# Cabin, the mess hall", docs/design/ship-homes-increment-6-plan.md section 6): `verify-copresence
# --starts`. BOOTS TWO THINGS, like verify-shared-build: a throwaway relay (loopback only, its own
# database, the tree's data/ mirrored) and ONE game in the .probe-rig/copresence sandbox
# (background, never focused, silent), paired with its own home so it boots there alone and keeping
# its progress between worlds, plus one scripted walker, TestBotCabin (scripts/second-player.js
# --start cabin). Judged (scripts/lib/starts-judge.js) against the tree's own data (the Cabin's kit
# and opening from data/homes/starts.ron, the plots from the ship file, the serving counter from
# data/machines/ship.ron): the game's own home stocked (OFFLINE_MARK); the walker given the first
# cabin and told what is free; the game choosing a Cabin on the server and arriving fresh (the
# Cabin's kit only, no skills, a new character's credits, the Cabin's opening) with the same look,
# in its cabin on the next cabin plot; walking through the doors to the mess hall's counter, never
# corrected; a meal on the fleet ledger, a second refused for now, its bottles filled, the walker
# eating too; the opening following; home again to OFFLINE_MARK with the server's save kept on disk;
# back on the server to its cabin. Refuses (exit 1) while ANY HumanityOS.exe runs (one GPU: check
# `tasklist | grep -i humanityos` first) or when the exe is older than the source; exit 2 = a check
# failed. Needs a build with increment 6's Wave 2 (the probe's `home_session` block and the
# `choose_start`, `pairing`, `meal` and `water` verbs). Evidence in
# .probe-rig/copresence/runs/<stamp>-starts/.
#   just verify-starts --dry-verdict <manifest.json>   re-judge without booting
[positional-arguments]
verify-starts *ARGS:
    node scripts/verify-copresence.js --starts "$@"

# Proves in the REAL game that household permits work end to end (ship homes increment 5b, "the
# household page, and walking into a permitted plot", docs/design/ship-homes-increment-5b-plan.md
# section 6, with its section 8 amendments: a permit can be taken back): `verify-copresence
# --household`. BOOTS TWO THINGS, like verify-shared-build: a throwaway relay (loopback only, its own
# database) and ONE game in the .probe-rig/copresence sandbox (background, never focused, silent),
# plus one scripted friend, Ada (scripts/second-player.js --path still). Ada holds p1 with a wall on
# it, the game p2. Judged (scripts/lib/household-judge.js): they become friends through a contact
# request the game accepts; before any permit the game cannot walk into her corridor; the game
# gives her a permit by clicking its Household card, she builds on its plot with it and takes down
# only her own; Renew gives her a second and takes the first back; she gives the game one, the relay
# checks it within 2 s, and the game walks into her home, never corrected, lit, sees her wall in a
# picture, builds there and takes down only its own; Take back on the card makes her next build with
# that permit refused permit_withdrawn; no relay permit-check line names anyone. Refuses (exit 1)
# while ANY HumanityOS.exe runs (one GPU: check `tasklist | grep -i humanityos` first) or when the
# exe is older than the source; exit 2 = a check failed. Needs a build with ship homes 5b Wave 2
# (the probe's `household` block, the showcase `page` and `accept_request` verbs, and the Household
# card). Evidence in .probe-rig/copresence/runs/<stamp>-household/.
#   just verify-household --dry-verdict <manifest.json>   re-judge without booting
[positional-arguments]
verify-household *ARGS:
    node scripts/verify-copresence.js --household "$@"

# Proves in the REAL game that a home lets a visitor in exactly as long as its person says so
# (docs/design/who-may-come-in.md). BOOTS ONE game and a throwaway relay with one scripted neighbour: her garden
# is open and her house shut, she opens her home to everybody and the game walks into her house, she shuts it and the game is on the
# street a minute later. About 6 minutes. Exit 1 = refused (a game is already running, or the exe is older than
# the source); exit 2 = a check failed. Evidence, with a picture of the sign at her gate and one of the room, in
# .probe-rig/copresence/runs/<stamp>-open-house/.
#   just verify-open-house --dry-verdict <manifest.json>   re-judge without booting
[positional-arguments]
verify-open-house *ARGS:
    node scripts/verify-copresence.js --open-house "$@"

# Proves in the REAL game that falls hurt the player the way crates/humanity-systems/src/falls.rs and
# data/medical/falls.ron say (2026-10-20). BOOTS ONE game in its own portable sandbox
# (.probe-rig/falls: background, never focused, silent, no server), enters the world by the dev
# autopilot (the rig's own home, aboard the homestead) and walks the player up stairs-1 and off
# its 3 m top by holding forward (the showcase `hold` verb, the controller's own action path):
# in Forgiving a landing reaches the body and does nothing (7.67 m/s read at 70%, under the first
# harm), in Realistic it leaves a Sprained Ankle and takes 9.7 health on the frame it lands. Then
# it climbs ladder-1 by holding Space, lets go at the top (the body must hold on) and steps back
# off: a Broken Ankle and 11.5 health. Then it PLACES the player 3 m up beside the stairs: that
# drop must reach no body at all. And world entry must hand the body no landing. Judged by
# scripts/lib/falls-judge.js against the tree's falls.ron, read by its own code (proven red on a
# build with lib.rs's landing hand-off taken out: tests/fixtures/falls/). Refuses (exit 1) while
# ANY HumanityOS runs (one GPU: check `tasklist | grep -i humanityos` first) or when the exe is
# older than the source; exit 2 = a check failed. About two minutes after boot.
# Evidence in .probe-rig/falls/runs/<stamp>/.
#   just verify-falls --dry-verdict <manifest.json>   re-judge without booting
[positional-arguments]
verify-falls *ARGS:
    node scripts/verify-falls.js "$@"

# Proves in the REAL game that the homestead's upper floor works (ship homes increment 7,
# 2026-10-21; docs/design/ship-homes-increment-7-plan.md "Rig (V)", the layout in
# tests/fixtures/homes/two_storey_homestead.ron). BOOTS ONE game in its own portable sandbox
# (.probe-rig/storeys: background, never focused, silent, no server), enters the world by the dev
# autopilot (the rig's own home, the homestead) and walks it on the held movement keys: in at the
# front door, down the hall and up stairs-1 (the floor stood on reaches 3.0, the HUD names the upper
# hall, no landing reaches the body), into the upstairs bedroom (the HUD names it); a wall upstairs
# stops the body upstairs and not on the ground floor under it; a jump under the slab stops under
# its underside; the guard over the stairwell holds; elevator-1 rides up on Space and down on Shift
# and comes when called from the upper landing, whose door holds the body while the car is away;
# ladder-1 climbs through its hatch onto the upper floor and its gate holds a walker. Three
# screenshots kept with the run (the upper hall, the bedroom, the ground hall up the stair): LOOK at
# them. Judged by scripts/lib/storeys-judge.js against the tree's data (proven red on a homestead
# with its floor slabs taken out, through --data: tests/fixtures/storeys/). Waits while another
# HumanityOS runs (one GPU; --no-wait to refuse instead); refuses (exit 1) when the exe is older than
# the source or the layout moved what the route walks; exit 2 = a check failed. About four minutes
# after boot. Evidence in .probe-rig/storeys/runs/<stamp>/.
#   just verify-storeys --dry-verdict <manifest.json>   re-judge without booting
#   just verify-storeys --data <copy of data/>          the game reads that data; the judge, the tree's
[positional-arguments]
verify-storeys *ARGS:
    node scripts/verify-storeys.js "$@"

# Proves in the REAL game that respawners are places (docs/design/game-setting-and-intro.md rung
# 2, 2026-11-21): one probe-sweep boot over tests/visual/respawn-vantages.json, then
# scripts/lib/respawn-judge.js. A rig dies through the showcase `die` verb, wakes through
# `respawn` ("home", "general-services-1") and is judged where it stands against the tree's data:
# waking at home stands it UPSTAIRS in the bedroom at the pod, waking at General Services on the
# ship's deck inside it. Two pictures to LOOK at: the bedroom's pod and the death screen's list of
# where to wake. Exit 1 = refused before booting; 2 = a check failed. Evidence in
# .probe-rig/respawn/runs/<stamp>/.
#   just verify-respawn --dry-verdict <manifest.json>   re-judge without booting
[positional-arguments]
verify-respawn *ARGS:
    node scripts/verify-respawn.js "$@"

# What somebody brand new meets on a server whose homes are closed, as a server ships (2026-12-27): the
# real game as a new identity beside a few scripted people on a throwaway relay. A guest, told why, apart
# from everybody, told nothing of a home they do not have, with first steps they can do. Evidence in
# .probe-rig/newcomers/runs/<stamp>/.
#   just verify-newcomers --dry-verdict <manifest.json>   re-judge without booting
[positional-arguments]
verify-newcomers *ARGS:
    node scripts/verify-newcomers.js "$@"

# Proves in the REAL programs the base service's tray and what closing the game does (base service
# piece 1e, 2026-12-15; docs/design/base-service.md, docs/design/notifications.md "The tray"). TWO
# PLAIN LAUNCHES, one after the other, in their own portable sandbox (.probe-rig/tray: background,
# never focused, silent, no server, with HUMANITY_TRAY=1 and never HUMANITY_NOTICE_CLICKS), each a
# base service and a game. Launch 1, running in the background on: the tray's menu, Mute everything
# and Unmute from it; world entry; the game's close button ends the game saved and the base service
# stays; the tray's Play starts the game again; the game ended outright twice (a crash, by its own
# process id): the base service stays and offers Start again and the crash log, then also the
# simplest settings and Report this crash (the window that says why), and Start with the simplest settings
# starts it with --simplest; the tray's Quit ends both, saved. Launch 2, running in
# the background off: `taskkill` without /F closes the game by itself, saved, and the base service
# ends with it. Judged by scripts/lib/tray-judge.js (scripts/tests/tray-judge.test.js breaks each
# link). Waits while another HumanityOS runs (one GPU; --no-wait refuses); exit 1 refused, 2 a link
# broke. Evidence in .probe-rig/tray/runs/<stamp>/.
#   just verify-tray --dry-verdict <manifest.json>   re-judge without booting
[positional-arguments]
verify-tray *ARGS:
    node scripts/verify-tray.js "$@"

# Starts the REAL program in an empty folder, on its own and as the base service whose tray's Play starts the
# game, and beside itself with its data in the person's own folder, and requires that every data file was read,
# that both logs say they work beside the data folder, and that the person's choices are as they were (BUG-725,
# 2026-12-23; src/start_folder.rs). Every other rig starts the game in its own folder, where its data is.
# Sandboxes outside the checkout, about 2 minutes; judged by
# scripts/lib/start-folder-judge.js; evidence in .probe-rig/start-folder/<stamp>/. After a change to how the
# program starts, finds its data folder or restarts.
#   just verify-start-folder --dry-verdict <manifest.json>   re-judge without booting
[positional-arguments]
verify-start-folder *ARGS:
    node scripts/verify-start-folder.js "$@"

# What the program costs the computer at the Title screen, hidden in the tray, in the world and hidden
# from the world: RAM, processor, video memory (base-service prep D, docs/design/base-service.md:
# the before of the split's before-and-after). One background boot; a timing rig, so it waits for
# the operator's heavy programs to close.
measure-footprint *ARGS:
    node scripts/measure-footprint.js "$@"

# Proves on this PC what the phone app's start does (Android rung A1, 2026-11-20;
# docs/design/platforms.md): a phone starts PAGES-ONLY (none of the 3D world's pipelines, the cloud
# bake or the star sky: engine/renderer_slot.rs) and draws a frame only when something changed
# (engine/redraw.rs), and that a desktop starts pages-first too (engine/world_prep.rs, 2026-11-20).
# BOOTS SIX games, one after the other, in their own portable sandbox (.probe-rig/phone-start:
# background, never focused, silent, no server): a plain desktop start (the world prepared on Play,
# then Play), the world prepared in the background (HUMANITY_WORLD_PREP=background), Play during that
# preparation, the old order (HUMANITY_PAGES_FIRST=0), the phone preview (HUMANITY_PHONE_PREVIEW=1:
# pages visited, then idle) and the preview drawing every frame (HUMANITY_REDRAW_ALWAYS=1, the
# before). wgpu's own count of the pipelines it holds, any stray reach for the world, the frame's
# share of the world's preparation against its 2 ms budget, the page frames while it ran, the idle
# frames, the start times. Judged by scripts/lib/phone-start-judge.js
# (scripts/tests/phone-start-judge.test.js breaks each rule). A timing rig: waits while another
# HumanityOS or one of the operator's GPU-heavy programs runs; exit 1 refused, 2 a check failed.
#   just verify-phone-start --dry-verdict <manifest.json>   re-judge without booting
# Boot the phone preview pages-only: pipelines counted, idle frames, start times
[positional-arguments]
verify-phone-start *ARGS:
    node scripts/verify-phone-start.js "$@"

# The dev MCP end to end (2026-10-22, docs/ai/mcp.md): starts scripts/mcp-server.js on stdio as
# Claude Code does, then game_status, game_screenshot (printing the PNG's path) and
# game_player_state through it. --boot boots a game first through game_boot (the rigs' launcher:
# waits its turn, background, no focus; minutes), --close closes it after. Exit 0 every call
# answered, 1 refused (no game and no --boot), 2 a call failed.
# The dev MCP end to end: bridge, screenshot, player state (--boot --close for the whole trip)
[positional-arguments]
mcp-smoke *ARGS:
    node scripts/mcp-smoke.js "$@"

# Render every native UI snapshot (97 on 2026-10-12) to PNGs in tests/snapshots/ for review.
# NEEDS A GPU: without an adapter every page is SKIPPED with a printed note and the
# run still exits 0, so a green line here is not evidence that anything rendered -
# read the output. Open the PNGs after. For ONE page use `just snapshot <name>`.
snapshots:
    node scripts/lib-tests.js snapshot_ --ignored --test-threads=1 --nocapture
    @echo "UI snapshots written to tests/snapshots/, open them to review."

# Render ONE named page to tests/snapshots/<name>.png. Names are the test suffix in
# src/gui/ui_snapshots.rs; `just snapshot <a bad name>` prints all of them (the count drifts,
# so trust that list over any number written here).
# A page missing from that list has no snapshot test yet - docs/PAGES.md is the full
# page registry.
#
# The name is checked BEFORE cargo runs, because cargo exits 0 when a test filter
# matches nothing and this recipe used to follow that with an unconditional
# `echo "Wrote ..."`. A typo reported success and rendered nothing.
#
# One at a time (--test-threads=1, as `just snapshots` does): the name is a prefix, so
# `just snapshot settings_ai` also renders settings_ai_installed and settings_ai_low_memory,
# and run side by side their shared settings (the test's AI folder, the pretend free memory)
# leaked into each other's pictures (2026-11-11: settings_ai.png showed Granite installed).
#
# In another language: set HUMANITY_SNAPSHOT_LANG to its code (zh) first; the picture is then
# tests/snapshots/<name>.zh.png (2026-12-21).
snapshot name:
    @node scripts/snapshot-name.js {{name}}
    node scripts/lib-tests.js snapshot_{{name}} --ignored --test-threads=1 --nocapture
    @echo "Wrote tests/snapshots/{{name}}.png (a GPU-less run SKIPS and still exits 0 - check the lines above)"

# Pre-push checklist: the recurring CI gotchas in one shot (untracked source
# files that fail a fresh checkout, broken doc links) plus full verify.
preflight:
    @echo ">> untracked source files (would fail CI on a fresh checkout; empty = good):"; git ls-files --others --exclude-standard -- '*.rs' '*.ron' '*.csv'
    node scripts/check-doc-links.js
    node scripts/curriculum-status.js
    node scripts/check-locale-species.js
    node scripts/check-locale-phenology.js
    node scripts/check-library-dashes.js
    node scripts/check-library-fresh.js
    node scripts/gen-every-page.js --check
    node scripts/check-doc-paths.js
    # BUG-431 (2026-12-17): no path a release ever carried as a file is a folder now, nor the reverse
    # (a device could never move such a release in). `just tag` runs it too.
    node scripts/check-path-kinds.js
    node --test scripts/tests/help-topics.test.js
    node scripts/gen-map-pack-catalog.js --check
    node scripts/gen-third-party-notices.js --check
    node scripts/check-library-render.js
    node scripts/check-library-counts.js
    node scripts/check-schema-paths.js
    node scripts/check-ai-catalog.js
    node scripts/check-library-quotes.js
    node scripts/check-web-sites.js
    node scripts/verify-screens.js --self-test
    just verify
    @echo "OK: preflight passed, safe to push"

# Regenerate the readable locale guide for every place in data/locales/ from its
# own data files, then rebuild the Library to ship it. The data drives the
# simulation AND the document, so the two cannot disagree. Re-run after editing
# anything under data/locales/; never edit the generated markdown.
locale-docs:
    node scripts/build-locale-doc.js
    node scripts/build-library.js

# Refuse a shipped Library copy that no longer matches its source. data/library/
# is GENERATED from docs/, so editing a source without rebuilding ships the old
# text while everything still looks right. CLAUDE.md records that this drifted
# silently for months once; this is the check it says did not exist.
check-library-fresh:
    node scripts/check-library-fresh.js

# Rewrite THIRD-PARTY-NOTICES.txt (2026-11-20): the copyright and licence notices of every package
# the programs link, from Cargo.lock and the local cargo registry (no download), shipped beside the
# program and shown in Settings > Credits. Run it after any Cargo.lock change; the freshness test
# (scripts/tests/third-party-notices-fresh.test.js) fails until you do. `--report` lists licences.
notices *ARGS:
    node scripts/gen-third-party-notices.js {{ARGS}}
# Run the REAL web Library reader over the REAL shipped documents and look at
# what comes out. Every other Library gate reads the source; none of them had
# ever looked at the rendered page, which is this repo s dominant defect class.
# First run found two: an underscore inside a word opened emphasis, so
# what_soil_is.md, silverdale_wa and a set of cited source URLs lost their
# underscores and went italic (82 spans, 23 documents, and the NATIVE reader
# showed every one correctly, so only opening both clients side by side would
# have found it); and one table never rendered because it sat indented inside
# a checklist item, leaving its separator row on the page as raw pipes.
check-library-render:
    node scripts/check-library-render.js --verbose
# Refuse a shipped document that states a count of locale records the data no
# longer supports. A guide that teaches from a dataset quotes its shape, and
# every one of those sentences was true the day it was written; then three sea
# star records landed and five of them were false across three documents, with
# nothing breaking. It was caught by a writer who happened to re-derive the
# numbers for a different guide, which is luck rather than a process. The
# counts are good teaching and should stay, so this keeps them true instead.
check-library-counts:
    node scripts/check-library-counts.js
# Refuse a schema that names a source path which does not exist. schemas/ is
# what somebody reads to learn what a data row IS, and sixteen of the thirty
# files still pointed at native/src or server/src, neither of which has existed
# since the unified-binary merge. CLAUDE.md carries a standing warning that an
# agent reading a stale path writes its edits to a dead location. Pass --docs
# to also REPORT on docs/ (never fails there: a resolved bug report naming where
# the code used to live is correct history, not rot).
check-schema-paths:
    node scripts/check-schema-paths.js --docs
# Refuse a verbatim quotation from a source the registry marks use: facts. The
# operator rule is that only public domain ships in the bundle (since 2026-11-14 share-alike text may
# also be copied, credited, into the Library, use: library), and the registry
# says per source which half it is in. Three guides broke this in one day and a
# fourth had 24 such quotations, none of them carelessly: the licence question is
# invisible at the moment of writing unless you go and look. Put
# <!-- quote-ok: reason --> on the line before a quotation that is genuinely
# legitimate, such as reproducing a copyright notice in order to attribute it.
check-library-quotes:
    node scripts/check-library-quotes.js --verbose
    node --test scripts/tests/check-library-quotes.test.js
# Refuse a websites database (data/web/sites.json) that claims an embed
# decision without recording who made it, when and on what clause, or an
# affiliate tag without its disclosure. Also shape-checks readability.json.
check-web-sites:
    node scripts/check-web-sites.js
# Refuse an em or en dash in any document the Library ships. The house rule says
# no em dashes anywhere including docs, and the only thing enforcing it scanned
# src/gui/, so eight shipped documents had drifted, the Humanity Accord among
# them. A document marked "verbatim" in the catalogue is exempt, because the US
# Constitution's dashes are the 1787 parchment's and not ours to tidy.
check-dashes:
    node scripts/check-library-dashes.js
# Validate every locale's species.json: the shape, and the rule that matters,
# which is that anything edible or toxic must name what it is confused with and
# say how to tell them apart. An empty lookalike list was the single most common
# finding when the Silverdale plant records were put to an adversarial verifier,
# and confusion is how foraging kills people, not ignorance.
# Validate every locale phenology calendar, and keep its confidence labels
# honest: a measured or published_range event must carry a real source, because
# those grades assert somebody measured or published it. local_consensus need
# not, that grade says nobody published a date, but it must still point at the
# record its timing comes from. Also reports the ratio the per-event labels
# hide: how many biological events are actually measured.
check-phenology:
    node scripts/check-locale-phenology.js
check-species:
    node scripts/check-locale-species.js
# Check that every citation in data/sources/registry.json still resolves.
# Talks to the network, so it is NOT in verify or preflight, both of which must
# work offline. Catches the failure a status check misses: a link that answers
# 200 with the publisher's homepage instead of the document, which is how the
# retired DOE Energy Saver pages sat in the registry looking healthy.
check-sources *args:
    node scripts/check-source-urls.js {{args}}
# How complete the teaching is, and the gate that keeps the claim honest.
# Every skill, document, prerequisite and source the syllabus names must
# resolve, and a topic marked teaching-grade must not rest on a citation that
# names nobody. Flags: --gaps (every unwritten topic), --hazard (what can kill
# if taught wrong), --sources (the citation registry, grouped by licence).
curriculum *args:
    node scripts/curriculum-status.js {{args}}

# Build relay-only (headless server, no GPU)
build-relay:
    cargo build --release --features relay --no-default-features

# Run relay locally for development, on THIS computer only (BIND_ADDRESS=127.0.0.1):
# a dev relay listening on every interface raises a Windows Firewall prompt for
# each new exe path (docs/INCIDENT-PLAYBOOK.md, 2026-10-03). To try it from a
# phone on your Wi-Fi, run the cargo line by hand with BIND_ADDRESS=0.0.0.0.
# HUMANITY_DEV_LOOPBACK_NAMES=1: it answers to 127.0.0.1:3210 (src/relay/audience.rs).
# PUBLIC_HOSTS: and to the website preview in front of it (scripts/preview-server.js 8099 --api ...).
run-relay:
    BIND_ADDRESS=127.0.0.1 HUMANITY_DEV_LOOPBACK_NAMES=1 PUBLIC_HOSTS=127.0.0.1:8099,localhost:8099 cargo run --features relay --no-default-features -- --headless

# cargo fmt is BANNED in this repo (Incident v0.390): it reformats ~240 files and
# moves inline `// theme-exempt` markers onto their own line, silently breaking
# theme_token_lint. Match surrounding style by hand. This recipe is a hard stop so
# `just fmt` can never trigger the incident by reflex.
fmt:
    @echo "cargo fmt is BANNED here -- reformats ~240 files, moves inline // theme-exempt markers, breaks theme_token_lint (Incident v0.390). Match style by hand. See CLAUDE.md."
    @exit 1

# Run clippy linter
clippy:
    cargo clippy --workspace --features native -- -D warnings

# ══════════════════════════════════════════════════════════════════════════════
# GAME — native desktop client (Rust/wgpu/egui)
# ══════════════════════════════════════════════════════════════════════════════

# Put the current work in the OPERATOR HANDS: compile, archive, and refresh the
# stable HumanityOS.exe that his taskbar shortcut points at.
#
# Run this after any Rust change he should be able to test. The archive is named
# for the version in Cargo.toml, the last release's, and a second build at the same
# version replaces that copy; nothing here moves the version (see VERSION above).
# Until 2026-12-15 a twin of this recipe, build-game, bumped the patch version first,
# which stranded the tree ahead of GitHub on every build.
#
# Five releases shipped without this step in September 2026. The code was
# right, the tags were right, and the operator spent two days testing a build
# from before all of it.
#
# On Windows the taskbar copy is in two parts, as everybody's program is (docs/design/updater.md): archive-build.js links
# them from this build, about a minute more. The versioned archive stays the plain program, as the rigs' is.
#
# Build + archive + refresh the taskbar exe
deliver:
    cargo build --features native --release
    @node scripts/archive-build.js
    @node scripts/check-delivery.js

# For the Windows PC once development runs on the Linux laptop (docs/ai/linux-dev-box.md,
# 2026-12-09): fast-forward this checkout, then archive a release's own build for this computer (the
# newest release, or the tag given), downloaded from GitHub over plain HTTPS (no sign-in, since
# 2026-12-15). The tag's Build Desktop workflow uploads HumanityOS-windows-x64.exe; this puts it where
# the launch recipe and the taskbar shortcut look. A checkout that cannot fast-forward is left alone.
# The PC's hourly task does this by itself once installed: just install-release-pickup.
#
# Deliver a release's own build with no compile (fast-forward, download, archive)
deliver-release tag="":
    @node scripts/archive-build.js --from-release {{tag}}

# The one question `just brief`, CI and the release tag all fail to ask.
#
# Is the exe the operator launches actually the work we just did?
check-delivery:
    @node scripts/check-delivery.js

# Build and launch the game. HUMANITY_TAKE_FOCUS is the operator's explicit
# focus opt-in (v0.1081): script-launched instances now open in the background
# BY DEFAULT (focus requires proof of a human launch -- see
# src/engine/launch_focus.rs), and these two recipes are the operator's own
# interactive launches, so they carry the proof. Agents must NEVER use
# play/launch; they get launch-bg / probe-sweep.
play: deliver
    HUMANITY_TAKE_FOCUS=1 node scripts/archive-build.js --launch-only

# Launch latest build without rebuilding (operator's interactive launch)
launch:
    HUMANITY_TAKE_FOCUS=1 node scripts/archive-build.js --launch-only

# Launch the FRESHLY BUILT exe without stealing focus: the window opens behind
# whatever you are doing and never grabs the cursor.
#
# Boots target/release/ DIRECTLY and deliberately. It must not go through
# archive-build.js --launch-only, which boots the operator's copy in the
# repo root instead: that is the last `just deliver`, which is older
# than the build you just made. An agent verifying a renderer change against a
# binary that predates the change sees no panic and reports success, which is
# exactly the v0.782-784 / v0.1029-1038 failure class. Found by a doc-truth audit
# on 2026-07-30, hours after this recipe was written with that bug in it.
#
# NOTE this is still only a MENU boot. World entry is the real bar, and the
# in-place exe refuses autopilot when a real identity exists, so it cannot reach
# the world unattended. For anything renderer-shaped use `just verify-runtime`
# (or `just probe-sweep` for a full tour), which builds a portable sandbox,
# enters the world, and sets HUMANITY_NO_FOCUS for you.
#
# The staleness guard is now mechanical (scripts/check-fresh-exe.js) instead of
# a comment asking you to remember: it refuses when the exe is missing or was not
# built from this tree's compiled-in sources (its source stamp, BUG-133).
#
# Its data folder is a sandbox, target/dev-data (2026-12-01, after BUG-443): an agent's boot never
# reads or writes the operator's own settings or identity (scripts/tests/launcher-sandbox.test.js).
# HUMANITY_DEV_IPC=1 (2026-12-12, BUG-524): with that sandbox, it lets the game run the request files
# dropped in this folder's debug/ (a person's own game ignores them: src/engine/ipc_gate.rs).
#
# It closes by itself when the operator opens a game of their own (scripts/lib/give-way.js).
#
# Launch the freshly built exe behind your work, no focus steal, menu only.
launch-bg:
    @node scripts/check-fresh-exe.js --quiet
    @node scripts/dxc-beside-exe.js
    HUMANITY_DATA_DIR="{{justfile_directory()}}/target/dev-data" HUMANITY_DEV_IPC=1 HUMANITY_NO_FOCUS=1 HUMANITY_NO_HANDOFF=1 node scripts/lib/give-way.js --run ./target/release/{{game_exe}} --play

# Game days of the homestead's systems stepped in seconds, with no window, no GPU and no
# listener (the headless sim runner, docs/design/headless-sim-runner.md): `just sim-soak` (7
# days at the safe step), `just sim-soak --days 30`, `--step 600 --force`, `--report FILE` for
# the JSON. The release exe, checked fresh first. `just sim-ladder` measures which systems hold
# at which step and the safe step (data/sim/step_tolerances.ron records it). The Dev page's
# Simulation section runs the same soak from inside the app.
sim-soak *args:
    @node scripts/check-fresh-exe.js --quiet
    HUMANITY_DATA_DIR="{{justfile_directory()}}/target/dev-data" ./target/release/{{game_exe}} --sim soak {{args}}

sim-ladder *args:
    @node scripts/check-fresh-exe.js --quiet
    HUMANITY_DATA_DIR="{{justfile_directory()}}/target/dev-data" ./target/release/{{game_exe}} --sim ladder {{args}}

# The homestead entered and walked with no window and no GPU (the headless sim runner, increment 4):
# the cell homestead's route (scripts/sim-walk-route.js writes it, scripts/lib/cell-walk.js), reported leg by
# leg: where the body went, the floors, the rooms, the walls met. --without-wall X,Z is the red run.
sim-walk *args:
    @node scripts/check-fresh-exe.js --quiet
    @node scripts/sim-walk-route.js --out target/sim-walk-route.json
    HUMANITY_DATA_DIR="{{justfile_directory()}}/target/dev-data" ./target/release/{{game_exe}} --sim walk --route target/sim-walk-route.json {{args}}

# Check game code for errors (fast, no binary)
check-game:
    cargo check --features native

# Bundle web files (for deploy pipeline)
bundle-web:
    node scripts/bundle-web.js

# ══════════════════════════════════════════════════════════════════════════════
# RELEASE SIGNING — supply-chain root of trust (audit 2026-06-12 CRITICAL fix)
# ══════════════════════════════════════════════════════════════════════════════
# The updater + the local exe-launcher refuse to run a build unless it carries a
# valid HYBRID signature (Ed25519 + Dilithium3, both must verify) from the
# operator's dedicated signing key. The PRIVATE key lives ONLY here, encrypted —
# never in CI (the whole point is to survive a GitHub/CI compromise).
# Full procedure: docs/release-signing.md

# ONE-TIME, the operator's: the phone app's APK signing key (Android rung A2, android/README.md).
# Makes it, sets it on the repository as two secrets for .github/workflows/build-android.yml, and
# keeps a passphrase-encrypted backup outside the repo (%APPDATA%\HumanityOS-release-keys\android).
# Refuses if one exists: a second key would stop every installed copy from updating.
android-signing-key:
    bash scripts/android-signing-key.sh

# ONE-TIME: generate the hybrid signing keypair. Set HUMANITY_SIGNING_PASSPHRASE
# (>= 12 chars) first. Writes the PUBLIC keys to data/release/signing_pubkeys.json
# (COMMIT it — it compiles into every build) and the encrypted PRIVATE vault to
# release-signing-key.enc (gitignored — BACK IT UP encrypted + offline). Then
# commit the pubkeys and ship a release so the updater begins enforcing.
gen-release-key:
    @test -n "$HUMANITY_SIGNING_PASSPHRASE" || (echo "✗ Set HUMANITY_SIGNING_PASSPHRASE first (>= 12 chars)"; exit 1)
    @test -f target/release/HumanityOS.exe || cargo build --release --features native
    ./target/release/HumanityOS.exe --gen-release-key data/release/signing_pubkeys.json release-signing-key.enc
    @grep -q '"ed25519": "[0-9a-f]' data/release/signing_pubkeys.json \
        && echo "✓ Keypair generated. COMMIT data/release/signing_pubkeys.json, rebuild, then ship + sign a release." \
        || (echo "✗ keygen produced no pubkeys — check the passphrase + try again"; exit 1)

# Sign a PUBLISHED release so the auto-updater will trust it. Run AFTER the tag's
# Build-Desktop workflow has uploaded the platform binaries. Needs
# HUMANITY_SIGNING_PASSPHRASE + release-signing-key.enc.
# Usage:  just sign-release v0.418.0
# A release known to lack a file the apps fetch (an Android build that failed): name it, and the
# manifest is made without it (scripts/make-release-manifest.js otherwise stops):
#         just sign-release v0.418.0 HumanityOS-android-arm64.apk
sign-release version allow_missing="":
    @test -n "$HUMANITY_SIGNING_PASSPHRASE" || (echo "✗ Set HUMANITY_SIGNING_PASSPHRASE first"; exit 1)
    @test -f release-signing-key.enc || (echo "✗ No release-signing-key.enc — run 'just gen-release-key' first"; exit 1)
    @gh release view {{version}} --repo Shaostoul/Humanity --json assets --jq '.assets[].name' 2>/dev/null | grep -q 'HumanityOS-windows-x64.exe' || (echo "✗ No platform binaries on {{version}} yet. The 'Build Desktop App' workflow (triggered by the tag) is still building them -- it takes ~35-40 min from the tag push. Watch it:  gh run list --repo Shaostoul/Humanity --workflow 'Build Desktop App' --limit 3 . Re-run 'just sign-release {{version}}' once that run is green."; exit 1)
    @rm -rf /tmp/humanity-relsign && mkdir -p /tmp/humanity-relsign
    gh release download {{version}} --repo Shaostoul/Humanity -D /tmp/humanity-relsign \
        --pattern 'HumanityOS-windows-x64.exe' --pattern 'HumanityOS-linux-x64' \
        --pattern 'HumanityOS-macos-arm64' --pattern 'HumanityOS-macos-x64' \
        --pattern 'HumanityOS-android-arm64.apk' --pattern 'HumanityOS-android-arm64-update.apk' \
        --pattern 'data-manifest-{{version}}.json' --pattern '*.hmpack'
    @# The release's notes, signed with the rest (src/updater/whats_new.rs: What's new shows them as signed).
    gh release view {{version}} --repo Shaostoul/Humanity --json body --jq .body > /tmp/humanity-relsign/release-notes.md
    node scripts/make-release-manifest.js {{version}} /tmp/humanity-relsign "--allow-missing={{allow_missing}}"
    @test -f target/release/HumanityOS.exe || cargo build --release --features native
    ./target/release/HumanityOS.exe --sign-release release-manifest.json release-signing-key.enc
    @test -f release-manifest.json.sig.json || (echo "✗ no signature produced — wrong passphrase?"; exit 1)
    gh release upload {{version}} --repo Shaostoul/Humanity release-manifest.json release-manifest.json.sig.json /tmp/humanity-relsign/release-notes.md --clobber
    @echo "✓ {{version}} signed — auto-update now trusts it (manifest + sig uploaded)."
    @# The website's Signed mark (2026-11-02, docs/design/front-door.md 3.1): the server checks the
    @# same two files against its compiled-in release keys and keeps them only if both signatures
    @# verify, so no secret is sent. A failure here leaves the release signed on GitHub; it only
    @# leaves the website's mark off until `just send-release-signatures {{version}}` is run.
    -node scripts/send-release-signature.js release-manifest.json release-manifest.json.sig.json

# Hold back a bad release (2026-11-28, docs/ai/release.md "When a bad release ships"): signs a
# statement with the release key that no app installs this version (by itself or offered), with an
# optional reason every app's update line shows, and uploads it beside the release's signed manifest.
# The in-app way is Settings > Updates, "Hold back a release" (it asks for the passphrase there).
# `just lift-hold <version>` signs a newer statement lifting it, for a release held by mistake.
# Usage:  just hold-release v0.1575.0 "The chat page closes on start."
hold-release version reason="":
    @test -n "$HUMANITY_SIGNING_PASSPHRASE" || (echo "✗ Set HUMANITY_SIGNING_PASSPHRASE first (or use Settings > Updates, which asks for it)"; exit 1)
    @test -f release-signing-key.enc || (echo "✗ No release-signing-key.enc here"; exit 1)
    @test -f target/release/HumanityOS.exe || cargo build --release --features native
    @rm -rf /tmp/humanity-relhold && mkdir -p /tmp/humanity-relhold
    cd /tmp/humanity-relhold && "{{justfile_directory()}}/target/release/HumanityOS.exe" --hold-release {{version}} --reason "{{reason}}" --vault "{{justfile_directory()}}/release-signing-key.enc"
    gh release upload {{version}} --repo Shaostoul/Humanity /tmp/humanity-relhold/release-hold.json /tmp/humanity-relhold/release-hold.json.sig.json --clobber
    @echo "✓ {{version}} is held back: apps see it within the hour, and read it again right before any download or install of it."

# Lift a hold made by mistake (a newer signed statement replaces it on the release).
lift-hold version:
    @test -n "$HUMANITY_SIGNING_PASSPHRASE" || (echo "✗ Set HUMANITY_SIGNING_PASSPHRASE first (or use Settings > Updates, which asks for it)"; exit 1)
    @test -f release-signing-key.enc || (echo "✗ No release-signing-key.enc here"; exit 1)
    @test -f target/release/HumanityOS.exe || cargo build --release --features native
    @rm -rf /tmp/humanity-relhold && mkdir -p /tmp/humanity-relhold
    cd /tmp/humanity-relhold && "{{justfile_directory()}}/target/release/HumanityOS.exe" --hold-release {{version}} --lift --vault "{{justfile_directory()}}/release-signing-key.enc"
    gh release upload {{version}} --repo Shaostoul/Humanity /tmp/humanity-relhold/release-hold.json /tmp/humanity-relhold/release-hold.json.sig.json --clobber
    @echo "✓ the hold on {{version}} is lifted."

# Tell the website's server which releases are signed (2026-11-02, docs/design/front-door.md 3.1):
# with a version, that release's two signed files from GitHub; with --backfill, every release on
# GitHub that carries them (once, for the ones signed before the server could check). The server
# keeps a pair only when both signatures verify against its compiled-in release keys, so it needs
# no secret and is safe to run again. --server <url> sends to another server than the live site.
# Usage:  just send-release-signatures v0.1547.0      just send-release-signatures --backfill
send-release-signatures *args:
    @node scripts/send-release-signature.js {{ if args =~ '^v[0-9]' { "--release " + args } else { args } }}

# Independently VERIFY a signed release: downloads the manifest + signature +
# the Windows binary and checks both signatures against the committed public
# keys using DIFFERENT crypto impls than the signer (noble ml-dsa + Node's
# Ed25519) plus the artifact hash. Anyone can run this — no key needed.
# Usage: just verify-release v0.421.3
verify-release version:
    @rm -rf /tmp/relverify && mkdir -p /tmp/relverify
    gh release download {{version}} --repo Shaostoul/Humanity -D /tmp/relverify \
        --pattern 'release-manifest.json' --pattern 'release-manifest.json.sig.json' \
        --pattern 'HumanityOS-windows-x64.exe'
    node scripts/verify-release-signature.mjs /tmp/relverify

# ══════════════════════════════════════════════════════════════════════════════
# WORKTREE HYGIENE — prevent context rot
# ══════════════════════════════════════════════════════════════════════════════

# Remove agent worktrees whose work has LANDED on main (OPERATOR / ORCHESTRATOR
# ONLY, never a dispatched subagent). Landed means in main's history, in the
# ledger of squash merges (`just record-merge`), or proven by content: main
# holds every change the branch makes (scripts/lib/landed.js). Each removed
# worktree's branch is kept. It KEEPS, with the reason printed: a locked
# worktree (a running agent), one changed in the last 2 hours, one with any
# uncommitted file other than .claude/settings.local.json, one with commits
# main does not hold. Removing runs only from the main checkout (a dispatched
# agent, inside its worktree, is refused); --dry-run runs anywhere. Look first:
#   just clean-worktrees --dry-run          what it would remove, and why
#   just clean-worktrees                    remove those
#   just clean-worktrees --force-unmerged   ALSO destroy unlanded work (never a locked one)
# The first run after the 2026-11-20 rewrite proves most branches by content
# (seconds each); `just merged-branches backfill --write` once makes later runs fast.
clean-worktrees *flags:
    @node scripts/clean-worktrees.js --yes {{flags}}

# The merge step's record (merge-agent skill, section 3): right after the squash
# commit on main, write down which branch landed as which commit, so
# `just clean-worktrees` can tell landed work from unmerged work. Squash merges
# leave no trace in history: this ledger (data/coordination/merged-branches.jsonl)
# is that trace. Commit it with your next commit.
#   just record-merge worktree-agent-a1b2c3          (squash = main's tip)
#   just record-merge <branch> --squash <commit>     (recorded later)
record-merge branch *args:
    @node scripts/merged-branches.js record {{branch}} {{args}}

# The ledger of landed branches: `backfill` (which existing branches main holds
# by content; --write appends them), `check <branch>`, `list`.
merged-branches *args:
    @node scripts/merged-branches.js {{args}}

# List all current worktrees with sizes
worktrees:
    @git worktree list

# Reclaim disk: wipe the main Rust build cache AND every agent worktree's target/
# dir (build artifacts ONLY -- source, git, and unmerged worktree commits untouched).
# The main target/ can grow to ~1 TB over many builds; worktree targets pile up ~7 GB
# each. Run when the repo gets huge. `cargo build` repopulates target/ afterward.
clean-heavy:
    @bash scripts/clean-heavy.sh
    @echo ""
    @du -sh .claude/worktrees/ 2>/dev/null || echo "No worktrees directory"

# ══════════════════════════════════════════════════════════════════════════════
# SHORTCUTS — convenience
# ══════════════════════════════════════════════════════════════════════════════

# Open the live site in your default browser
open:
    start https://united-humanity.us

# Search the codebase for a pattern
# Usage: just grep "functionName"
grep pattern:
    grep -r "{{pattern}}" --include="*.js" --include="*.rs" --include="*.html" --include="*.css" -l

# Count lines of code by file type
loc:
    @echo "── Rust ──────────────" && find . -name "*.rs" -not -path "*/target/*" | xargs wc -l 2>/dev/null | tail -1
    @echo "── JavaScript ────────" && find . -name "*.js" -not -path "*/target/*" -not -path "*/node_modules/*" | xargs wc -l 2>/dev/null | tail -1
    @echo "── HTML ──────────────" && find . -name "*.html" -not -path "*/target/*" | xargs wc -l 2>/dev/null | tail -1
    @echo "── CSS ───────────────" && find . -name "*.css" -not -path "*/target/*" | xargs wc -l 2>/dev/null | tail -1

# ══════════════════════════════════════════════════════════════════════════════
# CACHE & DESKTOP — fix stale UI
# ══════════════════════════════════════════════════════════════════════════════

# Clear the WebView2 cache for the Humanity desktop app (Windows)
# Run this if the app is showing old HTML/JS after a deploy
# Make sure the app is CLOSED before running this
clear-desktop-cache:
    @echo "Clearing Humanity desktop WebView2 cache..."
    @rm -rf "$LOCALAPPDATA/us.united-humanity.app/EBWebView/Default/Cache" \
            "$LOCALAPPDATA/us.united-humanity.app/EBWebView/Default/Code Cache" \
            "$LOCALAPPDATA/us.united-humanity.app/EBWebView/Default/GPUCache" \
        && echo "✓ Cache cleared. Reopen the app." \
        || echo "Cache folder not found (app may not have run yet, or path differs)"

# ══════════════════════════════════════════════════════════════════════════════
# GIT HOOKS — install once, runs automatically on every commit
# ══════════════════════════════════════════════════════════════════════════════

# Install GIT pre-commit + pre-push hooks that turn the recurring CI gotchas into fast,
# self-explaining local gates (dead-path block, cargo-fmt blast guard, relay build, the
# five lints; pre-push blocks untracked source). Node-based so it works on the Windows
# host (a `just` shebang recipe needs cygpath, which is absent here). CI (verify.yml) is
# the unconditional backstop; this is the fast local layer. Bypass with --no-verify.
# (Distinct from `node scripts/install-hooks.js`, which installs CLAUDE CODE hooks.)
install-hooks:
    node scripts/install-git-hooks.js

# ══════════════════════════════════════════════════════════════════════════════
# WATCH — auto-deploy on file change (requires watchexec: scoop install watchexec)
# ══════════════════════════════════════════════════════════════════════════════

# Watch web files and auto-sync to VPS on save (HTML/JS/CSS only — fast)
# Good for iterating on front-end. Ctrl+C to stop.
watch-web:
    watchexec --exts html,js,css --on-busy-update restart -- just sync-web

# Watch Rust files and auto-check on save (shows errors without building)
watch-check:
    watchexec --exts rs --on-busy-update restart -- cargo check --features relay --no-default-features 2>&1

# ══════════════════════════════════════════════════════════════════════════════
# NEW PAGE — scaffold a new standalone HTML page
# ══════════════════════════════════════════════════════════════════════════════

# Create a new standalone page from the standard template
# Usage: just new-page market   (creates market.html)
new-page name:
    #!/usr/bin/env bash
    FILE="{{name}}.html"
    if [ -f "$FILE" ]; then
        echo "✗ $FILE already exists"
        exit 1
    fi
    TITLE="$(echo {{name}} | sed 's/\b./\u&/g')"
    cat > "$FILE" << EOF
    <!DOCTYPE html>
    <html lang=en>
    <head>
      <meta charset=UTF-8>
      <meta name=viewport content=width=device-width,initial-scale=1.0>
      <title>${TITLE} — HumanityOS</title>
      <link rel=stylesheet href="/shared/theme.css">
      <style>
        body { background: var(--bg); color: var(--text); font-family: 'Segoe UI', system-ui, sans-serif; min-height: 100vh; display: flex; flex-direction: column; }
        #page-app { flex: 1; padding: 1.5rem; max-width: 960px; margin: 0 auto; width: 100%; }
        h1 { font-size: 1.3rem; font-weight: 700; color: var(--accent); margin-bottom: 0.5rem; }
        p { color: var(--text-muted, #888); font-size: 0.9rem; }
      </style>
    </head>
    <body>
    <script src="/shared/shell.js" data-active="{{name}}"></script>
    <div id="page-app">
      <h1>${TITLE}</h1>
      <p>Coming soon.</p>
    </div>
    <script src="/shared/theme-values.js"></script>
    <script src="/shared/settings.js"></script>
    </body>
    </html>
    EOF
    echo "✓ Created $FILE — add it to shell.js nav if needed"

# ── Release train (added 2026-07-02, operator-approved dev tooling) ──
# One command for the bump -> commit -> push -> tag -> GitHub-release cycle
# that was previously ~5 hand-built commands per release (and the reason the
# git-commit -m footgun existed at all: every message goes through a file).
# kind = minor (Rust changed) | patch (web/docs/data only).
# Usage: just release minor "short title" path/to/notes.md
#        (notes.md body becomes both the commit body and the release notes;
#        write it first with the Write tool / an editor.)
release kind title notes:
    #!/usr/bin/env bash
    set -euo pipefail
    BUMPED=$(mktemp)
    node scripts/bump-version.js {{kind}} --changed-list "$BUMPED"
    VER=$(node -p "require('fs').readFileSync('Cargo.toml','utf8').match(/^version\s*=\s*\"(.+?)\"/m)[1]")
    # Refresh Cargo.lock's own version stamp so it never ships stale.
    cargo check --features relay --no-default-features -q 2>/dev/null || cargo check --features relay --no-default-features
    MSG=$(mktemp)
    { echo "v${VER} - {{title}}"; echo; cat "{{notes}}"; echo; echo "Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>"; } > "$MSG"
    # Stage ONLY the version stamps; stage your own files by name BEFORE calling this
    # (just mine). It used `git add -u`, which in a shared checkout swept every other
    # session's tracked edits into the release commit (flagged 2026-10-19). The list is
    # the bump's own (2026-11-21): every file it changed, the pages whose script ?v= it
    # moved and the script-version table included.
    git add -- $(cat "$BUMPED")
    git commit -F "$MSG"
    git push origin main
    # The tag through scripts/tag-release.js: it reads the version back from the committed
    # Cargo.toml and refuses an empty version, an existing tag, or a HEAD not on origin/main.
    node scripts/tag-release.js --release "{{notes}}"
    rm -f "$MSG" "$BUMPED"
    echo "RELEASED v${VER}"

# Tag HEAD v<version> with the version READ from Cargo.toml, and push the tag.
# Refuses, before changing anything: an empty or non-X.Y.Z version, a bump not
# committed yet (HEAD's Cargo.toml says another number), a tag that exists here
# or on origin (or origin not answering), and HEAD not on origin/main. Never runs
# git commit, never moves a tag. scripts/tag-release.js; its test runs in rig-tests.
#   just tag                       tag + push the tag
#   just tag --release notes.md    ... then gh release create v<version> --notes-file notes.md
#   just tag --dry-run             every check, nothing changed
# Tag HEAD v<Cargo.toml version> and push the tag, refusing unsafe states (never commits)
tag *ARGS:
    node scripts/tag-release.js {{ARGS}}

# Fleet overview: every worktree + its branch, commits ahead of main, and
# uncommitted-change count -- the at-a-glance answer to "is any agent work
# unmerged?" that fleet sessions previously hand-rolled with bash loops.
fleet-status:
    #!/usr/bin/env bash
    set -euo pipefail
    echo "main: $(git log --oneline -1)"
    for p in .claude/worktrees/*/; do
      [ -d "$p" ] || continue
      b=$(git -C "$p" rev-parse --abbrev-ref HEAD 2>/dev/null || echo "?")
      ahead=$(git -C "$p" rev-list --count main..HEAD 2>/dev/null || echo "?")
      dirty=$(git -C "$p" status --porcelain 2>/dev/null | grep -vc "settings.local.json" || true)
      echo "$(basename $p): branch=$b ahead=$ahead dirty=$dirty"
    done

# Regenerate ALL page snapshots, then mechanically report which pages CHANGED
# versus the committed PNGs (with PSNR scores when ffmpeg exists: inf = byte
# noise, < ~45 dB = go look). The "did I break a page I didn't touch?" check.
snapshot-check:
    just snapshots
    node scripts/snapshot-diff.js

# ── 3D SCENE sweeps (the running game, not the egui pages) ──
# Capture the canonical 3D vantages (tests/visual/vantages.json) into
# .probe-rig/sweeps/<ts>/: one screenshot + live fps each. Sets up a portable
# rig (junctions to data/ + assets/), boots target/release/HumanityOS.exe,
# drives the tour, and kills it. Needs a release exe + a GPU. Pass driver args
# through, e.g. `just probe-sweep --only moon-surface-200m`.
# This is the exploratory tour (every vantage in the spec, no verdict). For the
# pass/fail gate over the three incident vantages, use `just verify-runtime`.
#
# SETTINGS MATTER AS MUCH AS THE BUILD. The rig's config.json is not the
# operator's: on 2026-08-02 an SSAO A/B on the rig read "nothing here, +-3%
# noise" for a bug that separates 6.6-9.5% at the operator's settings, because
# the rig sat at ssao 0.55 / veg 0.6 / fog 1 / rd 500 while the operator plays
# at 0.96 / 0.10 / 4 / 2000. So:
#   just probe-sweep --operator-config       mirror the operator's live graphics
#                                            settings into the rig before boot
#                                            (visual settings only, never
#                                            identity/vault/server/window)
# Every sweep now records what it ran at in manifest.graphics, and a run WITHOUT
# the flag prints the gap against the operator up front. Never call a visual
# effect absent, weak or fixed from a run that did not mirror.
# GAMEPLAY is the opposite: never mirrored, always pinned. Fresh installs start in
# Normal mode with progress kept (2026-10-04), and every rig is a Dev sandbox that
# starts from the default home, so spawnGame pins play_mode Dev and
# fresh_world_each_launch true into the rig's config.json before every boot
# (scripts/lib/rig-gameplay.js; scripts/tests/rig-gameplay.test.js).
#
# THE BINARY: the exe must be this tree's build (scripts/check-fresh-exe.js, run
# first, before the rig is touched). An A/B against an archive or another
# worktree's exe is a deliberate other-build run and says so:
#   just probe-sweep --exe v0.1444.0_HumanityOS.exe --only blue-marble-12000km --allow-other-build "env control: same cap on the old build?"
# (positional-arguments, so a quoted reason arrives as one argument).
#
# Tour every canonical 3D vantage and capture a screenshot + fps at each.
[positional-arguments]
probe-sweep *ARGS:
    node scripts/probe-sweep.js "$@"

# Film the game for social media: every shot in scripts/clips.json, recorded
# frame-exact in the engine's movie mode (src/engine/movie.rs) and cut to
# 1920x1080, 1080x1920 and a still, into Videos\HumanityOS clips\<date-time>
# with a clips.md of suggested captions. Background and silent like every
# rig, at the operator's graphics settings. Needs a release exe and ffmpeg.
# Gated like every rig (BUG-133): another tree's build needs
# --allow-other-build "<why>".
#   just clips --only orbit-drop-fuji,open-sea
[positional-arguments]
clips *ARGS:
    node scripts/make-clips.js "$@"

# Score cloud GRAIN on captures of one vantage, band by band across the
# terminator, with a measure a blur cannot win: noise over real cloud detail at
# ~15 px, credited only when the real detail is kept. First file = reference;
# arms after it; a <name>-b.png beside a capture adds the fizz between the two.
#   just terminator-grain base.png arm.png --band 5 --controls
# --controls blurs every capture and exits 1 if any blur is judged BETTER. The
# old 4-neighbour number is still printed as "speckle (old)" for comparison
# with pre-2026-09-27 figures; a 3x3 blur wins it, so never rank arms by it.
# Capture the pair with:
#   just probe-sweep --only orbit-terminator-3000km,orbit-terminator-3000km-b --operator-config
terminator-grain *ARGS:
    node scripts/terminator-grain.js {{ARGS}}

# Is it the same picture? One boot, a dozen places: each moment drawn several ways within one frame (one core or all,
# what is out of view left out or not) and held against each other byte for byte, and what each way costs there. About 16
# min; the game's window stays behind. scripts/same-picture.js.
#   just same-picture --only home-garden-noon,home-mirror --looks 24
same-picture *ARGS:
    node scripts/same-picture.js {{ARGS}}

# Capture + print the fps/frame-time table across every canonical vantage,
# flagging any stop below its advisory floor. Exit 2 if any is below floor or
# a PANIC occurred - so it can gate. The perf half of the sweep; deterministic,
# no AI. For a visual-regression pass, run the visual-sweep workflow.
perf-sweep:
    node scripts/probe-sweep.js --wait-builds
    node scripts/perf-report.js

# Diff the newest sweep's fps against a baseline manifest to catch a slowdown
# that is still above floor: `just perf-diff .probe-rig/sweeps/<old>/manifest.json`
perf-diff baseline:
    node scripts/perf-report.js --baseline {{baseline}}

# Live game-data counts (items/plants/creatures/recipes + data files) so the
# inventory figures in STATUS.md/FEATURES.md can be re-synced instead of drifting.
data-counts:
    @node scripts/data-counts.js

# Regenerate data/roadmap.json (the website mirror) from docs/ROADMAP.md.
# Run after editing ROADMAP.md - the site renders the JSON, not the markdown.
roadmap:
    node scripts/roadmap-to-json.js

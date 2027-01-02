---
name: release
description: Cut a HumanityOS release from the batch merged since the last tag (bump, web bundle, release build, runtime checks, commit, tag, archive, deliver). Use once or twice a day on the batch, never per feature (operator, 2026-10-22).
---

# Release the batch

A release costs 30 to 45 minutes of the one machine (release build ~8 min, lib tests ~7.5 min,
rigs ~9 min), which is why it is batched. Between releases, merges are pushed with only the checks
they touch (see the `merge-agent` skill). Work in `C:\Humanity` on `main`. Several sessions may
share this checkout: stage by name, never sweep.

## 0. Before starting

- `git fetch origin && git status -sb`: main must equal origin/main (push merged work first).
- `git status --short`: stage any untracked `.rs`/`.ron`/`.csv` of the batch BY NAME (CI builds a
  fresh checkout; untracked files compile here and fail there).
- If `Cargo.toml` is already bumped and uncommitted, that is another session's pending stamp: do
  not bump again; coordinate (CLAUDE.md "Version bumps collide").
- `node scripts/check-updates.js`: if a component update is due, do it in this quiet window first
  (docs/SOP.md "Keeping components up to date").

## 1. Bump, and read the version back

```bash
LAST=$(git describe --tags --abbrev=0 --match 'v*')   # game tags only: asset releases (assets-*) are tags too
git diff --quiet "$LAST"..HEAD -- src Cargo.toml && KIND=patch || KIND=minor   # Rust changed: minor
mkdir -p target && node scripts/bump-version.js $KIND --changed-list target/release-bump-files.txt
V=$(node -p "require('fs').readFileSync('Cargo.toml','utf8').match(/^version\s*=\s*\"(.+?)\"/m)[1]")
[ -n "$V" ] || exit 1
```

Never type the version from memory. The bump writes the version into Cargo.toml, Cargo.lock and the
web stamps `scripts/bump-version.js` lists, then gives each web script it stamped (shell.js,
settings-app.js) a fresh `?v=` on every page that loads it at one and records it in
`scripts/tests/fixtures/script-versions.json`, so `script-versions-web.test.js` stays green and
browsers fetch the new copy. It lists every file it changed in `target/release-bump-files.txt`.

## 2. Web bundle, the release commit, then the build

**Push the release commit BEFORE the build (2026-12-22).** Lanes land while a release builds, and one in
the middle of a long turn reads a "hold pushes" message only when that turn ends. v0.1596.0 was built
first and committed last, as this skill used to say: main moved under it twice, and with one edit made
after the build began that was three builds lost. The tag needs only that its commit is on main, so once
the release commit is pushed, whatever lands after it changes nothing here. So: `just lints` first
(GitHub runs them on every push, minutes after it lands, so main can still be red here), the fixes, the
bundle, commit and push as section 4 shows, then build and check. A failed check is a new commit on top and a new build.

**Edit no compiled-in file once cargo has started.** The build script takes the sources' fingerprint in
its first seconds, so a file changed after that is compiled but not in the label, and every rig and the
tag refuse the exe.

```bash
just lints
node scripts/bundle-web.js                        # refreshes app/web, the desktop's offline copy
# section 4's commit and push go here; then:
CARGO_BUILD_JOBS=4 cargo build --features native --release
node scripts/warnings-ratchet.js native           # the app's count: GitHub does it on every push, this PC once before each release (operator, 2026-12-22)
node scripts/warnings-ratchet.js relay            # CI's relay check (the deploy feature set, every crate's tests); also settles Cargo.lock
```

## 3. Checks (on the release exe)

- `just rig-tests`, unless both of GitHub's "dev tooling" jobs passed on the release commit.
- The lib tests unless they already passed on this exact tree, here or in GitHub's Verify: `just test-lib`.
- `just verify-runtime` (boots the release exe, enters the world, fails on any PANIC). Run it ONLY
  when the batch touched the renderer, shaders, pipelines, bind groups, startup, config or identity
  loading, the updater, or the main loop; otherwise skip it and say so in the release commit
  (operator, 2026-12-02: "let's make sure we optimize development. 5-10 minutes is a long time ...
  If we optimize right we could theoretically stretch our AI usage limits further"). It costs 5 to
  10 minutes of his PC, closes his game, and its logs cost usage to read.
- The rigs the batch touched (the `game-checks` skill lists them).
- `just verify-browser-webrtc` (the desktop app's calls and files against a real headless
  Chromium, about a minute, no game boot) when WebRTC or anything under it changed since the last
  tag: `git diff --stat "$LAST"..HEAD -- src/net/webrtc.rs src/net/file_link.rs src/net/voice.rs
  src/net/file_transfer.rs src/relay/call_forwarder.rs web/chat/chat-voice-calls.js
  web/chat/chat-voice-rooms.js web/chat/chat-file-transfer.js web/shared/file-transfer.js
  web/shared/call-connection.js` names any, and `git diff -U2 "$LAST"..HEAD -- Cargo.lock | grep -E
  '^[ +-]name = "(str0m[a-z-]*|dimpl|sctp-proto|is|p256|p384|crypto-bigint)"'` any dependency under it
  whose version moved (str0m 0.25's DTLS is dimpl on RustCrypto). Everything stays on 127.0.0.1 and
  the browser never shows a window.
- One HumanityOS instance at a time: `tasklist | grep -i humanityos`; close the operator's game
  gracefully if it is open (`taskkill //PID <pid>`, force only after ~15 s).

A failed check: fix it (or take the change out of the batch) before tagging; do not tag a red batch.

## 4. Commit and push (before the build), then the notes and the tag (after the checks)

Write the notes to a file in the scratchpad (what changed for a person using it, from
`git log --oneline $LAST..HEAD`; no em dashes; never a line about signing). Then:

```bash
git add -- $(cat target/release-bump-files.txt)   # every file the bump changed, pages and table included
git add -A -- app/web                              # scoped: only the bundle
git commit -F <msg-file>                           # never -m; ends with the Co-Authored-By line
git push origin main                               # BEFORE the build (section 2)
# ... the build and its checks, then:
node scripts/tag-release.js --release <notes-file> # reads the version from the committed Cargo.toml; delivers first
gh release list --limit 3                          # the new tag is a Draft (published once every file is on it, docs/ai/release.md), nothing stray
```

`just tag` (tag-release.js) DELIVERS BEFORE IT TAGS (2026-12-12): it archives this tree's release
build into the operator's taskbar copy (`check-delivery.js --fix`) and refuses, tagging nothing,
when there is no release build of exactly this tree or when run from a worktree. A tag therefore
never exists that his PC does not have. A release tag made any other way (`git tag v...`, a tag
pushed by hand, `gh release create v...`) is refused by the tool guard: two releases made around
`just tag` on 2026-12-12 never reached him. `just ship` makes none either since 2026-12-15 (it had
bumped and tagged every push, v0.1589.1 to v0.1589.10), and `scripts/tests/release-door.test.js`
fails on any recipe or script but `tag-release.js` that makes a release tag, or but the `release`
recipe that moves the version. So this skill is the only place the version moves.

## 5. Confirm the delivery, record it

```bash
node scripts/check-delivery.js     # must say the operator's exe is this release (just tag archived it)
```

On the Linux laptop (docs/ai/linux-dev-box.md) these archive the laptop's own build; the Windows PC
takes the tag's exe with `just deliver-release` once the tag's Build Desktop run has uploaded it, so
say in the release's report that it is ready for him there.

`just tag` wrote this release's ship into `data/server/released_ship.json` (scripts/released-ship.js): commit that file with
the entry below, or the servers cannot tell when whoever downloads the game can no longer come into the shared world.

Then a `recent_decisions` entry in `data/coordination/orchestrator_state.json`, PRIORITIES if
scope moved, and `docs/outreach/since-last-update.md`. Glance at `just ci` after the push: a red
deploy means the VPS is running stale code. The tag's Build Desktop App run ends with the server's
copy of the release (the mirror job, about 15 minutes after the builds); if it is red, run
`ssh humanity-vps "humanity-mirror-release v<version>"` (it resumes; `docs/ai/release.md`, "The
server's copy of each release"). Never tell the operator a release needs signing.

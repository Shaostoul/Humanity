# Ecosystem Release Checklist

A literal tick-list for a change on its way out, to prevent drift across GitHub, the servers, the
desktop app and the docs. It is the checkbox companion to the procedures, not a second copy of
them: `docs/ai/release.md` and the `release` skill for a release, `docs/ai/orchestrator.md` for
merging and pushing, `docs/INCIDENT-PLAYBOOK.md` for failures. Read those for the "how"; use this
list to confirm the "did I do every step".

**Checked against the code 2026-12-17** (`Justfile`, `.github/workflows/deploy.yml` and
`build-desktop.yml`, `src/relay/storage/backups.rs`, `scripts/humanity-backup-db.sh`,
`docs/ai/release.md`). Rewritten that day: the old list bumped the version in every change's
commit, tagged with `git tag`, said the VPS compiled the relay and that CI built no Windows exe, and
restored from a plain `data/backups/relay_LATEST.db`. None of that is true any more.

**A push is not a release.** Pushing to `main` deploys the server; it does not bump the version
or tag (since 2026-12-15, `docs/ai/release.md`). Releases are cut once or twice a day on the batch.

## 0) Scope and intent
- [ ] The feature or fix is defined in one or two sentences.
- [ ] Impacted surfaces are listed:
  - [ ] Relay (`src/relay/`, and the crates it links)
  - [ ] Web (`web/`, laid out into `/var/www/humanity/` on the servers by `scripts/sync-web-root.sh`)
  - [ ] Desktop app and phone app (if affected)
  - [ ] Docs and the in-app Library (`data/library/`)

## 1) Local checks (repo)
- [ ] Code changes completed.
- [ ] `just verify` (native and relay checks with zero warnings, lib tests, the lints) and
      `node scripts/warnings-ratchet.js relay`, CI's own relay check (`CLAUDE.md`, Known gotchas).
- [ ] After relay or shared code: `just verify-relay`. After renderer, shader or startup work:
      `just verify-runtime`. After data edits: `just validate-data`.
- [ ] After a Library document changed: `node scripts/build-library.js`, with the copies committed.
- [ ] No keys, tokens or secrets in tracked files.

## 2) Commit and push (`docs/ai/orchestrator.md`, section 8, for a shared checkout)
- [ ] Your own files staged by name (`just mine <paths>`), never `git add -A`.
- [ ] Multi-line messages with `git commit -F <file>`, never `-m` (`CLAUDE.md`, Known gotchas).
- [ ] `git log origin/main..HEAD` lists only your own commits; `just ship "message"` commits what you
      staged and pushes (it refuses otherwise).

## 3) Deploy (automatic on every push to `main`)
- [ ] `.github/workflows/deploy.yml` ran: a GitHub runner builds the relay when Rust changed (never
      the VPS), the VPS updates its checkout, installs the server files and lays out the web root,
      swaps the new program in, and restarts the relay only when something it runs changed.
- [ ] If the deploy is red: `just sync` is the fallback deploy; `just sync-web` lays out the web
      root alone.
- [ ] Health checked: `just status` (commits, CI runs and the live API) or `just vps-health`.

## 4) Functional verification
- [ ] The change works on the website, hard-refreshed.
- [ ] The change works in the desktop app where it applies.
- [ ] Nearby features checked for regressions.

## 5) Docs
- [ ] The design document of each system changed is brought up to date, with a dated "Checked
      against the code" line (`CLAUDE.md`, Router).
- [ ] User-facing docs updated (commands, what people see, limits).
- [ ] `docs/STATUS.md`, `docs/FEATURES.md` and `docs/BUGS.md` updated where scope changed or a bug
      was fixed.

## 6) A release (only when cutting one: `docs/ai/release.md` and the `release` skill)
- [ ] The version moves only here (`just release`, or the skill's steps), never in an ordinary
      change's commit.
- [ ] The tag is made only by `just tag` (`scripts/tag-release.js`): it delivers the build to the
      operator's PC first and refuses otherwise; the tool guard refuses any other tag maker.
- [ ] `build-desktop.yml` builds the Windows and Linux programs from the tag and attaches them.
- [ ] `gh release list` shows the right release as "Latest".

## 7) Rollback readiness (`docs/INCIDENT-PLAYBOOK.md` has the recipes)
- [ ] A recent backup exists in the server's `backups/` folder. Every routine backup is sealed: the
      relay's own six-hourly copies (`.db.enc`, the newest 5 kept) and the VPS's 30-minute script
      (`.db.aes`, the newest 15 kept); `scripts/decrypt-backup.sh` opens either with the server's
      `data/backup.key`.
- [ ] The restore is known: the relay restores the newest healthy backup by itself when the
      database is damaged; a lost server is restored from the continuous backup
      (`HumanityOS --restore-backup`, `docs/admin/continuous-backup.md`). Never swap a file under
      a running relay.

## 8) Done
- [ ] What shipped, its checks and any caveats are recorded in the journal,
      `data/coordination/orchestrator_state.json`, by the session that owns it
      (`docs/ai/orchestrator.md`).

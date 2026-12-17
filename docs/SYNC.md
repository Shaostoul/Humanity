# Sync checklist

What has to change together when you change one thing. Run through the part that fits before you
push. Each line links the guide that walks the whole change through.

**Checked against the code 2026-12-16** and rewritten that day: the old list had a hand-edited
navigation in `shell.js`, a `CHANGELOG.md` entry on every change, and new systems registered in
`src/lib.rs`, all of which have changed.

## The version

Only a release moves the version, never an ordinary push: [SOP.md](SOP.md), "Versions and releases",
and [ai/release.md](ai/release.md). An already-bumped, uncommitted `Cargo.toml` is a release in
progress: do not bump again.

## The tracking docs, in the same change

- [ ] A new or changed feature: `docs/FEATURES.md` (with its files) and `docs/STATUS.md`.
- [ ] A bug found or fixed: `docs/BUGS.md` (a fixed bug stays listed, so nobody fixes it twice).
- [ ] A system works differently: its design document (through [design/README.md](design/README.md)),
      with a dated "Checked against the code" line.
- [ ] A page added or removed: `docs/PAGES.md`, and the page's help topic in `data/help/topics.json`.
- [ ] Strategic scope changed: `docs/ROADMAP.md`, then `node scripts/roadmap-to-json.js`.
- [ ] A document the in-app Library ships: `node scripts/build-library.js`, and commit the copies.
- [ ] Per-release notes go in the GitHub release, not a changelog file (`CHANGELOG.md` stopped at
      v0.43.0 and says so).

## Code sync points

| When you add | Walkthrough | What must move with it |
|---|---|---|
| A page | [dev/adding-ui-pages.md](dev/adding-ui-pages.md) | the native page and its dispatch, the menu entry in `data/gui/navigation.json` (the website's menu is generated from it by `scripts/gen-navigation.js`), every word by key in `data/i18n/en.json`, the web mirror |
| A relay route | [dev/adding-a-relay-route.md](dev/adding-a-relay-route.md) | the handler, the route in `src/relay/mod.rs`, its storage, the admin action registry when it is an admin route |
| A simulation system | [dev/adding-a-system.md](dev/adding-a-system.md) | the system in `crates/humanity-systems/src/`, its registration in the engine, its data file and tests |
| A setting | [dev/adding-a-setting.md](dev/adding-a-setting.md) | the config field, the Settings control, its words and hint |
| Game data | [dev/adding-game-data.md](dev/adding-game-data.md) | the data file, its schema in `schemas/`, `just validate-data` |
| A lint | [dev/adding-a-lint.md](dev/adding-a-lint.md) | the test in `tests/`, its place in `just lints` (and in CI's list once it runs on Linux) |

When a data shape is shared by the website and the desktop app, check that both read the same
field names, and that the relay's answers are what both clients expect.

## Before the push

- [ ] The checks for what you changed: [contributor/dev-loop.md](contributor/dev-loop.md). For Rust,
      `just verify` and `node scripts/warnings-ratchet.js relay`, CI's own relay check.
- [ ] New `.rs`, `.ron` or `.csv` files staged by name: CI's fresh checkout does not have them.
- [ ] `git log origin/main..HEAD` lists only your own commits.

## After the push

- [ ] The deploy ran: `just status` (the push deploys itself; the fallbacks are in [SOP.md](SOP.md)).

## When you rename or move a folder

Rename what a person sees everywhere in the same change, code and docs included (CLAUDE.md, the
names rule). Then:

- [ ] `node scripts/check-doc-links.js` at 0 broken.
- [ ] The scripts and workflows that name paths: `scripts/bundle-web.js`,
      `scripts/generate-asset-manifest.js`, `scripts/sync-web-root.sh`, the Justfile, and
      `.github/workflows/deploy.yml`, `deploy-pages.yml` and `build-desktop.yml`.
- [ ] The code map regenerated: `just code-map` (`docs/ai/code-map.md`).

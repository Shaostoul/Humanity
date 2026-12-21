# Standard Operating Procedure (SOP)

How HumanityOS development stays in sync across GitHub, the servers and the development machines.
This page is the hub: each section says what to do and links the document that owns the detail.
**Checked against the code 2026-12-16:** `scripts/bump-version.js`, the Justfile's `release`,
`tag`, `deliver`, `sync`, `sync-web`, `status` and `logs` recipes, `.github/workflows/deploy.yml`,
`scripts/humanity-backup-db.sh` and its timer, `src/renderer/gpu_choice.rs`, `src/gui/layers.rs`.
Rewritten that day: the page still described a single crate with no workspace, a tag on every
bump and a web-first UI, all long gone.

## Environments

| Environment | Purpose | Where |
|-------------|---------|-------|
| **GitHub** | Source of truth for code; builds the relay and the releases | github.com/Shaostoul/Humanity |
| **First server** | Production relay and website | server1.shaostoul.com (united-humanity.us), `ssh humanity-vps` |
| **Second server** | The second relay of the federation | public.guide, `ssh humanity-vps2` ([admin/site-resilience.md](admin/site-resilience.md)) |
| **Windows PC** | The operator's development machine | `C:\Humanity` |
| **Linux laptop** | The second development machine | [ai/linux-dev-box.md](ai/linux-dev-box.md) |

## Before every session

`just brief` is the one-shot orientation: the local version against the latest release, CI, the
deploy, the journal and the disk. A top-level session then follows CLAUDE.md's START HERE (TIER 0 of
`docs/PRIORITIES.md`, the journal, [ai/orchestrator.md](ai/orchestrator.md)). Before building or
fixing anything, search `docs/FEATURES.md` and `docs/BUGS.md` (large: search them, do not read them
whole). If the feature exists, improve it; if the bug is marked fixed, do not fix it again.

## Versions and releases

**The rules and the steps are in [ai/release.md](ai/release.md) and the `release` skill.** In short:

- **A push is not a release** (2026-12-15). `just ship` commits and pushes; it neither bumps the
  version nor tags. Releases are cut once or twice a day on the batch.
- **Only a release moves the version:** the release skill or `just release`, both through
  `node scripts/bump-version.js patch|minor`. The bump writes the version into the root
  `Cargo.toml`, any crate that carries its own, `Cargo.lock`'s `humanity-*` entries,
  `web/sw.js`, `web/pages/settings-app.js`, `web/pages/ops-app.js`, `web/shared/shell.js`,
  `web/pages/download.html` and `download-app.js`, then the pages whose script `?v=` moved and the
  script-version table. A short list is the one that bites, so stage what
  `--changed-list <file>` writes rather than any list on a page, this one included.
- **Only `just tag` makes the tag** (`scripts/tag-release.js`). It reads the version back from the
  committed `Cargo.toml`, delivers the build to the operator's PC first, and refuses an existing
  tag, an uncommitted bump or a HEAD not on origin/main. Never type a tag number from memory, never
  delete or re-tag.
- A release stays a draft until every file is on it, then `scripts/publish-release.js` publishes it.

## Keeping components up to date (operator, 2026-10-23)

The operator, verbatim: "I want you to keep all components up to date in a reasonable not
excessively zealous fashion." And: "What if we have a way of you getting automatically notified
when an update lands so that you can evaluate the update's worth. If it's worth it at that point
in development then we should update/sync all ... updates could break things we're working on."

**How you are notified:** `just brief`'s UPDATES row (`scripts/check-updates.js`) compares the
Rust version `rust-toolchain.toml` pins with the newest stable, says when rustup has an update,
and counts crate updates (`cargo update --dry-run`, at most once a day, cached). It never
updates anything by itself.

**Deciding:** read the release notes (https://blog.rust-lang.org for Rust). Update when the
release brings something we want (a fix, a speed-up, a feature a dependency now needs) and the
moment suits: not in the middle of a batch of agents' work, because a new Rust version makes every
target folder rebuild from scratch. With nothing pressing, take a new stable within a release or
two; never let it fall far behind (it was 11 versions behind on 2026-10-23).

**Updating Rust, everywhere at once:**
1. `rustup toolchain install <version>` on the PC (keep the old one until the agents in flight
   have merged), and on both servers:
   `ssh humanity-vps "rustup toolchain install <version> --profile minimal"` and the same for
   `humanity-vps2`. Do the servers first so the next deploy never stalls on a download.
2. Change `channel` in `rust-toolchain.toml`. The GitHub workflows install whatever it names.
3. `cargo check --features native` and `node scripts/warnings-ratchet.js relay`,
   `just lints`, the lib tests, then the next release's runtime checks; fix what the new version
   flags.
4. Agents' worktrees pick the pin up when they merge main (one cold build each, expected).

**Node, the same way (2026-12-20, BUG-574):** `.node-version` pins one Node for the PC, GitHub
(every job on Node 22 or newer reads it through setup-node's `node-version-file`) and the Linux
setup (`scripts/install-linux.sh` installs its major). `just brief`'s UPDATES row says when this
computer runs another. It was pinned at 26.15.1, the first release whose `process.exit` cannot
deadlock (nodejs/node#64274: Node 24 rigs on CI printed their last words and never exited).
Updating it:
1. Install the new Node on the PC (nodejs.org's Windows installer) and on the Linux laptop.
2. Change `.node-version` and `NODE_MAJOR` in `scripts/install-linux.sh` together.
   `scripts/tests/node-version.test.js` holds the two equal, and refuses a version without the
   `process.exit` fix.
3. Run `just rig-tests`, then watch the push's Verify.

The check job and advisories.yml still run Node 20, which is not known to deadlock. Moving them off
it is an update of its own.

**Crates:** apply compatible updates (`cargo update`) in the same quiet window, with the same
checks; a major-version bump of a dependency is its own piece of work, planned like a feature.
Any change to `Cargo.lock`, one advisory fix included, also runs `node scripts/gen-third-party-notices.js` and commits
THIRD-PARTY-NOTICES.txt with it: without it the freshness test turns CI's Verify (its rig tests) red
on main (2026-12-14: the ecdsa 0.17.1 fix left it red for three pushes). Advisories going green
after an advisory fix says nothing about Verify; read both.
For the UI or rendering libraries (egui, wgpu), render the page snapshots (`just snapshots`) at
EVERY step of a multi-release climb and compare them with the step before, not only at the end:
the tests check layout, not colour, and egui 0.32's change to see-through colours faded the nav
rows and Settings unseen across six steps of the 2026-12-07 climb.
The post-quantum pair (ml-dsa, ml-kem) is pinned exactly and moves only as its own piece of work
with the known-answer tests that prove every key, signature and sealed message unchanged in Rust
and the website (Cargo.toml says which; done 2026-10-24, docs/reference/cryptography.md); argon2
is held to the RFC 9106 vector (crates/humanity-protocol/src/kdf.rs). Last applied: 2026-10-24, 282 crates.
sccache, `just`, node and the other tools follow the same rule: current, deliberately.

## After every push

A push to main deploys by itself (`.github/workflows/deploy.yml`). A GitHub runner builds the relay
when Rust changed, the first server swaps the finished program in with one rename, lays out the web
root, and restarts the relay only when something it runs changed (Rust, or `data/` outside
`library/`, `coordination/` and `performance/`), then waits for `/health`. `just status` shows the
recent commits, the deploy runs and the live site.

If the deploy fails, the fallbacks build on the server itself (slow):

```bash
just sync       # fetch, reset, build the relay on the VPS, lay out the web root, restart
just sync-web   # the web root only, no build and no restart
```

## Tracking files

`docs/FEATURES.md` (every feature and its files), `docs/STATUS.md` (built against planned),
`docs/BUGS.md` (every bug, fixed ones included) and `docs/PRIORITIES.md` (what is next) are updated
in the same change as the work they describe. Follow the shape of the entries already there.

## Code structure

A Cargo workspace: the root package `humanity-engine` in `src/` (the app, the server mode, the
binary) and the crates under `crates/` (the root `Cargo.toml`'s `[workspace] members`; each has a
card in [crates/README.md](crates/README.md)). The features `native` (the desktop app, the default),
`relay` (the headless server) and `wasm` decide what is compiled. Where code lives:
[ai/code-map.md](ai/code-map.md). The layout in one page: [contributor/02-ARCHITECTURE.md](contributor/02-ARCHITECTURE.md).

The release binary is `target/release/HumanityOS.exe` (`[[bin]]` in `Cargo.toml`); `--headless` runs
it as the relay. To get a build onto the operator's taskbar copy, `just deliver` builds, archives and
refreshes it. To stop a running copy, `taskkill //PID <pid>` without `//F` first, so it saves, and
forced only if it is still running about 15 seconds later (CLAUDE.md, "The operator's machine").
Build folders, the build slot and the disk: [ai/builds.md](ai/builds.md).

**Graphics backends** (`src/renderer/gpu_choice.rs`, `backend_passes`): Windows asks Direct3D 12
only, because overlay DLLs that Steam and Epic inject into the Vulkan loader crashed adapter
enumeration (`native_pages_gpu` in `src/renderer/mod.rs` says why). Elsewhere it asks Vulkan (Metal
on Apple) first, then OpenGL in a pass of its own.

**Glyphs:** the egui font draws no emoji. Which symbols it can draw, and the lint that holds it:
[ai/code-patterns.md](ai/code-patterns.md).

## Desktop first, web mirrors it

The native egui app is the source of truth for every UI pattern; the website mirrors it, and the two
are kept in step ([design/ui-system.md](design/ui-system.md)). How to add a page on both:
[dev/adding-ui-pages.md](dev/adding-ui-pages.md).

## Button/Action Wiring Checklist

Every time a UI button or context menu action is added, verify ALL of the following before considering it complete:

1. **Click handler exists**: The `.clicked()` check (or pointer release check) is present and reachable
2. **Action is dispatched**: The handler actually does something (sends WS message, modifies state, etc.)
3. **Server supports it**: If the action sends a WebSocket message, confirm the relay has a matching handler for that exact message type. Search `src/relay/relay.rs` and `src/relay/handlers/` for the message type string. If the server uses slash commands (e.g., `/kick`, `/ban`, `/deletechannel`), send as a chat message with the slash command, not a custom message type.
4. **Borrow checker safe**: In egui, ensure the click handler doesn't try to mutate state that's borrowed elsewhere in the same frame. Use deferred action patterns (collect actions in Phase 1, process in Phase 2) when rendering borrows state immutably.
5. **State updates propagate**: If the action modifies local state (e.g., removing a message), verify the UI will reflect the change on the next frame.
6. **Edge cases**: Test with the button's target in different states (e.g., Pin vs Unpin, own message vs others', connected vs disconnected).
7. **INTERACTABILITY (operator directive 2026-06-15, after this bug recurred on the showroom AND the construction editor):** when you add an in-world egui surface (a `SidePanel`/`Window`/overlay shown while `active_page == None`, e.g. the showroom or construction editor), the panel can RENDER but be un-clickable because the OS cursor is still grabbed for first-person look. BEFORE considering it done, verify ALL of:
   - **No floating egui layer takes its clicks.** This was the recurring cause (v0.461): a
     full-screen `Area` sits in front of an in-world panel and eats every click. egui gives every
     Area a widget rect that takes the click of whatever is under it, `interactable(false)` or not
     (BUG-316, 2026-11-15). So every floating surface picks its layer in `src/gui/layers.rs`, and
     `tests/layer_lint.rs` refuses an `egui::Area::new`, `egui::Window::new` or `egui::Order`
     written anywhere else ([design/ui-system.md](design/ui-system.md), the layer rule).
   - The new active-state is added to **`reconcile_cursor`** in `src/lib.rs` (its `want_free` condition). That function is the SINGLE authority for the cursor grab; do NOT call `set_cursor_grab`/`set_cursor_visible` anywhere else (three stray handlers once did, desyncing `cursor_free` so the reconciliation's transition check silently no-opped).
   - Mouse-look (`DeviceEvent::MouseMotion` -> `process_mouse_motion`) is blocked while the surface is active, or the camera spins instead of the cursor reaching the panel.
   - The panel `draw(...)` call is INSIDE the `egui_ctx.run(...)` closure (not before/after it).
   - **It is genuinely un-verifiable from here** (native egui can't be auto-clicked by the harness, and the browser preview tools don't apply). So state the interactability assumption explicitly in the ship note and ask the operator to confirm a click lands. "Shows on screen" is NOT "is interactable."
   - **Exception: in-world SCREENS (pages on wall displays) ARE verifiable.** `just verify-screens` boots the release exe, enters the world and clicks the wall screens through `debug/screen_request.json` (the same event API the look ray uses): it must prove a click on the inventory wall toggles the Home header, a click on a web wall link navigates to a new page on our own site, the tasks wall drew a page, and the log has no panic (exit 0/1/2 like `just verify-runtime`). Run it after touching `src/gui/screen_surface.rs`, `src/engine/screens*`, the web view or the screen IPC. `node scripts/verify-screens.js --self-test` proves the verdict logic without a GPU and runs in `just preflight`.

Common failure patterns to avoid:
- Sending a custom WS message type that the server doesn't handle (always check server-side first)
- Using `allocate_ui_with_layout` for clickable rows (only returns `Sense::hover()`, use `allocate_exact_size` with `Sense::click()` instead)
- Adding `ui.interact()` that overlaps inner button rects (steals clicks from child widgets)
- Forgetting to close the menu after a context menu action (`ui.close_menu()`)

## Commit standards

- One clear concern per commit; stage your own files by name (`just mine`), never `git add -A`.
- Write the message in a file and commit with `git commit -F <file>`, never `-m`: PowerShell 5.1
  re-quoting can make the commit fail silently while the commands after it still run.
- The first line says what changed, the body says why. No version number in ordinary commits: the
  release commit carries it.

## Emergency recovery

The playbook for a live failure is [INCIDENT-PLAYBOOK.md](INCIDENT-PLAYBOOK.md).

```bash
just logs        # follow the relay's log on the first server
just log-errors  # only its errors
just sync        # the fallback deploy above
```

The relay database is backed up every 30 minutes, and shortly after boot, by
`humanity-backup-db.timer` (`scripts/humanity-backup-db.sh`, an online SQLite backup the relay stays
up through), and continuously to sealed destinations ([admin/continuous-backup.md](admin/continuous-backup.md),
which also says how to restore). **Never open the live `relay.db` with the `sqlite3` tool**: a
read-only check once deleted its `-wal` and `-shm` files ([ai/storage.md](ai/storage.md)).

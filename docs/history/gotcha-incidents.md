# The full text of the Known gotchas in CLAUDE.md (moved 2026-10-19)

CLAUDE.md is loaded by every session and every helper agent, so on 2026-10-19
each long entry in its "Known gotchas" section was cut down to its rule: what to
do or never do, a one-line why, and a pointer here. This file keeps each entry
EXACTLY as it stood in CLAUDE.md that day, incident narrative included (dates,
versions, what broke, who hit it), so nothing was lost in the cut.

The RULES live in CLAUDE.md, and where the two differ CLAUDE.md wins. Two entries
below were already out of date when moved, and are marked so.

When you cut another gotcha down, append its full text here the same way.

Since 2026-12-22 the file also keeps, at its end, what was cut from two agent documents that day: the
passages behind `docs/ai/builds.md`, sccache as it was measured, and the passages behind
`docs/ai/orchestrator.md`; and since 2026-12-26 the passages behind `docs/ai/release.md`. There the
document wins where the two differ. Nobody needs to read this file whole: search it for the heading a
rule points at.

## The megashader and its per-class fragment entries

(CLAUDE.md line 829 on 2026-10-19; design of record: `docs/design/frame-cost-arc.md`, section 1, the P1 to P3 outcomes.)

- **Every fragment of every pipeline that uses `fs_main` pays the megashader's per-invocation private frame (H1, proven 2026-09-18, `docs/design/frame-cost-arc.md`).** The cloud march's 2.9 KB `var<private>` array was charged to every terrain and interior pixel with clouds OFF: 44.5 ms for six moon patches. Since P2 and P3 (same day) there is NO `fs_main`: six class entries (`fs_surface`, `fs_terrain`, `fs_vegetation`, `fs_water`, `fs_shell`, `fs_cloud` in `90-fragment-main.wgsl`) share `frag_prologue` + `frag_tail` (`80-fragment-shared.wgsl`), and the thirteen megashader PSOs each compile ONE entry plus a dead-switch set (`pipeline.rs` `ShaderClass`, `shader_class(material_type)` pinned to the WGSL bands by a test, `PSO_REGISTRY` rows, `MegashaderPsos`). Every draw loop picks its PSO by the object's class (`Pipeline::opaque_for` / `transparent_for` / `overlay_for`; `draw_opaque_objects` walks an opaque list once per class present); a material on an entry that lacks its branch renders as the default panel grid with no error in release. The celestial transparent list is grouped by the planet LAYER BAND (`renderer/celestial_order.rs`), never by class: a class key put the type-13 fallback dome under the sea (P2 review). Numbers: limb 25.0 to 0.37 ms and the console room 82.9 to 16.8 on P2, then 17.1 to 14.1 on P3 (register pressure). Rules: a new heavyweight branch gets its own `override` switch, lives in exactly one class entry, and is turned off in every pipeline that cannot draw it; the switch is the FIRST operand of the guard (`if (HAS_X && type_test)`), the convention the tests pin; naga IGNORES an unknown override key and returns a module with no overrides unchanged, so a rename on one side, or a stale assets mirror without the declarations, silently re-enables the branch (the `permutation_tests` in `pipeline.rs` and the switch check in `shader_loader::validate_wgsl` guard both; keep them). Measure with the rig, not by reading: the same-boot A/B through the shader hot reload is the tool.

## Bind group layouts and the world-entry verify

(CLAUDE.md line 830 on 2026-10-19; also the 2026-07-28 decision in `docs/history/journal-archive-2026-07.md`.)

- **Bind-group-layout changes must update EVERY create_bind_group site, and renderer verifies must ENTER THE WORLD (incident v0.1029-v0.1038, 2026-07-28).** Adding binding 15 to the texture BGL updated two of three creation sites; the missed one (the per-material Material Albedo Bind Group, built lazily when a TEXTURED material loads) made every WORLD ENTRY panic with a wgpu validation error - while menu-only boot-verifies stayed green for TEN releases (the operator hit it: "insta crashes when I press esc"). Rules: (1) after touching a bind group layout, grep that layout name for ALL create_bind_group sites and count entries at each; (2) the boot-verify bar for renderer changes now includes WORLD ENTRY - use the probe rig (node scripts/probe-sweep.js --only blue-marble-12000km --exe target/release/HumanityOS.exe): it runs a portable sandbox (the in-place exe REFUSES autopilot when a real identity exists), enters via autopilot, and reports panics=0.

## Renderer and device changes: boot the release exe

(CLAUDE.md line 831 on 2026-10-19; recorded nowhere else.)

- **Renderer/device changes MUST be verified by BOOTING the release exe (incident v0.782-784, 2026-07-10).** `cargo test` + naga shader validation do NOT catch wgpu DEVICE-LIMIT rejections: the v0.782 lights storage buffer passed every test, but the device was requested with `downlevel_webgl2_defaults` (fragment storage buffers = 0), so `create_bind_group_layout` failed validation at startup and the app died before the first frame — THREE releases (v0.782.0-v0.784.1) shipped unbootable before the operator hit it ("a flicker but the game never comes up"). Limits are now `wgpu::Limits::default()` (`renderer/mod.rs` `request_device`). Verify bar for ANY renderer/pipeline/bind-group/shader change: `cargo build --features native --release`, launch it with **`just launch-bg`** (it runs the freshness gate first, so the binary is proven to be this tree's build (BUG-133), and starts it with `HUMANITY_NO_FOCUS=1`, without which the boot-verify window steals foreground focus and kills the operator's raw-input mouse-look mid-game, the "mouse stopped aiming" incident, root-caused 2026-07-27, and `HUMANITY_NO_HANDOFF=1`, so it cannot hand itself off to a newer archive; a hand-typed `target/release/HumanityOS.exe` skips all of that), wait ~10 s, grep `%APPDATA%/HumanityOS/logs/run.log` for `PANIC` (expect 0), then `taskkill //PID <pid>`. When the operator reports a boot failure, read `run.log`/`crash.log` FIRST — the panic hook always writes the cause there.

## f32 at planet scale

(CLAUDE.md line 832 on 2026-10-19; the water arc detail was in a design document of the first wave spectrum, replaced by `docs/design/sea-waves.md`.)

- **f32 at planet scale is a defect class: never pass planet positions OR unit directions through f32 on the way to a terrain/data sampler.** An f32 UNIT vector quantizes ground position at ~0.4-0.8 m; an f32 global-grid coordinate (lon-derived, ~72k cells) quantizes at ~3.6 m - both drew real artifacts (v0.1010 terrain ripples at the operator bm-7 bookmark; v0.1012 clamp micro-stepping). Keep dirs as DVec3 end-to-end and downcast ONLY at a coarse-data boundary (base heightmap cells are 460+ m, so .as_vec3() is fine THERE and nowhere earlier). GPU/WGSL is f32 by hardware - the discipline there is small magnitudes near the camera (floating origin, anchor-relative patch verts, drawn-shell units). Audit sweep 2026-07-27 (operator request) cleared: mesh vertex path, camera/floating origin, anchors/spin, ballistics, cloud shader units. **The water arc (v0.1017-v0.1018, same day) then proved the GPU edition of the class:** any shader phase/UV computed from a planet-radius-magnitude f32 dot (`dot(dir * r, d)`) carries ~0.5 m quantization that SHIFTS with camera motion - on short wavelengths that is camera-coupled vertex jitter. The established fix pattern: evaluate in the camera-anchored 64 m-modulus domain (`anchw + dvw`, the wave-texture anchor) with wavelengths that DIVIDE 64 and axis-aligned directions, so anchor re-snaps shift phase by exact integers and the CPU f64 twin matches mod 1 exactly (ocean chop trains W4/W5/W6 = the worked example; the lockstep test guards it). Also caught: a CALLER narrowing to f32 before an f64-upgraded function (the buoyancy float) - upgrading a function's internals is worthless if the call site already quantized; check the whole chain.

## SQLite schema changes and ALTER-added columns

(CLAUDE.md line 833 on 2026-10-19; also BUG-046 in `docs/BUGS.md`.)

- **SQLite schema changes: never reference an ALTER-added column from the main schema batch (BUG-046, took the live relay down ~25 min, v0.675.0).** The main `execute_batch` in `src/relay/storage/mod.rs` runs BEFORE the ALTER-TABLE migration block. On a fresh DB, `CREATE TABLE IF NOT EXISTS` includes new columns so everything passes (all unit tests + local smoke tests are fresh-DB); on the LIVE DB the table already exists without them, so an index/trigger/view over the new column aborts the whole batch and the relay dies at startup (exit 3). Rule: indexes over ALTER-added columns go AFTER the ALTER block, and any change to an existing table's shape needs a pre-migration-shape `Storage::open` test (pattern: `opens_a_pre_v0675_database_and_migrates_it` in `src/relay/storage/uploads.rs`).

## Worktree and main build caches filling C:

(CLAUDE.md line 834 on 2026-10-19; also `docs/history/2026-09-27.md` and `docs/history/2026-09-29.md`.)

- **Every worktree agent builds its own full `target/` (about 8 to 10 GB), and they are never cleaned up (disk-full incident, 2026-09-27).** Overnight, parallel worktree builds filled C: completely: builds died with "not enough space on the disk" (os error 112) and the linker's LNK1318. At the time, 56 old worktrees held 451 GB of build caches. Rules: when a worktree agent's branch is merged, delete that worktree's `target/` (build output only: the worktree and its branch stay); give scratch builds a target inside the scratchpad and delete it after; check `df -h /c` before launching a wave of worktree agents. Deleting `target/` never loses work, so it is not the operator-only `clean-worktrees` action, which removes worktrees and force-deletes branches. **The MAIN `target/` grows without limit too (2026-09-29): 1.13 TB, with C: at 91%.** Cargo never prunes: `debug/incremental` was 688 GB, `debug/deps` held 397 old test-binary debug files (245 GB) and 361 old test executables (44 GB), `release/deps` 120 GB. `cargo clean` when C: runs short (no other session building, no game running); the next release build and test build cost about 10 minutes together. A landed worktree (`git cherry main <branch>` prints no `+` line) can go with `git worktree remove --force` while its branch stays; the only local change in each was `.claude/settings.local.json`. **Since 2026-09-29 this is automatic:** the hourly, silent "HumanityOS Dev Disk Guard" task (`scripts/pc-disk-guard.js`, installed by `just install-disk-guard`) deletes the `target/` of any worktree idle 48 h, the main target's `debug/incremental` at 75% full and the whole main `target/` at 85%, and never while cargo, rustc or HumanityOS runs; `just brief`'s DISK row shows when it last ran. Build output only: never source, saves, screenshots or backups.

## Checking the relay build before a push

(CLAUDE.md line 835 on 2026-10-19; recorded nowhere else.)

- **Check the RELAY build before pushing any Rust change: `cargo check --features relay --no-default-features`.** The native check alone is NOT enough — CI deploys with the relay feature set, and a native-only module left ungated breaks it invisibly. An ungated `save_load` (it imports the native-gated `persistence`) kept the Deploy-to-VPS workflow red for 25 consecutive releases (v0.381→v0.414) with nobody noticing, so the live relay binary never rebuilt; fixed v0.416.0 with a `#[cfg(feature = "native")]` gate. Rule: any new `src/` module touching GUI/renderer/persistence/save state gets the native gate. The repo's `just install-hooks` pre-commit runs exactly this check (operator: install it once). **Also: after pushing a Rust release, glance at `just ci` — a red deploy means the VPS is silently running stale code.**

## PowerShell Get-Content and Set-Content

(CLAUDE.md line 836 on 2026-10-19; recorded nowhere else.)

- **NEVER round-trip a repo source file through PowerShell `Get-Content`/`Set-Content`.** PS 5.1's `Get-Content` decodes BOM-less UTF-8 as the ANSI codepage, silently corrupting EVERY non-ASCII character (emoji, arrows, box-drawing in comments), and `Set-Content -Encoding utf8` adds a BOM + rewrites line endings — a "1-line append" becomes a 570-line diff of mojibake. It bit twice within one hour on 2026-07-06 (both times on chat.rs; recovered via `git checkout --` + redoing edits with the Edit tool). Use the Edit tool (with `replace_all` for repeated lines) or a `node` script (byte-exact) for any scripted source edit.

## git commit -F, never -m

(CLAUDE.md line 837 on 2026-10-19; recorded nowhere else.)

- **ALWAYS commit multi-line messages with `git commit -F <file>` — NEVER `-m`, not even a `@'...'@` here-string.** Windows PS 5.1 native-arg re-quoting splits the message and git treats the tail as pathspecs (commit silently FAILS while the subsequent `git tag`/`gh release create` still run → a tag/release on the WRONG commit + uncommitted work). This has now bitten TWICE: the stray `v0.415.0` tag (2026-06-11) AND `v0.421.1` (2026-06-12, a `@'...'@` here-string mangled despite the same here-string working in earlier commits that session — it is content-dependent and unreliable). Use `git commit -F <tmpfile>` + `gh release create --notes-file <tmpfile>` for ANYTHING beyond a single trivial line. After any tag push, `gh release list` to check for a stolen Latest / mislabeled release. The stray `v0.415.0` tag points at the v0.414.0 commit; the tag-triggered Build Desktop App workflow then auto-published a release for it (briefly stealing "Latest" from v0.416.1 — caught 2026-06-11). It is now marked PRE-RELEASE with a warning body. Per the never-delete/re-tag SOP: leave the tag AND the prerelease exactly as they are; we incremented past it. Corollary: any pushed tag gets an auto-release from the workflow, so a mistagged push must be followed by checking `gh release list` for a stolen Latest pointer.

## cargo fmt

(CLAUDE.md line 842 on 2026-10-19; recorded nowhere else.)

- **NEVER run `cargo fmt` (or `cargo fmt -p humanity-engine`) in this repo.** The codebase is NOT maintained rustfmt-clean — a whole-crate fmt reformats ~240 files (huge whitespace churn) and, worse, **moves trailing `// theme-exempt:` / inline comments onto their own line** when the source line exceeds rustfmt's 100-col max_width, which silently BREAKS `theme_token_lint` (the exempt marker must be INLINE on the same line as the `Color32` literal). Match surrounding style by hand. If you ever do run it by reflex, `git diff --stat` before committing — a 200+ file diff means fmt ran; revert the fmt-only files to HEAD and re-apply your real edits manually. (Incident v0.390, 2026-06-08.)

## LNK1318 on Windows test builds

(CLAUDE.md line 843 on 2026-10-19; the lib-test part is BUG-174 in `docs/BUGS.md`.)

- **Windows `cargo test --test <X>` can fail with `LNK1318: Unexpected PDB error; LIMIT (12)`.** Integration tests make cargo LINK the full native `HumanityOS` bin (so it's available via `CARGO_BIN_EXE`), and that bin's debug PDB has grown large enough to trip MSVC's type-server limit. This is an ENVIRONMENT limit, NOT a code error, and it does NOT affect `cargo build`/release (release links fine) or Linux CI (no PDB). Workarounds: (1) **`just test-lib [filter] [--nocapture]`** (`scripts/lib-tests.js`) runs the LIB unit tests (the bulk). **Since 2026-10-09 the LIB test program itself hits LNK1318 too** (BUG-174), so a bare `cargo test --features native --lib` FAILS on Windows; the script builds it with `cargo rustc ... -- -C link-arg=/DEBUG:NONE` (no PDB) and runs it, and `just verify`, `validate-data` and the snapshot recipes all go through it. Measured that day and NOT the cause: the PDB's size (line-tables-only shrank it to 487 MB, still refused), the object count (~2,300), and `strip` (ignored by rustc's MSVC link). (2) The four `src/gui` **file-scanner lints** (`emdash_lint`, `theme_token_lint`, `theme_editor_coverage`, `icon_glyph_lint`) are std-only and import nothing from the crate, so compile + run each standalone, dodging the lib+bin entirely:  `CARGO_MANIFEST_DIR='C:\Humanity' rustc --test --edition 2021 -A warnings tests/emdash_lint.rs -o t.exe && ./t.exe` (set `CARGO_MANIFEST_DIR` because the tests read it via `env!` at COMPILE time). If you genuinely must run a bin-dependent integration test on Windows and hit this, `taskkill //F //IM mspdbsrv.exe` then retry; if it persists it's the size limit, not a stale server. (v0.411, 2026-06-08.)

## The unified binary

(CLAUDE.md line 844 on 2026-10-19; now in the Architecture section of CLAUDE.md.)

- **Unified binary (v0.90.0):** `server/` merged into `src/relay/`, `native/` merged into `src/`, `crates/` eliminated. Single `Cargo.toml` at repo root with feature flags (`native`, `relay`, `wasm`). No workspace.

## VPS and desktop feature sets

(CLAUDE.md line 845 on 2026-10-19; now in the Architecture section of CLAUDE.md.)

- VPS builds use `--features relay --no-default-features` (no GPU deps). Desktop uses `--features native` (default).

## Context rot prevention (superseded advice)

(CLAUDE.md line 846 on 2026-10-19; superseded 2026-10-19, see the note below.)

- **Context rot prevention (CRITICAL for AI agents):** Stale git worktrees cause AI agents to write edits to cached dead file paths. If you see an agent reporting edits to `native/src/` or `server/src/` (paths that no longer exist on main), the agent found a stale worktree. **Fix: run `just clean-worktrees` regularly** to remove all worktrees except main + current. Never trust agent reports blindly. After major restructures, immediately sync your current worktree to main with `git fetch origin main && git reset --hard origin/main` to ensure file layout matches.

**Superseded 2026-10-19.** Two parts of this entry no longer stand. "Run `just
clean-worktrees` regularly" lost to START HERE step 0: that command is for the
operator or an orchestrator only, never a dispatched subagent. And `git reset
--hard origin/main` is safe only inside a throwaway worktree of your own: in the
shared main checkout it destroys other sessions' uncommitted work (the "Sharing
this checkout" section of CLAUDE.md).

## clean-worktrees before it was hardened (superseded)

(CLAUDE.md line 847 on 2026-10-19; superseded 2026-07-01 by the hardened script, see the note below.)

- **`just clean-worktrees` is destructive, not just tidying (incident 2026-07-01).** `scripts/clean-worktrees.sh` runs `git worktree remove --force` AND `git branch -D` (force-delete) on every worktree/branch except main and your current one, unconditionally, no check for uncommitted OR unmerged-but-committed work. Two dispatched subagents' completed, review-approved-minus-one-bugfix work (a spot-light rendering feature and a whole web Accord page) were destroyed this way mid-session, unrecoverable via stash/reflog/any branch, because clean-worktrees ran while their worktrees still held unmerged changes. **Rule: before running `clean-worktrees`, confirm every dispatched agent this session is either merged into main or has been explicitly abandoned.** Committing inside a worktree does NOT protect it, `git branch -D` deletes the branch (and eventually its commits) right along with the worktree.

**Superseded the same day.** `scripts/clean-worktrees.sh` was hardened on
2026-07-01: it now SKIPS a worktree with uncommitted changes or unmerged commits,
and only `--force-unmerged` destroys one (see the script's header). The
"unconditionally, no check" description above is how it behaved before that.

## The forge mirror

(CLAUDE.md line 848 on 2026-10-19; also `docs/admin/forgejo-setup.md`.)

- **The forge mirror PULLS; nothing pushes to it (since 2026-09-29).** git.united-humanity.us is a Forgejo pull mirror of GitHub that fetches every 8 hours by itself, so `just ship` pushes only to `origin`. The local `forge` remote is `https://git.united-humanity.us/shaostoul/Humanity.git`, fetch-only and credential-free (the old SSH push setup, and its GCM warnings, no longer apply: a pull mirror refuses pushes). Health: `just brief`'s MIRROR row reads the mirror's last sync from its API. It was once gone for eight weeks unseen while pushes to it failed with errors ignored; see `docs/admin/forgejo-setup.md`.

## Sweeping the shared checkout (2026-07-30)

(Moved here from CLAUDE.md on 2026-12-12, word for word, when the operator had it trimmed: "Yes, trim it". CLAUDE.md keeps the rule's name and a short form.)

`just ship` refuses when nothing is staged; `just ship-all` sweeps, for when you are genuinely
alone. **`git add -A` and `git commit -a` are banned** while another session may be active (the
tool-guard hook refuses them). Why: on 2026-07-30 a blanket add swept another session's work into
an unrelated commit three times, losing the author's commit message (the only record of WHY) each
time, and one sweep came within a minute of putting a renderer mid-refactor that did not compile
on main. `just mine` and `just ship` warn when the staged set spans three or more lanes, the
signature of an accidental sweep.

## A local commit pushed by another session (2026-12-14)

The base-service session committed seam 1 (175 files) in the shared checkout, rebased it onto a
newly pushed commit, and started the native and relay checks of the combined tree before pushing.
Meanwhile the organisations session committed its own fix on the same shared `main` and, at 21:13, pushed:
`git push` sends every commit under HEAD, so seam 1 went to origin (and to CI and the deploy) with
its last checks unfinished; they passed only afterwards (native with no warnings, the relay build). Nothing stopped it.
Rule (CLAUDE.md, shared checkout): in the shared checkout a commit is effectively pushed the moment
it exists, so run the checks on the staged tree BEFORE committing and push in the same step; and
before any push, `git log origin/main..HEAD` must list only your own commits (the organisations
session's fix for its side, the same day). Integrating someone else's pushed commit first is a
`git rebase` of an unpushed commit; do that before the checks, not after. `just ship` now refuses to commit while anything waits unpushed under HEAD (`node scripts/lanes.js --check-push`, before the commit, so a refusal strands nothing; seen red on a scratch clone with a planted commit).

## A launched session in the shared checkout (2026-12-21)

The orchestrator launched the Chinese translation session without naming a folder of its own, so it
started in `C:\Humanity` itself, where four of the orchestrator's commits stood unpushed with their
checks still running. A commit and a push from it would have sent those out unchecked, and its edits
would have changed the tree under the running tests. The orchestrator noticed from its first report and
told it to move, and it made its own worktree before it edited anything. The operator: "We need to put
in a fix to make sure that doesn't accidentally happen again."
Rule (CLAUDE.md, shared checkout): a session launched by another works in a worktree of its own. Told
at its start and held by the guard since then (`scripts/hooks/main-checkout.js`): Claude Code marks a
launched session in the first line of its transcript, which is how the guard knows it from one the
operator opened.

## The Known gotchas as CLAUDE.md stated them on 2026-12-18

(Moved here from CLAUDE.md on 2026-12-18, word for word, when it was trimmed again; operator: "Maybe it'll save tokens and reading time?" CLAUDE.md keeps the rule's name and a short form, with its full force.) Where the two differ, CLAUDE.md wins.

Each is a rule and its why; the incident stories are in `docs/history/gotcha-incidents.md`. Project
hooks (`.claude/settings.json`) refuse several before they run: a sweep of the shared checkout
(`git add -A`/`.`/`-u`, `git commit -a`, a pathless `git stash`, `git reset --hard`, `git checkout
-- .`; allowed inside your own worktree), `cargo fmt`, a PowerShell write to a repo file, a backtick
in a double-quoted bash string or unquoted heredoc, and on Windows cargo output filtered by a
forward-slash path (cargo prints `src\gui\x.rs`; filter on the message). A false refusal is a guard
bug: add the case to `scripts/tests/tool-guard.test.js` and fix it, never work around it.

- **NEVER run `cargo fmt` in this repo (any form).** The repo is not rustfmt-clean: a fmt rewrites ~240 files and breaks `theme_token_lint`. Match surrounding style by hand; if it ran, revert the fmt-only files that are YOURS to HEAD.
- **NEVER round-trip a repo file through PowerShell `Get-Content`/`Set-Content`**: PS 5.1 garbles every non-ASCII character and adds a BOM. Use the Edit tool or a byte-exact `node` script; `scripts/check-encoding.js --fix <file>` repairs a garbled file.
- **Commit anything beyond one trivial line with `git commit -F <file>`; NEVER `-m`** (release notes: `--notes-file`): PS 5.1 quoting makes the commit fail silently while a following `git tag` lands on the wrong commit.
- **`just clean-worktrees` is OPERATOR/ORCHESTRATOR ONLY.** It destroyed agents' unmerged work three times in one day. Re-sync a stale worktree of YOUR OWN with `git fetch origin main && git reset --hard origin/main` inside it, NEVER in the shared checkout.
- **Before pushing any Rust change, also run `node scripts/warnings-ratchet.js relay`**, CI's own relay check (`cargo check --workspace --features relay --no-default-features --lib --bins --tests`); the plain `cargo check --features relay --no-default-features` skips the crates' tests and passed d5ef0196f's E0433 (2026-12-15). CI deploys the relay build, and an ungated native-only module breaks the deploy invisibly. A new `src/` module touching GUI, renderer, persistence or save state gets `#[cfg(feature = "native")]`. Stage new untracked `.rs`/`.ron`/`.csv` files by name too: CI's fresh checkout lacks them.
- **Windows `LNK1318` when linking tests is an environment limit, not a code error**: use `just test-lib`, never a bare `cargo test --lib`, and `just lints` for the std-only lints. Running one lint or one bin-dependent test by hand: `docs/history/gotcha-incidents.md`, LNK1318.
- **Compiles take turns for memory (the build slot).** Never write your own "build when free" loop, never run two cargo commands of yours at once, never delete `.cargo\config.toml`. `just test-lib` refuses to repeat a passed full run (`--force` runs it) and logs a failure that passes alone as FLAKY. Detail: `docs/ai/builds.md`.
- **Verify every renderer, pipeline, bind-group or shader change by BOOTING the release exe AND ENTERING THE WORLD: `just verify-runtime`.** When the operator reports a boot failure, read `%APPDATA%/HumanityOS/logs/game.log` and `game-crash.log` FIRST (`game.prev.log` once he has reopened the app). Detail: `docs/ai/renderer.md`.
- **f32 at planet scale is a defect class** (the planet-scale rule). On the CPU keep planet positions AND unit directions in f64 (`DVec3`) all the way to a sampler, callers included; on the GPU keep magnitudes small near the camera. Detail: `docs/ai/renderer.md`.
- **NEVER open a running relay's live `relay.db` with the `sqlite3` tool (any query, any user)**: on 2026-11-22 a read-only check deleted its `-wal` and `-shm` under both relays. Read through the relay's API, or query a copy. Detail: `docs/ai/storage.md`.
- **SQLite: never reference an ALTER-added column from the main schema batch in `src/relay/storage/mod.rs`**: the live relay dies at startup while every fresh-database test passes (BUG-046; a lint enforces it).
- **Build caches fill C:**: each worktree's `target/` is 8 to 10 GB and cargo never prunes. Put a scratch build's target in the scratchpad and delete it after; deleting `target/` never loses work. Detail: `docs/ai/orchestrator.md`, section 5.

## Building and testing: the passages behind docs/ai/builds.md

(Moved here from `docs/ai/builds.md` on 2026-12-22, word for word, when it was condensed; operator,
2026-12-18: "Are there any other docs that we should clean up? Maybe that we can condense? Maybe it'll
save tokens and reading time?") Each passage is whole, so parts of it repeat what the document still
says. Where the two differ, `docs/ai/builds.md` wins; a note says so where a passage was already out
of date when it moved. "Above" and "below" mean places in the old document.

### The machine, and the memory that runs out

One PC: 32 GB of physical memory, 6 cores, a 100 GB page file since 2026-10-23 (commit limit
about 132 GB; it was 8 GB before, and out-of-memory kills were seen 13, 11 and 21 times on
2026-10-20, 21 and 22). Several sessions build on it at once, each in its own worktree. One
compile of our crate (`humanity_engine`, about 600k lines in one crate) peaks near 10 GB of
private memory. Memory, not CPU, is what runs out: with the bigger page file a crowd of compiles
no longer dies, it pages, and then every one of them crawls and so does the operator's PC. On
2026-10-23 at 11:58 there were 80 cargo and rustc processes and 690 MB of free physical memory.

### Why a push runs only what it touches (2026-12-20)

The operator's decision of 2026-12-20 ("Yeah, let's try it and see how things go"): before a push,
run only what the change can break. Six or seven sessions each ran `just verify` before every push,
up to 40 minutes, most of it waiting in the build slot for memory, re-running tests of code the
change never touched; GitHub's Verify (`.github/workflows/verify.yml`) already runs every member's
lib tests on every push (about 13 minutes, on Linux) besides check and lints, and a release runs
`just verify` whole.

### The warnings ratchets on every push, until 2026-12-21 (a row of the table)

| Runs | When | Why that trigger |
|---|---|---|
| warnings ratchet `native` and `relay` | a `.rs` file, a manifest, `Cargo.lock`, the toolchain, `.cargo/`, `vendor/` or the ratchet changed, or any path is gone | CI deploys the relay build. Nothing else can add a warning, and a deleted file may be one a source embeds. Until 2026-12-21 they ran on every push, and a docs push stood 50 minutes in the build slot for them |

### The data files a test reads (2026-12-20)

**A data file is code for every test that reads it (2026-12-20).** On 2026-12-20 06c75e6b4 gave
`data/machines/home_cell.ron` a Food loop, and the engine's `where_you_live_in_words`, which loads
that file and asserted it had none, went red on GitHub's Verify; the plan for a `data/` path had
been validate-data and no lib tests. Now each changed `data/` file (except `data/library/`, which
has the Library check) brings in the members whose sources name it, searched in what their lib
tests compile (each member's `src/`, its `*_tests.rs` files included, and its `build.rs`; never the
root's `tests/`, whose std-only lints `just lints` runs on every change), and their dependents:

- **By its file name**, anywhere: a string, a comment (tests here cite their data in comments), an
  `include_str!`. `"home_cell.ron"`, `machines/home_cell.ron` and `/data/machines/home_cell.ron` name
  it; `my_home_cell.ron` and `home_cell.ron.orig` do not. Case counts (CI runs on Linux).
- **By its folder**, for loaders that read a folder whole or a file in it by a computed name. In any
  source file: `data/<folder>/{...}`, `"<folder>/{...}"`, or `.join("<folder>").join(<not a
  string>)`. In a source file that scans folders (`read_dir`, `WalkDir`, `glob`): `data/<folder>`
  anywhere, a path string naming the folder or its tail (`"music/genres"`, `"ship/orders"`), or the
  folder as one word used as a path piece: `.join("genres")`, a `const ..: &str = "homes"`, or an
  element of a list it walks (`for d in ["moods", "genres"]`).
- **Not**: a parent folder (`"music"` named in a scanning file does not reach every sample under
  `data/music/samples/`), or a folder word elsewhere. Measured that day, one-word strings in
  scanning files were mostly JSON keys, role names and page ids (`"server"`, `"items"`, `"admin"`),
  and a folder word in a file that scans nothing (`"wallet"`, `"site"`) was a page name.

The node rig tests read data too, and GitHub's Verify runs them on every push (its tooling job runs
`just rig-tests`; its check job runs `help-topics.test.js` and `game-example.test.js` over
`data/help/topics.json` and `data/game_example.json`). So the same search runs over every
`.js`, `.mjs` and `.cjs` file under `scripts/` (not `node_modules`, and not
`verify-changed.js` itself, whose comments cite data paths as examples and which reads none of
them), with `path.join(ROOT, 'data', '<folder>')` counting as `data/<folder>` in a file that calls
`readdir`; a hit runs `just rig-tests`. All of `scripts/`, not only what a test loads: a test
that spawns a script by its path is no import to follow, and a script too many costs one rig-tests
run where a script too few costs a red Verify. Measured that day: 648 of the 1,373 data files run
the rig tests (189 of them fonts, which `scripts/fonts-script-table.js` reads whole), and only 17
of those run no lib tests.

The plan prints why, one member a line: `humanity-engine <- data/machines/home_cell.ron (named in
src/engine/crossing_tests/farming_life_support.rs and 10 more files)`, or `(its folder, read whole,
named in ...)`. The search is one plain read of the members' sources and the scripts in node, only
when a `data/` path changed: a data-only plan took 0.7 to 1.2 s against 0.2 s before. What it means in practice,
measured over the 1,373 shipped data files outside `data/library/` and the workspace's 10 members:
468 bring in no lib tests (most are music samples nothing names; the rest data nothing reads), 382
the engine's alone, 240 the engine's and one crate's, 46 three or four members', and 237 eight or
more (a file the core embeds or names reaches the core and its seven dependents).
`data/i18n/en.json` reaches 9 members and `data/gui/theme.ron` 8, because their tests read them.

Its own test, `scripts/tests/verify-changed.test.js` (in `just rig-tests`), feeds it path lists, a
workspace in `cargo metadata`'s shape, and for the data rule a small workspace on disk whose sources
name data the way the real loaders do; seen red with the dependents' closure taken out, with
`Cargo.lock` dropped from the every-member list, with the KAT scripts' paths unread, against the
plan before the data rule (and the "brings in nobody" cases with the rule broken four ways on
purpose: `data/library/` not excluded, names matched as substrings, folder words counted in a file
that scans nothing, a parent folder's read counted), and with a step naming a script that is not
there (the website's example script was renamed the day the recipe landed, and every run failed
that step until this check).

### Why BUG numbers are given at the push (2026-12-20)

<!-- bug-numbers:off (this passage explains the placeholder; scripts/bug-numbers.js leaves it alone) -->
Seven parallel sessions each took "the next free BUG number" from main when they started a fix and
landed hours later: in one afternoon BUG-570 was claimed twice, 571 three times and 578 twice, and
the orchestrator handed numbers out by message. Now nobody takes a number while working:

- **While you work**, a new bug is `BUG-NEW` (a second in the same change `BUG-NEW-2`, then
  `BUG-NEW-3`) everywhere the number goes: its entry's heading `## BUG-NEW: <what broke>` in
  `docs/BUGS.md` (required: exactly one entry per placeholder), comments, test doc strings, other
  docs and the commit message. In names, `BUG_NEW` and `bug_new`. The rules are at the top of
  `docs/BUGS.md`.
- **At the push**, `scripts/bug-numbers.js` fetches main, reads its highest `## BUG-N`, and gives the
  placeholders the next numbers in the commits about to be pushed (`origin/main..HEAD`), in the files
  they change and in their messages, printing `BUG-NEW -> BUG-582`. `just ship` runs it between its
  commit and its push. **Before any `git push` by hand, run `just bug-numbers`** (`--dry-run` shows
  what it would assign).
- **In this shared checkout** it never rewrites the working tree or the index from the new commit:
  it applies the change to them as a patch, so another session's uncommitted edits, its own
  placeholder entry beside yours included, stay as they were. If another session's edit sits on a
  line to be numbered, it changes nothing and names the file.
- **A push refused because main moved**: bring your commit onto main, then `just bug-numbers`
  again. A heading you added whose number main took meanwhile moves to the next free one, on your
  own lines only; main's entry and every line main had stay.
- **Merges**: an agent's branch and a cloud pull request keep their placeholders until the merge;
  the orchestrator numbers each merge before merging the next (two changes that each wrote
  `BUG-NEW` are two bugs; the script refuses two merged changes that bring placeholders in one run).
- **A `git push` by hand from a Claude session** gets a warning first (`scripts/hook-push-guard.js`,
  the PreToolUse hook on `git push`) when the commits it sends to main still hold a placeholder.
- **The guard**: `node scripts/bug-numbers.js --check` (in `just lints`, so in every
  `just verify-changed`, and in GitHub's Verify) fails when main holds a placeholder (on this PC
  `origin/main` as last fetched; on GitHub the pushed commit; a pull request may carry them) or
  when `docs/BUGS.md` heads two entries with one number. Your own unpushed placeholders never
  fail it.

Tested by `scripts/tests/bug-numbers.test.js` (in `just rig-tests`) on throwaway repositories with
a fake origin, each guard seen red by breaking it in a copy (its header lists them).
<!-- bug-numbers:on -->

### The build slot: how each of its rules came about

For each compile of our crate (the 700 dependency crates are not gated) it:

- **waits** until free physical memory (and, second, free commit memory) has room for the
  compile's expected peak plus 2 GB, counting what compiles already running may still grow by
  and what compiles waiting longer need. First come, first served; a small compile passes a big
  one when both fit, or while a big one runs (below). It says so on the build's output, with the numbers and what is
  running, and gives up waiting after 60 minutes (compiling anyway, loudly).
- **never waits on room only the head of the line could free** (2026-11-14). With NONE of our
  compiles running, the first compile in line that fits on its own with half the margin starts.
  Usually that is the head: nothing of ours can grow beside it, since everyone behind waits for
  it. When even that leaves no room for the head (the rest of the machine holds the memory), the
  first compile behind it that fits goes instead, one at a time, and the head is first again the
  moment it finishes. Before this, a 14.4 GB lib-test needing 16.4 GB with 16.3 GB free and
  nothing compiling held 14 compiles behind it for 17 minutes, and then peaked at 10.7 GB. The
  rule is `decide()` in the wrapper's source; its tests simulate the line, red on the old rule.
  `just build-slot-status` lists the line in order with what the rule says to each.
- **lets a small compile pass while a big one runs** (2026-12-21). A compile that needs at most 3 GB
  (`HOS_BUILD_SLOT_SMALL_MB`) starts when it fits, with the full margin, beside what the running one
  may still grow by, ahead of bigger ones that wait for that one to end. It never goes ahead of one
  that could start that moment. Once the big one ends no small one passes, so the next big one waits
  at most for the small ones already compiling. Before this, one 9 GB release compile ran with 11 GB
  free while 17 compiles of 1.5 GB (10 to 60 s each) stood behind a 9.5 GB one that could not start
  before it ended, and nothing landed for two hours.
- **stops waiting for room the machine never has** (2026-12-08). A head that cannot fit even
  with none of ours running starts once it has waited 10 minutes (`HOS_BUILD_SLOT_IDLE_WAIT_MIN`),
  at the next moment none of ours runs, and nobody behind it is passed ahead of it after that.
  Before this, the engine's lib-test expected 18.1 GB (its largest of ten, 16.9 GB, plus 10%)
  while this PC never had more than 17.2 GB free, so every lib-test waited the full 60-minute
  ceiling, and agents switched the slot off to get past it. Waiting longer frees nothing of
  ours; the out-of-memory retry stays the net.
- **retries** a compile that died of memory (exit 0xC0000409, "memory allocation of N bytes
  failed", "LLVM ERROR: out of memory", Win32 error 1455, E0786), up to three attempts, asking
  for more room each time. The dead attempt's error lines are not passed to cargo, so a compile
  that succeeded on its second try shows no errors. Every retry is a line in
  `%LOCALAPPDATA%\HumanityOS\build-slot\oom-retries.txt`.
- **learns** each kind of compile's peaks (the whole process tree, the linker included) and its
  CPU seconds, in `peaks.txt` beside it: the commit peak (from a Windows job object), checked
  against free commit memory, and since 2026-11-14 the working-set peak (each process of the
  tree's own peak, summed), checked against free physical memory. Before, the commit peak was
  the physical need too, and a compile commits about a fifth more than it ever holds in RAM: the
  deadlocked lib-test's 14.4 GB was 13.4 GB of commit plus 10%, where its working set had peaked
  at 11.4 GB (12.2 GB with the 10%). Each need is the largest of the kind's last ten plus 10%,
  so one full compile among incremental ones sets it (a lib-test is 13.3 GB full, 10.7 GB
  incremental); the physical need is never below 3/4 of the commit need.

### A dead entry held the build line for 30 hours (2026-12-14), and a waiting compile holds a job (2026-12-20)

**A compile "running" for hours at 0 MB is a dead entry (seen 2026-12-14).** The slot takes a
process it may not open for alive, so when Windows hands a dead compile's process number to a
service (pid 17792 became `RzChromaStreamServer.exe`), its `held-<pid>.txt` holds the line: for
30 hours the engine's lib-test never saw "none of ours running" and every compile behind it
waited the 60-minute ceiling, about an hour per cargo step for three agents. Check with
`tasklist //FI "PID eq <pid>"`: if that number now names another program, delete that one file
in `%LOCALAPPDATA%\HumanityOS\build-slot\`, which is what the slot does itself for a process it
can see is gone. The lasting fix (a process we may not open is not one of our compiles) is open
work.

**A compile waiting in the slot holds one of its cargo's four jobs (seen 2026-12-20).** Cargo
counts the wrapper as a running compile, so while our compiles wait, that build's dependency
compiles stop too. A cold build of the workspace's lib tests compiled 453 dependencies in 4.7
minutes, then sat 26 minutes and more with nothing compiling: its four jobs were four small compiles
of ours (three of the crates' shared build script and one of `humanity_core`, 1.5 GB each) waiting
with 10.7 GB free, behind three other sessions' lib tests that each needed 20.1 GB, which a small
compile could then pass only when both fit. Since 2026-12-21 it also passes while a big one runs
(above). Still open: with none of ours running and a head that never fits, the small ones go one at a
time until the head is overdue.

### Six type errors hidden by a path filter (2026-12-10)

On Windows cargo and rustc print paths with BACKSLASHES (`src\gui\pages\stuff.rs:289:5: error[E0308]`),
so a filter like `grep -E "^(src|crates)/.*error"` matches nothing and a build with errors looks
clean (2026-12-10: six type errors hidden, a second ten-minute compile to find them; it had happened
before). Filter on the message: `grep -E "error|warning|Finished|could not compile"`, so the last line
also proves the filter saw the end; to match a path, accept both separators (`src[/\\]`). Never take
an empty filtered result as a pass without that final line or the exit code. The tool guard
(`scripts/hooks/tool-guard.js`, rule 5) refuses, on Windows, a grep or rg of cargo's or a just
recipe's output for a forward-slash source path that does not also take a backslash. Only a
filter in the same pipeline counts: a grep after `;`, `&&`, `||` or a new line reads its own file
and is allowed (a false refusal of the same day, fixed with its test cases).

### The test-run policy, with the freezes and flakes behind it

`just test-lib` (scripts/lib-tests.js) and `just verify` apply the policy CLAUDE.md asks for.
Since 2026-12-12 CI runs the same script on every push, on Linux (`.github/workflows/verify.yml`,
job `native-tests-linux`, with `--force`): the build peaks at 11.8 GB of the runner's 16 GB, and
the tests take about 13 minutes. The runner has no CJK font, on purpose: the app ships its own
(`data/fonts/noto-cjk/`, since 2026-12-13), so the tests that draw Chinese, Japanese and Korean
prove the bundled one. Its first run found 16 tests that failed
only on Linux: a path joined as one piece where Windows writes `\`, a program named with `.exe`,
an error Linux names differently (NotADirectory where Windows says NotFound). Write a test so it
passes on both.

The policy:

- A FULL run that passes is recorded against the identity of the whole checkout (the commit's
  tree, every changed or untracked file's content, `rustc -V`, the features). A full run asked
  for on the same identity is refused, exit 0, naming when it passed. `--force` runs it anyway.
  A run with a filter is never refused.
- One character per test on the screen (the script turns the test program's line per test into
  its mark, so it knows which tests finished); `--verbose` gives every line.
- One to five failures are each run again, alone, by exact name. One that passes alone is
  reported FLAKY (a banner), written to `data/coordination/flaky-tests.jsonl` with its first
  failure's message, and does not fail the run. One that fails again is a REAL FAILURE. More
  than five failures are not timing, and none is rerun.
- **"Passed alone" is proven, not assumed (2026-11-21).** On 2026-11-20 a deterministic failure (a
  `{name}` placeholder in `data/i18n/en.json`, `every_placeholder_is_double_braced`) was logged
  FLAKY and the run exited 0: the word was corrected while the suite was still running, and the
  rerun read the corrected file. Now a FLAKY verdict needs the rerun's output to name that test ok
  with exactly one pass, AND the checkout (the same identity as the pass record) and the failed
  test program (size and time: another cargo command can relink it) unchanged since the run began.
  Otherwise it is **NOT PROVEN A FLAKE**: the run fails, the banner lists what changed, and no
  ledger line is written. Ledger lines written since carry `same_inputs: true`; older lines were
  never checked, so an old line is weaker evidence. So: do not edit files a running suite reads
  (`data/`, `tests/`, `scripts/`, `web/`, `docs/`) and expect its flake verdicts to hold; if you
  fixed something mid-run, the run will say so and fail, and that is correct.
- **A run where no test ran is not a pass (2026-11-21).** `just test-lib "a|b"` used to run nothing
  and exit 0. A filter is a plain piece of a name (no `|`, no wildcard; several filters are several
  words: `just test-lib net::webrtc kdf::`), and a run in which no test ran fails with NOTHING RAN,
  saying whether nothing matched or every match is `#[ignore]`d (add `--ignored`). `--list` is not
  a run. A full pass is also recorded only if the checkout did not change while it ran.
- A FLAKY line is a lead, not a verdict: "passes alone" is also how a bug that shows only under
  load looks. Of the four tests that failed under load on 2026-10-21, three waited on the clock
  and one was BUG-201, the file link losing datagrams on a loaded machine. A test that comes
  back to the ledger gets its cause found (run it many times beside a busy machine, before and
  after); the fix is a test that waits for the event it means, never a longer timeout.
- **The causes the 2026-11-15 sweep found, so the next timing test is written right:**
  - A wait ends by TIME, never by a count of turns or frames: the web tests' `settle()` gave up
    after 5000 idle turns, about 27 ms, less than one WebCrypto call takes on a busy machine
    (`choice-web.test.js`).
  - A budget against a baseline measures the two through the same moments, TAKING TURNS (since
    2026-11-21 the baseline is timed among the subject's own blocks), and takes each block's fastest
    of several renders where the work is deterministic
    (`crates/humanity-music/src/tests_cost.rs`); a baseline read before or after judges the load.
    Where two paths respond to load differently (reading freshly written rings against reading
    straight through), even that moves the ratio: the suite keeps a loose bound and the fine one
    runs on a quiet machine (`just music-quiet-budgets`, `#[ignore]`d `quiet_*` tests).
  - A count read the moment a reply arrives races the thread that adds to it: wait for the count
    (`net_live.rs`). A clock the code owns is frozen for the test (`DmRateLimits::freeze`).
  - A watcher that POLLS misses whatever lives shorter than its interval: the build slot's tree
    watch listed the job's processes every 200 ms and a tiny bin's link fell between two listings
    (its ledger line read rustc's own working set). It now waits on the job's notices and opens each
    process as it joins (`TreeWatch` in `scripts/build-slot/hos-build-slot.rs`), and its test
    stretches the listing to 10 minutes so only the event can pass it.
  - A fixed budget with no baseline is a load test: the per-voice and bass toolkit budgets measure
    beside a baseline the same way (`tests_cost::voice_blocks`).
  - A slowdown that lasts the whole run is neither an interruption nor a slower program (2026-11-21):
    another program on the core's other hyperthread, its cache and its memory made the music's
    calm score 1.5 to 1.85 times slower while its thread ran the whole time, so the thread's own CPU
    time read the same as the wall clock and a minimum of several renders kept it. A time budget
    divides by a YARDSTICK timed among the subject's own blocks: fixed arithmetic that shares no code
    with what is judged (a baseline made of the judged code slows with it and hides a regression),
    whose slowdown under every load measured is at least the subject's, never divided by less than 1
    so a quiet machine holds the figure exactly (`tests_cost::Timed::cost`). Prove it both ways: busy
    threads on every logical processor beside the gate must not fail it, and a spin of known cost
    planted in the measured path must.
  - A hang guard is sized for a machine whose every core is busy: Windows lets a starved
    below-normal thread wait about four seconds before it boosts it.
  - A value held for the whole process (a static) that one test switches is never read by a test
    running beside it (2026-12-19): the thread-preview test compared two reads of the phone preview
    its neighbour turned on and off (BUG-560), and a voice message's recorder was refused while the
    voice session's test held a session (BUG-562). The reader keeps a value of its own thread
    (`device::set_phone_preview_here`), or the two take a turn (`net::voice::TEST_SESSION_TURN`).
    Prove it with a stand-in neighbour that switches the value without pause: the old test failed
    1,499 times in 2,000.
  - The app's own limits are not shortened "for tests" (2026-12-19, BUG-561): the updater's read
    limit was 400 ms under test so one silent-server test ended quickly, and every updater test's
    local server, itself a below-normal thread, then had 400 ms to answer on a busy machine. The
    tests keep the app's limit; the one test about silence gives its own agent a short one.
  - A test that only fails under load can be a real defect only load shows: "pictures from ffmpeg:
    0" was the player's clock running while a starved ffmpeg started, so a short clip wrapped
    before its first picture forever; the player now waits for a stream's first picture
    (`VideoPlayer::hold_for_first_picture`), pinned without load by a test that slows ffmpeg's
    start on purpose (`a_slow_ffmpeg_start_skips_no_picture`).
- `--run-timeout-min N` limits the test RUN, not the build before it or a wait in the slot.
- **A run that prints nothing for 15 minutes is stopped and fails** (`--stall-min N`, 0 = never),
  naming the tests that were in flight. On 2026-11-01 the full run froze at 3,852 of 5,584 for two
  hours, burning CPU, without one "has been running for over 60 seconds" line. The silence is
  libtest's own: its main loop joins each finished test's thread BEFORE printing that test's
  result, and its 60-second warnings come from the same loop, so a thread that reports and then
  cannot exit stops every line after it (scripts/tests/fixtures/lib-tests/tiny_suite.rs makes
  that hang on purpose; plain libtest stays silent past 60 s). libtest starts tests in name order,
  so the suspects are the first unfinished ones, at most one per test thread. Run with
  `--test-threads 1`, libtest writes each name as its test STARTS, so a run that stops on a
  half-written `test x ... ` names the test that was running, said first on its own line; with
  more threads it writes a name only once its test has ended, so a half line there is a finished
  test cut off mid-print and is never named a suspect.
- **The report reads each of the program's two streams on its own (2026-11-21).** libtest writes a
  result line to stdout in two writes (the name, then the result) and the GPU watchdog writes to
  stderr from its own thread, so read as one text a watchdog line could land inside libtest's
  line: under load the report repeated `test ignored_unless_asked ... GPU TEST STILL RUNNING: ...`
  as one line, and the policy test that wants the watchdog line on a line of its own failed only
  when the machine was busy. libtest's report (results, failures, the summary, a rerun's proof) is
  read from stdout, the watchdog's lines from stderr, each repeated on a line of its own; the saved
  `.log` keeps both as they arrived, which is what the screen showed (`scripts/lib/test-output.js`).
- **Before a stalled (or timed-out) program is stopped, every thread's stack is dumped**
  (2026-11-14): `target/lib-tests/hang-<time>-<program>.stacks.txt`, beside `.log`, the run's
  output up to then, and the report prints the frames of each thread named after a test (libtest
  names them so): which test is stuck, and where. The dumper is
  `scripts/stackdump/hos-stackdump.rs` (std-only Rust, dbghelp's StackWalk64 over each thread,
  each suspended only for its walk), built by `scripts/lib/stack-dump.js` into
  `target/test-cache` like the lints. It runs itself below normal priority and takes symbols only
  from the program's own folder (never a symbol server). Use it by hand on any frozen program:
  `node -e "console.log(require('./scripts/lib/stack-dump.js').dumpStacks(<pid>, 'stacks.txt'))"`.
- **Beside the operator's GPU game, the tests that open a GPU device stand down.** That freeze
  was beside helldivers2.exe, at the tests that open a real device (renderer::scene_target's
  round trips run in every full run), and the same run passed in 232 s once the game closed.
  Before a run, scripts/lib-tests.js asks scripts/lib/machine-guard.js which of his GPU-heavy
  programs run (scripts/lib/operator-apps.json, or his own HumanityOS); when one does, every test
  that would open a device asks `humanity_core::test_gpu::may_use()` (crates/humanity-core/src/test_gpu.rs) first and returns
  early, and the script names them in a GPU TESTS NOT RUN banner (libtest counts them as passed).
  The pass is recorded without them: the next full run on the same tree, once the game has
  closed, runs just those and then records the full pass. `--gpu-anyway` runs them beside it
  (they may hang the run). A renderer change verified beside his game is not verified on the GPU
  until that follow-up run: say so.
- **A test reaches the GPU only through `src/renderer/test_gpu.rs` (2026-11-14).** Write
  `let Some(gpu) = crate::renderer::test_gpu::open(Ask::new("my test")) else { return };` and use
  `&gpu.device` and `&gpu.queue` (`Ask::features` for features it needs, `Ask::adapter_resolution`
  for big textures); hold `gpu` to the end of the test. Never make a `wgpu::Instance` or call
  `request_adapter` / `request_device` in a test: `tests/gpu_test_gate_lint.rs` (in `just lints`
  and CI) fails on one. Why: on 2026-11-14 the full run froze at about 4,140 of 4,440 in run
  after run, game or no game. A thread dump of the frozen program proved a deadlock in NVIDIA's
  OpenGL and Vulkan driver (nvoglv64.dll) against Windows' loader lock: each GPU test made its own
  `Instance::default()` (in a debug build every backend, OpenGL and Vulkan included) and dropped
  it, one test's driver thread exited (holding the loader lock, waiting for a driver lock) while
  another test held that driver lock and loaded a DLL, and every finished test thread then
  waited to exit, libtest's `join` included. Before the helper: 4 of 13 runs of the GPU tests
  froze. The helper opens the game's own backend (DX12 on Windows, as `Renderer::native_pages_gpu`),
  ONE instance and adapter for the whole program, never dropped, and gives each test its device
  in turn (CPU tests stay parallel). A device or adapter that does not come within 60 s fails the
  test, naming it, and every later GPU test fails at once; a test that holds the GPU past 60 s is
  named on stderr (around libtest's capture), and past 10 minutes the watchdog stops the program
  with that name, before lib-tests' 15-minute stall stop. lib-tests.js passes
  `HUMANITY_TEST_GPU_TURN` and, on a stop or a crash, says who held the turn, and passes
  `HUMANITY_DXC_DIR` (the game's DXC, found as the rigs find it) so the tests' DX12 shaders do
  not compile on the slow FXC.

### The lints before each was compiled once (2026-10-23)

`just lints` (scripts/run-lints.js) compiles each lint once per content (its source, `rustc -V`,
the checkout's path) into `target\lint-cache\`, runs four at a time, and runs EVERY lint: a red
one no longer hides the ones behind it. 32.7 s before, 7.4 s cold and 3.9 s warm after
(2026-10-23). Since 2026-11-14 there is no hand-kept list: `--all` discovers every `tests/*.rs`, minus
the excludes in `scripts/test-discovery.json` (each with its reason); `node scripts/run-lints.js --all
--list` prints the set. Each lint, one line apiece: `docs/contributor/checks-and-lints.md`.

### A red run restored with an old timestamp

A break-and-restore red run (edit the source, see the test fail, put the file back) must restore
the file with a NEW modification time: `fs.writeFileSync(path, keptText)`, `cp`, or `touch` the
file afterwards. Node's `fs.copyFileSync` on Windows keeps the kept copy's old timestamp, so cargo
sees the source as unchanged and links the deliberately broken build: the next "green" run is
either a false failure on correct code or, worse, a stale binary. Two agents hit this on
2026-11-29 (the DM key schedule's red checks; a federation test failing on correct code in the
profile-links branch) though it had been recorded once before (2026-11-24).

### The check against a real browser, in full (2026-11-07)

Every other WebRTC test is the app against the app (str0m against str0m). This one is the desktop
app against a real browser's WebRTC (Chromium: BoringSSL's DTLS, its SRTP, its SCTP), which is what
a person on the website calling, or sending a file to, a person on the desktop app meets. It was
built when the str0m 0.20 -> 0.25 move (commit 78072c92c) put a different DTLS stack (dimpl 0.9 on
RustCrypto) under the calls and the device-to-device files.

- **What runs.** `src/gui/crossing_tests/webrtc_browser.rs`, an `#[ignore]`d lib test, is the judge and the
  desktop side: the app's own `WebrtcManager` and `FileLink`, driven the way the engine drives them,
  the app's Opus encoder and decoder. `scripts/browser-webrtc.js` starts a headless Chromium (Chrome,
  else Edge, `HOS_BROWSER` for another) on a throwaway profile, on a pipe, and points it at
  `scripts/browser-webrtc/harness.html`, which loads the WEBSITE'S own call and file scripts from
  `web/`, unchanged and in `web/chat/index.html`'s order, over stand-ins for the sign-in, the sealed
  DMs and the rows on screen (`stand-ins.js` says why each is fair). Between them, the relay's own
  forwarder (`call_forwarder::serve`) on 127.0.0.1 with credentials from the relay's own `CallKeys`;
  the test plays the relay's chat socket (routing, the file-pass check, `file` on a dial).
- **What it judges.** Two calls (the browser dials, then the desktop dials): the browser's own
  `getStats` says the DTLS transport is connected on a relay-to-relay path with inbound audio
  packets arriving and their energy rising, and the desktop decodes sound from the browser that is
  not silence. Two files, one each way and back to back (the order found BUG-274): the far end's
  file has exactly the bytes sent; the browser's is the file it saved (its download), after its own
  piece and whole-file checks. Whichever side offers, the browser is the DTLS client and the app the
  server (str0m answers `passive`, Chromium `active`), as with every browser the product meets.
- **What it does not cover** (the test file's header lists it): the real relay process (its chat
  socket, sign-in and reach rules; the forwarder's protocol and serving loop ARE the real ones),
  the sealed DMs, voice rooms, the Direct call modes, Firefox and Safari, a real network. Everything
  is on 127.0.0.1, which needs Chromium's `--allow-loopback-in-peer-connection`: without it Chromium
  asks the forwarder only from the computer's network addresses, which Windows does not let reach
  127.0.0.1, and no relayed address comes. The browser still opens its usual WebRTC sockets on the
  network addresses (as on any web page that makes a call); no firewall prompt came of it in the
  runs of 2026-11-07, and the driver prints the UDP sockets the browser held at the end of each run.
- **The machine rules it keeps.** Every listener on 127.0.0.1 (the page's server and socket, the
  forwarder, both apps' sockets); the DevTools protocol on a pipe, not a port; headless and started
  hidden, never a window or focus; the browser's fake microphone and camera, sound out muted; a fresh
  profile in the temp folder (`hum_browser_webrtc_*`), deleted after; every process of the browser
  gone at the end (closed, then its PID's tree, then anything still holding the profile, by PID).
- **Red on purpose.** `HOS_BROWSER_WEBRTC_BREAK=fingerprint` (the browser's SDP reaches the desktop
  with its DTLS fingerprint changed), `forwarder` (the browser's credentials are for another call
  or transfer, so the forwarder passes nothing), `hash` (each offer's whole-file BLAKE3 is another
  file's), `silence` (the desktop sends silence and the page mutes its microphone). Each must fail;
  the red runs are recorded at the end of the test file.
- **When.** Before a release whose batch changed str0m or anything under it, or the call or file
  WebRTC code (the release skill's checklist names the files). Not in `just verify`: CI has no
  browser. A FLAKY line from it (lib-tests reruns a failure once) is a lead about the interop, not
  noise: look at the first run's output.

### The warnings nobody saw until 2026-11-01

Our crates have **zero** rustc warnings, natively and in the relay build, and a change that adds one
fails `just verify` and CI. `scripts/warnings-ratchet.js native` (the first line of `just verify`)
and `scripts/warnings-ratchet.js relay` (`just verify-relay-compiles`, and CI's relay step) run
`cargo check --workspace --lib --bins --tests` for that feature set with `--message-format=json` added (not
part of cargo's fingerprint, so nothing rebuilds), count the warnings in OUR crates only, every workspace member's (each one
once: the library and its test build repeat them; vendor/ and other path packages are printed but
not counted), and compare with `scripts/warnings-budget.json` (0 and 0). Over the budget fails and
lists the kinds; under it asks for the budget to come down. A warning is fixed, never budgeted.

**It refuses to count through hidden warnings.** Before cargo runs it reads every place cargo takes
rustc flags from (RUSTFLAGS, CARGO_ENCODED_RUSTFLAGS, CARGO_BUILD_RUSTFLAGS, any
CARGO_TARGET_<triple>_RUSTFLAGS, `rustflags` in every `.cargo/config(.toml)` from the checkout up and
in CARGO_HOME) and the crate roots and Cargo.toml for a crate-wide allow; a lint allow (`-A...`,
`--allow`) or `--cap-lints` in any of them fails the run, saying the count cannot be read and how to
fix it. Why: until 2026-11-01 this PC's Windows user environment set `RUSTFLAGS=-Awarnings` (User
scope; nobody recorded who set it or why), so every cargo command printed no warnings, every
"0 warnings" report proved nothing, and 1,071 native and 258 relay warnings piled up (counted
2026-11-01 on 817b0396d). The operator removed it on 2026-11-01. If it, or anything like it, comes
back, `just verify` says so instead of passing. For one command: `RUSTFLAGS= just verify` in bash.

Its own checks: `scripts/tests/warnings-ratchet.test.js` (in `just rig-tests` and in CI). Seen red on
purpose when it landed: an unused import in a relay file failed both `just verify`'s native count
and CI's relay command, run locally.

What it costs: `just verify`'s first line used to check the library and the binary only; it now
checks the test targets too, which is where most of the thrown-away results were. After a one-file
touch, measured 2026-11-01 on a busy machine (the operator's game and another agent's builds
running): 55 s for the old `cargo check --features native`, 85 s for the new line. The release
build is not counted (it is not part of `just verify`); it printed one warning, in the vendored
rav1d, fixed the same day with upstream's own line.

(Already out of date when moved: the ratchet is no longer the first line of `just verify`, since quick
node checks now run before it.)

### The workspace, and what the crate split's rungs 1 and 2 taught

The repo is a Cargo workspace since rung 1 of the crate split (`docs/design/crate-split.md`): the
root package `humanity-engine` (`src/`: the app, the server mode and the binary) and the crates cut
out of it so far, `crates/humanity-core/` and `crates/humanity-protocol/` (rung 1, 2026-11-01), and
`crates/humanity-ship/`, `crates/humanity-terrain/` and `crates/humanity-systems/` (rung 2,
2026-11-02: about 138,000 lines, the simulation and what it runs on). The root `Cargo.toml`'s
`[workspace] members` is the list. What that changed for builds and tests:

- **One version, one dependency list.** `[workspace.package]` holds the version every member
  carries (the app's: the core's own code reports it), as the file's first `version = ` line, which
  is where the release's bump (`scripts/bump-version.js`, run only by a release) reads and writes
  it. `[workspace.dependencies]` holds the version and features of every dependency more than one
  member uses, so no member can turn on
  a feature the root left off (the image crate's AVIF encoder, say).
- **Every member's lib tests.** Each member has a test program of its own (`humanity_core-<hash>`,
  `humanity_protocol-<hash>`, `humanity_ship-`, `humanity_terrain-`, `humanity_systems-<hash>`,
  `humanity_engine-<hash>`). `scripts/lib-tests.js` builds them all in
  ONE `cargo test --no-run` (one feature unification: the core is compiled once per edit, and the
  programs compile side by side), runs each with the same arguments, adds up the counts, reruns a
  failure in the program it came from, keeps the pass ledger, the stall stop and the GPU stand-down
  per program, and fails when a member's program was not built (a script that took "the" program
  would run a third of the suite and call it green). `--crate <name>` builds and runs one member's.
  A test's name is its path in its own crate: the protocol's lost their `relay::core::` prefix,
  the ship's `ship::`, the terrain's `terrain::` and the simulation's `systems::` (`machines::`,
  `station::`, `persistence::`, `surface_walk::` and `surface_move::` kept theirs).
  lib-tests and plain `cargo test` (`just verify-relay`) both start a member's program in that
  member's folder, with `CARGO_MANIFEST_DIR` naming it. (Until 2026-11-02 lib-tests started every
  program from the repo root. That hid four of rung 2's simulation tests, which read data/ from
  wherever they started: they passed in the full lib-test run and failed in verify-relay.) So a
  test that writes a path relative to the working directory lands in `crates/<name>/` (the core's
  boot-timing test made an untracked `crates/humanity-core/debug/` (gone now) until its timer stopped writing
  under test), and one that reads `"data"` finds nothing there. Tests name files from
  `env!("HUMANITY_REPO_ROOT")`, `humanity_core::storage::data_dir()` (a test build resolves it to
  the repo's data/ from any folder) or a `test_temp` folder, never from the cwd.
- **BUG-174 since then:** the engine's test program links WITH its debug file again (459 MB, it
  linked on 2026-11-01: line-tables-only debug info took the limit out of reach on 2026-10-24).
  Building the engine's program separately with `cargo rustc ... /DEBUG:NONE` meant a second cargo
  build for the other members with a feature unification of its own, which compiled about 160
  dependencies and the core a second time. That `cargo rustc` form is now the fallback, taken (and
  said) only when the link reports LNK1318.
- **The test helpers cross the boundary through `test-support`.** A crate's `#[cfg(test)]` items
  are never compiled into another crate's tests, so the core's `test_temp`, `test_clock`,
  `test_log`, `test_gpu`, the frame-cost store's reset and lock, and the `fixtures` modules (one
  beside each test module other crates' tests share: `storage::fixtures`, `dev_travel::fixtures`,
  `pq_crypto::fixtures`, `profile_copy::fixtures`, and the protocol's `strip_heif_metadata::build`;
  since rung 2 the ship's, the terrain's and the simulation's, such as `farming::fixtures` and
  `food::fixtures`, and a few test-only items such as `ShipStructure::load_and_assemble_shipped`)
  sit behind each crate's `test-support` feature, which a dependent turns on in its
  `[dev-dependencies]` only. Resolver 2 never unifies those into a product build.
- **The repo root has one name in the source: `env!("HUMANITY_REPO_ROOT")`,** set by each member's
  build script (the root's `build.rs`; `crates/repo_root.rs`, which every crate under `crates/`
  shares). In a workspace `CARGO_MANIFEST_DIR` is each member's own folder, and a `../` include
  path is relative to its file; `tests/repo_root_lint.rs` (in `just lints` and CI) fails on either.
  Not an `[env]` entry in `.cargo/config.toml`: that file is machine-local and lives in the main
  checkout only, so every worktree would have read the MAIN checkout's `data/` (silently, and
  green), and CI has none. tests/ and examples/ keep `CARGO_MANIFEST_DIR` (the root package's own
  targets; the std-only lints are compiled by rustc alone).
- **The checks cover every member.** `scripts/warnings-ratchet.js` checks `--workspace` and counts
  the warnings of every member's manifest (vendor/ is still printed, not counted); `just
  verify-relay` is `cargo test --workspace --features relay --no-default-features --lib`, so the
  battery runs every crate's tests too, each without its `native` feature; `just clippy` lints the
  workspace. A command that names no package (`cargo check --features native`, the release builds)
  builds the root package, which compiles the crates as dependencies but not their tests.
- **The build slot wraps every member** (cargo's `rustc-workspace-wrapper` applies to each one; the
  slot's log shows `humanity_core` and `humanity_protocol` compiles admitted and timed since the
  first build). Since rung 1 its source names a member's compiles by the crate (`core-check-native`,
  `protocol-test-native`; rung 2's `ship-`, `terrain-` and `systems-...` with no change to it), so
  the ledger learns each one's peak apart from the engine's (`lib-...`)
  once `just build-slot` installs it from the main checkout; until then they are "other-...", whose
  learned peak (about 1.5 GB) is far above a core compile's (0.6 GB check).
- **The source stamp includes `crates/`** (build.rs `FINGERPRINT_INPUTS`), so the freshness gate
  every rig runs sees an edit to any crate; `scripts/lib/compiled-in.js` reads every crate's
  includes.
- **A source scan reads every crate** (rung 2's lesson): a lint or a lib test that walks `src/`
  alone goes blind to each crate the split cuts, silently and green. The lints walk
  `crates/*/src` too since rung 1; rung 2 found three lib tests that did not (the terrain's
  density-reader count, the simulation's bare-`MachineHome::load` scan, the net's age-API scan)
  and one that searched another crate's source for a `crate::` path, which the path rewrite had
  turned into the wrong needle.

(Already out of date when moved: four more crates have joined the list since, and the installed build
slot names every member's compiles.)

### The Architecture section of CLAUDE.md as it stood until 2026-12-18

(Moved here from CLAUDE.md on 2026-12-18, word for word, when it was trimmed again; operator: "Maybe it'll save tokens and reading time?" CLAUDE.md keeps the rule's name and a short form, with its full force.)

A Cargo workspace compiles into `HumanityOS.exe`: the root package `humanity-engine` (`src/`: the
app, the server mode, the binary) and the crates cut out of it (`crates/`; the root `Cargo.toml`'s
`[workspace] members` is the list, each has a card in `docs/crates/`, the plan is
`docs/design/crate-split.md`). Code names a moved module by its crate
(`humanity_core::storage::data_dir()`), and the repo root only as `env!("HUMANITY_REPO_ROOT")`.
**An agent that reports edits under `native/src/`, `server/src/`, or a `crates/` folder the
workspace does not list worked in a stale worktree: never trust that report; redo the work against
the current layout.** Features: `native` (the desktop app, the default), `relay` (the headless
server, `--features relay --no-default-features`, which the VPS runs as `HumanityOS --headless`;
the deploy builds it on GitHub) and `wasm`. The web frontend (`web/`) is plain HTML/JS served by
nginx. `src/lib.rs` is engine init and the frame's dispatcher: new frame work goes in its stage's
`src/engine/frame_<stage>.rs` (`docs/design/frame-loop.md`), never back into lib.rs. `data/` is the
game data shipped beside the exe (mods are edits there; `docs/design/hot-reload.md`), `schemas/`
its schemas, `assets/` the media; every recipe: `just --list`. Identity: no home servers, no
sign-up, no passwords stored on any server; signed profiles replicate across federated servers; a
24-word recovery phrase backs it up.

### When rigs waited for every build

A rig used to wait for every cargo, rustc and link on the machine to leave, which in a shared
checkout meant most of an hour. Since 2026-10-23 a rig waits for other games and rigs, the
operator's programs, the boot lock and free physical memory (6 GB, `HUMANITY_RIG_MIN_FREE_MB`),
not for builds; builds are held at below-normal priority by the share guard and, during a
capture, by `holdBuilds`. A run that measures timings waits for builds too: `probe-sweep
--wait-builds` (what `just perf-sweep` runs) and `boot-timing`. Every capture beside a build is
still marked contaminated, so perf-report never grades one.

### The disk guard, and how C: filled in two days (2026-12-20)

The hourly disk guard (`just disk-guard`, `--dry-run` to only report; `scripts/pc-disk-guard.js`,
whose header has the detail) deletes build output only, and every step runs beside running builds:

- **Every run: old builds of our crates in every target folder.** Cargo puts the version into
  every build's hash and never deletes an old one. Since cargo 1.100 each build of a unit is one
  folder, `target/<profile>/build/<package>/<16 hex>/` (`out/` with the rlib, the 300+ MB test
  program and its 650 MB PDB; `fingerprint/` beside it), and `deps/` is no longer written (its old
  files are still handled). Per unit (the library, its test program, each integration test, the
  game's program, a build script), the newest six stay whatever their age and the rest that
  nothing wrote for 12 hours go (`PC_DISK_GUARD_STALE_HOURS`); incremental caches the same way.
  Dependencies are never touched. Why 12 hours and not the 3 days of 2026-10-23:
  `scripts/lib/stale-artifacts.js`.
- **Every run: the old layout beside the new one (BUG-582).** In a profile folder that holds
  cargo 1.100's `build/<package>/<16 hex>/` folders, everything of the layout before it goes once
  nothing wrote it for 7 days (`PC_DISK_GUARD_OLD_LAYOUT_DAYS`): every file and folder in `deps/`,
  every old build-script folder `build/<name>-<16 hex>/`, everything in `.fingerprint/`, every
  crate's, dependencies' included, and the emptied `deps/` and `.fingerprint/` folders. Cargo 1.100
  reads none of it: no cargo 1.100 build wrote `deps/` in the 30 days since the switch, its rustc
  command lines name only `build/<package>/<hash>/out/`, and on a scratch project built by 1.99.1
  and then 1.100.1, and on a scratch copy of the main checkout's `target\debug`, deleting it left every
  unit "Fresh" (`scripts/lib/stale-artifacts.js`, "THE OLD LAYOUT'S LEFTOVERS"). The profile
  folder's own files (`HumanityOS.exe`, its `.pdb`, `libhumanity_engine.rlib`) are never touched:
  `scripts/archive-build.js` and `scripts/check-delivery.js` read `target\release\HumanityOS.exe`.
  A profile holding only the old layout is one an older cargo builds in, and is left alone. On
  2026-12-20 this was about 108 GB (the main checkout's debug 49.8, its release 15.7, a lane's
  worktree 42.5), none written for 30 days, which step 0 would have kept forever: it never touches a
  dependency and keeps our crates' newest six.
- **Every run: a worktree's whole `target/`** once nothing in that folder was written for 48 hours,
  judged by its own files (the new layout's fingerprints included), so another worktree's build
  never holds it back.
- **At 75% full:** incremental caches nothing wrote for 12 hours, in every target folder. **At 85%:**
  the whole main `target/`.

Nothing a build is using goes. A target folder is left while cargo holds a build lock in it (on
Windows a held lock makes reading the lock file fail) or while a running program names a path
inside it (rustc names its output folder, every library it links and its incremental folder, on
its command line or, for our big crate, in the argument file cargo hands it; a test program or
the game runs from inside it); a single build folder a running program names is left too. The old
layout stays whole in a profile whose cargo lock is held, all of `deps/` stays while a running
program names any file in it, and a build-script folder a running program names stays. The
log line ends "in use, left for the next run: ..." when that happens.

Until 2026-12-20 none of that worked: the guard read only `deps/`, which cargo 1.100 no longer
writes, and the other steps waited until no cargo, rustc or HumanityOS ran anywhere, which with
seven lanes building never happened. C: went from 55% to 84% in two days (608 GB of old builds,
pruned by hand). Their idle measure would also have rated a lane compiling at that moment 28 hours
idle. `scripts/tests/stale-artifacts.test.js` and `scripts/tests/pc-disk-guard.test.js` hold both
shut, each case seen red against the old code; the same two files hold the old layout's step
(dead leftovers go, recent ones, in-use ones and the profile's own outputs stay, a profile without
the new layout is left alone), each case seen red before it existed.

### Measured 2026-10-24 (quiet machine, Rust 1.99.1, about 23 GB of RAM free throughout)

- **Debug info (adopted, 41e1e8b3f):** line tables only for our crate, none for the dependencies.
  The lib test build after a one-line edit: 81 s, 13.3 GB peak, 136 CPU s before; 56 s, 10.1 GB,
  68 CPU s after. Cold: 522 s and 14.7 GB before, 431 s and 11.5 GB after. Deps on disk: 3.8 to
  2.4 GB. The image crate lost its unused AVIF encoder in the same commit.
- **rust-lld (rejected):** the link step is 2.97 s against link.exe's 4.91 s (4.54 against 5.80
  with a debug file), about 2% of a build: under the operator's 5% bar for a change that would
  also mean trusting another linker for the release exe.
- **BUG-174 after the debug-info change:** link.exe linked the test program WITH its debug file
  (a 446 MB PDB) without LNK1318. The /DEBUG:NONE workaround in scripts/lib-tests.js stays (it is
  harmless and faster), but the limit is no longer reached.
- **The relay gate (adopted, relay-gate.js):** one `cargo check --features relay --no-default-features
  --lib --bins --tests` catches both failures the old pair caught (a relay test module reaching for
  native-only code, E0433; a relay-only error in the binary, E0308) and costs 21 s against the pair's
  50 s after a touch, 82 s against 372 s warm. `just verify` runs it once as
  `just verify-relay-compiles` in place of the pair.
- **Where one cold compile of our crate goes (time-passes, 241 s):** type checking 46 s and borrow
  checking 50 s (single-threaded inside one crate), code generation 105 s (37 s to LLVM IR, 54 s
  of LLVM passes, already spread across the CPUs), linking 5 s. So about 40% of every compile is
  analysis that one crate cannot run in parallel, and a one-line edit still re-checks the whole
  crate (56 s). Splitting the crate is what would cut that; it reverses the 2026-06-30 one-crate
  decision, so it is the operator's call (PRIORITIES).

### Measured 2026-11-01: the crate split's rung 1 (quiet machine, about 23 GB of RAM free)

`node scripts/build-ab/split-measure.js <label> <core file> <engine file>` times `cargo check`
and the lib test build, cold and after a one-line edit in the core and in the engine, from the
build slot's own lines; run it on main and on the branch, the same evening. Rung 1 changed
nothing worth the name: a one-line edit is 18 s of `cargo check` before and after, the test build
53 s before and 55 s after (the engine's test program is now linked with its debug file, 2 s),
cold 237 s and 242 s. The table and why: [crate-split.md](../design/crate-split.md), rung 1.

### Measured 2026-11-02: the crate split's rung 2 (17 to 22 GB of RAM free, the load beside each row)

The same `node scripts/build-ab/split-measure.js` on main (36f20b942) and on the rung 2 branch,
the same day: with the ship, the terrain and the simulation out of the engine (138,000 lines, the
engine now 74.9% of the code), a one-line edit is 14 s of `cargo check` in place of 18 s and
42 s of the test build in place of 55 s; the cold test build 227 s in place of 264 s, the cold
check unchanged at about 82 s (the three crates compile in front of the engine on its critical
path). An edit in the simulation adds its own crate's 2 to 9 s. The table, the load beside each
row and why: [crate-split.md](../design/crate-split.md), rung 2.

### Still to measure (scripted in scripts/build-ab/)

`relay-gate.js` below is still unmeasured (`seed-ab.js`'s question was measured another way on
2026-12-20: "Seeding a fresh worktree", below). On 2026-10-23 the machine never had room to measure: at 12:45 fourteen compiles of our crate
from twelve worktrees held about 102 GB of commit (each 3 to 12 GB of private memory, each with
under 1 GB of it in physical memory), free physical memory was 0.6 GB and free commit 10.5 GB.
A timing then measures the paging. Run these once the slot is installed and the machine is quiet,
and report the load beside every number (the scripts log it):

```bash
node scripts/build-ab/ab-debug.js a     # debug info as Cargo.toml has it: cold + incremental
node scripts/build-ab/ab-debug.js b     # line-tables-only for our crate, none for dependencies
node scripts/build-ab/linker-ab.js b    # rust-lld against link.exe; BUG-174's PDB question
node scripts/build-ab/time-passes.js b  # analysis against code generation, one cold compile
node scripts/build-ab/relay-gate.js     # can one `cargo check --tests` replace verify's relay pair
node scripts/build-ab/seed-ab.js        # a fresh checkout seeded from a warm target, first build
```

What each decides: the dev-profile debug info (Cargo.toml, with the image crate's unused `avif`
feature, in one commit, so every target folder rebuilds once); the linker (adopted only if faster
and the release exe passes `just verify-runtime`); whether splitting the crate is worth its cost;
the relay gate of `just verify`; and whether `just seed-target` (scripts/seed-target.js, tested,
not yet a recipe) earns a recipe.

(Already out of date when moved: every question in this list was answered on 2026-10-24 except the
seeding, answered on 2026-12-20. The commands stay in `docs/ai/builds.md`, to measure again.)

### Seeding a fresh worktree, the three runs (2026-12-20, BUG-582)

`node scripts/seed-target.js` in a new worktree, before its first build, copies the dependency
builds cargo 1.100 will reuse. Until 2026-12-20 it copied the old layout (`deps\`, `build\`,
`.fingerprint\`), which cargo 1.100 never reads: 58 GB from the main checkout in 58 s, and no
speed-up. Now it copies only new-layout dependency builds `build/<package>/<16 hex>/` that the
source's newest six builds of each of our units used (followed through cargo's own fingerprint
records), never our crates, never a path package (the `vendor\` crates) or anything built on one,
whose hashes are each checkout's own. Its source is the target folder, of the main checkout's and the
worktrees', that most recently finished a build of our crates with no cargo building in it
(`--from` picks another). A dependency's hash is the same in every checkout: every one of the
738 reusable dependency builds a scratch worktree's first build used was in the main checkout's
folder and in two lanes' folders.

Measured in a scratch worktree, `CARGO_BUILD_JOBS=4 cargo check --workspace --features native --lib
--bins --timings`, through the build slot, with the lanes building beside it (about 19 compiles
waiting in the slot throughout, 7 to 17 GB of memory free):

| Run | Seed | Dependency units compiled | Dependency phase ended | Our 39 units, summed (slot waits included) | Wall |
|---|---|---|---|---|---|
| A | none | 738 | at 1,180 s | 6,408 s | 2,479 s |
| B | the main checkout's folder, last built five days before (the old default): 1,071 builds, 2.97 GB, 21 s | 321 | at 2,852 s | 14,205 s | 6,366 s |
| C | the most recently built folder no cargo was building in (ship-gen's; five lanes' passed over): 1,689 builds, 4.96 GB, 42 s | 0 | (none) | 6,759 s | 1,823 s |

A against C is the fair comparison: our crates waited about as long in the slot in both (6,408 s
and 6,759 s summed), and C finished 656 s sooner (26%) for 42 s of copying and 5 GB of disk. The
only units C compiled beyond our crates and the `vendor\` crates were egui-winit and egui-wgpu,
registry crates built on the vendored egui, so never reusable. B is not comparable on time: the
same 321 dependency units took 4.4 times as long as in A, the lanes' load. B's 321 is the point:
the main checkout's folder held all 738 builds, but every build of our crates left there named only
417 of them (the builds of ours that had used the rest were gone: the disk guard deletes our older
builds after 12 hours), which is why the source is the most recently built folder.

Why the seed saves less than the whole dependency phase: in every run our first compiles (the
crates' build scripts, 1.5 GB each) waited 10 minutes and more in the slot behind other sessions'
lib tests, and while they wait they hold cargo's four jobs, so the dependency compiles stop too
(the open work under "The build slot"); on a quiet machine the dependency phase is the first
build's whole first part, and the seed removes it. So seeding pays when its source was built
recently: run `node scripts/seed-target.js` in a new worktree before its first build (`--dry-run`
says what it would copy). It is not a recipe yet, and nothing runs it for a dispatched agent's new
worktree; the disk guard deletes none of a seed's dependency builds, so they cost their 5 GB until
the worktree goes.

## sccache, as measured on 2026-12-20

(Moved here from `docs/ai/builds.md` on 2026-12-22, word for word: its two sccache sections. The short
form there wins where the two differ.)

sccache was 0.17.0 and wrapped nothing (no `RUSTC_WRAPPER` anywhere; its server had answered 0
requests, its cache held 47 MB from one try on 2026-10-22). On 2026-10-23 it was updated to
0.18.0 (`cargo +1.99.1 install sccache --locked`: 0.18 needs Rust 1.91 or newer, and the PC's
default `stable` toolchain outside the repo is still 1.88.0) and its cache raised to 30 GiB in its
own config file, `%APPDATA%\Mozilla\sccache\config\config` (`[cache.disk] size = 32212254720`;
`sccache --show-stats` reads back "Max cache size 30 GiB").

Measured on a two-crate test the same day: a dependency compiled in one checkout is a cache HIT
in a copy of that checkout at another path (a fresh worktree's case: 2 of 2 hits), but a MISS
when only `CARGO_TARGET_DIR` differs, because sccache hashes every `CARGO_*` variable. So wiring
it would turn a fresh worktree's 700 dependency compiles into cache reads, for every feature set,
without copying anything (scripts/seed-target.js's job, done better). This section thought wiring
it was one line, `rustc-wrapper = "sccache"`; checked on 2026-12-20 that line breaks builds beside
the slot, so it is wired through a wrapper of our own instead: the next section.

The operator, 2026-12-20: "Yeah, let's try it and see how things go. We'll need to be mindful of
caching as that's why we added the no caching setting when I couldn't test things properly." So
sccache is ready behind an off switch and NOT on for the machine. Measured (below), it does not pay
yet: a fresh worktree's cold build was no faster with a warm cache, and the first build was slower.
Turn it on after one of the two changes under "What would make it pay", measured again with
`just sccache-measure`.

**How it is wired.** `node scripts/build-slot.js install --sccache` (`just build-slot --sccache`)
builds `scripts/build-slot/hos-sccache.rs` (std only, like the slot) into
`C:\Humanity\.cargo\hos-sccache.exe` and adds `rustc-wrapper = ".cargo/hos-sccache.exe"` to the
slot's config, keeping the choice in `hos-build-slot.json` so `ensure` and a plain install keep it.
Cargo then runs `hos-sccache rustc ...` for a dependency and `hos-sccache hos-build-slot.exe rustc ...`
for our crates, and the wrapper decides:

- `HUMANITY_NO_REUSE=1` (the app's "turn off all reuse" switch) or `HUMANITY_NO_SCCACHE=1`: no
  sccache, for that command. Neither is in cargo's fingerprint, so switching rebuilds nothing.
- `CARGO_INCREMENTAL=1`: no sccache (0.18 refuses to run beside it and the build would fail).
- The first program is not rustc (the build slot): straight on. **Our crates are never cached**, in
  any profile: their compiles are incremental anyway, and the no-caches rule keeps every byte of
  HumanityOS compiled from its source.
- Otherwise `sccache rustc ...` in client-side mode (`SCCACHE_CLIENT_SIDE=1`: the compile runs in
  the sccache process under cargo, so the share guard's priority and a build's job object still
  hold it) with `SCCACHE_IGNORE_SERVER_IO_ERROR=1` (a server that dies mid-compile means a local
  compile). No sccache on PATH: the compile runs without it.

The wrapper's name also keeps sccache out of C and C++ compiles: the cc crate reuses
`RUSTC_WRAPPER` for C only when the program is named `sccache`.

**The nesting, checked.** With `rustc-wrapper = "sccache"` itself beside the slot, cargo 1.88 (the
machine's default toolchain, used outside the repo) fails before compiling anything when its probe
is the first thing a fresh sccache server sees: `sccache hos-build-slot.exe rustc.exe -vV` carries
no `CARGO` variable, so sccache takes the slot for a C compiler, runs it with `-E`, and stops
(`Compiler not supported: "hos-build-slot: could not start -E"`). Once a newer cargo has reached the
same server first, the same 1.88 build passes: the result depends on the cargo version and on what
the server saw first. Cargo 1.99.1 and 1.100.1 get through, but only by an accident of sccache's
parsing: it reads `rustc.exe` as a second input file and refuses our crates as "multiple input
files". Through `hos-sccache` the slot's compiles never reach sccache (0 not-cached requests), and
a dependency compiled in one target is a hit in the next. Turning it on rebuilds nothing: a target
built without the wrapper stays Fresh with it, and with the switch set (checked on a test crate).

**Commands.**

```bash
just build-slot --sccache                        # on for the machine (in C:\Humanity)
node scripts/build-slot.js install --no-sccache  # off for the machine
HUMANITY_NO_SCCACHE=1 cargo ...                  # off for one command (or HUMANITY_NO_REUSE=1)
just sccache-status                              # on or off, the switches, cache size vs cap, the counts (and whether a server runs)
sccache --zero-stats                             # zero the counts (sccache --show-stats reads them)
just sccache-clear                               # stop the server (waits for its port to close), empty the cache folder
just sccache-measure                             # the three builds below, again (about 30 minutes)
```

**No server reads as zero counts (2026-12-21, BUG-592).** With no sccache server running,
`sccache --show-stats` prints all-zero counts and exits 0, exactly what a server that saw nothing
prints (its commands.rs: "If there is no server, spawning a new server would start with zero stats
anyways"). A server stops by itself after `SCCACHE_IDLE_TIMEOUT` seconds with no request (600 by
default), and in client-side mode a build sends it requests only around each dependency compile:
none while rustc runs, none while our crates wait in the slot and compile. So zeros after a build
can mean the server stopped, not that sccache did nothing. `just sccache-status` says when no server
is running (a bare connect to its port, `sccacheServerUp()` in `scripts/build-slot.js`, which is no
request and restarts nothing). The rig test's own server is kept busy with one stats request every
10 s while each build runs, and every read checks it is still the test's own: on 2026-12-21 its 60 s
idle clock ran out mid-build while about seven sessions compiled, and the last read came back all
zeros (scripts/tests/build-slot.test.js, the comment above the real-sccache test).

**Open before sccache is turned on: a server that starts slowly fails the compile.** A dependency
compile that finds no server starts one and waits 10 s for it; past that sccache exits 2 ("Timed out
waiting for server startup", [#739](https://github.com/mozilla/sccache/issues/739)) and the build
fails, so on a busy machine a cache could fail a build. The wait is set only in sccache's config file
(`server_startup_timeout_ms`, in `%APPDATA%\Mozilla\sccache\config\config`; the rig test gives its
server 120000 in a config of its own). Closing it: that line in the machine's file when sccache is
turned on, or hos-sccache running rustc itself, and saying so, when sccache stops on a server error
before the compile has started.

**The numbers** (2026-12-20, sccache 0.18.0, cargo 1.100.1, one run each). **The machine was
busy**: other sessions' builds ran beside every run (1 to 6 rustc processes machine-wide, 4.7 to
13 GB physical memory free), so a difference under about 20% is noise. A first try in this
worktree itself measured only the build slot's queue (the 26 minutes in "A compile waiting in the
slot" above), so the runs used a shadow of the workspace: the real root `Cargo.toml`,
`Cargo.lock`, toolchain, `vendor/` and every member's `Cargo.toml`, each member's source an empty
stub. The same 724 units a fresh worktree compiles for `cargo test --workspace --features native
--lib --no-run`, less the root build script's small build-dependencies (winres and the host's
sha2), which that shadow lacked and the rig now includes; our crates take a second and sccache
never sees them anyway. 4 jobs, a fresh target each, a private sccache server;
`scripts/sccache-measure.js` does it again.

| Run | Wall | CPU (whole tree) | sccache hits / misses (Rust) |
|---|---|---|---|
| A: no sccache | 446 s | 1384 s | |
| B: sccache, empty cache | 809 s | 1828 s | 0 / 560 |
| C: sccache, warm, a second shadow at another path (a fresh worktree's case) | 491 s | 1464 s | 445 / 115 (79%) |

Not cacheable in every sccache run: 92 build scripts and proc macros, the 4 patched `vendor/`
crates (incremental), 6 probes. The cache held 551 MB after B and C, and a hit took 2 ms.

**Why it does not pay yet**, read from cargo's `--timings`:

- **The longest step is C, not Rust.** aws-lc-sys's build script compiles AWS-LC for 202 to 207 s
  in every run (from about 66 s to 273 s), and rustls and everything after it wait for it. sccache
  never sees it (the wrapper keeps C out, item 1 below), so it is the floor of every cold build:
  about 270 of the 446 s.
- **The misses fall on the path after it.** A proc macro is never cached, and its DLL comes out with
  different bytes in each target folder (serde_derive, windows-implement, windows-interface and
  thiserror-impl compared between B and C: all differ). sccache hashes the contents of every
  `--extern` file (its rust.rs, "Hash the contents of the externs"), so every crate built on a proc
  macro misses, and so does every crate built on that one when its bytes differ too: serde's did,
  and str0m, on the critical path, compiled for 107 s in run C. The units that hit saved 306 s of
  compile time summed, about 75 s across 4 jobs, mostly off the critical path.

**What would make it pay**, each measured again with `just sccache-measure` before turning it on:

1. **A newer sccache**: 0.22's `SCCACHE_CACHE_PROC_MACROS=1` caches proc macros (the same DLL
   bytes in every target, so the crates built on them can hit) and 0.21's `SCCACHE_BASEDIRS` takes
   the target folder out of `OUT_DIR` (item 5). An update is a download, so it is asked first.
   The ceiling, estimated from the timings: with every Rust compile a hit, run C would end soon
   after aws-lc-sys, near 300 s instead of 446 s.
2. **The aws-lc-sys C build cached or avoided**, the bigger lever (it runs for 46% of a cold
   build's wall, on the critical path). Caching it means sccache in C compiles, with item 1's stale-object risk,
   so it is its own decision; aws-lc-rs itself stays (the hybrid post-quantum key exchange,
   docs/reference/cryptography.md).

**What can go wrong, and what we do about it** (sccache 0.18.0's own docs, its Rust.md and
Configuration.md, read from the crate's source, and its issue tracker):

1. **Stale or wrong output.** A hit replays the old compile's messages: stale check-cfg warnings
   survive a fixed `Cargo.toml` until the cache is deleted
   ([#2619](https://github.com/mozilla/sccache/issues/2619), open). Proc macros that read files
   "may not be cached properly" (its Rust.md). Stale C objects:
   [#3110](https://github.com/mozilla/sccache/issues/3110),
   [#3121](https://github.com/mozilla/sccache/issues/3121). Ours: only registry crates (fixed by
   their version) are cached, our crates and their data never; the warnings ratchet counts only our
   crates; C is kept out by the wrapper's name; `HUMANITY_NO_SCCACHE=1` rules sccache in or out in
   one build and `just sccache-clear` empties it.
2. **Incremental compiles are never cached** ("rustc's incremental compilation needs to be
   disabled", its Rust.md; `cannot_cache!("incremental")` in its rust.rs). Our crates and the
   patched `vendor/` crates are incremental, so they compile as before; `CARGO_INCREMENTAL=1` makes
   sccache exit, so the wrapper goes around it.
3. **Disk.** The cap is 30 GiB in `%APPDATA%\Mozilla\sccache\config\config`; C: had 329 GB free of
   1.9 TB (83% used) on 2026-12-20, so the full cap is about 9% of it. sccache evicts the least used
   past the cap. `just sccache-status` shows the size against the cap; `just sccache-clear` frees it.
4. **A hung or crashed server.** A server that shut down and left a build hanging for 30 minutes
   ([#2069](https://github.com/mozilla/sccache/issues/2069)); a shared local server, 0.18.0, two
   checkouts with separate targets (our exact setup), that left compiles pending without starting
   rustc ([#2887](https://github.com/mozilla/sccache/issues/2887)); Windows "connection forcibly
   closed" ([#1186](https://github.com/mozilla/sccache/issues/1186)) and "Timed out waiting for
   server startup", cured by deleting the cache folder
   ([#739](https://github.com/mozilla/sccache/issues/739)). Ours: client-side mode runs the compile
   in the client (the server only reads and writes the cache), a server IO error compiles locally,
   and a stuck one is `sccache --stop-server` or `just sccache-clear`, with `HUMANITY_NO_SCCACHE=1`
   to go around it at once.
5. **Absolute paths and `CARGO_*` variables cause misses.** sccache hashes every `CARGO_*` variable
   it sees ([#2494](https://github.com/mozilla/sccache/issues/2494)), the compile's folder, and
   env-dep values such as `OUT_DIR` verbatim: serde and serde_core `include!` their build script's
   output, so they miss in every new target folder and every crate built on them misses behind them
   ([#2870](https://github.com/mozilla/sccache/issues/2870), fixed in 0.21 with `SCCACHE_BASEDIRS`;
   we have 0.18.0). Ours: name a target with `--target-dir`, never `CARGO_TARGET_DIR`; the numbers
   above are with these misses.
6. **Build scripts and proc macros** are never cached: "Crates that invoke the system linker cannot
   be cached. Examples are `bin`, `dylib`, `cdylib`, and `proc-macro` crates" (its Rust.md); a build
   script is a bin. They compile as before, and on Windows a proc macro's DLL differs in every target
   folder, which makes the crates built on it miss too (the numbers above; 0.22 adds
   `SCCACHE_CACHE_PROC_MACROS=1`).
7. **Linker steps** are never cached: every test program and the exe link as before, and those are
   our biggest single steps.
8. **LNK1318** (BUG-174, the engine's test program's debug file) is not touched: that link is our
   crate's, which never goes through sccache, the dependencies are compiled without debug info, so
   a cached one adds nothing to the PDB, and the MSVC C compiles where sccache's PDB bugs live
   ([#1012](https://github.com/mozilla/sccache/issues/1012), `/FS` dropped) are kept out. If it ever
   came back, one build with `HUMANITY_NO_SCCACHE=1` says whether sccache is involved.

A checkout whose `build-slot.js` predates this, rebuilding a stale slot, rewrites the config
without the line: sccache goes off (the safe way), and `just sccache-status` says so.

## Orchestrating: the passages behind docs/ai/orchestrator.md

(Moved here from `docs/ai/orchestrator.md` on 2026-12-22, word for word, when it was condensed with
`docs/ai/builds.md`, for the same reason.) Where the two differ, `docs/ai/orchestrator.md` wins.
"Above", "below" and section numbers mean the old document's; the sections kept their numbers.

### The session-start checklist (section 1)

- **READ the top of TIER 0 in `docs/PRIORITIES.md`**: strict-ranked TACTICAL backlog; its TOP item is what gets worked on next (the file is over 100 KB: read TIER 0, search the rest). New convention as of v0.283.x. Its STRATEGIC companion is **`docs/ROADMAP.md`** (themed, status-badged, the public roadmap AND the build to-do list; the website renders it from `data/roadmap.json` via `scripts/roadmap-to-json.js`). When you change strategic scope, update ROADMAP.md + regenerate the JSON.
- **READ `data/coordination/orchestrator_state.json`**: running session journal. Tells you what the previous orchestrator was doing, what decisions were made, what scopes have active claims, what NOT to redo.
- **Run `node scripts/agent-status.js`**: per-scope coordinator-friendly summary aggregating `data/coordination/sessions/*.json`.
  *Note (2026-10-23):* the script now warns that its scope-audit rows are 180+ days stale and says
  to trust the journal and PRIORITIES instead. Until a scope audit refreshes them, treat its output
  as background, not as live claims.

- If agents report editing files under `native/src/`, `server/src/`, or `crates/`, those paths don't exist anymore. Run `just clean-worktrees` and redo against the real `src/` tree.
  *Superseded in part:* "Run `just clean-worktrees`" in that step applies to the operator or an
  orchestrator only, after the check in section 7; everyone else re-syncs their own worktree.

(Already out of date when moved: PRIORITIES.md was cut to about 41 KB on 2026-12-19, and `crates/` has
been a real folder again since 2026-11-01.)

### Usage-budget pacing, July to December 2026 (section 4)

**Which rule wins (2026-10-23 reading):** the throughput recalibration of 2026-07-11 (the last
paragraph) governs how hard to parallelize. It supersedes the 2026-07-04 cap of ~5 subagents, and
the "~70% = shift to solo small-ship mode" phase of the first paragraph, both of which throttled
for budget. Still standing from 2026-07-04: wind down to a committed, pushed tree near the cap,
verify selectively, never re-run a battery that passed on unchanged code, never relaunch a whale
workflow whose output is already on disk. Consistent with both, the 2026-10-22 rule in
CLAUDE.md (Dual modes): a waste of 5% or more (frame time, build time, tokens) is worth a fix.

**In the desktop app the meter can be read (2026-12-22):** `mcp__ccd_session_mgmt__get_usage` gives the
week's percent used and when it resets. Read it at the hourly check. Near the end of the week, every lane
commits and lands what is finished before starting anything new, because the cutoff stops them all at once.
Elsewhere the AI cannot see the subscription usage meter, and the operator calibrates it with
one-line readings in chat whenever convenient: "usage: 36%, resets 9pm" (5-hour
window) and occasionally "weekly: 40%". Between readings the AI self-tracks
roughly: each Workflow run reports subagent tokens back (maps ~1M, adversarial
reviews 500-800k -- the whales); a solo implement+verify+ship iteration is
~20-60k. Phased window plan: FRESH window = big swings first (multi-agent
workflows, fleet waves, reviews, large arcs); ~70% = shift to solo small-ship
mode; ~85-90% = wind down (journal + PRIORITIES + version stamps + push) so
NOTHING is uncommitted when the cap hits. A spend-limit error mid-workflow =
treat every unverified finding as unadjudicated (the v0.677 review died with 3
unverified findings; 2 were real). Do not default to timid solo loops out of
cutoff fear -- ask the meter, then spend with intent.

**Efficiency recalibration (operator, 2026-07-04, after a 51-agent audit workflow
burned a full 5-hour window in ~5 minutes):** plan upgraded to Max $200 (~4x
headroom), but the directive is anti-waste, not more-spending. Concretely: cap
fan-out waves at ~5 subagents (chunks of 5, not 50); verify SELECTIVELY (adjudicate
the load-bearing claims, not all of them); NEVER re-run a test battery that already
passed on unchanged code; never relaunch a whale workflow when its data is already
on disk (read the output file instead). Time, money, water, electricity, and the
operator's effort all count. Big-swings-first still applies, but a "big swing" is
one well-scoped wave with a clear question, not maximal parallelism.

**Throughput recalibration (operator, 2026-07-11, SUPERSEDES the "cap at ~5 /
anti-waste" tone above for the throughput question):** "In terms of usage we have
plenty available. I would prefer you get through the work faster than be concerned
about being too careful... if you need to spin up a dozen subagents to complete a
task in 5 minutes instead of an hour, then I'd rather you do so. We don't want to
leave any usage on the table. I want to properly use 100% of that [$200 Max]
usage. Every lost usage from 5-hour or 1-week limit resets is lost money." NEW
strategic frame: hitting the weekly cap SOONER is GOOD, not bad, because it means
the operator "has more content to share on social media earlier to hopefully get
donations" (this project runs on donations under a $1k/mo income cap). So: DEFAULT
TO AGGRESSIVE PARALLELISM. Do not self-throttle, do not wind down early out of
budget caution, do not leave headroom unused. When the cap hits, the operator just
sends a prompt and we resume from disk (this is why the commit-early / journal-
current / nothing-uncommitted discipline matters MORE, not less: a hard cutoff can
land any time, so keep the tree shippable). The ONLY remaining limiter is
CORRECTNESS: parallelism is still gated by real file-conflict risk (this repo
funnels through a 16k-line `lib.rs` + the shared shader tail `assets/shaders/pbr/90-fragment-main.wgsl` (the PBR shader is numbered files under `assets/shaders/pbr/`, not one megashader: `docs/ai/renderer.md`), so >2-3
agents editing the SAME shader branch / lib region create genuine 3-way-merge
correctness hazards, not just merge chores) and by independent verification of
every merge. So the shape is: fan out WIDE on disjoint file sets; when tasks must
touch the same hot files, run them as back-to-back waves and merge serially, but
never sit idle to "save budget." "Efficient" now means throughput, not frugality.
See memory `feedback_usage_budget_pacing.md`.

**Where the usage goes, measured (2026-11-10, the operator asked).** In the week from 2026-11-06,
the dispatched agents were 94% of this session's effective usage (cache reads weighted 0.1x, cache
writes 2x, output 5x) and the orchestrator itself about 6%. A big feature agent cost about as much
as the orchestrator's whole week, because every step re-reads its whole working context: the
largest ran 600 to 800 steps at about 500k tokens of context each (character rung 2b: 417M cache
read over 791 steps). So the levers are the agents' context size and step count, not the
orchestrator's chatter: (1) briefs tell agents to read big files by section (offset/limit, grep),
never whole (`src/lib.rs`, the design docs, `animation.rs`), and to trim build, test and rig output
to the lines that matter (`tail`, `grep`) before it enters the context; (2) a job that would run
past about 400 steps is split into two briefs, the second starting fresh; (3) a follow-up to a
finished agent is a NEW agent with a short brief, never a resumed one, which drags its old context
through every step. These lines are in the shared brief (scratchpad `wk-common.txt`).

(Already out of date when moved: `src/lib.rs` is about 1,200 lines now, not 16k, and only a release
moves the version, so winding down needs no version stamps.)

### Dispatching: BUG numbers, relearning, the shared scratchpad and the disk (section 5)

- **Hand out no BUG numbers (2026-12-20).** On 2026-12-20, with each session taking "the next free number" when it started and the rest handed out by message, BUG-570 was claimed twice, 571 three times and 578 twice. Now a dispatched agent writes the placeholder for each new bug (the rules at the top of `docs/BUGS.md`), its entry included, and commits that on its branch; your merge numbers it: `just bug-numbers` right after each merge commit, before the next merge and before `just record-merge` (the `merge-agent` skill). Say so in every brief that may record a bug. A session in the shared checkout gets its numbers from `just ship`. Detail: `docs/ai/builds.md`, "BUG numbers are given at the push".
- **Cut the relearning (2026-11-14, the operator: "Is there anything we can do to reduce usage spent on redundant things like relearning or splitting up code from monolithic files?").** Every step re-reads an agent's whole context, so a job's cost grows roughly with the square of its length, and every agent that rediscovers a trap pays for it again. So every brief's shared rules carry: (a) **hand off early**: at about 250 steps or 350k tokens, stop at a step that builds, commit, write `.claude/handoff/<prefix>-handoff.md` (done, remaining, the exact next step, files, traps) and report, and a fresh agent continues from the note; (b) **the known traps** that cost earlier agents many steps: Git Bash `sed -i` turns CRLF to LF (edit with Edit or node); the tool guard refuses backticks in double-quoted commands and git mixed with heredocs or loops (write scripts with Write); the MCP `game_boot` boots the main checkout's exe (from a worktree use `node scripts/probe-sweep.js --vantages <file>`); native-only tests need `#[cfg(feature = "native")]`; the size ratchets (`src/lib.rs`, `src/gui/mod.rs`, `src/renderer/mod.rs`, `celestial.rs`, `materials.rs` sit at budget: new code goes in new modules from the start); editing `crates/humanity-core` rebuilds every crate; timing tests flake under load (rerun alone); a test reading what a system was told passes trivially; read BUG numbers at merge time; merge `origin/main` only, never another agent's branch (a branch later squash-merged makes the merge apply its work twice, 2026-11-14). (c) Briefs name the exact files to read by section, from the code map and the crate cards, so agents do not survey the repo. Structural fixes that remove repeat merge conflicts (a hand-listed test line in the Justfile, one central doc-comment site list) are worth an agent of their own.
- **Agents in one session SHARE its scratchpad folder: tell every agent, in its brief, to prefix its scratch files with its own name and keep its commit-message file in its worktree** (2026-10-30: two of six agents in a wave wrote an unprefixed `commit-msg.txt` there, one commit briefly carried the other agent's message, and a `serve-web.js` was overwritten). After committing, an agent checks `git log -1 --format=%B`. Logs too: on 2026-12-04 a sibling's verify wrote the same `verify.log` and showed another agent a false fingerprint failure, so a brief names every scratch log with the agent's prefix. And restoring a file with Node's `copyFileSync` keeps its old modified time on Windows, which can hide the change from cargo: touch it, or write it with `writeFileSync`.

  - **Build caches fill C: (it filled on 2026-09-27; the main `target/` reached 1.13 TB on 2026-09-29).** Each worktree builds its own `target/` (8 to 10 GB) and cargo never prunes. The hourly, silent "HumanityOS Dev Disk Guard" (`scripts/pc-disk-guard.js`, `just install-disk-guard`; last run in `just brief`'s DISK row) deletes old builds of our crates in every target folder (per unit, beyond the newest six and untouched for 12 h, in cargo 1.100's `build/<package>/<hash>/` folders and the old `deps/`), beside cargo 1.100's layout the whole old one untouched for 7 days (`deps/`, `build/<name>-<hash>/`, `.fingerprint/`, dependencies' files too, which cargo 1.100 never reads; BUG-582), worktree targets idle 48 h by their own files, incremental caches untouched for 12 h at 75% full and the whole main `target/` at 85%: build output only, every step beside running builds, but never a folder a build is using (its cargo lock held, or a running program naming it; `docs/ai/builds.md`, "Disk"). Until 2026-12-20 it pruned nothing (it read only `deps/`, and the other steps waited for no build anywhere), and C: went from 55% to 84% in two days. Still yours: delete a merged worktree's `target/` (worktree and branch stay); put scratch builds' target in the scratchpad and delete it after; check `df -h /c` before a wave of worktree agents; `cargo clean` when C: runs short (nobody else building, no game running; ~10 min to rebuild). A landed worktree (`git cherry main <branch>` prints no `+` line, and its `git status` shows only `.claude/settings.local.json`) may go with `git worktree remove --force`, branch kept. Deleting `target/` never loses work, so it is not the operator-only `clean-worktrees`.

### The safety classifiers, 2026-07-06 and 2026-09-15 (section 6)

*Note (2026-10-23):* Fable access has since ended (the July journal records the Fable-to-Opus
handoff plan; sessions now run on Opus). The "stay on Fable" goal below is history, but the
framing lessons are not: the `[bio]` kill of 2026-09-15 happened on Opus 5. Keep prompts in plain
feature-completeness terms. For parallelism in general, section 4's throughput rule wins; the
"prefer SOLO work" advice applies to security-adjacent work, as the paragraph itself scopes it.

**Stay on Fable; do not trip the model safeguard (operator, 2026-07-06).** The
operator pays for Fable-tier access and wants the work done on Fable. Fable has
a broad dual-use safeguard that, per its own notice, may flag routine coding and
security-adjacent work; a flagged turn is auto-switched to Opus (and if the Opus
safety classifier is momentarily unavailable, a follow-up tool call can fail with
"Service is busy"). What tripped it on 2026-07-06: a 6-agent audit workflow whose
prompts were dense with security jargon (E2EE, authorization gates,
permission-gated, ban, identify challenge, adversarial). To keep sessions on
Fable: (1) prefer SOLO work over large fan-out workflows -- a 6-agent security
audit spawns six flaggable prompts; reading the code yourself triggers none. (2)
Describe work in plain feature-completeness terms ("is the DM flow finished",
"can the app reach the server", "does the Files page add/remove server files"),
not offensive-security framing ("harden the attack surface", "authorization
gates"). (3) Keep actions small and incremental. This is about avoiding
FALSE-POSITIVE flags on legitimate cooperative-platform work, nothing more. Big
multi-agent swings are still fine for plainly-worded non-security tasks (maps,
refactors, gameplay); reserve them for those.

**The same thing happens with a `[bio]` classifier on Library health and
toxicology guides (2026-09-15, Opus 5).** A subagent writing the home-canning
safety guide was killed mid-work, ~80% done, with `Details: [bio]`. The topic is
about as mainstream as consumer safety gets (USDA publishes a whole book on it),
but the PROMPT was dense with toxicology framing: lethal dose, toxin production,
spores germinating, poison. Relaunching with the same required content described
in practical terms ("why home canning has tested processes and what each rule is
protecting against") went through fine. Nothing was written when it died, so the
work was lost entirely, not just interrupted.

Several Library topics still to write sit in this territory: `forage_toxic`,
`forage_edible`, `health_poisoning`, `chem_toxins`, `hunting`, `butchery`. For
each, write the prompt the way the finished guide would describe itself to a
reader, not the way a toxicology paper would. Say what the reader is deciding
("which foods need a pressure canner and why"), not what the mechanism is called.
The safety content itself is unchanged and must stay complete; it is the framing
that trips the classifier. If one dies anyway, check whether the agent wrote its
file before relaunching, and reframe rather than retrying verbatim.

### Worktrees and the cleanup (section 7)

- Run `just clean-worktrees` to kill stale AI context before it corrupts new work. **OPERATOR/ORCHESTRATOR ONLY: a dispatched subagent must NEVER run this.** The script (2026-07-01 hardened, `scripts/clean-worktrees.js` since 2026-11-20) refuses to touch a worktree with uncommitted changes or unlanded commits, but a subagent told to "read CLAUDE.md first" (a routine review-agent instruction) used to read this step literally and run it as its own first action, force-deleting sibling worktrees mid-review; it happened 3 times in one day before the script was hardened. If you are a subagent reading CLAUDE.md as background context for a specific delegated task, skip this step entirely; it is not part of your task.

- **`just clean-worktrees` is OPERATOR/ORCHESTRATOR ONLY (START HERE step 0): a dispatched subagent never runs it.** Stale worktrees cause context rot: an agent reporting edits under `native/src/`, `server/src/` or `crates/` (gone since v0.90.0) found one, so never trust agent reports blindly. Since 2026-07-01 the script skips a worktree with uncommitted or unmerged work (only `--force-unmerged` destroys it); before that it destroyed agents' unmerged work three times in one day, commits and branches included. Before running it, confirm every agent dispatched this session is merged into main or explicitly abandoned. Re-sync a stale worktree of YOUR OWN with `git fetch origin main && git reset --hard origin/main` inside it, NEVER in the shared checkout. This SUPERSEDES START HERE step 15's "Run `just clean-worktrees`" for anyone but the operator or an orchestrator, and the older advice to run it regularly and hard-reset your current worktree.

- **Squash merges and the ledger (2026-11-20).** Every agent branch is squash-merged, so its commits never appear in main's history; on 2026-11-16 the old script therefore called 209 of 211 landed worktrees "unmerged" and kept them. The cleanup now counts a branch as landed when its tip is in main's history, when the ledger `data/coordination/merged-branches.jsonl` records it (written by `just record-merge <branch>` right after each squash commit: the `merge-agent` skill, section 3), or when main provably holds every change it makes (a three-way merge into main's tip, or into the squash commit itself, adds nothing; where you resolved the squash by hand, that commit has every line the branch added and none it removed: `scripts/lib/landed.js`). It removes a landed worktree only when it is also unlocked (Claude Code locks a running agent's worktree), idle for 2 hours, and has no uncommitted file except `.claude/settings.local.json`; it keeps the branch. It refuses to remove anything unless run from the main checkout, so a dispatched agent inside its worktree cannot run it (`--dry-run` works anywhere). Run `just clean-worktrees --dry-run` first: every worktree is listed with its verdict and reason. `just merged-branches backfill --write` records, once, the branches that landed before the ledger existed, so later runs skip the slow content proof. A merge you trimmed or edited fails the content proof: only its `record-merge` line lets the cleanup remove that worktree. For each unproven branch the dry run names the likeliest squash commit (the one touching most of its files), so `just record-merge <branch> --squash <commit>` settles one you recognise.

### Shared files: the sealed-sender cutover, the ship bundle and the scratch tree (section 8)

**When a SHARED file (lib.rs etc.) holds both your hunks and another session's:**
stage it hunk-selectively, then prove the staged tree compiles before pushing.
Recipe (used 2026-08-23, sealed-sender DM cutover, when lib.rs carried another
session's in-flight renderer hunks referencing fields that existed only in their
uncommitted files): (1) `git diff <file>` and identify your hunks by content;
(2) write ONLY your hunks to a patch (script it; hunk headers self-locate by
context) and `git apply --cached that.patch`; (3) `git checkout-index -a
--prefix=<scratch>/` and run `cargo check` for BOTH feature sets in the scratch
tree - that is EXACTLY what CI and the tag build will see, and it catches the
half-a-refactor-committed failure the working-tree build cannot. Never commit a
shared file wholesale while another session's hunks are in it.

**`just ship` is not hunk-selective (2026-12-09, the Main Menu to Title rename).** Its
`bundle-web` copies the WORKING tree's `web/` into `app/web/` and `_stage-generated` stages all of
`app/web`, so another session's uncommitted `web/` edits (their words in `web/shared/i18n-en.js`)
ride into your commit. When a shared file's hunks were staged by hand, run ship's steps by hand
too: `just theme`, `just bundle-web`, `git add -- app/web`, then put each such bundled file back
to its staged source (`git show :web/shared/i18n-en.js | git hash-object -w --stdin`, then `git
update-index --cacheinfo 100644,<hash>,app/web/shared/i18n-en.js`) and that file's sha256 and size
in `app/web/manifest.json`; then `git commit -F`, `just bug-numbers` and `git push origin main`. No bump and no tag
(2026-12-15): a push is not a release, and only the release skill's `just tag` makes one
(`docs/ai/release.md`). A `checkout-index` scratch tree is not a git checkout: there
`dxc-dlls.test.js`, `release-files.test.js` and `web-root-retired.test.js` fail for that reason
alone (run them in the real checkout), and a cargo run from inside `C:\Humanity` still finds the
build slot's `.cargo\config.toml` (with `CARGO_TARGET_DIR=C:\Humanity\target` the dependencies are
reused). **But the build scripts' output is shared too (2026-12-10):** cargo hashes a path package by its
place in the workspace, not its folder, so the scratch tree and the checkout are the same packages
to the shared target, and `HUMANITY_REPO_ROOT` (written by `build.rs` and `crates/repo_root.rs`)
names whichever tree ran them last. Once that tree is deleted, every build anywhere fails with
`couldn't read <deleted tree>/data/items.csv` (seen that day, another session's scratch tree).
While the scratch tree lives, the other sessions' builds in the shared target meet its outputs too
(the Menu session's report, 2026-12-11). So **give a scratch tree its own `CARGO_TARGET_DIR` inside
the scratch folder** (a full first build and 8 to 10 GB, deleted with the tree), never
`C:\Humanity\target`. A tree that did build into the shared target: `touch crates/repo_root.rs
build.rs` in `C:\Humanity` right after deleting it (the mtime alone; nothing changes in git), so the
next build reruns them with the checkout's folder. Two more traps of such a tree: `checkout-index`
writes CRLF under this machine's `core.autocrlf`, so a script matching LF text there finds nothing
(keep each file's own endings); and copying its bundled `app/web` back changes files whose bytes
differ only in line endings, so put those back to HEAD's bytes before rewriting the manifest. A
`node_modules` junction into the scratch tree goes first with `cmd //c rmdir <link>`, never `rm -rf`
through it.

**Landing your OWN worktree branch when the shared checkout has uncommitted edits in some of its
files (2026-12-12, the hot reload: en.json, FEATURES.md, i18n-en.js and the Library index open in
another session).** Skip the hand-staging above: make the whole commit in the worktree, which is
main plus your work and nothing else. Rebase on `origin/main`, run `just theme`, `just bundle-web`,
`git add -A` (allowed in your own worktree), `git commit -F` (no bump: since 2026-12-15 only a
release moves the version). Then in `C:\Humanity`, with nothing staged and HEAD equal to that
commit's parent: `git reset <commit>` fast-forwards main and the index and leaves the working tree
alone; `git checkout -- <path>` writes each of your files nobody has open (`rm` the ones it
deletes); each file another session has open gets `git merge-file -p <their copy> <base> <yours>`
(feed it LF, give the result back their line endings); a generated one is regenerated instead
(`node scripts/build-library.js` for the search index). Prove it before pushing: each open file's
`git diff` +/- lines equal what they were before, and `git write-tree` equals the commit's tree.
Then `git push origin main`; a release is the release skill's (`just tag`), never this push. The bundle and its manifest come from a clean tree, so
nothing of theirs rides along, and the branch tip IS main, so no ledger line is needed.

### The hand-made sync that overwrote four files (section 8, 2026-12-15 and 16)

**Syncing the shared checkout's main to `origin/main` (2026-12-15).** Use git's own guard:
`git merge --ff-only`, or `git reset --keep <commit>` when local main holds stale copies of pushed
commits; both refuse when a file someone has open would change. A hand-made sync (`update-ref`,
then `git checkout <commit> -- <files>`) has no guard. On 2026-12-15 one re-fetched between its dry
run and its run, main moved meanwhile, the run rebuilt its file list against the newer commit, and
`git checkout` overwrote four files holding another session's uncommitted work; two parts came back
only from Claude Code's file-history snapshots, one not at all. So, when a hand sync is unavoidable:
first `git hash-object -w` every locally modified file (each stays recoverable from the object
store); pin the target by commit id and never fetch between plan and run; refuse, never check out,
any file in the diff that has local edits and is not in the proven merge list; and treat a
"Permission denied" write as a reader holding the file: retry it, never skip it. Staged work is
another session's too: `git reset` in any form (`--keep` included) unstages every hunk another
session staged, so check `git diff --cached --stat` first, prefer `git merge --ff-only` (it keeps the
index), and tell the owner of anything it unstaged. A push built by hand
(`git push origin $N:refs/heads/main`) checks first that `$N` is a 40-character commit id: an empty
`$N` makes it `git push origin :refs/heads/main`, a request to DELETE main (2026-12-16: a failed
`commit-tree` left it empty, and only GitHub refusing to delete the default branch stopped it).
And a commit built from a copy of a file taken earlier puts back what others changed since: build
each file from `origin/main`'s own copy at the moment of the commit (on 2026-12-15 one commit
reverted this paragraph's previous sentence that way).

## Releasing: the passages behind docs/ai/release.md

(Moved here from `docs/ai/release.md` on 2026-12-26, word for word, when it was condensed the way
`docs/ai/builds.md` and `docs/ai/orchestrator.md` were on 2026-12-22.) Where the two differ,
`docs/ai/release.md` wins. "Above", "below" and "the next section" mean the old document's. The rules had
stood in `CLAUDE.md` until 2026-10-23, when it was split by audience.

### When to release: the batch, the weekly release weighed, and the releases he never had (2026-12-12 and 15)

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

### The version SOP as it stood until 2026-12-26

*Note (2026-10-23):* this section was headed "MANDATORY before every push" until the 2026-10-22
batching rule above; these are the steps of a RELEASE.

**Semver rules:**
- `0.X.0` → Rust code changed (requires recompile on VPS)
- `0.X.Y` → Non-Rust changes only (HTML/JS/CSS/docs/config)
- `1.0.0` → Reserved for fully functional product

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

**Nothing but a release moves the version (2026-12-15).** `just build-game` used to bump the patch version at its start (and `just play` ran it), which left a bumped, uncommitted Cargo.toml for the next release to trip over: v0.705.1 landed Cargo.toml at 0.705.2 under a v0.705.1 tag that way. `build-game` and `just bump` are gone (`just deliver` is the build, `just play` runs it); the release skill and `just release` are the only bumps, and `scripts/tests/release-door.test.js` fails on any other. So an already-bumped, uncommitted Cargo.toml is a release in progress: do NOT run `bump-version` again (that double-bumps); commit it with its release.

(Already out of date when moved: the VPS has compiled nothing since 2026-10-30, and the tool guard has
refused step 4's hand-typed chain since 2026-12-12.)

### Why a release is a draft first (2026-12-04, BUG-460)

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

### Two stray tags: a number from memory (2026-08-25) and an empty one (2026-09-29)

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

(Already out of date when moved: the snippet's `git tag "v$V"` line is `just tag`'s work alone since
2026-12-12.)

### Five releases the operator never saw (2026-09-21)

- **After pushing a Rust release**: run `just deliver` (build + archive + refresh the taskbar exe), or the operator cannot see the work. `just brief` now prints a DELIVERY row that answers this directly, and `just check-delivery` answers it on demand; the VERSION row above it compares the repo to GitHub, which is NOT the same question and read "in sync" through five undelivered releases. Detail follows. CI builds a Windows exe only for a tag (the Build Desktop workflow), never what he launches by itself, and **`just launch` boots the operator's copy, `HumanityOS.exe` in the repo root** (or a newer `v*_HumanityOS.exe` archive beside it), which only `just deliver` or `node scripts/archive-build.js` refreshes. A plain `cargo build --features native --release` updates `target/release` and NOTHING else, so an agent can ship five tagged releases while the operator keeps launching the build from before them (this happened 2026-09-21: he was on v0.1326 at v0.1331). Use `node scripts/archive-build.js` on its own when the release build already exists; neither bumps the version (only a release does, since 2026-12-15).

### The deploy, when the VPS stopped compiling (2026-10-30) and its leftovers were found (2026-11-06)

Push to `main` → GitHub Actions (`.github/workflows/deploy.yml`, since 2026-10-30): **plan** reads from the VPS the commit the running relay was built from (`target/release/HumanityOS.source`) and the commit at its last restart (`HumanityOS.started`); **build** (only when `src/`, `Cargo.*`, `build.rs`, `rust-toolchain.toml` or `.cargo` changed) compiles `--features relay --no-default-features` on GitHub's Ubuntu 22.04 runner of the VPS's own kind (x86-64 or arm64: the plan reads the VPS's `uname -m`, 2026-11-28) and checks it needs no newer glibc than Debian 12's 2.36, the oldest a self-hoster may run (both project servers run Debian 13, glibc 2.41, since 2026-11-27); **deploy** moves the checkout to the pushed commit, the one its program was built from (never to a newer main: BUG-704), updates the timers and web root, swaps the new program in with one rename, and restarts the relay only when its program or `data/` changed, then waits for `/health` to answer ok. A docs or web-page push no longer restarts the relay. The VPS no longer compiles at all (it took 10 to 11 minutes on its two cores, beside the live relay).

Two more things every deploy does (2026-11-06, BUG-252): it installs the push's copy of every file the server runs from OUTSIDE the checkout (`scripts/server-files.txt`: the backup script in `/usr/local/bin`, the timers' units, the release manifest script) through `scripts/install-server-files.sh`, by rename, with a line for each one it replaced; and it clears the build leftovers in `target/` with `scripts/clear-build-cache.sh`, which keeps `target/release/HumanityOS` and the `HumanityOS.source`, `.started` and `.incoming` files beside it (29 GB of leftovers from the VPS's own builds were still there on 2026-11-06). public.guide gets the same files from `relay-follow-releases.sh`, which runs the release's installer after each update and every hour it finds the node current; both servers' disk guards clear the leftovers every 20 minutes. `just brief`'s SCRIPTS row (and `just server-files`) compares each server's installed copies with the repo's over a read-only ssh call and names any that differ.

- Deploy `git pull` fails if server has local changes -> `just sync` fixes it

(Already out of date when moved: the build also runs when `crates/` changed, three folders under `data/`
never restart the relay, and the deploy resets the checkout with `git reset --hard`, so the server's local
changes no longer fail it.)

### What the desktop needs on the release, and the two-part program (2026-11-29 to 2026-12-24)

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

### The mirror: pushed until 2026-11-09, and the first run that pulled (v0.1552.0 and v0.1553.0)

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

(Already out of date when moved: since 2026-11-20 it also takes the phone's whole APK, when the release
carries one.)

### An asset release took "Latest" (2026-11-07)

   **Never let an asset release take GitHub's "Latest" label** (`--latest=false` above). The
   download page, `web/shared/shell.js`'s version check and the relay's `releases/latest/download/`
   links all read `releases/latest`, which must always be the newest GAME release. On 2026-11-07
   the first upload was made without the flag and became Latest, so the download page found no
   app; `gh release edit v<newest game version> --repo Shaostoul/Humanity --latest` put it back.

(Already out of date when moved: `web/shared/shell.js` reads the server's own list, `/releases/manifest.json`.)

### The limits of a hold, as written on 2026-11-28

Limits, said plainly: an app that already installed the bad version keeps it until the fix (a phone
cannot go back); a desktop whose exe was swapped before it read the hold keeps the swapped exe (the
version picker installs an earlier one); and someone controlling every place an app reads could
withhold a hold from an app that never saw it.

(Already out of date when moved: a desktop that runs the held version puts the version before it back,
`roll_back` in `src/updater/desktop.rs`, 2026-11-29.)

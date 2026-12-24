# Checks and lints: what guards the code, and how to run each one

**Who reads this:** anyone whose change went red, anyone adding a check, and anyone who wants to know
what a green `just verify` actually proves. **Checked against the code 2026-12-20** (the counts, the
"Before a push" row and `scripts/verify-changed.js`; before that 2026-12-11): the Justfile,
`scripts/run-lints.js`, `scripts/rig-tests.js`, `scripts/test-discovery.json`, each lint's own header
comment, `scripts/install-git-hooks.js`, `scripts/hooks/tool-guard.js` and `.github/workflows/`.

Replaces `validate_data.md` (deleted), which described a validator that `just validate-data`
never ran (see the end of this page). Which check to run for which change, and how long each takes:
[dev-loop.md](/library#dev-loop).

## The families at a glance

| Family | What it is | Run them all | Run one |
|---|---|---|---|
| Std-only lints | 51 small Rust programs in `tests/*.rs` (52 files, one left out: below) that read the source as text | `just lints` | `node scripts/run-lints.js emdash_lint` |
| Node checks inside `just lints` | encoding, how-tos, crate layers, crate cards, run catalogues, unreferenced items, held i18n keys | `just lints` | the script itself, e.g. `node scripts/check-unreferenced.js` |
| Node tests | about 340 `node --test` files in `scripts/tests/`: the website's checks, the rigs' judges, the scripts' own tests | `just rig-tests` | `node --test scripts/tests/tool-guard.test.js` |
| Library tests | the Rust unit tests of every workspace member | `just test-lib` | `just test-lib <name piece>` |
| The data validator | how-tos, the menu, and the library tests that read the shipped data | `just validate-data` | the three lines of the recipe, below |
| The warnings ratchet | rustc warnings in our crates, budget zero | inside `just verify` | `node scripts/warnings-ratchet.js native` (or `relay`) |
| Size ratchets | per-file counts that may only go down | inside `just lints`, `just rig-tests` and the library tests | the lint or test that holds the budget |
| Runtime checks | boot the real game and judge what happens | `just verify-runtime` and the other `verify-*` recipes | each recipe |
| Git hooks | a pre-commit and a pre-push gate on your own machine | `just install-hooks` installs them | they run on `git commit` / `git push` |
| The machine check | whether this computer has what development needs: toolchains, sign-ins, the build slot, the guards, the graphics driver, game downloads, work GitHub lacks | `just doctor` (read-only; exits 1 when something is missing) | `just local-work` for the work GitHub lacks |
| The tool guard | refuses dangerous commands before an AI session runs them | wired in `.claude/settings.json` | `node --test scripts/tests/tool-guard.test.js` |
| CI | GitHub Actions on every push and pull request | automatic | the Actions tab |
| Before a push | the checks a change touches, against `origin/main` (2026-12-20) | `just verify-changed` | `just verify-changed --plan` prints what it would run |

## The std-only lints (`tests/*.rs`)

Each lint is a single Rust file that uses only the standard library: it reads source and data files as
text and fails when a rule is broken. They are compiled with plain `rustc`, never through cargo, so they
never link the engine (whose test link on Windows can hit the linker's `LNK1318` debug-file limit,
BUG-174) and they run in seconds.

`just lints` runs `node scripts/run-lints.js --all`: **every** `tests/*.rs` file, found by discovery,
minus the exclusions in `scripts/test-discovery.json` (today only `federation_two_relays`, below). Add a
lint by adding its file; there is no list to edit. The runner compiles each lint once per content into
`target/lint-cache/`, runs four at a time, runs every lint even after a red one, and prints `>> lint ok:
<name>` for each pass and `LINT FAILED: <name>` with that lint's output for each failure.

**Run one lint alone**, either way:

```bash
node scripts/run-lints.js emdash_lint theme_token_lint      # one or more, by file name
node scripts/run-lints.js --all --list                      # the names --all would run

# By hand, the way the runner does it (the lints read CARGO_MANIFEST_DIR at compile time):
CARGO_MANIFEST_DIR="$(pwd)" rustc --test --edition 2021 -A warnings tests/emdash_lint.rs -o t.exe && ./t.exe
```

`--no-cache` compiles fresh if you suspect the cache. Some lints take settings through the
environment, documented in their headers (for example `I18N_DUMP=<file>` and `HINT_REPORT=1` for
`i18n_lint`).

Every lint, with what it guards (from its own header; the header holds the reason and the incident
that caused it):

| Lint | Fails when |
|---|---|
| `account_sql_lint` | a table the account export or erase queries (`src/relay/storage/account.rs`) does not exist; a missing table looked exactly like "nothing found" |
| `activities_catalog_lint` | `data/gameplay/activities.json` claims something untrue: a status outside the fixed set, an evidence path that does not exist, a skill id that is not a row of `data/skills/skills.csv` |
| `admin_action_coverage` | an `/api/admin` route or a relay chat command is missing from `data/admin/actions.json`, the registry both apps and an AI read (or is not named as a member command) |
| `android_manifest_lint` | `android/AndroidManifest.xml` lacks a permission or service the phone app's Java needs on current Android |
| `app_voice_key_lint` | the app's own chat voice (`AppVoice::say`) is built from anything but an i18n key written as a literal, so a server's text could pose as the app |
| `bind_group_entry_lint` | a `create_bind_group` gives its layout other bindings than the layout declares (the v0.1029 to v0.1038 world-entry panic) |
| `byproduct_use_lint` | a byproduct (slag, sawdust, bran) is not a real item, is used by nothing, or a recipe yielding it creates mass |
| `det_math_lint` | simulation code calls the operating system's maths (`.exp(`, `.sin(` and the rest), which rounds differently per OS, so a sim run would not match across computers (BUG-426) |
| `emdash_lint` | a string literal under `src/gui/` holds an em dash (escape: `// emdash-exempt: <reason>`) |
| `engine_wiring_lint` | an `impl System` in `crates/humanity-systems/src/` is neither registered in `src/engine/sim_boot.rs` nor listed as deferred with a reason |
| `file_size_ratchet` | a watched large file grows past its line budget (budgets live in the test and only go down) |
| `fling_lint` | the pages' count of bare vertical `ScrollArea`s goes up; a list uses `widgets::fling::vertical` so a finger's flick scrolls on a phone |
| `focus_optin_lint` | `HUMANITY_TAKE_FOCUS` appears outside its allowlist; a script that set it could steal the operator's focus |
| `frame_split_lint` | the frame's simulation step does not run first and once, or reads view state, so the headless runner would step differently from the game |
| `gpu_test_gate_lint` | a test opens a GPU device anywhere but through `src/renderer/test_gpu.rs` (a driver deadlock froze the suite) |
| `guilds_retired_lint` | a guild page, table, enum variant or menu entry comes back (guilds retired into organisations, 2026-11-15) |
| `http_client_lint` | an HTTP client is started anywhere but the one file that sets its TLS provider and certificate roots |
| `i18n_lint` | words written into native UI calls exceed a file's budget, a key the code asks for is missing from `en.json`, a translation holds a key English lacks, or controls without a hint exceed a page's budget ([words-and-docs.md](/library#words-and-docs)) |
| `icon_glyph_lint` | a string under `src/gui/` holds a glyph the app's font draws as an empty box |
| `layer_lint` | a floating surface is made outside `src/gui/layers.rs`, so it could sit in the wrong order |
| `market_merge_lint` | anything routes to the retired Trade page, or the old Real and Profile-alias names come back |
| `no_ai_in_app_lint` | an AI model runtime appears in the app's manifests or `Cargo.lock`, or the separate AI engine becomes a dependency (AI is optional and a separate download) |
| `page_change_lint` | `active_page` is written outside `src/gui/history.rs`, so a page change would skip Back and Forward |
| `page_parity_lint` | a paired page's native and web sources stop reading the same data file |
| `page_registry_lint` | a `GuiPage` variant or a `web/pages/*.html` file is missing from `docs/PAGES.md`, a count there is wrong, or the menu file names a page that does not exist |
| `recipe_mass_lint` | a recipe makes more than goes in (every row is weighed, with no exceptions), an amount is not a whole number, or an item counted in grams (its id ends in `_g`) does not weigh a gram |
| `recipe_sources_lint` | a recipe needs an input nothing in the game ever gives a player |
| `relay_log_privacy_lint` | a relay log line names a person (key, key prefix or name) at a routine event, or an internet address at a refusal |
| `repo_root_lint` | Rust names the repo root any way but `env!("HUMANITY_REPO_ROOT")` (no `CARGO_MANIFEST_DIR`, no file-relative `include_str!("../data/...")`) |
| `reuse_switch_lint` | a reuse-shaped field or static (a cache, memo, dirty flag) neither declares itself a reuse site that obeys the reuse switch nor says why it is not one |
| `rig_pin_lint` | a render path can bypass the rigs' determinism pins (the wind and the animation clock) |
| `role_gate_lint` | a role check does not go through the one helper per side, so the server's owner might not count as an admin |
| `scene_format_lint` | a scene pipeline is built for the display's format instead of the scene target's |
| `schema_alter_order_lint` | `Storage::open` names a column before the `ALTER TABLE` that adds it, which stops a live server at startup while fresh-database tests pass (BUG-046) |
| `settings_persistence_lint` | a setting bound on the Settings page is not a field on `AppConfig` that is both saved and loaded |
| `settings_used_lint` | a setting the Settings page binds is read by nothing but its own control, save and load |
| `signed_query_lint` | a relay handler reads a signed request's key or signature from the query string, an address of about 10 KB that nginx refuses with 414 (BUG-518) |
| `sim_gpu_free_lint` | the simulation's setup files name a GPU, window or egui type, so the sim could not build without a GPU |
| `sim_random_lint` | simulation code draws random numbers from the thread's generator instead of the run's seed |
| `simready_lint` | an NVIDIA SimReady model folder lacks its licence text, `SOURCE.md` or `physics.ron` (credit is a condition of its CC BY 4.0 licence) |
| `skills_data_lint` | a data file names a skill id that is not a row of `data/skills/skills.csv`, a retired skill id remains, or a practice id is missing from `data/skills/practice.json` |
| `snapshot_recipe_lint` | `just snapshot <name>` could report a page it did not render |
| `terminology_lint` | the retired account words ("seed phrase", "no account") or the old Media page's action words appear in anything people read |
| `text_cut_lint` | text is sliced by bytes where a character may straddle the cut, which panics (BUG-340) |
| `theme_editor_coverage` | a colour token in `src/gui/theme.rs` has no editable row on the Theme page (`src/gui/pages/theme_page/`) |
| `theme_token_lint` | a hardcoded colour appears under `src/gui/` or `src/renderer/`; add a token to `data/gui/theme.ron` and an accessor in `theme.rs`, never an entry in `LEGACY_OFFENDERS` |
| `tone_curve_lint` | the scene's tone curve is written a second time, or a shader that draws the scene applies it, so display colours would mix with light |
| `touch_widgets_lint` | egui's own 16-point small button is used outside the touch module; pages use `widgets::touch::small_button` |

`federation_two_relays.rs` is in `tests/` but is not a lint: it runs two whole relays in one process,
so it links the engine and is excluded from discovery. GitHub's Verify runs it on every push (the job
"native build + headless sim runs"); by hand, `cargo test --features relay --no-default-features --test
federation_two_relays`.

**Adding a lint:** write `tests/<name>_lint.rs` using only `std`, read the repo through
`env!("CARGO_MANIFEST_DIR")` (the runner sets it; code under `tests/` keeps that name, while `src/`
and `crates/` must use `HUMANITY_REPO_ROOT`, per `repo_root_lint`), put the rule and its reason in the header, and **see it fail first** on a tree that breaks the
rule: a check that has never been red has not been shown to work. Discovery picks it up from then on.

## The node checks inside `just lints`

After the lints, the recipe runs:

- `node scripts/check-encoding.js --all`: no tracked file holds a byte-order mark it should not, UTF-16
  or mojibake (the damage a PowerShell `Get-Content`/`Set-Content` round trip does). `--fix <file>`
  repairs one.
- `node scripts/build-how-to.js --check`: every How-to under `data/how_to/` passes the checker built
  from `schemas/how_to.toml`, every refusal is seen red on its fixture, and `data/how_to/index.json` is
  current.
- `node scripts/check-crate-layers.js`: no new reference the wrong way between crates
  (`scripts/crate-layers.json`).
- `node scripts/crate-cards.js --check`: every crate has its card in `docs/crates/` with the six headings.
- `node scripts/check-run-sources.js`: every row of the run catalogues in `data/piping` cites a real
  finding.
- `node scripts/check-unreferenced.js`: no new `pub` item that nothing in the code names. Rustc never
  warns about an unused `pub` item in a library crate, and every crate here is one. Keep one on purpose
  only with a reason in `scripts/unreferenced-keep.json`.
- `node scripts/check-held-i18n-keys.js` (2026-12-15): every string literal in `src/` and `crates/`
  shaped like an i18n key (lower case, dotted, starting with one of `en.json`'s groups) has its words
  in `en.json`. `i18n_lint` checks only keys passed straight to `t("..")`; this one also sees the keys
  held in `label_key()` fns, data arrays and matches, and the ones another crate hands back. A
  key-shaped literal that is not a key goes in the script's `NOT_KEYS` with its reason; a key built
  at run time needs a test that walks every value with `humanity_core::i18n::has`.
- `node scripts/bug-numbers.js --check` (2026-12-20): main holds no BUG placeholder (a new bug is
  written with one while the work is in progress, and the push numbers it: the top of
  `docs/BUGS.md`), and `docs/BUGS.md` heads no two entries with one number. On your PC "main" is
  `origin/main` as last fetched, so your own unpushed work never fails it; on GitHub it is the pushed
  commit, and a pull request may carry placeholders. Also a step of GitHub's Verify.

## The node tests (`scripts/tests/`)

`just rig-tests` (`scripts/rig-tests.js`) runs every `scripts/tests/*.test.js` under `node --test`, minus
the two in `scripts/test-discovery.json` that boot something (a headless browser, a throwaway relay).
`node scripts/rig-tests.js --list` prints the set; any other `--flag` goes to `node --test`
(`--test-name-pattern=...`). Each file's header says what it proves. The main kinds, by name:

- `*-web.test.js` (136 of them): the website's own checks, the mirror of the native lints. The word,
  hint, glossary and accessibility ratchets are here (`i18n-web`, `hints-web`, `glossary-terms`,
  `a11y-web`), and so is `inner-html-web` (user text never reaches `innerHTML` unescaped).
- `*-judge.test.js` and `*-check.test.js`: the verdicts the rigs grade a boot with, run on recorded
  fixtures, so the judge is tested without booting anything.
- The tooling's own tests: `tool-guard`, `lib-tests-policy`, `run-lints`, `warnings-ratchet`,
  `check-encoding`, `build-slot` and others.
- Cryptographic conformance on the website's side: `pq-acvp`, `pq-cross`, `dm-v2-kat` and their kin.

Run one: `node --test scripts/tests/<name>.test.js`.

## The data validator (`just validate-data`)

What the recipe really runs (Justfile, recipe `validate-data`):

```bash
node scripts/build-how-to.js --check        # every How-to checked, index.json current
node scripts/gen-navigation.js --check      # the website's menu in shell.js matches data/gui/navigation.json
node scripts/lib-tests.js registry parses data_is_wired shipped from_csv from_ron xp_curve
```

The third line runs the library tests whose names contain any of those words: a few hundred tests that
load the **shipped** files in the checkout's `data/` through the game's real loaders and hold them to
their rules. Examples, by test name: `every_shipped_plant_resolves_a_harvest_item`,
`every_shipped_trade_good_is_an_item`, `from_ron_dir_loads_the_real_quests`,
`the_shipped_navigation_file_parses`, `assembler_data_is_wired`, `the_websites_xp_curve_is_the_games_rule`.

What a pass looks like: `web/shared/shell.js's menu is current`, a `>> how-to ok:` line with the counts,
then the test marks and a summary with no failures.

What it does **not** do, whatever older docs said:

- There is no single schema validator. The files in `schemas/` describe each data shape for people
  to read; only `schemas/how_to.toml` is read by a checker (`scripts/build-how-to.js`,
  `src/how_to/check.rs`). A few scripts in `just preflight` check by hand what a schema describes
  (`check-locale-species.js`, `check-locale-phenology.js`, `check-web-sites.js`), and
  `check-schema-paths.js` checks only that the source paths a schema names exist.
- Unknown fields are refused only by the loaders that ask serde to (`deny_unknown_fields`, in 19
  source files, the quests among them); most loaders ignore a field they do not know.
- Reference checks (an id that must name a real item, skill or plant) exist, but as separate tests and
  lints: the ones above, `recipe_sources_lint`, `byproduct_use_lint`, `skills_data_lint`.
- It checks the **checkout's** `data/`, never a player's data folder, and it needs the Rust toolchain:
  the third line compiles the workspace's test programs on its first run after a source change
  (minutes), then takes about a fifth of a second. A player without a checkout sees the same kind of
  problem in the app: Settings > Data lists each file the run did not use because this version cannot
  read it, and why (`src/gui/pages/settings/data_folder.rs`).

## The warnings ratchet

Our crates have **zero** rustc warnings, natively and in the relay build, and a change that adds one
fails. `scripts/warnings-ratchet.js native` (GitHub's Windows machine on every push, and the first build
step of `just verify`) and `scripts/warnings-ratchet.js relay` (`just verify-relay-compiles`, and CI) run `cargo check --workspace
--lib --bins --tests` for that feature set, count the warnings in our own crates and compare with
`scripts/warnings-budget.json` (0 and 0). A warning is fixed, never budgeted. The ratchet also refuses to
count when anything hides warnings (`RUSTFLAGS=-Awarnings`, `--cap-lints`, a crate-wide allow), because
a zero read through hidden warnings proves nothing: until 2026-11-01 this PC's environment hid them and
1,071 native and 258 relay warnings piled up unseen. Detail: [../ai/builds.md](https://github.com/Shaostoul/Humanity/blob/main/docs/ai/builds.md), "The
warnings ratchet".

## The size ratchets

A ratchet holds a count that may only go down. It fails when the count rises, and most also fail when
it falls without the budget being lowered, so a win cannot be quietly spent on something new.

| Ratchet | Counts | Budget lives in | Lock in a win |
|---|---|---|---|
| `file_size_ratchet` | lines in each watched large file (`src/lib.rs`, `src/gui/mod.rs`, the chat page and others) | the test's own table | lower the number in the test |
| `i18n_lint` words | words written straight into native UI calls, per file | `tests/i18n_literal_budget.txt` | `I18N_RATCHET_WRITE=1` (see the lint's header) |
| `i18n_lint` hints | controls without a hint, per page | `tests/hint_budget.txt` | `I18N_RATCHET_WRITE=1` |
| `fling_lint` | bare vertical `ScrollArea`s in pages | the constant `MOST` in the lint | lower the number |
| website words, hints, accessibility, `innerHTML` | per web file or page | `scripts/tests/fixtures/{i18n-web,hint-web,a11y-web,inner-html-web}-budget.txt` | `I18N_RATCHET_WRITE=1 node --test scripts/tests/<test>.test.js` |
| the phone faults | layout faults per page at phone size (`src/gui/phone_path_tests.rs`; `PHONE_PATH_ONLY=<prefix>` runs only the scenes whose names start with it and lists each fault, a few minutes instead of ten while fixing one page) | `tests/fixtures/phone-path-budget.txt` | `PHONE_PATH_RATCHET_WRITE=1` |
| unreferenced `pub` items | new ones may not appear | `scripts/unreferenced-keep.json` | remove the item or keep it with a reason |
| rustc warnings | warnings in our crates | `scripts/warnings-budget.json` (0 and 0) | already zero |

Raising a budget is an operator decision recorded in the commit message, never a way to make red go
green.

## Git hooks (`just install-hooks`)

`just install-hooks` runs `node scripts/install-git-hooks.js`, which writes two git hooks into the
repository's hooks folder (worktrees share it):

- **pre-commit:** refuses staged paths under `native/src/` or `server/src/` (folders gone since v0.90.0), refuses text
  garbled by a PowerShell round trip (`check-encoding.js --staged`), refuses more than 40 staged `.rs`
  files at once (the shape of an accidental `cargo fmt`), runs
  `cargo check --features relay --no-default-features`, and runs seven lints (`emdash_lint`,
  `theme_token_lint`, `theme_editor_coverage`, `icon_glyph_lint`, `engine_wiring_lint`,
  `schema_alter_order_lint`, `bind_group_entry_lint`; checked against
  `scripts/install-git-hooks.js` on 2026-12-16).
- **pre-push:** refuses while untracked `.rs`, `.ron` or `.csv` files exist, since they compile for you
  and fail CI's fresh checkout.

`git commit --no-verify` bypasses them in a real emergency; CI is the backstop either way.

**Fixed 2026-12-16:** the first check also listed `crates/` as a dead path, but since the crate split
(2026-11-01) `crates/` holds the workspace members, so every commit touching a crate was refused (found
2026-12-11). Reinstall the hooks (`just install-hooks`) wherever they were installed before the fix.
`just doctor` says whether they are installed on a computer.

`scripts/install-hooks.js` (no "git" in the name) is something else: it installs Claude Code hooks.

## The tool guard (AI sessions in this repo)

`scripts/hooks/tool-guard.js` runs before every Bash or PowerShell command, and every file write or
edit, of an AI session started in this repo (wired in `.claude/settings.json`), and refuses, with the
rule and the alternative:

1. a sweep of the shared checkout: `git add -A`, `git add .`, `git add -u`, `git commit -a`, a pathless
   `git stash`, `git reset --hard`, `git checkout -- .`, `git restore .` (allowed inside an agent's own
   worktree under `.claude/worktrees/`, and with explicit paths anywhere);
2. `cargo fmt` and `rustfmt` in any form;
3. a PowerShell write to a repo file (`Set-Content`, `Add-Content`, `Out-File`, `>`);
4. a backtick inside a double-quoted bash string or an unquoted heredoc (bash runs it as a command);
5. on Windows, cargo's output filtered by a forward-slash-only path (cargo prints backslashes, so the
   filter hides errors);
6. a release tag or a GitHub release made by hand (only `just tag` makes one);
7. a session that another session launched, working in the shared checkout: there it may read and make
   its own worktree, and nothing else (`scripts/hooks/main-checkout.js`, 2026-12-21). It is also told so
   when it starts. A session a person opens is never held, nor are that session's own subagents. To let
   a launched session in on purpose: `node scripts/hooks/main-checkout.js allow <session id>`.

It fails open: an error inside the guard lets the command run. Two more hooks sit beside it:
`scripts/hooks/post-edit-encoding.js` checks each file an AI edit touched for encoding damage, and
`scripts/hook-push-guard.js` warns (never blocks) before a `git push` about untracked source files and
renderer-shaped commits with no passing `just verify-runtime` newer than them. A false refusal is a bug
in the guard: add the case to `scripts/tests/tool-guard.test.js` and fix it. A person typing in their own
terminal is not guarded; the same rules apply by hand.

## What CI runs (`.github/workflows/`)

| Workflow | When | What |
|---|---|---|
| `verify.yml`, job "check + lints" | every push to main and every pull request | the relay build with warnings counted (`warnings-ratchet.js relay`) and its own tests; **11** of the lints (`emdash_lint`, `theme_token_lint`, `theme_editor_coverage`, `icon_glyph_lint`, `engine_wiring_lint`, `schema_alter_order_lint`, `bind_group_entry_lint`, `admin_action_coverage`, `gpu_test_gate_lint`, `repo_root_lint`, `settings_used_lint`); encoding; doc links (must be 0 broken); BUG numbers (no placeholder on main, no number heading two entries: `bug-numbers.js --check`); the in-app Library matches its sources; every i18n key in Rust code has its words; the run catalogues' sources; the recovery-phrase wordlists in sync; post-quantum conformance on the website's side and two Rust crates' (`humanity-protocol`, `humanity-dm`) |
| `verify.yml`, job "native build + headless sim runs (Linux)" | same | `cargo build --features native` on Linux, then one game day of `--sim soak` and the cell homestead's route through `--sim walk`, with no window and no GPU |
| `verify.yml`, job "native build, warnings counted (Windows)" | same (a newer push cancels an older run's, except on main) | `warnings-ratchet.js native` on Windows (since 2026-12-22; until then only on a developer's own computer) |
| `verify.yml`, job "dev tooling (Linux)" | same | every node test, exactly as `just rig-tests` finds them |
| `verify.yml`, job "native lib tests (Linux)" | same (a newer push cancels an older run's) | every workspace member's lib tests with the `native` features, exactly as `just test-lib` runs them (since 2026-12-12); about 13 minutes of tests after the build |
| `advisories.yml` | every push to main, every pull request, daily | `cargo audit` over `Cargo.lock` and `npm audit` over the node packages; fails on any known vulnerability |
| `deploy.yml` | every push to main | builds the relay on GitHub and swaps it in on the server, restarting only when needed |
| `deploy-pages.yml` | every push to main | the public documentation site on GitHub Pages |
| `build-desktop.yml` | a `v*` tag | release builds for Windows, Linux and macOS, the relay builds and their test battery, the data bundle, the release |
| `build-android.yml` | a `v*` tag, by hand, and pushes to main that change the Android build | the phone app |
| `build-dxc.yml` | by hand | the shader compiler DLLs the Windows download carries, built from source |
| `uptime.yml` | every 15 minutes | an off-server health check of the live site |

What CI does **not** run: 38 of the 49 lints (CI's lints step names 11), the lib tests that need a GPU (they stand down
without one), and anything that boots the game. Those are `just
verify` and the runtime checks on a developer's machine, which is why a green CI is not the whole bar.

## Related

- [dev-loop.md](/library#dev-loop): which check for which change, and how long each takes.
- [../ai/builds.md](https://github.com/Shaostoul/Humanity/blob/main/docs/ai/builds.md): the build slot, the test-run policy, measured times.
- [../design/words-i18n.md](https://github.com/Shaostoul/Humanity/blob/main/docs/design/words-i18n.md): the word system and its ratchets in full.
- [../ai/renderer.md](https://github.com/Shaostoul/Humanity/blob/main/docs/ai/renderer.md): why renderer changes must boot, and how.

## Earlier documents this replaces

Deleted 2026-12-19 in the docs condense pass (CLAUDE.md, Keep It Stupid Simple); each can still be
read from git at the commit named, for example `git show 047b80fa1:docs/contributor/validate_data.md`.

- `contributor/validate_data.md` (at 047b80fa1): the data-validation gate as first specified; `just validate-data` never ran its checks as one tool.

# Adding a lint: a worked walkthrough

A **lint** here is a small Rust test program in `tests/` that reads the repository's source and data
files as plain text and fails when a rule is broken: "every vertical list in a page uses the fling",
"no simulation code draws from the thread's random generator", "nothing names a column before the
ALTER that adds it". They use only Rust's standard library and are compiled with plain `rustc`,
never through cargo, so they never link the engine (whose test link on Windows can hit the linker's
LNK1318 limit, BUG-174) and the whole set runs in seconds.

What every existing lint guards, how `just lints` runs them, CI and the git hooks are in
[checks-and-lints.md](../contributor/checks-and-lints.md). This guide is the step-by-step for writing
a new one.

**Checked against the code 2026-12-11.**

## The model to open beside this guide

**`tests/fling_lint.rs`, commit `58298c0da` (2026-12-01)**: 72 lines, a whole lint and a ratchet. A
ratchet is a count that may only go down: the pages' bare vertical `ScrollArea`s (lists a finger's
flick cannot keep scrolling on a phone) are counted, and the count may not rise. For a lint that
forbids a pattern outright, with a self-test of its own scanner, open `tests/sim_random_lint.rs`
(commit `a70f69793`, 2026-11-20, BUG-333) beside it.

## Step 0. Is a lint the right tool?

- **A lint checks the shape of the code**: every X goes through Y, nothing names Z, a list in one
  file matches a list in another. It cannot run the code.
- **When the rule is about behaviour, write a test that runs it** (a lib test, `just test-lib`). The
  header of `tests/schema_alter_order_lint.rs` is a worked argument for choosing a scan there.
- **A lint that needs the crate's own types is a lib test**, because a lint links nothing.
  `tests/federation_two_relays.rs` is the one file in `tests/` that is a cargo integration test
  instead, and `scripts/test-discovery.json` excludes it from `just lints` for that reason.
- **A rule about the website** is a node test in `scripts/tests/*.test.js` (found the same way by
  `just rig-tests`), not a Rust lint.
- **Extend an existing lint before writing a new one.** Read the table in
  [checks-and-lints.md](../contributor/checks-and-lints.md) first.

## Step 1. The file and its header

Create `tests/<name>_lint.rs` (the `_lint` suffix is the convention, not a requirement). The header
comment is the lint's documentation, and the failure message points readers at it. The model's
header says, in order:

1. **the rule and why**, with the incident or the operator's words ("standard on every long list");
2. **how new code complies** ("HOW A NEW PAGE GETS IT: by building its list as
   `widgets::fling::vertical(..)`");
3. **exactly what it counts or scans** ("Counted per file under src/gui/pages (test files left
   out)");
4. **the red run** ("Seen red 2026-12-01 with Settings' list put back on a bare ScrollArea: ...",
   step 7);
5. **how to run it alone**
   (`CARGO_MANIFEST_DIR=<repo> rustc --test --edition 2021 tests/fling_lint.rs`).

Then the code, standard library only:

```rust
use std::fs;
use std::path::{Path, PathBuf};

/// How many bare vertical ScrollAreas the pages still have. Only goes down.
const MOST: usize = 86;

#[test]
fn page_lists_scroll_with_the_fling() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    // walk src/gui/pages, count per file, collect "file: n" lines, assert
}
```

**The repo root is `env!("CARGO_MANIFEST_DIR")` in `tests/`**, which the runner sets to the checkout
at compile time. Code under `src/` and `crates/` must use `env!("HUMANITY_REPO_ROOT")` instead
(`tests/repo_root_lint.rs`), but the files in `tests/` keep `CARGO_MANIFEST_DIR`.

## Step 2. Walk and read the files

- **Recurse with `fs::read_dir`** and keep `.rs` files (the model's `rust_files`). Sort the list, so
  failures print in a stable order.
- **Name files with forward slashes** (`.replace('\\', "/")`): on Windows the paths come back with
  backslashes, and a `contains("src/gui/")` test silently matches nothing.
- **Leave test code out** when the rule is about product code: the model skips files ending
  `tests.rs` or under a `tests/` folder; `sim_random_lint.rs` `code_lines` also skips inline
  `#[cfg(test)] mod x { .. }` blocks, even one in the middle of a file.
- **Leave comments out**, or a comment that names the forbidden thing fails the build: the model
  keeps only what comes before `//` on each line. When string literals matter too, blank them first
  (`det_math_lint.rs` `code_of` blanks string literals, keeping their quotes, before it looks for
  calls).
- **Say how to fix it in the failure message.** The model's names the widget to use and points at
  its own notes: "Build the list with crate::gui::widgets::fling::vertical (see this lint's notes)
  so a finger's flick keeps it scrolling", then lists each file and its count.

## Step 3. Make sure it cannot go quietly blind

A lint that walks the wrong folder, or whose pattern never matches, passes forever. Three guards
the existing lints use:

- **A floor on what was read.** `sim_random_lint`:
  `assert!(files.len() > 50, "found only {} simulation files: the walk is broken", ..)` and a check
  that `food.rs` is among them; `engine_wiring_lint`: the scan must find at least one `impl System`;
  `settings_persistence_lint`: more than 30 bound settings, "the scanner probably broke".
- **A positive control:** a second `#[test]` that runs the scanner on a small made-up source it must
  flag (or must skip). `sim_random_lint`'s `the_lint_leaves_out_the_test_modules_only` feeds a
  string holding a mid-file test module and checks exactly which functions were read;
  `repo_root_lint` and `http_client_lint` run their scanners on a synthetic source first.
- **Fail on what it cannot read, never skip it.** `schema_alter_order_lint`: "Any ALTER the scanner
  cannot read (a table or column built with `format!`) FAILS the test rather than being skipped, so
  the check never goes quietly blind."

## Step 4. Exceptions: an escape comment, or an allowlist that shrinks

Some lines are genuinely right to break a rule. The house ways to allow one:

| Lint | Escape, written on the line | Reason required? |
|---|---|---|
| `theme_token_lint` | `// theme-exempt: <reason>` | by convention |
| `icon_glyph_lint` | `// glyph-exempt: <reason>` (with screenshot evidence) | by convention |
| `emdash_lint` | `// emdash-exempt` | by convention |
| `i18n_lint` | `// i18n-exempt: <why>`; `// hint-exempt: <why>` for a control without a hint | by convention |
| `terminology_lint` | `terminology-exempt` (a quotation, an unrelated use) | by convention |
| `det_math_lint` | `// det-math-exempt: <why>` | **enforced**: the `exempt()` check (`det_math_lint.rs:186`) wants text after the colon |
| `relay_log_privacy_lint` | `log-names-person:` on the line or the line before | by convention |

If your lint has an escape, make the reason compulsory the way `det_math_lint` does, so an escape
without a reason is itself a failure.

**An allowlist** names the known offenders in the lint itself, each with its reason or BUG number:
`LEGACY_OFFENDERS` in `theme_token_lint`, `DEFERRED_SYSTEMS` in `engine_wiring_lint`,
`KNOWN_OFFENDERS` in `settings_used_lint`. The rule for all of them: the list only shrinks, and a
line is never added to turn red into green. `engine_wiring_lint` also fails when an entry is stale
(the system got registered, or no longer exists), so a fixed offender must leave the list.

## Step 5. The ratchet pattern

When a rule cannot be met everywhere today, count the breaches and hold the count. The model does
it with one constant and two asserts:

```rust
assert!(total <= MOST, "bare vertical ScrollAreas in src/gui/pages: {} more than the {MOST} allowed. ...", total - MOST, ..);
assert!(total >= MOST, "bare vertical ScrollAreas in src/gui/pages: {total}, under the {MOST} allowed: lower MOST in tests/fling_lint.rs to {total}");
```

The first fails new breaches. The second fails a win that was not locked in, so a removed breach
cannot be quietly spent on a new one somewhere else. The model shows it working: it was seen red at
"87 allowed" and its `MOST` is 86 today.

Ratchets with many counts keep them in a file instead of a constant: `tests/i18n_literal_budget.txt`
and `tests/hint_budget.txt` (per file, for `i18n_lint`), lowered with `I18N_RATCHET_WRITE=1`. The
full list of ratchets is in [checks-and-lints.md](../contributor/checks-and-lints.md), "The size
ratchets". Raising a budget is an operator decision recorded in the commit message, never a way to
make red go green.

## Step 6. Run it

There is no list of lints to edit. `just lints` runs `node scripts/run-lints.js --all`, which
discovers every `tests/*.rs` except the exclusions in `scripts/test-discovery.json` (each with its
reason). Add the file and it runs.

```bash
node scripts/run-lints.js fling_lint            # one lint (or several names)
node scripts/run-lints.js --all --list          # what --all will run
just lints                                      # all of them, plus the node checks
# By hand, the way the runner does it:
CARGO_MANIFEST_DIR="$(pwd)" rustc --test --edition 2021 -A warnings tests/fling_lint.rs -o t.exe && ./t.exe
```

The runner caches each compiled lint in `target/lint-cache/` under a name made from its source, so
an unchanged lint is not compiled again (`--no-cache` compiles fresh). The lint still reads the
files every run. It runs every lint even after a red one and prints `LINT FAILED: <name>` with the
lint's own output.

**Where else it runs.** GitHub runs every lint on each push and pull request, by the same discovery (since
2026-12-24), so a new one needs nothing added there, and it must work on Linux: join paths with `/` and read
text with line endings made the same. The pre-commit hook runs seven (`scripts/install-git-hooks.js`, about
line 77); adding one there is a choice, made on purpose.

## Step 7. See it fail before you trust it

The project's standing lesson: a check that has never been red has not been shown to work. Before
you commit:

1. Break the rule on purpose in the real code: put one offending line back, or for a ratchet add
   one more breach.
2. Run the lint alone and read the failure: is it the message you meant, naming the right file?
3. Copy that message into the header as a dated line: "Seen red 2026-12-01 with Settings' list put
   back on a bare ScrollArea: "bare vertical ScrollAreas in src/gui/pages: 1 more than the 87
   allowed"".
4. Undo the break, and run it green.

It finds real blind spots. While proving `settings_persistence_lint` red for a new switch on
2026-10-10, its author found that the scan counted config.rs's own tests as the load leg, which
"let a setting with no load leg at all pass" (its `production_code` comment). `sim_random_lint`'s
first cut-off read each file only up to its first test module and "missed crafting/mod.rs's draw,
which sits after a test module" (its header). Both were fixed because the red run did not come out
as expected.

## Step 8. Document it

- A row in the lint table of [checks-and-lints.md](../contributor/checks-and-lints.md), and in its
  ratchet table if it is one.
- When it holds a crate's rule, a line under that crate card's Rules naming the lint
  ([docs/crates/](../crates/README.md)).
- The design doc of whatever it protects, so the next person changing that code knows the lint is
  there.

## Traps, in one place

- **Backslash paths on Windows**: normalise to `/` before matching.
- **A comment that mentions the forbidden thing** fails the build unless comments are dropped.
- **A test module in the middle of a file**: cutting the file at the first `#[cfg(test)]` skips the
  product code after it.
- **A lint that passes on an empty walk**: add the floor and the positive control.
- **An escape or allowlist entry with no reason**: it becomes the way red turns green.
- **A crate import** (`serde`, `regex`): the runner compiles with plain `rustc` and no dependencies,
  so the lint does not compile and `just lints` reports it failed.

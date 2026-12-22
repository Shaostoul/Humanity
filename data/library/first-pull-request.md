# Your first pull request: from a change to a merged contribution

**Who reads this:** anyone with a change ready to contribute. Part 1 is for people outside the project,
working from their own copy on GitHub. Part 2 is for anyone working inside the shared checkout on the
operator's PC (his own sessions and the AI agents they dispatch), where several sessions edit the same
files at once and the rules are stricter. **Checked against the repo 2026-12-11** (`LICENSING.md`,
`CONTRIBUTING.md`, `.github/`, the Justfile's `mine`, `ship` and `_commit` recipes, the `merge-agent`
skill). The CI section and the Rust checks were checked again against `.github/workflows/verify.yml`
on 2026-12-16, and how a bug gets its number on 2026-12-21 (`scripts/bug-numbers.js`).

Before this page: [dev-loop.md](/library#dev-loop) (which checks to run) and
[words-and-docs.md](/library#words-and-docs) (the rules for words and docs).

## Before you start: is it wanted, and does it exist?

- **Search first.** `docs/FEATURES.md` lists every feature with its files, `docs/BUGS.md` every bug
  (fixed ones included), `docs/STATUS.md` what is built and what is planned. They are large: search
  them with `grep`, do not read them whole. If the feature exists, improve it; if the bug is fixed, do
  not fix it again.
- **For anything bigger than a small fix, ask first:** in the project's chat
  ([united-humanity.us/chat](https://united-humanity.us/chat)) or a
  [GitHub issue](https://github.com/Shaostoul/Humanity/issues). Small pull requests are easier to
  review than large ones.
- **The project's spaces have one set of rules:** [../../CODE_OF_CONDUCT.md](https://github.com/Shaostoul/Humanity/blob/main/CODE_OF_CONDUCT.md).

## What your contribution is licensed under

A contribution is accepted under the licence of the folder it lands in
([../../LICENSING.md](https://github.com/Shaostoul/Humanity/blob/main/LICENSING.md)):

| You changed | Licence |
|---|---|
| Code: `src/`, `crates/`, `web/`, `scripts/`, `tests/`, `schemas/`, shaders and the rest | GNU AGPL 3.0 or later |
| Documentation and the Library: `docs/` (except `docs/accord/`), `data/library/`, the top-level Markdown files | CC BY-SA 4.0 |
| Plain data (`data/`) and the project's own media (`assets/`), and the Humanity Accord (`docs/accord/`) | CC0 1.0 (public domain) |

There is no contributor licence agreement and no copyright assignment: you keep the copyright in what
you wrote, and opening a pull request means you agree to the folder's licence. Work given from the app
instead (below) carries the same agreement as one ticked box, word for word in
[../design/contributions.md](https://github.com/Shaostoul/Humanity/blob/main/docs/design/contributions.md). Bring in someone else's
work only when its licence allows it, with its licence file beside it and a line in `LICENSES.md` or
`data/credits.ron`. Never paste text from a source that `data/sources/registry.json` marks `"use":
"facts"`: restate the fact in your own words and cite the source.

## No GitHub account? Give it from the app

Since 2026-12-11 you can give your work from inside HumanityOS, with no GitHub account and no git: on
the **Donate** page, under **Give something you made**, press **Start** and follow the five steps.
Choose a file or a whole folder (or drop either on the window): the app packs a folder for you,
leaving out what the computer makes by itself (such as `target` or `node_modules`) and files that
often hold passwords, and tells you what it left out. Say what it is and what it does, choose the name
to show (your own, another, or none), tick **I agree** to the four promises, and press **Send it**. It
goes to the person who looks after HumanityOS, with no conversation needed first. The file goes
encrypted, with your promise and a fingerprint of the exact file in the same message, signed by your
identity. The people who look after HumanityOS unpack it for review without running any of it, bring it
in, and log it in the app's Settings > Credits, "People who built it", under the name you chose. How
each step works: [../design/contributions.md](https://github.com/Shaostoul/Humanity/blob/main/docs/design/contributions.md).

## Part 1: the GitHub fork and pull request

### 1. Fork, clone, branch

Fork `Shaostoul/Humanity` on GitHub (the Fork button), then:

```bash
git clone https://github.com/<your-name>/Humanity.git
cd Humanity
git remote add upstream https://github.com/Shaostoul/Humanity.git
git checkout -b notes-new-button-hint
```

Setting up the toolchain and the first build: [setup-windows.md](/library#setup-windows) or
[setup-linux.md](/library#setup-linux), then [first-build-and-run.md](/library#first-build-and-run); the whole contributor
path is in [00-START-HERE.md](/library#00-start-here).

### 2. Make the change, and run its checks

Follow [dev-loop.md](/library#dev-loop). The short version:

| You changed | Run before pushing |
|---|---|
| Anything | `just verify-changed`: it prints which checks your change touches (against `origin/main`) and runs them, the rows below included. `just verify` is the whole battery a release runs |
| Rust | at the very least `just check`, `node scripts/warnings-ratchet.js relay` (CI's own relay check, which also builds the crates' tests), `just test-lib <filter>` and `just lints` |
| `data/` | `just validate-data` |
| Website JavaScript or HTML | `just rig-tests`, or the one test file for it |
| Words on screen | `node scripts/i18n-add.js`, then the word checks in [words-and-docs.md](/library#words-and-docs) |
| Docs | `node scripts/check-doc-links.js`; `node scripts/build-library.js` if the doc ships in the in-app Library |
| The renderer, a shader, startup | also `just verify-runtime` (needs a GPU) |

**Never run `cargo fmt`.** The repo is not rustfmt-clean: a whole-crate format rewrites about 240 files,
buries your change, and breaks the theme lint. Match the surrounding style by hand.

### 3. Stage your files by name, and commit with a message file

```bash
git status                                   # what changed, and what is untracked
git add src/gui/pages/notes.rs data/i18n/en.json web/shared/i18n-en.js
```

(The paths here and below are an example: a change to the Notes page and its words.)

A new `.rs`, `.ron` or `.csv` file must be added too: it compiles on your machine and fails CI's fresh
checkout if it is not committed.

Write the message in a file and commit with `-F`:

```text
Notes: give the New button a plain-language hint

The button showed nothing on hover, so a newcomer had to guess. It now
says "Starts a new, empty note." (notes.new_hint), as every control should.
```

```bash
git commit -F msg.txt
```

The first line is a short summary, then a blank line, then **why** you made the change: the message is
the only lasting record of the reason. On Windows PowerShell 5.1, `git commit -m` with anything more
than one plain line can be re-quoted and split, so the commit silently fails; `-F` avoids that on every
shell.

### 4. Push and open the pull request

```bash
git fetch upstream
git rebase upstream/main                     # bring your branch up to date first
git push -u origin notes-new-button-hint
```

Then open the pull request from GitHub's "Compare & pull request" button, or with
`gh pr create`. There is no pull request template in this repository, so say these yourself:

- **What** changed and **why**, in plain words.
- **How you verified it:** the commands you ran and what they printed (for example: "`just verify`
  passed; `just test-lib notes` passed").
- **What you could not verify,** and why ("no GPU here, so `just verify-runtime` was not run"). An
  honest gap is fine; an implied check that never ran is not.
- A screenshot for anything visual (`just snapshot <page>` writes one).
- Which docs you updated (`docs/FEATURES.md` for a new feature, `docs/BUGS.md` for a bug fix,
  `docs/PAGES.md` for a page).
- **Recording a bug fix? Never pick a number for it yourself.** Add your entry at the end of
  `docs/BUGS.md`, headed with the placeholder that the top of that file shows you, and write the same
  placeholder everywhere else the number would go. The merge gives it the next free number, so two
  people's fixes never end up with the same one.

### 5. What CI runs on your pull request

Two GitHub workflows run on every pull request ([checks-and-lints.md](/library#checks-and-lints), "What CI
runs"):

- **Verify**, four jobs: the relay build with its warnings counted (any warning fails), 11 of the
  lints, encoding, doc links, bug numbers (your pull request may carry the placeholder from section
  4; two entries in `docs/BUGS.md` with one number fail it), the Library's freshness and the
  cryptographic conformance checks; the
  native build on Linux with two headless simulation runs; every workspace member's lib tests with the
  native features (since 2026-12-12); and every node test on Linux.
- **Advisories:** known security advisories in the pinned Rust and node packages.

CI does **not** run most of the lints, the lib tests that need a GPU (they stand down without one), or
anything that boots the game. That is why the description should say what you ran locally: the
reviewer runs what you could not.

### 6. What review looks for

The reviewer reads the diff, not just the description. The things that send a pull request back:

- **Scope:** one clear concern; no files outside it; no formatting churn.
- **Tests:** a removed or weakened test needs a stated reason. A new test should have been seen
  failing before the fix made it pass (a check that was never red has not been shown to work).
- **The house rules** (each is in [../../CLAUDE.md](https://github.com/Shaostoul/Humanity/blob/main/CLAUDE.md), "Non-negotiable design rules"):
  - colours and sizes from theme tokens in `data/gui/theme.ron`, never literal colours;
  - anything that can exist more than once is a data file, not a list written in code
    ([../design/infinite-of-x.md](/library#infinite-of-x));
  - every word by key from `data/i18n/en.json`, with a hint on every control;
  - the desktop app first, the website mirroring it, and the two kept in step;
  - a new module touching the GUI, renderer, persistence or save state behind
    `#[cfg(feature = "native")]`, so the server build still compiles;
  - anything a person can configure is reachable inside the app, not only from a terminal (or the gap
    is logged in `docs/design/in-app-ops.md`);
  - no backwards-compatibility shims before v1.0: change a format outright;
  - the simplest design that does the job ("Keep It Stupid Simple").
- **Safety and privacy:** user protection is never traded for speed.
- **Licences:** other people's work arrives with its licence and credit.

## Part 2: working inside the shared checkout

On the operator's PC, two or three Claude sessions often work in `C:\Humanity` at once: the same files
and the same git index, not separate copies. Assume another session has half-finished edits open in
files you are not looking at.

**The rule: stage your own files by name, never the whole tree.**

```bash
just lanes                                         # who is probably in which file (advisory)
just mine src/gui/pages/notes.rs data/i18n/en.json web/shared/i18n-en.js   # stage exactly these
just ship "Notes: give the New button a plain-language hint"
```

- `just mine <paths>` runs `git add -- <paths>`, prints everything staged, and warns when the staged
  set spans three or more lanes (the signature of an accidental sweep).
- `just ship "msg"` refuses when nothing is staged. Otherwise it regenerates the theme CSS, rebuilds
  the bundled `app/web/` copy, stages those generated files by name, commits with `git commit -F`,
  gives any new bug its number (section 4 above) and **pushes to main, which deploys**. A push is not
  a release: since 2026-12-15 `ship` neither bumps the version nor tags it. Only the release skill
  bumps, and only `just tag` makes the tag, after the release build is delivered
  ([docs/ai/release.md](https://github.com/Shaostoul/Humanity/blob/main/docs/ai/release.md)). It is for sessions entitled to push to main. A dispatched
  agent does not ship, commit or bump the version: it stages its own files with `just mine` and hands
  its report back.
- **Never** `git add -A`, `git add .`, `git commit -a`, or `just ship-all` (which stages the whole tree,
  correct only when you are truly alone). On 2026-07-30 a blanket add swept another session's work into
  an unrelated commit three times, losing its author's message each time. The tool guard refuses these
  for AI sessions ([checks-and-lints.md](/library#checks-and-lints), "The tool guard").
- **Never revert, stash or `git checkout --` a file outside your own work.** A red build in a file you
  did not touch is usually another session mid-edit: do other work and check again.
- **A shared file holding your changes and another session's** (`src/lib.rs`, `src/gui/mod.rs` and the
  like) is staged hunk by hunk, and the staged tree is compiled before pushing:
  [../ai/orchestrator.md](https://github.com/Shaostoul/Humanity/blob/main/docs/ai/orchestrator.md), section 8, which also explains why `just ship` itself is
  not hunk-selective for `app/web/`.
- **An already-modified `Cargo.toml`** is someone else's pending version stamp: do not bump again.
- **Never type a tag or version number from memory;** read it back from `Cargo.toml`
  ([../ai/release.md](https://github.com/Shaostoul/Humanity/blob/main/docs/ai/release.md)).
- **Commit messages always go through a file** (`git commit -F`), never `-m`, for the PowerShell reason
  above.
- **Never run `just clean-worktrees`** unless you are the operator or the orchestrating session and
  every dispatched agent is merged or abandoned: it has destroyed agents' unmerged work.

How the orchestrating session reviews and merges an agent's branch: the `merge-agent` skill,
[../../.claude/skills/merge-agent/SKILL.md](https://github.com/Shaostoul/Humanity/blob/main/.claude/skills/merge-agent/SKILL.md).

## Related

- [dev-loop.md](/library#dev-loop): the edit, check and run loop.
- [checks-and-lints.md](/library#checks-and-lints): every check, and what CI runs.
- [words-and-docs.md](/library#words-and-docs): the words and docs rules.
- [../../LICENSING.md](https://github.com/Shaostoul/Humanity/blob/main/LICENSING.md): which licence covers which folder.

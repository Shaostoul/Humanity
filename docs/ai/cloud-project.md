# The HumanityOS cloud project (claude.ai/code)

For a thread of the HumanityOS Claude Project: the cloud workspace on claude.ai/code where a
coordinator hands work to threads, each on its own copy of the GitHub repository. Set up
2026-12-16. CLAUDE.md's START HERE checklist (`just clean-worktrees`, `just brief`) is the local
orchestrator's, on the operator's PC: skip it and start here.

## Scope: everything except code (operator, 2026-12-17)

It began as documentation only. Verbatim (2026-12-16): "I figure that what we can give it a decent
try to see how it compares without it touching code. If all goes well we can expand it to work on
database stuff. We'll save code for this computer session (or whenever I setup the other laptop)
since I can test GPU stuff on them." The same day he widened it to the doc checks and the app's
help ("Allow both"). On 2026-12-17 he widened it again. Verbatim: "Let's extend your permission to
everything other than code."

- **Yours:**
  - All documentation: the Markdown under `docs/`, the README files, and what the doc rules
    regenerate from them (the Library copies in `data/library/`, `docs/user/every-page.md`).
  - The game data and the app's words under `data/`: help topics, how-tos, the glossary, every
    string in `data/i18n/en.json` (added with `node scripts/i18n-add.js`; after a change run
    `node scripts/gen-i18n.js` and commit `web/shared/i18n-en.js` with it), and the data files the
    game and the relay read (CSV, RON, JSON, TOML). Run `just validate-data` after a data edit, or
    say in the pull request that it could not run.
  - Every translation (since 2026-12-25; since 2027-01-01 Grok writes some languages, the table there says which): read [translating.md](translating.md) first.
  - The tracking files: `docs/PRIORITIES.md`, `docs/STATUS.md`, `docs/FEATURES.md`,
    `docs/BUGS.md`, and the journal in `data/coordination/`. The local sessions write these all
    day, so start from the newest `main`, keep each change small, and never renumber.
    <!-- bug-numbers:off (this passage explains the placeholder; scripts/bug-numbers.js leaves it alone) -->
    A new bug never takes a number in a pull request (since 2026-12-20, when parallel sessions took
    570, 571 and 578 two or three times each): write `BUG-NEW` (a second one `BUG-NEW-2`) everywhere
    the number goes, with its entry headed `## BUG-NEW: <what broke>` in `docs/BUGS.md` (the rules
    are at its top). The orchestrator's merge gives it the next free number at that moment
    (`scripts/bug-numbers.js`, one pull request at a time). GitHub's Verify lets a pull request
    carry the placeholder, and fails one whose `docs/BUGS.md` heads two entries with one number.
    <!-- bug-numbers:on -->
  - The doc and help checks under `scripts/` (Node scripts that read docs, the Library or the help
    files, with their tests in `scripts/tests/` and their steps in `.github/workflows/verify.yml`
    and the Justfile's `preflight`), as allowed on 2026-12-16.
- **Not yours: code.** `src/`, `crates/`, the code under `web/` and `app/web/` (HTML, JS, CSS that
  is not generated from data), the Cargo files, `build.rs`, and every script that is not a doc or
  help check (shell, PowerShell, Python, the other Node scripts). The coordinator counted scripts as
  code on 2026-12-17 and told the operator so; until he says otherwise they stay with the local
  orchestrator. When something is wrong because the CODE is wrong, file a GitHub issue and name it
  in the pull request; the local sessions fix code.
- **A data change that the code reads at start or every frame** (a number, an id, a row) can break
  the game in ways a cloud thread cannot see: the thread cannot boot it. Keep such changes to what
  the loaders and `just validate-data` check, and say in the pull request which loader reads the
  file and what was not run.
- **A check you write:** prove it fails on a planted error before it ships, and make it pass on a
  Windows checkout too, where git gives every text file CRLF line ends (compare text with LF: on
  2026-12-16 `gen-every-page.js --check` failed on the PC over line ends alone). When it flags
  something that is not wrong (a code comment's MCP method name tools/list read as a path), fix the check, not
  the code.

## Where the docs work comes from (operator, 2026-12-18)

The local sessions write the code; this project keeps the docs in step with it. Verbatim: "Since
you're focusing on code and the claude duet is focusing on everything else, make sure you inform
the duet to update docs as you develop them." Each code change that lands on main adds an entry
to `docs/ai/docs-to-update.md` in the same commit, naming the docs it left out of date. Take
entries from the top, and delete each one in the pull request that updates its docs. Leave the
docs under its Coming list alone until that code lands.

## What a cloud thread cannot do

It cannot boot the game, take screenshots or page snapshots (they need the operator's GPU), run
the Windows-only checks, reach the servers (`humanity-vps`) or touch the operator's PC and drives.
So a document's claim about how something looks or runs is checked against the code, not by
running it, and the pull request says which claims were checked which way.

## The documentation rules (CLAUDE.md's Router has each one)

- Fixing a document against the code: correct it and add a dated "Checked against the code" line
  (`docs/design/README.md`). Where doc and code disagree, the code is what is true today.
- After editing any document `data/library/catalog.json` lists: `node scripts/build-library.js`,
  commit the regenerated copies with it, and `node scripts/check-library-fresh.js` must pass.
- `node scripts/check-doc-links.js` stays at 0 broken.
- Writing style: em dashes sparingly; quoted text (a licence, a statute, someone's words) exactly
  as written; the account words ("recovery phrase", "no sign-up"); lists alphabetical unless they
  have a natural order.
- Never write an algorithm's name from memory: `docs/reference/cryptography.md` is the table.
- A legal, licensing or patent question gets primary sources and a dated finding
  (`docs/reference/findings/README.md`), never an answer from memory.
- The words people read inside the app live in `data/i18n/en.json`, added with
  `node scripts/i18n-add.js`, never inline (Scope, above).

## How the work lands

Each thread's work goes to GitHub as a pull request against `main`, never a direct push (a push
to `main` deploys). The local orchestrator on the operator's PC reviews and merges it, until the
operator says otherwise. Keep a pull request to one topic and start from the newest `main`: the
local sessions edit documents too. The repository is public, so everything pushed is public.

## The trial

The operator is comparing this project with the local sessions: whether its work is true to the
code, how much review each pull request needs, and the usage each piece of work costs. The data
files came next, on 2026-12-17; the program's code stays on the PC and the Linux laptop, where the
GPU is.

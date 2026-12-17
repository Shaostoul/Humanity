# The HumanityOS cloud project (claude.ai/code)

For a thread of the HumanityOS Claude Project: the cloud workspace on claude.ai/code where a
coordinator hands work to threads, each on its own copy of the GitHub repository. Set up
2026-12-16. CLAUDE.md's START HERE checklist (`just clean-worktrees`, `just brief`) is the local
orchestrator's, on the operator's PC: skip it and start here.

## Scope: documentation, its checks and the app's help (operator, 2026-12-16)

It began as documentation only. Verbatim: "I figure that what we can give it a decent try to see
how it compares without it touching code. If all goes well we can expand it to work on database
stuff. We'll save code for this computer session (or whenever I setup the other laptop) since I
can test GPU stuff on them." The same day, after its first pull requests were reviewed and merged,
he widened it to the checks that keep documents true and to the help people read inside the app.
Verbatim: "Allow both".

- **Yours:**
  - The Markdown documentation under `docs/` (design documents, user and contributor guides,
    reference, research write-ups) and the README files, plus what the doc rules regenerate from
    them: the Library copies in `data/library/` (`node scripts/build-library.js`) and the page list
    in `docs/user/every-page.md` (`node scripts/gen-every-page.js`).
  - Checks on documentation and help: Node scripts under `scripts/` that read docs, the Library or
    the help files (`check-doc-paths.js`, `gen-every-page.js` and the like), their tests in
    `scripts/tests/`, and their steps in `.github/workflows/verify.yml` and the Justfile's
    `preflight`.
  - The help inside the app: help topics (`data/help/topics.json`), the how-tos (`data/how_to/`),
    the glossary's definitions (`data/glossary.json`), and a control's hint in `data/i18n/en.json`
    (a key ending `_hint`) where it is wrong against the code; after an `en.json` change run
    `node scripts/gen-i18n.js` and commit `web/shared/i18n-en.js` with it.
- **Not yours:** the program's code (`src/`, `crates/`, `web/` and `app/web/` code, the Cargo
  files, every script that is not a doc or help check), the game data under `data/` beyond the help
  files above (the "database stuff" comes next, and only when the operator widens this), the words
  of `en.json` other than hints, and the tracking files the local sessions write all day:
  `docs/PRIORITIES.md`, `docs/STATUS.md`, `docs/FEATURES.md`, `docs/BUGS.md` (the orchestrator
  assigns BUG numbers) and the journal in `data/coordination/`. A path in a tracking file that a
  doc check flags may be repointed or marked, nothing more. When a document is wrong because the
  CODE is wrong, say so in your pull request; the local sessions fix code.
- **A check you write:** prove it fails on a planted error before it ships, and make it pass on a
  Windows checkout too, where git gives every text file CRLF line ends (compare text with LF: on
  2026-12-16 `gen-every-page.js --check` failed on the PC over line ends alone). When it flags
  something that is not wrong (a code comment's MCP method name tools/list read as a path), fix the check, not
  the code.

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
  `node scripts/i18n-add.js`, never inline; of those, only the hints are yours (Scope, above).

## How the work lands

Each thread's work goes to GitHub as a pull request against `main`, never a direct push (a push
to `main` deploys). The local orchestrator on the operator's PC reviews and merges it, until the
operator says otherwise. Keep a pull request to one topic and start from the newest `main`: the
local sessions edit documents too. The repository is public, so everything pushed is public.

## The trial

The operator is comparing this project with the local sessions: whether its documents are true
to the code, how much review each pull request needs, and the usage each piece of work costs. If
it goes well, the next scope is the data files; the program's code stays on the PC and the Linux
laptop, where the GPU is.

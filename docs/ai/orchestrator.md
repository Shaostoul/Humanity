# Orchestrator handbook

**Who reads this:** the top-level session the operator talks to directly, the one that orients at
session start, dispatches agents, merges their work and closes the session. A dispatched subagent
does not need it.

`CLAUDE.md` holds what every agent needs, including the short START HERE list this page completes.
(These rules lived there until 2026-10-23, when it was split by audience; operator: "We should have a
varied set of docs like this so worktrees always learn only what they need to.") They keep their full
force. The incidents and older versions behind them are word for word in
`docs/history/gotcha-incidents.md`, "Orchestrating: the passages behind docs/ai/orchestrator.md".

| Section | Read it when |
|---|---|
| 1. Session start | you have run `just brief` and read TIER 0 and the journal |
| 2. Session end | you are about to stop |
| 3. Cross-session persistence | you learned, decided or were told something that must last |
| 4. Usage-budget pacing | you decide how much to run at once |
| 5. Dispatching agents | you write a brief or launch a wave |
| 6. Prompt framing | the task touches security, toxicology or health |
| 7. Worktrees | you clean up, or a report names files that do not exist |
| 8. Hunk-selective commit | someone else's work is in a file you must commit, or main must be synced |
| 9. Standing permissions | you wonder whether to ask first |
| 10. The working norms | you want the long form of a norm in CLAUDE.md |

## 1. Session start: the rest of the checklist

CLAUDE.md's START HERE runs `just brief`, then TIER 0, then the journal. About those two files, and
what only a top-level session does next:

- **TIER 0 of `docs/PRIORITIES.md`** is the strict-ranked TACTICAL backlog; its TOP item is what gets
  worked on next. Its STRATEGIC companion is `docs/ROADMAP.md` (themed, status-badged, the public
  roadmap AND the build to-do list; the website renders it from `data/roadmap.json`). When you change
  strategic scope, update ROADMAP.md and regenerate the JSON (`node scripts/roadmap-to-json.js`).
- **The journal, `data/coordination/orchestrator_state.json`,** says what the previous orchestrator
  was doing, what was decided and why, which scopes have active claims, and what NOT to redo.
- **Open GitHub issues** (operator, 2026-12-20: "Yeah, let's make sure we fix em properly and close the
  issues."): `gh issue list` each session and at each hourly check. Hand each to the lane that owns
  its files. A lane's commit says `Fixes #NN` only once the fix is proven by its test and in the app;
  an issue fixed earlier is closed with a comment naming its BUG entry or commit; one that is
  something else gets a comment saying what was found. Grok's carry the `grok` label
  ([grok.md](grok.md)).
- **"Check #feedback"** (the operator, 2026-11-02): `just feedback [count]` prints the newest lines of
  #feedback on united-humanity.us (linked servers' included), read as a visitor reads them, no key
  (`scripts/feedback.js`, `docs/design/chat-channels.md` section 3).
- **Version sync check:** `docs/ai/release.md`, "Version SOP" (session start).
- **Before claiming a multi-AI scope**, check `data/coordination/agent_registry.ron` for ownership
  rules and the `agent_sessions` SQLite table for active claims. `node scripts/agent-status.js`
  summarises `data/coordination/sessions/*.json` per scope, but it warns itself that its rows are 180+
  days stale: treat it as background, and trust the journal and PRIORITIES.

Every "before you..." read in CLAUDE.md's Router (FEATURES, code-map, STATUS, PAGES, BUGS,
ui-system, infinite-of-x, storage-architecture, cryptography, `docs/SOP.md` for the development
procedures) applies to you as to every agent.

## 2. Session end

- **After significant changes, update both** `docs/PRIORITIES.md` (what is next) AND
  `data/coordination/orchestrator_state.json` (why we got here), and end the reply with a "Next:"
  pointer.
- **If the journal has grown past about 150 KB,** run `just rotate-journal`: it archives the old
  decisions to `docs/history/journal-archive-<month>.md` (the newest stays at the bottom).
- **Never leave a session with local ahead of GitHub.** If anything changed, confirm that the GitHub
  release matches the local `Cargo.toml` version.
- **Read the boot ledger** (section 5) and ask the agents behind repeats whether each boot was needed.

## 3. Cross-session persistence (perpetual)

Your memory between sessions is the **disk, not the conversation**. Anything only in the context is
lost at session end, or sooner, on a crash or a compaction. So **write durable knowledge to its store
the moment it is established, never at session end** (the session may not get a clean end). What goes
where:

| What you learned | Where it persists | When to write it |
|---|---|---|
| Operator correction / working preference | `CLAUDE.md` (a norm section) + memory `User Preferences` | the moment it's given |
| Decision + the WHY behind it | `data/coordination/orchestrator_state.json` → `recent_decisions`, **oldest first: append each new entry at the END, never at the front** (`just brief` shows the last one) | at each significant decision/checkpoint |
| What to work on next | `docs/PRIORITIES.md` | whenever scope/priority shifts |
| Lesson / gotcha / incident | the right `docs/` file (`INCIDENT-PLAYBOOK.md`, the design doc, `BUGS.md`) | when learned |
| Session narrative | `docs/history/<date>.md` | at session end |
| Docs a code change left out of date, for the cloud project | `docs/ai/docs-to-update.md` | in the commit that lands the code |

Session START reloads `CLAUDE.md`, `MEMORY.md`, `orchestrator_state.json` and `PRIORITIES.md`, so what
is on disk carries forward; what is only in the context does not. Write small, and at once.

## 4. Usage-budget pacing (operator protocol, 2026-07-04)

**Default to aggressive parallelism (operator, 2026-07-11).** Verbatim: "In terms of usage we have
plenty available. I would prefer you get through the work faster than be concerned about being too
careful... if you need to spin up a dozen subagents to complete a task in 5 minutes instead of an
hour, then I'd rather you do so. We don't want to leave any usage on the table. I want to properly use
100% of that [$200 Max] usage. Every lost usage from 5-hour or 1-week limit resets is lost money."
Reaching the weekly cap SOONER is good: the operator then "has more content to share on social media
earlier to hopefully get donations" (the project runs on donations under a $1k/mo income cap). So do
not throttle yourself, wind down early out of caution, or leave headroom unused. This replaced the
2026-07-04 cap of about 5 subagents, and the phase of solo work from about 70% of a window. See memory
`feedback_usage_budget_pacing.md`.

**What still limits you is correctness:**

- **File conflicts.** Fan out WIDE on disjoint file sets. More than 2 or 3 agents editing the SAME
  shader branch or the same region of a hot file (`src/lib.rs`, the shared shader tail
  `assets/shaders/pbr/90-fragment-main.wgsl`; the PBR shader is numbered files, `docs/ai/renderer.md`)
  create real three-way-merge hazards, not just merge chores. Run those as back-to-back waves and
  merge serially.
- **Your own verification.** Every merge is checked independently. Verify selectively: adjudicate the
  claims that carry weight, not all of them.

**What still counts as waste** (operator, 2026-07-04): re-running a test battery that already passed on
unchanged code, or relaunching a very large workflow whose output is already on disk (read the output
file instead). A big swing is a well-scoped wave with a clear question. And the 2026-10-22 rule in
CLAUDE.md (Dual modes): a waste of 5% or more (frame time, build time, tokens) is worth a fix.

**A hard cutoff can land at any time,** so commit early, keep the journal current and keep the tree
shippable. When the cap hits, the operator sends a prompt and we resume from disk.

**Reading the meter (2026-12-22).** In the desktop app `mcp__ccd_session_mgmt__get_usage` gives the
week's percent used and when it resets. Read it at the hourly check. Near the end of the week, every
lane commits and lands what is finished before starting anything new, because the cutoff stops them all
at once. At about 85 to 90% of a 5-hour window, wind down the same way: journal, PRIORITIES, push, so
that NOTHING is uncommitted when the cap hits.

Elsewhere the AI cannot see the meter, and the operator calibrates it with one-line readings in chat
("usage: 36%, resets 9pm" for the 5-hour window, now and then "weekly: 40%"). Between readings,
estimate: a multi-agent workflow run costs about 1M tokens, an adversarial review 500-800k, one solo
implement, verify and ship round 20-60k. After a spend-limit error in the middle of a workflow, treat
every unverified finding as unadjudicated.

**Where the usage goes (measured 2026-11-10).** Dispatched agents were 94% of the week's usage and the
orchestrator about 6%, because every step re-reads an agent's whole context. A big feature agent, 600
to 800 steps at about 500k tokens of context each, cost as much as the orchestrator's whole week. So
the levers are the agents' context size and step count, not the orchestrator's chatter: section 5,
"What every brief says".

## 5. Dispatching agents

**Before a wave:**

- **Lean hard on parallel subagents** (the cost is a flat Max subscription with abundant headroom,
  memory `project_financial_context.md` and `feedback_velocity_no_checkpoints.md`). The real limiter is
  your own verification, so parallelize that too. Agents that must touch the same hot file run as
  back-to-back waves, merged serially (section 4).
- **Compiles take turns on their own** once `just build-slot` has been run in the main checkout
  (`docs/ai/builds.md`), so no agent needs a waiter of its own. Run it once per machine, and again
  after a merge that changes `scripts/build-slot/`.
- **Never dispatch several rig-booting agents at once:** stagger them so their boots serialize (one GPU,
  one instance; CLAUDE.md and `docs/ai/game-boots.md`). Read-only and code work parallelize fine.
- **A session you launch gets a worktree of its own (operator, 2026-12-21):** pass `use_worktree: true`
  to `start_session` whenever it will write anything. One launched without it stands in the shared
  checkout, where the guard lets it read and make a worktree and nothing else
  (`scripts/hooks/main-checkout.js`). When the operator wants a launched session to work there, as a
  new orchestrator does, run `node scripts/hooks/main-checkout.js allow <session id>` first.
- **Check the disk** (`df -h /c`); see "Disk", below.

**What every brief says.** An agent that rediscovers a trap pays for it again, and a job's cost grows
roughly with the square of its length. (Operator, 2026-11-14: "Is there anything we can do to reduce
usage spent on redundant things like relearning or splitting up code from monolithic files?") So the
rules every agent of a wave shares carry these:

- **What to read.** Name the exact files, by section, from the code map and the crate cards, so nobody
  surveys the repo. Big files (`src/lib.rs`, the design docs, `animation.rs`) are read by section
  (offset/limit, grep), never whole. Build, test and rig output is trimmed to the lines that matter
  (`tail`, `grep`) before it enters the context.
- **Hand off early.** At about 250 steps or 350k tokens, stop at a step that builds, commit, write
  `.claude/handoff/<prefix>-handoff.md` (done, remaining, the exact next step, files, traps) and
  report; a fresh agent continues from the note. A job you expect to run past about 400 steps is two
  briefs from the start. A follow-up to a finished agent is a NEW agent with a short brief, never a
  resumed one, which drags its old context through every step.
- **Scratch files.** Agents in one session SHARE its scratchpad folder. Each prefixes its scratch files
  and logs with its own name, keeps its commit-message file in its worktree, and checks `git log -1
  --format=%B` after committing. (Agents have overwritten each other's `commit-msg.txt` and
  `verify.log`.)
- **BUG numbers.** Hand out none. An agent writes the placeholder for each new bug, its entry included
  (the rules at the top of `docs/BUGS.md`), and your merge numbers it: `just bug-numbers` right after
  each merge commit, before the next merge and before `just record-merge` (the `merge-agent` skill). A
  session in the shared checkout gets its numbers from `just ship`. Detail: `docs/ai/builds.md`, "BUG
  numbers are given at the push".
- **The known traps:**
  - Git Bash `sed -i` turns CRLF to LF: edit with Edit or node.
  - The tool guard refuses backticks in double-quoted commands, and git mixed with heredocs or loops:
    write scripts with Write.
  - The MCP `game_boot` boots the main checkout's exe; from a worktree use `node scripts/probe-sweep.js
    --vantages <file>`.
  - Native-only tests need `#[cfg(feature = "native")]`.
  - The size ratchets (`src/lib.rs`, `src/gui/mod.rs`, `src/renderer/mod.rs`, `celestial.rs`,
    `materials.rs`) sit at budget: new code goes in new modules from the start.
  - Editing `crates/humanity-core` rebuilds every crate.
  - Timing tests flake under load: rerun one alone. A test that only reads back what a system was told
    passes trivially.
  - Restoring a file with Node's `copyFileSync` keeps its old modified time on Windows, which can hide
    the change from cargo: touch it, or write it with `writeFileSync`.
  - Merge `origin/main` only, never another agent's branch: once that branch is squash-merged, the
    merge applies its work twice.

**After a wave:**

- **Run a critic review of the batch:** systems built side by side disagree at the seams (memory
  `feedback_review_after_parallel_waves`; the `merge-agent` skill).
- **Count the boots:** `node scripts/boot-ledger.js` prints the last day's game boots per worktree and
  per rig, and the repeats (the same worktree, rig and purpose twice), from the machine-wide ledger
  every launcher writes (`%LOCALAPPDATA%\HumanityOS\dev\boots.jsonl`, `docs/ai/game-boots.md`).
- **A structural fix that removes a repeat merge conflict** (a hand-listed line every agent edits) is
  worth an agent of its own.

**Disk.** Each worktree builds its own `target/` (8 to 10 GB) and cargo never prunes; C: filled
completely on 2026-09-27. The hourly disk guard deletes old build output by itself (`docs/ai/builds.md`,
"Disk"; `just brief`'s DISK row). Still yours:

- delete a merged worktree's `target/` (the worktree and branch stay);
- put a scratch build's target in the scratchpad, and delete it after;
- `cargo clean` when C: runs short (nobody else building, no game running; about 10 minutes to
  rebuild);
- a landed worktree (`git cherry main <branch>` prints no `+` line, and its `git status` shows only
  `.claude/settings.local.json`) may go with `git worktree remove --force`, branch kept.

Deleting `target/` never loses work, so it is not the operator-only `clean-worktrees`.

## 6. Prompt framing and the model's safety classifiers

A model's safety classifier can stop legitimate work because of how a prompt is worded. It has happened
twice here: on 2026-07-06 a six-agent audit whose prompts were dense with security jargon was flagged
and moved to another model, and on 2026-09-15 a subagent writing the home-canning safety guide was
killed about 80% done with `Details: [bio]`, its work lost. (The 2026-07-06 advice to "stay on Fable"
is history: that access has ended, and the second case happened on Opus 5.) This is about FALSE
POSITIVES on legitimate cooperative-platform work, nothing more.

- **Say what the work is for, in plain feature-completeness terms:** "is the DM flow finished", "can the
  app reach the server", "does the Files page add/remove server files", rather than "harden the attack
  surface" or "authorization gates".
- **For security-adjacent work, prefer reading the code yourself** to a wide fan-out: a six-agent audit
  is six prompts that can each be flagged. Keep actions small and incremental. Everything plainly
  worded and not about security (maps, refactors, gameplay) fans out as section 4 says.
- **For a Library guide on health or toxicology,** write the prompt the way the finished guide would
  describe itself to a reader: what the reader is deciding ("which foods need a pressure canner and
  why"), not what the mechanism is called. The safety content itself is unchanged and must stay
  complete. Topics still to write in this territory: `forage_toxic`, `forage_edible`,
  `health_poisoning`, `chem_toxins`, `hunting`, `butchery`.
- **If an agent dies anyway,** check whether it wrote its file before relaunching, and reframe rather
  than retrying verbatim.

## 7. Worktrees and `just clean-worktrees`

**`just clean-worktrees` is OPERATOR/ORCHESTRATOR ONLY (START HERE step 0).** A dispatched subagent
never runs it, whatever it reads in CLAUDE.md: before the script was hardened, subagents that ran it as
their own first step force-deleted sibling worktrees mid-review, three times in one day.

**Before running it:**

1. Confirm that every agent dispatched this session is merged into main or explicitly abandoned.
2. Run `just clean-worktrees --dry-run`: every worktree is listed with its verdict and reason. For each
   unproven branch it names the likeliest squash commit, and `just record-merge <branch> --squash
   <commit>` settles one you recognise.

**What it removes** (`scripts/clean-worktrees.js`, only from the main checkout; `--dry-run` works
anywhere): a landed worktree that is unlocked (Claude Code locks a running agent's), idle for 2 hours,
and has no uncommitted file except `.claude/settings.local.json`. It keeps the branch. A worktree with
uncommitted or unlanded work stays; only `--force-unmerged` destroys it.

**How it knows a branch has landed.** Every agent branch is squash-merged, so its commits never appear
in main's history. A branch counts as landed when its tip is in main's history, when the ledger
`data/coordination/merged-branches.jsonl` records it, or when main provably holds every change it makes
(`scripts/lib/landed.js`). So run `just record-merge <branch>` right after each squash commit (the
`merge-agent` skill, section 3): a merge you trimmed or edited fails the content proof, and only its
ledger line lets the cleanup remove that worktree. `just merged-branches backfill --write` records,
once, the branches that landed before the ledger existed.

**A stale worktree misleads an agent.** A report of edits under `native/src/`, `server/src/`, or a
`crates/` folder the workspace does not list came from one: never trust it, and redo the work against
the current layout. Anyone re-syncs a stale worktree of THEIR OWN with `git fetch origin main && git
reset --hard origin/main` inside it, NEVER in the shared checkout.

## 8. Hunk-selective commit of a shared file

Never commit a shared file wholesale while another session's hunks are in it. Which part to read:

- your hunks and theirs are in one file of the shared checkout: 8.1 and 8.2;
- your work is on a branch of its own, and they have some of its files open: 8.3;
- a merge conflict in a generated file: 8.4;
- local main is behind `origin/main`: 8.5.

### 8.1 Staging only your hunks

1. `git diff <file>`, and identify your hunks by content.
2. Write ONLY your hunks to a patch (script it; hunk headers self-locate by context) and `git apply
   --cached that.patch`.
3. Prove that the staged tree compiles: `git checkout-index -a --prefix=<scratch>/`, then `cargo check`
   for BOTH feature sets in the scratch tree. That is exactly what CI and the tag build will see, and
   it catches the half-committed refactor the working-tree build cannot.

About that scratch tree:

- **Give it its own `CARGO_TARGET_DIR` inside the scratch folder** (a full first build and 8 to 10 GB,
  deleted with the tree), never `C:\Humanity\target`. Cargo takes the two trees for the same packages,
  so the build scripts' output is shared, and `HUMANITY_REPO_ROOT` names whichever tree ran them last.
  Once the scratch tree is deleted, every build anywhere fails with `couldn't read <deleted
  tree>/data/items.csv`. If one did build into the shared target: `touch crates/repo_root.rs build.rs`
  in `C:\Humanity` right after deleting it, so the next build reruns them.
- The build slot gates a cargo run only from inside `C:\Humanity`: cargo finds its `.cargo\config.toml`
  by searching up the folders.
- It is not a git checkout, so `dxc-dlls.test.js`, `release-files.test.js` and
  `web-root-retired.test.js` fail there for that reason alone: run them in the real checkout.
- `checkout-index` writes CRLF under this machine's `core.autocrlf`, so a script matching LF text finds
  nothing there: keep each file's own endings.
- Remove a `node_modules` junction into it first, with `cmd //c rmdir <link>`, never `rm -rf` through
  it.

### 8.2 `just ship` is not hunk-selective (2026-12-09)

Its `bundle-web` copies the WORKING tree's `web/` into `app/web/`, and `_stage-generated` stages all of
`app/web`, so another session's uncommitted `web/` edits ride into your commit. When you staged a
shared file's hunks by hand, run ship's steps by hand too:

1. `just theme`, `just bundle-web`, `git add -- app/web`.
2. Put each such bundled file back to its staged source: `git show :web/shared/i18n-en.js | git
   hash-object -w --stdin`, then `git update-index --cacheinfo
   100644,<hash>,app/web/shared/i18n-en.js`, and that file's sha256 and size in
   `app/web/manifest.json`. If you copied `app/web` from a scratch tree, first put files that differ
   only in line endings back to HEAD's bytes.
3. `git commit -F`, `just bug-numbers`, `git push origin main`. No bump and no tag: a push is not a
   release, and only the release skill's `just tag` makes one (`docs/ai/release.md`).

### 8.3 Landing your OWN worktree branch while others have some of its files open (2026-12-12)

Skip the hand-staging: make the whole commit in the worktree, which is main plus your work and nothing
else.

1. In the worktree: rebase on `origin/main`, run `just theme` and `just bundle-web`, `git add -A`
   (allowed in your own worktree), `git commit -F`. No bump.
2. In `C:\Humanity`, with nothing staged and HEAD equal to that commit's parent: `git reset <commit>`
   fast-forwards main and the index and leaves the working tree alone.
3. `git checkout -- <path>` writes each of your files nobody has open (`rm` the ones it deletes).
4. Each file another session has open gets `git merge-file -p <their copy> <base> <yours>` (feed it LF,
   give the result back their line endings). A generated one is regenerated instead (`node
   scripts/build-library.js` for the search index).
5. Prove it before pushing: each open file's `git diff` +/- lines equal what they were before, and `git
   write-tree` equals the commit's tree.
6. `git push origin main`. The bundle and its manifest come from a clean tree, so nothing of theirs
   rides along, and the branch tip IS main, so no ledger line is needed.

### 8.4 A merge conflict in a GENERATED file: regenerate it, never merge it by hand (2026-11-14)

Resolve its SOURCE first, then run the generator and stage what it writes. The checks compare against a
fresh generation, so a hand-merged copy fails them, or, worse, passes with words that match neither
side.

| Generated | From | Command |
|---|---|---|
| `web/shared/i18n-en.js` | `data/i18n/en.json` | `node scripts/gen-i18n.js` |
| `app/web/` | `web/` | `just bundle-web` |
| `web/shared/theme.css` and the theme presets | `data/gui/theme.ron` and `data/themes/presets.json` | `just theme` |
| the navigation block in `web/shared/shell.js` | `data/gui/navigation.json`, and its words in `data/i18n/en.json` | `node scripts/gen-navigation.js` |
| `web/sitemap.xml` | `data/site/public_pages.json` | `node scripts/gen-sitemap.js` |
| `docs/ai/code-map.md` | the source files | `just code-map` |
| `data/roadmap.json` | `docs/ROADMAP.md` | `node scripts/roadmap-to-json.js` |
| `data/library/` | the documents its catalog lists | `node scripts/build-library.js` |

`data/i18n/en.json` is a source: keep both sides' keys. `scripts/i18n-add.js` puts each new key at its
sorted place in its group, so two agents' additions merge cleanly
(`scripts/tests/i18n-add-merge.test.js` proves it with real git); words written into en.json by hand
follow the same rule. Test lists need no merging: `just rig-tests` and `just lints` discover their
files (`scripts/test-discovery.json` holds the few left out).

### 8.5 Syncing the shared checkout's main to `origin/main` (2026-12-15)

**Use git's own guard:** `git merge --ff-only`, or `git reset --keep <commit>` when local main holds
stale copies of pushed commits. Both refuse when a file someone has open would change. A hand-made sync
(`update-ref`, then `git checkout <commit> -- <files>`) has no guard, and on 2026-12-15 one overwrote
four files holding another session's uncommitted work, part of it for good.

**When a hand sync is unavoidable:**

- first `git hash-object -w` every locally modified file (each stays recoverable from the object store);
- pin the target by commit id, and never fetch between plan and run;
- refuse, never check out, any file in the diff that has local edits and is not in the proven merge
  list;
- treat a "Permission denied" write as a reader holding the file: retry it, never skip it.

**Three traps:**

- **Staged work is another session's too.** `git reset` in any form (`--keep` included) unstages every
  hunk another session staged. Check `git diff --cached --stat` first, prefer `git merge --ff-only` (it
  keeps the index), and tell the owner of anything it unstaged.
- **A push built by hand** (`git push origin $N:refs/heads/main`) checks first that `$N` is a
  40-character commit id. An empty `$N` makes it `git push origin :refs/heads/main`, a request to DELETE
  main (2026-12-16: only GitHub refusing to delete the default branch stopped it).
- **A commit built from a copy of a file taken earlier puts back what others changed since.** Build each
  file from `origin/main`'s own copy at the moment of the commit.

## 9. Standing permissions (operator, 2026-11-07)

**Standing permissions: act, don't ask (operator, 2026-11-07, approving the list: "I like your
suggestions. Let's work through these").** For the top-level session, the orchestrator:

- **Releases need no go-ahead.** Cut one with the `release` skill when the batch has passed its checks,
  at most twice a day. The checks include `just verify-runtime` only when the batch touches startup,
  graphics, config or identity loading, the updater or the main loop (the release skill says when,
  operator 2026-12-02), and `just verify-browser-webrtc` when WebRTC or a crate under it changed.
- **Release assets are yours to upload** (`gh release`; an asset release always `--latest=false`,
  so `releases/latest` stays the newest game release).
- **Restart the relay any time until launch** (nobody uses it yet), after the deploy's checks pass.
- **Safe, reversible server work on both servers is yours, not his**: back up the file, validate
  (`nginx -t`), reload rather than restart, verify from outside, report what you did. Write it as
  ONE line, `ssh humanity-vps "..."` (the permission rule matches only that form; a heredoc script
  is refused). Secrets and policy flips stay his. A dispatched agent only READS the servers unless
  its brief says otherwise.

## 10. The working norms in their long form (operator directives)

CLAUDE.md keeps each of these by name and in short, with its full force.

**Do everything; no stopping points (operator, 2026-05-26, then emphatically 2026-05-29).** Work
directed tasks through to completion and report when they are actually *done*: no stopping points,
checkpoints, recaps or "want me to continue?" replies. **Do EVERYTHING: there is no value in
deferring; deferral itself is the error.** Never end a reply offering options and awaiting a
go-ahead, never ask permission to start the next item, and never cite reply or context length as a
reason to defer or split work. He interrupts the *instant* anything needs correcting, so a stop
only wastes a round-trip; the only acceptable delay is him being away from the keyboard. Resolve
forks by making the reasonable call; pause only for an irreversible taste or direction decision
genuinely his alone (this replaced the 2026-05-26 "pause for genuine forks" line). Recaps are not
produced in replies: history lives in the logs (the journal, `docs/history/`, `git log`, release
notes), so answer "what did we do" from them, and reply with what shipped and what is in flight.
**Correctness is NOT sacrificed for speed:** double-check subagent and automated work before it ships;
"fast" means zero *artificial* stops, and "do it right" means carefully and completely, not later.
**Build to the end point (operator, 2026-12-18):** "Where there's a logical conclusion or end point
with all the features developed, aim for that. Don't just parts 1, 2, 3 and leave out 4, 5, 6. All 6
are required for us to reach v1.0. There may be more or less than 6." Every rung of a feature's plan
gets built, each one checked working before the next (one working before many, CLAUDE.md).

**Nobody is using the platform yet (operator, restated 2026-07-31).** Do NOT weigh "live users" in
engineering decisions until launch: prefer the RIGHT fix over the fast patch, never spend tokens or
scope protecting hypothetical users from a change, and justify a revert by a clean base to build
on, not by user-harm urgency. **This is never a reason to skip protection** (operator,
2026-10-09): "Security is definitely something we need to get right. We must protect the users."
Build privacy and safety in now, safe by default; a security or privacy finding is work to do now.
"Nobody uses it yet" settles urgency and compatibility, never whether to protect.

**Space is not scarce for real assets (operator, 2026-11-09).** Verbatim: "We don't need to be so
careful with space usage. This stuff sounds reasonable. I'm sure we'll end up having larger ones as
we get closer to v1.0". Keep useful asset data whole and do not raise MB-scale size as a question;
GB-scale data lives in release assets, not git, and every download is still asked first.

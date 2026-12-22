# Orchestrator handbook

**Who reads this:** the top-level session the operator talks to directly, the one that orients at
session start, dispatches agents, merges their work and closes the session. A dispatched subagent
does not need it.

These rules lived in `CLAUDE.md` until 2026-10-23, when that file was split by audience so the
file every agent loads on every call stays short (operator: "We should have a varied set of docs
like this so worktrees always learn only what they need to."). Their wording is unchanged, and
they keep their full force. `CLAUDE.md` still holds what every agent needs, including the short
START HERE list this page completes.

## 1. Session start: the rest of the checklist

CLAUDE.md's START HERE runs `just brief`, then TIER 0, then the journal. The full text of those
steps, and the ones that only a top-level session does:

- **READ the top of TIER 0 in `docs/PRIORITIES.md`**: strict-ranked TACTICAL backlog; its TOP item is what gets worked on next (the file is over 100 KB: read TIER 0, search the rest). New convention as of v0.283.x. Its STRATEGIC companion is **`docs/ROADMAP.md`** (themed, status-badged, the public roadmap AND the build to-do list; the website renders it from `data/roadmap.json` via `scripts/roadmap-to-json.js`). When you change strategic scope, update ROADMAP.md + regenerate the JSON.
- **READ `data/coordination/orchestrator_state.json`**: running session journal. Tells you what the previous orchestrator was doing, what decisions were made, what scopes have active claims, what NOT to redo.
- **Run `node scripts/agent-status.js`**: per-scope coordinator-friendly summary aggregating `data/coordination/sessions/*.json`.
  *Note (2026-10-23):* the script now warns that its scope-audit rows are 180+ days stale and says
  to trust the journal and PRIORITIES instead. Until a scope audit refreshes them, treat its output
  as background, not as live claims.
- **Version sync check:** `docs/ai/release.md`, "Version SOP" (session start).
- **"Check #feedback" (the operator, 2026-11-02):** `just feedback [count]` prints the newest lines of #feedback on united-humanity.us (linked servers' included), read as a visitor reads them, no key (`scripts/feedback.js`, `docs/design/chat-channels.md` section 3).
- **Open GitHub issues (operator, 2026-12-20: "Yeah, let's make sure we fix em properly and close the issues."):** `gh issue list` each session and at each hourly check. Hand each to the lane that owns its files. A lane's commit says `Fixes #NN` only once the fix is proven by its test and in the app; an issue fixed earlier is closed with a comment naming its BUG entry or commit; one that is something else gets a comment saying what was found. Grok's carry the `grok` label ([grok.md](grok.md)).
- **Before claiming a multi-AI scope**, check `data/coordination/agent_registry.ron` for ownership rules and the `agent_sessions` SQLite table for active claims.
- If agents report editing files under `native/src/`, `server/src/`, or `crates/`, those paths don't exist anymore. Run `just clean-worktrees` and redo against the real `src/` tree.
  *Superseded in part:* "Run `just clean-worktrees`" in that step applies to the operator or an
  orchestrator only, after the check in section 7; everyone else re-syncs their own worktree.

Every "before you..." read in CLAUDE.md's Router (FEATURES, code-map, STATUS, PAGES, BUGS,
ui-system, infinite-of-x, storage-architecture, cryptography, `docs/SOP.md` for the development
procedures) applies to you as to every agent.

## 2. Session end

- **Before ending the session** with significant changes: update `docs/PRIORITIES.md` (what's next) AND `data/coordination/orchestrator_state.json` (why we got here). End the reply with a "Next:" pointer (the session-end convention adopted in v0.283.x). If the journal has grown large (run `just brief`; or it's > ~150 KB), run `just rotate-journal` to archive old decisions to `docs/history/journal-archive-<month>.md` (keeps newest at the bottom).

**Session end: Verify sync**
- If any changes were made, confirm GitHub release matches local `Cargo.toml` version
- Never leave a session with local ahead of GitHub

## 3. Cross-session persistence (perpetual)

Your memory between sessions is the **disk, not the conversation**. Anything only "internalized" in-context is lost at session end, or sooner, on a crash or context compaction. So **persist durable knowledge to its store the moment it's established, not deferred to session end** (the session may not get a clean end). What goes where:

| What you learned | Where it persists | When to write it |
|---|---|---|
| Operator correction / working preference | `CLAUDE.md` (a norm section) + memory `User Preferences` | the moment it's given |
| Decision + the WHY behind it | `data/coordination/orchestrator_state.json` → `recent_decisions`, **oldest first: append each new entry at the END, never at the front** (`just brief` shows the last one; 100 entries put at the front made it show a week-old decision, repaired 2026-11-16) | at each significant decision/checkpoint |
| What to work on next | `docs/PRIORITIES.md` | whenever scope/priority shifts |
| Lesson / gotcha / incident | the right `docs/` file (`INCIDENT-PLAYBOOK.md`, the design doc, `BUGS.md`) | when learned |
| Session narrative | `docs/history/<date>.md` | at session end |
| Docs a code change left out of date, for the cloud project | `docs/ai/docs-to-update.md` | in the commit that lands the code |

Session START already reloads `CLAUDE.md`, `MEMORY.md`, `orchestrator_state.json`, and `PRIORITIES.md` (see the START HERE checklist), so what's on disk carries forward; what's only in-context does not. Write small + immediately; never let a durable learning live only in the current conversation.

## 4. Usage-budget pacing (operator protocol, 2026-07-04)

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

## 5. Dispatching agents

- **Lean hard on parallel subagents** (cost is a flat Max subscription with abundant headroom, see memory `project_financial_context.md` + `feedback_velocity_no_checkpoints.md`); the real limiter is your own verification, so parallelize that too. Fan out wide on DISJOINT file sets; agents that must touch the same hot file (`src/lib.rs`, the shared shader tail `assets/shaders/pbr/90-fragment-main.wgsl`) run as back-to-back waves, merged serially (section 4).
- **Compiles take turns for memory on their own** once `just build-slot` has been run in the main checkout (`docs/ai/builds.md`): a wave of compiling agents queues instead of paging the PC, so no agent needs a waiter of its own. Run it once per machine, and again after a merge that changes `scripts/build-slot/`.
- **A session you launch gets a worktree of its own (operator, 2026-12-21):** pass `use_worktree: true` to `start_session` whenever it will write anything. One launched without it stands in the shared checkout, where the guard lets it read and make a worktree and nothing else (`scripts/hooks/main-checkout.js`). When the operator wants a launched session to work there, as a new orchestrator does, run `node scripts/hooks/main-checkout.js allow <session id>` first.
- **Never dispatch several rig-booting agents at once**: stagger them so their boots serialize (one GPU, one instance; CLAUDE.md and `docs/ai/game-boots.md`). Read-only and code work parallelize fine.
- **Count the boots (2026-11-14):** `node scripts/boot-ledger.js` prints the last day's game boots per worktree and per rig, and the repeats (the same worktree, rig and purpose twice), from the machine-wide ledger every launcher writes (`%LOCALAPPDATA%\HumanityOS\dev\boots.jsonl`, `docs/ai/game-boots.md`); read it at session end and ask the agents behind repeats whether each boot was needed.
- **After a parallel wave merges, run a critic review of the batch**: systems built side by side disagree at the seams (memory `feedback_review_after_parallel_waves`; the `merge-agent` skill).
- **Hand out no BUG numbers (2026-12-20).** On 2026-12-20, with each session taking "the next free number" when it started and the rest handed out by message, BUG-570 was claimed twice, 571 three times and 578 twice. Now a dispatched agent writes the placeholder for each new bug (the rules at the top of `docs/BUGS.md`), its entry included, and commits that on its branch; your merge numbers it: `just bug-numbers` right after each merge commit, before the next merge and before `just record-merge` (the `merge-agent` skill). Say so in every brief that may record a bug. A session in the shared checkout gets its numbers from `just ship`. Detail: `docs/ai/builds.md`, "BUG numbers are given at the push".
- **Cut the relearning (2026-11-14, the operator: "Is there anything we can do to reduce usage spent on redundant things like relearning or splitting up code from monolithic files?").** Every step re-reads an agent's whole context, so a job's cost grows roughly with the square of its length, and every agent that rediscovers a trap pays for it again. So every brief's shared rules carry: (a) **hand off early**: at about 250 steps or 350k tokens, stop at a step that builds, commit, write `.claude/handoff/<prefix>-handoff.md` (done, remaining, the exact next step, files, traps) and report, and a fresh agent continues from the note; (b) **the known traps** that cost earlier agents many steps: Git Bash `sed -i` turns CRLF to LF (edit with Edit or node); the tool guard refuses backticks in double-quoted commands and git mixed with heredocs or loops (write scripts with Write); the MCP `game_boot` boots the main checkout's exe (from a worktree use `node scripts/probe-sweep.js --vantages <file>`); native-only tests need `#[cfg(feature = "native")]`; the size ratchets (`src/lib.rs`, `src/gui/mod.rs`, `src/renderer/mod.rs`, `celestial.rs`, `materials.rs` sit at budget: new code goes in new modules from the start); editing `crates/humanity-core` rebuilds every crate; timing tests flake under load (rerun alone); a test reading what a system was told passes trivially; read BUG numbers at merge time; merge `origin/main` only, never another agent's branch (a branch later squash-merged makes the merge apply its work twice, 2026-11-14). (c) Briefs name the exact files to read by section, from the code map and the crate cards, so agents do not survey the repo. Structural fixes that remove repeat merge conflicts (a hand-listed test line in the Justfile, one central doc-comment site list) are worth an agent of their own.
- **Agents in one session SHARE its scratchpad folder: tell every agent, in its brief, to prefix its scratch files with its own name and keep its commit-message file in its worktree** (2026-10-30: two of six agents in a wave wrote an unprefixed `commit-msg.txt` there, one commit briefly carried the other agent's message, and a `serve-web.js` was overwritten). After committing, an agent checks `git log -1 --format=%B`. Logs too: on 2026-12-04 a sibling's verify wrote the same `verify.log` and showed another agent a false fingerprint failure, so a brief names every scratch log with the agent's prefix. And restoring a file with Node's `copyFileSync` keeps its old modified time on Windows, which can hide the change from cargo: touch it, or write it with `writeFileSync`.
- **Disk before a wave, and cleanup after:**
  - **Build caches fill C: (it filled on 2026-09-27; the main `target/` reached 1.13 TB on 2026-09-29).** Each worktree builds its own `target/` (8 to 10 GB) and cargo never prunes. The hourly, silent "HumanityOS Dev Disk Guard" (`scripts/pc-disk-guard.js`, `just install-disk-guard`; last run in `just brief`'s DISK row) deletes old builds of our crates in every target folder (per unit, beyond the newest six and untouched for 12 h, in cargo 1.100's `build/<package>/<hash>/` folders and the old `deps/`), beside cargo 1.100's layout the whole old one untouched for 7 days (`deps/`, `build/<name>-<hash>/`, `.fingerprint/`, dependencies' files too, which cargo 1.100 never reads; BUG-582), worktree targets idle 48 h by their own files, incremental caches untouched for 12 h at 75% full and the whole main `target/` at 85%: build output only, every step beside running builds, but never a folder a build is using (its cargo lock held, or a running program naming it; `docs/ai/builds.md`, "Disk"). Until 2026-12-20 it pruned nothing (it read only `deps/`, and the other steps waited for no build anywhere), and C: went from 55% to 84% in two days. Still yours: delete a merged worktree's `target/` (worktree and branch stay); put scratch builds' target in the scratchpad and delete it after; check `df -h /c` before a wave of worktree agents; `cargo clean` when C: runs short (nobody else building, no game running; ~10 min to rebuild). A landed worktree (`git cherry main <branch>` prints no `+` line, and its `git status` shows only `.claude/settings.local.json`) may go with `git worktree remove --force`, branch kept. Deleting `target/` never loses work, so it is not the operator-only `clean-worktrees`.

## 6. Prompt framing and the model's safety classifiers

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

## 7. Worktrees and `just clean-worktrees`

- Run `just clean-worktrees` to kill stale AI context before it corrupts new work. **OPERATOR/ORCHESTRATOR ONLY: a dispatched subagent must NEVER run this.** The script (2026-07-01 hardened, `scripts/clean-worktrees.js` since 2026-11-20) refuses to touch a worktree with uncommitted changes or unlanded commits, but a subagent told to "read CLAUDE.md first" (a routine review-agent instruction) used to read this step literally and run it as its own first action, force-deleting sibling worktrees mid-review; it happened 3 times in one day before the script was hardened. If you are a subagent reading CLAUDE.md as background context for a specific delegated task, skip this step entirely; it is not part of your task.

- **`just clean-worktrees` is OPERATOR/ORCHESTRATOR ONLY (START HERE step 0): a dispatched subagent never runs it.** Stale worktrees cause context rot: an agent reporting edits under `native/src/`, `server/src/` or `crates/` (gone since v0.90.0) found one, so never trust agent reports blindly. Since 2026-07-01 the script skips a worktree with uncommitted or unmerged work (only `--force-unmerged` destroys it); before that it destroyed agents' unmerged work three times in one day, commits and branches included. Before running it, confirm every agent dispatched this session is merged into main or explicitly abandoned. Re-sync a stale worktree of YOUR OWN with `git fetch origin main && git reset --hard origin/main` inside it, NEVER in the shared checkout. This SUPERSEDES START HERE step 15's "Run `just clean-worktrees`" for anyone but the operator or an orchestrator, and the older advice to run it regularly and hard-reset your current worktree.

- **Squash merges and the ledger (2026-11-20).** Every agent branch is squash-merged, so its commits never appear in main's history; on 2026-11-16 the old script therefore called 209 of 211 landed worktrees "unmerged" and kept them. The cleanup now counts a branch as landed when its tip is in main's history, when the ledger `data/coordination/merged-branches.jsonl` records it (written by `just record-merge <branch>` right after each squash commit: the `merge-agent` skill, section 3), or when main provably holds every change it makes (a three-way merge into main's tip, or into the squash commit itself, adds nothing; where you resolved the squash by hand, that commit has every line the branch added and none it removed: `scripts/lib/landed.js`). It removes a landed worktree only when it is also unlocked (Claude Code locks a running agent's worktree), idle for 2 hours, and has no uncommitted file except `.claude/settings.local.json`; it keeps the branch. It refuses to remove anything unless run from the main checkout, so a dispatched agent inside its worktree cannot run it (`--dry-run` works anywhere). Run `just clean-worktrees --dry-run` first: every worktree is listed with its verdict and reason. `just merged-branches backfill --write` records, once, the branches that landed before the ledger existed, so later runs skip the slow content proof. A merge you trimmed or edited fails the content proof: only its `record-merge` line lets the cleanup remove that worktree. For each unproven branch the dry run names the likeliest squash commit (the one touching most of its files), so `just record-merge <branch> --squash <commit>` settles one you recognise.

## 8. Hunk-selective commit of a shared file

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

**A merge conflict in a GENERATED file is resolved by regenerating it, never by
hand (2026-11-14).** Resolve its SOURCE first, then run the generator and stage
what it writes; the checks compare against a fresh generation, so a hand-merged
copy fails them (or, worse, passes with words that match neither side). The
common ones: `web/shared/i18n-en.js` (from `data/i18n/en.json`: `node
scripts/gen-i18n.js`), `app/web/` (`just bundle-web`), `web/shared/theme.css` and
the theme presets (`just theme`), the navigation block in `web/shared/shell.js`
(`node scripts/gen-navigation.js`), `web/sitemap.xml` (`node
scripts/gen-sitemap.js`), `docs/ai/code-map.md` (`just code-map`),
`data/roadmap.json` (`node scripts/roadmap-to-json.js`), `data/library/` (`node
scripts/build-library.js`). `data/i18n/en.json` is a source: keep both sides'
keys. Since 2026-11-14 `scripts/i18n-add.js` puts each new key at its sorted
place in its group instead of at the end, so two agents' additions to one group
land on different lines and merge cleanly (`scripts/tests/i18n-add-merge.test.js`
proves it with real git); words written into en.json by hand should follow the
same rule. Test lists need no merging at all: `just rig-tests` and `just lints`
discover their files (`scripts/test-discovery.json` holds the few left out).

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

## 9. Standing permissions (operator, 2026-11-07)

(Moved here from CLAUDE.md on 2026-12-12, word for word, when the operator had it trimmed: "Yes, trim it". CLAUDE.md keeps the rule's name and a short form.)

**Standing permissions: act, don't ask (operator, 2026-11-07, approving the list: "I like your
suggestions. Let's work through these").** For the top-level session, the orchestrator:
- **Releases need no go-ahead.** Cut one with the `release` skill when the batch has passed its checks (`just verify-runtime` only
  when it touches startup, graphics, config or identity loading, the updater or the main loop: the
  release skill says when, operator 2026-12-02) (and `just verify-browser-webrtc` when WebRTC or a crate under it changed), at
  most twice a day.
- **Release assets are yours to upload** (`gh release`; an asset release always `--latest=false`,
  so `releases/latest` stays the newest game release).
- **Restart the relay any time until launch** (nobody uses it yet), after the deploy's checks pass.
- **Safe, reversible server work on both servers is yours, not his**: back up the file, validate
  (`nginx -t`), reload rather than restart, verify from outside, report what you did. Write it as
  ONE line, `ssh humanity-vps "..."` (the permission rule matches only that form; a heredoc script
  is refused). Secrets and policy flips stay his. A dispatched agent only READS the servers unless
  its brief says otherwise.

## 10. The working norms in their long form (operator directives)

(Moved here from CLAUDE.md on 2026-12-18, word for word, when it was trimmed again; operator: "Maybe it'll save tokens and reading time?" CLAUDE.md keeps the rule's name and a short form, with its full force.)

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
notes), so answer "what did we do" from them, and reply with what shipped and what is in flight. **Correctness is NOT
sacrificed for speed:** double-check subagent and automated work before it ships; "fast" means zero
*artificial* stops, and "do it right" means carefully and completely, not later. **Build to the
end point (operator, 2026-12-18):** "Where there's a logical conclusion or end point with all the
features developed, aim for that. Don't just parts 1, 2, 3 and leave out 4, 5, 6. All 6 are
required for us to reach v1.0. There may be more or less than 6." Every rung of a feature's plan
gets built, each one checked working before the next (one working before many, below).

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

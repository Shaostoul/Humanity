---
name: merge-agent
description: Review, verify and merge one finished agent's worktree branch into main in the shared HumanityOS checkout, keeping its rationale, then push. Use when an agent hands back its report.
---

# Merge an agent's work

An agent's report is a claim, not evidence. Its mistakes arrive in the same confident tone as its
findings. Verify the load-bearing parts yourself before anything lands on main.

## 1. See what is really there

```bash
WT=C:/Humanity/.claude/worktrees/agent-<id>; B=worktree-agent-<id>
git -C $WT log --oneline main..HEAD          # its commits
git -C $WT status --short                    # uncommitted work? have the agent commit it, never lose it
git diff --stat main...$B
cat $WT/.claude/handoff/*.md 2>/dev/null     # its own notes, if it wrote any
```

## 2. Review the diff (read it; do not skim the report instead)

- Removed or weakened tests: `git diff main...$B | grep -nE '^-\s*(#\[test\]|assert|it\(|test\()'`.
  Every one needs a reason in the report.
- Commits made with `--no-verify`, `cargo fmt` churn (200+ files), files outside its scope, other
  agents' work swept in.
- Rules: no hardcoded colours (theme tokens), no list literals of domain objects (data files),
  native and web kept in step, `#[cfg(feature = "native")]` on GUI or renderer modules, no new
  em dashes in docs, every persisted-format change has an old-shape test (migration-guard).
- Did it actually see its new tests fail first (red) before they passed? Ask if the report does
  not say.

## 3. Merge, keeping the rationale

In `C:\Humanity` on main (never in another agent's worktree):

```bash
git merge --squash $B                        # stages exactly the branch's changes
git commit -F <msg-file>                     # the agent's why, condensed; Co-Authored-By line last
just bug-numbers                             # the branch's new bugs get their numbers, now
just record-merge $B                         # the ledger line: $B landed as this commit
```

<!-- bug-numbers:off (explains the placeholder; scripts/bug-numbers.js leaves it alone) -->
`just bug-numbers` (2026-12-20): an agent never picks a BUG number. It writes `BUG-NEW` (then
`BUG-NEW-2`) for each new bug, its `## BUG-NEW:` entry in `docs/BUGS.md` included, and your merge
gives it the next free number from main as fetched now, in this commit's files and message,
printing `BUG-NEW -> BUG-582` (keep the agent's message as it was: the script rewrites it). Run it
after EACH merge commit, before merging the next branch: two branches that each wrote `BUG-NEW`
mean two bugs, and the script refuses to number two merged changes in one run. A branch that took
a number by hand and found main took it meanwhile is moved too, on its own lines only. Run it
before `just record-merge`, so the ledger names the numbered commit; that line then says "partial",
because the numbers differ from the branch's placeholders: expected, and harmless.
<!-- bug-numbers:on -->

`just record-merge` is what lets `just clean-worktrees` remove the worktree later: a squash merge
leaves none of the branch's commits in main's history, so without the ledger line the cleanup
can only try to prove the landing by content, and a merge you edited or trimmed fails that proof
and keeps the worktree forever. It appends to `data/coordination/merged-branches.jsonl` and says
"partial" when the commit does not hold every change of the branch (fine when you left a part
out on purpose; otherwise pass `--squash <commit>`). Stage the ledger with the next commit you
make (`just mine data/coordination/merged-branches.jsonl`).

A conflict with another session's uncommitted edits: stop and look, never stash or overwrite
their files. A shared file holding both: the hunk-selective recipe in
`docs/ai/orchestrator.md`, section 8.

## 4. Verify on main, only what the change touches

- `just verify-changed` (operator, 2026-12-20): it prints what the merge touches against
  `origin/main` and runs it: the relay's warnings ratchet when Rust or a manifest changed (CI's relay check, the crates' tests included; the app's own count is GitHub's, on Windows, after the push),
  `just lints` and the doc checks, the lib tests of the changed members and every member depending
  on them, and validate-data, rig-tests, the KATs or the Library check when their files changed.
  In the shared checkout its list includes other sessions' uncommitted files too, as cargo does.
- Relay changes: also `just verify-relay`.
- A doc the Library ships (docs/admin, docs/accord and more) needs `node
  scripts/build-library.js` and its regenerated `data/library/` files committed with it; CI's Verify
  failed on exactly this after two merges on 2026-12-06.
- `Cargo.lock` changed: `node scripts/gen-third-party-notices.js` (after `cargo fetch`) and commit
  `THIRD-PARTY-NOTICES.txt`.
- Renderer, shader, pipeline or startup changes: `just verify-runtime` now, or note it for the
  release batch if the change cannot reach the screen yet.
- Never re-run a battery that already passed on the same tree.

## 5. Push and tidy

```bash
git push origin main                         # after step 3's just bug-numbers; refused (main moved)?
                                             # bring it onto main, just bug-numbers again, then push
rm -rf $WT/target                            # frees 8-10 GB; worktree and branch stay
```

The worktree itself goes at the next `just clean-worktrees` (orchestrator, once every agent of
the session is merged or abandoned; `--dry-run` first shows each verdict and its reason).

Record it: FEATURES.md for a new feature, BUGS.md for a fix, PRIORITIES.md if scope moved, a
`recent_decisions` entry for a significant choice. In the merge commit itself, add an entry to
`docs/ai/docs-to-update.md` for the docs the change left out of date (the agent's report should
name them): the cloud project updates them (operator, 2026-12-18). Releases are batched (the
`release` skill). After a wave of parallel agents has merged, run a critic over the batch: systems
built side by side disagree at the seams.

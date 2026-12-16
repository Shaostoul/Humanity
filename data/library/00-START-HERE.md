# 00-START-HERE

**Checked against the code 2026-12-11:** added the ordered path (setup, first build, the loop, the
checks, words, the first pull request) as the place to begin; corrected the crate count (nine member
crates under `crates/` besides the root, not the first five), the plan's size (15 crates in
`scripts/crate-layers.json`, not ten) and "single-crate" in step 3 below.

If this is your first day in this repo, start here.

## 1) What this project is

HumanityOS is a Rust workspace that compiles into one program: the root package at `src/` and nine
member crates under `crates/` (the root `Cargo.toml`, `[workspace] members`, on 2026-12-11), plus a
plain HTML/JS web frontend (`web/`) that mirrors it. The crates were cut out of `src/` in the crate
split (`docs/design/crate-split.md`): the first two on 2026-11-01, three more on 2026-11-02, and
the music, animation, AI-protocol and direct-message crates since. A tenth crate, the optional AI
engine (`crates/humanity-ai-engine/`), is a separate program with a workspace of its own. Feature
flags (`native`, `relay`, `wasm`) decide what's included. It is both a real-world learning and
coordination platform and an educational game; the two share the same underlying survival,
production and skill systems rather than being separate products.

> **Not a multi-crate module system.** Earlier drafts of this contributor doc set
> (this file, `01-VISION.md`, `03-MODULE-MAP.md`) described an aspirational
> multi-crate architecture (`module-firearms`, `module-water-systems`, etc., each its
> own crate with dependency-isolation rules). That was never built and, per the
> operator (2026-06-30), was not the direction then. (The split into crates by layer,
> decided 2026-10-30, `docs/design/crate-split.md`, is a different thing: it cuts along the
> dependency layers to make builds faster, not into per-feature modules.) Feature domains
> (farming, crafting, combat, electrical, ...) live as modules INSIDE `crates/humanity-systems/src/`
> and `src/relay/storage/`, not as separate crates. If you see a doc, comment, or AI
> agent still framing this as multi-crate, that description is stale.

The whole picture, one page: [02-ARCHITECTURE.md](/library#02-architecture).

## 2) The path, in order

To get from nothing to a merged change, follow these in order. Each says what you should see at
every step and what to do when it goes wrong.

1. [setup-windows.md](/library#setup-windows) or [setup-linux.md](/library#setup-linux): the tools, the code
   and the one-time setup (macOS: a note at the end of the Linux guide). On Linux one line does all
   of it: [../user/install-linux.md](/library#install-linux), Part 6, answering 2.
2. [first-build-and-run.md](/library#first-build-and-run): the first build, running the app in a sandbox,
   its log, and a local server and website.
3. [dev-loop.md](/library#dev-loop): which check to run for which change.
4. [checks-and-lints.md](/library#checks-and-lints): what each check guards, and how to read a failure.
5. [words-and-docs.md](/library#words-and-docs): the rules for every word a person reads, and for docs.
6. [first-pull-request.md](/library#first-pull-request): from a change to a merged contribution.

Adding something specific (a page, data, a shader, a model, a sound): the walkthroughs in
[../dev/](https://github.com/Shaostoul/Humanity/blob/main/docs/dev/README.md). Changing the game's data without code:
[../user/creating/modding-basics.md](/library#modding-basics).

## 3) Ground rules

- Keep modules small and composable inside their crate; the crate boundaries are the ones
  `scripts/crate-layers.json` lists (15 on 2026-12-11: nine member crates, the AI engine, and five
  planned crates whose code is still in `src/`), not one per feature.
- Prefer plain Markdown docs and readable Rust over clever abstractions.
- Every folder should be understandable in a basic editor (Notepad++, terminal,
  Obsidian).
- Avoid hidden magic and undocumented side effects.
- No backwards-compatibility shims right now, nobody uses this yet (operator
  directive, 2026-06-30, see CLAUDE.md's Working norm section). Change formats
  outright instead of preserving old ones.

## 4) Fast orientation (10 minutes)

1. Read `../../CLAUDE.md`, the rules every session and agent works under: architecture, the
   canonical cryptography table, the non-negotiable design rules, the known gotchas.
2. Search `../PRIORITIES.md`, the strict-ranked backlog: the top of TIER 0 is what's being worked
   on next. It is over 100 KB, so read TIER 0 and search the rest.
3. Read `02-ARCHITECTURE.md` for the workspace, its crates and how a frame runs, in more depth.
4. Read `../ai/05-AI-ONBOARDING.md` if you are a coding agent.

## 5) Where to work first

- Product/intent questions: `docs/`
- Rust module boundaries and responsibilities inside `src/` and `crates/`:
  `docs/contributor/02-ARCHITECTURE.md`, and each crate's card in `docs/crates/`
- Feature/content planning: `docs/contributor/03-MODULE-MAP.md`

## 6) Safe first task

Pick one:

- Improve wording in one docs file for clarity.
- Fix a broken doc link (`node scripts/check-doc-links.js` finds them).
- Pick a small item from `docs/PRIORITIES.md` and scope it down further.

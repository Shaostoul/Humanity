# humanity-base

## What it is for

The base service, `HumanityOS --background` ([base-service.md](../design/base-service.md)): the program
that stays running in the tray, light, with tools opened from it, while the game (`--play`, Project
Universe) is a second program started from it. Today (rung 0, 2026-12-15) it holds the local pipe's
server (`base/pipe_server.rs`), the tool windows (`base/tool_window.rs`: Chat alone on the pages-only
GPU), the short commands that reach it (`base/cli.rs`: `--open`, `--close`, `--base-stop`,
`--base-check`) and its start (`base/mod.rs`). It is a crate of its own, and a sibling of the game
rather than under it, because from rung 1 it is the only code that loads the person's key: the
game's crates may not use it, so nothing running inside the game can reach the key.

## At a glance (generated)

<!-- generated: crate-cards.js; `just code-map` and `just brief` rewrite this block from scripts/crate-layers.json and the code, so never edit it by hand -->
- **Owns** (from `scripts/crate-layers.json`; paths under `src/`), by the gate each compiles under:
  - `all(feature = "native", not(target_os = "android"))`: `base/`
- **Size:** 1,315 lines in 5 files, 123 of them in 1 test files.
- **Gates inside its files** (`#[cfg]` attributes in non-test code, by the feature they name): none.
- **May use** (the plan): core, protocol, net, gui, dm; through those, also ship, terrain, systems, relay, renderer, music, ai-protocol. **Uses today** (references in non-test code): gui 14, net 6, protocol 6, core 2, renderer 2.
- **May be used by** (the plan): app. **Used today by:** app 1.
- **Wrong-way references:** 0 in code; 0 in test code. `node scripts/check-crate-layers.js` fails on any that appears.
- **Its lib tests:** 5 tests, and this runs exactly them, checked against every test's name:

```
just test-lib --crate humanity-engine base::
```

**Interface: the items other crates reference, most first** (non-test code; a `use a::{x, y}` group counts once, as `a`; an item is a path up to its first capitalised name):

| Item | References | From |
|---|---:|---|
| `base` | 1 | app 1 |

All 1 items shown.
<!-- end generated -->

## Rules

- Nothing under the game reaches it: `humanity-engine` (and every crate it uses) may not reference
  `crate::base`; `node scripts/check-crate-layers.js` fails on one (base-service.md, section 8, code
  homes). It may not reach lib.rs either (a lib.rs root item belongs to `humanity-engine`): it sets
  up its logs through `log_files::init(BASE_LOGS)`, not lib.rs.
- It writes no settings at rung 0: `config::hold_settings_saves` at its start, so the app's own
  config.json stays the app's until rung 1 settles who saves what (base-service.md, rung 0).
- The pipe is this person's and this data folder's alone: the name or socket hashes both, the Windows
  pipe's security allows only this account and refuses remote clients, each end checks the other
  process is this account's and this same program, and the Linux and macOS socket lives in a `0700`
  folder this account owns (base-service.md, section 2, the pipe; rule 3).
- The pipe check signs a domain-separated hash of both sides' nonces (`Signing::PipeCheck`,
  `hum/base-pipe-check/v1`), so it can never be turned into a chat, request or object signature
  (docs/reference/cryptography.md).
- It never takes focus unless the asking program says so (`Show::Focus`); a rig's windows open hidden
  (CLAUDE.md, the operator's machine).

## How to test it

- `just test-lib --crate humanity-engine base::` (the conversation, the pipe check, and both halves
  of the real pipe in one process); `just test-lib local_pipe` (the address, "no base service").
- `HumanityOS --base-selftest`: the same pipe steps from the binary, no window, no GPU; Verify's
  Linux job runs it on every push.
- `node scripts/measure-footprint.js --base` (`just measure-footprint --base`): boots `--background`
  in the rig sandbox with a throwaway identity and measures it with no window, with the Chat window,
  and after it closed, plus `--base-check`'s signed round trips.

## Open work

- Rung 1 (base-service.md, section 8): the tray icon, one base service per person, the unlock rules
  and the Settings section, the messages duty, and the game started as `--play` without the key.
- The Linux and macOS peer check (`SO_PEERCRED`, `getpeereid`) beside the folder's permissions: rung 1
  (`src/net/local_pipe.rs`).
- It is not a real crate yet: cutting it waits on `humanity-gui` and `humanity-net` being cut
  ([crate-split.md](../design/crate-split.md)).

## Requests from other crates

This crate's mailbox. A session working in another crate that needs something here (an item made
`pub`, a function moved down, a behaviour changed) adds one line; the session that does the work
deletes it in the same commit, so the commit keeps the record. One line per request, in this form
(`node scripts/crate-cards.js --check` holds it):

`- 2026-11-02, from humanity-gui (the Garden page session): what is needed. Why: the reason.`

None yet.

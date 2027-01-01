# humanity-base

## What it is for

The base service, `HumanityOS --background` ([base-service.md](../design/base-service.md)): the program
that stays running in the tray, light, with tools opened from it, while the game (`--play`, Project
Universe) is a second program started from it. Today (rung 0, and rung 1 piece 1a, 2026-12-15) it
holds the local pipe's server (`base/pipe_server.rs`), the tool windows (`base/tool_window.rs`: Chat
alone on the pages-only GPU), the short commands that reach it (`base/cli.rs`: the plain launch's
`play`, `--open`, `--close`, `--unlock`, `--lock`, `--base-stop`, `--base-check`) and its start
(`base/mod.rs`), which since piece 1a starts the game (`spawn_game`, `HumanityOS --play`) and keeps a
line to it, since piece 1b writes config.json (`base/settings.rs`), since piece 1c holds the
unlocked identity and locks it (`base/unlock.rs`), and since piece 1d keeps the person's servers
connected while no game runs (`base/links.rs`) and shows their notices (`base/notices.rs`). It is a
crate of its own, and a sibling of the game
rather than under it, because from rung 1 it is the only code that loads the person's key: the
game's crates may not use it, so nothing running inside the game can reach the key.

## At a glance (generated)

<!-- generated: crate-cards.js; `just code-map` and `just brief` rewrite this block from scripts/crate-layers.json and the code, so never edit it by hand -->
- **Owns** (from `scripts/crate-layers.json`; paths under `src/`), by the gate each compiles under:
  - `all(feature = "native", not(target_os = "android"))`: `base/`
- **Size:** 4,022 lines in 10 files, 281 of them in 1 test files.
- **Gates inside its files** (`#[cfg]` attributes in non-test code, by the feature they name): none.
- **May use** (the plan): core, first, protocol, net, gui, dm; through those, also ship, terrain, systems, relay, renderer, art, music, ai-protocol. **Uses today** (references in non-test code): gui 88, core 22, net 12, protocol 7, first 6, renderer 2.
- **May be used by** (the plan): app, big-part. **Used today by:** gui 1.
- **Wrong-way references:** 0 in code; 0 in test code. `node scripts/check-crate-layers.js` fails on any that appears.
- **Its lib tests:** 17 tests, and this runs exactly them, checked against every test's name:

```
just test-lib --crate humanity-engine base::
```

**Interface: the items other crates reference, most first** (non-test code; a `use a::{x, y}` group counts once, as `a`; an item is a path up to its first capitalised name):

| Item | References | From |
|---|---:|---|
| `base::unlock::form` | 1 | gui 1 |

All 1 items shown.
<!-- end generated -->

## Rules

- Nothing under the game reaches it: `humanity-engine` (and every crate it uses) may not reference
  `crate::base`; `node scripts/check-crate-layers.js` fails on one (base-service.md, section 8, code
  homes). It may not reach lib.rs either (a lib.rs root item belongs to `humanity-engine`): it sets
  up its logs through `log_files::init(BASE_LOGS)`, not lib.rs.
- It is the one writer of config.json while it runs (piece 1b, `settings.rs`): one thread applies
  each change, a merge patch, to the file as it is on disk, in order, then passes it on to the game
  (its line) and to every other tool window. Its own tool windows hand theirs over in-process
  (`settings::InProcess`); the game sends its own over the pipe (`ToBase::Settings`, this same
  program only). The only file outside `src/config.rs` allowed to apply a change to config.json
  (`tests/settings_persistence_lint.rs`, `BASE_WRITER`). The protected setup's own file stays the
  game's to write (a gap rung 2 closes); a tool window loads it, never writes it.
- The pipe is this person's and this data folder's alone: the name or socket hashes both, the Windows
  pipe's security allows only this account and refuses remote clients, each end checks the other
  process is this account's and this same program, and the Linux and macOS socket lives in a `0700`
  folder this account owns (base-service.md, section 2, the pipe; rule 3).
- It holds the one unlocked copy of the identity (piece 1c, `unlock.rs` `Held`), opened only the way
  the person chose (the app's own start-up rules, `AppConfig::open_identity`); its tool windows take
  copies of it (`AppConfig::apply_held`), never open the key store themselves, and a lock drops every
  copy so the key's memory is wiped. A PIN or passphrase is typed only into its own unlock window,
  never sent over the pipe.
- The pipe check signs a domain-separated hash of both sides' nonces (`Signing::PipeCheck`,
  `hum/base-pipe-check/v1`), so it can never be turned into a chat, request or object signature
  (docs/reference/cryptography.md).
- Only one program on the computer keeps the person's server connections (piece 1d): both would
  write the same per-server message stores, so the base service lets its connections go before it
  starts a game (or when a game it did not start asks for the game's line) and opens them again,
  from config.json, once that game's process has ended. Its page state for them is lent to the Chat
  window for each event and frame (one owner); a window drawing its own state never dials. They run
  only while the identity is unlocked and Stay connected is on or a Chat window is open
  (`links_wanted`), woken by what arrives and by their own timers, never on a tick. A base service a
  script started (`launch_show()` is not Focus) shows no notice, plays no sound and takes no clicks:
  it logs each notice instead.
- It never takes focus unless the asking program says so (`Show::Focus`); a rig's windows open hidden
  (CLAUDE.md, the operator's machine). The game it starts gets the launch's choice in
  `HUMANITY_LAUNCH_SHOW`, never `HUMANITY_TAKE_FOCUS` (removed from the game's environment).
- Who may ask what (`not_allowed`, piece 1a): any of this person's programs may ask Play, Stop, Ping,
  Open, Close, Unlock and Lock; only this same program may ask for a signature (`SignCheck`), hold the game's
  line (`GameEvents`) or write the settings (`Settings`), and the line only for the game it
  started, checked by process id. Another
  version gets `OtherVersion` and one request of the stable subset (`humanity_protocol::pipe`).
- It runs below normal priority (Windows, `mod priority`); the game it starts gets the launch's own
  priority class, not the base service's.

## How to test it

- `just test-lib --crate humanity-engine base::` (the conversation, the pipe check, and both halves
  of the real pipe in one process); `just test-lib local_pipe` (the address, "no base service").
- `HumanityOS --base-selftest`: the same pipe steps from the binary, no window, no GPU; Verify's
  Linux job runs it on every push.
- `node scripts/measure-footprint.js --base` (`just measure-footprint --base`): boots `--background`
  in the rig sandbox with a throwaway identity and measures it with no window, with the Chat window,
  and after it closed, plus `--base-check`'s signed round trips.
- `node scripts/measure-footprint.js --launch`: piece 1a's proof in the rig sandbox. A plain launch
  ends, leaving one base service and one game connected back to it; the game's setting change is
  written by the base service, keeping a key a whole-file write would drop (piece 1b); a second
  launch starts no second game; `--lock` wipes the key, `--unlock` opens it again, and a one-minute
  lock-after time chosen in the game locks it by itself (piece 1c); closing the game ends the base
  service started for it.
- `node scripts/measure-footprint.js --connections`: piece 1d's proof. A throwaway relay on loopback,
  Stay connected on: the base service signs in by itself, logs a notice for a scripted second
  person's mention and for its contact request (a sealed direct message), lets its connections go
  when a plain launch starts the game (saying how many times they ran), and connects again once the
  game has ended. `just test-lib --crate humanity-engine base:: ws_client put_pacer` covers the rule,
  the settings change, the wake and the pace.
- `just test-lib settings_patch` (the store's half: what a save sends, taking a change) and
  `just test-lib base::settings` (the writer: in order, on the file as it is, passed on);
  `just test-lib base::unlock` (a lock leaves no copy of the key, the form asked, the lock-after time).

## Open work

- Rung 1 (base-service.md, section 8), pieces 1e to 1g: the tray and Settings (with the tray's Unlock
  and Lock), the game without the key (until then the game holds a key of its own, outside the base
  service's lock, and keeps its own connections), calls and the proof. Until 1g a call that rings
  while no game runs makes no notice.
- A click on a notice reaches whichever program registered the notice activator last: while a base
  service and a game both run, the game's (until piece 1f, when the game holds no connections).
- A game that reaches the base service but is not the one it started (`--play` beside a running
  base service) sends its settings to it but has no line, so it does not take the others' changes.
- The peer check on macOS and the BSDs (`getpeereid` gives the account, not the process, so
  "same program" cannot be told there and is assumed); Linux checks both (`SO_PEERCRED` and
  `/proc/<pid>/exe`). Below-normal priority on Linux and macOS (`mod priority` lowers only on Windows).
- It is not a real crate yet: cutting it waits on `humanity-gui` and `humanity-net` being cut
  ([crate-split.md](../design/crate-split.md)).

## Requests from other crates

This crate's mailbox. A session working in another crate that needs something here (an item made
`pub`, a function moved down, a behaviour changed) adds one line; the session that does the work
deletes it in the same commit, so the commit keeps the record. One line per request, in this form
(`node scripts/crate-cards.js --check` holds it):

`- 2026-11-02, from humanity-gui (the Garden page session): what is needed. Why: the reason.`

None yet.

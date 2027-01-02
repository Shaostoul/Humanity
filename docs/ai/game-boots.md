# Booting the game from a script

**Who reads this:** anyone about to boot HumanityOS: a rig, `just launch-bg`, a relay run by hand,
a screenshot of the running game. `CLAUDE.md` keeps these rules in brief ("The operator's
machine"); this page holds their history and the mechanics behind them. Which runtime check fits a
change: the `game-checks` skill (`.claude/skills/game-checks/SKILL.md`).

Moved from `CLAUDE.md` on 2026-10-23 with the wording unchanged.

## Never steal the operator's focus (MANDATORY)

The operator has ONE computer and ONE screen. Every time an agent boots HumanityOS
and the window takes focus, he is pulled out of whatever he was doing and has to
click back manually.

**As of v0.1081 the default is INVERTED: focus requires PROOF of a human launch.**
A script-launched instance (parent process is bash/node/powershell/cmd/cargo -- 
anything but explorer.exe) opens in the BACKGROUND automatically, no env var
needed. The three earlier layers (env var v0.828, create-visible-inactive v0.1069,
no_focus.txt marker v0.1079) all made background the special case someone had to
remember to request, and each left a hole (forgotten env vars, bare exes copied to
fresh dirs, worktree target/ dirs with no marker). Full decision order and the
FFI parent-process check: `src/engine/launch_focus.rs`.

**A background instance is also SILENT (2026-09-27).** The same decision
(`launch_in_background()`) keeps it from opening an audio device, because
agent boots used to sound over the operator's film or game (the workshop
screen's 440 Hz demo tone, on every boot). And every in-world video screen
now starts muted until the player presses Unmute, so the operator's own
boots are quiet too. A person who clicks into a script-launched window (a launcher, a
.bat, a terminal) turns its sound on: only an instance nobody touches, an
agent's rig, stays silent.

What still matters in practice:

```bash
just probe-sweep --only <vantage>    # verification: background (belt + braces: env + marker + inversion)
just launch-bg                       # plain boot, opens behind, no cursor grab
target/release/HumanityOS.exe        # even a bare hand-rolled boot is now background (but ungated: verify through launch-bg or a rig; it runs no dropped request file)
```

`just play` and `just launch` DO take focus: they set `HUMANITY_TAKE_FOCUS=1`, the
operator's explicit opt-in. They are not for agents -- and agents must NEVER set
`HUMANITY_TAKE_FOCUS` themselves; that env var is the operator's proof-of-human,
and a grep for it in scripts/agent prompts should only ever hit the two Justfile
recipes, the updater's restart script (which propagates the current instance's
state), and the docs that state the rule (CLAUDE.md and this page; `tests/focus_optin_lint.rs` pins the list). A user double-clicking the downloaded exe gets a
focused window because explorer.exe is the parent -- no setup needed.

## One GPU, one instance

**ONE GPU, same rule as one screen (operator, 2026-07-31): at most ONE booted
HumanityOS instance machine-wide during working hours.** Three agent rigs ran
concurrently and the operator's whole computer bogged down -- each instance is a
full GPU renderer even in the background. Before booting any rig, check
`tasklist //FI "IMAGENAME eq HumanityOS.exe"`; if an instance is already running,
CLOSE IT rather than booting beside it. **Operator, 2026-10-13: "assume any
HumanityOS window presently open on my PC you can close while you're
developing"**, his own game included. Close it gracefully first (`taskkill //PID
<pid>` without `//F`, so the game gets its close and saves) and force it only if
it is still running about 15 s later. The exception is this session's own rigs:
wait for those to finish. Orchestrators: do not dispatch multiple rig-booting
agents in parallel -- stagger them so their sweeps serialize. Read-only/code
work parallelizes fine; GPU boots do not. **That exact-name filter misses the
operator's own game when he starts it with `just launch` or `just play`:**
those boot the newest ARCHIVE, named `v<version>_HumanityOS.exe` (found
2026-10-04). Check with `tasklist | grep -i humanityos` instead, which matches
both.

**A test's game closes by itself when the operator opens one of theirs (2027-01-01).** While a rig's game
runs, or one from `just launch-bg` or the MCP's `game_boot`, a small program beside it
(`scripts/lib/give-way.js`, started by `spawnGame`) looks every 3 seconds. A game of theirs is their own
HumanityOS in the world (`--play`, from no rig, worktree or other development folder) or a program in
`scripts/lib/operator-apps.json`. When one opens, the rig's game is closed at once and the rig ends with the
words "gave way to the operator's game" and **exit code 75: neither a pass nor a failure, nothing was
judged.** Run it again when their game has been closed for a few minutes; never start it again beside
theirs, and never report it as a failed check. Only a game that was already open when a rig went beside it
in low impact does not close it. The base service (`--background`) is no game. A script that starts a rig
passes 75 on.

*What the rigs wait for (2026-10-23):* other games and rigs, the operator's programs, the boot
lock and free physical memory, not builds (`docs/ai/builds.md`); `--wait-builds` for a run that
measures timings.

*The freshness gate (BUG-133; in the rig's own process since BUG-574, 2026-12-20):* before a rig
touches its folder it asks whether the exe is this tree's build, by the source stamp build.rs puts in
it. **A rig calls `runFreshGate(exe, args)`** (`scripts/lib/src-fingerprint.js`), which forwards
`--allow-other-build "<why>"` and returns the verdict the rig records (`other_build`,
`exe_sha256` for `requireBootCopy`). The gate itself is `judgeFresh` there, run in the rig's
own process: as a second process it once printed its whole verdict on CI and the rig then waited
118 s for that process to end. `scripts/check-fresh-exe.js` is its command line, for a person
and the `just` recipes; a rig never spawns it (`scripts/tests/check-fresh-exe.test.js` refuses).
That process had hung inside Node's own `process.exit` (nodejs/node#64274), a deadlock of Node 24
and of Node 26 before 26.15.1 that a rig hits just as well after its own last words. So the project
pins Node 26.15.1 in `.node-version` (`scripts/lib/node-pin.js`; `just brief` names a computer
running another). `rig-boot.test.js` names that cause when a rig it had to stop had already
finished speaking. Checked against the code 2026-12-20.

*Resolution (2026-10-23):* use `tasklist | grep -i humanityos`, the form at the end of that
paragraph. The exact-name `tasklist //FI` filter in its first lines misses the archive the
operator launches, so it is superseded.

*Two programs from one exe (2026-12-15, docs/design/base-service.md rung 1 piece 1a):* a plain
launch (a double-click, `just play`, `just launch`) is a short program that hands the game to the
person's **base service** (`HumanityOS --background`) and ends; the base service starts the game as
`HumanityOS --play`. So `tasklist` can show two HumanityOS processes for one game. **The base
service is no game:** no world, no GPU until a tool window opens, about 21 MB. Leave it running and
close only the game; the guards (`scripts/lib/machine-guard.js` `isBaseRun`) count only games.
Tell them apart by command line:

```
powershell -NoProfile -Command "Get-CimInstance Win32_Process -Filter \"Name LIKE '%HumanityOS%'\" | Select ProcessId,CommandLine"
```

A base service a plain launch started (`--background --for-game`) ends by itself when its game
ends. **Every rig, `just launch-bg` and the MCP's `game_boot` start the game itself with `--play`**
(`scripts/lib/game-launch.js` `spawnGame` adds it), in their sandbox. **Since base service piece 1f
step 1 (2026-12-16) that game starts a base service for itself** (`--background --for-game`, the same
exe, sandbox folder and environment; src/engine/base_line.rs), which takes it as its game and ends
by itself once the game has ended: one more HumanityOS.exe in the rig's process list, no game on the
graphics card, never an icon unless the rig sets `HUMANITY_TRAY=1`, its log `logs/base.log` beside
`game.log`. A rig that ends its game by force with the process tree (`taskkill /T /F`) ends both;
one that ends only the game's process leaves the base service to notice and end within a second.

## The operator's share of his PC

**The operator keeps a share of his PC (2026-10-22): "1 CPU core and 1 GPU core to whatever I
want to do on my PC ... the rest for you but, enough for me to still comfortably use my PC."**
`scripts/pc-share-guard.ps1` (`just share-guard`; `just install-share-guard` makes it start at
every logon) keeps every build, test program and rig copy of HumanityOS at below-normal
priority and off the last physical CPU core. The GPU cannot be split, so while one of his
GPU-heavy programs runs (`scripts/lib/operator-apps.json`, starting with Helldivers 2; add his
others there; his own HumanityOS counts too, any copy outside `.probe-rig`, a worktree, `target` or
temp, so a behaviour rig no longer needs to close his game) a rig whose checks are about behaviour
boots its game in LOW IMPACT beside it (`HUMANITY_LOW_IMPACT`, `src/engine/low_impact.rs`:
minimum graphics, a frame cap, a small window, never saved), and a rig that judges the picture or
times frames waits for it and refuses low impact (operator, 2026-10-22: "I'd rather development
testing continue if possible ... minimum graphics vs max"). Which rig is which:
`scripts/lib/rig-needs.js` (a new rig goes there or `just rig-tests` fails; `--low-impact` /
`--full-graphics` override). A low-impact `verify-runtime` PASS does not cover the passes it
turned off: before a release, run it at full graphics. Never start work that defeats any of this
(no above-normal priorities, no pinning a build to every core, never set `HUMANITY_LOW_IMPACT` by
hand for a picture rig).

## No Windows Firewall prompts from dev work

**No Windows Firewall prompts from dev work either (operator, 2026-10-03).** A
program that listens on every network address (0.0.0.0) gets a "Windows Defender
Firewall has blocked some features" prompt once per exe PATH, and dev work makes
new paths constantly (temp relay copies, worktree builds, test binaries): 274
HumanityOS rules piled up on his PC, each one an interruption. So every relay or
listener started for development binds loopback: the rigs' throwaway relays set
`BIND_ADDRESS=127.0.0.1` and refuse a relay that listens anywhere else, and **a
relay you run by hand (`HumanityOS --headless` from a scratch or temp folder)
needs `BIND_ADDRESS=127.0.0.1` in its environment**. Tests bind 127.0.0.1. The
relay's default stays 0.0.0.0 for the LAN-node and self-hosting setups. Never
"fix" a prompt by changing firewall settings: that is his machine's policy.

**A dev relay also needs `HUMANITY_DEV_LOOPBACK_NAMES=1` (signed requests round 3,
2026-11-21).** Every signed request and sign-in names the address the app connected
to, and a relay answers only to the names it was given (src/relay/audience.rs). Since
round 3 a relay listening on loopback no longer takes `127.0.0.1:{port}`,
`localhost:{port}` and `[::1]:{port}` on its own (a public relay behind nginx or Tor
listens on loopback too, and every such relay shared those names): the dev and test
switch `HUMANITY_DEV_LOOPBACK_NAMES=1` gives them, taken only from a client on this
computer. The rigs' throwaway relays set it (scripts/lib/throwaway-relay.js,
verify-live-screen.js), `just run-relay` sets it, and a relay you run by hand needs it
beside `BIND_ADDRESS=127.0.0.1`, or the game's sign-in is refused with words naming
the address it signed for. Rust tests get the same names from `OwnNames::loopback`
(`serve_relay`).

## How the engine keeps a boot in the background

The engine honours background in two places, and both are needed (v0.1069): the
window is created with `with_active(false)` AND created already-visible, because
the normal path's later `set_visible(true)` goes through `ShowWindow(SW_SHOW)` on
Windows, which activates the window and defeats `with_active(false)` a few lines
after it was set. That was a real bug: every probe-rig boot stole focus despite
asking not to.

## A script's boot is hidden from the screen (2026-11-14)

The operator, 2026-11-14: "It appears the game often loads up then cycles through a bunch of static
scenes then turns off. What's happening? Is a test being ran or something?" Those were agents'
rigs. A background boot never took the focus, but it was still a full-screen window at the bottom
of the Z order and a button on his taskbar, seen whenever he uncovered the desktop.

**Now a developer's quiet boot is invisible to him while it still draws every frame**
(`src/engine/rig_window.rs`). A boot that is in the background AND was asked to be quiet
(`HUMANITY_NO_FOCUS` or the `no_focus.txt` marker: every rig, because `spawnGame` in
`scripts/lib/game-launch.js` always sets it, and `just launch-bg`) is, before its first show:

1. **Cloaked** by the Desktop Window Manager. Microsoft's
   [DWMWINDOWATTRIBUTE](https://learn.microsoft.com/en-us/windows/win32/api/dwmapi/ne-dwmapi-dwmwindowattribute)
   reference (page dated 2024-01-21, read 2026-11-14), `DWMWA_CLOAK`: "Cloaks the window such that
   it is not visible to the user. The window is still composed by DWM."
2. **A tool window** (`WS_EX_TOOLWINDOW` set, `WS_EX_APPWINDOW`, which winit puts on every window,
   cleared), because a cloaked window KEEPS its taskbar button: measured on this PC (Windows 10
   19045) with a cloaked test window, which still added "<title> - 1 running window" to the
   taskbar, while cloaked plus tool window added none. Microsoft's
   [Extended Window Styles](https://learn.microsoft.com/en-us/windows/win32/winmsg/extended-window-styles)
   (dated 2025-07-14), `WS_EX_TOOLWINDOW`: "A tool window does not appear in the taskbar or in the
   dialog that appears when the user presses ALT+TAB." The style is set while the window is still
   hidden, as [The Taskbar](https://learn.microsoft.com/en-us/windows/win32/shell/taskbar) page asks:
   "you must hide the window first (by calling ShowWindow with SW_HIDE), change the window style,
   and then show the window."

The client keeps exactly the size a shown boot gets (the frame is measured with the ordinary style,
then the client is framed with the thinner tool frame), so picture rigs photograph the same pixels.

| Option | Frame still presents at full rate | Dev screenshots still come out | Taskbar button | In Alt+Tab | Verdict |
|---|---|---|---|---|---|
| Behind the other windows (v0.1095 until this change) | yes | yes | yes | yes | seen whenever the desktop is uncovered |
| Minimized | no: a zero-size surface, wgpu stops drawing (the old `src/lib.rs` note: minimizing "can suspend the swapchain and break the offscreen screenshot capture") | no | yes | yes | rejected |
| Off every monitor | not measured (Windows may treat it as occluded) | not measured | yes | yes | rejected: still on the taskbar and in Alt+Tab |
| `ITaskbarList::DeleteTab` (winit `set_skip_taskbar`) | yes (style untouched) | yes | no, until the shell adds it back at the next show | yes | rejected: half a fix |
| Layered window at alpha 0 | not measured (a layered window changes how a swapchain presents) | not measured | yes | yes | rejected |
| DWM cloak alone | yes ("still composed by DWM") | yes | **yes (measured)** | not measured | rejected: the button stays |
| **DWM cloak + tool window** | **yes (measured, below)** | **yes (measured, below)** | **no (measured)** | **no (documented)** | **chosen** |

**The proof (2026-11-14, one boot, `home-racks-night`, hidden / visible / hidden in the same run
through the dev request below, 15 one-second frame-cost samples per phase with
`HUMANITY_FRAME_COSTS=1`):**

| Phase | Window, as Windows reports it | Taskbar buttons naming it | Frame ms (median) | GPU ms (median) | CPU spans ms (median) |
|---|---|---|---|---|---|
| A1 hidden | cloaked=1, ex_style 0x00000190 (tool window), not foreground | 0 (of 2 window buttons seen) | 42.0 | 18.80 | 31.7 |
| B visible (behind, never activated) | cloaked=0, ex_style 0x00040110 (app window), not foreground | 1 (of 3) | 41.0 | 18.97 | 32.5 |
| A2 hidden | cloaked=1, ex_style 0x00000190, not foreground | 0 (of 2) | 38.5 | 18.82 | 32.9 |

The client was 2560x1387 in every phase, the same as a shown boot. Every frame-cost difference
between the phases is smaller than the gap between the two hidden phases, so it is noise. The
captures are NOT pixel-identical, but the scene itself changes between captures in one run: A1
against B differs by a mean of 0.60/255 (0.98% of pixels by more than 8), while A1 against A2,
both hidden, differs by 1.99/255 (4.4%). The window state adds no difference beyond the scene's own
drift, and the pictures look the same. The B phase's taskbar button (1 of 3) is the read's
in-place positive control: the same read that finds no button for a hidden boot finds the button
of a shown one.

**The dev request behind it:** drop `debug/window_request.json` as `{"visible": true}` or
`{"visible": false}` in a hidden boot's folder and the game shows its window the ordinary
background way (the bottom of the Z order, never activated, never on top) or hides it again,
answering in `debug/window_done.json` with what the window then reports (`src/engine/rig_window.rs`
`poll_request`). Only a hidden script boot answers it, so it can never show or move a person's own
window. Keep a visible phase as short as its measurement needs.

**Who is never hidden:** a human launch (`just play`, `just launch`, a double-click) is foreground,
and a background launch nobody asked to be quiet (a person's launcher, Steam, a terminal) stays
visible behind, as before: hiding it would leave a person with a game running and nothing to see.

**The escape hatch: `HUMANITY_RIG_VISIBLE=1`** in a rig's environment keeps its window visible
behind the others, for a rig that genuinely needs one on screen (one testing the taskbar button,
Alt+Tab, or the window frame a person sees). It never brings the window forward or gives it the
focus: that stays the operator's alone (`tests/focus_optin_lint.rs`; the focus decision never
reads `HUMANITY_RIG_VISIBLE`, pinned by a test in `rig_window.rs`).

**Checked on every probe-sweep boot:** once the world is up, `scripts/lib/window-state.js` asks the
window itself from outside the game (`DwmGetWindowAttribute` `DWMWA_CLOAKED`, `GWL_EXSTYLE`, the
client size, and the taskbar buttons that name it, through UI Automation, with a count of all
window buttons as the read's positive control) and the sweep exits 2 when a boot meant to be hidden
is not. `node scripts/lib/window-state.js <pid> --taskbar` asks it by hand. Experiments on window
behaviour create their windows already cloaked and as tool windows, and prove properties by
reading the window's state, never by showing a window on his screen.

**Every boot is counted (the boot ledger).** Each boot a developer's script starts appends one line
to `%LOCALAPPDATA%\HumanityOS\dev\boots.jsonl` (when, which checkout, which script and rig, what
for, how long, how it ended, hidden or not), written by the launcher (`spawnGame`; the dev MCP's
close finishes a `game_boot` line; the game itself for a quiet boot no launcher recorded, such as
`just launch-bg`). It is a log, never read back by the game. `node scripts/boot-ledger.js` prints
the last day per worktree and per rig, with the repeats.

## No tray icon from a script's boot (2026-10-31; the base service's since 2026-12-15)

> **Checked against the code 2026-12-16** (after base service pieces 1e and 1f step 1): the tray's
> line ids (`src/notifications/tray.rs`), `HUMANITY_TRAY` (`src/base/tray.rs`), the notice-click
> guard (`src/engine/notice_clicks.rs` `serves_clicks`) and its dev door's actions, and the base
> service a rig's `--play` game starts for itself (`src/engine/base_line.rs`, `--background
> --for-game`). Not run from here: the rigs themselves (`just verify-tray`).

The tray icon is the base service's since base service piece 1e (`src/base/tray.rs`);
the game makes none and never hides (its close button quits). A base service a script
started makes no notification-area icon: a force-closed process leaves its icon
behind until the pointer passes over it, so agents' boots would pile icons into the
operator's tray. A rig that tests the tray sets `HUMANITY_TRAY=1` (both programs
inherit it) and ends GRACEFULLY so the icon goes with it; it reads and clicks the
tray with `HumanityOS --tray <line id>` (`state` only reads; `play`, `open:chat`,
`lock`, `unlock`, `mute:1h`, `unmute`, `quit`, and after a crash `play:simplest` and
`crash:report`), one JSON line back. A rig never sends `crash:log`: it opens the log
in the person's text editor, a window on the operator's screen.

A game a script started (`launch_focus::launch_in_background`) never flashes its
taskbar button for a notice and never answers a click on an operating-system notice:
the Windows notice activator is one class id for every copy, so a rig serving it
beside the operator's own game could take his clicks. Only a rig that sets
`HUMANITY_NOTICE_CLICKS=1` serves them, and it runs only when his game is not up
(`src/engine/notice_clicks.rs` `serves_clicks`; the dev request's `click` action needs
neither, it calls the same open path directly). The game's dev door is
`debug/notice_request.json` (`close` is the window's close button, `click`, `notice`,
`setting`, `state`; answered in `debug/notice_done.json`). `just verify-tray` is the
committed rig for the tray and the close (HUMANITY_TRAY=1, never
HUMANITY_NOTICE_CLICKS). A close posted by another program (`taskkill` without `/F`)
quits the game, saved, and is logged as such (`src/engine/event_loop.rs`).

## Started from another folder (2026-12-23)

Every rig above starts the game in the game's own folder, so none of them could see BUG-725: started
from the tray, the operator's game did not find many of its files. `just verify-start-folder` starts the
real exe in an **empty** folder, on its own and as the base service whose tray's Play starts the game, and
once more beside itself with its data in the person's own folder, and reads both logs and the settings
after each. Its sandboxes stand outside the checkout (`%LOCALAPPDATA%\HumanityOS-start-folder-rig`),
because a copy inside a source tree reads the tree's data.
Run it after a change to how the program starts, restarts or finds its data folder.

## The world is prepared on Play, so a rig waits for the world itself (2026-11-20)

A desktop starts PAGES-FIRST: the first frame comes in about a second with only the pages' GPU, and
the 3D world's renderer, star sky and planet surfaces are built when Play is pressed (the default,
the operator's: "I'd like to default to having to press play from now on. That way we can test
non-game stuff faster."), beside the pages after the first frame, or before the pages, as Settings >
Graphics > Prepare the 3D world says (`src/engine/world_prep.rs`). Two things follow for a rig:

- **Its boot is done at the first frame.** The rigs that waited for `Cloud noise volumes generated`
  also take `[Boot] first frame drawn` (the clouds are baked only once the world is entered).
- **The dev autopilot's entry answers once the world has LOADED** (`engine/ipc.rs`,
  `waited_for_world_ms` in `autopilot_done.json`): Play starts the preparation, the page shows its
  progress card, and the answer comes when the world is in. So a rig never sleeps for the world: it
  waits for `autopilot_done.json` as it always did, now a little longer (the preparation, about 8 to
  12 s on this PC). A phone answers at once (it has no 3D world).

**Timing startup before and after a change (2026-12-08):** compare COPIES of each exe under a new
name, never `target/release/HumanityOS.exe` run from where it was built: run from its build path,
the same bytes are slower at getting the graphics adapter, which made a before/after look worse than
it was (the every-writing-system fonts work). Take the median of several boots, and discard any run
made while the machine was busy compiling.

Switches for a boot: `HUMANITY_WORLD_PREP=background|on_play|at_start` overrides the setting;
`HUMANITY_PAGES_FIRST=1` is on Play, `=0` the old order (world before the first frame).
`just verify-phone-start` measures all three and judges the frame's share of the preparation
against its 2 ms budget, and the page frames' long gaps (2026-11-21, BUG-338): each gap of 100 ms
or more is logged (`[WorldPrep] a page frame ...`) with the two frames' longest stretches (laps,
`humanity_core::frame_costs::laps`: the frame's spans, its present and each block after it) and the
drawing; the judge calls a reactive app's wait IDLE and anything else SLOW with its stretch named,
fails a page frame before Play over 100 ms in one stretch, long gaps past 5% of the frames while
the world is built and any one of them past 300 ms, and prints the slowest of each with its cause.
**Before you measure picture times, run `just measuring 10`** (minutes, 30 at most; ask again to go on), with the game already open: no new compile begins on this PC until then, until the game closes, or until `just measuring off`.
It names what is still compiling; wait until `just measuring` names nothing, then measure (2027-01-01, docs/ai/builds.md: two compiles had turned 73 ms a picture into 94 to 126).
Read those lines before guessing where a hitch went. While picture times are being measured start no command, not even a small one:
each start froze the game for 110 to 210 ms (2026-12-26, docs/design/concurrency-roadmap.md); `usual` leaves such pictures out. A worker thread of the world's build starts
with `world_build::build_thread()` (off the frame's core; below normal while polite); a big upload
of the build goes through `world_build::write_texture_in_slices`; a thread of the preparation other
than the renderer's worker calls `world_build::wait_for_the_compiles()` before it makes GPU memory
(BUG-338: wgpu makes all GPU memory under one lock, and a creation beside the renderer's own build
crawled and held the frame's uploads behind it).

## Parked rigs and vantages (2026-12-18)

The seed ship was deleted on 2026-12-18 (the ship generator's goal 3: your home is now one cell of
the generated colony ship's ring). A rig or a screenshot vantage staged in a place that no longer
exists is **parked**: it refuses with one sentence saying why and what re-staging it needs, and
boots nothing, rather than walking into empty space and failing for a reason nobody can fix.

- **Rigs parked until they are staged on the ring:** `verify-shared-build`, `verify-household` and
  `verify-starts` (modes of `scripts/verify-copresence.js`, each judge's `PARKED` sentence),
  `verify-storeys` and `verify-falls` (the acre's two-storey homestead), and `verify-respawn` (the
  acre's bedroom respawner). Each script's header says what re-staging needs.
- **Staged on the ring again since 2026-12-23:** `verify-copresence`, the walk and `--plots`. No place
  is typed into it: it plans where everyone stands from what the running game reports (its door points)
  and the tree's homes, furniture and crew (`scripts/lib/copresence-stage.js`). When a home or a square
  changes, `node --test scripts/tests/copresence-stage.test.js` says in half a minute whether every
  stage is still there; the Rust test `the_rigs_fixture_is_what_the_game_reports` says when the
  committed report it plans on is out of date, and how to rewrite it.
  **To stage again (2026-12-28):** joining gives nobody a home any more, so the rig's own game comes in as a guest and the rig stops
  with "no plot of its own". It must send the showcase verb `choose_start` ("homestead") after joining and wait for the next
  welcome. The scripted players pick theirs by themselves (`joinWorld`).
- **`verify-open-house`** (`verify-copresence.js --open-house`, 2026-12-25; not yet run on a real game) was written for the
  ring: a scripted neighbour's gate shut, opened to everybody and shut again, and the game walking in and being put out.
- **The headless walk** (CI's "Headless walk" and `just verify`) walks the cell homestead instead:
  `scripts/lib/cell-walk.js`, 11 legs, the lift down to the home pod and back.
- **Vantages:** a vantage in `tests/visual/vantages.json` carrying `"parked": "<why, and what
  re-staging needs>"` is left out of the probe sweep, which prints that sentence
  (`scripts/lib/parked-vantages.js`). The ones staged in the acre, on First Street, at the cabin
  block and in the Commons' old place are parked; the orbit, clock, zone-view and materials ones stay
  live. Re-staged on the ring home: `home-overview-noon` (so `game_boot`'s default park is live),
  `home-kitchen-noon`, `home-bathroom-noon`, `home-command-center` and the mirror checks
  `home-mirror` with `-nobody`, `-away`, `-off` and `-low` (the wet corner's mirror; they were
  `home-bedroom-command-center` and `home-bedroom-mirror`). `scripts/home-vantages.json` holds the
  ring home's thirteen vantages.

## A quick manual boot

A quick boot after a release build, world entry, and where a boot failure is written:
`docs/ai/renderer.md`, "Verify by booting and entering the world".

**The release build a rig boots is `cargo build --features native --release`, never `just deliver`**
(2026-12-15). `just deliver` archives the exe and refreshes the operator's taskbar copy from whatever
the shared checkout holds, which is for putting a build in his hands; a rig needs only the exe. Its
old twin `build-game` also bumped the version first, writing a release stamp into Cargo.toml,
Cargo.lock, the web pages and the script-versions table: a session that only wanted an exe to
measure had to stop it and restore twelve files by hand. That recipe is gone; only a release bumps
(`docs/ai/release.md`).

## Seeing the live 3D game

**Seeing the live 3D game (not just egui pages).** `just snapshots`/`just snapshot <name>` above render 2D egui UI headlessly, useful for pages, but they can't show the actual running 3D scene (lighting, placed geometry, the mothership). For that, drop `debug/screenshot_request.json` (any content) into the working folder of a game a rig or `just launch-bg` started (the repo root, for `just launch-bg` run there) while it runs. **Never at the operator's own game** (`just play`, `just launch`, the taskbar exe, which also run from the repo root): since 2026-12-12 a game runs dropped request files only when its launcher set `HUMANITY_DEV_IPC=1` and its files are a sandbox, so his game ignores them and says so once in its game.log (BUG-524, `src/engine/ipc_gate.rs`, [dev-ipc.md](../design/dev-ipc.md) "Who may drop files"). In a game that runs them, the render loop notices it within one frame (an EMPTY file a quarter second later, in case its text is still being written: `REQUEST_EMPTY_GRACE` in `src/engine/ipc.rs`, shared by every dev request), writes a real capture of the current viewport to `debug/screenshot_N.png` (N monotonic per session), deletes the request file, and writes `debug/screenshot_done.json` as `{"ok":true,"path":...}` or `{"ok":false,"error":...}` if the backend's swapchain doesn't support the capture. Read the PNG with the Read tool like any other image. (v0.639) A request of `{"find": "<text>"}` also gets back where THAT captured frame drew the text (the done file's `find`: `found`, `text`, `rect_px`, `pos_px`, in window pixels; `src/engine/capture_find.rs`, 2026-11-21): a window capture waits 16 settled frames (1 to 3 s on a busy machine), so a separate ui `find` before or after it is about other frames, and a rig judging something in the picture by a drawn label's place asks the capture itself.

**Or drive it as tools (the dev MCP, 2026-10-22).** `scripts/mcp-server.js` gives an MCP client (Claude Code, through the project's `.mcp.json`) the same IPC as tools: `game_boot` boots a rig sandbox with the endpoint on, then `game_screenshot` returns the picture inline with its PNG path, and `game_player_state`, `game_camera`, `game_showcase`, `game_logs` and the rest read and move the game; each is a thin call into the same request funnel the file drops use. `just mcp-smoke --boot --close` proves it end to end. Guide and safety rules: `docs/ai/mcp.md`.

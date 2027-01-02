# The base service: HumanityOS running light in the background, tools opened from the tray

<!-- planned files: data/base/duties.toml src/gui/pages/settings/base_service.rs src/hardware/ src/base/policy.rs -->

**Status: planned 2026-12-13; the preparation in section 8 done 2026-12-14 to 12-15 (seams 1 to 3,
preps B to E); rung 0, the skeleton, built and measured 2026-12-15 (section 8, "Rung 0, built"); rung 1 planned in
seven pieces; piece 1a, one launch and two programs, piece 1b, the base service as the one writer
of config.json, and piece 1c, the unlock rules, built and measured the same day (section 8, "1a,
built", "1b, built" and "1c, built"); piece 1d, the messages duty, built the same day; piece 1e, the
tray in the base service, the sign-in choice, crash offers and the name Project Universe, built
2026-12-15 and proven 2026-12-16; piece 1f step 1, every game has a base service, built and proven
2026-12-16. Step 2 of 1f (the Identity window) is parked, compiled but unverified, on the branch
`park/base-service-1f-step2`; steps 3 to 7 of 1f and piece 1g are not built.** Checked against the
code 2026-12-16: the status above, and every file, function, constant and test named in sections
"1e" and "1f step 1" (`src/base/`, `src/engine/base_line.rs`, `src/net/local_pipe.rs`,
`src/engine/notice_clicks.rs`, `src/engine/event_loop.rs`, `notifications::tray`); the measurements
quoted there are the builder's and were not re-run. The operator, 2026-12-13: "Sounds like a good idea,
let's add it. ... I don't want to develop until we have the full idea fleshed out." This document is
that full idea; the rungs at the end are the order to build it in. His answers of 2026-12-14 are
recorded in section 9. The go-ahead for the preparation, 2026-12-14, quoting the code-homes plan: "I like
this. Let's start that."

**How it grew.** It started as a light mode that keeps a few jobs running with the app closed, for
[hardware-customization.md](hardware-customization.md)'s remapped keys ("Could we make it like a plugin
that HOS downloads/installs but, can run outside of HOS running?"). Then the operator reshaped it into
the base everything else hangs off:

> Could we have like an ID background service that's the base background. Then we could right click
> to load chat and that's all it loads, is chat. When we go to play the full app we use the new GUI
> we've been designing in another chat. But this background mode would be like Steam or Discord
> running but, lighter with configurable options that boot. Like maybe someone only wants the base
> service to start for mouse/keyboard/whatever. Then they can right click the tray icon and open chat.
> Or calendar. Or whatever. Obviously the game needs the GPU but, a lot of what we have doesn't need
> it I imagine.

**Code it builds on (all exist today):**
`src/gui/dispatch.rs` (draws any tool page; the two engine-bound pages are the world and Title),
`src/gui/screen_surface.rs` (already draws a page on a second egui context, for in-world screens),
`src/gui/mod.rs` (`GuiState`, `GuiPage`), `src/engine/engine_boot.rs` and `src/engine/frame_net.rs`
(start-up and the network pump), `crates/humanity-core/src/platform/autostart.rs` (the start-up list
entry on Windows, Linux and macOS), `src/engine/tray.rs` (removed) and `src/engine/tray_window.rs` (removed) (the tray icon
and closing to the tray; since piece 1e the base service's `src/base/tray.rs`, and the game's
`src/engine/notice_clicks.rs` and `src/engine/event_loop.rs`), `src/notifications/stay_connected.rs` and
`android/java/us/united_humanity/humanityos/ChatService.java` (the phone's version),
`crates/humanity-core/src/auto_unlock.rs` and `src/config/identity_file.rs` (how the identity unlocks),
`src/net/synced_folders.rs` and `src/engine/synced_folders.rs`, `scripts/backup-relay-from-vps.ps1`
(today's backup pull, run by a Windows scheduled task), `data/gui/navigation.json` (the pages).
**New files:** `src/base/` (built at rung 0: the service, its windows, the pipe; its duties to come),
`data/base/duties.toml` (the duties), `src/gui/pages/settings/base_service.rs` (the Settings rows).

## 1. What it is for

Today HumanityOS is one window that starts the whole engine, graphics card and 3D world included, even
to read one message, and stops everything when it closes. The base service splits that into three
layers:

| Layer | What it is | Uses the graphics card |
|---|---|---|
| **The base service** | HumanityOS with no window: the person's identity, the connections to their servers, notices, the tray icon, and the duties they switched on (section 3). Started at sign-in if they chose. | No |
| **Tool windows** | Chat, Calendar, Tasks, Files, Settings, Hardware and every other tool page, each opened on its own from the tray, loading only that page. | Only to draw a flat page, a few megabytes |
| **The game** | The 3D world and the full interface (the new GUI being designed in another session), opened with Play. A program of its own beside the base service (section 2), so a crash in it never takes the tray, chat or remaps with it. | Yes |

Like Steam or Discord sitting in the tray, but lighter, and the person chooses what starts.

**Why this shape.** Most of what HumanityOS does needs no 3D: of the app's pages, only the world and
the Title screen are tied to the engine (`dispatch.rs` returns false for exactly those two); every tool
page is already drawn by the same function onto in-world screens through a second egui context
(`screen_surface.rs`). So a tool window is not a second version of a page, it is the same page drawn in
a smaller host. No duplicate pages (CLAUDE.md), and when the new GUI lands, tool windows get it for free.

## 2. How it works

**Two programs from one exe: the base service, and the game beside it.** The operator asked, on
2026-12-14: "Would a crash in the 3D world take down the version in the task bar bottom right?" In a
single program it would, so the game runs as a program of its own, the way a game crashing never takes
Steam down with it.

- **The base service** is the exe started as `HumanityOS --background`: the identity, every connection
  to the person's servers, the duties, the tray icon and the tool windows. It never loads the renderer
  or the world.
- **A tool window** is a small window inside the base service, drawing one flat egui page from the
  base's `GuiState`. All tool windows share one graphics device, made when the first opens and dropped
  when the last closes (or a software renderer on a computer with no usable graphics card), so a second
  window costs a window, not a second device. Closing a window frees it and the page's loaded data.
  Tool windows can stay open beside the game (chat on a second screen while playing).
- **The game** is the same exe, started by the base service as `HumanityOS --play`: the full renderer,
  the world and the full interface. Quitting it ends that program, so all of its memory and video memory
  goes back to the computer while the base service carries on light. If it crashes, the tray stays,
  chat windows stay, remaps keep working, a window says why it stopped ([crash-window.md](crash-window.md)), and the tray offers to start the game again, with the crash
  log one click away. If the game fails twice in a row while starting, the tray also offers **Start with
  the simplest settings** (the lowest graphics, no mods, no packs) and **Report this crash** (the Bugs
  page, the log attached, nothing sent until the person presses Send). Not called "safe mode": that word
  already names Settings' blocking-and-safe-mode feature (one concept, one word).

**Which program runs what.** One file, `HumanityOS.exe`, holds all the code; what differs is which
program runs each part. The operator asked, 2026-12-14: "What all systems go to the game.exe and the
others to the core?" Checked against the code that day:

| Part | Runs in | Today's code |
|---|---|---|
| The identity and the key, unlocking, signing | Base service only | `src/config/identity_file.rs`, `crates/humanity-core` (`auto_unlock.rs`) |
| Every connection to servers: chat, direct messages, groups, organisations, files offered, held messages | Base service | `src/net/`, `crates/humanity-dm`, `src/engine/bg_connections.rs`, `frame_net.rs`, `frame_ws_poll.rs`, `dm.rs` |
| Calls and voice rooms, push-to-talk | Base service | `src/net/webrtc.rs`, `voice.rs`, `call_*.rs`, `src/engine/call_relay.rs` |
| Notices, the tray, links from outside | Base service | `src/notifications/`, `src/engine/notify.rs`, `notice_clicks.rs` (the tray is `src/base/tray.rs` since piece 1e), `src/links/` |
| Reminders, synced folders, the server backup copy, remaps | Base service (duties) | `src/engine/reminders.rs`, `synced_folders.rs`; planned `src/hardware/` |
| Updates and every download (packs, maps, AI files) | Base service | `src/updater/`, `src/release_update.rs`, `src/instrument_packs/`, `src/model_packs/`, `src/map_packs/` |
| Settings and the person's files (writing them) | Base service | `src/config.rs`, `src/config/` |
| Tool pages (Chat, Calendar, Tasks, Files, Maps, Stuff, Settings, Hardware, How-to, Apps, Games ...) | Base service, in tool windows; the game draws the same pages in its own interface | `src/gui/pages/`, `src/how_to/`, `src/games/`, `src/software/` |
| The 3D world: renderer, terrain, physics, the simulation, ships, animation | Game only | `src/renderer/`, `crates/humanity-terrain`, `humanity-systems`, `humanity-ship`, `humanity-animation`, the ECS and physics in `crates/humanity-core` |
| World saves | Game only | `src/save_load.rs` |
| Wall screens in the world (pages, video, the web) | Game, with the pages' data from the base service | `src/gui/screen_surface.rs`, `src/media/`, `src/web_reader/` |
| Music | Game in the world; the base service when "music on the app's pages too" is on and no game runs | `crates/humanity-music`, `src/engine/music.rs` |
| AI, when the person installed it | Whichever program asks, through the separate AI runtime; no model inside either | `src/ai/`, `crates/humanity-ai-engine` |
| Both read: the data loaders, the theme, the words, hot reload of `data/` | Both | `crates/humanity-core`, `data/` |
| The server (`--headless`) | Neither: its own third way to start, unchanged | `src/relay/` |
| The phone | One program, as today | `src/android.rs` |

`src/engine/` holds parts of both today (the tray, calls, reminders and the network pump beside the frame
loop); prep C (section 8) sorts them file by file, and at rung 1 the base service's parts move out of the
engine folder into `src/base/`.

**The game connects to the base service, not to the servers.** The base service is the only holder of
the person's key and of their server connections. The game talks to it over the local pipe the way it
talks to a server today: the base passes on the same messages a server sends (already checked and
opened, because the base holds the key), and signs what the game needs signed. So:

- chat, the calendar and every tool page inside the game show the same state as the tool windows, with
  one owner;
- **the key never enters the game,** the biggest program, with the most outside content in it (worlds,
  mods, the web reader), so nothing running inside the game can copy it;
- the game's own world updates, which only the game needs, travel on a connection of its own, signed
  through the base.

**Calls live in the base service.** A voice call needs the key, the audio devices and the network, never
the graphics card, so the call code (today `src/net/call_*.rs`, `webrtc.rs` and `voice.rs`, glued by
`src/engine/call_relay.rs`) runs in the base service. A call then keeps going when the game closes or
crashes, and moving between the game, a chat window and other programs never drops it. **Push-to-talk
works in every program:** the base service reads the chosen key through Raw Input, which lets a program
without focus see a key without taking it from the program in front, so the key is never swallowed and
no hook is needed. The game shows the call (who is speaking, mute) from the base service's state; voice
placed in the 3D world, if it comes, is the game telling the base service where people stand.

**Launching HumanityOS always goes through the base service.** Starting the exe normally checks for a
running base service over the local pipe (below): if one runs, it asks it to open the game (or the
person's chosen default) and exits; if none runs, it starts the base service first. With the base
service switched off in Settings, that base service lives only as long as the game and quits with it, so
there is one code path either way. Start-menu shortcuts per tool (`HumanityOS --open chat`) work the
same way.

**The local pipe** carries three things: one base service per person, "open this window" or "stop" from a
second launch, a shortcut or Settings, and the game's connection to the base service. A named pipe on Windows, a socket file in the person's own
runtime folder on Linux and macOS, openable only by this person's account. No network socket, so no
firewall prompt (CLAUDE.md's no-firewall-prompts rule).

**The tray icon** belongs to the base service. Left click opens the person's chosen default (a tool
window or the game). The right-click menu:

- **Open** each tool the person pinned (Chat, Calendar, Tasks, Files, Settings, Hardware ...), from the
  pages marked light in `data/gui/navigation.json`;
- **Play** (the game);
- each **duty** with its state and a switch;
- **Mute everything** (as today), **Quit HumanityOS** (everything: the game, windows, duties, the service).

**What starts at sign-in is the person's choice,** in one Settings section (section 4): nothing, the base
service alone (for example only for the mouse and keyboard remaps), the base service plus a tool window,
or the game. This absorbs today's "Open HumanityOS when I sign in" switch and Boot page choice, and
replaces "Closing the window keeps HumanityOS running in the tray": with the base service on, closing the
game already leaves it running light.

**Keys.** Messages, synced folders and the calendar are sealed with the person's identity, so most of the
base service needs it unlocked. The identity already unlocks one of three ways (`auto_unlock.rs`): always
ask for the passphrase, remember on this device (the computer's own keychain), or a quick PIN. The base
service follows that choice and never weakens it:

| How the identity unlocks | What the base service does at sign-in |
|---|---|
| Remember on this device | Unlocks itself from the keychain, exactly as the app does. Every duty works. |
| Quick PIN | Starts locked; the tray offers "Unlock", which opens the small PIN window (a tool window). |
| Always ask | Starts locked; the tray's "Unlock" opens the passphrase window. |

Locked, only the duties that need no identity run (remaps, downloads), and the tray says which duties
are waiting for an unlock. Once unlocked, it stays unlocked until the person signs out of the computer
or restarts it (the default: the operator, 2026-12-14, "Default until sign-out. Like how Steam is always
on for me."), locks it from the tray, or reaches a shorter time they chose from the offered choices. The
unlocked identity lives only in the base service's memory, never in the game's, and is wiped at lock.

**Costs, said plainly.** Settings shows what the base service, each duty and each open tool window costs
on this computer right now (memory, processor, network), the way the graphics settings state their cost
(CLAUDE.md, "Every graphics setting says what it actually changes").

**What it did, said plainly.** Beside each duty, Settings keeps a short plain-language log of what it
last did and with whom ("Fetched 3 messages from united-humanity.us at 14:02", "Copied last night's server
backup, 41 MB"), so a program that runs while closed never does anything the person cannot see.
Kept in memory for the session only, never written to disk (CLAUDE.md's no-caches rule).

## 3. The duties

A duty is a job the base service does while no window needs to be open. Each has its own switch, all off
by default.

| Duty | Today | Needs the identity |
|---|---|---|
| Messages, mentions and incoming calls | Only while the app is open, or kept alive hidden by the tray option. The phone has "Stay connected while HumanityOS is closed" (rung A4). | Yes |
| Calendar reminders | Ring while the app is open or kept alive hidden in the tray (organisations rung 3f, 2026-12-14: `src/engine/reminders.rs`, once a minute); the website's ring from an open Chat tab. One missed for over five minutes while the computer slept does not ring. | Yes |
| Synced folders | Read every few seconds, only while the app runs (`docs/design/synced-folders.md`). | Yes |
| A copy of my server's backups | The operator's PC pulls the relay's backups every 6 hours with a scheduled task and a PowerShell script: command-line debt under the GUI-first rule. | No (it needs the server's own access) |
| Remapped keys and buttons | Planned in [hardware-customization.md](hardware-customization.md). | No |
| Finishing a download or an update | Stops with the app. | No |

Not duties: the game world (cheaper to work out what happened from the elapsed time when the person comes
back, the way crops would grow), anything that needs the 3D renderer, the website (a page cannot run while
closed; push notifications cover it), the phone (its own service).

## 4. Data and modding

- `data/base/duties.toml` (ships with the app, editable in Notepad): one table per duty with its id, the
  `en.json` keys of its name and hint, whether it needs the identity, and its stated cost. The code holds
  what a duty does; the file holds the list and its words, so the Settings rows and the tray menu are drawn
  from data and an AI can enumerate them (the GUI-first north star). Not built yet, and on purpose
  (checked against the code 2026-12-15): the first duty, the messages (piece 1d), is switched by
  Stay connected (`notifications.stay_connected`), the phone's own setting, and a list of one is
  superfluous, so the file comes with the second duty.
- `data/gui/navigation.json` gains one field per page, `light`: whether it can open as a tool window (every
  tool page; not the world, Title, or a page whose data needs the loaded world).
- The person's choices (what starts at sign-in, each duty's switch, the pinned tools, the tray's left-click
  default, the lock-after time: `lock_after_minutes`, built in piece 1c) live with the other local settings
  in `config.json`, readable and editable by hand. Tuning numbers (pacing, retry limits) go in `duties.toml`, read again when it changes.

**The Settings section,** "When I sign in" (working title), in place of today's separate switches:

- Start HumanityOS when I sign in: Off / In the background only / In the background and open
  [a tool, or the game]
- Duties: one switch each, with what it costs
- Tray: which tools the right-click menu offers; what a left click opens
- Keep my identity unlocked until: sign-out or restart / a time I choose. (Built in piece 1c beside the
  choice of how the identity unlocks, in Settings, Account, where a person looks for it; this section
  does not repeat it.)

## 5. Interfaces

- **Windows:** the Run-list entry (`autostart.rs`, with `--background`), a per-user named pipe, the tray
  through the same `tray-icon` crate. Remaps reaching windows run as administrator need an elevated start:
  an opt-in Windows Task Scheduler logon task the person approves once (new code; `autostart.rs` writes
  only the per-user Run value today).
- **Linux (the development laptop):** XDG Autostart, a socket under `$XDG_RUNTIME_DIR`, the tray through the
  desktop's status notifier. Remaps work below the desktop (hardware-customization.md).
- **macOS:** a LaunchAgent with `--background`; the same pipe and tray rules.
- **Phone:** the Android app is already one process with an optional foreground service (rung A4); the same
  duties and words where a duty exists on both.
- **Website:** none; a page cannot run while closed.
- **Updates:** Windows will not replace a running exe, so the updater waits until the game is closed (or
  asks), stops the base service, replaces the file, and starts it again with the same windows open.

## 6. Rules that must stay true

1. **Off by default; every duty off by default.** Nothing starts at sign-in unless the person chose it, and
   the tray and Settings always say what is running, with a way to stop it.
2. **It never weakens the unlock choice,** and the unlocked identity never leaves the base service's
   memory; the game never holds it.
3. **No duty stores or sends a key press.**
4. **Local pipe only** for talking to a second launch and to the game; never a network socket.
5. **Event-driven, never a busy loop:** with no window open it sleeps until a socket, a timer or the pipe
   wakes it. Today's hidden-tray tick reads the sockets four times a second; the base service must not.
   **Budget, measured by a rig before each rung lands:** with no window open, under 50 MB of memory and
   no processor use between network events; each duty and each tool window states what it adds.
   Measured at rung 0 (2026-12-15): 21 MB held, 10 MB of it private, no processor use, with no window
   open (section 8, "Rung 0, built").
6. **One page, one piece of code:** a tool window draws the same page function the game draws; a page
   that needs something only the game has says so (its `light` flag), never a second copy of it.
7. **No caches across runs** (CLAUDE.md's no-caches rule).
8. **It obeys the operator's share of his PC** (CLAUDE.md): below-normal priority, never on every core.
9. **A failure is shown, not swallowed:** the tray says what stopped and why; a crash restarts the service a
   few times at most, then stays stopped and says so.
10. **It works from beside the data folder, whoever started it** (`src/start_folder.rs`, BUG-725): the start at
    sign-in begins in the system's folder, and the game it starts inherits its folder.
11. **Nothing is injected into other programs.** No overlay drawn inside someone else's game or window
    (anti-cheat treats that as an attack, and it is one way programs get hijacked). Project Universe
    draws its own notices; every other program gets the computer's own notifications.

## 7. Limits, trade-offs and known gaps

- **Two programs cost a link between them:** the game's connection to the base service (server messages
  passed on, requests to sign) is new code, and what the game shows is held twice, once in each program.
  Chosen anyway (operator's question, 2026-12-14): a crash in the game never takes the tray, chat or
  remaps down, the key never enters the game, and quitting the game gives back all of its memory.
- **`GuiState` is one large struct** built for the game; a tool window must be able to draw its page
  with the world never loaded. Pages that quietly read world data have to say so (`light: false`) or stop
  needing it. Finding out how many is part of rung 2.
- **Anti-cheat** in some games ignores or flags pressed-for-you keys whichever program sends them
  (hardware-customization.md, section 7).
- **Security software** can distrust a program that starts at sign-in and watches keys; being open source,
  off by default and always visible helps, it does not guarantee.
- The person removing the start-up entry with the computer's own tools reads as off, by design.

## 8. What is next: the rungs

### Before rung 1: what the split must settle

**Checked against the code, 2026-12-14.** Splitting one program into two touches more than the tray.
Each of these is decided here, so rung 1 starts on solid ground:

1. **One writer per file.** Today one program saves `config.json` (`AppConfig::save` and `save_soon` in
   `src/config.rs`); with two programs saving it, one would overwrite the other's change. So the base
   service owns `config.json`, `identity.json` and the person's other settings files, and the game owns
   `saves/` and its world files. The game changes a setting by asking the base service over the pipe,
   which writes it and tells every window. Each program writes its own log, named for it: `base.log`
   and `game.log`, each with its `.prev.log` and its crash log (today's `game.log` and `game-crash.log` are
   renamed in rung 1, with everything that reads them: CLAUDE.md, the incident playbook, the MCP link).
2. **A signing policy, because the game can still ask.** Keeping the key out of the game stops a bad mod
   from copying it, but the game can ask the base service to sign. Today about 46 places in the desktop
   code sign something (messages, organisations, votes on the Votes page, market listings, file
   offers, update checks). So the base service signs what the game asks only for the kinds it expects
   from the game (world actions, chat the person typed there) and at a sane rate. Anything with lasting
   weight (a vote, an organisation's decision, a market listing, money, a change to the key card or the
   devices list, recovery) is confirmed in the base service's own small window, which shows what is
   being signed, the way a hardware wallet confirms on its own screen. **This policy lives in code, not
   in a data file:** mods are edits in `data/`, and a mod must never be able to loosen it. The person can
   change it only in the base service's own Settings window. (A deliberate exception to "moddable with a
   text editor", because protecting the person comes first.)
3. **What the split protects against, said honestly.** Two programs are safer than one in every case;
   nothing becomes less safe. The limit here is true of one program just the same: a program already
   running as the person can read the memory of their other programs, so neither design protects the
   key from malware already on the computer. What the split adds is protection from a bad mod or a hole
   inside the game. The one new door is the pipe: it opens only to the person's own account, the base
   service checks that the program connecting is this same `HumanityOS.exe`, and weighty signatures
   still need the person's click in the base service's window (item 2).
4. **The guards count games, not program names.** `scripts/lib/machine-guard.js` treats every
   `HumanityOS.exe` as a game on the one graphics card, and CLAUDE.md's "at most ONE booted HumanityOS
   instance" is checked with `tasklist` (about 60 such checks across `scripts/` and the justfile). After
   the split, the operator's always-running base service would block every rig. So the guards tell
   `--background` from `--play` by the command line, the rule becomes "at most one game", and a rig
   boots its own sandboxed base service with its game. The MCP tools (`game_boot`, the log paths in
   `src/engine/mcp/link.rs`), `just launch-bg`, `just play`, `tray-judge.js` and `boot-lock.js` move
   with it.
5. **Links and notice clicks go to the base service.** `humanityos://` links (`src/links/`) and clicks on
   notices (`src/notifications/clicks.rs`) are handled by the base service, which opens the right tool
   window, or the game when the link is for the game.
6. **The pipe speaks the server's own messages.** The game's network code (`WsClient`,
   `src/net/ws_client.rs`) talks to a server over a WebSocket today. It gains one more way to carry the
   same messages, the pipe, so chat and the rest need no second protocol.
7. **Android stays one program.** The phone build is the same library loaded by Android's NativeActivity
   in one process (`src/android.rs`), with its Java stay-connected service as its base; the split is
   desktop-only, behind a cfg, and the phone works as today.
8. **Where no tray can be shown** (GNOME shows tray icons only with an extension; `src/base/tray.rs`
   `icon_can_be_seen` detects this, and the base service then ends with the game), HumanityOS says so on screen, and the start-menu entry
   per tool and the notices stand in for the tray menu.
9. **Proof of the promise.** Besides tests of the pipe's messages in one process, a rig boots the base
   service and the game, ends the game abruptly, and checks that the tray, a chat window and a call
   carry on: the exact question the operator asked.

### Preparing the code (before rung 0)

The operator, 2026-12-14: "I guess we should have a dedicated source file/folder game vs core? Or at
least just a different .rs? What else should we prep for in the upgrade?" Checked against the code
that day.

**Code homes, with the compiler and a lint keeping them apart.** Folders alone would not stop game code
from calling the key; the project already has the tool that does, the crate plan
(`scripts/crate-layers.json`, read by `scripts/check-crate-layers.js`, which refuses references that
point the wrong way):

| Home | What lives there | May use |
|---|---|---|
| `src/base/` (a new module; the planned crate humanity-base) | The base service: start-up for `--background`, the pipe's server half, the duties, the tray, the tool-window host, the signing policy, and the only code that loads the key | core, protocol, net, gui, dm |
| `src/engine/`, `src/renderer/` and the game crates (terrain, systems, ship, animation) | The game, as today, less what moves to `src/base/` | core, protocol, net, gui, the game crates; **never humanity-base** |
| `src/program.rs` | Reads the command line and starts the base service, the game or the server | everything |
| `crates/humanity-protocol` | The messages on the pipe, beside the server's own | as today |

Today the crate plan puts the program file (`main.rs`) inside humanity-engine, the game's frame, so the
plan changes: the base service and the game become siblings under a thin top that starts either.
`crate-layers.json` gains humanity-base and two rules: the game's crates never reference it, and nothing
outside `src/base/` reaches the code that loads the key (today `src/config/identity_file.rs`, which the
plan places in humanity-gui, and `auto_unlock.rs` in humanity-core; both move into `src/base/`).

**Prep A: the three seams, built inside today's single program first.** The split is mostly safe moving
and wiring if the places where the two programs will meet already exist and every caller already uses
them. Each is a plain refactor that ships on its own and is tested before anything splits:

1. **One way to sign.** Today about 46 places sign directly (the pages for organisations, governance
   and market listings among them). They all go through one signer that takes what kind of thing is
   being signed. In the base service the signer holds the key and applies the signing policy; in the
   game the same signer sends the request over the pipe.

   **Built 2026-12-14 (checked against the code that day).** The signer is the key holder,
   `IdentityKeys` in `src/net/keys.rs`. It lives in the network layer (humanity-net), beside
   `src/net/identity.rs`, not in `src/base/`: both programs share the signer, and the network code
   and the pages take it, while humanity-base sits above them and may not be named by them (a first
   draft put it in `src/base/`, and the crate check refused the module). `src/base/` starts at
   rung 0 with what is the base service's alone. `GuiState::private_key_bytes`
   (raw bytes that about 60 files read and copied) became `GuiState.identity.identity_keys`, and every
   caller, about 125 files with their tests, now asks the holder by name: `sign_chat`,
   `sign_request`, `identify_response`, `sign_object(kind, ..)`, `sign_bytes(kind, ..)`,
   `with_signing_key(kind, ..)`, `dm_keypair`, `file_key(domain)`, `public_key`. Each signature
   names what it is for (the `Signing` kinds: chat, request, sign-in, message, profile, vote,
   organisation, listing, server admin, pass, report), which is what the signing policy will read.
   The holder keeps the 32 bytes behind one shared pointer, wiped when the last copy drops, and
   prints as `IdentityKeys(..)`. Two escape hatches remain, both counted: `secret()` for the code
   that stores the key (the passphrase and PIN sealing, the key store, the recovery shares), and
   `lend_secret(kind, ..)` for 13 protocol-crate builders that still take the bytes (the friend
   pass, the plot permit, the key card, the organisation pass, the moderation action, the profile
   copy); each is retired when its builder takes a signer. `tests/key_holder_lint.rs` holds the line:
   no `private_key_bytes`, no raw-secret primitive or `secret()` outside their homes, and the
   `lend_secret` count only goes down. Not moved yet: the code that loads the key from disk
   (`src/config/identity_file.rs`, `auto_unlock.rs`), which joins `src/base/` at rung 1.
2. **One way to change a setting.** Every write to `config.json` goes through one settings store
   (today `AppConfig::save` and `save_soon`). In the base service it writes the file; in the game it
   asks the base service.

   **Built 2026-12-14 (checked against the code that day).** The store is two methods,
   `GuiState::save_settings` (waits for the disk) and `GuiState::save_settings_soon` (the save
   writer's thread), in `src/config.rs`. The 49 places that each wrote
   `AppConfig::from_gui_state(..).save()` or `.save_soon()` themselves, in 26 files, now call one of
   the two. `tests/settings_persistence_lint.rs` (`every_settings_save_goes_through_the_settings_store`)
   keeps it so: outside `src/config.rs` and test code, no settings snapshot (one named read
   excepted: a rig's light overlay at boot), no `save_at` and no `save_order`. Reads stay as they
   are (`AppConfig::load()` in five places); which program answers them is rung 1's question. The
   identity file (`src/config/identity_file.rs`) and the kept copies (`identity_kept.rs`) are separate
   files with their own writers, and move into `src/base/` with the key loading. Since piece 1b the
   two methods send a merge patch to the base service when one runs (rung 1, "1b, built").
3. **One way to reach a server.** The network code (`src/net/ws_client.rs`) talks through
   one link that can be a WebSocket (to a server) or the pipe (to the base service), carrying the same
   messages.

   **Built 2026-12-14 (checked against the code that day).** The link already existed:
   `WsClient` (`src/net/ws_client.rs`) is the only way the app reaches a server's message socket.
   Its callers see only two channels of JSON frames, and `WsClient::connect_identifying` is the one
   place that chooses how they travel: today a thread running `run_connection` over a WebSocket,
   at rung 1 the pipe as well. `src/net/client.rs` (removed) was the second way: `NetClient`, a WebSocket
   client for game messages that nothing ever built, since game frames come over the chat socket.
   It was removed. `tests/server_link_lint.rs` keeps it so: outside test code, only `ws_client.rs`
   and the two live-video streams (`live.rs`, `live_viewer.rs`, each one video stream to or from
   the relay, not messages) open a WebSocket. A new opener needs a line there, with its reason.
   HTTP was already one client (`src/net/http.rs`, held by `tests/http_client_lint.rs`). Which
   program makes each HTTP request is rung 1's question: the tool pages that call a server's API
   live in the base service.

**Prep B: carve `GuiState`.** It is one struct of about 2,500 lines of fields (`src/gui/mod.rs`, lines 532
to 3011), holding every page's state and the world's HUD together. It is split into one part per area
(chat, calendar, settings, the world's HUD and so on), each marked as the base service's, the game's,
or shared, so a tool window can hold only what its page needs. A refactor worth doing anyway (CLAUDE.md:
the planned pass against needless nesting).

**Carved 2026-12-15 (checked against the code that day):** `GuiState` (`src/gui/mod.rs`) now holds
one field per area, each a struct of its own in `src/gui/areas/<area>.rs`, and code reaches a field
as `state.<area>.<field>` (`state.chat.chat_messages`, `state.shell.active_page`,
`state.prefs.settings`). Every one of the 875 fields moved VERBATIM, with its doc comment and its
default value; no field was renamed and no logic changed. Each area was one commit, its edits made
at the compiler's own error spans ("no field `x` on type `GuiState`") by a script, and each passed
the native check (0 warnings), the relay check and the lints before it was pushed. A new field goes
in the area its page belongs to; a new area only when none fits.

The sort follows each field's doc comment, mostly by its name's first word. Its struct section
comments were no guide (the one headed "voice input prefs" held 118 fields of many kinds). Carving
corrected the paper sort in eight places: `history` is Back and Forward, not chat history
(to the shell); `server_drag` reorders the chat's server rows (to chat); `pending_puts` and
`pending_clipboard_paste` are chat's (DM sends awaiting the server's answer, an image pasted into
chat); the toast and notice queues are the shell's; `pending_theme_save` and `credits` (licence
attributions both programs show) are shared settings; the Music page and its Dev card are a tool
page; the scanner (a person's My code, moving an account) is identity's; the star catalog's
download is the game's, beside the Milky Way glow's (both are the sky's, and their docs said "same
plumbing"); and the one-field wall-screens area folded into the world's, since a struct for one
field is needless nesting. 409 fields are the base service's, 412 the game's, 54 shared.

| Area (`GuiState.<field>`, file) | Program | Fields | What defines it |
|---|---|---|---|
| Identity, unlocking, keys (`identity`) | Base service | 41 | `passphrase_*`, `pin_*`, `identity_*`, `account_*`, the auto-unlock and key-card fields, `recovery`, the scanner |
| Chat, messages, groups, organisations (`chat`) | Base service | 131 | `chat_*`, `p2p_*`, `ws_*`, `dm_*`, `notif_*`, the group and channel dialogs, blocking and reach, reports, uploads, the pass sends |
| Calls and voice (`calls`) | Base service | 25 | `voice_*`, `call_*`, the microphone test, `webrtc` |
| Profile and people (`profile`) | Base service | 41 | `profile_*` (the person's own profile, not the character), `own_profile`, privacy tiers |
| Servers: settings, admin, relay control, host node, backups (`servers`) | Base service | 43 | `server_*`, `relay_*`, `vps_*`, `game_bans` and `game_admin_*` (issued to the server from a tool page), `system_health*` |
| Governance, laws, civilization, donations (`governance`) | Base service | 41 | `governance_*`, `laws_*`, `civ_*`, `donate_*` |
| Market, listings, trades, wallet (`market`) | Base service | 29 | `listing_*`, `wallet_*`, `trades`, reviews |
| Tool pages (`tools`) | Base service | 55 | Tasks, Calendar, Notes, Calculator, Files, Websites, Library, How-to, the Maps page's data, Stuff, Watch (`watch_*`), Music, Testing (`qa_*`) |
| Updates and notices (`updates`) | Base service | 3 | `updater`, the update toast, `notify` |
| The world mirrored each frame (`world`) | Game | 76 | the block the engine writes every frame: vitals, inventory, `game_time`, `weather_*`, `power_*`, `water_*`, `air_*`, `station_*`, `time_*`, the HUD's `show_*`, the sky's downloads, the wall screens' settings |
| Building, the construction editor (`build`) | Game | 107 | `construction_*`, `machine_*`, `showroom_*`, build placing, conduits, rails, `ship_structure` |
| Acting in the world (`acting`) | Game | 58 | `pending_*` (requests the frame takes), crafting, abilities, vendors, equipment |
| People, creatures, talk in the world (`world_people`) | Game | 22 | `npc_*`, `copresence_*`, `livestock_*`, `talk`, `ai_watch` |
| Homes, gardens, farming, mining, vehicles (`homes`) | Game | 39 | `home_*`, `garden_*`, crops, drones, vehicles, `fleet` |
| Characters, the Play picker, saves, skills, quests (`player`) | Game | 26 | `launcher_*`, `characters`, appearance and outfit, `save_slot`, `skills`, `quests` |
| Dev and cheats for the world (`world_dev`) | Game | 84 | `cloud_dev_*` (the F10 sidebar), `cheat_*`, `diag_*`, `screenshot_*`, `studio_*`, the planet tuner, the world's dev overlays |
| Navigation, the page shell, help (`shell`) | Shared | 30 | `active_page`, `history`, `nav_*`, help, toasts and notices, onboarding, the in-game chat strip's mode |
| Settings, controls, sound, the data both read (`prefs`) | Shared | 24 | `settings`, `keybind_*`, `audio_*`, `keymaps`, the theme's save, the credits, the taxonomies both programs read |

A page that reads a game area is not `light` (section 4).
**Prep C: sort `src/engine/`'s files** into the base service's, the game's and both, as a list in this
document, so rung 1's move is one mechanical commit (files moved, no logic changed).

**Sorted 2026-12-14 (checked against the code that day):** 204 working files, test files left out
(they move with what they test), `mcp/` and `screens/` included. The sort follows the table in section 2,
and every file is in exactly one list (checked file by file that day).

- **Base service (33), to `src/base/` at rung 1:** connections, the blocking and safety half that
  touches the socket, the server-side social frames, calls, notices, the tray and the duties.
  `account_erase`, `bg_connections`, `block`, `calendar_notes`, `call_relay`, `choice`, `connection_only`,
  `dm`, `file_transfer`, `frame_net`, `frame_ws_poll`, `frame_ws_poll_offers`, `friend_code`, `group_report`,
  `held`, `key_cards`, `launch_focus`, `mailbox`, `member_rows`, `notify`, `org_chat`, `org_door`, `org_mail`,
  `owner`, `protected`, `put_answer`, `quiet_allow`, `reach`, `reminders`, `report`, `synced_folders`,
  `notice_clicks`, `warnings` (piece 1e moved `tray` into `src/base/tray.rs`, left the clicks on the
  game's notices as `notice_clicks`, and made `tray_window` the game's `event_loop`, counted below).
- **Game (143), staying in `src/engine/`:** the world, its frame stages, the build editor, homes and
  gardens, the simulation, the probes and rigs, the Maps page's world layer (it draws with the 3D
  renderer), in-world screens, world saves, the world's multiplayer (`net_route`, `frame_copresence`,
  `shared_build`, `server_rules`: the game's own world connection) and the dev control link (`ipc`,
  `mcp/`; the base service gets its own when a check needs one). Every `frame_*` stage not listed above or below,
  every `*_probe`, `sim_*`, `home_*`, `map_*` and `screens/*` file, and: `animation`, `boot_ledger`,
  `build_place`, `built_uses`, `capture_find`, `carry_load`, `color`, `crowd_walk`, `death_pack`, `doors`,
  `drone`, `editor`, `editor_storeys`, `feet_ground`, `footing`, `fruiting_tent`, `fungus_mesh`,
  `furniture_detail`, `garden_levels`, `garden_mirror`, `geom`, `household`, `household_world`, `interact`,
  `ipc_parse`, `look_textures`, `low_impact`, `medbay`, `mess_hall`, `mine_tasks`, `mirrors`, `move_check`,
  `movie`, `near_tree_models`, `neighbour_rooms`, `own_home`, `pipe_markers`,
  `planet_build`, `plant_layout`, `plant_pass`, `play_journal_frame`, `plot_gardens`, `practice_view`, `quest_hooks`,
  `rig_walk`, `rig_window`, `room_gi`, `save_slot`, `sfx`, `stock_piles`, `survival_env`, `talk`,
  `tree_card_stage`, `tree_ground`, `verbs`, `wake`, `walk_pace`, `world_hold`, `world_load`, `world_prep`,
  `world_sim`. (`frame_lock` is the camera's lock to a planet, not unlocking: game.)
- **Both (28): split at rung 1 or shared by both programs.** Each program runs its own frame loop and
  draws egui pages, so the frame's machinery is shared: `frame_clock`, `frame_keys` (the world's keys
  are the game's), `frame_mouse`, `frame_prelude`, `frame_ui_paint`, `frame_ui_run`, `frame_vars`, `input`,
  `keybind_capture`, `redraw`, `splash`, `no_gpu`, `quit` (each writes its own before it closes), `mod`.
  Both read the data: `registries`, `registry_reload`, `hot_reload_gates` (world rebuilds are the
  game's). Split by part: `engine_boot` and `state` (carved by prep B: the base service's boot and
  state, the game's); `renderer_slot` (the pages' GPU in both, the world renderer in the game);
  `frame_load_screens` (the network pump to the base service, loading and in-world screens to the game);
  `frame_hud_voice` (the frame counter to the game, the voice keys and the updater to the base
  service); `frame_tail` (screenshots, the play journal and the movie to the game; the settings save goes
  through the store in both); `frame_audio` and `music` (section 2's music row); `fleet` (the server's
  answers to the base service, the backpack's items to the game); `skills_mirror` (the pages read the
  skills the game's world moves); `app_lifecycle` (the phone, one program either way).

The sort is a plan, not a fence: a file that changes job before rung 1 moves to the list that fits.

**Prep D: measure today first.** Memory, processor and video memory of today's program at the Title
screen, in the world, and hidden in the tray, so the split's gain is a before-and-after, not a guess.

**Measured 2026-12-15 (`just measure-footprint`, `scripts/measure-footprint.js`):** one background boot
of the release build at 39c834291 on the operator's PC (i7-8700K, 32 GB, RTX 4070), each state left
20 s and sampled over 10 s. Three runs: at the Title screen they agreed to the megabyte; in the world,
memory within 6% and video memory exactly, while processor (72 to 92%) and the GPU (49 to 58%)
moved with what the view held. The table shows the second. Processor is a share of one core (the PC has twelve); the GPU figure is its busiest engine.

| State | RAM held | Private memory | Processor | Video memory (+ shared) | GPU |
|---|---|---|---|---|---|
| Title screen | 437 MB | 374 MB | 53% | 216 MB (+92 MB) | 0.8% |
| Title, hidden in the tray | 437 MB | 373 MB | 0% | 216 MB (+92 MB) | 0% |
| In the world | 1,200 MB | 3,771 MB | 72% | 2,898 MB (+434 MB) | 58% |
| World, hidden in the tray | 1,200 MB | 3,772 MB | 0% | 2,898 MB (+434 MB) | 0% |

What it says for the split:

- **Hiding stops the work but keeps every byte.** Hidden in the tray, today's program draws no frame and
  uses no processor, but it keeps all its memory: hidden after playing, it still holds 1.2 GB of RAM,
  3.8 GB asked of the system and 2.9 GB of the graphics card's 12 GB. Closing the game as a program of
  its own gives all of that back; the base service's target is under 50 MB.
- **Even the Title screen holds 437 MB and 216 MB of video memory,** because one program loads
  everything both programs need. A tool window holds only its page.
- **The pages draw every frame on a computer** (53% of a core on the Title screen, where nothing
  moves): only the phone draws on change (`src/engine/redraw.rs`, "A desktop keeps drawing every frame,
  exactly as before"). Tool windows use the phone's reactive drawing, which already exists, from
  rung 1.

After rung 1 the same rig measures the base service alone, a tool window, and the game, for the after.

**Prep E: share the checkout safely.** Other sessions edit `src/engine/` and `src/gui/` most days. A
`base` lane in `data/coordination/lanes.json`; the mechanical moves land as one quick commit when
`just lanes` shows nobody mid-edit there; and the session designing the new GUI is told that its pages
become tool windows too, so a page that reaches into the world's state says so (its `light` flag).

### The rungs

One working before many (CLAUDE.md): each rung makes one thing work completely before the next.

0. **The skeleton, measured.** The real `src/base/` module (not a throwaway): `--background` with no
   window, one Chat tool window on the shared device, and one signed round trip over the pipe, each
   measured, so rule 5's budget becomes a measured number before anything is built on it. Also measured:
   how much of the exe only the game uses. One file keeps both programs always the same version; if the
   game-only share is a large part of the first download, a separate game file becomes worth weighing
   for tools first.

   **Rung 0, built and measured 2026-12-15.** `src/base/` is the base service: `mod.rs` (its start: the
   logs, the identity unlocked by the app's own rules, the pipe claimed, then winit's event loop with
   no window, sleeping until a program asks), `pipe_server.rs` (the pipe's server half),
   `tool_window.rs` (a window drawing one page, Chat, on the pages-only GPU, drawn only when egui asks)
   and `cli.rs` (a second launch's commands: `HumanityOS --open chat`, `--close chat`, `--base-stop`,
   `--base-check [N]`, and `--base-selftest`, which Verify's Linux job runs on every push). The pipe's
   messages are `crates/humanity-protocol/src/pipe.rs`; its address and client half, which the game
   will use from rung 1, are `src/net/local_pipe.rs`. The pipe is one person's and one data folder's
   (its name hashes both); on Windows only this account may open it, remote clients are refused, and
   each end checks the process at the other is this account's and this same program; on Linux and
   macOS the socket lives in a folder only this account can enter (the peer's account is checked from
   rung 1). The signed round trip is a pipe check: the asking program sends a nonce, the base service
   adds its own and signs a domain-separated hash of both (`Signing::PipeCheck`,
   `hum/base-pipe-check/v1`), and the asker verifies it, so the check can never be passed off as a chat,
   request or object signature. At rung 0 the base service writes no settings
   (`config::hold_settings_saves`, gone since piece 1b made it the one writer), runs no connection, no tray and no duty; it writes `base.log`,
   `base.prev.log` and `base-crash.log` beside the app's logs (`src/log_files.rs`, where the logger
   moved from lib.rs so both programs set it up the same way). The crate plan gained `humanity-base`
   (`src/base/`, a sibling of the game that the game may not use) and `humanity-app` (`src/main.rs`,
   the top), with cards in `docs/crates/`.

   **Measured** (`node scripts/measure-footprint.js --base`: the release build in the rig's sandbox
   with a throwaway identity seeded into its own config.json, the operator's PC, i7-8700K, 32 GB,
   RTX 4070; each state left 20 s and sampled over 10 s; the Chat window opened and closed over the
   pipe, hidden from the screen; a second run the same morning agreed to the megabyte):

   | State | RAM held | Private memory | Processor | Video memory (+ shared) |
   |---|---|---|---|---|
   | Base service, no window | 21 MB | 10 MB | 0% | none |
   | With the Chat window open | 392 MB | 348 MB | 0% | 184 MB (+92 MB) |
   | After the window closed | 52 MB | 20 MB | 0% | 0 MB |

   The pipe, 50 rounds each, timed by the asking program: connecting 0.57 ms; a ping 0.026 ms (median;
   0.053 at most); a signed round trip 1.7 ms (median; 1.1 to 5.5); verifying it 0.35 ms. The base
   service is ready 75 ms after it starts (206 ms counted from outside, the process start included);
   opening the Chat window takes 1.1 s, 0.77 s of it asking Windows for the graphics adapter.

   **How much of the exe only the game uses** (the release exe's symbols read from its PDB through
   Windows' DbgHelp, each sized by the gap to the next, and filed under the crate and module its
   demangled name is for; a generic instance counts for the type it was made for). The exe is 146 MB:
   104.5 MB of code, 37.5 MB of read-only data (9.3 MB of it files from the repo built in: fonts, maps,
   shaders, the words), 3.7 MB of unwind tables. Of the code, 21.7 MB (21%) is the game's alone: the
   systems 6.0 MB, ship 4.8, the engine 4.7, the 3D renderer 2.3, terrain 0.9, animation 0.8, and the
   game's own screens 2.1 (Play's pages, the HUD, the escape menu, Title, the world's panels). With the
   game's built-in shaders and maps and its image decoders, about 26 MB of the 146 MB. The server a
   person can host from the app is 16.5 MB (16%), the tool pages 9.2 MB, and the rest is shared: the
   GUI's widgets, the network, the protocol, the core, and the libraries both programs draw and talk
   with (wgpu, naga, egui, the media and call code, TLS). The first Windows download is 623 MB (the
   zip of v0.1589.10), so the game-only code is about 4% of it: **one file stays**, and the size is in
   the data, which rung 3 already moves into the game's pack.

   **What it settles, and what it leaves.** Rule 5's budget holds with room to spare (21 MB against
   50), and closing a tool window gives its video memory back at once and nearly all its memory (20 MB
   private after one open and close, against 10 before: the graphics driver's code stays loaded). But a
   tool window does not yet "hold only its page": the Chat window costs 371 MB of memory and 184 MB of
   video memory, nearly what today's whole Title screen holds (prep D: 437 MB and 216 MB). It builds a
   whole `GuiState`, loads the app's config and data, its fonts, and a graphics device of its own;
   where those megabytes go, and what Chat really needs, is rung 2's first job. Left for rung 1: the
   base service's own below-normal priority (rule 8; in the rig the share guard gives it), the peer
   check on Linux and macOS, and the settings it may write. Checked against the code 2026-12-15.

1. **The base service with one duty.** `--background` with no window, the tray icon, the pipe (one
   base service per person, "open the game"), the unlock rules, the Settings section replacing today's
   sign-in switch and tray option, the messages, mentions and calls duty, and the game started as
   `--play`, connected through the base service, never holding the key. The desktop twin of the phone's
   rung A4.

   **Rung 1 in pieces (planned 2026-12-15, checked against the code that day).** Too large for one
   change, so it lands as seven pieces, each one working and pushed before the next, and each keeping
   the app as usable as the day before. The order is set by what each piece needs: the tray's Mute
   writes a setting, so the one writer of `config.json` comes before the tray; the duty needs the
   identity open, so the unlock rules come before the duty; and closing the game keeps notices coming
   only once the duty runs in the base service, so "Closing the window keeps HumanityOS running in
   the tray" was to retire with the duty and the tray (it did, in piece 1e, a piece after the duty).

   - **1a. One launch, two programs.** `HumanityOS --play` is the game, today's app. A plain launch
     (a double-click, the Start menu, `just play`) asks the person's base service to start the game,
     starting the base service first when none runs, and ends. The base service starts the game as
     its own process and keeps a line to it over the pipe (the game connects back as it starts), so a
     second launch brings the running game forward instead of opening a second one. A base service a
     plain launch started ends when the game ends and no tool window is open (keeping it running is
     piece 1e's setting); one started with `--background` by itself keeps running. After an update
     replaced the exe, a launch meets a base service of the old version: with no game running it asks
     it to stop and starts its own; with a game running it brings that game forward (the update applies
     when the person closes it). The game's logs become `game.log`, `game.prev.log` and
     `game-crash.log`, with everything that reads them. The guards count games, not program names: a
     base service and the short commands that talk to it are no game on the graphics card. Every rig,
     `just launch-bg` and the dev tools' `game_boot` start the game directly with `--play`, in their
     sandbox with no base service, until piece 1f needs one (since 1f step 1, 2026-12-16, that game
     starts one for itself there). The game still holds the key here.

     **1a, built 2026-12-15** (checked against the code that day). The plain launch is `src/program.rs`
     and `src/base/cli.rs` `play`; the base service starts the game in `src/base/mod.rs` `spawn_game`
     and keeps its slot (`GameSlot`: the game's process id and its line's queue); the game's side is
     `src/engine/base_line.rs`, which never names `src/base/` (the crate plan), only the pipe's
     messages. Decisions the plan left open, made in the building:
     - *Who may ask what.* The account is the wall: each end checks the other process runs as this
       account (`local_pipe::check_peer`, giving `Peer { pid, same_program }`). Play, Stop, Ping,
       Open and Close come from any of the person's programs (a second copy of HumanityOS, an older
       version after an update); a signature (`SignCheck`) and the game's line (`GameEvents`) only
       from this same program, and the line only for the game this base service started, by process
       id. `Client::connect` still insists on the same program and version; `Client::reach` takes any
       of the person's programs and says which version answered. Windows checks the account
       (`EqualSid`) and the program (its file); Linux the account and the program (`SO_PEERCRED`,
       `/proc/<pid>/exe`); macOS and the BSDs only the account (`getpeereid` names no process), so
       "same program" is assumed there: a known gap, beside the `0700` folder that already keeps
       every other account out.
     - *Across versions.* Another version is answered `OtherVersion` (its version, its process, and
       whether a game runs), then one request of the stable subset (Hello, Play, Stop, Ping and their
       answers, their JSON pinned by `the_stable_subset_keeps_its_shape`), then the line closes. The
       launch stops an older base service with no game (up to 10 s) and starts its own; with a game
       running, or a newer base service, it asks that one to Play.
     - *The game's line* is a long poll: `ToBase::GameEvents` answered when the base service has
       something (`FromBase::Focus` at this piece), so neither side ticks.
     - *Focus.* A plain launch passes how it was made to the game as `HUMANITY_LAUNCH_SHOW` (focus or
       behind; `launch_focus.rs` reads it after the quiet markers and before the parent process,
       which for a base-started game would always read as a script), removes `HUMANITY_TAKE_FOCUS`
       from the game's environment (`tests/focus_optin_lint.rs` allows the removal), and calls
       `AllowSetForegroundWindow(ASFW_ANY)` so the right to come forward travels with it.
     - *Priority (rule 8).* On Windows the base service drops itself to below normal and starts the
       game with the launch's own class, so the game is not slowed by its parent. Linux and macOS
       lower nothing yet (a niced parent cannot hand a child back the normal priority): a known gap.
     - *Ending.* A base service started with `--for-game` ends when its game ends and no tool window
       is open, and gives up 120 s after its start if no launch asked Play.
     - *A launch never fails to open the game:* when no base service can take it, the launch runs the
       game in its own process, as before, and says why in game.log.

     **Measured in the rig** (`node scripts/measure-footprint.js --launch`, the release build of
     v0.1589.11, 2026-12-15): the plain launch ended after 1.0 s, leaving one base service
     (`--background --for-game`) and one game (`--play`), which connected back 14 ms after it started
     and drew its first frame 2.4 s later. Beside the running game the base service held 22 MB (11 MB
     private) and used no processor; the game at its Title screen held 440 MB and 216 MB of video
     memory, as today's program did (prep D: 437 MB and 216 MB), so the split costs the game nothing.
     A second launch ended after 0.8 s and started no second game; the game, closed as a person
     closes it, ended in 0.8 s, and its base service 0.8 s after that, by itself. `--base-selftest`
     passes its new step (another version gets one request). Not covered by the rig, which never takes
     the screen: the running game coming forward on a person's second launch (the line's `Focus` is
     unit-tested; drawing it forward is `event_loop::show`, `tray_window::show` until piece 1e).
   - **1b. One writer of `config.json`: the base service.** The game's settings store
     (`save_settings`, `save_settings_soon`) sends what changed over the pipe, as a merge patch
     (RFC 7396) between what it last sent and its settings now, so a change made elsewhere meanwhile
     (the tray's Mute) is never undone by a whole-file write; the base service applies it, writes the
     file in order and tells the game and every tool window, which take the change. A game started with
     `--play` alone (a rig) writes its own, as today, until piece 1f. (Since 1f step 1, 2026-12-16,
     such a game starts a base service for itself and its settings go through it; only a game for
     which no base service can be started still writes config.json itself, checked against
     `src/engine/base_line.rs` that day.)

     **1b, built 2026-12-15** (checked against the code that day). The merge patch is
     `crates/humanity-core/src/merge_patch.rs` (`apply` and `diff`, every example of the RFC's
     appendix tested); the store is `src/config.rs`; the one writer is `src/base/settings.rs`; the
     game's half is `src/engine/base_line.rs`. Decisions the plan left open, made in the building:
     - *What a program last knew.* Each program's settings carry `SettingsKnown` (in
       `GuiState::prefs`): the file as the program loaded it, moved on by each save and each change it
       takes. A save sends `diff(known, now)` and nothing when nothing changed; a program that never
       loaded (a fresh install skips the load) sends every key, as a whole-file save writes them.
       Known is the file as loaded, not the settings after the start: so the first save after a load
       also writes what the start filled in or changed (a key the file left out; a start-up
       migration's removal, such as a plaintext key taken out of config.json, which must reach the
       file).
     - *Routing.* `config::route_settings_saves` hands a program's saves to a writer: the base service
       routes its own windows' saves to its writer thread in-process (`settings::InProcess`), and the
       game routes its saves over a second pipe connection on a thread of its own, so the frame never
       waits on the pipe; a save that waited for the disk still waits (up to 10 s, then writes here).
       A game that reaches a base service it was not started by routes its saves too (the file must
       have one writer); it gets no line, so it does not take the others' changes (a known gap).
     - *The write.* One thread, in order: read config.json as it is now, apply the patch, keep the
       identity's file if the write would empty it (BUG-443), write it whole (`atomic_write`). A key no
       version of the app knows now stays in the file, where a whole-file save dropped it. Only
       `src/base/mod.rs` may hand the patch-writer to a thread (`tests/settings_persistence_lint.rs`).
     - *Passing it on.* A written change goes to the game on its line (`FromBase::SettingsChanged`)
       unless the game made it, and to every tool window but the one that made it (each window's saves
       carry its window id as their origin).
     - *Taking a change.* The load splits in place: `apply_settings`, every setting into the running
       program, and `apply_start_up`, what only a start does (the play mode's free-resources preset,
       a home pairing's solo start, the identity, the room Chat opens on). `take_settings` runs the
       program's own settings with the patch laid over them through `apply_settings`, so its unsaved
       changes stay; two things a round trip through the file would lose are kept by hand (a mute of
       this session alone, never saved; a saved server removed elsewhere is removed here too, since the
       start only adds). The game's frame then applies the settings as after the Settings page.
     - *The base service going away.* A save the base service does not take makes the game write
       config.json itself again from then on, starting with one whole save of its settings, so a change
       sent and never written is not lost.
     - *The protected setup* keeps its own file, which no patch carries: the game, which loads it at its
       start and holds the Settings page that changes it, still writes it when it changed (a gap rung 2
       closes); no other program writes it. The Chat tool window now loads it, so it keeps to the lock
       (at rung 0 it drew Chat without it).
     - *Who may write.* `ToBase::Settings` is this same program's alone, beside the signature and the
       line, and is not in the stable subset across versions.

     **Measured in the rig** (`node scripts/measure-footprint.js --launch`, the release build,
     2026-12-15): the game's first save, 1.0 s after it started (taking the rig's legacy plaintext key
     out of the file), and the tray's change of a setting were both written by the base service
     (`base.log`: "wrote a change from process ..."), the second in config.json 117 ms after it was
     asked, with a key no version knows still in the file and no config.json written by the game
     (`game.log` has no "Saved config"). The rest of 1a's proof still passes: one base service and
     one game, 23 MB held by the base service beside the game, a second launch starting no second
     game, and the base service ending 0.5 s after the game closed.
   - **1c. The unlock rules.** The base service opens the identity the way the person chose: from the
     keychain for "Remember on this device"; for Quick PIN and Always ask it starts locked, and a small
     tool window asks for the PIN or the passphrase. Locking wipes the key from memory. Unlocked until
     sign-out or restart by default, with the shorter choices offered (the operator's answer 4).

     **1c, built (2026-12-15, checked against the code that day).** `src/base/unlock.rs` holds it:
     - *One holder.* `Held` is the only unlocked copy the base service keeps: the pipe check takes a
       copy for one signature, and every tool window gets a copy (`AppConfig::apply_held`) instead of
       opening the key store again, as rung 0's windows did. The key's holder wipes its 32 bytes on its
       last drop (`src/net/keys.rs`), so a lock drops them all: the held one and each window's
       (`a_lock_leaves_no_copy_of_the_key` counts the holders).
     - *The person's choice.* `open_by_choice` runs the app's own start-up rules
       (`AppConfig::apply_to_gui_state`, whose key opening is now `open_identity`) on a scratch state
       and keeps only the key: at the base service's start, and at each Unlock, from config.json as it
       is then. "Remember on this device" (and a key from before passphrases) opens without asking.
       Quick PIN and Always ask open the unlock window: a tool window (`unlock`, 480 by 520 points)
       drawing the app's own forms (`passphrase_modal::draw`, the PIN form while Quick PIN's sealed copy
       is there, else the passphrase), which closes once its form ends, unlocked or skipped. The same
       forms draw over any tool window page that asks for them (the Chat page's own Unlock), and a key a
       window unlocked is held for every window (`after_window` in `src/base/mod.rs`). The PIN and the
       passphrase never cross the pipe.
     - *Asking.* `ToBase::Unlock { show }` (`HumanityOS --unlock`) answers `Unlocked` or `Opened`
       (`unlock`); `ToBase::Lock` (`HumanityOS --lock`) answers `Locked`. Both are answered for any
       of the person's programs (Unlock shows a window or does what their own choice lets the device do;
       Lock only takes away), and neither is in the stable subset. The tray's Unlock and Lock (piece 1e)
       call the same two.
     - *How long.* `lock_after_minutes` in config.json (0, the default: until sign-out or restart), set
       in Settings, Account, under the choice of how the identity unlocks ("Keep my identity unlocked":
       until I sign out or restart the computer, or for a time I choose, in minutes after the unlock).
       It counts on the wall clock from the unlock (`LockAfter`); while one is set the event loop looks
       at least once a minute, because a wait's timer may not count the time a computer sleeps, so a
       computer that slept past it locks within a minute of waking. A change made in the game or a
       window reaches the base service as piece 1b's merge patch and counts from the same unlock.
     - *Until piece 1f* the game still holds a key of its own and unlocks it itself, so the lock and the
       time reach the base service's copy alone; from 1f the game holds none. A phone runs no base
       service and shows no lock-after row; the website has none either (a page cannot run while closed).

     **Measured in the rig** (`node scripts/measure-footprint.js --launch`, the release build,
     2026-12-15): `--lock` answered in 77 ms and the pipe check then answered Locked; `--unlock`
     opened the identity again in 92 ms, signing with the same public key; a one-minute lock-after
     time chosen in the game reached the base service as a settings change 0.2 s after that unlock,
     and it locked by itself 60.2 s after the unlock. The base service still held 23 MB beside the
     game at 0% processor. (The run's build predates two edits: the list of requests in two tests,
     which the release build does not compile, and the wording of one log line.)
   - **1d. The messages, mentions and calls duty.** The base service runs the connections to the
     person's servers while no game runs (from piece 1f, always, with the game connected through it),
     event-driven (a socket's frame wakes its loop; no tick), and shows the notices; a click on one opens
     the conversation in a Chat tool window. Its switch is Stay connected
     (`notifications.stay_connected`), the setting the phone already has for the same duty.

     **1d in steps (planned 2026-12-15, checked against the code that day).** The code that keeps a
     server connection and turns its messages into notices runs only inside the game's frame: every
     entry point takes the game's whole state (`EngineState`) and sits in `src/engine/`, which the
     base service's crate may not name (the crate plan). Its heart already works on the page state
     alone (`frame_ws_poll::on_frame`, `mailbox`, `call_relay`, the background links' message
     handling), so the steps relabel and narrow, never rewrite or copy:
     1. *The connection code on the page state alone,* with no change in what the game does. The
        notices' candidates and the rule's inputs stay in `engine/notify.rs`; what only the game does
        with a notice (its banner, its mixer, the taskbar's flash) moves to `engine/notify_act.rs`. The
        background links' pump (`bg_connections.rs`) hands back its notices instead of delivering
        them. The active server's per-frame wrapper (`poll_relay_messages`) moves beside the frame's
        network pump, leaving `frame_ws_poll.rs` the router alone, and dialing, the reconnect countdown
        and the room history's fetch become functions on the page state. Those files count as the GUI's
        crate in the plan (`scripts/crate-layers.json`), as the chat-safety files beside them already
        do; at piece 1f, when the game no longer connects by itself, they move to `src/base/`.
     2. *A socket's frame wakes its loop.* `WsClient` calls a waker its process sets once (the base
        service's event loop; the game reads every frame anyway), and its network thread waits on its
        outgoing queue instead of sleeping 5 ms between reads, so an idle link stops waking 200 times a
        second while a message to send still leaves at once. The history fetch's and the sign-in
        puzzle's threads call the same waker when they finish.
     3. *The duty.* Its switch is Stay connected (`notifications.stay_connected` in config.json, off by
        default), the very setting the phone keeps with a foreground service: one concept, one switch,
        shown in Settings > Notifications on a desktop with a desktop's hint. (The plan named a
        `data/base/duties.toml` and a `duties` field; with one duty a list is superfluous, so it comes
        with the second duty.) The base service keeps one page state for the connections, opened with
        the identity it holds, and runs them while the identity is unlocked, no game is running, and
        Stay connected is on or a Chat window is open (src/base/mod.rs `links_wanted`): woken by a
        frame, a click or its earliest timer (a redial, delayed mail to myself, the server's pace, the
        room line's gap, a sound device to close), and at the latest every 15 seconds while connected,
        for the jobs whose waits are their own (an answer awaited for 15 seconds, the key cards'
        30-second sweep): four wakes a minute in place of the 200 a second every idle link cost. **Only one program on the computer keeps
        the connections at a time:** both would write the same per-server message stores, so the base
        service closes its connections the moment it starts a game (or a game it did not start asks
        it for the game's line, which it refuses) and opens them again, from config.json afresh, once
        that game's process has ended. A base service a person started keeps running after its game
        ends while Stay connected is on. Its notices go through the same rule
        (`notifications::decide`) with the person's synced switches, asked of the server they chose;
        a notice's sound plays on the Notifications volume through a sound device opened for it and
        closed a few seconds later; nothing is shown on the screen by a base service a script
        started (a rig logs its notices instead).
     4. *A click opens the conversation, live.* The Chat tool window draws the base service's
        connection state (one owner: the base service lends it to the window for each event and
        frame), so a click on a notice opens Chat on that conversation. While the connections do not
        run, the window draws its own state, which never dials: its Connect says where the connections
        are, where before it opened a socket nobody read.
     5. *The proof* (`node scripts/measure-footprint.js --connections`). A throwaway relay on
        loopback is the rig's server, with Stay connected on. The base service, started alone as a
        script starts it, signs in by itself; a second identity (scripts/second-player.js) mentions it
        in the room and then sends it a contact request, a direct message sealed to its key card, and
        the base service logs a notice for each (a script's start shows and plays nothing). A plain
        launch then starts the game: the base service closes its connections and says how many times
        they ran (woken by frames, not on a tick); once the game has ended, it connects and signs in
        again.

     A call's ring needs the call code, which moves into the base service in piece 1g; until then a
     ring while no game runs makes no notice, and the duty's hint says so.

     **1d, built (2026-12-15, checked against the code that day).** The five steps above, as planned,
     with these choices made while building:
     - *One switch.* Stay connected is the duty's switch on a desktop too, in Settings, Notifications,
       on the card for this computer, with a desktop's hint; it keeps a base service a person started
       running after its game ends.
     - *What wakes it.* A socket hands each frame, and its opening and dropping, to the program through
       `ToApp`, which calls the process's waker (`ws_client::set_waker`); the base service's waker sends
       one `BaseEvent::Wake` at a time. While a link is quiet its thread waits on the outgoing queue,
       5 ms doubling to 100 ms, so a message to send leaves at once; in the game too, where an idle link
       now wakes about ten times a second in place of 200. The soonest timer the connections wait for is
       `GuiState::next_connection_due` (a redial, delayed mail to myself, the server's pace, the room
       line's gap); the base service looks at least every 15 seconds while they run.
     - *A script's base service* (`launch_show()` is not Focus: a rig, a boot check) shows no notice,
       plays no sound and serves no clicks on notices; it logs each notice by kind instead
       (`[Base] a mention notice (started by a script: logged, not shown)`). A launch that starts a base
       service passes it its own show (`HUMANITY_LAUNCH_SHOW`), so a person's double-click makes a
       person's base service.
     - *Two programs and one activator.* Until piece 1f the game and the base service both register the
       notice activator while both run, so a click reaches whichever registered last; the base service
       closes its connections while a game runs, so it raises no notices then.

     **Measured in the rig** (`node scripts/measure-footprint.js --connections`, the release build,
     2026-12-15, evidence `.probe-rig/footprint/runs/connections-20261216-031125`):
     - Started alone, the base service signed in to the relay by itself 0.4 and 0.6 s after it started
       in two runs; in a third it took 26 s, the whole process slow from its first log line (1.8 s
       for a step that took 5 ms in the others, 23 s to read its settings) while another session's
       check of the engine crate (7.7 GB of memory, the build slot's log) ran through it and ended
       10 s later; the base service runs below normal priority (rule 8).
     - Connected and idle it holds 28 MB (14 MB private) and uses no processor (0% of one core over
       10 s): the rung 0 base service's 21 MB plus 7 MB for the connections.
     - The second person's mention became a notice within a second of the relay taking it; the
       contact request, sealed to the base service's key card and opened by its mailbox, within 5.1 s.
     - The connections ran 27 times in 78 s (21 a minute) through the sign-in, both notices and the
       second person walking in the room, never on a tick; the plain launch closed them before the
       game started, and once the game ended (16 s later) they connected and signed in again within
       50 ms.
     - Found by the rig: `--base-stop` got no answer ("failed to fill whole buffer"), the base service
       having ended 3 ms after it was asked, before the program read `Stopping`: a rung 0 race, the
       handler telling the event loop to stop before its answer was out, and a Windows pipe closed
       with an answer unread throws it away. Fixed in the change after this piece: the handler only
       answers, and the pipe's server stops the base service once the program has read the answer
       (`pipe_server::Stopper`).
   - **1e. The tray, the sign-in choice, and Project Universe.** The tray icon is the base service's
     (Play Project Universe, Mute everything, Quit HumanityOS); the game shows none. "Keep HumanityOS
     running in the background" replaces "Closing the window keeps HumanityOS running in the tray", in
     the Settings section "When I sign in" (section 4), with the start-at-sign-in choice writing
     `--background` to the sign-in entry. A crashed game: the tray offers to start it again, the crash
     log one click away; after two failed starts, Start with the simplest settings and Report this
     crash. Where no tray can be shown, it says so and ends with the game. The game's window title, the
     tray, the Title screen and the Crafting page's line say Project Universe (the operator's answer 5).
     - **Steps 1 and 2, built (2026-12-15): the tray in the base service; closing the game quits it.**
       The icon is `src/base/tray.rs`'s; its menu (Play Project Universe, or Show Project Universe while
       the game runs; Open Chat; Unlock or Lock your identity, as it is; Mute everything; Quit
       HumanityOS) is worked out from the state alone (`notifications::tray::Look::menu`, a lib test)
       and each line runs the base service's own handler for the matching pipe request
       (`src/base/mod.rs` `tray_line`), a left click being Play. A rig reaches the same lines with
       `HumanityOS --tray <line id>` (`ToBase::Tray`, answered with `FromBase::Tray`: the icon, whether
       it shows, the tooltip, the menu's line ids). A script's base service makes no icon unless it sets
       `HUMANITY_TRAY=1`, and what its tray opens stays behind (`tray_show`). The game makes no icon and
       never hides: its close button quits it, saved (`src/lib.rs` CloseRequested). Its tray code split
       in two: `src/engine/notice_clicks.rs` keeps the clicks on its own notices until piece 1f moves
       the notices (the dev door renamed `debug/notice_request.json`, the variable
       `HUMANITY_NOTICE_CLICKS`), and `src/engine/event_loop.rs` keeps the loop's wake-up, the
       other-program close and a phone's hidden tick. "Keep HumanityOS running in the background"
       (`notifications.background`, off by default, needs the icon) replaced "Closing the window keeps
       HumanityOS running in the tray" (`close_to_tray`, removed with its words): a base service started
       for the game stays after it only with the switch on and its icon seen (`end_if_done`), and
       turning Stay connected on turns it on too, since on a desktop the base service is what stays
       connected. The tray's Quit asks the game on its line to save and close (`FromBase::Quit`), and
       the base service ends once it has. What only the hidden window ran went with it
       (`chat::leave_all_voice`, the "still running" notice, the dev door's `voice_close`, `menu` and
       `icon`). The rig `just verify-tray` was rewritten for it (two plain launches: the menu, Mute
       everything from it, the close button, staying or ending as chosen, the tray's Play and Quit,
       `taskkill`), and `measure-footprint` lost its two hidden-in-the-tray states, which no longer
       exist.
     - **Step 3, built (2026-12-15): what starts at sign-in.** Settings > Account's switch "Open
       HumanityOS when I sign in to this computer" became "When I sign in to this computer" with three
       choices: Nothing; HumanityOS in the background (the entry starts `HumanityOS --background`, the
       base service alone, which a person's sign-in starts with its icon); HumanityOS, open on the Boot
       page (a plain launch, as before). It stays one row under Boot page, where the operator's laptop
       ask put it, rather than a section of its own: section 4's other rows (the duties, the tray's
       lines) come with the duties file and the tool windows. The start-up entry carries words after
       the program on every platform (`autostart::Entry`, `turn_on(exe, args)`: the XDG `Exec` line, the
       launch agent's `ProgramArguments`, the Windows Run value), each a plain word, and the row reads
       the choice back from them each frame, so the computer's own start-up list stays the only truth.
       With in the background chosen and the icon off, the row says nothing would show HumanityOS
       runs.
     - **Step 4, built (2026-12-15): a crashed game.** The base service waits on the game's process
       (`game_ended`); any exit code but 0 is a crash. While its icon is seen it stays, whatever the
       background setting, and the tray says "Project Universe stopped unexpectedly" and offers Start
       Project Universe again and Open the crash log (`crash_log`: game-crash.log when this run added
       to it, else the run's game.log, in the text editor). After two crashes in a row with no good end
       between, it also offers Start with the simplest settings (`--simplest`,
       `humanity_protocol::pipe::SIMPLEST_ARG`: `engine/low_impact.rs` lays the unlisted `simplest`
       preset of `data/gui/graphics_presets.json` over that run, never saved, the person's frame rate
       and window kept: the rigs' `minimum` drawing settings, Furniture detail at boxes and Garment
       textures at 512, so the downloaded model and texture packs cost the least) and Report this crash
       (the Bugs page in a tool window, `tool_window::BUGS_PAGE`, its title and category filled and Send
       my log open, sharing the connections as the Chat window does, so its Send to... reaches a
       conversation). Not yet: "no mods" (mods are edits in the data folder, with no layer to switch
       off for one run) and the packs that are not pictures (instruments, maps, AI models), which no
       setting turns off; each joins the `simplest` preset once it has a setting. Two
       crashes in a row, not "two failed starts": the first frame is no sign of a good start, since a
       pages-first start draws the Boot page before the world and its graphics, which is where a
       setting breaks it. Where no icon shows, the base service logs it and ends with the game.
       Since 2026-12-23 two crashes in a row also bring Go back to the version before, for a version an
       update put in place that has never ended well ([updater.md](updater.md), Going back to the version
       before): the menu line starts `HumanityOS --way-back`, which asks, and stops the base service on a yes.
     - **Step 5, built (2026-12-15): the game's name.** The game's window title is "Project Universe
       (HumanityOS v<version>)" (`base.game_window_title`), the Title screen's heading Project Universe
       (`base.game_title`), the Crafting page's description "Project Universe, the game in HumanityOS",
       and the tray's lines say it (steps 1 and 2). The rigs' window reader looks for the new title
       (`scripts/lib/window-state.ps1`). in-app-ops.md's row for `--lock` and `--unlock` closed: the
       tray's Unlock and Lock are their in-app control.
     - **Step 6, the proof (2026-12-16, the release build of v0.1589.11 with steps 1 to 5, commit
       acdacaa3f).** `just verify-tray` held all 14 links (evidence
       `.probe-rig/tray/runs/20261216-075412`): the tray's menu whole, Mute everything and Unmute from
       it; the game's close button ended the game saved and the base service stayed (running in the
       background on); the tray's Play started a game that drew its first frame; the game ended by force
       by its own process id stood in for a crash, and after it the base service stayed and offered
       Start again and the crash log, after the second also the simplest settings and Report this
       crash; Report this crash opened the Bugs window; Start with the simplest settings started a game
       with `--simplest`, the lowest graphics laid over, which drew its first frame; the tray's Quit
       ended both, saved; in the second launch (the switch off) `taskkill` without /F closed the game by
       itself, saved, and the base service ended with it; no panic in any log. `measure-footprint
       --launch` (`.probe-rig/footprint/runs/launch-20261216-075530`): the plain launch ended after
       0.6 s, leaving one base service and one game, which connected back 4 ms after it started and drew
       its first frame 0.97 s after that (game.log); the base service held 26 MB (14 MB private) beside
       it at 0% of one core, the game at its Title screen 441 MB and 216 MB of video memory, as at piece
       1a; a setting changed in the game was written by the base service 115 ms later; Lock answered in
       78 ms and Unlock in 94 ms with the same identity, and a one-minute lock-after time locked it by
       itself 60.1 s after the unlock; a second launch started no second game; the game closed in 0.5 s
       and its base service ended 0.4 s after. `measure-footprint --connections`
       (`.probe-rig/footprint/runs/connections-20261216-075743`): the base service alone signed in to a
       throwaway relay on loopback 0.2 s after it started and, connected and idle, held 28 MB (14 MB
       private) at 0% of one core; the second person's mention became a notice as soon as the relay
       took it and their direct message 0.2 s after; the connections ran 27 times in 62.5 s (26 a
       minute), never on a tick; they closed for the game and connected again after it.
   - **1f. The game through the base service, never holding the key.** The game's server link
     (`WsClient`) travels over the pipe to the base service, which passes on the servers' messages
     already opened; the game's key holder becomes a client of the base service, which signs what the
     game asks under the signing policy (item 2 above), weighty signatures confirmed in its own small
     window. Rigs boot a sandboxed base service with their game.

     **1f in steps (planned 2026-12-16, checked against the code that day).** Today the game opens the
     identity itself at its start (`config.rs` `open_identity`), creates and restores it on the Title
     screen (`title.rs`), unlocks it in the passphrase window (`widgets/passphrase_modal.rs`), shows the
     recovery phrase, recovery shares and the device link in Settings (`settings.rs`,
     `settings/recovery.rs`), and uses the held key through `IdentityKeys` (`src/net/keys.rs`): about 30
     signing sites of twelve kinds (`Signing`), 13 file keys for its stores at rest, 12 uses of the
     key for private messages, and 13 builders that still borrow the bytes (`lend_secret`, counted
     down by `tests/key_holder_lint.rs`). The steps:
     1. *Every game has a base service.* A game that finds none at its folder's address (a rig's
        `--play`, `just launch-bg`, the dev tools' `game_boot`, `--play` from a shell) starts one for
        itself (`--background --for-game`, the same exe, folder and environment) and connects to it,
        and a base service with no game takes the first game that asks for the line, watching its
        process as it watches another game's today (`wait_for_exit`); a second game is refused, as
        now. If the base service ends while the game runs, the game starts another and connects
        again. So the rigs keep booting `--play` unchanged, and from step 2 on a game can count on a
        base service; the `--play`-alone path that writes config.json itself goes (no fallback kept).
     2. *The identity's own pages in the base service's window.* Creating an identity, restoring one
        from its recovery phrase, unlocking it (passphrase or Quick PIN), changing how it unlocks,
        showing the recovery phrase, making recovery shares and linking a device are drawn by the base
        service in a window of its own (an Identity tool window), and the game's buttons for them open
        that window. A recovery phrase IS the key, so it is typed and shown only there. The chat
        warning for a message that holds the person's own phrase (`engine/warnings.rs`) asks the base
        service whether the text holds it.
     3. *The game asks for each signature.* `IdentityKeys` takes two forms: held (the base service,
        and the phone, which stays one program) and asked (the game). An asked one carries what is
        public (the public key, the wallet address, the key card's keys) and sends every signature and
        every opening of a private message to the base service on a connection of its own, by kind;
        the file keys of the person's stores at rest come once, by name, when the line opens. That one
        trade-off said plainly: a file key opens only files the game already shows in full, so a bad
        mod holding one reads what it could read on the screen, and can still never sign as the
        person nor open their new mail. A process started as the game refuses to hold the key at all
        (the held form's constructors answer nothing there), and the lint learns it. The lock reaches
        the game: a locked base service answers Locked, and the game shows its locked state from the
        line.
     4. *The signing policy and its window.* In code (`src/base/policy.rs`), never data (item 2 above):
        the light kinds (a chat message, a request to a server, a sign-in, a private message, a pass,
        a report) signed at once, at a sane rate; the weighty kinds (the key card and profile, a vote,
        an organisation's act, a market listing, a server owner's act) shown in the base service's own
        small window in words (what, for whom, on which server) and signed only on the person's click,
        the game's call waiting for the answer on the line, never in a frame.
     5. *The links through the base service.* The game's `WsClient` gains the pipe as a second way to
        carry the same messages (item 6 above): the base service keeps the connections while the game
        runs, passes each server's messages on already opened, sends what the game sends, and is the
        one writer of the per-server stores; the game keeps them in memory to draw.
     6. *Notices and links to the base service.* Only the base service registers the notice
        activator and answers `humanityos://` links; a click meant for the game goes on its line
        (`src/engine/notice_clicks.rs` moves to `src/base/`).
     7. *The proof.* A rig: the game's process never held the key (its log says which form it holds,
        and the refusal of step 3 is unit-tested), a chat message and a direct message signed through
        the base service reach a second person on a throwaway relay, a weighty signature waits for its
        confirmation, and `measure-footprint` measures the line's cost.

     **1f step 1, built 2026-12-16** (checked against the code that day). The game's side is
     `src/engine/base_line.rs` `run`: `reach_or_start` connects to the folder's address and, told no
     base service runs there, starts one with `net::local_pipe::start_base(["--background",
     "--for-game"], launch_show())` (the same exe, current folder and environment, detached; it shows
     as the game does, so a hidden script boot starts a hidden base service) and waits up to
     `START_WAIT` (20 s) for it to answer (`Client::wait_for`, which the shell commands' start uses
     too). The base service's side is `src/base/mod.rs` `game_events`: a game that asks for the line
     while the base service has none is offered to the event loop (`BaseEvent::Adopt`), which takes
     it (`BaseApp::adopt_game`: the slot, the start time, a thread waiting on its process,
     `wait_for_exit`) only when the process asking is the one it names (the pipe's peer), never a
     process another program names; a second game is refused and named, as before. A base service
     started for a game ends once that game has ended and no tool window is open, like a plain
     launch's. If the line drops while the game runs, the game starts or finds another, up to
     `RESTARTS` (3) times in a run, and sends it the whole of its settings (`SettingsKnown::forget`,
     one whole save), so nothing set meanwhile is lost; after that it runs on its own. On Windows the pipe of one that
     ended outlives it for a moment; `local_pipe.rs` `connect` waits until it is gone (2026-12-24, BUG-731). Decisions:
     1. *The exit code of a game taken this way* is read from its process on Windows (`OpenProcess`
        for SYNCHRONIZE and QUERY_LIMITED_INFORMATION, then `GetExitCodeProcess`), so a crash is
        offered for it as for a game the base service started. On Linux and macOS a process that is
        not one's own child gives no exit code: the base service looks every 3 s whether it still
        runs and says its end's cause is unknown (`known: false`, no crash offer).
     2. *A launch never fails to open the game* (1a) still holds: a game for which no base service
        can be started runs on its own and writes config.json itself, through the code the phone
        needs anyway (it runs none). The plan's "no fallback kept" is the rigs' own path, which went:
        a rig's game is now an ordinary game with a base service.
     3. *The rigs needed no change*: `--play` stays their switch, the guards already count
        `--background` as no game, and the rigs' `taskkill /T /F` ends both programs.
     Proof: `base::tests::a_base_service_with_no_game_takes_the_first_that_asks` (seen red with the
     adoption turned off); `just verify-runtime` PASS 3 of 3 vantages, its game starting a hidden base
     service and taken by it 18 ms after; and one sandboxed `--play` boot whose base service was ended
     by force: the game saw it 4 ms later, started another, was connected 115 ms after and sent it
     every setting, and when the game closed normally that base service ended 0.23 s after. The first
     rig boot found a fault in the dev tools instead: every Claude session's bridge
     (`scripts/mcp-server.js`) watches the same rig folder and counted a game's idleness from its own
     last call, so an idle session closed a game another session had booted seconds before ("camera:
     null"); the idle time is now the game's, read from files every bridge sees (docs/ai/mcp.md).
   - **1g. Calls in the base service, and the proof.** Calls and push-to-talk move into the base
     service; the rig of item 9 above ends the game abruptly and checks that the tray, a chat window
     and a call carry on; `measure-footprint` measures the base service, a tool window and the game.
2. **Tool windows, Chat first:** a tool window drawing the Chat page alone, with its memory and graphics
   cost measured against the game. Then the `light` flag across `navigation.json` and the tray's
   Open list, one page at a time.
3. **Tools first: the first download holds HumanityOS without the game** (the operator, 2026-12-14:
   "Yes, tools first"). The program and the data the tool pages read; Project Universe's own data
   (the world, models, textures, shaders, sounds and the data files only the game reads) becomes a
   downloadable pack ([downloadable-packs.md](downloadable-packs.md)), fetched the first time the person
   presses Play, with its size and what it is said before it starts and the tools usable meanwhile.
   The work: mark every entry of the one release list (`scripts/lib/release-files.js`) as tools, game or
   both (a file both read stays in the first download); split the bundle in two; let Play find the pack
   missing and offer it; and keep each later update to the changed files, which the per-file data
   manifest already lists. The Download page and the website say plainly what the first download holds
   and that the game comes on first Play. It serves old or low-powered computers, slow or costly
   connections (the Philippines pilot) and people who only want the tools.
4. **Calendar reminders,** ringing from the base service (organisations rung 3f, 2026-12-14, built the look
   in the app: `src/engine/reminders.rs` moves into the base service as it is), missed ones listed after sleep.
5. **Synced folders as a duty,** paced as today, slower on battery.
6. **A copy of my server's backups,** an in-app switch replacing `backup-relay-from-vps.ps1` and its
   scheduled task, for any server's admin, the last copy's age shown in Settings and on the Backups panel.
7. **Remapped keys and buttons** as a duty (hardware-customization.md), with the opt-in administrator start.
8. **Finishing downloads and updates** after the game closes.

## 9. Ideas beyond the rungs, and decisions that are the operator's

Ideas, not yet chosen:

- **Quiet while I play:** hold notices while a full-screen game has focus and follow the computer's own
  focus settings, letting calls through only if the person chose that.
- **Kind to a laptop:** on battery or a metered connection, sync less often and pause big downloads.
- **Lights as notices:** a keyboard or mouse with lights flashes for a mention or a call
  (hardware-customization.md's lighting rung).
- **A calm health line in the tray:** low disk space, a backup that stopped, a mouse battery running low,
  said once, never nagged.
- **Start-menu entries per tool,** so "HumanityOS Chat" can be pinned to the taskbar like its own app.
- **Quiet on the phone while I am at the computer:** when the base service sees the person using this
  computer, it tells their own other devices (sealed so only those devices can read it),
  and the phone holds its notices until they step away. Presence goes only to their own devices, never
  to a server or other people.
- **Host a server from the tray:** the exe already runs as a relay (`--headless`); a duty could run a
  small HumanityOS server for a family or a village on a computer that is on anyway. Off by default,
  loopback-only until the person opens it to their network, saying before it happens that the computer
  will ask about its firewall.
- **Heavy work when the computer is idle:** large downloads, packs and the server backup copy wait until
  the person steps away, or until the laptop is on mains power.
- **More than one identity on one computer account:** a family sharing one login could switch identity
  from the tray; the base service holds one unlocked identity at a time.
- **The game with fewer rights:** since the game no longer holds the key, it can later run with a
  restricted Windows token (no access to the person's documents outside its own folder), so a bad mod
  can reach even less.

The operator's answers (2026-12-14):

1. **The name a person reads is HumanityOS.** "Base service" stays in the code and the docs; the words
   on screen say "Keep HumanityOS running in the background" (from `en.json` as usual). His words:
   "Yeah, I think HumanityOS is the right call. Calling it Humanity might be confusing for many people."
2. **Two programs, not one.** He asked whether a crash in the 3D world would take down the tray; in one
   program it would, so the game became its own program (section 2). His to overrule.
3. **Retire "Closing the window keeps HumanityOS running in the tray"** in rung 1: "Yes".
4. **Unlocked until sign-out by default, with shorter choices offered:** "Variety. Default until
   sign-out. Like how Steam is always on for me."

5. **The game is titled Project Universe, HumanityOS is the app,** for now: "Let's keep Project Universe
   for now." He proposed it ("We could keep HumanityOS as the core and Project Universe as the game
   title?"). Project Universe was the project's name from 2019 to 2025 and is already the in-story name
   of the game's volunteer programme ([game-setting-and-intro.md](game-setting-and-intro.md), section
   10.3). The dated name check,
   [2026-12-14-project-universe-game-title.md](../reference/findings/2026-12-14-project-universe-game-title.md),
   says "Probably yes, on everything searched", with limits: a weak name (both words are common in game
   marks), four free fan-made VR games on itch.io with the exact title, and anyone could still register
   it first. He also weighed "Astral Projection" and set it aside (an Israeli trance act has used that
   name since 1993, and it names a practice with no scientific support).

   **Where the title appears:** nothing on screen gives the game a name of its own yet; it is "the game"
   inside HumanityOS. The title arrives with rung 1, when the game becomes its own program: its window
   title, the tray's "Play Project Universe", the Title screen, and the few lines that now say "the
   HumanityOS game" (the Crafting page's description in `en.json` and `web/pages/crafting.html` (removed), both gone
   since Crafting folded into Inventory on 2026-12-19),
   all in that one piece of work (CLAUDE.md, names).
6. **Tools first:** "Yes, tools first". The first download holds HumanityOS without the game, and
   Project Universe's data comes after it (rung 3). Built 2027-01-01, by itself from the first start on
   instead of from the first press of Play: [downloadable-packs.md](downloadable-packs.md) section 7.

## 10. What changes with it: documents, tools and words

The split changes facts many documents state. Each is updated in the rung that changes the fact, never
later (CLAUDE.md: fix the doc in the same change):

- **For agents:** CLAUDE.md (Architecture: one exe, three ways to start it, `--background`, `--play` and
  `--headless`; the operator's machine: one game, not one program; the log names), `docs/ai/game-boots.md`,
  `docs/ai/mcp.md`, `docs/ai/release.md` (the bundle split for tools first), `docs/ai/code-patterns.md`
  (signing through the base service), the generated `docs/ai/code-map.md` and the crate cards.
- **Designs:** [gui-architecture.md](gui-architecture.md) (tool windows), [frame-loop.md](frame-loop.md),
  [notifications.md](notifications.md) ("The tray"), [config-and-data-folders.md](config-and-data-folders.md)
  (who writes which file), [platforms.md](platforms.md), [settings-page.md](settings-page.md),
  [in-app-ops.md](in-app-ops.md) (the backup pull's command-line debt closes in rung 6),
  [downloadable-packs.md](downloadable-packs.md), and `docs/reference/cryptography.md` if any key handling
  changes (CLAUDE.md, Cryptography).
- **Status:** FEATURES.md, STATUS.md, the incident playbook ("the game will not start", the log names).
- **For people:** `docs/user/getting-started.md` and `docs/user/ONBOARDING.md`, new how-to guides in
  `data/how_to/humanityos/` ("Open one tool from the tray", "Choose what starts when you sign in"), the
  tour (`data/onboarding/tour.json`), the Download page and website words (tools first), and every new
  word in `en.json` with its hint and any glossary card; then `node scripts/build-library.js`.
- **Tools:** `scripts/lib/machine-guard.js`, `boot-lock.js`, `tray-judge.js`, `platform.js`, the probes
  that check for a running game, the justfile's `play`, `launch` and `launch-bg`, and
  `scripts/lib/release-files.js` (tools first).

## 11. Where to look

- The base service itself (rung 0): `src/base/` (`mod.rs`, `pipe_server.rs`, `tool_window.rs`, `cli.rs`,
  `tests.rs`); the pipe: `crates/humanity-protocol/src/pipe.rs` (the messages) and `src/net/local_pipe.rs`
  (the address and the client); its card, `docs/crates/humanity-base.md`; its logs, `src/log_files.rs`
  `BASE_LOGS`; its measurement, `node scripts/measure-footprint.js --base`.
- One launch, two programs (rung 1 piece 1a): the plain launch, `src/program.rs` and `src/base/cli.rs`
  `play`; the game started and its line, `src/base/mod.rs` (`spawn_game`, `GameSlot`, `game_events`,
  `not_allowed`, `mod priority`); the game's side, `src/engine/base_line.rs`; how the launch was made,
  `src/engine/launch_focus.rs` (`HUMANITY_LAUNCH_SHOW`); who may ask what, `src/net/local_pipe.rs`
  (`check_peer`, `Peer`, `Client::reach`); the proof, `node scripts/measure-footprint.js --launch`; the
  game's logs, `src/log_files.rs` `APP_LOGS` (`game.log`, `game.prev.log`, `game-crash.log`).
- One writer of config.json (rung 1 piece 1b): the merge patch, `crates/humanity-core/src/merge_patch.rs`;
  the store's patches, routing and taking a change, `src/config.rs` (`SettingsKnown`,
  `route_settings_saves`, `take_settings`, `write_settings_patch`, `apply_settings` and
  `apply_start_up`) and its tests, `src/config/settings_patch_tests.rs`; the one writer,
  `src/base/settings.rs`; passing changes on, `src/base/mod.rs` (`pass_on`); the game's sender,
  `src/engine/base_line.rs`; the rule that only the base service applies a patch,
  `tests/settings_persistence_lint.rs`.
- The unlock rules (rung 1 piece 1c): the holder, the person's choice, the form and the lock-after
  time, `src/base/unlock.rs`; holding, locking and the unlock window's end, `src/base/mod.rs`
  (`BaseApp::unlock`, `hold`, `lock`, `after_window`); a window's copy and the forms over a page,
  `src/base/tool_window.rs`; the identity opened at a start, `src/config.rs` (`open_identity`,
  `apply_held`, `lock_after_minutes`); the Settings row, `src/gui/pages/settings.rs` ("Keep my
  identity unlocked"); `HumanityOS --unlock` and `--lock`, `src/base/cli.rs`.
- The page dispatch and second-context drawing: [gui-architecture.md](gui-architecture.md);
  `src/gui/dispatch.rs`, `src/gui/screen_surface.rs`.
- The tray: [notifications.md](notifications.md), "The tray"; `src/base/tray.rs` (the game's close and the
  other-program close: `src/engine/event_loop.rs`).
- Start at sign-in: FEATURES.md, "When I sign in to this computer"; `autostart.rs`, `src/gui/pages/settings/start_at_sign_in.rs`.
- The phone's background service: FEATURES.md, "The native app on Android, rung A4".
- Unlock modes: `crates/humanity-core/src/auto_unlock.rs`; the cryptography table,
  `docs/reference/cryptography.md`, before any change to how a key is held.
- Synced folders: [synced-folders.md](synced-folders.md). Continuous backup: `docs/admin/continuous-backup.md`.
- The remap duty: [hardware-customization.md](hardware-customization.md).

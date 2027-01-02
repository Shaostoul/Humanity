# The dev IPC and the dev MCP endpoint: how scripts and AI sessions drive the running game

**Status (2026-12-11):** built and permanent dev tooling (CLAUDE.md, "Forever development": never
trimmed as cleanup). The file-drop IPC grew one request at a time (the camera request is v0.813's);
since 2026-10-22 every request reader goes through one funnel (`take_request_text`), and the
**dev MCP endpoint** (built 2026-10-22) hands its requests into that same funnel, so the two
cannot diverge. Since 2026-11-20 the showcase verbs that change the simulation are one table
(`engine/verbs.rs`) that the headless runner reads too. **14 request kinds** today (section 2).
Since 2026-12-12 only a **developer's sandbox** runs dropped files (BUG-524, "Who may drop files"
below): a person's own game ignores them.
**Code:** `src/engine/ipc.rs`, `ipc_gate.rs`, `ipc_parse.rs`, `frame_dev_ipc.rs`, `verbs.rs`, `movie.rs`,
`talk.rs`, `tray.rs`, `rig_window.rs`, `map_rig.rs`, `src/engine/mcp/` (`mod.rs`, `http.rs`,
`link.rs`, `protocol.rs`, `tools.rs`, `tools.json`). **Data:** none shipped; the files live in the
game's working folder under `debug/`. **Related:** [mcp.md](../ai/mcp.md) (using the MCP tools:
read it, this doc does not repeat it), [game-boots.md](../ai/game-boots.md) (booting a rig),
[in-world-screens.md](in-world-screens.md) ("Dev IPC", the screen request in depth),
[frame-loop.md](frame-loop.md), [headless-sim-runner.md](headless-sim-runner.md) (the verbs' two
transports).

## 1. What it is for

A rig (a node script under `scripts/` that boots the game in a sandbox and judges what it sees) or
an AI session needs to move the camera, set the time, walk the body, open a page, take a screenshot
and read back the state, with no person at the keyboard. The **dev IPC** (inter-process
communication) does it with files: drop `debug/<kind>_request.json`, the game takes it within a
frame or two, acts, and writes `debug/<kind>_done.json`. The **dev MCP endpoint** serves the same
requests as tools over the Model Context Protocol, on 127.0.0.1 only, for Claude Code.

## 2. How it works

### The funnel

Every reader takes its file through `ipc::take_request_text(path)` (`src/engine/ipc.rs`):

1. **The MCP's door first:** `engine::mcp::take_injected(path)` returns a request the endpoint
   handed in for that path, if any (one atomic load when the endpoint is off).
2. **The file gate** (`engine/ipc_gate.rs`, 2026-12-12): a game that is not a developer's sandbox
   takes no file at all; it leaves the file where it is and says once in game.log why
   (`ipc::ignore_file_request`). "Who may drop files" below.
3. **The folder's watcher:** `RequestWatch` (a `notify` watcher on `debug/`, made on the first
   read) names the files created or changed there; a reader whose file was not named asks the file
   system nothing. The folder is listed in full on start and once a second (`REQUEST_RESCAN`) in case
   Windows dropped an event. With the reuse switch off, every file is checked every frame.
4. **Read and delete:** the bytes are read and the file deleted, so a request runs once. An empty
   file is left for `REQUEST_EMPTY_GRACE` (250 ms) in case its writer is still filling it, then taken
   as `""`. A file that cannot be deleted is not taken at all (a screenshot every frame would fill the
   disk), and the log says so once.

The rigs write each request to a side name and rename it into place
(`scripts/lib/write-request.js`), so the game never sees half a file.

### Who may drop files: the file gate (2026-12-12, BUG-524)

Until 2026-12-12 every game polled these files, the person's own installed game too, from the
folder it was started in (`just play`, `just launch` and the taskbar exe run from the repo root,
so `C:\Humanity\debug` drove the operator's game). His identity sits unlocked in memory once he
has signed in, so any program on the computer, or anything that could put a file in that folder,
could make his game click through its pages (`ui_request`: chat, send, sign), run console lines and
verbs (`showcase_request`), change its settings or quit it (`notice_request`, called `tray_request` until 2026-12-15), ask its AI (`talk_request`),
or photograph and record its pages, with no passphrase asked. The MCP endpoint was gated from its
first day; the file channel under it was not.

**The rule** (`ipc_gate::decide`, unit-tested): a game takes a dropped file only when BOTH hold:

1. `HUMANITY_DEV_IPC` is set (anything but empty or "0"): a developer's launcher asked for it.
   `scripts/lib/game-launch.js` `spawnGame` sets it for every rig (so for the MCP's `game_boot`),
   and `just launch-bg` sets it (`scripts/tests/game-launch.test.js`,
   `scripts/tests/launcher-sandbox.test.js`). A person's game never has it.
2. Its files are a sandbox: portable (`portable.txt`) or a data folder its launcher named
   (`HUMANITY_DATA_DIR`, which every dev launcher sets). So a developer's shell that exported the
   switch still cannot open his per-user game.

**Why not "portable" alone**, the test the MCP uses: portable is also offered to every person at
the first boot (a USB stick install carries a real identity), and `just launch-bg`, the
developer's quick boot that people drop screenshot requests at, is not portable but keeps its own
data folder. The MCP pairs "portable" with its own switch for the same reason.

**Every request is gated, the ones that only read too** (decided 2026-12-12):

| Request | Acts or reads |
|---|---|
| `ui_request`, `screen_request` | acts: synthetic clicks and keys on the app's pages, on an in-world screen |
| `showcase_request` | acts: walk, console lines, enter, time, weather, gameplay level, the map verbs, the picture's pins |
| `camera_request`, `autopilot_request` | acts: moves the camera; enters the world (it refuses a real vault on its own, an older guard) |
| `talk_request` | acts: opens a talk card and asks the AI |
| `notice_request` | acts: the notification settings, a notice and a click on one, the window's close (quits) |
| `window_request` | acts: shows or hides the window (it refuses a game that is not a hidden script boot on its own) |
| `record_request`, `record_cancel` | reads: records the window to a video file |
| `screenshot_request` | reads: a picture of the window, or an offscreen render |
| `remote_players_request` | reads: the player, the other people near them and where, the home's systems |
| `door_points_request` | reads: a dev dump that reveals nothing personal |
| `memory_request` | reads: a dev dump that reveals nothing personal (addresses in the program, and how much was asked for) |

The readers are gated with the actors because a window screenshot or a recording shows the person's
pages as they are (their messages, the Wallet, the recovery phrase on its backup card), the recorder
names the people near them, and an answer written back into the same folder reads the game from
afar when that folder is shared or synced. The dumps that reveal nothing are dev tooling no person
needs. And one rule at the funnel covers a reader added tomorrow with nobody remembering to list it,
where a list of the acting kinds would leave that reader open until someone noticed.

**What still works:** every rig (all boot through `spawnGame`), `just verify-runtime` and
`just probe-sweep` (rigs), `just launch-bg`, `just snapshot` (lib tests: no game, no files), the
MCP endpoint in a rig, and the Dev page's watch mode in the person's own game, whose requests come
through the endpoint's door, not files. A game booted by hand without the launcher ignores files
(game.log says so); set `HUMANITY_DEV_IPC=1` and a sandbox data folder, or use `just launch-bg`.

### The 14 request kinds

Counted 2026-12-11 from the readers in `src/engine/`. "Stage" is the frame stage that polls it
([frame-loop.md](frame-loop.md)); "MCP" is the tool that sends it, or "no" when the endpoint does not
offer it.

| Request (`debug/...`) | Handler | Stage | Answer | MCP |
|---|---|---|---|---|
| `screenshot_request.json` | `ipc::poll_screenshot_request` | 37 `frame_tail` | `screenshot_done.json` and the PNG; width and height ask for an offscreen render | `game_screenshot` |
| `showcase_request.json` | `ipc::poll_showcase_request` | 39 (every frame) | `Showcase:` lines in game.log; the map verbs also `map_done.json` | `game_showcase`, `game_console`, `game_open_page`, `game_map` |
| `camera_request.json` | `ipc::poll_camera_request` | 30 `frame_dev_ipc` | `camera_done.json` (a station park answers a frame or two late, once the station stage has carried the camera through the clock change it asked for, BUG-132) | `game_camera` |
| `autopilot_request.json` | `ipc::poll_autopilot_request` | 30 | `autopilot_done.json` (zero-click world entry) | no (`game_boot` enters through the rig) |
| `remote_players_request.json` | `ipc::poll_remote_players_request` | 30 | `remote_players_done.json`: the recorder's frames (the player, other players, the home's systems) | `game_player_state`, `game_home_state`, `game_request` |
| `door_points_request.json` | `ipc::poll_door_points_request` | 30 | `door_points_done.json` | `game_request` |
| `memory_request.json` `{"pictures": 20}` | `who_asks::poll` | 30 | `memory_done.json` and `memory_asked.txt`, which `scripts/who-asks-for-memory.js` names and sorts | `game_request` |
| `screen_request.json` | `ipc::poll_screen_request` | 30, completed after the screens draw | `screen_done.json` ([in-world-screens.md](in-world-screens.md)) | no |
| `ui_request.json` | `ipc::poll_ui_request` | 30, answered after the frame | `ui_request_done.json`: synthetic pointer events, the F10 and Escape rules and photo mode, on the main egui context | no |
| `same_picture_request.json` | `same_picture::poll` | 37 `frame_tail`, one direction a frame until done | `same_picture_done.json`: one moment drawn seven ways within one frame, held against each other byte for byte (`just same-picture`); the first pictures that differ lie beside it | no |
| `record_request.json` (and `record_cancel.json`) | `movie::poll_request` | 30 | `record_done.json`, or `record_rejected.json` | no |
| `talk_request.json` | `talk::frame` | 30 | `talk_done.json`: the talk card's state, for the ai-talk rig | no |
| `notice_request.json` | `notice_clicks::poll_dev_request`, from `notice_clicks::pump` | stage 31, in the network pump (`frame_net::pump`), and the hidden window's tick on a phone | `notice_done.json` | no |
| `window_request.json` | `rig_window::poll_request` | `event_loop::about_to_wait` | `window_done.json`: a hidden script boot's window shown behind or hidden again | no |

Files the game writes there without a request: `low_impact.json` (the confirmation a low-impact rig
waits for), `mcp_endpoint.json`, `boot_timing.json`, `frame_costs.json`, `room_gi.json`,
`cloud_ref_dump.json`, `bookmarks.json` (F6 location bookmarks) and the probes' reports (`foot_probe.json`, `bed_probe.json`,
`anchor_probe.json`, `shore_probe.json`, `tree_ground.json`, `mirror_probe.json`,
`home_snapshot.json`).

### The showcase request and the verb table

`showcase_request.json` is the busiest kind: one JSON object of string values, each key a verb or a
pin. `poll_showcase_request` takes its keys in a fixed order, so a request naming several runs them
the way it always has:

- **the simulation's verbs** (`verbs::KEYS`: `walk`, `illness`, `gameplay`, `face`, `hold`,
  `console`, `time`, `time_scale`, `weather`, `enter`, `cam`, `spawn_creature`, `attack`) are parsed into `verbs::Verb` and run
  by `engine/verbs.rs`. The headless transport, `HumanityOS --sim verbs -` (`engine/sim_verbs.rs`),
  reads the same verbs as JSON lines on standard input and refuses any key the table does not hold;
- **the picture's pins** (clouds, shadows, the HUD, the field of view, the wind, `music_intensity`,
  ...) and the verbs that read the drawn world (`stand`, `build`, `page`, the `map*` verbs) stay in
  the file drop, windowed only.

A held key (`hold`) and the camera park's grace are timed on the step's clock (`state.clock`), not
the wall clock, so a slow frame cannot cut a walk short.

### The dev MCP endpoint

`src/engine/mcp/` is a small Model Context Protocol server written on `std::net` and `serde_json`
(why not the official SDK: [mcp.md](../ai/mcp.md), "The protocol, and why not an SDK"):

- **Off unless asked, and only in a sandbox** (`mcp::decide`): it starts only when
  `HUMANITY_DEV_MCP=1` is set, the game runs portable (`portable.txt` beside the exe: its own
  throwaway identity and saves), and its server is on this computer. Otherwise it logs why and writes
  the refusal to `debug/mcp_endpoint.json`. If the server later moves off this computer, every call
  is refused.
- **127.0.0.1 only:** `http::bind_loopback` refuses any address that is not loopback before a socket
  exists (so no firewall prompt either); the Host and Origin headers must name this computer; every
  request carries the bearer token written only to the endpoint file. POST only, bounded sizes and
  timeouts, at most 8 connections.
- **A thin call into the IPC:** each tool (`tools.rs`, listed in `tools.json`) builds a request and
  hands it to the funnel through `link::LiveLink::submit` (`mcp::inject`), waits until the game has
  taken it and a frame has run since, then reads the done file or the log. No tool sends a message,
  signs, spends or reaches a server: the showcase verbs that would are refused by name
  (`tools::REFUSED_VERBS`), and the screen and UI requests are not offered.
- `scripts/mcp-server.js` is the stdio bridge Claude Code talks to; it finds the port and token in
  `debug/mcp_endpoint.json`. The tool list and how to start a game: [mcp.md](../ai/mcp.md).

## 3. Data and modding

None shipped. The `debug/` folder is relative to the game's working folder: a rig's sandbox
(`.probe-rig` by default for the sweep), or wherever `just launch-bg` was started from. A
person's own game ignores files dropped in its working folder (the file gate, section 2). A request is plain JSON; the fields of
each kind are in its handler's doc comment in `ipc.rs` (or `movie.rs`, `talk.rs`, `tray.rs`,
`rig_window.rs`), and the camera request's example is in `frame_dev_ipc.rs`.

## 4. Interfaces

- **Callers:** the rigs (`scripts/probe-sweep.js`, `verify-falls.js`, `verify-storeys.js`,
  `verify-copresence.js`, `verify-screens.js`, `verify-live-screen.js`, `photograph-home.js`,
  `make-clips.js`, ...) through `scripts/lib/write-request.js`; `scripts/mcp-server.js` through the
  endpoint; a person by hand (`just launch-bg`, then drop a file; never the operator's own game,
  which ignores it).
- **What it calls:** whatever the request names: the camera and frame lock, the verb table, the
  build console (this session only, never saved), egui's input queue, the renderer's offscreen
  capture, the movie recorder, the talk card.
- **The recorder's JSON** (`ipc::recorder_frame`, `recorder_done`) is one shape for the windowed and
  the headless transports, so a judge reads both alike.

## 5. Rules that must stay true

- **One funnel:** every reader takes its file through `take_request_text`
  (`every_request_reader_takes_its_file_through_take_request_text` in `ipc.rs` lists the readers and
  fails one that reads its file another way; `every_file_naming_a_request_reads_it_through_the_funnel`
  in `ipc_gate.rs` sweeps all of `src/` for a file that names a request and reads it elsewhere).
- **The file gate stands in the funnel, after the MCP's door:** only a developer's sandbox takes a
  dropped file (`only_a_developers_sandbox_answers_dropped_files`), a person's game leaves every kind
  alone and a sandbox takes it (`a_persons_game_leaves_a_dropped_request_alone`), the log names each
  ignored file once (`a_refusing_game_names_each_ignored_file_once`), and the endpoint's requests
  still reach a refusing game (`the_live_link_goes_through_the_ipc_funnel_and_waits_a_frame`).
- **One verb table, two transports, one recorder** (`tests/frame_split_lint.rs`,
  `the_verbs_two_transports_run_one_table_one_release_and_one_recorder`); the poll takes the verbs in
  `verbs::KEYS` order (`the_showcase_poll_takes_every_verb_in_order` in `verbs.rs`).
- **The MCP and the game agree on names:** every tool has a handler and back
  (`every_listed_tool_has_a_handler_and_back`), and every request the tools send is one the game
  polls (`the_tools_name_the_requests_the_game_polls`, `src/engine/mcp/tests.rs`).
- **Loopback, sandbox, token** for the endpoint (its tests, `just test-lib engine::mcp`); the bridge
  adds only `HUMANITY_DEV_MCP=1` and `HUMANITY_FRAME_COSTS=1` to a boot, never a focus switch.
- **The rigs' determinism pins cannot be bypassed** (`tests/rig_pin_lint.rs`).
- **Never trimmed as cleanup**, and every new reuse here obeys the reuse switch (the watcher does).

## 6. Limits and known gaps

- **No catalogue in one place** until this table: the fields of each kind live in its handler's
  comments. A new kind must be added here by hand.
- **A developer's sandbox answers any program on the computer:** the file gate (section 2) keeps
  the files away from a person's game, not from a rig's; a rig's identity is a throwaway, so that is
  the trade. The gate also does not stop a program already running as the person from reading their
  screen by other means; it closes the door this tooling opened.
- **A refusing game still watches its `debug/`** (the watcher made on the first read, as before),
  so that it can say once why a file was ignored.
- **The picture's pins and the drawn-ground verbs are windowed only** until the planet's ground is
  the simulation's (increment 6 of the runner). Save and fast-forward are not verbs yet.
- **`game_goto_vantage` replays a vantage without the sweep's judges**, and the room GI table needs
  `HUMANITY_FRAME_COSTS=1` at boot ([mcp.md](../ai/mcp.md), "What is not done yet").

## 7. What is next

Written plans: [mcp.md](../ai/mcp.md), "What is not done yet" (the admin console's action registry
exposed as two tools; one vantage module shared by the sweep and the MCP);
[headless-sim-runner.md](headless-sim-runner.md) increment 6 (the planet's ground in the
simulation, so the planet verbs run headless) and increment 8 (a windowed run's inputs replayed
headless); its transport section also lists save and fast-forward among the verbs to come.

**How to add a verb or a request kind:**

- **A verb that changes the simulation:** a `Verb` variant, its key in `verbs::KEYS` at the place
  the poll takes it, its parse and its `apply` in `engine/verbs.rs`; both transports get it.
- **A picture pin or a windowed-only verb:** a `grab("<key>")` block in `poll_showcase_request`,
  logging a `Showcase: <key> ...` line a rig can read.
- **A new request kind:** a `poll_<kind>_request` that reads through `take_request_text`, writes
  `debug/<kind>_done.json`, and is called once a frame from the stage where its data is fresh
  (usually `frame_dev_ipc.rs`); add it to the readers' test list and to the table above.
- **To offer it as an MCP tool:** an entry in `tools.json` and a row in `HANDLERS` (`tools.rs`), a
  thin call through `GameLink::submit` ([mcp.md](../ai/mcp.md), "Adding a game tool"). Anything that
  would send, sign, spend or reach a server goes on `REFUSED_VERBS` or is not offered.

## 8. Where to look

- `src/engine/ipc.rs`: the funnel (`take_request_text`, `RequestWatch`), most handlers, the
  recorder, the screenshot executor.
- `src/engine/ipc_parse.rs`: the requests' parsers.
- `src/engine/frame_dev_ipc.rs`: the per-frame polls.
- `src/engine/verbs.rs`, `sim_verbs.rs`: the verb table and the headless transport.
- `src/engine/movie.rs`, `talk.rs`, `tray.rs`, `rig_window.rs`, `map_rig.rs`: the other kinds.
- `src/engine/mcp/`: the endpoint (`mod.rs` the start and the funnel's door, `http.rs` the
  loopback listener, `protocol.rs` the protocol, `tools.rs` and `tools.json` the tools, `link.rs`
  the seam, `tests.rs`).
- `scripts/lib/write-request.js`, `scripts/mcp-server.js`: the other side.

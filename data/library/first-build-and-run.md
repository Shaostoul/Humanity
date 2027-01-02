# Your first build, and running HumanityOS from it

**Checked against the code 2026-12-11.** Step 2 of the contributor path ([README.md](https://github.com/Shaostoul/Humanity/blob/main/docs/contributor/README.md)).
Before this: [setup-windows.md](/library#setup-windows) or [setup-linux.md](/library#setup-linux). Next:
[dev-loop.md](/library#dev-loop), which says which check to run for which change.

When you finish you will have built the desktop app from your copy of the code, started it without
touching your own HumanityOS profile, read its log to see that it worked, and run a server (the
relay) and the website on your own computer, reachable from nowhere else.

Commands are typed in a terminal at the root of the checkout (Git Bash on Windows). A **recipe** is a
named command in the repository's `Justfile`, run as `just <name>`.

## Recipes that are not for you

Some recipes look like the obvious ones and are not:

- **`just release` raises the version number, and nothing else does** (it runs
  `scripts/bump-version.js`, which rewrites the version in `Cargo.toml`, `Cargo.lock` and the
  website's version stamps), and
  `just tag` makes the release. Version numbers belong to the operator's releases; a pull request
  that changes them collides with his.
- **`just play` and `just launch` bring the app to the front and take the keyboard.** They are the
  operator's own way to start his game.
- **`just deliver` copies the build into the checkout's root** as a numbered archive and as the copy
  the operator's taskbar starts (`scripts/archive-build.js`). You do not need it.

What you use instead is below: plain `cargo build` and `just launch-bg`.

## Step 1. Build the desktop app

```bash
cargo build --features native --release
```

`native` is the feature set of the full desktop app (the default; the other two are `relay`, the
server alone, and `wasm`). `--release` builds the optimised program that `just launch-bg` starts:
`target/release/HumanityOS.exe` on Windows, `target/release/HumanityOS` on Linux and macOS.

**How long:** the first build compiles about 700 dependency crates, then the workspace's own crates,
then the main crate. On the project's main PC (6 cores, 12 threads, 32 GB) the main crate's release
compile alone took about 11 minutes (643 s, from the build slot's own record of that PC on
2026-12-10), and the dependencies come before it. Plan for half an hour or more the first time (an
estimate), longer on a smaller computer. Later builds compile only what changed.

**Memory:** that release compile peaked at about 9 GB. The build slot (step 8 of
[setup-windows.md](/library#setup-windows), step 6 of [setup-linux.md](/library#setup-linux)) holds a compile
back while free memory is short and prints why, on lines starting `[build-slot]`. A build that sits
on those lines is waiting, not hung; `just build-slot-status` shows the queue.

**What you should see:** cargo ends with ``Finished `release` profile [optimized] target(s) in``
and the time, and the program above exists.

Only want to know whether it compiles? `just check` (`cargo check --features native`) type-checks
the same code without producing a program, in a fraction of the time.

## Step 2. Check that no other HumanityOS is running

Run at most **one** HumanityOS at a time. Each copy is a full graphics renderer even in the
background, and on the operator's PC three at once slowed the whole computer
([../ai/game-boots.md](https://github.com/Shaostoul/Humanity/blob/main/docs/ai/game-boots.md), "One GPU, one instance"). Two copies would also write
the same log file. `just launch-bg` does not check for you, so look first:

```bash
tasklist | grep -i humanityos      # Windows (Git Bash)
pgrep -af HumanityOS               # Linux and macOS
```

**What you should see:** nothing. If a copy is running, close it first (step 6). The `grep -i` form
matters on Windows: it also finds a numbered archive such as `v0.1589.7_HumanityOS.exe`, which an
exact-name filter misses.

## Step 3. Start it with `just launch-bg`

```bash
just launch-bg
```

The recipe (`Justfile`, `launch-bg`) does three things:

1. **Refuses a stale build.** `scripts/check-fresh-exe.js` compares a fingerprint of the files
   compiled into the program (the `FINGERPRINT_INPUTS` list in `build.rs`: `src/`, `crates/`,
   `assets/shaders/`, the Cargo files and a few data files) with the same files on disk. If you have
   edited one since the build, it stops and prints the fix. Use its first line,
   `cargo build --features native --release`; its second, `just deliver`, also archives it as the copy `just launch` starts.
2. **Copies the fast shader compiler beside the program** (`scripts/dxc-beside-exe.js`): the DXC
   pair you put in the checkout ([setup-windows.md](/library#setup-windows), step 9). Without the pair it
   prints a `WARNING: shader compiler` line and starts anyway. On Windows that means a slower start;
   on Linux the warning is harmless, since Linux never uses that compiler
   ([setup-linux.md](/library#setup-linux)).
3. **Starts `target/release/` with three settings.** `HUMANITY_DATA_DIR=target/dev-data` keeps all
   its data (settings, identity, saves) in a sandbox inside the build folder, never in your own
   HumanityOS profile. `HUMANITY_NO_FOCUS=1` starts it behind your other windows without taking the
   keyboard. `HUMANITY_NO_HANDOFF=1` makes it run exactly this program, never a newer copy it might
   find.

What you then see depends on the system:

- **On Windows the window is hidden completely**: no window on screen, no taskbar button, no
  Alt+Tab entry. Every frame is still drawn (`src/engine/rig_window.rs`: a script's quiet start is
  hidden so test runs never cover the screen). That suits a check that reads only the log. **To see
  and use the app**, start it like this instead:

  ```bash
  HUMANITY_RIG_VISIBLE=1 just launch-bg
  ```

  The window then opens behind your other windows with a taskbar button; click it to bring it
  forward.
- **On Linux the window shows normally**: a test window cannot be hidden there yet.

Either way the app starts **silent**: sound turns on the first time you click into its window
(`src/engine/launch_focus.rs`). The terminal stays busy until the app closes, so use a second
terminal for other commands.

Do not start the development build by double-clicking it in Explorer. That opens it in front, but
without the recipe's settings: it uses your real data folder (`%APPDATA%\HumanityOS` on Windows),
the one your own HumanityOS uses.

## Step 4. The first start

A new sandbox starts with the first-run screens (`src/gui/pages/title.rs`):

1. **The language.** Pick one and press Continue.
2. **"Where should HumanityOS keep your files?"** Choose **"My user folder (recommended)"**. Under
   `just launch-bg` the "user folder" is the sandbox, `target/dev-data`, so nothing lands in your
   real profile. Do not choose **"Next to the app (portable)"**: it writes a `portable.txt` beside
   the program in `target/release/` and from then on keeps everything there, logs included, ignoring
   the sandbox setting (`choose_portable` in `crates/humanity-core/src/storage.rs`). If you chose it
   by mistake, delete `target/release/portable.txt` and the `data` folder beside it, then start
   again.
3. **The welcome, the server and your identity.** At the server step, either press
   **"Skip (stay offline)"**, or start the local relay first (step 7) and type
   `http://127.0.0.1:3210`. With the field left empty, Connect uses the official community server,
   `united-humanity.us`, the live one. The identity you make here lives only in the sandbox: a
   development identity, not your real one.

`cargo clean` deletes `target/`, the sandbox with it, so the next start shows these screens again.
To see them again without rebuilding, delete `target/dev-data`.

The app reads its game data straight from the checkout's `data/` folder, not from a copy (the run
log says so: step 5), so a data edit shows the next time the data is loaded, without a rebuild. When
that is (live, on entering the world, or on restart) is in [dev-loop.md](/library#dev-loop).

## Step 5. Read the log

The app writes `game.log` in its logs folder (`log_dir` in `src/log_files.rs`):

| System | Logs folder |
|---|---|
| Windows | `%APPDATA%\HumanityOS\logs` (in Git Bash: `"$APPDATA/HumanityOS/logs"`) |
| Linux and macOS | `~/.local/share/HumanityOS/logs` |
| A portable start | `logs` beside the program |

`HUMANITY_DATA_DIR` does **not** move the logs: a sandboxed start and your own HumanityOS write the
same folder. Each start renames the previous `game.log` to `game.prev.log`; a crash also writes
`game-crash.log` there. The same lines are copied to the terminal's error output (`LogTee` in
`src/log_files.rs`), but `game.log` is the place to read them.

```bash
grep -n "starting =====\|Data directory\|shader compiler\|first frame drawn\|window: \|\[Audio\]" "$APPDATA/HumanityOS/logs/game.log"
```

(On Linux, replace the path with `~/.local/share/HumanityOS/logs/game.log`.) The lines that mean it
worked, in the order they appear:

| Line | What it means |
|---|---|
| `===== HumanityOS v0.1589.7 starting =====` (your version) | This run began; the version is the one in `Cargo.toml` (`src/lib.rs`) |
| `Data directory (repo, full): .../data` | It reads the checkout's live `data/` folder (`src/lib.rs`) |
| `DX12 shader compiler: DXC (...)` | Windows only: the fast shader compiler was found. `FXC` instead means the DXC pair is missing ([setup-windows.md](/library#setup-windows), step 9); it still works, slower. Linux has no such line |
| `window: hidden from the screen ...` | Windows, plain `just launch-bg`: the window is hidden on purpose (step 3) |
| `[Audio] off: this instance was launched in the background by a script ...` | Silent until you click into the window (step 3) |
| `[Boot] first frame drawn N ms after the window opened ...` | The first picture was drawn: the app is up (`src/engine/redraw.rs`) |

A line containing `PANIC` means it crashed; the same text is in `game-crash.log`.

## Step 6. Close it

- **A window you can see:** close it as usual.
- **The hidden window on Windows:** from another terminal,

  ```bash
  taskkill //IM HumanityOS.exe
  ```

  Without `//F` first, so the app is asked to close and saves. Only if it is still running about 15
  seconds later, add `//F` to force it. (Git Bash needs the double slash.)

## Step 7. Run a local server (the relay)

The relay is the server that chat, profiles and federation talk to, the same program as the app
started with `--headless`, built with only the server's feature set.

```bash
just run-relay
```

The recipe runs `cargo run --features relay --no-default-features -- --headless` with two settings:
`BIND_ADDRESS=127.0.0.1`, so only your own computer can connect (and Windows asks no firewall
question for every new build), and `HUMANITY_DEV_LOOPBACK_NAMES=1`, so the relay accepts being
addressed as `127.0.0.1:3210` (`src/relay/audience.rs`), and `PUBLIC_HOSTS`, so you can also sign in
through the website preview below, on port 8099. The first run compiles it: a debug build
with different features from step 1, so it takes a while the first time.

**What you should see** in the terminal:

- `===== HumanityOS relay v... starting =====`, then `Humanity relay listening on 127.0.0.1:3210`.
- Three warnings, **expected on a local server**: `SERVER_NAME not set`, `API_SECRET not set` and
  `WEBHOOK_SECRET not set`. Those settings matter only on a public server.
- A block headed `SERVER OWNER SETUP: this server has no owner yet.` with a claim code. It is for
  this local server only; you can claim it from the desktop app if you want to try the owner's
  pages.

Check it from a second terminal, or open the address in a browser:

```bash
curl http://127.0.0.1:3210/health
```

The answer starts `{"status":"ok"`. The relay keeps its database in `data/relay.db` and writes a few
more files beside it (key files, `data/held/`, `data/owner-claim-code.txt`, among others);
`.gitignore` covers them, so they never reach a commit. Stop the relay with Ctrl+C. To start over with an empty server, stop it and
delete `data/relay.db`.

## Step 8. Run the website locally

The website (`web/`) is plain HTML, CSS and JavaScript with no build step: edit a file and reload
the page. There is no recipe for serving it; the preview server mirrors the live site's routing:

```bash
node scripts/preview-server.js
```

It listens on `http://127.0.0.1:8099` (only your computer). Without a relay, pages that need the
server show their empty or offline state, which is enough for layout work. To use the chat and the
other live pages against the relay from step 7, name it, with the port first:

```bash
node scripts/preview-server.js 8099 --api http://127.0.0.1:3210
```

**What you should see:** `preview server on http://127.0.0.1:8099`, and with `--api` a second line
saying `/api`, `/health` and `/ws` are passed to `http://127.0.0.1:3210`. The chat is at
`http://127.0.0.1:8099/chat`. A tip from the script's own comments: `127.0.0.1:8099` and
`localhost:8099` keep separate browser storage, so two tabs, one on each, are two different people
talking through your one relay.

Never edit `app/web/`: it is a generated copy of `web/` that nothing serves (`app/web/README.md`).

## If it goes wrong

- **`just launch-bg` says `NO BINARY`.** There is no release build yet: step 1.
- **`just launch-bg` refuses with `WRONG TREE`, two fingerprints and a list of files.** You changed
  compiled-in code since the build: rebuild with `cargo build --features native --release`. If the
  rebuild leaves the same fingerprint, the refusal's own advice applies: touch `build.rs` and build
  again.
- **Nothing appears after `just launch-bg` on Windows.** That is intended (step 3). Use
  `HUMANITY_RIG_VISIBLE=1 just launch-bg`, or read the log (step 5).
- **The first start takes minutes, with the window "not responding" (Windows).** The fast shader
  compiler is missing and the app is compiling its shaders with FXC; the log says `FXC`. Put the DXC
  pair in the checkout ([setup-windows.md](/library#setup-windows), step 9).
- **No first-run screens: it went straight to the app.** Something is already in the sandbox or
  beside the program (an earlier run, a `target/release/data` folder or `portable.txt`). Delete
  `target/dev-data`, and `target/release/data` and `target/release/portable.txt` if they exist.
- **No sound.** Click into the window once (step 3).
- **The app seems slow, or the log has lines from two runs mixed.** Two copies are running: step 2.
- **`just run-relay` stops with "Cannot listen on 127.0.0.1:3210".** Another program, usually an
  earlier relay, already uses port 3210: stop it (Ctrl+C in its terminal).
- **The website's chat never connects.** Start the preview server with `--api` (step 8), and check
  the relay answers its health check (step 7).
- **The server step says "Could not reach ...".** The relay is not running, or the address is not
  exactly `http://127.0.0.1:3210`.

Next: [dev-loop.md](/library#dev-loop).

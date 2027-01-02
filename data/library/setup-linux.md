# Setting up a Linux computer to build HumanityOS

**Checked against the code 2026-12-16** (the one-step way: `scripts/install-linux.sh`), and step 3
(Node.js) 2026-12-21. Step 1 of the contributor path
([README.md](https://github.com/Shaostoul/Humanity/blob/main/docs/contributor/README.md)) for Linux, with a short note on macOS at the end: the tools, the code and
the one-time setup. Next: [first-build-and-run.md](/library#first-build-and-run). On Windows, read
[setup-windows.md](/library#setup-windows) instead.

When you finish you will have the compilers and the two system libraries the desktop app links,
Rust at the exact version the project pins, Node.js 26, `just` (the project's command runner), a
copy of the code, and the build slot that makes compiles take turns for memory.

## What you need first

- **A Debian-based distribution: Debian, Ubuntu or Linux Mint.** The commands below use `apt`. The
  release build for Linux is made on Ubuntu 22.04 (`.github/workflows/build-desktop.yml`) and the
  checks run on GitHub's newest Ubuntu image (`.github/workflows/verify.yml`). On another
  distribution, install the same packages under its own names (a suggestion: nothing in the repo
  tests that).
- **Memory:** one compile of the main crate peaks near 10 GB on the project's main PC
  ([../ai/builds.md](https://github.com/Shaostoul/Humanity/blob/main/docs/ai/builds.md), "The machine"). 16 GB or more is comfortable; with less it
  works, slowly.
- **Disk:** about 2.5 GB for the checkout and its history, plus 8 to 10 GB for the build folder
  `target/`, which cargo never prunes, plus cargo's download cache in your home folder.
- **A graphics card with a working Vulkan driver**, to run the desktop app. Building needs none. On
  Linux the app asks for Vulkan first and falls back to OpenGL (`backend_passes` in
  `src/renderer/gpu_choice.rs`); the 3D world needs a real graphics card with the standard limits
  (`world_drawable` in the same file). NVIDIA cards use NVIDIA's own driver (on Mint: Menu >
  Administration > Driver Manager); AMD and Intel graphics use the Mesa driver the distribution
  ships (on Ubuntu, the package `mesa-vulkan-drivers`).

### The one-step way: `scripts/install-linux.sh`

One script does every step below for you (2026-12-16): `bash scripts/install-linux.sh --develop`,
or, before you have the code, the one line of the beginner guide
[../user/install-linux.md](/library#install-linux), which starts on a Windows PC with no Linux
experience at all and answers 2 at the script's question. Besides steps 1 to 7 it installs the
released game in your menu, the GitHub CLI and the hourly build-folder guard, asks before installing
Claude Code (optional, never required), and ends with `just doctor`. It skips whatever is already
done, so it can run again, and `bash scripts/install-linux.sh --check` only prints what your
computer has (processor, memory, free disk, the graphics driver, the Vulkan device) and changes
nothing. It knows `apt` only; this page is how to do each step by hand, on any distribution, and
why each one is there. The script's `--dev-box` adds the operator's development laptop (an SSH
server, awake with the lid closed on mains power): [../ai/linux-dev-box.md](https://github.com/Shaostoul/Humanity/blob/main/docs/ai/linux-dev-box.md).

## Step 1. Install the system packages

```bash
sudo apt-get update
sudo apt-get install -y build-essential pkg-config cmake clang git curl ca-certificates unzip \
  libasound2-dev libudev-dev libfontconfig1-dev vulkan-tools
```

This is the install script's development list (`scripts/install-linux.sh`, step 3), less what it adds for the
game and the guard (Vulkan's loader, the Mesa drivers, `pciutils`, `cron`). Its comments say why:
`build-essential`, `pkg-config`, `cmake` and `clang` are the compilers and the C parts of some
crates (SQLite is compiled into the app: `rusqlite` with its `bundled` feature in `Cargo.toml`);
`libasound2-dev` (sound) and `libudev-dev` (devices) are the two libraries the desktop build itself
needs, the only two the release build installs on GitHub's Ubuntu image; `libfontconfig1-dev` is
for the font lookup crate; `vulkan-tools` gives you `vulkaninfo`, to see the graphics card.

**What you should see:** `apt` finishes without errors, and `vulkaninfo --summary` names your
graphics card under `deviceName`. If it finds no device, the app cannot draw until the driver is in
(above).

## Step 2. Install Rust through rustup

rustup is Rust's installer and version manager. You do not choose a Rust version: the project pins
one in `rust-toolchain.toml` (1.100.1 on 2026-12-11), and rustup uses exactly that one whenever you
run `cargo` inside the checkout. So install rustup with no toolchain of its own, as the install script
does:

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y --default-toolchain none --profile default
. "$HOME/.cargo/env"
```

The second line puts `cargo` and `rustup` on this terminal's PATH; new terminals get it by
themselves.

**What you should see:** `rustup --version` prints a version. (`rustc` does not work yet: step 4
installs the pinned version.)

## Step 3. Install Node.js 26

The project's tools, checks and test rigs are Node scripts. The project pins one Node version, in the
file `.node-version`: 26.15.1 on 2026-12-21, the version CI runs the rig tests with. The install
script installs the newest Node 26 from NodeSource's package source, and so does this:

```bash
curl -fsSL https://deb.nodesource.com/setup_26.x | sudo -E bash -
sudo apt-get install -y nodejs
```

Any other way to get Node 26.15.1 or a newer 26 works as well.

**What you should see:** `node -v` prints `v26.15.1` or a newer `v26`.

**If you already have Node 24,** everything still runs on it, but install Node 26 anyway. Node 24, and
Node 26 before 26.15.1, can now and then hang at the very end of a script, after its last words,
mostly while the computer is busy. The fault is in Node itself
([nodejs/node#64274](https://github.com/nodejs/node/issues/64274)).

## Step 4. Get the code and the pinned Rust

Any folder works; the install script uses `~/Humanity`.

```bash
git clone https://github.com/Shaostoul/Humanity.git ~/Humanity
cd ~/Humanity
rustup toolchain install
rustup default "$(sed -n 's/^channel *= *"\(.*\)"/\1/p' rust-toolchain.toml)"
npm ci
```

- `rustup toolchain install`, run inside the checkout, installs the version `rust-toolchain.toml`
  pins (the same command the CI builds run).
- `rustup default ...` makes that version the default outside the checkout too, which step 5 needs
  (the install script does the same). The `sed` only reads the version out of `rust-toolchain.toml`.
- `npm ci` installs the one Node package the repository uses, `sharp` (an image library, pinned in
  `package-lock.json`). Nothing in the build or the website needs it, but one of the rig tests
  `just verify` runs does (`scripts/tests/terminator-grain.test.js`).

**What you should see:** `rustc -V`, run inside the checkout, prints `rustc 1.100.1` (or whatever
`rust-toolchain.toml` says now).

## Step 5. Install just

Every development command is a recipe in the `Justfile` at the root of the repository. The setup
script builds `just` from crates.io:

```bash
cargo install just --locked
```

On Linux and macOS the `Justfile` runs its recipes with your own `bash` (its line 20,
`set shell := ["bash", "-c"]`), so the Git-path step the Windows guide needs does not apply here.

**What you should see:** `just --version` prints a version, and `just` with no arguments, run inside
the checkout, prints "Available recipes:" and the list.

## Step 6. Install the build slot (once per computer)

```bash
just build-slot
```

The build slot (`scripts/build-slot/hos-build-slot.rs`) makes the project's own compiles take turns
for memory, so two or three builds at once page instead of crashing the computer. It builds the
wrapper with plain `rustc` into `.cargo/hos-build-slot.exe` (the same file name on every system;
on Linux it is an ordinary Linux program) and writes a machine-local `.cargo/config.toml` in the
checkout, both ignored by git. From then on every cargo command in this checkout goes through it.
That config also limits cargo to four compiles at a time (`CARGO_BUILD_JOBS` raises it for one
command). On Linux it reads free memory from `/proc/meminfo` (`MemAvailable`) and measures each
compile's process tree from `/proc`, since 2026-11-20
([../design/cross-platform-dev.md](https://github.com/Shaostoul/Humanity/blob/main/docs/design/cross-platform-dev.md), step 3). How it decides:
[../ai/builds.md](https://github.com/Shaostoul/Humanity/blob/main/docs/ai/builds.md), "The build slot".

**What you should see:** `just build-slot-check` exits without an error, and `just build-slot-status`
shows the memory and an empty line of compiles.

## Step 7 (optional). The git hooks

```bash
just install-hooks
```

This installs a pre-commit and a pre-push hook (`scripts/install-git-hooks.js`) that run the checks
CI would otherwise fail on: a garbled-encoding check, a guard against a whole-crate reformat, the
server build, and the lints. The install script installs them for you. (A first check that refused every commit touching `crates/` was fixed on 2026-12-16;
rerun `just install-hooks` if you installed them before.) `just doctor` then says whether this
computer has everything else development needs.

## What works on Linux, and what does not yet

| Work | On Linux | Note |
|---|---|---|
| Builds, `just check`, `just test-lib`, `just lints`, `just verify`, the relay's test battery | Works | The build slot waits for memory there since 2026-11-20 |
| `just launch-bg`, the test rigs, `just verify-runtime` | Works, through Vulkan | The window cannot be hidden on Linux, so it shows on your screen ([../design/cross-platform-dev.md](https://github.com/Shaostoul/Humanity/blob/main/docs/design/cross-platform-dev.md), step 4: only the message is built) |
| The node tests of the tooling | Works | Proved on every push: `verify.yml`, the two jobs "dev tooling, half 1" and "half 2" |
| The fast shader compiler (DXC) | Not needed | It is DirectX 12's compiler, and Linux draws with Vulkan. `just launch-bg` still runs `scripts/dxc-beside-exe.js`, which looks for `dxcompiler.dll`, finds none and prints a `WARNING: shader compiler` line saying the game will use FXC. **On Linux that warning is harmless:** the game never uses FXC there. |
| How a scene looks, and frame times | Different | The picture comes from Vulkan, not DirectX 12. A bug that only DirectX 12 shows needs a Windows computer |
| The share guard (`just share-guard`) | No | A PowerShell script that protects the operator's own PC |
| The rigs' search for a game that handed itself over to a newer local build | No | It needs the parent id Windows keeps for a process whose parent has exited (`scripts/lib/game-launch.js`); the hand-off itself is a Windows delivery's |
| The build slot's job-object tests | No | They measure a Windows feature |

What is proved on Linux on every push (`.github/workflows/verify.yml`): the server build and the
lints, a debug build of the desktop app with one game day of `--sim soak` and the `--sim walk` route
(the headless simulation, no window), and the node tests. Every release tag also builds the Linux
desktop app (`build-desktop.yml`). The rest of the table is what the code supports
([../design/cross-platform-dev.md](https://github.com/Shaostoul/Humanity/blob/main/docs/design/cross-platform-dev.md),
[../ai/linux-dev-box.md](https://github.com/Shaostoul/Humanity/blob/main/docs/ai/linux-dev-box.md), 2026-12-09), not yet a long record of daily use.

Where the app keeps things on Linux: your data in `~/.local/share/HumanityOS` (or
`$XDG_DATA_HOME/HumanityOS`; `os_root` in `crates/humanity-core/src/storage.rs`), and its logs in
`~/.local/share/HumanityOS/logs` (`log_dir` in `src/log_files.rs`). The executable is
`target/release/HumanityOS`, with no `.exe`.

## On macOS

There is no macOS guide yet. What the repository says: the `Justfile` uses your own `bash` (line 20);
every release tag builds the desktop app for Apple silicon and Intel Macs on GitHub
(`build-desktop.yml`), and it draws through Metal; the build slot does **not** measure memory on
macOS yet, so compiles never wait and each one says so in its output ("memory is not measured on this
OS yet"). Your data lives in `~/Library/Application Support/HumanityOS`, while the logs go to
`~/.local/share/HumanityOS/logs` (`src/log_files.rs` uses the Linux path there). The tools are the
same list as above: Apple's compilers (the Xcode Command Line Tools, a suggestion from general
knowledge, not something the repo checks), rustup, Node 26 (26.15.1 or newer) and `just`.

## Two facts that bite newcomers

- **Never run `cargo fmt`.** The repository is not formatted by rustfmt: one run rewrites about 240
  files and moves the trailing `// theme-exempt:` comments off their colour lines, which breaks the
  theme lint (`tests/theme_token_lint.rs`). `just fmt` refuses on purpose. Match the style around
  your edit by hand.
- **The build slot can make a compile wait.** When free memory is short it holds the next compile
  of our crates and says so in the build's output, on lines starting `[build-slot]`, with the
  numbers. That is not a hang. `just build-slot-status` shows who is waiting;
  `HUMANITY_BUILD_SLOT=off` in front of one command skips the wait. Never delete
  `.cargo/config.toml` to get around it: cargo would then rebuild the crate whole.

## If it goes wrong

- **A build error naming `alsa-sys` or `libudev-sys`, saying a system library was not found.** The
  development package is missing: step 1 (`libasound2-dev`, `libudev-dev`).
- **"rustup could not choose a version of cargo to run" or "no default toolchain".** You are outside
  the checkout and no default is set: the `rustup default` line of step 4.
- **`cargo`, `rustup` or `just`: command not found, right after installing.** Open a new terminal,
  or run `. "$HOME/.cargo/env"`.
- **"could not execute process ... hos-build-slot.exe".** The build slot's config is there but its
  program is not. Run `just build-slot` in the checkout.
- **A build sits still printing `[build-slot]` lines.** It is waiting for memory (above). Close
  something heavy, or let it wait.
- **`just launch-bg` prints a `WARNING: shader compiler` line about `dxcompiler.dll`.** Harmless on
  Linux (the table above).
- **The app opens but cannot draw, or `vulkaninfo` finds no device.** The graphics driver is missing
  or not loaded (What you need first). After installing a driver, restart.
- **The disk is filling.** `cargo clean` deletes `target/`. It never loses work, only build output,
  and the next build is a full one. It also deletes the sandbox data that `just launch-bg` keeps in
  `target/dev-data`.

Next: [first-build-and-run.md](/library#first-build-and-run).

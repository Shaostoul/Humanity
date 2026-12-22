# Setting up a Windows computer to build HumanityOS

**Checked against the code 2026-12-11; step 4 (Node.js) 2026-12-21.** Step 1 of the contributor path
([README.md](https://github.com/Shaostoul/Humanity/blob/main/docs/contributor/README.md)): the tools, the code and the one-time setup. Next:
[first-build-and-run.md](/library#first-build-and-run). On Linux or macOS, read
[setup-linux.md](/library#setup-linux) instead.

When you finish you will have Git (with Git Bash, the terminal the project's recipes run in),
Rust at the exact version the project pins, Microsoft's C++ build tools, Node.js, `just` (the
project's command runner), a copy of the code, and the fast shader compiler beside it.

## What you need first

- **Windows 10 or 11, 64-bit**, and permission to install programs.
- **Memory:** one compile of the main crate peaks near 10 GB on the project's main PC
  ([../ai/builds.md](https://github.com/Shaostoul/Humanity/blob/main/docs/ai/builds.md), "The machine"). 16 GB or more is comfortable; with less it
  works, slowly.
- **Disk:** about 2.5 GB for the checkout and its history (measured 2026-12-11), plus 8 to 10 GB
  for the build folder `target/`, which cargo never prunes, plus cargo's download cache in your
  user folder.
- **A graphics card** that runs DirectX 12, to run the desktop app. Building needs none.

Commands below are typed in **Git Bash** unless a step says otherwise. `winget` is the package
manager built into Windows 10 and 11; installing each tool from its own website works just as well.

## Step 1. Install Git for Windows

```bash
winget install --id Git.Git -e
```

This installs Git and Git Bash. Open a new terminal afterwards so it is on your PATH.

**What you should see:** `git --version` prints a version, and "Git Bash" is in the Start menu.

Note where Git went. The usual place is `C:\Program Files\Git`. Step 6 needs it.

## Step 2. Install Microsoft's C++ build tools

Rust on Windows links programs with Microsoft's linker, and part of the build is C code (SQLite is
compiled into the app: `rusqlite` with its `bundled` feature in `Cargo.toml`). Both come with the
Visual Studio Build Tools, "Desktop development with C++":

```bash
winget install --id Microsoft.VisualStudio.2022.BuildTools -e --override "--wait --passive --add Microsoft.VisualStudio.Workload.VCTools --includeRecommended"
```

Or run the Visual Studio Installer by hand and tick **Desktop development with C++**. Nothing else
is needed: the project's main PC builds with VS 2022 Build Tools and has no CMake, NASM or Clang on
its PATH (checked 2026-12-11). The `rav1d` video decoder is built without its assembly on purpose so
that no NASM is needed (the comment above it in `Cargo.toml`).

**What you should see:** the installer finishes without errors. There is nothing to run yet; Rust
finds the tools by itself.

## Step 3. Install Rust through rustup

```bash
winget install --id Rustlang.Rustup -e
```

rustup is Rust's installer and version manager. You do not choose a Rust version: the project pins
one in `rust-toolchain.toml` (1.100.1 on 2026-12-11), and rustup uses exactly that one whenever you
run `cargo` inside the checkout (step 7 installs it). Always run `cargo` through rustup like this,
from the checkout's root folder: a `cargo.exe` called by its full path skips the pin and can mix two
compilers, which fails with `E0514` ([../ai/builds.md](https://github.com/Shaostoul/Humanity/blob/main/docs/ai/builds.md), "Spawning cargo").

**What you should see:** in a new terminal, `rustup --version` prints a version.

## Step 4. Install Node.js 26

The project's tools, checks and test rigs are Node scripts. The project pins one Node version, in the
file `.node-version`: 26.15.1 on 2026-12-21, the version CI runs the rig tests with. If that file
names a newer one when you read this, put its number in the command:

```bash
winget install --id OpenJS.NodeJS.LTS -e --version 26.15.1
```

**What you should see:** in a new terminal, `node -v` prints `v26.15.1`.

**If you already have Node 24,** everything still runs on it, but install the pinned version anyway.
Node 24, and Node 26 before 26.15.1, can now and then hang at the very end of a script, after its
last words, mostly while the computer is busy. The fault is in Node itself
([nodejs/node#64274](https://github.com/nodejs/node/issues/64274)).

## Step 5. Install just

Every development command is a recipe in the `Justfile` at the root of the repository (`just --list`
names them all).

```bash
winget install --id Casey.Just -e
```

**What you should see:** `just --version` prints a version.

## Step 6. Point just at your Git

The `Justfile` runs every recipe through Git Bash, named by a fixed path on its line 21:

```
set windows-shell := ["C:/Apps/Git/usr/bin/bash.exe", "-c"]
```

That is where Git is installed on the operator's PC. If your Git is somewhere else (the usual
`C:\Program Files\Git`), every recipe fails with "could not find the shell". The comment above that
line says to edit it, and line 33 reads `HOS_GIT_USR_BIN` for Git's `usr\bin` folder, but nothing
overrides line 21 itself, and recipes call `just` again inside themselves, so a command-line
`--shell` does not reach those inner calls.

The fix that changes no file in the repository: make `C:\Apps\Git` lead to your real Git folder.
In **Command Prompt** (not Git Bash):

```
mkdir C:\Apps
mklink /J C:\Apps\Git "C:\Program Files\Git"
```

A junction like this needs no administrator rights. Both the shell line and the PATH line then work
as written. (The other way is to edit line 21 in your copy and set `HOS_GIT_USR_BIN` to your Git's
`usr\bin` folder; then keep that edit out of every commit.)

**What you should see:** after step 7, `just` with no arguments, run inside the checkout, prints
"Available recipes:" and the list. That first line runs through the shell, so it proves the path.

## Step 7. Get the code and the pinned Rust

Any folder works; nothing a contributor runs depends on where the checkout is.

```bash
git clone https://github.com/Shaostoul/Humanity.git
cd Humanity
rustup toolchain install
npm ci
```

- `rustup toolchain install`, run inside the checkout, installs the version `rust-toolchain.toml`
  pins (the same command the CI builds run).
- `npm ci` installs the one Node package the repository uses, `sharp` (an image library, pinned in
  `package-lock.json`). Nothing in the build or the website needs it, but one of the rig tests
  `just verify` runs does (`scripts/tests/terminator-grain.test.js`).

**What you should see:** `rustc -V`, run inside the checkout, prints `rustc 1.100.1` (or whatever
`rust-toolchain.toml` says now), and `just` prints the recipe list.

## Step 8. Install the build slot (once per computer)

```bash
just build-slot
```

The build slot (`scripts/build-slot/hos-build-slot.rs`) makes the project's own compiles take turns
for memory, so two or three builds at once page instead of crashing the computer. It writes
`.cargo\hos-build-slot.exe` and a machine-local `.cargo\config.toml` in the checkout, both ignored
by git, and from then on every cargo command in this checkout and every worktree under it goes
through it. That config also limits cargo to four compiles at a time (`CARGO_BUILD_JOBS` raises it
for one command). How it decides: [../ai/builds.md](https://github.com/Shaostoul/Humanity/blob/main/docs/ai/builds.md), "The build slot".

**What you should see:** `just build-slot-check` exits without an error, and `just build-slot-status`
shows the memory and an empty line of compiles.

## Step 9. The fast shader compiler (not in git)

The desktop app draws through DirectX 12 and compiles its shaders at start-up. It uses the fast
compiler, DXC, only when `dxcompiler.dll` (with its partner `dxil.dll`) sits beside the exe
(`dxc_beside_exe` in `src/renderer/mod.rs`). Without it the app falls back to FXC, which is part of
Windows: every start is slower (about 25 s instead of 5, measured in `scripts/lib/dxc-dlls.js`), the
first can take minutes with the window "not responding", and the clouds are left off for that run
(`src/renderer/pipeline.rs`). The app still works.

The pair is not in git. The project builds it from Microsoft's open-source code (licence:
University of Illinois/NCSA) and publishes it as a GitHub release; the reasons are in
[../reference/findings/2026-11-21-dxc-redistribution.md](https://github.com/Shaostoul/Humanity/blob/main/docs/reference/findings/2026-11-21-dxc-redistribution.md).

1. Download `dxc-v1.9.2609-windows-x64.zip` from the release `assets-dxc-v1.9.2609`:
   https://github.com/Shaostoul/Humanity/releases/tag/assets-dxc-v1.9.2609 (if
   `.github/workflows/build-desktop.yml` names a newer `DXC_TAG`, take that one).
2. Check it: `sha256sum dxc-v1.9.2609-windows-x64.zip` should print
   `060f6a99aec5faaec9cb6c6ae12857abe6270a3dff9e5ec3894912b51d3fdcc2`, the value
   `build-desktop.yml` pins.
3. Unzip it and copy `dxcompiler.dll` and `dxil.dll`, both from the same folder, into the
   checkout's root folder, beside `Cargo.toml`. Git ignores them there (`.gitignore`).

The scripts look beside the exe first, then in the checkout's root, then in the main checkout's root
when you work in a git worktree, and copy the pair to where the app runs (`just launch-bg` does it
for you).

**What you should see:** after your first run ([first-build-and-run.md](/library#first-build-and-run)),
`game.log` says `DX12 shader compiler: DXC (...)`, not `FXC`.

## Step 10 (optional). The git hooks

```bash
just install-hooks
```

This installs a pre-commit and a pre-push hook (`scripts/install-git-hooks.js`) that run the checks
CI would otherwise fail on: a garbled-encoding check, a guard against a whole-crate reformat, the
server build, and the lints. (A first check that refused every commit touching `crates/` was fixed
on 2026-12-16; rerun `just install-hooks` if you installed them before.) `just doctor` then says
whether this computer has everything else development needs.

## Three facts that bite newcomers

- **Never run `cargo fmt`.** The repository is not formatted by rustfmt: one run rewrites about 240
  files and moves the trailing `// theme-exempt:` comments off their colour lines, which breaks the
  theme lint (`tests/theme_token_lint.rs`). `just fmt` refuses on purpose. Match the style around
  your edit by hand.
- **`LNK1318: Unexpected PDB error; LIMIT (12)` is Windows, not your code.** It can happen when the
  linker writes the debug file of the engine's big test program. Run the tests with
  `just test-lib` (filter: `just test-lib <name>`, one crate: `just test-lib --crate humanity-core`),
  never a bare `cargo test --lib`: it builds every crate's test program in one cargo build, and if
  LNK1318 comes back it links the engine's again without the debug file. A bare `cargo test --lib`
  would also test the root package only.
- **The build slot can make a compile wait.** When free memory is short it holds the next compile
  of our crates and says so in the build's output, with the numbers. That is not a hang.
  `just build-slot-status` shows who is waiting; `HUMANITY_BUILD_SLOT=off` in front of one command
  skips the wait. Never delete `.cargo\config.toml` to get around it: cargo would then rebuild the
  crate whole.

## If it goes wrong

- **`just` says "could not find the shell".** Step 6: your Git is not at `C:\Apps\Git`.
- **A recipe started from PowerShell says `sed`, `grep` or `head`: command not found.** Git's
  `usr\bin` folder is not on the PATH the recipe sees. The junction of step 6 fixes it, or set
  `HOS_GIT_USR_BIN` to that folder.
- **"linker `link.exe` not found", or an error naming `link: extra operand`.** The C++ build tools
  are missing, and in the second case Rust found Git's own `link` program instead of Microsoft's.
  Step 2.
- **`error[E0514]: found crate ... compiled by an incompatible version of rustc`.** Two Rust versions
  mixed. Run `cargo` as plain `cargo` from the checkout's root (step 3).
- **"could not execute process ... hos-build-slot.exe".** The build slot's config is there but its
  exe is not. Run `just build-slot` in the checkout.
- **A build sits still printing build-slot lines.** It is waiting for memory (above). Close
  something heavy, or let it wait.
- **The app takes minutes to start, or the sky has no clouds.** The DXC pair is missing (step 9);
  `game.log` says `FXC`.
- **The disk is filling.** `cargo clean` deletes `target/`. It never loses work, only build output,
  and the next build is a full one. It also deletes the sandbox data that `just launch-bg` keeps in
  `target/dev-data`.

Next: [first-build-and-run.md](/library#first-build-and-run).

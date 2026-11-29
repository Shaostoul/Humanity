# Building the server for arm64 Linux: native runners or a cross build (read 2026-11-28)

**Why this exists.** The operator, 2026-11-28: "Can we make arm64 servers that support HumanityOS?
And would the non-game stuff run on a raspberry pi? What's the minimum requirements?" The code
already compiles for arm64 (every release builds the phone app for `aarch64-linux-android`), but
releases publish one server program, `HumanityOS-relay-linux-x64`, so an Arm VPS or a Raspberry Pi
had to compile it from source (1 to 2 GB of compiler memory, which a small Pi does not have).
CLAUDE.md's rule (operator, 2026-11-08: "This, research better alternatives, is something we want
to consider every time we learn of new tools.") asks for the open alternatives before one is
adopted. Read the same day from each project's own page; docs.github.com's robots.txt has no rules,
github.com's repository main pages are allowed, and raspberrypi.com disallows none of the pages read.

## What has to be built

The server is `cargo build --release --features relay --no-default-features`, the same command for
every machine. Three of the packages it links compile C or assembly while building (`cargo tree -e
normal,build --target aarch64-unknown-linux-gnu`, 2026-11-28): `ring` (rustls's cryptography),
`libsqlite3-sys` (SQLite, built from its bundled C source) and `blake3` (its SIMD code). So any
CROSS build needs an arm64 C compiler and an arm64 C library to link against, not only the Rust
target. The release also checks the program needs no newer glibc than 2.35 (Ubuntu 22.04; Debian 12
has 2.36), so whatever builds it must link against glibc 2.35 or older.

## The routes

| | GitHub's arm64 runner (`ubuntu-22.04-arm`) | cargo-zigbuild | cross | cargo + Ubuntu's arm64 GCC |
|---|---|---|---|---|
| Publisher | GitHub (the image was Arm's until GitHub took it over; now in actions/runner-images) | the rust-cross organization (github.com/rust-cross/cargo-zigbuild) | the cross-rs organization (github.com/cross-rs/cross) | Canonical's Ubuntu archive (`gcc-aarch64-linux-gnu`, `libc6-arm64-cross`) |
| Licence (quoted) | a service, not a tool we ship; runner-images: "MIT license"; cost: "Use of the standard GitHub-hosted runners is free and unlimited on public repositories." | "This work is released under the MIT license." | "Apache-2.0, MIT licenses found" | not read (it is not adopted) |
| How it builds | natively: an arm64 machine runs the same steps as the x86-64 job | Zig as the C compiler and linker for the target | inside a Docker or Podman image per target | the Ubuntu cross compiler, with `CC_aarch64_unknown_linux_gnu` and a linker set |
| glibc floor | Ubuntu 22.04's own, 2.35 (`libc6` arm64 `2.35-0ubuntu3`) | any, chosen per build: "add that version as a suffix to the `--target` value" (`aarch64-unknown-linux-gnu.2.17`) | its default arm64 image: 2.39 (its target table), too new for Debian 12; a CentOS-based image with 2.17 exists | 2.35 (`libc6-arm64-cross (2.35-0ubuntu1cross3)` on Ubuntu 22.04) |
| Runs the tests | yes, natively, at full speed | no (it builds only) | yes, under QEMU emulation ("relies on QEMU emulation") | no, without QEMU added |
| What the runner needs | nothing new: the image carries rustup 1.29.3, binutils (`objdump`), GCC 11 and git (Ubuntu2204-Arm64 readme, image 20261122.201.1) | Zig and cargo-zigbuild downloaded on every run | Docker, and cross's images pulled on every run | two apt packages and three environment settings |
| Hardware, public repositories | 4 CPUs, 16 GB of memory, 14 GB of disk (the runner table) | the x86-64 runner's | the x86-64 runner's, slowed by emulation for tests | the x86-64 runner's |

GitHub's announcements, for the record: arm64 Linux runners came to public repositories as a
preview on 2025-01-16 and became generally available on 2025-08-07 ("Starting today, Linux and
Windows arm64 standard hosted runners in public repositories are generally available.", labels
`ubuntu-24.04-arm` and `ubuntu-22.04-arm`, "an image managed by Arm, LLC"). The archived
actions/partner-runner-images now says "GitHub has assumed ownership of the Arm64 runner images
previously maintained by Arm Limited." A GitHub notice of 2026-05-14 says the Ubuntu 22.04 Arm64
image is being "migrated to GitHub's internal pipelines" and "During the transition, these images
won't receive updates"; it names no retirement date for either Ubuntu 22.04 image. When GitHub
retires `ubuntu-22.04`, the x86-64 server job (and the deploy) move with it, and the arm64 one
moves the same day: the two are one job with two machines.

## The choice: GitHub's arm64 runner, the same job as the x86-64 server

- **It proves more.** It is the only route that both builds the server and RUNS its test battery
  (`cargo test --workspace --features relay --no-default-features --lib`, `just verify-relay`) on an
  arm64 processor at full speed, so an arm64-only fault (an atomics or alignment assumption, a
  SIMD path in a C library) fails the release instead of a Raspberry Pi.
- **It is the same steps.** One job, a two-line matrix (`ubuntu-22.04` and `ubuntu-22.04-arm`): the
  same build command, the same glibc check, the same test battery, the same staging and the same
  release upload, with the machine's name in the file name. No new tool, no download on the runner,
  no C cross-compiler settings that only one of the two jobs carries (Keep It Stupid Simple).
- **The glibc floor comes for free.** Built on Ubuntu 22.04, it needs glibc 2.35 at most, the floor
  the x86-64 server already promises, and the release's check refuses anything newer on both.
- **It costs nothing.** Standard runners are free for public repositories, and the job runs beside
  the desktop builds, so it does not lengthen a release.

**cargo-zigbuild** is the best cross route (any glibc floor, no Docker) and the fallback if GitHub
ever withdraws the free arm64 runners; it cannot run the tests. **cross** would need its CentOS image
for the glibc floor and runs tests only under emulation. **The plain cross compiler** works but adds
settings the x86-64 job does not have, and runs no tests. **An emulated build** (QEMU running an
arm64 container on the x86-64 runner) was not compared in detail: it is the slowest of all for a
compile of this size, and the native runner does the same thing without emulation.

## Not built: the desktop app for arm64 Linux

The same runner could build the desktop app (`--features native`, one more line in the desktop
matrix with `libasound2-dev` and `libudev-dev`, both packaged for arm64), but it is not a small
step: the desktop updater picks `linux-x64` on every Linux (`src/updater.rs`,
`find_platform_asset`), the release mirror's readiness check counts a fixed set of platform files
(`scripts/vps/humanity-mirror-release`), the download page offers one Linux build, and on a
Raspberry Pi the 3D world would have to say plainly that this computer cannot run it and open on the
app pages instead, as the phone does (CLAUDE.md, "Say plainly when a person's hardware cannot run
something"). Until that is wanted, a Pi uses the website in its own browser, served by its own
server. [`docs/design/platforms.md`](../../../design/platforms.md), Linux, records it as rung L3.

## Sources

- docs.github.com/en/actions/reference/runners/github-hosted-runners (labels, hardware table, "free and unlimited on public repositories"), read 2026-11-28
- github.blog/changelog/2025-08-07-arm64-hosted-runners-for-public-repositories-are-now-generally-available/ (dated 2025-08-07), read 2026-11-28
- github.blog/changelog/2026-05-14-github-actions-upcoming-image-migrations (dated 2026-05-14), read 2026-11-28
- github.com/actions/runner-images (image table) and `images/ubuntu/Ubuntu2204-Arm64-Readme.md` (image 20261122.201.1: Ubuntu 22.04.5, Rustup 1.29.3, binutils 2.38, GCC 11), read 2026-11-28
- github.com/actions/partner-runner-images (archived; the ownership notice), read 2026-11-28
- github.com/rust-cross/cargo-zigbuild (repository page), read 2026-11-28
- github.com/cross-rs/cross (repository page, target table), read 2026-11-28
- packages.ubuntu.com/jammy/libc6 (arm64 2.35-0ubuntu3), /jammy/libc6-arm64-cross (2.35-0ubuntu1cross3), /jammy/gcc-aarch64-linux-gnu (4:11.2.0-1ubuntu1), read 2026-11-28
- www.raspberrypi.com/software/operating-systems/ (Raspberry Pi OS (64-bit), 6 Oct 2026, Debian 13 "trixie"; the compatible models; a Legacy Debian 12 image) and /documentation/computers/config_txt.html (`arm_64bit` defaults to 1 on the Pi 4, 400, CM4 and CM4S, so a 32-bit Raspberry Pi OS there can run a 64-bit kernel), read 2026-11-28

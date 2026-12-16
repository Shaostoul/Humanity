# Session compositors for HumanityOS on Linux (2026-12-16)

**Dated 2026-12-16** (every source read on 2026-12-16). Research for
[the HumanityOS-on-Linux plan](../../../design/humanityos-linux.md), steps 1 and 3, under CLAUDE.md's
tool rule (operator, 2026-11-08: "research better alternatives") and its Realistic-first and Open
source only rules.

The operator, 2026-12-16, verbatim: "Since we're technically developing our own file explorer, GUI
and all of that... Are we essentially building our own "linux mint" but HumanityOS?"

Every fact names its source (Sources, S1 to S35). My own arithmetic is marked **(derived)**, my
reasoning **(judgement)**. Quotes are exact and short.

## Short answer

- **To the question (judgement):** partly. A distribution like Linux Mint is three layers: Ubuntu's
  base system, a desktop (Cinnamon), and Mint's tools. HumanityOS is building the desktop layer, the
  part Cinnamon is to Mint and COSMIC is to Pop!_OS. The base system stays Ubuntu's or Debian's.
- **Step 1: labwc.** Packaged where Mint 22 gets its packages (Ubuntu 24.04: 0.7.1, Debian 13: 0.8.3;
  S20, S21), it states what NVIDIA's driver needs (S11), Ubuntu's package pulls in Xwayland (S20), and
  as a stacking compositor it lets Firefox or LibreOffice started from the Apps page open as windows
  over HumanityOS instead of replacing it. Since 0.4.0 it speaks wlr-foreign-toplevel, which "enables
  controlling windows from clients" (S11), so HumanityOS can list, raise and close those windows. Its
  settings are XML text files, which fits the Notepad rule (judgement).
- **Runner-up: cage**, the strictest kiosk: "only a single one is visible at any point in time"
  (S1). Right for a single-purpose appliance, wrong for a desktop that must show a browser beside
  HumanityOS; its external window control arrived only in 0.3.0 (S1), which neither Ubuntu 24.04
  (0.1.5) nor Debian 13 (0.2.0) carries (S20, S21).
- **Rejected for step 1:** sway (proprietary GPU drivers "are not supported", S10), gamescope (not in
  Ubuntu 24.04, X11-first, S3, S20), GNOME Kiosk (needs GNOME Session, "still in early development",
  S9), the bare X11 route (no window management and a dead end for step 3), Ubuntu Frame (snap only).
  Weston's kiosk-shell works but is single-app by design and states nothing on NVIDIA (S5).
- **Step 1 is a real rung toward step 3 (judgement).** What carries over unchanged: the session file,
  sign-out through logind, the fallback when HumanityOS will not start, HumanityOS running as a native
  Wayland client, the Apps page starting programs into the session, and the window list built on
  wlr-foreign-toplevel. Only the borrowed compositor program is swapped, and no compositor code of
  ours is thrown away because none is written.
- **Step 3 is Smithay**, but its Vulkan renderer is a "Very early draft" (S13) and a wgpu renderer is
  an open question upstream (S14). The 2030 shape I recommend is gamescope's own: **a compositor of
  ours on Smithay with HumanityOS as its privileged client**, both in the one exe as two modes
  (judgement, section 3).

## How this was read

- Robots first. gitlab.freedesktop.org refuses Claude-User, ClaudeBot and every reader (its
  robots.txt: "Disallow: /"), so the wlroots, Weston and X server repositories were not read; Weston
  was read through its documentation site, its release page, Debian's man page and Debian's copyright
  file. gitlab.gnome.org answered 406, so GNOME Kiosk and GDM were read through GNOME's mirrors on
  GitHub. packages.debian.org served a bot challenge, so Debian versions come from the archive's own
  madison service (S21). sources.debian.org answered 403.
- GitHub data came through GitHub's API; a "tagged commit" date is used where a tag has no release.

## 1. The comparison

| Candidate | Licence (quoted) | Publisher | Ubuntu 24.04 / Debian 13 | NVIDIA (project's words) | Xwayland | More than one window | Fit |
|---|---|---|---|---|---|---|---|
| **labwc** | 'GPL-2.0-only' | labwc project | 0.7.1 / 0.8.3 | needs "the nvidia-drm.modeset=1 kernel parameter" | yes (Ubuntu package depends on xwayland) | yes, stacking windows | **Step 1** |
| cage | 'MIT' | Jente Hidskes, cage-kiosk | 0.1.5 snapshot / 0.2.0 | not stated | yes | several, one visible | strict kiosk |
| Weston kiosk-shell | "License: X11" (Debian) | freedesktop.org Wayland | 13.0.0 / 14.0.2 | not stated | yes | all fullscreen, per output | works, single-app |
| GNOME Kiosk | GPL "version 2 or later" | GNOME (Red Hat code) | 46.0 / 48.0 | not stated | via mutter (not read) | yes, window-config.ini | needs gnome-session |
| gamescope | "BSD 2-Clause License" | Valve | none / backports contrib only | "version 515.43.04+ is required" | yes, its main path | one focused app plus overlays | model for step 3 |
| sway | 'MIT' | swaywm | 1.9 / 1.10.1 | "not supported by sway" | not read | yes, tiling | no |
| Smithay | "MIT License" | Smithay project | crate only | not stated | yes (feature) | library | **step 3** |
| niri | "GPL-3.0-or-later" | niri-wm | none / none | "seems to work fine" | via xwayland-satellite | yes | reference |
| cosmic-comp | "GPL-3.0-only" | System76 | none / none | not read | not read | yes | reference |
| X11, no window manager | MIT variant (X.Org) | X.Org | 21.1.12 / 21.1.16 | n/a | n/a | unmanaged | no |
| Ubuntu Frame | GPL version 3 | Canonical | none (snap) / none | not read | not read | "a fullscreen window (or windows)" | no |

## 2. Each candidate

**labwc** (C, wlroots; latest 0.20.3, 2026-10-30; S11). "A wayland stacking compositor", inspired by
Openbox. It ships `/usr/share/wayland-sessions/labwc.desktop` (S20). Its `-S` option will "Run command
on startup and terminate compositor on exit", which is exactly a session around HumanityOS, but it
arrived in 0.7.2, after Ubuntu 24.04's 0.7.1; `--exit` exists since 0.6.0 (NEWS.md). So on Mint 22 the
session runs `labwc -s` with a two-line wrapper that calls `labwc --exit` when HumanityOS ends
(derived). `-C` points it at a config directory of our own, so the user's settings are untouched.
Ubuntu's package is built on wlroots 0.17 (S20).

**cage** (C, wlroots 0.20 on master; latest 0.3.1, 2026-06-30; S1). "Cage runs a single, maximized
application." Its wiki: "the user is not able to cycle between them", and "When the last
application window is closed, Cage closes as well." (S2). 0.3.0 added wlr-foreign-toplevel "to
control windows from an external program" (S1). It ships no session file; its wiki starts it from a
systemd unit on a TTY (S2), and a session file with `Exec=cage -- <HumanityOS>` would do the same from
the sign-in screen (judgement).

**Weston kiosk-shell** (C; latest stable 16.0.1, 2026-10-19, with 17 release candidates in December,
S6). "a simple shell targeted at single-app/kiosk use cases" that "makes all top-level application
windows fullscreen"; `app-ids=` places named apps on named outputs, X11 windows matched by
`x11-wm-name=` (S5). `[autolaunch] path=` starts our program and `watch=true` will "quit Weston after
the auto-launched executable exits" (S7). Debian labels its main files "License: X11" (S8).

**GNOME Kiosk** (C, mutter; latest 51.0, 2026-09-15; S9). "Mutter based compositor for kiosks"; "It
automatically starts applications fullscreen." Its sessions tell the display manager to "start GNOME
Session in a special, custom mode", so Mint would need GNOME Session beside Cinnamon (judgement).
`window-config.ini` can place windows instead; the README still says "GNOME Kiosk is still in early
development."

**gamescope** (C++; tag 3.17.1, tagged commit 2026-12-04; S3). Games reach it "through Wayland by way
of Xwayland"; native Wayland clients need `--expose-wayland` ("support wayland clients using
xdg-shell"). It composites one focused application with notification and overlay layers, and an outside
client (Steam, with `-e`) chooses the focus (steamcompmgr.cpp, `pick_primary_focus_and_override`).
That split, compositor plus privileged shell client, is the step 3 model; the program itself is wrong
for a desktop of ordinary apps. Ubuntu carries it only from 26.04 (3.16.20); Debian 13 only in
backports, section contrib (S20, S21). Its wiki starts it "directly on a VT or from another Wayland/X11
session in nested mode" (S4); it ships no session file, and ChimeraOS's gamescope-session (MIT) wraps
it (S3).

**sway** (C; latest 1.12, 2026-05-25; S10). On a proprietary driver it shows "Proprietary GPU drivers
are not supported by sway. Do not report issues." unless started with `--unsupported-gpu`. The
operator's RTX 4070 and most gamers' machines run that driver: not a base to ship on (judgement).

**Smithay** (Rust, MIT; latest release 0.7.0, 2025-06-24, master active; S12). "A smithy for rusty
Wayland compositors." Renderers: OpenGL ES 2 (`gles`), `glow`, `pixman` (CPU) and `multigpu`. Its
Vulkan module "does not provide abstractions for logical devices, rendering or memory allocation."
A Vulkan renderer is an open pull request by a maintainer, 2026-09-09: "Very early draft of a vulkan
renderer" that "lacks a lot of functionality needed to run a full compositor" (S13). The wgpu
issue has been open since 2023; the same maintainer, 2026-02-05: "wgpu could likely be used as a direct
renderer" but "this isn't high on the priority list", and he declined the one external crate offered
(S14). Size (derived, master on 2026-12-16): smallvil, the minimal example, is 1,373 lines and runs
only nested in a window; anvil, "A compositor used as a testing ground for new smithay features", is
10,041 lines, 1,685 of them its real-screen DRM backend. Smithay already implements
`foreign_toplevel_list`, `image_copy_capture` and `xwayland_shell` (src/wayland). smithay-egui (MIT)
draws egui inside it, "Mainly intended for debug interfaces." (S15); cosmic-comp uses it only behind
its `debug` feature (S17). Nothing read shows wgpu rendering a Smithay compositor upstream.

**niri** (Rust, Smithay; v26.04, 2026-04-25; S16). On NVIDIA it "seems to work fine"; Xwayland is
"integrated via xwayland-satellite starting from niri 25.08"; "niri by itself is not a complete desktop
environment." It implements wlr-foreign-toplevel itself (src/protocols/foreign_toplevel.rs).

**cosmic-comp** (Rust, Smithay 0.7.0; tag epoch-1.12.0, tagged commit 2026-11-20; S17).
"Compositor for the COSMIC desktop environment": a whole desktop's compositor, useful as a reference
for step 3, not as a step 1 tool (judgement).

**The X11 route** (xorg-server 21.1.26, 2026-11-10, licence "a slight variant of the common MIT license
form", S19). A file in `/usr/share/xsessions/` whose `Exec` is HumanityOS works with LightDM (section
A). With no window manager nobody stacks, focuses or decorates a second program's window, and winit's
X11 fullscreen moves the window and sends a `_NET_WM_STATE_FULLSCREEN` hint that only a window manager
acts on (S27, x11/window.rs), so HumanityOS would size itself. Step 3 is a Wayland compositor, so
nothing here carries forward (judgement).

**Ubuntu Frame** (C++, Mir; S18): "a simple fullscreen shell (based on Wayland) used for kiosks",
installed as a snap; no deb in Ubuntu 24.04 or Debian 13 (S20, S21).

## A. How a sign-in screen lists a session

- **The file** is a desktop entry (S22): `Type` and `Name` are required, and "The Exec key is
  required if DBusActivatable is not set to true." `TryExec`, `Hidden` and `NoDisplay` hide it;
  `DesktopNames` sets `XDG_CURRENT_DESKTOP`. Cinnamon's own: `Exec=cinnamon-session-cinnamon --wayland`,
  `Type=Application` in `wayland-sessions`, and `Type=XSession` in `xsessions` (S26).
- **LightDM** (Linux Mint's) searches `/usr/share/lightdm/sessions`, `/usr/share/xsessions` and
  `/usr/share/wayland-sessions` by default, and a file under `wayland-sessions` is type "wayland"
  unless `X-LightDM-Session-Type` says otherwise (S23, Makefile.am, seat.c). It skips a file with no
  name ("Ignoring session without name"), no Exec ("No Exec option in session file"), a missing
  `TryExec`, or Hidden or NoDisplay set (S23). **slick-greeter** checks both folders (S24), and Mint
  21.3 added a login-screen option "to start Cinnamon on Wayland" (S30).
- **GDM** (Ubuntu's) adds every `xsessions` and `wayland-sessions` folder under the system data folders
  when that session type is supported, and drops Hidden, NoDisplay and failed-TryExec files (S25).
- **For step 1 (judgement):** one file, `/usr/share/wayland-sessions/humanityos.desktop`, with
  `Name=HumanityOS`, `Type=Application`, `TryExec=labwc`, `DesktopNames=HumanityOS;wlroots` and an
  `Exec` that runs our wrapper script inside labwc.

## B. winit on a wlroots compositor and under gamescope

- winit 0.30.13 (the repo's version, S35) picks Wayland whenever `WAYLAND_DISPLAY` or `WAYLAND_SOCKET`
  is set, and X11 when only `DISPLAY` is (S27, platform_impl/linux/mod.rs). Its default features
  include both. Under labwc, cage or Weston, HumanityOS therefore runs as a native Wayland client.
  Wayland's limits in its matrix: no "Exclusive fullscreen" (N/A), borderless fullscreen works (S27,
  FEATURES.md).
- No winit bug report names cage or labwc; the only hit is a 2019 discussion, "Implement kms backend?"
  (issue search, 2026-12-16).
- gamescope lacks the core `wl_subcompositor` protocol; winit made it optional in 2023 ("as is the case
  on gamescope, disable CSD", S28, merged). A 2025 report of no window under SteamOS ended with its
  author calling it "a gamescope issue, where it doesn't actually support wayland clients" (S29, the
  reporter's view). Without `--expose-wayland`, winit under gamescope runs through Xwayland (derived
  from S27 and S3).

## C. Linux Mint's Cinnamon session

- Mint 22.x "is based on Ubuntu 24.04." (S31); 22.3 "Zena" is the newest release on it (S33). The
  21.3 notes: Wayland "isn't expected to replace Xorg as default any time soon", "not in 21.3, not in
  22.x", and the Wayland session was added at the login screen as a preview (S30). Until 22.3's
  Cinnamon 6.6, "Cinnamon under Wayland could only be used with an English (US) layout." (S32). So on
  Mint 22 the default is X11, and a Cinnamon Wayland session is offered.
- Linux Mint 27 "Adrien" entered beta on 2026-11-27 on "an Ubuntu Resolute package base": "Wayland is
  now fully supported, with 3D acceleration, HiDPI and fractional scaling" (S34). It does not say which
  session is the default. Ubuntu 26.04 carries cage 0.2.1, labwc 0.9.3, gamescope 3.16.20 and GNOME
  Kiosk 50.0 (S20).

## 3. Step 3: what the rung leads to (judgement)

Two shapes for "HumanityOS is the compositor":

1. **One process:** HumanityOS links Smithay and composites other programs into its own wgpu frame.
   Needs client buffers imported into wgpu, which is not upstream (S13, S14), and a crash in the 3D game
   closes every open program's window with it.
2. **Two modes of the one exe (recommended):** a small compositor of ours on Smithay, started by the
   session as `HumanityOS --compositor` (beside the existing `--background` base service), with
   HumanityOS the app as its privileged client: gamescope's split, where Steam chooses what the
   compositor shows (S3). The compositor can use Smithay's mature GLES renderer today; the app stays
   the same winit/wgpu program on every platform; in-world monitors get other windows' pixels through
   a capture protocol Smithay implements (`image_copy_capture`); and the step 1 client code (Wayland,
   logind, wlr-foreign-toplevel, which niri implements on Smithay) carries over.

Before any code is copied from niri or cosmic-comp (GPL-3.0) into the AGPL-3.0 workspace, or labwc is
bundled in a step 2 image, a dated finding answers the licence question; this scan does not.

## What is NOT known

- Whether wlroots 0.17 (Ubuntu 24.04's) runs well on the current NVIDIA driver, and whether Mint's
  Driver Manager sets `nvidia-drm.modeset=1`: not tested, and wlroots' own repository was unreadable.
- Whether labwc or cage scans HumanityOS's full-screen frame out directly (no extra copy) on NVIDIA.
- NVIDIA support statements for cage, Weston, GNOME Kiosk and cosmic-comp: none found.
- Whether Mint 27 makes Wayland its default session.
- Ubuntu Frame and cosmic-comp details beyond their READMEs.

## Sources

Read 2026-12-16. GitHub files read through GitHub's API at the default branch unless a tag is named.

- **S1** cage: README, LICENSE, cage.1.scd, meson.build, releases v0.3.0 (2026-04-11) and v0.3.1
  (2026-06-30), https://github.com/cage-kiosk/cage
- **S2** cage wiki, Home and "Starting Cage on boot with systemd", https://github.com/cage-kiosk/cage/wiki
- **S3** gamescope: README, LICENSE, src/main.cpp, src/steamcompmgr.cpp, tag 3.17.1,
  https://github.com/ValveSoftware/gamescope ; ChimeraOS gamescope-session (MIT per GitHub's licence
  field), https://github.com/ChimeraOS/gamescope-session
- **S4** gamescope wiki, https://github.com/ValveSoftware/gamescope/wiki
- **S5** "Weston kiosk-shell", weston 16.0.93 documentation,
  https://wayland.pages.freedesktop.org/weston/toc/kiosk-shell.html
- **S6** Wayland releases page, https://wayland.freedesktop.org/releases.html
- **S7** weston.ini(5), Debian trixie, https://manpages.debian.org/trixie/weston/weston.ini.5.en.html
- **S8** Debian copyright, weston 14.0.2-1,
  https://metadata.ftp-master.debian.org/changelogs/main/w/weston/weston_14.0.2-1_copyright
- **S9** GNOME Kiosk (GitHub mirror of gitlab.gnome.org): README, COPYING, NEWS, meson.build,
  window-config.ini, https://github.com/GNOME/gnome-kiosk
- **S10** sway: README, LICENSE, meson.build, sway/main.c, sway.desktop, release 1.12,
  https://github.com/swaywm/sway
- **S11** labwc: README, LICENSE, meson.build, NEWS.md, docs/labwc.1.scd, data/labwc.desktop, release
  0.20.3, https://github.com/labwc/labwc
- **S12** Smithay: README, LICENSE.txt, Cargo.toml, src/backend, src/wayland, smallvil, anvil, release
  v0.7.0, https://github.com/Smithay/smithay
- **S13** Smithay pull request 2165, "vulkan renderer", https://github.com/Smithay/smithay/pull/2165
- **S14** Smithay issue 928, "WGPU backend support", https://github.com/Smithay/smithay/issues/928
- **S15** smithay-egui README, https://github.com/Smithay/smithay-egui
- **S16** niri: README, LICENSE, Cargo.toml, release v26.04, https://github.com/niri-wm/niri
- **S17** cosmic-comp: README, LICENSE, Cargo.toml, tag epoch-1.12.0, https://github.com/pop-os/cosmic-comp
- **S18** Ubuntu Frame README and LICENSE, https://github.com/canonical/ubuntu-frame
- **S19** X.Org server releases, https://xorg.freedesktop.org/archive/individual/xserver/ ; Debian
  copyright for xorg-server 21.1.16,
  https://metadata.ftp-master.debian.org/changelogs/main/x/xorg-server/xorg-server_21.1.16-1.3+deb13u4_copyright
- **S20** Ubuntu packages: https://packages.ubuntu.com/noble/NAME and /resolute/NAME, file lists at
  https://packages.ubuntu.com/noble/amd64/NAME/filelist, and the all-suites search for gamescope
- **S21** Debian archive madison service,
  https://api.ftp-master.debian.org/madison?package=NAME&s=trixie&text=on (trixie is "stable")
- **S22** Desktop Entry Specification, recognized keys,
  https://specifications.freedesktop.org/desktop-entry/latest/recognized-keys.html
- **S23** LightDM: data/lightdm.conf, src/Makefile.am, src/seat.c, src/session-config.c,
  liblightdm-gobject/session.c, https://github.com/ubuntu/lightdm
- **S24** slick-greeter, src/slick-greeter.vala, https://github.com/linuxmint/slick-greeter
- **S25** GDM (GitHub mirror), libgdm/gdm-sessions.c, https://github.com/GNOME/gdm
- **S26** Cinnamon, data/xsessions/cinnamon.desktop.in and
  data/wayland_sessions/cinnamon-wayland.desktop.in, https://github.com/linuxmint/cinnamon
- **S27** winit at v0.30.13: src/platform_impl/linux/mod.rs, src/platform_impl/linux/x11/window.rs,
  FEATURES.md, Cargo.toml, https://github.com/rust-windowing/winit
- **S28** winit pull request 3264, https://github.com/rust-windowing/winit/pull/3264
- **S29** winit issue 4152, https://github.com/rust-windowing/winit/issues/4152
- **S30** Linux Mint 21.3 new features, https://www.linuxmint.com/rel_virginia_whatsnew.php
- **S31** Linux Mint 22 release notes, https://www.linuxmint.com/rel_wilma.php
- **S32** Linux Mint 22.3 new features, https://www.linuxmint.com/rel_zena_whatsnew.php
- **S33** Linux Mint, all releases, https://www.linuxmint.com/download_all.php (22.3 "Zena" is the
  newest on Ubuntu Noble)
- **S34** Linux Mint 27 beta, https://blog.linuxmint.com/?p=5120 and
  https://www.linuxmint.com/rel_adrien_whatsnew.php
- **S35** (the repo) Cargo.lock: winit 0.30.13, wgpu 30.0.2, egui 0.38.0;
  [humanityos-linux.md](../../../design/humanityos-linux.md)

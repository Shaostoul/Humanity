# HumanityOS Linux: HumanityOS as the whole screen of a computer

**Status: planned 2026-12-16, nothing built beyond step 0.** Asked whether to build step 1 now, the operator, 2026-12-16: "Not yet". No rung here is started until he says so. The operator, 2026-12-16, after the
one-line Linux install was proved on a fresh Ubuntu: "Since we're technically developing our own
file explorer, GUI and all of that... Are we essentially building our own "linux mint" but
HumanityOS?" Then, of the plan's first sketch: "Yes, write it". His questions on that sketch,
verbatim, are answered in section 4:

- On the web browser: "What are all the other ways we could improve upon this experience in our app?"
- On Wi-Fi, sound and display settings: "So an OS specific section and a HOS section?"
- On printing and an office suite: "How hard will this be?"

**Before any code (CLAUDE.md, "Every new tool gets compared before it is adopted"):** the comparison
of the programs that could run HumanityOS as the whole screen,
[the 2026-12-16 session compositor scan](../reference/research/2026-12-16-linux-session-compositors/README.md).
Where it and this document disagree, it wins and this document is corrected.

## 1. The short answer

No: HumanityOS is not becoming a Linux distribution, and this plan never makes it one. It is
becoming what a distribution's **desktop** is (the panel, the menu, the file manager, the settings,
the place programs are found and started), as one program that runs the same on Windows, macOS,
Linux and Android. Linux Mint is one desktop (Cinnamon) on one system (Ubuntu's packages); HumanityOS
is one desktop-like layer on every system.

What this plan adds is the **choice** to make HumanityOS the whole screen of a Linux computer, the
way Valve made Steam the whole screen of the Steam Deck: SteamOS is Arch Linux with Steam as the
first thing you see and an ordinary desktop one click away
([the 2026-12-16 consoles finding](../reference/findings/2026-12-16-consoles-handhelds-and-chromebooks.md)).
The kernel, the drivers and the system's packages always stay upstream's.

## 2. What a distribution is made of, and which parts HumanityOS builds

| Layer | What it does | Linux Mint | HumanityOS today | This plan |
|---|---|---|---|---|
| Kernel and drivers | Runs the hardware | Ubuntu's Linux kernel | The system's | Never ours |
| Base system | Thousands of packages and their security updates | Ubuntu's (Mint adds its own few) | The system's | Never ours; step 2 picks which upstream |
| Sign-in screen | Asks who you are, starts a session | LightDM with slick-greeter | The system's | Step 1 adds a "HumanityOS" choice to it |
| Compositor or window manager | Puts every program's window on the screen | Cinnamon's own, on X11 by default (a Wayland session is offered) | The system's | Step 1 borrows labwc; step 3 HumanityOS is it |
| Desktop shell | Panel, menu, notifications, tray | Cinnamon | The Apps page, the tray of the base service, notifications | Grows (section 4) |
| Everyday programs | Files, settings, browser, office | Nemo, Mint's settings, Firefox, LibreOffice | The Files page, Settings, the readable web; others listed on the Apps page | Grows (section 4) |
| Tools around the system | Installer, Update Manager, Driver Manager | Mint's own | `install-linux.sh`, the app's own updater | Step 2 |

## 3. The steps

Every step is a rung of the last one (CLAUDE.md's realistic-first rule): nothing here is a throwaway
look-alike of the end state.

### Step 0: Linux Mint, the one line, and HumanityOS at sign-in (exists)

[`install-linux.sh`](../../scripts/install-linux.sh) and [its guide](../user/install-linux.md)
(2026-12-16) take a person with no Linux experience from Windows to Linux Mint with HumanityOS in the
menu; Settings > Account > "When I sign in to this computer" (`src/gui/pages/settings/start_at_sign_in.rs`,
the base service's XDG Autostart entry) opens it when they sign in. Cinnamon stays around it.

### Step 1: a "HumanityOS" session on the sign-in screen

**The program that manages the screen: labwc** ([the scan](../reference/research/2026-12-16-linux-session-compositors/README.md),
which compared eleven: cage, Weston's kiosk shell, GNOME Kiosk, gamescope, sway, Smithay, niri,
cosmic-comp, X11 with no window manager, Ubuntu Frame and labwc). Why labwc:

- **It is already in the system's own packages** (Ubuntu 24.04, which Linux Mint 22 is built on:
  0.7.1; Debian 13: 0.8.3), so step 1 installs it with apt like any other package; HumanityOS bundles
  nothing and passes no copy of it on. Its licence is GPL-2.0-only (its `meson.build`); it runs as a
  separate program and no code of it enters ours.
- **It shows more than one window.** It is a stacking compositor (windows over windows), so Firefox
  or LibreOffice started from the Apps page opens over HumanityOS instead of replacing it. cage, the
  runner-up, is a strict kiosk: only one window is visible at a time.
- **HumanityOS can manage those windows.** labwc speaks wlr-foreign-toplevel (since 0.4.0), the
  Wayland protocol that lets one program list, raise and close the others' windows, so the Apps page
  can show what is open and switch to it.
- **It says what NVIDIA's driver needs:** the `nvidia-drm.modeset=1` kernel setting. sway, by
  contrast, refuses the proprietary driver unless told to ignore it.
- **Its settings are XML text files** in a folder we choose (`labwc -C <folder>`), so the person's
  own labwc settings, if any, are untouched, and ours can be edited in Notepad-style editors (CLAUDE.md,
  moddable with a text editor).
- HumanityOS runs inside it as a native Wayland program: winit, the windowing library the app uses,
  picks Wayland whenever a Wayland compositor is running. Programs written only for X11 still run,
  through Xwayland, which Ubuntu's labwc package installs.

One catch the scan found: labwc's `-S` option ("Run command on startup and terminate compositor on
exit", exactly a session around HumanityOS) arrived in 0.7.2, one release after Ubuntu 24.04's 0.7.1.
So on Linux Mint 22 the session runs `labwc -s <wrapper>`, and the wrapper runs `labwc --exit`
(there since 0.6.0) when HumanityOS ends. On Linux Mint 27 and Debian 13 the plain `-S` works; the
wrapper stays until 24.04 is no longer supported (judgement).

**The hardware notice (CLAUDE.md):** on NVIDIA's proprietary driver, the Settings control reads
`/sys/module/nvidia_drm/parameters/modeset` and, when it is not `Y`, says on the screen that the
HumanityOS session needs that setting, what it is, and that the usual desktop works without it,
instead of offering a session that would open on a black screen. Whether Linux Mint's Driver Manager
sets it is not known yet (the scan's open questions); the laptop answers it.

What the person sees: on the sign-in screen, beside "Cinnamon", a choice called "HumanityOS". Pick it
and the computer opens straight into HumanityOS, full screen, with no panel or desktop around it.
Sign out from HumanityOS (a control on its menu, new) and the sign-in screen is back, so the usual
desktop is always one sign-out away; the sign-in screen remembers the last choice.

The pieces:

1. **A session file** in `/usr/share/wayland-sessions/` (or `/usr/share/xsessions/`, by the
   compositor chosen) whose `Exec` starts the compositor with HumanityOS inside it.
2. **The in-app control, in the same increment (CLAUDE.md's GUI-first rule):** Settings > Account >
   "When I sign in to this computer" gains "Also offer HumanityOS as a whole desktop on the sign-in
   screen", which installs the compositor and the session file through the system's own password
   prompt (the person types it; HumanityOS never sees it), and removes them again. `install-linux.sh`
   offers the same as a question, and `--uninstall` removes it.
3. **Sign out, restart and shut down** on HumanityOS's own menu in that session, since there is no
   other panel to do it from (through logind, which Linux's session manager offers every program).
4. **A way out when HumanityOS will not start:** the session's start script falls back to the plain
   sign-in screen with a note, never a black screen.

What it does not do yet: draw another program's window inside HumanityOS (on an in-world monitor, for
example). Those windows sit over HumanityOS, managed by labwc; drawing them inside is step 3.

### Step 2: our own installer image

A Linux installer image built from Debian or Ubuntu with HumanityOS already in it and the step 1
session chosen by default, so a person puts it on a USB stick and never meets Cinnamon at all.
Security updates and hardware support still come from upstream, the way Mint gets them from Ubuntu.

What it costs, plainly: the image build (scripted, on GitHub's runners), testing on real hardware,
and helping people when it breaks. Linux Mint has a whole team doing exactly that. **Worth it only
when a real deployment needs it**, for example the Philippines village pilot's donated computers with
no Windows licence ([mobile-pilot.md](mobile-pilot.md) plans that pilot phone first). Until then step 0 and step 1 give nearly all of it.

Before an image ships, a dated legal finding (CLAUDE.md, "Research a legal question, then write it
down and date it") on at least: which upstream's trademark policy lets a derivative image be
distributed and how it must be named (Ubuntu and Debian each publish one); what each bundled
package's licence asks of a distributor (source offers); and California's Digital Age Assurance Act.
[The 2026-10-10 age-signals finding](../reference/findings/2026-10-10-california-ab-1043-age-signals.md)
records that its definition of an "operating system provider" leaves out one who distributes under
licence terms that permit copying and redistribution; whether an image of free software meets that
exemption is that finding's to answer, not this document's.

### Step 3: HumanityOS is the compositor (the 2030 end state)

HumanityOS itself puts every program's window on the screen: a program started from the Apps page
(Firefox, LibreOffice, a terminal) opens as a window inside HumanityOS, which can also draw that
window on an in-world monitor, the way the in-world screens already draw HumanityOS's own pages
(`in-world-screens.md`). This is what Valve's gamescope is to SteamOS and what cosmic-comp is to
System76's COSMIC desktop. In Rust the library for it is Smithay (MIT), which cosmic-comp and niri are
built on.

The shape the scan recommends (its section 3) is gamescope's own split: **a small compositor of ours on
Smithay, started by the session as a second mode of the one exe (`HumanityOS --compositor`, beside
the base service's `--background`), with the HumanityOS app as its privileged client** that chooses
what is shown. Not one process: Smithay's Vulkan renderer is, in its maintainer's words, a "Very early draft" (September 2026) and
a wgpu renderer is not on its maintainers' list, and in one process a crash in the 3D world would close
every other program's window with it. In two modes, the compositor uses Smithay's mature OpenGL ES
renderer today, the app stays the same program on every platform, and in-world monitors get other
programs' pixels through a screen-capture protocol Smithay already implements. Everything step 1
builds (the session file, signing out, the fallback, the window list over wlr-foreign-toplevel)
carries over; only labwc is swapped out.

Before any code is taken from niri or cosmic-comp (GPL-3.0) into this AGPL-3.0 workspace, a dated
finding answers the licence question.

It is the right end state because it answers section 4's hardest gaps without building them all
first: a real browser and a real office suite run as ordinary programs inside HumanityOS until our own
are good enough, and HumanityOS still owns the screen.

### Never

Our own kernel, drivers or base packages. Distributions already do that well, and every hour spent
there is an hour not spent on the parts only we build.

## 4. What HumanityOS needs before it can be someone's only screen

On step 0 nothing below is missing, because Cinnamon is still there. From step 1 each gap is either
built into HumanityOS or covered by a program HumanityOS starts, which opens as its own window over
HumanityOS (labwc) and, on step 3, inside it.

### 4.1 The web

Today: the readable web (`readable-web.md`: our own reader, no browser engine, no JavaScript, on
pages and on wall screens), the opt-in embedded Chromium for **watching** YouTube, Twitch and Rumble
only (`embedded-browser.md`, the operator's 2026-09-18 amendment), and "open in system browser" for
everything else. Every way to make that better, cheapest first:

1. **More of the web through the reader, with no engine.** Forms that work without JavaScript
   (search boxes are most of them), so searching a site works in place; a reading-mode pass that
   finds a cluttered page's article the way browsers' reader views do; tabs, bookmarks and history
   (history kept on this device only; bookmarks sealed in the vault so they follow the person);
   find in page; every page in the theme's colours and font size, which only a reader that draws
   pages itself can promise; save a page as a readable document into Files; print a page (4.3).
2. **Readers for open formats and protocols instead of their websites.** RSS and Atom feeds, the
   fediverse (ActivityPub: Mastodon, Lemmy), Gemini, Wikipedia's own API: each gives the content
   without the page, so it draws natively, follows the theme, tracks nobody and works on a wall.
   The Watch page and chat already do this for their own content.
3. **A download shelf** that puts what a page links to into the Files page, with the size asked
   first (CLAUDE.md: every download is asked first).
4. **A real engine, still drawn by us: Servo.** Servo is a browser engine written in Rust; the
   readable web's own design re-evaluates it yearly and says that "if it matures it slots behind
   the same view". This is the 2030 route to full web pages inside HumanityOS's own drawing (and on
   wall screens). It needs its own scan before adoption (licence, embedding interface, maturity,
   size).
5. **A real browser as a program HumanityOS starts.** Firefox or Chromium from the Apps page. On
   step 1 it opens as a window over HumanityOS (labwc stacks windows) and the Apps page can switch to
   it; on step 3 it opens inside HumanityOS. This covers every site that needs JavaScript (banks, web
   apps) at no build cost.
6. **Widening the embedded Chromium beyond video watching.** Possible (the 2026-09-18 spike measured
   it), but the operator limited it to video platforms on purpose: an operator decision, never this
   plan's.

Each rung keeps the reader's promises where it can: no tracking, no popups, inert pages on walls.

### 4.2 System settings: "This computer" beside HumanityOS's own settings

Yes, two kinds, and the line between them is already a rule the app follows: **HumanityOS settings
follow you** (your theme, words, privacy, controls: the same on every computer, synced through the
vault where they sync at all), **This computer's settings belong to the machine** (Wi-Fi, sound
devices, displays, Bluetooth, printers, battery, the system's own updates) and never sync, because
your laptop's Wi-Fi password means nothing on your phone.

So Settings gains one section, **This computer**, whose contents depend on the system:

- **On Windows, macOS, and Linux with its own desktop (step 0):** each row says what it is and opens
  the system's own settings at that spot (Windows has a published address for each settings page),
  because the system already does it well and duplicating it is superfluous (CLAUDE.md, KISS).
  The rows HumanityOS really owns stay HumanityOS's (which microphone a call uses, already in
  Settings > Audio).
- **On the HumanityOS session (steps 1 to 3), where there is no other desktop:** the controls
  themselves, talking to the system's own services through their published interfaces: Wi-Fi through
  NetworkManager, sound devices through the system's sound server (PipeWire or PulseAudio, whichever it runs), displays through the
  compositor (on step 3, HumanityOS's own), Bluetooth through BlueZ, printers through CUPS, battery
  through UPower. Each is a separate rung, Wi-Fi first (nothing else works without a connection).
- **The hardware plan folds in here:** mice, keyboards and other gear
  ([hardware-customization.md](hardware-customization.md), planned 2026-12-13) are This computer's
  too.
- **Infinite-of-X:** the rows are a data file (what the row is, its hint, which system it applies
  to, which backend or system page it opens), so a new system or a new kind of device is a row, not
  code.

### 4.3 Printing: modest

Every desktop system already has a print queue that knows the printers (CUPS on Linux and macOS, the
print spooler on Windows) and a print dialog that programs hand their pages to. So HumanityOS needs
two parts:

1. **Make the page.** A PDF of what is being printed (a document, a page, a recipe, a flyer). The
   everyday suite already chose Typst for this (`everyday-suite.md` 4.2, from its research's
   licence table): a Rust library, so it compiles in.
2. **Hand it to the system's print dialog** on Windows, macOS and Linux with a desktop; on the
   HumanityOS session, our own small print dialog (printer, copies, pages, colour) talking to CUPS.

The website already prints through the browser. Rough size (judgement): one or two weeks for the
first, the same again for our own dialog. The ways to hand a PDF to each system's dialog get a scan
before they are adopted.

### 4.4 Office documents: the hardest of the three

The plan exists: [everyday-suite.md](everyday-suite.md) section 4, with the dated finding that the
formats may be implemented (Microsoft's Open Specification Promise, OpenDocument's royalty-free
terms) and a research table of the Rust readers and writers. Its rungs, with a rough size for each
(judgement, for scheduling only):

| Rung | What | How hard | Why |
|---|---|---|---|
| 1. View | .docx, .xlsx, .pptx, .odt, .ods, .odp and PDF on the Files page and on wall screens | Moderate: weeks per format | Readers exist for spreadsheets and .docx; slides and OpenDocument text need our own crates; drawing reuses the readable web's document blocks |
| 2a. Edit spreadsheets | Cells, formulas, save as .xlsx and .ods | Moderate: a few months | The spreadsheet widget exists (FEATURES "Universal Spreadsheet / Nested-Row Widgets"); a formula engine and charts are the work |
| 2b. Edit documents | Letters, reports, CVs, save as .docx | Hard: many months | Rich text with pages, fonts, tables and images, and faithful .docx round trips, is the part LibreOffice has spent decades on |
| 3. Edit together | Several people in one document | Moderate | Designed already: a CRDT (Yrs ranked first) sealed like group messages; no new cryptography |
| 4. Slides | .pptx and .odp | Hard | No mature Rust library |

Full fidelity with every file Microsoft Office writes is years of work; "letters, budgets, flyers and
reading what others send" is months of rungs. Meanwhile LibreOffice stays on the Apps page, and on
step 2 it can be in the image from the first day, so office documents never block this plan.

One thing to recheck before rung 1: `everyday-suite.md` and its research (both 2026-11-14) say MuPDF,
the PDF renderer, "is AGPL, so it could only run beside us". The repository's code licence is
AGPL-3.0-or-later (`Cargo.toml`, `LICENSE`, last changed 2026-11-14), so whether MuPDF may now be
linked is a licensing question for a dated finding, not this document.

### 4.5 The smaller gaps of a whole desktop

On the HumanityOS session these become HumanityOS's job too, each a small rung when step 1 is built:
locking the screen (and asking for the password to unlock, through the system's own PAM, never our
own password store), the clipboard between programs, which program opens which kind of file
(already half there on the Files page), notifications from other programs (the freedesktop
notifications service), an on-screen keyboard for touch screens, and the system's own updates (step
2: shown in Settings > Updates beside HumanityOS's own).

## 5. Order and what is next

1. **Step 1, rung 1:** the session file (`/usr/share/wayland-sessions/humanityos.desktop`:
   `Name=HumanityOS`, `Type=Application`, `TryExec=labwc`, an `Exec` that runs the wrapper inside labwc)
   and labwc with our own settings folder, installed by `install-linux.sh` on request and by the
   Settings control, with the NVIDIA modeset notice; the Apps page's list of open windows over
   wlr-foreign-toplevel; sign out, restart and shut down on
   HumanityOS's menu in that session; the fallback when HumanityOS does not start. Tested in CI the
   way `install-linux.yml` tests the install (the session file is valid, the compositor is installed,
   uninstall removes both), and by hand on the laptop.
2. **This computer, rung 1:** the section and its data file, with "open the system's own page" rows
   on Windows and Linux with a desktop.
3. **This computer, rung 2:** Wi-Fi on the HumanityOS session.
4. **Printing, rung 1:** Typst PDF and the system's print dialog.
5. **Office documents, rung 1:** viewing, per `everyday-suite.md`.
6. **Step 3:** a design of its own for the Smithay compositor mode (the scan already compared the
   alternatives), after a dated licence finding on learning from niri and cosmic-comp.
7. **Step 2:** when a deployment needs it, after its legal finding.

Nothing here is scheduled in `docs/PRIORITIES.md` yet; this document is the plan the operator asked
for, and each rung waits for his go-ahead like any other.

## 6. Questions for the operator

- Step 1's name on the sign-in screen: "HumanityOS" (the app), never "Project Universe" (the game's
  title since 2026-12-14, `base-service.md` piece 1e)? This document assumes "HumanityOS", since the
  session is the whole app and the game is one place inside it.
- Should the HumanityOS session be offered by default on a fresh install by `install-linux.sh`, or
  only when asked? This document assumes only when asked.

## Files

Nothing is built for steps 1 to 3 yet. Step 0's files: `scripts/install-linux.sh`,
`scripts/tests/install-linux.test.js`, `.github/workflows/install-linux.yml`,
`docs/user/install-linux.md`, `src/gui/pages/settings/start_at_sign_in.rs`,
`crates/humanity-core/src/platform/autostart.rs`.

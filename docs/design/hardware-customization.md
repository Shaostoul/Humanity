# Hardware: setting up mice, keyboards and other gear inside HumanityOS

<!-- planned files: src/hardware/ data/hardware/actions.toml web/pages/settings-hardware.js
src/gui/pages/settings/hardware.rs -->

**Status: planned 2026-12-13, nothing built.** The operator, after his new mouse froze: "since I often
change hardware, maybe every other year and constantly have to learn new software, what if we build
device handling/customization via HumanityOS? Like instead of depending on these other softwares to
include everything and actually be safe to use." Then: "Sounds like a good idea, let's add it. ... I
don't want to develop until we have the full idea fleshed out." This document is that full idea; the
rungs at the end are the build order, once he gives the go-ahead.

**Before any code (CLAUDE.md):** the comparison of existing open tools,
[the 2026-12-13 hardware tool scan](../reference/research/2026-12-13-hardware-customization/README.md), and the dated legal finding on
learning makers' private settings formats,
[2026-12-13-device-settings-formats.md](../reference/findings/2026-12-13-device-settings-formats.md).
Where they and this document disagree, they win and this document is corrected.

**What the legal finding means for this design** (its short answer, "Probably yes, on the sources
read", is one AI's reading of public sources, not legal advice; the judgement calls below are this
document's, kept apart from the finding's facts):

- A settings format (which command does what, the message length, the checksum rule) is treated as
  an unprotected method of operation on every source it read; a maker's **code** is protected. So
  HumanityOS takes formats, in its own words and layout, and never pastes a maker's script or app code.
- **Prefer route (a), the maker's public settings page, and (c), facts from other open projects.**
  Recording a maker's Windows app (route (b)) is lawful in the EU and UK even against a contract, but
  US courts have enforced clicked licences that forbid it: read the app's licence before using (b).
- **Code from other projects only where its licence allows** (the finding quotes the FSF: GPL-2.0-only
  code cannot go into an AGPL-3.0 program; GPL-2.0-or-later, LGPL and MIT can, with their terms). Device
  files are written fresh from facts, because `data/` is CC0 and no open licence lets a copied file be
  relabelled CC0.
- **Stop at encryption or a signature.** A device whose settings channel must have encryption or a
  signature defeated brings in the anti-circumvention law; that device waits for new research.
- **Harm to a device** is the open question the finding leaves for a lawyer; the safe-write pipeline
  (section 3.4) is the engineering answer either way.

**Code it builds on (exists today):** `src/gui/pages/settings/` (the Settings page,
[settings-page.md](settings-page.md)), `data/keybinds.toml` and `data/keymaps.ron` (the app's own key
bindings, Settings > Controls, [input-and-key-bindings.md](input-and-key-bindings.md) and
`docs/user/creating/key-bindings.md`), `src/engine/frame_mouse.rs` (the app's mouse input),
[base-service.md](base-service.md) (the remap duty). **Planned new files:** `src/hardware/` (inventory,
checks, layouts, the safe-write pipeline), `data/hardware/devices/*.toml` (one file per device family),
`data/hardware/actions.toml` (the actions a button can do), `src/gui/pages/settings/hardware.rs`, and the
web mirror's `web/pages/settings-hardware.js`.

**Working name:** "Hardware", a new section of Settings, not a new page (the no-duplicate-pages rule).
"Devices" is taken: in HumanityOS it means my other computers and phones (213 strings in `en.json`).
The name is the operator's to confirm (section 9).

## 1. What it is for

- **One app, whatever hardware.** Learn HumanityOS once instead of a new vendor app with every new
  mouse or keyboard. A person's layout is stored as intentions ("thumb button 1 shows the desktop"),
  not as one device's button numbers, so it carries over to the next mouse.
- **Safe to use.** Vendor tools are closed, run with broad access and sometimes misbehave. On
  2026-12-13 the operator's E9 Pro tools showed both kinds of trouble: the desktop app polled the mouse
  about 128 times a second and used about 14% of a processor core while idle, and the maker's web page
  writes its own defaults into the mouse before reading what is there. HumanityOS reads first, backs
  up, shows the change, and only then writes.
- **Find out what is wrong.** The same day, a raw input logger proved that the E9 Pro's freezes were in
  the mouse (the wheel still worked during a freeze, on two USB controllers, with no vendor software
  running), which settled "software or hardware?" with evidence. That logger becomes a permanent check
  anyone can run, with a report to send a maker or attach to a return.
- **For everyone.** One-handed layouts, sticky modifier keys, smoothing for a shaking hand and slower
  double-clicks serve the mission (all humans), not only gamers.
- **Stress-free, wherever you are.** The operator, 2026-12-14: "Like I want to make using
  computers/gaming consoles to be as enjoyable as possible and stress free as possible." He sees
  HumanityOS as the software people would carry with them between the stars, and the game as a way to
  live any point in that future or the past. Your layouts follow you: across your own computers, and in
  a pocket, since HumanityOS already runs from a USB drive with its settings beside it (section 9).

## 2. How it works: what is standard and what is not

Every USB and Bluetooth keyboard and mouse reports key presses, clicks, movement and scrolling in one
shared standard format (the HID usage tables), which is why they work without a driver. The operating
system already handles that part for every device; HumanityOS builds nothing there.

Everything else (DPI, polling rate, lift-off distance, lighting, button maps saved in the device, sleep
timers, battery level, firmware) travels over a private settings channel with each maker's own
commands. There is no standard. Many brands rebadge a few factory designs, though: the E9 Pro's web page
is published by its maker, Shenzhen Yuandaxin, and serves other models from the same template. So one
description often covers many brands.

That splits the feature into two layers:

| | PC-side layer | Device-side layer |
|---|---|---|
| Works with | every keyboard and mouse (on Windows, all keyboards together and all mice together: section 3.3) | each device family someone has described |
| Needs the maker's commands | no | yes, one device file per family |
| Keeps working with HumanityOS closed | only through the base service's remap duty | yes, saved in the device |
| Games' anti-cheat | some ignore or flag pressed-for-you input | looks like real hardware |
| Examples | remaps, macros, per-app profiles, layers, accessibility, checks | DPI, polling, lift-off, lights, onboard buttons, sleep |

**Rule of thumb:** put a layout into the device when it can store it; let the PC side do only what the
device cannot.

## 3. The parts

### 3.1 What is plugged in (inventory)

One list of every keyboard, mouse, keypad, controller, deck, webcam and monitor, each with: how it is
connected (cable, 2.4 GHz receiver, Bluetooth), which USB controller it sits on (the E9 diagnosis needed
this), the driver the operating system uses and any extra filter driver in its path, which vendor apps
are running that talk to it (two programs talking to one device at once causes trouble, and the E9's
manual says so), its battery when the device reports one, and whether HumanityOS has a device file for
it. Read-only; nothing is sent to the device.

**New hardware gets a welcome.** The moment the operator described (a new mouse every other year) is
when HumanityOS helps most, so the first time a device is plugged in, one calm notice offers three
things, each skippable, never repeated for that device: **check it** (the tester, while a return is still
easy), **bring my layout over** (roles to roles, 3.3), and **add it to my Stuff** (3.9).

### 3.2 Checks (the tester)

Run on demand, on one chosen device, reading only that device's input and keeping timings, never what
was typed or where the pointer went:

- **Movement freezes:** sudden stops from steady movement, whether buttons and the wheel still arrive
  during them (the E9 test), and disconnects.
- **Polling rate and its steadiness.**
- **Button chatter:** one press seen as two clicks, the most common worn-switch fault.
- **Keys:** stuck keys, how many keys register at once (rollover), keys that block each other (ghosting).
- **Scroll wheel:** skipped or reversed steps.
- **A health report:** a plain text file of the results with the device's identity and the date, to send
  to a maker's support or attach to a return.
- **Every key and button, whatever the device.** The tester draws the device from a layout picture kept
  as data, one file per shape (full-size keyboards, tenkeyless ones without a number pad, 75% and 60%
  ones, keypads, mice with twelve thumb buttons, button decks), so a new shape is a new file, not code
  (infinite-of-X). Anything the device sends that its picture lacks (F13 to F24, media keys, a language
  key, a code nobody has named) appears in an **Inputs not on the picture** list, with "Add to the
  picture", which starts a device file for it. Nothing a device sends is invisible.
- **The limits are the computer's, and the tester says so.** Windows passes ordinary programs five mouse
  buttons (left, right, middle, back, forward) and both wheels. Mice with more buttons, such as
  twelve-button MMO mice, often send the extra ones as keyboard keys (the tester shows them, naming the
  mouse as the sender) or on the maker's own channel, which the tester reads from the device where a
  device file describes it. Keyboards send from a table of a few hundred standard key codes, media keys
  from another; the tester shows whichever arrive.
- **The same tester from the Testing page.** The Testing page (the development checklist in the Dev
  menu) opens this tester: one tester, two ways in.

### 3.3 Layouts (PC-side)

- **Actions, not buttons.** `data/hardware/actions.toml` lists what a button or key can do: a key or
  combination, a mouse button, a media key, "show the desktop", open an app, run a macro, switch DPI,
  switch layer, switch profile, any HumanityOS action already in `data/keybinds.toml`. A layout says
  which physical control does which action.
- **Carrying a layout to new hardware.** A device file names its controls by role where it can ("thumb
  front", "thumb back", "keypad 1"). Moving to a new device maps roles to roles, then shows what did not
  fit for the person to place. The tool scan found nothing that already does this; its parts are Steam
  Input's actions, SDL's standard controller layout, QMK's community layouts and the W3C key codes.
- **The same feel on a new mouse.** Pointer speed is counts per inch (the mouse) times the computer's
  pointer setting, so a new mouse with a different DPI feels wrong until both are matched. HumanityOS
  keeps the feel in real units, centimetres of hand movement per screen width, and sets the new mouse's
  DPI (device-side) or the pointer setting to keep it. A device's real DPI often differs from its label,
  so the tester can measure it: move the mouse along a ruler or the long edge of a bank card (85.6 mm),
  and it counts. Project Universe stores its own look sensitivity the same way, in degrees of turn per
  centimetre, so the game feels the same on any mouse.
- **One keyboard differently from another: not on Windows, and the screen says why.** Windows mixes
  every keyboard into one stream and every mouse into another before any ordinary program sees them.
  Microsoft: "An application can't request to receive input from only one particular device", and of
  its own key mapper, "It isn't currently possible to create a map on a per-keyboard basis." Only a
  kernel driver can tell them apart, and we never ship one (section 5); the one free driver that does,
  Interception, is non-commercial only, closed, last released in 2017, and refused by some anti-cheat.
  So on Windows a PC-side layout applies to all keyboards, or all mice, at once; a layout for one
  device alone goes into the device itself (the device-side layer, which also follows it to another
  computer). Linux can do it per device (section 5). This is a platform holder's limit, said as one
  (CLAUDE.md, "Saying what we will not build, and why"). Reading which device sent each event is fine
  everywhere, so the checks and the inventory stay per device.
- **Layouts kept for each device, sent to it on Apply.** The operator, 2026-12-14: "Can we save layouts
  for specific devices to be loaded onto those devices in HOS and then push the update when we push the
  apply button or whatever?" Yes, for every device that has memory of its own and a device file:
  - HumanityOS keeps one layout per device, matched by its identity and, where the device reports one,
    its serial number, so two identical mice can hold different layouts.
  - Editing changes nothing in the device until **Apply**. Apply runs the safe-write pipeline (3.4): it
    shows what will change, backs up what the device holds now, writes, reads it back, and says it
    matched.
  - The editor shows the device's own limits as you go (how many profiles it holds, how long a macro may
    be, which controls can be reassigned), so a layout never promises what the device cannot store.
  - Once applied, the layout lives in the device, so it works per device on Windows, with HumanityOS
    closed, on another computer, and in games that ignore inserted input.
  - When a known device is plugged in, HumanityOS checks that it still holds the saved layout and offers
    to send it again. It never writes without a click, unless the person switched on "Keep this device
    matching my layout" for that device.
  - A device with no memory of its own, or with no device file yet, gets the PC-side layout for all
    keyboards or all mice, and the screen says why.
  - Considered and not used: pairing each hooked key press with the Raw Input report that names its
    device. It depends on matching two separate Windows reports of the same press, which is fragile, and
    adds work inside a hook that Windows removes if it is slow (section 5).
- **Profiles per app**, switched when that app comes to the front; **layers** (hold a control to
  change what the others do); **macros** with delays, recorded or typed. **Games' rules on macros:**
  some games ban automation wherever it runs, in a program or in the device (Counter-Strike 2: "We are
  no longer going to allow automation (via scripting or hardware) that circumvent these core skills").
  So a macro or a "last key wins" feature says on the screen, beside its switch, that some games forbid
  it, and per-app profiles can turn macros off for a named game. DPI and polling are settings, not
  automation.
- **Accessibility:** sticky modifiers, one-handed layouts, a hold-to-click delay, slower double-clicks,
  pointer smoothing for a shaking hand.
- **The game reads it too:** in-game hints show the person's own device's button, and the game's
  bindings in Settings > Controls can be set by pressing a mouse's extra buttons.
- Runs inside the app first; the base service's remap duty carries it while the app is closed.

### 3.4 Device settings (device-side): the safe-write pipeline

Every change to a device goes through the same steps, in this order, with no shortcut:

1. **Identify** the device by its USB or Bluetooth identity and the settings channel its file names.
2. **Read** what the device reports about its current settings. Where a device cannot report a value,
   the screen says "unknown" rather than pretending.
3. **Back up** what was read to a text file in the data folder, dated, before anything is written.
4. **Show** exactly what will change, in words, with what each setting does and costs.
5. **Write** only commands the device file lists, in the shapes it lists, with its checksum rule.
6. **Read back** and compare; a mismatch is shown and the backup offered.

Also: **import from vendor apps** where their saved profiles are readable (the E9's desktop app keeps
its profiles as plain INI text in UTF-16, `.psf` files), and **export and share** a device's settings
as a file.

### 3.5 Lights

Zones or per-key colours and the device's own effects. **The lighting standard first:** a device that
speaks HID LampArray (the standard behind Windows Dynamic Lighting) needs no device file for its
lights; HumanityOS drives it over HID itself, since Windows only lets a background program use Dynamic
Lighting from a packaged app, and our exe is not packaged. Other devices get their lights from their
file. **Lights as notices:** a flash
for a mention or an incoming call, through the base service. Cosmetic and local only; never sent
over the network (CLAUDE.md's compute budget).

### 3.6 Other hardware, later

- **Game controllers:** the `gilrs` crate, with the community controller database
  (SDL_GameControllerDB, zlib licence) shipped as an editable data file; its `xinput` feature in the
  base service, because its default on Windows needs a focused window. It has no Android support; the
  phone keeps its own input.
- **Stream Deck and similar button decks:** HumanityOS actions on its keys, with icons, through Elgato's
  own published protocol (the `elgato-streamdeck` crate, MPL-2.0, which may be combined with AGPL).
- **Webcams:** brightness, focus and exposure through the USB video standard (UVC), which every webcam
  speaks, using `nokhwa` (Apache-2.0) over each system's own camera layer.
- **Monitors:** brightness and input switching through the monitor control standard (DDC/CI), with
  Windows' own Monitor Configuration API and ddcutil as the Linux reference.
- **Audio interfaces and headsets:** mostly the operating system's job; only where a device has extra
  controls of its own.

### 3.7 Firmware, last if ever

Updating a device's firmware is how devices get bricked. Not in any early rung. If ever: only an image
the maker published, its checksum verified, the person warned in plain words, never from a device file
or the community library.

### 3.8 A shared library of device files

Device files shared through HumanityOS's federation as signed objects, each with "checked on real
hardware" marks from the people who tried it. A file can only describe commands in the allowed shapes
(settings, lights, buttons); a file that tries anything firmware-shaped is refused. A file from someone
the person does not know is marked so, and the first write from it asks.

Two things grow out of the library:

- **Before you buy:** a public list on the website of the hardware that has a device file, and how
  many people checked it, so someone choosing their next mouse can pick one HumanityOS already knows.
- **Known problems, shared:** a health report a person chooses to share (never automatically) adds to
  that device's page, so "this model's pointer freezes" is something the next buyer can see, with the
  evidence, rather than a rumour.

### 3.9 Making hardware last, and keeping track of it

Replacing hardware costs money many people do not have (the mission is ending poverty), and a worn
part is often fixable in software:

- **Worn switches:** a filter for button and key chatter (one press seen as two) that ignores a second
  press arriving within a few milliseconds. In the device where it has the setting (the E9 Pro's maker
  app has a "Debounce Time"), otherwise PC-side, for all mice or all keyboards at once on Windows (3.3).
  The tester finds the fault; the filter offers itself beside the result.
- **Health over time:** each check's result is kept with the device, so "the chatter started in March and
  is getting worse" is visible, and a return or a claim has dates behind it.
- **Linked to Stuff** ([stuff.md](stuff.md), what you own): "Add to my Stuff" fills in the model and serial
  number; the person adds where and when they bought it and when the warranty ends (Stuff's planned
  receipts and warranty fields). A health report attaches to that thing, and a calm notice comes before a
  warranty ends while a fault is on record, because that is when a return is still possible. One list of
  what you own, so Hardware does not grow a second one (no duplicate pages).
- **New firmware, as news only:** a device file can carry the newest firmware version its contributors
  know of and where the maker publishes it; when a device reports an older one, Hardware says so and
  links the maker's page. HumanityOS never flashes firmware itself (3.7).

## 4. Data and modding

Everything a person might change is a text file Notepad can edit, read again when it changes
(the moddable rule); the code holds what an action does, never which device or command.

**A device file** (`data/hardware/devices/<family>.toml`) holds, for one family:

- **who it is:** names, brands, the USB or Bluetooth identities it matches, the settings channel;
- **what it has:** controls with roles and their places on a picture, DPI range and steps, polling
  choices, lift-off choices, lighting zones and effects, power settings, battery;
- **how to talk to it:** the message length, the padding byte, the counter, the checksum rule, and each
  command as a template of bytes with named fields;
- **how to read it back,** where the device can report.

What the E9 Pro's web page showed on 2026-12-13 (read from its code, nothing sent): settings go as
30-byte messages in feature report 6, laid out as command number, a counter, 1, then the values, padded,
with a checksum; command 4 sets the polling rate (125, 250, 500, 1000 Hz), 5 the lift-off distance
(1 or 2 mm), 7 sleep and wake, 8 angle snap, motion sync and ripple control; the device answers success
through feature report 6, reports its status through feature report 5, and sends live state (DPI level,
polling rate, lighting mode) as input report 4. This was learned the way the legal finding calls
cleanest (route (a), the maker's public page, which states no licence or terms); only the facts are
noted, never the page's code, so the design fits real hardware.

**A layout file** (`<data folder>/hardware/layouts/*.toml`): profiles, each mapping roles or controls to
actions, which apps switch to it, its layers and macros.

## 5. Interfaces

| Where | Reading input for checks | Device settings channel | PC-side remaps |
|---|---|---|---|
| Windows | Raw Input, per device | the HID API on the device's vendor channel, as an ordinary program; no driver | keyboard and mouse hooks plus inserted input, all keyboards (or all mice) together; administrator windows only with the opt-in elevated start |
| Linux | evdev | hidraw, after a one-time permission rule | below the desktop, per device: take the real device (evdev) and present a remapped virtual one (uinput); keyd and xremap are the references (Wayland blocks hooks) |
| macOS | IOKit HID | IOKit HID | simple key swaps through the system's own `hidutil`; full remapping later, with the Input Monitoring permission |
| Android | the app's own input | USB host, with the person's permission | not offered |
| Website | pointer and keyboard events in the page | WebHID, only in Chromium browsers (Chrome, Edge, Opera) | not possible |

**No kernel drivers, ever:** Windows only loads drivers Microsoft has signed, and a driver bug takes down
the whole computer. Everything here runs as an ordinary program.

**The libraries** (from the tool scan): the `hidapi` crate with its `windows-native` and
`linux-native-basic-udev` features, so no C code on Windows or Linux; `hidreport` and `hut` to read a
device's descriptor; `async-hid` as the alternative. Not `nusb` or `rusb`: on Windows they reach a HID
device only by replacing its driver with WinUSB. The device file format is modelled on libratbag's
`.device` files (MIT), which already describe devices as data. Keyboards that speak VIA use QMK's VIA
protocol (GPL-2.0-or-later), with VIA's keyboard definitions (GPL-3.0) read as data.

**Keyboard and mouse hooks on Windows** are removed by Windows without notice if one call takes longer
than its limit (at most 1000 ms since Windows 10 1709: "There is no way for the application to know
whether the hook is removed"). So the hook thread does nothing but pass events on, and HumanityOS
checks that its hook is still being called and says so if it is not.

The web mirror follows native (CLAUDE.md): inventory and checks in the page, device settings through
WebHID where the browser has it, saying plainly where it does not.

## 6. Rules that must stay true

1. **Read and back up before every write**; the safe-write steps in 3.4 are never skipped.
2. **Only commands a device file lists**, in its shapes; never a raw byte string typed by a person.
3. **Nothing leaves the computer:** no device data, no key presses, no telemetry.
4. **Key presses are never stored,** by the checks or the remaps.
5. **Detect a vendor app talking to the same device** and say so before writing.
6. **Every setting says what it changes and what it costs,** in plain words with a hint and glossary
   cards (DPI, polling rate, lift-off distance, motion sync, ripple control, angle snap, debounce,
   firmware), the graphics-settings rule applied here.
7. **Say plainly when a device is not supported** and what works instead (the PC-side layer), never a
   silent gap (CLAUDE.md, "Say plainly when a person's hardware cannot run something").
8. **When a law, a patent or a platform holder's rule stops something,** say which one, on the screen
   where the person meets it (CLAUDE.md, "Saying what we will not build, and why").
9. **Formats, never a maker's code:** device files and `src/hardware/` are written from facts in our
   own words; another project's code comes in only where its licence allows (the legal finding).
10. **No defeating encryption or signatures** on a settings channel without a new dated legal finding.

## 7. Limits and known gaps

- **Anti-cheat:** some games ignore or flag inserted input from any program; device-side settings avoid
  that, but not a game's rule against automation, which covers macros stored in the device too (3.3).
- **Per-device layouts on Windows** need the device itself (3.3).
- **Administrator windows:** remaps reach them only with the opt-in elevated start (base-service.md).
- **Devices nobody has described** get the PC-side layer and the checks, not device settings, until a
  file exists.
- **Bluetooth:** some makers put their settings channel somewhere WebHID and the HID API cannot reach;
  those devices may need their cable or receiver for settings.
- **Wireless receivers** relay commands to the device; a few settings may only work wired.
- **We can only check hardware someone owns;** contributed files carry their "checked on real hardware"
  marks for that reason.

## 8. What is next: the rungs

0. **Before code:** the research scan and the legal finding, both done 2026-12-13. The finding says
   rungs 3, 4 and 7 can be built if we take formats and never code, prefer the public page and open
   projects' facts, and stop at encryption (the top of this document).
1. **Settings > Hardware: inventory, checks and the health report.** No maker's commands. Works for every
   device, native first, then the web mirror. With it: the welcome for new hardware, the DPI measurement,
   health kept over time, and "Add to my Stuff".
2. **Layouts on the PC side, in the app:** actions, roles, profiles per app, layers, macros,
   accessibility, the same feel on a new mouse, and the chatter filter. Then the base service's remap
   duty (base-service.md, rung 7).
3. **Device settings:** the safe-write pipeline, the device file format, the E9 Pro's file first (most
   of its format is already known), import from vendor profiles.
4. **More families:** VIA and Vial keyboards (an open protocol hundreds of keyboards speak), then the
   families the research's open projects describe, where their licences allow.
5. **Lights:** HID LampArray devices first, then device files; then lights as notices.
6. **Controllers, button decks, webcams and monitors.**
7. **The shared library of device files** over federation.

Last, if ever: firmware (3.7).

## 9. The operator's answers (2026-12-14)

1. **The name is Hardware:** "Agreed." The line between the two words, for the glossary: **devices** are
   what HumanityOS runs on and what hold your key (your computers and phones, on the Devices page);
   **hardware** is what you plug into them. He asked whether that means "devices are smart, hardware is
   dumb", and whether there is an official "smartware". There is no standard term "smartware" (it turns
   up as product names); the trade's word for this gear is "peripherals", and "hardware" is the plainer
   one. A keyboard with its own chip is still hardware here: what makes something a device is that
   HumanityOS runs on it.
2. **The checks on the Testing page too:** agreed, and widened to any device with any number of extra or
   macro keys (3.2).
3. **Layouts follow the person across their computers,** opt-in, through synced folders or the sealed
   notes: "Agreed, that'd be lovely." HumanityOS can already run from a USB drive: portable storage keeps
   its settings beside the exe ([config-and-data-folders.md](config-and-data-folders.md)), so layouts
   travel in a pocket too. On a computer that is not yours, unlock with the passphrase each time, never
   "Remember on this device"; the unlock screen says so when it runs from a removable drive.
4. **Warnings on macros that games forbid:** "Good to warn as to prevent bans." (3.3)
5. **Layouts kept per device and sent on Apply:** the bullet in 3.3.

## 10. Where to look

- The base service that carries remaps: [base-service.md](base-service.md).
- The app's own key bindings: `docs/user/creating/key-bindings.md`.
- Words, hints and the glossary: `docs/design/ui-system.md`.
- Data rules: `docs/design/infinite-of-x.md`.
- The E9 Pro diagnosis that started this: the operator's session of 2026-12-13 (the journal entry of
  that day).

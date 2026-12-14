# Hardware customization: the open tools for device settings, remapping, controllers, decks, webcams and monitors (researched 2026-12-13)

**Researched 2026-12-13** (Pacific time). Why: after his new mouse froze, the operator asked for
HumanityOS to take over from the makers' mouse and keyboard apps: "since I often change hardware,
maybe every other year and constantly have to learn new software, what if we build device
handling/customization via HumanityOS? Like instead of depending on these other softwares to include
everything and actually be safe to use." The design this scan serves is
[hardware-customization.md](../../../design/hardware-customization.md) (planned the same day, nothing
built); its remap duty lives in the base service, [base-service.md](../../../design/base-service.md). CLAUDE.md's
rule applies: "This, research better alternatives, is something we want to consider every time we
learn of new tools."

**What this is not.** It is not a legal opinion. Licences are quoted; the classes in section 1 say only
what each licence text and the Free Software Foundation's licence list say. Whether HumanityOS may
learn a maker's private settings format at all is the separate finding the design names,
`docs/reference/findings/2026-12-13-device-settings-formats.md` (not yet written when this scan was).

**How this was read.** GitHub repositories, licence files, READMEs and source headers through GitHub's
REST API with `gh api` (github.com's robots.txt points crawlers at "an extensive API"; api.github.com
serves no robots.txt); crates.io's public API, one request every 1.5 s (its robots.txt: "User-agent: *"
and an empty "Disallow:"); Microsoft Learn (its robots.txt disallows only answers, search and PDF
paths); docs.kernel.org (no robots.txt); MDN's page and its browser-compatibility data from the
`mdn/browser-compat-data` repository; the WebHID standard's repository (`whatwg/hid`); usb.org,
vesa.org, ddcutil.com, docs.elgato.com, partner.steamgames.com, developer.apple.com's archive,
playvalorant.com, support.riotgames.com, us.forums.blizzard.com, gamingonlinux.com and gnu.org (robots
read for each; none disallows the pages read; gnu.org asks for a 4 s crawl delay, kept). GitLab's
robots.txt disallows `/api/v*` and `/*/raw`, so OpenRGB was read from its GitHub mirror and gilrs from
its crates.io README and GitHub mirror. gitlab.freedesktop.org's robots.txt disallows Claude's agents
by name ("Disallow: /"), so nothing there was read. One slip to declare: api.steampowered.com's
robots.txt is "Disallow: /" for everyone, and one request was sent in the same command that read it,
before the rule was seen; nothing from that response is used here (Valve's words below are quoted
from GamingOnLinux's article). **Nothing was downloaded, installed, built or run.** Every number of
stars, downloads and dates is as read on 2026-12-13.

## Facts found on the way

1. **Windows cannot remap one keyboard differently from another without a kernel driver.** Microsoft:
   "An application can't request to receive input from only one particular device." The registry's
   key mapper is no way round it: "It isn't currently possible to create a map on a per-keyboard
   basis." PowerToys' own FAQ says the same. The one free filter driver that does it, Interception, is
   free only "For non-commercial purposes", its driver source is only in the paid licence, its last
   release is 2017-05-12 ("Tested from Windows XP to Windows 10"), it has an open bug since 2016 that
   stops devices after enough replugs, and players report FACEIT and Easy Anti-Cheat refusing it. Under
   the design's "no kernel drivers, ever", per-device remaps on Windows are out, and the design should
   say so on the screen. Per-device *reading* is fine: Raw Input names the device for every event.
2. **Device-side settings on Windows need no driver, by Microsoft's own design.** Microsoft tells makers:
   "Vendors should create separate, vendor specific, TLCs to exchange proprietary data between their
   HID client and the device." `HidD_SetFeature` is a user-mode call ("Only user-mode applications can
   call HidD_SetFeature."). The catch: "The system opens all keyboard and mouse collections for its
   exclusive use." A device that puts its settings inside its keyboard or mouse collection rather than a
   vendor collection may be unreachable. The E9 Pro is not such a device, by inference: its maker's
   page works in Chrome through WebHID, and WebHID's blocklist refuses every report in a mouse,
   keyboard or keypad collection, so its feature report 6 must sit in a collection outside those.
3. **"Device-side looks like real hardware" does not make automation safe.** Valve's rule for Counter-
   Strike 2 (2024-08-19) names hardware as well as scripts: "We are no longer going to allow automation
   (via scripting or hardware) that circumvent these core skills", detected by behaviour: "players
   suspected of automating multiple player actions from a single game input may be kicked from their
   match." Settings such as DPI and polling rate are not automation; a macro or a "last key wins"
   feature is, wherever it runs. The design's table row on anti-cheat should say this.
4. **Most of the device knowledge is GPL-2.0-or-later, which an AGPL-3.0 project's licence text lets it
   take.** OpenRGB, Solaar, OpenRazer, Vial, QMK's VIA code, Piper's files and ddcutil all carry "or
   later" grants, which reach GPLv3 and from there AGPL's section 13. The exceptions found: ckb-next
   (Corsair) says "version 2" with no "or later" seen; SharpKeys is Ms-PL ("incompatible with the GNU
   GPL", the FSF); gloriousctl is EUPL-1.2, whose own appendix lists AGPL v3; Interception and
   LuaMacros give nothing usable. libratbag, the best model for one file per device family, is MIT.
5. **Windows already has a standard for lighting.** Dynamic Lighting drives devices that implement the
   HID "LampArray" standard, with no per-maker file. Background ("ambient") control needs the app to
   have package identity: "App identity is required for ambient applications such that user
   preferences can be determined at runtime." and "If you have an unpackaged app, there are additional
   steps required to obtain the application identity." (full MSIX, or Microsoft's sparse package with
   an external location). HumanityOS ships an unpackaged exe, so either a sparse package is added or
   the app drives LampArray devices over HID itself (OpenRGB has a `HIDLampArrayController` that does).
6. **Low-level hooks die silently if they are slow.** "on Windows 7 and later, the hook is silently
   removed without being called. There is no way for the application to know whether the hook is
   removed." The limit is at most 1000 ms on Windows 10 1709 and later, and "the thread that installed
   the hook must have a message loop." The remap duty's hook thread must do no work of its own and must
   check that it is still being called.
7. **WebHID is now a WHATWG standard, still Chromium-only on the desktop.** Chrome 89, Edge and Opera;
   not Firefox (Mozilla's position: negative), not Safari (WebKit's position: oppose), and not Chrome on
   Android, "because Android itself does not provide a direct API for accessing HID devices".
8. **Elgato documents the Stream Deck's HID protocol itself**, and gilrs (the usual Rust gamepad crate)
   does not support Android and on Windows needs a focused window by default. Both shape rung 6.

## 1. Licences: what an AGPL-3.0 project may do with each

HumanityOS is AGPL-3.0 (`LICENSE`: "GNU AFFERO GENERAL PUBLIC LICENSE Version 3, 19 November 2007").
Its section 13 ends: "Notwithstanding any other provision of this License, you have permission to link
or combine any covered work with a work licensed under version 3 of the GNU General Public License into
a single combined work, and to convey the resulting work." The FSF column quotes the licence list at
gnu.org, "Updated: $Date: 2026/04/22".

| Licence | The words that decide, quoted from the licence text | FSF's licence list | Projects in this scan | Class |
|---|---|---|---|---|
| MIT (Expat), BSD-3-Clause, zlib, Unlicense, WTFPL, HPND-style | MIT: "Permission is hereby granted, free of charge, to any person obtaining a copy"; Unlicense: "Anyone is free to copy, modify, publish, use, compile, sell, or distribute this software"; WTFPL: "DO WHAT THE FUCK YOU WANT TO PUBLIC LICENSE" | Expat: "compatible with the GNU GPL"; Modified BSD: "compatible with the GNU GPL"; zlib: "compatible with the GPL"; Unlicense: "compatible with the GNU GPL"; WTFPL: "compatible with the GNU GPL" | libratbag, PowerToys, keyd, kmonad, xremap, ZMK, Karabiner (Unlicense), rivalcfg (WTFPL), hidapi-rs, async-hid, rusb, SDL and SDL_GameControllerDB (zlib), libuvc (BSD), ddc-hi family, Monitorian, Twinkle Tray, MonitorControl, python-elgato-streamdeck (HPND-style), node-elgato-stream-deck | **Code may be reused**, keeping the notices |
| Apache-2.0 | (its own terms; it says nothing about the GPL) | "compatible with version 3 of the GNU GPL" | nusb, evdev, nokhwa, gilrs, the `windows` crate (all also MIT or MIT-dual except nokhwa) | **Code may be reused** |
| MPL-2.0 | 1.12: "Secondary License" means "the GNU General Public License, Version 2.0, the GNU Lesser General Public License, Version 2.1, the GNU Affero General Public License, Version 3.0, or any later versions of those licenses."; 3.3: "this License permits You to additionally distribute such Covered Software under the terms of such Secondary License(s)" | "Section 3.3 provides indirect compatibility between this license and the GNU GPL version 2.0, the GNU LGPL version 2.1, the GNU AGPL version 3, and all later versions of those licenses." | elgato-streamdeck, streamdeck (Rust crates) | **Code may be reused**; MPL files keep their notice |
| LGPL-2.1 | 3: "You may opt to apply the terms of the ordinary GNU General Public License instead of this License to a given copy of the Library." | "It is compatible with GPLv2 and GPLv3." | libusb (under rusb) | **Code may be reused** |
| LGPL-3.0 | 2: a modified copy may be conveyed "b) under the GNU GPL, with none of the additional permissions of this License applicable to that copy." | "It is compatible with GPLv3." | Kanata ("LGPL-3.0-only"), OpenTabletDriver, cameractrls ("LGPL-3.0-or-later") | **Code may be reused** (through GPLv3, then AGPL 13) |
| GPL-3.0 | AGPL section 13, above | (GPLv3 itself) | VIA app and definitions, input-remapper, keymapper, mouse_m908, HeadsetControl, liquidctl, OpenDeck, StreamController, compx-mouse-tool | **Code may be reused** |
| GPL-2.0-or-later | GPLv2 section 9: "If the Program specifies a version number of this License which applies to it and "any later version", you have the option of following the terms and conditions either of that version or of any later version published by the Free Software Foundation." | "most software released under GPLv2 allows you to use the terms of later versions of the GPL as well. When this is the case, you can use the code under GPLv3 to make the desired combination." | OpenRGB, Solaar, OpenRazer, QMK's VIA code, Vial, Piper (the files read), AutoHotkey, ddcutil | **Code may be reused** (as GPLv3, then AGPL 13) |
| GPL-2.0 only | GPLv2 with no "any later version" | "Please note that GPLv2 is, by itself, not compatible with GPLv3." | ckb-next (README: "licensed under the GNU General Public License (version 2)"; the two source files read carry no header) | **Read for protocol facts only**, pending the legal finding |
| EUPL-1.2 | Article 5's compatibility clause, and the appendix: "'Compatible Licences' according to Article 5 EUPL are:" ... "GNU Affero General Public License (AGPL) v. 3" | "By itself, it has a copyleft comparable to the GPL's, and incompatible with it."; "The EUPL allows relicensing to GPLv2 only and GPLv3 only" | gloriousctl (Glorious Model O and D) | **Read for facts only** until the legal finding settles the two readings |
| Ms-PL | (D): "If you distribute any portion of the software in source code form, you may do so only under this license by including a complete copy of this license with your distribution." | "it has a copyleft that is not strong, but incompatible with the GNU GPL." | SharpKeys | **Incompatible for copying code** |
| Interception's dual licence | "For non-commercial purposes it adopts LGPL for the library and its source code"; the paid "Interception License" "Provides access to all source code, including drivers and installers." | (not listed) | Interception | **Not usable**: the driver's source is not open, and it is a kernel driver |
| No licence | (no grant at all) | | LuaMacros (no licence file) | **Nothing may be copied** |
| A maker's own documents | Elgato's HID pages: "© 2026 Elgato. All rights reserved."; vendors' web drivers carry no licence | | Elgato Stream Deck HID docs; the E9 Pro's web page | **Facts only**, as the legal finding decides |

Reusing code also means keeping the licence notices and, for anything taken from GPL-family code, the
combined work stays under AGPL-3.0 (it already is).

## 2. Device-settings projects

| Project | Publisher | Licence, quoted | Platforms and hardware | Activity | How it describes devices | Fit for us |
|---|---|---|---|---|---|---|
| **libratbag** (ratbagd) | libratbag organisation (started at Red Hat) | `COPYING`: "Copyright © 2015-2017 Red Hat, Inc." then the MIT grant | Linux only: a DBus daemon run by systemd, over hidraw. Drivers: Logitech HID++ 1.0 and 2.0, G300, G600, Roccat (three), SteelSeries, Sinowealth, Sinowealth-Nubwo, ASUS, Etekcity, G.Skill, Mars Gaming, openinput | Tags only (newest v0.18); newest commit 2026-12-07; 2,619 stars | **124 `.device` files**, INI text: `DeviceMatch=usb:046d:4079;...`, `Driver=hidpp20`, per-driver sections (`[Driver/sinowealth/devices/V127]` with `Buttons=6`, `SensorType=PMW3389`). README: the daemon "abstracts away hardware-specific and kernel-specific quirks" | **The model for our device files**, and MIT, so its shapes and match data may be reused with the notice. Not a dependency (Linux daemon, C) |
| **Piper** | libratbag organisation | README: "Licensed under the GPLv2."; `piper/mousemap.py`: "SPDX-License-Identifier: GPL-2.0-or-later"; `piper/ratbagd.py` carries the MIT text | Linux GTK front end to ratbagd | Tags (0.8); newest commit 2026-12-07; 6,108 stars | none of its own | A reference for the screens (button pictures, resolution steps) |
| **OpenRGB** | Adam Honse (CalcProgrammer1); GitLab, GitHub mirror | `LICENSE` is GPL version 2; source files: "SPDX-License-Identifier: GPL-2.0-or-later" | Windows, Linux, macOS. **204 controller folders**: Sinowealth (8 kinds), Logitech, Razer, Corsair, SteelSeries, HyperX, Roccat, Redragon, Wooting, QMK, Stream Deck, HID LampArray, monitors. Windows motherboard and memory lighting needs the PawnIO kernel driver, run "as Administrator" | release_1.1, 2026-10-16; newest commit 2026-12-12; 4,802 stars | C++ classes per controller | **The widest source of lighting protocol facts**; code reusable under the "or later" grant. Its old Windows drivers "should be removed to avoid warnings by anti-cheat and anti-virus software" |
| **Solaar** | pwr-Solaar organisation | Headers: "either version 2 of the License, or (at your option) any later version" | Linux only ("Solaar is a Linux manager for many Logitech keyboards, mice, and other devices"); HID++ over hidraw | 1.1.20, 2026-06-28; newest commit 2026-08-18; 9,648 stars | Python feature tables | The fullest open account of Logitech's HID++; reusable |
| **OpenRazer** | openrazer organisation | Driver: "SPDX-License-Identifier: GPL-2.0-or-later"; `LICENSES/` holds GPL-2.0-or-later and CC-BY-SA-4.0 | Linux kernel module plus a daemon; Razer | v3.12.5, 2026-11-24; newest commit 2026-12-08; 4,634 stars | C per device | Protocol facts and code reusable; the kernel-module approach is not ours |
| **ckb-next** | ckb-next organisation | README: "licensed under the GNU General Public License (version 2)" | Linux; Corsair keyboards and mice | v0.6.2, 2025-03-17; newest commit 2026-10-21; 3,715 stars | C | **Facts only** (section 1) |
| **rivalcfg** | Fabien Loison (flozz) | WTFPL, "Version 2, December 2004" | Linux, macOS, Windows; SteelSeries mice; Python over hidapi | v4.17.0, 2026-04-02; newest commit 2026-11-16; 1,019 stars | One Python module per mouse family, mostly data (command bytes per setting) | **Closest to our device-file idea among the small tools**; reusable |
| **HeadsetControl** | Sapd | GPL version 3 | Headsets (Logitech, SteelSeries, Corsair and more): battery, sidetone | 4.4.0, 2026-12-13; 2,005 stars | C per device | Headset rung, later |
| **OpenTabletDriver** | OpenTabletDriver organisation | LGPL version 3 | Windows, Linux, macOS; "an open source, cross platform, user mode tablet driver" | v0.6.8.1, 2026-10-29; 4,335 stars | **One JSON file per tablet** under `OpenTabletDriver.Configurations/Configurations/<Vendor>/` | Proof that a user-mode program plus per-device data files works for a whole device class |
| **liquidctl** | liquidctl organisation | GPL version 3 | Coolers, fan hubs | v1.16.0, 2026-03-03 | Python drivers | Out of scope now |

## 3. Generic factory chips (Sinowealth, Compx and the rebadged mice)

Many brands sell a few factory designs under their own names, which is why one description can cover
many mice (the design's section 2). What documents them:

| Source | Licence, quoted | What it covers | Activity | Note |
|---|---|---|---|---|
| libratbag's `driver-sinowealth.c` and 4 `sinowealth-*.device` files | MIT (above) | Sinowealth mice under many brands (Machenike M620, Mad Dog GM905 in one file) | as libratbag | Each variant listed with its configuration size, buttons, LED type and sensor |
| OpenRGB's `SinowealthController` (8 kinds) | GPL-2.0-or-later | "Detector for Sinowealth, Genesis and Everest brand Mice" plus Sinowealth keyboards | as OpenRGB | Lighting first |
| mouse_m908 (dokutan) | GPL version 3 | Redragon mice; Linux, BSD, Haiku | v3.5, 2025-11-17; 329 stars | Settings and button maps |
| gloriousctl (enkore) | EUPL-1.2 | Glorious Model O and D; Linux, BSD | no releases; newest commit 2026-03-25; 127 stars | Facts only (section 1) |
| pulsar-mouse-linux (packerlschupfer) | MIT, "Copyright (c) 2026 Packerlschupfer" | Pulsar X2A, Xlite v4, Feinmann 8K, X2H and more | v0.1.36, 2026-12-13; started 2026-03-26; 39 stars | Young, very active |
| compx-mouse-tool (commitblyat) | GPL version 3 | Cherry Xtrfy M64 Wireless, "Compx firmware" | created 2026-10-17; 0 stars | The only open Compx tool found |
| sinowisp, formerly sinowealth-kb-tool (karstx) | MIT, "Copyright 2023 Karolis Stasaitis" | Reads and writes the flash of Sinowealth 8051 devices through their ISP bootloader | v2.1.0, 2026-09-04; 181 stars | **Firmware territory** (the design's 3.7): reference only |
| Makers' own web drivers (WebHID pages) | none stated | The E9 Pro's page, Lamzu and others | | Readable JavaScript; facts only |

No published protocol document from Sinowealth, Compx or the other chip makers was found; everything
known comes from the projects above.

## 4. Keyboards with open firmware: QMK, VIA, Vial, ZMK

| Project | Publisher | Licence, quoted | Activity | What it gives us |
|---|---|---|---|---|
| **QMK** firmware (with the VIA protocol in `quantum/via.c` and `via.h`) | QMK organisation | `LICENSE` GPL version 2; `via.c` and `via.h`: "either version 2 of the License, or (at your option) any later version." | no GitHub releases; newest commit 2026-11-26; 20,866 stars | VIA talks over QMK's Raw HID, "the HID Usage Page and Usage ID for the Raw HID interface are `0xFF60` and `0x61`" (a vendor page, so WebHID and the Windows HID API can reach it); `VIA_PROTOCOL_VERSION 0x000D`; command ids such as `id_dynamic_keymap_set_keycode = 0x05` |
| **VIA** web app and keyboard definitions | the-via organisation | both GPL version 3 | app newest commit 2026-12-12; definitions 2026-11-29; **607 maker folders** under `v3/` | One JSON definition per keyboard, read as data |
| **Vial** (GUI and QMK fork) | vial-kb organisation | `LICENSE` GPL version 2; files: "SPDX-License-Identifier: GPL-2.0-or-later" | vial-gui v0.7.5, 2025-08-02; vial-qmk newest commit 2026-07-26 | The keyboard carries its own definition; Windows, Linux, Mac |
| **ZMK** | ZMK contributors | MIT, "Copyright (c) 2020 The ZMK Contributors" | v0.3.0, 2025-08-01; newest commit 2026-12-06 | Wireless keyboards; its configuration protocol was not examined |

A protocol hundreds of keyboards already speak, open and reusable: the design's rung 4 is sound.

## 5. Remappers

| Tool | Publisher | Licence, quoted | Windows | Linux | macOS | Kernel driver? | Activity | Fit |
|---|---|---|---|---|---|---|---|---|
| **PowerToys Keyboard Manager** | Microsoft | MIT, "Copyright (c) Microsoft Corporation." | "Keyboard Manager intercepts keyboard hooks to remap your keys."; per-app by process name | no | no | No | v0.102.3290, 2026-12-01 | Proves hooks are enough for keys, shortcuts and per-app remaps. Its own limits: "Keyboard Manager shouldn't be used when playing video games. Keyboard Manager interception of key presses currently will impact the FPS."; "Remapping won't work on an app or window if that window is running in administrator (elevated) mode and PowerToys is not running as administrator."; per keyboard: "Currently, no." |
| **AutoHotkey** | AutoHotkey organisation | "either version 2 of the License, or (at your option) any later version." | `SetWindowsHookEx(WH_KEYBOARD_LL, ...)` and `WH_MOUSE_LL` in `source/hook.cpp` | no | no | No | v2.0.34, 2026-12-11; 13,633 stars | A scripting language, not a layout tool; reference for hook edge cases |
| **Kanata** | jtroo | README: "under the LGPL-3.0-only[*] license"; `keyberon` folder MIT; `interception` folder "MIT or Apache-2.0" | Low-level hook (`kanata.exe`), Interception (`kanata_wintercept.exe`), or a "winiov2" variant | evdev and uinput | through Karabiner's driver ("First install the Karabiner driver") | Only the Interception build | v1.12.0, 2026-07-05; newest commit 2026-12-13; 8,199 stars; Rust | **The best design reference**: Rust, one human-readable config with live reload, layers, tap-hold, macros. Known Windows hook limits: "Some input key combinations (e.g. Win+L) cannot be intercepted before running their default action". Its author: "starting an open-source alternative to the Interception driver would be lovely." |
| **keyd** | Raheman Vaiya (rvaiya) | "MIT/X Consortium License" | no | "remaps keys using kernel level input primitives (evdev, uinput)"; a system service | no | No (stock uinput module) | v2.6.0, 2025-12-19; 6,178 stars | Linux reference; reusable |
| **input-remapper** | sezanzeb | GPL version 3 | no | evdev; "Supports X11, Wayland, combinations, programmable macros, joysticks, wheels" | no | No | 2.2.1, 2026-06-12; 6,092 stars | Linux GUI reference; covers mice and controllers too |
| **kmonad** | kmonad organisation | MIT, "Copyright (c) 2019 David Janssen" | yes | yes (uinput) | through Karabiner's driver | No | 0.4.5, 2026-05-03; Haskell | Kanata's ancestor; Kanata fits us better (Rust) |
| **xremap** | xremap organisation (Takashi Kokubun) | MIT | no | "Xremap uses `evdev` and `uinput`, which works whether you use X11 or Wayland."; app-specific remaps | no | No | v0.15.21, 2026-12-13; Rust | Linux reference, Rust, reusable |
| **keymapper** | houmain | GPL version 3 | hooks; per-device filters need "a virtual device driver. The only known freely available is Interception" | yes | yes | Only for per-device on Windows | 5.8.2, 2026-12-04 | Confirms fact 1 from a third project |
| **Karabiner-Elements** | pqrs.org | Unlicense | no | no | a DriverKit virtual keyboard and mouse; "the virtual devices will only accept commands from processes running with root privileges." | A macOS system extension | v17.0.0, 2026-11-26; 23,253 stars | The macOS route, if a Mac build ever ships |
| **Interception** | Francisco Lopes (oblitum) | dual, see section 1 | a kernel filter driver; "driver installation requires execution inside a prompt with administrative rights." | (had a Linux idea; not offered) | no | **Yes** | v1.0.1, 2017-05-12; newest commit 2021-08-09 | **Rejected**: closed driver, non-commercial only, stale, open bug #25 ("Connecting new devices stops device from working", 2016-03-06), anti-cheat refusals |
| **SharpKeys** | randyrants (Randy) | Ms-PL | writes Windows' `Scancode Map` | no | no | No (admin and a reboot) | v3.9.4, 2022-04-04 | The registry route; Ms-PL code not copied |
| **rdev** (Rust crate) | Nicolas Patry (Narsil) | MIT | hooks | X11 | yes | No | 0.5.3, 2023-06-26 | Stale; our own hook code is small |

## 6. How each system lets a program reach input, and which ways need a kernel driver

| System | Way | Kernel driver? | What the source says |
|---|---|---|---|
| Windows | Low-level hooks (`WH_KEYBOARD_LL`, `WH_MOUSE_LL`), swallowing a press and inserting another with `SendInput` | **No**, ordinary program | Silent removal when slow (fact 6). `SendInput`: "This function is subject to UIPI. Applications are permitted to inject input only into applications that are at an equal or lesser integrity level." and "neither GetLastError nor the return value will indicate the failure was caused by UIPI blocking." Inserted input is visible as such (section 7) |
| Windows | Raw Input (read only) | **No** | "An application can distinguish the source of the input even if it is from the same type of device. For example, two mouse devices."; background with `RIDEV_INPUTSINK`; the buffered read is "useful for high-frequency devices such as mice at 1000Hz". Cannot block or change input |
| Windows | `Scancode Map` in `HKEY_LOCAL_MACHINE\SYSTEM\CurrentControlSet\Control\Keyboard Layout` | **No**, but administrator rights and a reboot | "Once the map is stored in the registry, a system reboot is required to activate it."; "mappings always apply to all keyboards connected to the system." Works with no program running, at the sign-in screen too |
| Windows | The HID API on a vendor collection (`HidD_SetFeature`, `HidD_GetFeature`, `ReadFile`) | **No** | Fact 2 |
| Windows | WinUSB (`nusb`, libusb) | No third-party driver, but the device must be bound to Microsoft's WinUSB driver | Not for HID devices (section 8) |
| Windows | A filter driver in the keyboard or mouse stack (Interception, makers' filters) | **Yes** | Microsoft allows filters "As an upper filter to kbdhid/mouhid" or "As an upper filter to kbdclass/mouclass". Signing: "Starting with Windows 10, version 1607, Windows will not load any new kernel-mode drivers which are not signed by the Dev Portal." Exceptions: an upgraded PC, "Secure Boot is off in the BIOS.", or a pre-2015-07-29 certificate |
| Windows | Virtual controllers (ViGEmBus) and device hiding (HidHide) | **Yes** | ViGEmBus: "THIS PROJECT HAS BEEN RETIRED" (archived; v1.22.0, 2023-11-02). HidHide (MIT): v1.5.230.0, 2024-05-11 |
| Windows | Motherboard and memory lighting over SMBus | **Yes** (OpenRGB: PawnIO, administrator) | Out of scope |
| Linux | evdev: grab the real device (`EVIOCGRAB`), present a remapped one through uinput | No (stock modules); access to `/dev/input/event*` and `/dev/uinput` through a udev rule or the `input` group | "uinput is a kernel module that makes it possible to emulate input devices from userspace." Works under X11, Wayland and the text console (keyd: "works in a VT") |
| Linux | hidraw for settings | No; a udev rule for access | "The hidraw driver provides a raw interface to USB and Bluetooth Human Interface Devices (HIDs)."; feature reports with `HIDIOCSFEATURE` and `HIDIOCGFEATURE`, the descriptor with `HIDIOCGRDESC` |
| macOS | `hidutil` key swaps | No | TN2450: "No special privileges are required to use key remapping."; "Key remappings are lost when the system is restarted or if the keyboard service is removed" |
| macOS | A virtual HID device (Karabiner's DriverKit extension) | A system extension, root | Section 5 |
| Web | Page events only; WebHID for vendor collections | n/a | Section 8 |

**Plainly:** everything HumanityOS needs on Windows (hooks, Raw Input, the HID API, the monitor and
camera APIs) runs as an ordinary program. Only per-device remapping, virtual controllers and
motherboard lighting need a kernel driver, and those are the things to leave out.

## 7. Anti-cheat: what is known, with sources

No anti-cheat maker was found publishing a list of remappers it allows or flags. Riot says only that it
bans "auto-clickers, aimbots, and other unauthorized hardware or software that gives players an unfair
advantage" (support article, 2026-05-31). What the sources do say:

| Finding | Source and date |
|---|---|
| Any program, a game included, can tell inserted keys from real ones: "Testing LLKHF_INJECTED (bit 4) will tell you whether the event was injected." | Microsoft Learn, KBDLLHOOKSTRUCT, updated 2024-02-22 |
| Counter-Strike 2: "We are no longer going to allow automation (via scripting or hardware) that circumvent these core skills", initially "exclusively on Valve Official Servers"; "players suspected of automating multiple player actions from a single game input may be kicked from their match." | Valve, "Side-stepping Skill", 2024-08-19, as quoted by GamingOnLinux, 2024-08-21 |
| Valorant: "cheaters buy input spoofing devices that allow them to masquerade their mouse and keyboard as a genuine controller." (keyboard-to-controller mapping is a cheat pattern there) | Riot, "Vanguard x VALORANT", 2024-09-20 |
| World of Warcraft: "The use of input broadcasting software that mirrors keystrokes to multiple WoW game clients will soon be considered an actionable offense." | Blizzard, forum post by BlizzardEntertainment, 2020-11-03 |
| PowerToys' own advice: "Keyboard Manager shouldn't be used when playing video games." | Microsoft Learn, updated 2026-07-30 |
| FACEIT's anti-cheat stops Kanata's hook remaps working: "This AC just blocks all intercepted keys"; Kanata's author: "I've seen reports that interception can also be detected by anti cheat." | Kanata issue #1351, 2024-11-13 (a player's report) |
| FACEIT refused Interception's `mouse.sys`: "turns out that interception was the issue" | Interception issue #170, 2023-08-14 (a player's report) |
| Easy Anti-Cheat (Fortnite): "Please close Interception before starting the game" | Interception issue #202, 2025-06-11 (a player's report, with a screenshot) |
| OpenRGB removed its old Windows drivers "to avoid warnings by anti-cheat and anti-virus software" | OpenRGB `Documentation/SMBusAccess.md`, read 2026-12-13 |

What follows for HumanityOS: kernel drivers are the most-flagged route (one more reason to have none);
hook remaps are visible and some anti-cheats block them; and automation is banned by behaviour
whichever layer does it. The design's anti-cheat notice should name all three. Settings stored in a
device (DPI, polling, lift-off) appear in no source as flagged.

## 8. HID and USB libraries for Rust, the system APIs, and WebHID

| Library or API | Licence, quoted | Newest release; activity | Platforms and backends | Fit |
|---|---|---|---|---|
| **`hidapi`** crate (hidapi-rs) | crates.io `"MIT"`; `LICENSE.txt`: "Copyright 2017 The hidapi-rs Developers" then the MIT grant | 2.6.7, 2026-08-27; 11.6 million downloads | Binds C hidapi by default (compiled with `cc`); feature `windows-native` is a Rust backend on `windows-sys` (0.61, already in our lock); `linux-native` (udev crate) or `linux-native-basic-udev` (`basic-udev`, "A drop-in, pure-rust implementation of some udev features", MIT OR Apache-2.0); macOS still compiles C | **Choose**, with `windows-native` and `linux-native-basic-udev`: no C on Windows or Linux, the longest track record |
| C **hidapi** | `LICENSE.txt`: "HIDAPI can be used under one of three licenses." (GPL-3.0, BSD-style, the original) "The license chosen is at the discretion of the user of HIDAPI." | hidapi-0.16.0, 2026-11-15; libusb organisation | Windows, Linux (hidraw or libusb), macOS | Under the crate above |
| **`async-hid`** | crates.io `"MIT"`; "Copyright (c) 2020 sidit77" | 0.5.3, 2026-06-11; newest commit 2026-11-24; 33 stars; 80,835 downloads | Pure Rust: Win32 or WinRT, hidraw, IOHIDManager; feature handles (`DeviceFeatureHandle`); its default Windows dependency `windows` 0.62.2 and `async-io` 2 are already in our lock | The alternative if a Mac build comes first. Young, one maintainer, and its README plans to "Redesign how feature reads and write are integrated exposed." |
| **`nusb`** | crates.io `"Apache-2.0 OR MIT"` | 0.2.9, 2026-10-24; 2.8 million downloads | Pure Rust; Windows through WinUSB only | **Not for HID**: "For devices implementing a standard USB class such as Mass Storage, CDC (Serial), HID, Audio, or Video, this is probably not the library you're looking for" |
| **`rusb`** + libusb | crates.io `"MIT"`; libusb `COPYING`: LGPL 2.1 | rusb 0.9.4, 2024-04-27; libusb v1.0.30, 2026-05-17 | Binds C libusb | No: C, and the same WinUSB limit |
| **`evdev`** crate | crates.io `"Apache-2.0 OR MIT"` | 0.13.2, 2025-09-15; 2.9 million downloads | Linux; has a `uinput` module | **Choose** for the Linux remap duty and the tester |
| **`hidreport`** and **`hut`** | crates.io `"MIT"`; `COPYING`: "Copyright © 2024 Red Hat, Inc." | 0.6.0 (2026-01-22) and 0.6.0 (2026-10-13); by whot, libratbag's author | Parse report descriptors; the HID usage tables as Rust | **Choose** for the inventory: show what collections and reports a device has before any device file exists |
| Windows HID API (`hid.dll`) | part of Windows | `HidD_SetFeature` page updated 2024-02-22 | via the `windows` crate (0.101.0, "MIT OR Apache-2.0") | What `hidapi`'s Windows backend calls |
| Linux hidraw | part of Linux | docs.kernel.org (shows 7.4.0-rc6) | | What `hidapi`'s Linux backend calls |
| **WebHID** (web mirror) | spec: "Creative Commons Attribution 4.0 International" | WHATWG `whatwg/hid`, newest commit 2026-11-14; MDN page modified 2024-10-17 | MDN data: Chrome 89, Edge and Opera follow; Chrome on Android, Firefox, Safari: no. Mozilla's standards-positions issue #459: "position: negative"; WebKit's #510: "position: oppose" | Device settings on the website in Chromium desktop browsers only, saying so elsewhere. Blocklist: mouse, keyboard and keypad collections and FIDO, because "HID access to mouse and keyboard inputs enables the creation of input loggers and allows web pages to subvert the operating system's focus model." |

Android: whether these Rust HID crates run on Android was not checked; the WebHID repository says
Android "does not provide a direct API for accessing HID devices". Android's USB host API (Java) was
not read, so the design's "USB host, with the person's permission" row stays to be checked.

## 9. Game controllers

| Option | Licence, quoted | Newest release; activity | Platforms | Fit |
|---|---|---|---|---|
| **SDL_GameControllerDB** | `LICENSE`: "Copyright (C) 1997-2025 Sam Lantinga" then the zlib terms | newest commit 2026-12-03; mdqinc organisation (gabomdq); 1,813 stars | data | "A community sourced database of game controller mappings to be used with SDL2 and SDL3 Game Controller functionality." One text line per controller and platform (GUID, name, `a:b1,b:b2,...`), mapped to one standard layout ("the Xbox layout per the mapping guide"). **Choose** as a data file in `data/`, editable in Notepad |
| **gilrs** | crates.io `"Apache-2.0/MIT"`; README: "licensed under the terms of both the Apache License (Version 2.0) and the MIT license." | 0.11.2, 2026-05-30; GitLab, GitHub mirror newest commit 2025-11-11; 11.3 million downloads | Linux and BSD (evdev), Windows (Windows Gaming Input by default, XInput as a feature), macOS (no rumble), Wasm; **Android not supported** | "Unified gamepad layout—buttons and axes are represented by familiar names"; "Support for SDL2 mappings including SDL_GAMECONTROLLERCONFIG environment variable which Steam uses". Note: "Windows Gaming Input requires an in focus window to be associated with the process to receive events." **Choose** for the desktop; the base service (no window) would use its `xinput` feature |
| **SDL 3** (C) with the `sdl3` crate | zlib; crate `"MIT"` | SDL release-3.4.22, 2026-12-01; crate 0.23.0, 2026-11-28 | Every platform, Android included | The fuller choice (its own drivers for many controllers), at the cost of a large C library |
| **Steam Input** | proprietary (Valve) | partner docs, undated | Steam only | The best example of layouts as intentions: "The Steam Input configurator screen uses in-game actions that the player performs in your game, instead of keys or buttons." Not usable as code |
| Web **Gamepad API** | web standard | MDN data: Chrome 21, Firefox 29, Safari 10.1 | all browsers | The web mirror's controller input |

On Android the app already receives gamepad input through its own input path (the design's Android
row); the mapping data can be shared.

## 10. Stream Deck

| Option | Licence, quoted | Newest release; activity | Fit |
|---|---|---|---|
| **Elgato's own HID documentation** (docs.elgato.com/streamdeck/hid) | "© 2026 Elgato. All rights reserved."; "Any use of the documented HID commands and reports is at the user's own responsibility and risk." | undated | **The protocol source**: "Stream Deck devices communicate with the host via the Human Interface Device (HID) protocol"; the main protocol for Classic, XL, Neo, + and + XL, a legacy protocol for the Mini |
| **`elgato-streamdeck`** crate (OpenActionAPI/rust-elgato-streamdeck) | crates.io `"MPL-2.0"` | 0.14.0, 2026-10-18; published by nekename (OpenDeck's author); 97 stars | "HidApi driver for Elgato Stream Deck devices", on the same `hidapi` crate. **Choose** as the dependency or the reference (MPL 3.3, section 1) |
| `streamdeck` crate (ryankurte) | `"MPL-2.0"` | 0.10.0, 2026-02-10; 1,112 recent downloads | Older and quieter |
| python-elgato-streamdeck (Dean Camera, abcminiuser) | "Permission to use, copy, modify, and distribute this software and its documentation for any purpose is hereby granted without fee" | tags 0.10.0; newest commit 2026-11-21; 1,149 stars | Reference |
| node-elgato-stream-deck (Julian Waller) | MIT | v7.9.0, 2026-11-12; has a `webhid` package | **The web mirror's reference**: the same decks from a page |
| OpenDeck (nekename) | GPL version 3 | v2.14.3, 2026-11-28; 2,553 stars | Runs Elgato's own plugins; an app, not a library |
| StreamController | GPL version 3 | 1.5.0-beta.15, 2026-07-09 | Linux app |
| Bitfocus Companion | Part 1 MIT; Part 2 is a contributor agreement | v5.1.4, 2026-12-06 | Broadcast control surface; an app |

## 11. Webcams (UVC)

- **The standard:** USB-IF, "Video Class v1.5 document set", dated 08/09/2012 (2012-08-09), a zip with
  "UVC v1.5 Class specification".
- **Windows:** the inbox driver: "When your device uses UVC, you don't need to supply your own
  driver." Makers' extras: "Extension units provide a private control channel between device and
  vendor-supplied application." (Microsoft Learn, updated 2025-03-25.) Controls are reached through
  Media Foundation and DirectShow, as an ordinary program.
- **Linux:** the uvcvideo driver and V4L2 controls; vendor controls: "The UVC specification allows for
  vendor-specific extensions through extension units (XUs)." and "Once mappings are defined, userspace
  applications can access vendor-defined UVC control through the V4L2 control API." (docs.kernel.org,
  7.4.0-rc6.)

| Library | Licence, quoted | Newest release | Fit |
|---|---|---|---|
| **nokhwa** | crates.io `"Apache-2.0"` | 0.10.11, 2026-05-15; 911,296 downloads; default branch `senpai` | Media Foundation, V4L2, AVFoundation; control types for focus, exposure, white balance, zoom (`nokhwa-core/src/control.rs`). **Choose** when rung 6 needs webcams; the [QR scan of 2026-12-08](../2026-12-08-qr-scanning/README.md) considered it and did not adopt it for the desktop then |
| libuvc | "Software License Agreement (BSD License)", "Copyright (C) 2010-2015 Ken Tossell" | v0.0.9, 2026-10-29 | "built atop `libusb`": it bypasses the system's camera driver. No |
| `v4l` crate (raymanfx/libv4l-rs) | `"MIT"` | 0.14.0, 2023-05-12 | Linux only; no release since 2023 |
| cameractrls | `LICENSE` file holds only "LGPL-3.0-or-later" | tags v0.6.10; newest commit 2026-07-16 | A Linux GUI to learn from |

## 12. Monitors (DDC/CI)

- **The standard:** VESA's free-standards page lists "MCCS 2.2a, MCCS Updates" and "DDC/CI 1.1" and says
  "They can all be downloaded" (page undated, © VESA 2026; the PDFs themselves were not read).
- **Windows:** the Monitor Configuration API in `dxva2.dll`: "Internally, the monitor configuration
  functions use the Display Data Channel Command Interface (DDC/CI) to send commands to the monitor."
  Low-level calls read and set VCP codes (`GetVCPFeatureAndVCPFeatureReply`, `SetVCPFeature`); "getting
  each setting takes about 40 milliseconds"; "Continuous monitor settings do not have defined
  real-world units." (Microsoft Learn, updated 2025-03-11.) An ordinary program, no driver.
- **Linux:** I2C through the `i2c-dev` module.

| Library or tool | Licence, quoted | Newest release; activity | Fit |
|---|---|---|---|
| **ddcutil** (Sanford Rockowitz) | "SPDX-License-Identifier: GPL-2.0-or-later"; site: "released under the GNU Public License, V2 (GPLV2)" | v3.0.2, 2026-09-23 | "ddcutil is a Linux program for managing monitor settings, such as brightness, color levels, and input source."; also `libddcutil`. **The reference for monitor quirks**; Linux only |
| `ddc-hi`, `ddc`, `ddc-winapi`, `ddc-i2c` (arcnmx), `ddc-macos` (haimgel) | all `"MIT"` | ddc-hi 0.4.1, **2021-11-13** (repo pushed 2023-06-06); ddc 0.3.0, 2024-07-23; ddc-winapi 0.2.2, 2024-07-22; ddc-i2c 0.2.2, 2023-02-16; ddc-macos 0.2.2, 2024-11-05 | Usable but quiet. The Windows part is a thin wrapper over the API above, which the `windows` crate already reaches |
| Monitorian (emoacht) | MIT | 4.16.16, 2026-12-03; 4,869 stars | A Windows app (C#) to learn from |
| Twinkle Tray (Xander Frangos) | MIT | v1.17.2, 2025-12-25; 9,587 stars | Same |
| MonitorControl | MIT | v4.4.0, 2026-09-15; 35,013 stars | macOS |

## 13. The tester's references

- **Windows:** Raw Input's buffered read, built for "mice at 1000Hz"; per-device, background-capable.
- **Linux:** evdev events carry kernel timestamps.
- **Web:** `pointerrawupdate` (MDN data: Chrome 77, Firefox 148, partially from 140; Safari no) for
  polling rate in the page.
- **Prior art:** MouseTester (microe1; MIT; release MouseTester_v1.4, newest commit 2021-01-29) for
  polling and movement plots;
  KeyboardChatterBlocker (FreneticLLC; MIT; 1.21, 2026-08-02) for chatter thresholds. Both reusable.

## 14. "Carry my layout to new hardware": does anything do it?

Not fully, as far as this scan found. The nearest pieces:

| Project | What carries over | What does not |
|---|---|---|
| Steam Input (proprietary) | Game actions, bound per controller: "in-game actions that the player performs in your game, instead of keys or buttons" | Steam-only, games only, and each new controller is bound again |
| SDL_GameControllerDB, gilrs | Every controller is mapped to one standard layout, so a binding to "south button" works on any mapped pad | Positions, not intentions; extra buttons (paddles) have no standard place |
| QMK community layouts | "Layouts: Using a Keymap with Multiple Keyboards": one keymap for every board with the same physical layout (doc last changed 2024-05-30) | Same physical layout only |
| Kanata, keyd, xremap, keymapper | Configs name keys, not devices; keymapper can "Share configuration files between multiple systems" | Keyboards of the same shape; mice barely |
| libratbag and Piper | One vendor-neutral model of buttons, resolutions, LEDs and profiles across makers | Each profile lives in its device; no "move to my new mouse" step |
| W3C "UI Events KeyboardEvent code Values" (Recommendation, 2025-04-22) | "the code values are based only on the key's physical location on the keyboard" | Keys only; `data/keybinds.toml` already uses these codes |

The design's role-to-role carry-over (thumb front to thumb front, then show what did not fit) appears
to be new. The pieces above are its parts: the W3C codes for keys, SDL's standard layout for
controllers, libratbag-style roles for mouse buttons, and Steam Input's idea of actions.

## Still unknown

1. **Whether a feature report can be sent through a keyboard or mouse collection on Windows** (for a
   device without a vendor collection): the sources read say only that the system opens those
   collections "for its exclusive use". Settled by trying on hardware in rung 1's inventory.
2. **Which collection each device uses for settings:** readable from its report descriptor
   (`HIDIOCGRDESC`, `HidP_GetCaps`, `hidreport`), which rung 1 should show for every device.
3. **Dynamic Lighting and direct HID writes together:** whether Windows' own control of a LampArray
   device fights a program writing to it directly; and whether a sparse package is wanted for ambient
   control.
4. **Which games' anti-cheats block low-level hooks today.** No maker publishes it; the FACEIT report
   is from 2024.
5. **Android:** its USB host API and gamepad delivery were not read here.
6. **The VESA MCCS and DDC/CI PDFs and the UVC 1.5 zip** were located, not read.
7. **AutoHotkey's documentation** (behind a browser check) and gitlab.freedesktop.org (disallowed) were
   not read; nothing above depends on them.

## Recommendation per job

| Job | Recommendation | Why |
|---|---|---|
| **Device settings** | Our own code in `src/hardware/` over the `hidapi` crate, with one TOML device file per family as the design says. Model the file on libratbag's `.device` files (MIT: shapes and match data reusable with the notice). Learn protocols from OpenRGB, Solaar, OpenRazer, Vial, rivalcfg, mouse_m908 and pulsar-mouse-linux, whose licences let their code come into AGPL code; ckb-next and gloriousctl for facts only; nothing from Interception, LuaMacros or SharpKeys. Keyboards: the VIA protocol (QMK's `via.c`, GPL-2.0-or-later) with VIA's JSON definitions read as data (GPL-3.0). Lighting: HID LampArray first where a device has it | No open project is a Rust library; the knowledge is open and reusable; one file per family is proven by libratbag, OpenTabletDriver and VIA |
| **Remapping, Windows** | Low-level hooks on a dedicated thread with its own message loop and no work in the callback, `SendInput` for output, a liveness check (fact 6), Raw Input for device identity and the tester. No per-device remaps, said plainly on screen. Kanata as the design reference (Rust; LGPL-3.0-only, so code can come in through GPLv3). Optionally later: write `Scancode Map` from the GUI for simple swaps that must work at the sign-in screen (administrator rights and a reboot, all keyboards) | The only per-device route is a kernel driver; hooks are what PowerToys, AutoHotkey and Kanata use |
| **Remapping, Linux** | Grab the device with evdev and present the result through uinput, with the `evdev` crate, after a udev rule the app offers to install; keyd and xremap (MIT) as references | Works under X11, Wayland and the console; no driver |
| **Remapping, macOS** | `hidutil` for simple swaps; full remapping only with a Karabiner-style virtual device, deferred until a Mac build exists | Apple's route needs root and a system extension |
| **Remapping, Android and web** | Not offered (as the design says) | No system route |
| **Rust HID library** | **`hidapi`** with `windows-native` and `linux-native-basic-udev` (no C on Windows or Linux); `hidreport` and `hut` for descriptors; `async-hid` as the alternative if macOS comes first | Longest record (11.6 million downloads), pure Rust where we ship, feature reports first-class |
| **Game controllers** | **gilrs** on the desktop (its `xinput` feature for the base service), with **SDL_GameControllerDB** shipped as an editable file in `data/`; SDL 3 only if gilrs' controller coverage proves too thin; the Gamepad API on the web | Pure Rust, permissive, the community's mapping data; SDL is a large C library |
| **Stream Deck** | Elgato's published HID protocol, through **`elgato-streamdeck`** (MPL-2.0, on the same `hidapi`); node-elgato-stream-deck's `webhid` package as the web mirror's reference | Official protocol, maintained crate, licence that combines with AGPL |
| **Webcams (UVC)** | **nokhwa** for controls (and capture if ever needed) on Windows, Linux and macOS; UVC 1.5 as the reference; extension units only per device file | Uses each system's own camera driver; Apache-2.0 |
| **Monitors (DDC/CI)** | Windows: the Monitor Configuration API directly through the `windows` crate; Linux: `ddc-i2c` (MIT) or our own `i2c-dev` code, with ddcutil (GPL-2.0-or-later) as the reference for quirks; VESA MCCS 2.2a and DDC/CI 1.1 as the standard | No extra Windows crate needed; the MIT crates are quiet but small |
| **Input tester** | Raw Input buffered reads (Windows), evdev timestamps (Linux), `pointerrawupdate` (web); MouseTester and KeyboardChatterBlocker (MIT) as references | All ordinary-program APIs; per-device |

Before any of these is added, each crate is a download and needs the operator's yes; re-read each
licence at the moment of adoption, since licences change.

## Sources (all retrieved 2026-12-13)

**Repositories (GitHub API; newest release and commit dates as given in the tables):** libratbag/libratbag
(`COPYING`, `README.md`, `src/`, `data/devices/`), libratbag/piper (`README.md`, `piper/mousemap.py`,
`piper/ratbagd.py`), CalcProgrammer1/OpenRGB (mirror of gitlab.com/CalcProgrammer1/OpenRGB; `LICENSE`,
`Controllers/`, `Documentation/SMBusAccess.md`), pwr-Solaar/Solaar, openrazer/openrazer, ckb-next/ckb-next,
flozz/rivalcfg, Sapd/HeadsetControl, OpenTabletDriver/OpenTabletDriver, liquidctl/liquidctl,
qmk/qmk_firmware (`quantum/via.c`, `quantum/via.h`, `docs/features/rawhid.md`,
`docs/feature_layouts.md`), the-via/app, the-via/keyboards, vial-kb/vial-gui, vial-kb/vial-qmk,
zmkfirmware/zmk, karstx/sinowisp, dokutan/mouse_m908, enkore/gloriousctl, packerlschupfer/pulsar-mouse-linux,
commitblyat/compx-mouse-tool, microsoft/PowerToys, AutoHotkey/AutoHotkey (`source/script.cpp`,
`source/hook.cpp`), jtroo/kanata (`README.md`, `LICENSE`, `docs/platform-known-issues.adoc`, issue #1351),
rvaiya/keyd, sezanzeb/input-remapper, kmonad/kmonad, oblitum/Interception (`README.md`, issues #25,
#170, #202, #207), pqrs-org/Karabiner-Elements, pqrs-org/Karabiner-DriverKit-VirtualHIDDevice,
xremap/xremap, houmain/keymapper, randyrants/sharpkeys, Narsil/rdev, nefarius/HidHide, nefarius/ViGEmBus,
me2d13/luamacros, ruabmbua/hidapi-rs (`Cargo.toml`, `build.rs`), libusb/hidapi, sidit77/async-hid,
kevinmehall/nusb (`README.md`, `src/lib.rs`), a1ien/rusb, libusb/libusb, emberian/evdev, hidutils/hidreport,
whatwg/hid (`README.md`, `index.bs`, `blocklist.txt`, `LICENSE`), mdn/browser-compat-data (`api/HID.json`,
`api/Element.json`, `api/Gamepad.json`), mozilla/standards-positions #459, WebKit/standards-positions #510,
mdqinc/SDL_GameControllerDB, libsdl-org/SDL, vhspace/sdl3-rs, Arvamer/gilrs (mirror of
gitlab.com/gilrs-project/gilrs), OpenActionAPI/rust-elgato-streamdeck, abcminiuser/python-elgato-streamdeck,
Julusian/node-elgato-stream-deck, nekename/OpenDeck, StreamController/StreamController, bitfocus/companion,
libuvc/libuvc, l1npengtul/nokhwa (`README.md`, `nokhwa-core/src/control.rs`), raymanfx/libv4l-rs,
soyersoyer/cameractrls, arcnmx/ddc-hi-rs, rockowitz/ddcutil (`src/app_ddcutil/main.c`), emoacht/Monitorian,
xanderfrangos/twinkle-tray, MonitorControl/MonitorControl, microe1/MouseTester, FreneticLLC/KeyboardChatterBlocker.

**crates.io API** (`https://crates.io/api/v1/crates/<name>`): hidapi, async-hid, nusb, rusb, evdev, gilrs,
ddc-hi, ddc, ddc-winapi, ddc-i2c, ddc-macos, nokhwa, v4l, uvc, elgato-streamdeck, streamdeck,
rdev, uinput, input-linux, keyberon, kanata-keyberon, sdl2, sdl3, windows, hidreport, usbd-hid, hut,
basic-udev; and gilrs 0.11.2's README (`/api/v1/crates/gilrs/0.11.2/readme`).

**Microsoft Learn** (updated dates as each page gives them): "Developing Keyboard and Mouse HID Client
Drivers" (2025-07-18); "Configuration of Keyboard and Mouse Class Drivers", now under previous-versions
(2024-07-19); KBDLLHOOKSTRUCT (2024-02-22); LowLevelKeyboardProc (2025-07-16); SendInput (2025-07-01);
"Raw Input Overview" (2026-03-18); HidD_SetFeature (2024-02-22); "Driver Signing Policy" (2025-07-18);
"Remap Keys and Shortcuts with PowerToys Keyboard Manager" (2026-07-30); "Dynamic lighting" (2026-05-28);
"Monitor Configuration", "Using the High-Level Monitor Configuration Functions" and "Using the Low-Level
Monitor Configuration Functions" (all 2025-03-11); "USB Video Class Driver Overview" (2025-03-25).

**Other primary sources:** docs.kernel.org "HIDRAW - Raw Access to USB and Bluetooth Human Interface
Devices", "uinput module" and the uvcvideo driver page (each showing 7.4.0-rc6, undated); MDN "WebHID
API" (modified 2024-10-17); usb.org "Video Class v1.5 document set" (2012-08-09), "HID Usage Tables 1.7"
(2026-01-27), "Device Class Definition for HID 1.11" (undated page), usb.org/hid; vesa.org/vesa-standards
(undated); ddcutil.com (3.0.2 announced 2026-09-23); docs.elgato.com/streamdeck/hid (undated);
partner.steamgames.com Steam Input pages (undated); Apple Technical Note TN2450 (revised 2017-08-21);
W3C "UI Events KeyboardEvent code Values" (2025-04-22); gnu.org licence list (updated 2026-04-22);
playvalorant.com "Vanguard x VALORANT" (2024-09-20); support.riotgames.com "Addressing cheating in
VALORANT" (2026-05-31); us.forums.blizzard.com "Policy Update for Input Broadcasting Software"
(2020-11-03).

**Secondary source:** gamingonlinux.com, "Valve bans keyboard automation in Counter-Strike 2 update"
(2024-08-21), for Valve's "Side-stepping Skill" announcement of 2024-08-19.

## Sources not reached

- **Valve's own announcement page** (steamcommunity.com and store.steampowered.com news pages render
  only through scripts that never loaded; counter-strike.net redirected to its news list). Quoted from
  GamingOnLinux instead.
- **api.steampowered.com**: robots.txt disallows everything (see "How this was read").
- **gitlab.freedesktop.org** (libinput and related): robots.txt disallows Claude's agents by name.
- **GitLab's API and raw files** (OpenRGB, gilrs): disallowed by gitlab.com's robots.txt; GitHub mirrors
  and crates.io used.
- **autohotkey.com** documentation: a Cloudflare browser check; its source was read instead.
- **faceit.com**: a Cloudflare browser check; no FACEIT rule is quoted.
- **wicg.github.io/webhid**: the old address returned no content; the WHATWG repository was read.
- **PC Gamer's article on Valve's ban**: its body did not come through.
- **The VESA, UVC and HID specification files themselves** (PDF and zip): located, not downloaded.

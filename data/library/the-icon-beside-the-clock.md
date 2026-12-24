# The icon beside the clock: HumanityOS in the background

**Checked against the code on 2026-12-18** (`src/base/tray.rs`, `src/base/mod.rs` `tray_line` and
`quit`, `data/notifications/notifications.json`, the `base.*` and `notifications.tray*` words in
`data/i18n/en.json`; the design is [base-service.md](https://github.com/Shaostoul/Humanity/blob/main/docs/design/base-service.md)). For computers:
Windows, macOS and Linux. The phone app works differently and is not covered here.

## What it is

When you open HumanityOS on a computer, two things start:

- **The game, Project Universe**, in its own window: the 3D world and every page of the app.
- **A small helper that runs in the background.** It has no window of its own. You see it as the
  HumanityOS icon beside the clock (Windows calls that corner the notification area; on a Mac it
  is the menu bar at the top). It keeps you connected to your servers and brings you notices, so
  closing the game does not have to cut you off. It uses a little memory and almost no processor
  time, and it never runs the 3D world or uses your graphics card.

A **dot on the icon** means notices you have not opened yet. When everything is muted, the icon is
dimmed with a bell and a slash. Rest the pointer on it and it says in words how things are,
including when your identity is locked.

## Clicking it

- **Click the icon**: plays Project Universe, or brings its window to the front if it is already
  open.
- **Right-click the icon** for its menu:

| Menu line | What it does |
|---|---|
| **Play Project Universe** (or **Show Project Universe** while it runs) | Starts the game, or brings its window to the front. |
| **Open Chat** | Opens Chat in a small window of its own, without starting the game. |
| **Unlock your identity** / **Lock your identity** | Your identity is the key that proves who you are and opens your messages. Unlock opens a small window for your PIN or passphrase. Lock closes it again: messages and other work that need it wait until you unlock. Which one you see depends on whether it is unlocked now. |
| **Mute everything** | Stops every notice for 1 hour, 8 hours, or until you unmute. While it is on, the menu shows how long it lasts and offers to unmute. |
| **Quit HumanityOS** | Closes everything: the Chat and other small windows close, the game saves and closes, and then the helper ends and the icon goes away. |

**If the game ever stops unexpectedly**, the menu says so and offers four more lines: **Start
Project Universe again**, **Start with the simplest settings** (useful if the game keeps stopping,
for example because of a graphics setting), **Open the crash log** (opens the log in your text
editor) and **Report this crash** (opens the Bugs page in a small window, ready to send).

If that keeps happening right after HumanityOS was updated, there is one line more: **Go back to the version
before**. It asks first, and keeps a copy of your files, saves and messages before anything changes. More:
[If HumanityOS will not open after an update](/library#getting-started).

## Quitting fully

Closing the game's window closes the game. Whether the helper and its icon stay depends on your
settings (below). To be sure **nothing** of HumanityOS is left running, right-click the icon and
choose **Quit HumanityOS**.

## Choosing how much stays running

In the game, open **Settings > Notifications**:

- **Show HumanityOS in the notification area** (on unless you turn it off) shows the icon.
- **Keep HumanityOS running in the background** (off unless you turn it on): after you close the
  game, the icon stays, so HumanityOS can still tell you when messages arrive. Off, closing the
  game ends HumanityOS.
- **Stay connected while HumanityOS is closed** (off unless you turn it on) keeps your servers
  connected in the background, so direct messages and mentions still reach you as notices.

In **Settings > Account**:

- **When I sign in to this computer** chooses what starts with your computer: Nothing, HumanityOS
  in the background (just the icon, no window), or HumanityOS, open.
- **Keep my identity unlocked** chooses how long your identity stays unlocked once you unlock it:
  until you sign out of the computer or restart it (the default), or a shorter time. Locking it
  from the icon's menu always works too. If you chose to have HumanityOS remember your identity on
  this device, it unlocks by itself; with a PIN or a passphrase it starts locked, and the icon's
  menu offers **Unlock your identity**.

## On Linux

Some Linux desktops show no icons beside the clock, such as GNOME without its AppIndicator
extension. That is the desktop's own rule, not ours. There HumanityOS cannot keep running in the
background, since nothing would show that it does, so it ends with the game.

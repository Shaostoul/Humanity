# Changing keys

**Checked against the code 2026-12-11 (version 0.1589.7); again 2026-12-26: the light, photo mode, picture and debug
console keys (`data/keybinds.toml`), and 2026-12-31: the ? key.** Read [modding-basics.md](/library#modding-basics)
first if you have not edited a game file before.

Every key the HumanityOS desktop app reads (walking, jumping, opening the inventory, the developer
tools on F2 to F11) can be changed, in the app or in a plain text file, and the change works at once,
even while the game runs. This guide shows three ways, from the easiest to the one that changes the
game for everyone who plays from your game folder.

A few words first:

- An **action** is one thing a key can do: jump, open the inventory, undo. Each action has a short
  name in the files, like `jump` or `inventory`.
- A **binding** is the list of keys that do one action. `sprint` has two: either Shift key works.
- A **combination** (the files call it a chord) is a key pressed while Ctrl, Shift or Alt is held,
  like Ctrl+Z.

To see the keys, hold **F1** on any screen: it lists the ones that work there, as you have set them. These came in
December 2026, so an older list may lack them or have them wrong:

| Key | What it does | Its name in the files |
|---|---|---|
| L | turns on the best light you carry (a headlamp, a flashlight, a lantern), or a small flashlight if you have none | `held_light` |
| P | photo mode: a camera of its own beside you | `photo_mode` |
| N | in Edit look: your figure with the body you looked at before, and back | `compare_bodies` |
| F12 | saves a picture of the screen, on every page and in the game | `screenshot` |
| F7 | the debug console, which was on F12 before | `debug_console` |
| ? (Shift and /) | the name of every button on the screen at once; again, Escape or a press anywhere takes them away | `show_names` |

## Way 1: Settings > Controls

1. Open **Settings**, then **Controls**.
2. Scroll past the mouse settings to **Keys**. The actions are listed in groups (Movement,
   Interaction, Camera, World, Hotbar, Construction editor, On every screen, Developer tools), each
   with a **Key** and a **Second key** column.
3. Click the key you want to change. It shows "Press a key...".
4. Press the new key. Hold Ctrl, Shift or Alt while you press it to make a combination.
   - **Escape** (the Back key) cancels without changing anything.
   - **Delete** leaves the action without that key.
   - A key the operating system keeps for itself (the Windows key, Alt+Tab, Alt+F4 and a few more,
     listed in the **Keys the operating system keeps** box at the bottom of the page) is refused,
     with the reason.
   - A key another action already has is not taken silently: the page says "<key> is already the key
     for <action>." and offers **Move it to <your action>** or **Cancel**.
5. That is all. The new key works straight away and is saved for you.

**Reset** beside an action puts it back on its default keys. **Reset all keys to defaults** puts
every action back.

The same page holds a few settings that are not keys: mouse sensitivity, inverted look, aim assist on
in-world screens, and whether crouch is held or toggled. Those are saved with your other settings in
`config.json`, not in the key files.

## Way 2: your own key file, in Notepad

Everything Way 1 does is written into a small text file that belongs to you. You can edit that file
directly.

1. Open **Settings > Controls** and scroll to the box **Your key file**. It shows two paths:
   **Your file:** (yours) and **The defaults:** (the game's).
2. Press **Open my key file**. Your file opens in Notepad (on a Mac the default text editor, on Linux
   whatever `xdg-open` chooses). If you have never changed a key, the file is made first.
3. Read the top of the file. Every action is listed under its group, with its default keys, as a
   line starting with `#`, which means "only a note":

   ```toml
   [movement]
   # move_forward = ["W"]
   # jump = ["Space"]
   # crouch = ["C"]
   ```

4. To change an action, take away the `#` and the space after it, and write the keys you want. To
   crouch with the left Ctrl key instead of C:

   ```toml
   crouch = ["ControlLeft"]
   ```

5. Save the file.

What you should see: a message on the screen, "keybinds.toml was read again: its keys
work now." Press the new key in the game. (If what you saved gives every action the keys it already
had, nothing changed, and no message appears.)

Where the file is, if you want to find it yourself (the **Show the folder** button opens its folder):

- Windows: `%APPDATA%\HumanityOS\keybinds.toml`;
- Portable mode: `keybinds.toml` next to the program;
- macOS and Linux: `~/.config/HumanityOS/keybinds.toml`.

### How a line is written

```toml
jump = ["Space"]                        # one key
sprint = ["ShiftLeft", "ShiftRight"]    # more than one: any of them works
undo = ["Ctrl+Z"]                       # a combination
redo = ["Ctrl+Shift+Z", "Ctrl+Y"]       # combinations, in the order Ctrl, Shift, Alt
creature_editor = []                    # no key at all
```

- The keys go in square brackets, each in double quotes, separated by commas.
- **Key names:** letters and digits as themselves (`"W"`, `"1"`); other keys by name, such as
  `"Space"`, `"Enter"`, `"Tab"`, `"Escape"`, `"ShiftLeft"`, `"ControlRight"`, `"AltLeft"`,
  `"ArrowUp"`, `"F1"` to `"F24"`, `"Numpad0"`, `"BracketLeft"` for `[`, `"Minus"` for `-`. The full
  list is at the top of the game's own key file (`data/keybinds.toml`). Upper or lower case both
  work.
- A name says where a key **sits** on a US keyboard, not the letter printed on it. `"W"` is the key
  above `"S"` on every keyboard, so on a French AZERTY keyboard it is the key printed Z. Walking
  keeps its shape whatever your layout.
- A key written alone works whatever else you hold, so you can sprint and walk at once. A key
  written with `Ctrl+`, `Shift+` or `Alt+` needs exactly those held. Ctrl means Command on a Mac.
- **One key does one thing.** In your own file, giving a key to an action takes it away from
  whichever action the defaults gave it to. Writing the same key for two actions in your own file is
  a mistake the game refuses.
- **Two keys do more than one thing by themselves.** `drop_thing` (T) held puts down what is in your hand; tapped it
  takes back what you put down or hold out, or says no thanks to what somebody holds out to you. `interact` (E, the Use
  key) uses, picks up, takes or gives, by what is in front of you. Change the line and all of it goes along.
  (Checked against the code 2026-12-26.)
- The `[group]` headings in your file are only there to make it readable: an action can sit under
  any of them.
- Inside a text box (chat, a search field), keys keep their usual meaning: typing, Enter, the
  arrows, Ctrl+C and Ctrl+V. The bindings are for the game and the app around it.

### Two things to know

- **Settings > Controls writes your file whole.** When you change a key on that page, your file is
  written again, so notes you typed into it are not kept. Your key lines are.
- **Your file holds only what you changed**, so a game update never gets in its way: new actions an
  update adds keep their default keys.

### If a line is wrong

The game refuses a file that has a mistake in it, **the whole file**, and keeps the keys it had.

- **While the game runs:** a message says "Your key file was not used, so the keys stay as they
  were." and what is wrong. Settings > Controls shows a yellow box under **Keys** headed "Your key
  file was not used", with each wrong line by number and what to fix. Fix it and save again.
- **When the game starts with a wrong line in your file:** it uses every line of your file that did
  read, and the default keys for each line to fix, and shows the same yellow box.
- If you change a key on the Controls page while your file has a mistake in it, the game first keeps
  your file as it was, as `keybinds.kept-1.toml` beside it (the number counts up), and says so. Copy
  anything you want back from that copy.

What the game refuses: a line not written the way TOML needs (a missing quote or bracket); a key name
it does not know (usually a misspelling); an action name it does not have; a key given to two
actions; an action written twice; keys not in square brackets; a key the operating system keeps.

## Way 3: change the defaults for everyone (a mod)

The game's own key file is `keybinds.toml` in the data folder (**Open the defaults** on the same
page opens it). It holds the default keys every copy of the game starts with, and explains the key
names at the top. Editing it changes the keys for everyone who plays from this game folder, which is
what a key mod does. It also reloads live.

The rules are the same as above, plus two:

- **Every action must have a line**, under a `[group]` heading. Write `action_name = []` for an
  action with no key. A defaults file missing an action is refused whole, and the game uses the copy
  of the defaults built into the program instead.
- **After a game update that adds an action**, an edited defaults file is kept as you left it (your
  edit is never overwritten; see [modding-basics.md](/library#modding-basics), section 5) but now lacks the
  new action, so it is refused until you add that line. Settings > Controls names the missing action:
  "the action "<name>" is missing. Write <name> = [] to leave it without a key."

For your own keys, use your own file (Way 2) rather than this one: it never conflicts with updates.

## What you cannot change yet

The operator's rule (CLAUDE.md, "Moddable with a text editor", 2026-12-08) is that every binding is
changeable in a file Notepad can edit. These are not there yet, and the gap is known:

- **Mouse buttons.** The left and right buttons are read directly by the game
  (`src/engine/frame_mouse.rs`); the wheel and the side buttons cannot be bound. Planned: the mouse's
  side buttons as bindable game buttons, unbound by default, with mouse button names in
  `data/keybinds.toml` ([navigation.md](https://github.com/Shaostoul/Humanity/blob/main/docs/design/navigation.md), section 11).
- **A few keys inside particular pages**, still written in the program: Escape closes the
  notification panel and the server list; Home recentres the Maps view; Left and Right page through a
  game's screenshots on the Apps page; Ctrl+Enter cuts to program in Studio; `/` and Escape search the
  Library; Enter, Backspace, Escape and Delete drive the Calculator; the arrow keys step a slider that
  has focus. The capture's own Delete (Way 1, step 4) is fixed on purpose.
- **The list F1 shows** (`data/keymaps.ron`) follows your keys, but the file itself is read only when
  the game starts.
- **Game controllers.** Nothing reads a gamepad yet.
- **The website** has its own, separate page shortcuts (Settings > Keybindings on the website, kept
  in your browser; its list is `data/keybindings/web.json`). The desktop key files do not affect it.

## Troubleshooting

**I saved my file and no message appeared.** Check that you edited the file whose path Settings >
Controls shows under **Your file:**. Check that Notepad did not save it as `keybinds.toml.txt`
(modding-basics.md, section 2).

**The message says my file was not used.** Read the yellow box on Settings > Controls: it gives the
line number and what to fix. Notepad++ shows line numbers at the left; in Notepad, turn on View >
Status bar to see which line the cursor is on.

**A key does nothing in one place.** Inside a text box keys type text, by design. Some page keys are
fixed (above). And a key the operating system keeps never reaches the game.

**Caps Lock as a key.** Push to talk is on Caps Lock as shipped. Caps Lock still switches capital
letters on and off every time you press it, so choose another key if that gets in the way.

**I want to start over.** Press **Reset all keys to defaults** on Settings > Controls. (Deleting your
own `keybinds.toml` works too, but only from the next start: the running game notices a saved file,
not a deleted one.)

## For the curious

- The design: [input-and-key-bindings.md](https://github.com/Shaostoul/Humanity/blob/main/docs/design/input-and-key-bindings.md).
- Every action the code has: `crates/humanity-core/src/input/bindings.rs` (`GameAction`).
- Reading and checking the files: `crates/humanity-core/src/input/keymap_file.rs`.
- Where the files are and when they are read again: `src/config/keybinds_file.rs`, noticed each frame
  by `src/engine/hot_reload_gates.rs`.
- The Controls page: `src/gui/pages/settings_controls.rs`.

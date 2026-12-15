# Changing colours: the app's theme

**Checked against the code 2026-12-11 (version 0.1589.7).** Read [modding-basics.md](/library#modding-basics)
first if you have not edited a game file before.

The *theme* is every colour and size the HumanityOS desktop app draws with: the backgrounds, the
orange accent, the text, the borders, the button and font sizes, the menu's animations. All of it is
in one text file, `data/gui/theme.ron`, and almost all of it can be changed from inside the app
without opening that file.

Read the next section before you start: which copy of `theme.ron` the app reads depends on how you
have HumanityOS, and in one setup a change cannot be kept yet.

## Which file the app reads (and the catch)

The app reads `data/gui/theme.ron` **once, when it starts**, and it looks in two places only: the
`data` folder of the folder the program was started from, then the `data` folder next to the
program. It does not look in the per-user data folder.

What that means for you (Settings > Data shows your mode under **Storage**):

| Mode | Which `theme.ron` is read | Can you keep a theme? |
|---|---|---|
| **Beside the app (legacy)** (you unzipped the download) | `data\gui\theme.ron` next to the program, which is your data folder's | yes |
| **Portable** | `data\gui\theme.ron` next to the program, your data folder's | yes |
| **Per-user** | none: there is no `data` folder next to the program, so the app uses the colours built into it. The `theme.ron` in `%APPDATA%\HumanityOS\data\gui` is **not** read | **not yet**: changes last until you close the app |

The per-user case is a known gap (written up in
[config-and-data-folders.md](https://github.com/Shaostoul/Humanity/blob/main/docs/design/config-and-data-folders.md), section 6): the theme is the
one part of the app that does not use the data folder the rest of the game reads.

## The reliable way: Settings > Appearance

1. Open **Settings**, then **Appearance**, and scroll to the **Theme colors** box.
2. Click a coloured square (a *swatch*) beside a name such as **Accent** or **Background (card)**. A
   colour picker opens. Choose a colour.
3. Watch the app: the change shows at once, on every page.
4. When you like it, press **Save Theme** at the bottom of the box. A message says "Theme saved".

Sizes are in **Settings > Widgets** (boxes named Sizing, Spacing, Fonts, Borders & Radii, Controls
and Nav), with their own **Save Theme** button. The menu's animations and their speed are in
**Settings > Animations**, saved with **Save Animations**. All three write the same `theme.ron`.

What you should see: after Save Theme and a restart, your colours are still there (in the two modes
where a theme can be kept).

- **Without Save Theme, a change lasts only until you close the app.**
- **In Per-user mode, Save Theme still says "Theme saved", but nothing is written**, because the
  folder it writes to does not exist. That is a fault in the app, found on 2026-12-11. Your
  colours go back at the next start.
- **Reset Colors** (Theme colors) and **Reset to Defaults** (Widgets) put back the colours and sizes
  built into the program. Those differ a little from the shipped `theme.ron`: the shipped file has
  pure black backgrounds, the built-in colours are very dark grey. To get the shipped file back,
  see [Undo](#undo) below.

## The text file way: editing theme.ron

This works in the Beside the app and Portable modes. It is the way to share a theme, or to set a
colour by its exact number.

1. Close the app. (It reads `theme.ron` only when it starts, and Save Theme in the app would write
   over your edit.)
2. Copy `data\gui\theme.ron` somewhere safe first (modding-basics.md, section 6).
3. Open `data\gui\theme.ron` in your text editor. Each colour is one line:

   ```
   accent: (0.929, 0.549, 0.141, 1.0),
   ```

   The four numbers are red, green, blue and *alpha* (how solid the colour is), each from `0.0` to
   `1.0`. Alpha `1.0` is solid; a smaller alpha lets what is underneath show through.
4. Change the numbers you want and save the file.
5. Start the app.

What you should see: the app opens in your colours.

### Turning a colour code into theme.ron numbers

Colour pickers usually give a code like `#ED8C24`: three pairs of characters, red, green and blue,
each a number from 0 to 255 written in hexadecimal. Divide each by 255:

| | Red | Green | Blue |
|---|---|---|---|
| `#ED8C24` in ordinary numbers | 237 | 140 | 36 |
| divided by 255 | 0.929 | 0.549 | 0.141 |

So `#ED8C24` is `(0.929, 0.549, 0.141, 1.0)`: the shipped orange accent. Many colour pickers also
show the red, green and blue numbers from 0 to 255 directly, which saves the first step.

### The names that matter most

The names in the file match the labels in Settings > Appearance:

| In theme.ron | In Settings | What it colours |
|---|---|---|
| `bg_primary`, `bg_secondary`, `bg_tertiary`, `bg_card` | Background (primary), (secondary), (tertiary), (card) | the app's backgrounds, from the deepest to the boxes on top |
| `accent`, `accent_hover`, `accent_pressed` | Accent, Accent (hover), Accent (pressed) | buttons and highlights, and those under the pointer or pressed |
| `text_on_accent` | Text on accent | writing on an accent-coloured button |
| `text_primary`, `text_secondary`, `text_muted` | the text colours | ordinary text, quieter text, the quietest hints |
| `border`, `border_focus` | Border, Border (focus) | box outlines, and the outline of the box you are typing in |
| `success`, `warning`, `danger`, `info` | the message colours | good news, cautions, errors, notes |

The file holds about 190 lines: the map's colours, the chat's, the Studio and Music pages' and more,
and after them the sizes, spacing and fonts. Every one of them can also be changed in Settings.

### Rules for this file

- Keep the shape of each line: the name, a colon, four numbers in round brackets separated by commas,
  and a comma at the end.
- Decimals with a dot (`0.5`), never a comma.
- **A misspelt name is ignored** without a word, so the colour you meant to change stays as it was.
- **A broken file is ignored whole.** If the app cannot read `theme.ron` (a missing bracket, a
  deleted line it needs), it starts with its built-in colours instead (the very dark grey look
  above), and only the log says so: open `game.log` (modding-basics.md, section 4) and search for
  `Failed to parse theme`. The line names the problem and its place in the file.

## The website's colours are separate

- The website's base colours are made from the same `data/gui/theme.ron`, but only when a developer
  runs `node scripts/gen-theme-css.js` (part of `just theme`) and the website is published. Editing
  your copy changes the desktop app only.
- The website's Settings page offers its own theme and accent choices, kept in your browser. Those
  choices come from `data/themes/presets.json`, which is copied into the website's code by
  `node scripts/gen-theme-presets-js.js`. **The desktop app does not read `presets.json`**, so
  editing it in your game folder changes nothing.

## The Dark Mode switch

**Settings > Appearance** has a **Dark Mode** switch. Today it is saved with your settings but nothing
in the desktop app reads it (searched in the code on 2026-12-11), so turning it off does not give you
a light theme. To make a light theme, change the background and text colours as above. This is a
known fault, found on 2026-12-11.

## Undo

- Copy your saved copy of `theme.ron` back, with the app closed.
- If you edited it on the Files page (the **HumanityOS folder** place), press **Put back the previous
  version**.
- After a game update, an edited `theme.ron` is kept as you left it, and Settings > Data lists it
  under "Kept as you left them" with **Use the game's copy**, which puts the shipped file back and
  keeps yours beside it as `theme.ron.yours-<version>`.
- Or take `data\gui\theme.ron` from the zip download of the same version.

## Troubleshooting

**I edited theme.ron and nothing changed.**

1. Did you restart the app? The file is read only at start.
2. Which mode are you in? In Per-user mode the file is not read at all (the table at the top).
3. Did you save with the app open, then press Save Theme in the app? The app's save writes over your
   edit.
4. Is the name spelt exactly as in the file?

**The app opened with dark grey backgrounds instead of my colours.** The file did not read, and the
app used its built-in colours. Search `game.log` for `Failed to parse theme`, or put your copy back.

**Save Theme said "Theme saved" but my colours were gone the next day.** You are in Per-user mode
(above). There is no way to keep a theme there yet.

**Text is hard to read after my change.** Text on a coloured button uses `text_on_accent`: if you
made the accent dark, make that colour light, and the other way round.

## For the curious

- Reading and saving the theme: `load_theme` and `Theme::save` in `src/gui/theme.rs`. Both look at
  `data/gui/theme.ron` under the working folder, then beside the program, never
  `storage::data_dir()`. The app reads it once, in `src/engine/engine_boot.rs`.
- The colour editor: `draw_appearance_content`, `draw_widgets_content` and
  `draw_animations_content` in `src/gui/pages/settings.rs`.
- How the theme is used across the code (one theme source, tokens never literals):
  [ui-system.md](/library#ui-system).
- What reloads when: [hot-reload.md](https://github.com/Shaostoul/Humanity/blob/main/docs/design/hot-reload.md).

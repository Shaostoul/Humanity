# Changing colours: the app's theme

**Checked against the code 2026-12-23** (the corners' three shades and how solid boxes are, 2026-12-26). Read [modding-basics.md](/library#modding-basics) first if you have
not edited a game file before.

The *theme* is every colour and size the HumanityOS desktop app draws with: the backgrounds, the
orange accent, the text, the borders, the button and font sizes, the menu's animations. All of it is
in one text file, `data/gui/theme.ron`, and almost all of it can be changed on the app's **Theme**
page without opening that file. The icons are files too, one each, in `data/gui/icons/`.

## Which file the app reads

`data/gui/theme.ron` in the data folder the app uses: beside the program if you unzipped the download
(or chose Portable), or `%APPDATA%\HumanityOS\data` in Per-user mode. Settings > Data shows which
under **Storage**. The app reads it when it starts, and again whenever you save it in a text editor.

(Until 2026-12-23 the Per-user folder's copy was never read, and Save Theme there said "saved" and
kept nothing.)

## The easy way: the Theme page

1. Open **Theme**, in the System corner beside Settings (or press **Open the Theme page** at the top
   of Settings), and choose **Colors** in the list at the side.
2. Click a coloured square (a *swatch*) beside a name such as **Accent** or **Background (card)**. A
   colour picker opens. Choose a colour.
3. Watch the app: the change shows at once, on every page, and on the sample at the top.
4. When you like it, press **Save theme** at the top. A message says "Theme saved".

The other parts are **Buttons and sizes**, **Menu and corners** (the four corners' colours and sizes),
**Icons** (every icon, with a search), **In the game** (the crosshair, the bars and the cards), **Lines and borders**,
**Maps and charts**, **Movement** (what moves, and how fast), **Panels and backgrounds**, **Text** and **Themes** (a whole look at once). One **Save theme** keeps them all.

### The four corners' colours

**Theme > Menu and corners**, under **The four corners**, has three shades for each corner, from bright to dark: the
corner itself, the piece beside it (the clock, the door into the world, the chat button), and its name. The column of
icons takes the name's shade, a step darker. Pick any colour you like: the app keeps the three in order, and turns an
icon black or white where it could not be read. In `theme.ron` they are `realm_life_bright`, `realm_life` and
`realm_life_deep`, and the same three for `play` (the Game corner), `society` and `system`.

### People's names and pictures

Everybody in the chat has a color of their own, on their name and their round picture. It comes from their account, so a new name
keeps it. **Theme > Colors**, under **People's names and pictures**, has two sliders: **How strong the colors are** (0% makes every name
gray) and **How light the colors are**. In `theme.ron` they are `person_strength` and `person_light`. A color helps your
eye and is no proof of who somebody is: two people can have nearly the same one.

### A whole look at once, and sharing yours

**Theme > Themes** has six ready-made looks: HumanityOS (how the app comes), High contrast, Light, Midnight, Neon and
Paper. Press one and everything changes. Press another to compare.

To keep a look you made:

1. Under **Your own themes**, type a name, and your own name if you want it shown, and press **Keep this look**.
2. It appears as a tile. Press it any time to put it back on. To remove it, hold **Remove** until the ring is full.

To give it to someone:

1. Press **Copy** under your theme, and paste it into a message. Or send the file:
   **Show file** in the app opens its folder, and **Save as a file** on the website saves it.
2. They open Theme > Themes, and either paste it into **Or paste a theme here** and press **Use what I pasted**, or press
   **Open a theme file**. It works in the app and on the website, both ways.

A theme is colors, sizes and how things are drawn, and never a program, so opening one cannot harm your computer. Every
value is checked, and the page names the ones it left out. A theme never changes the size of your words, the space between
them, or whether things move: those stay as you set them. If you do not like it, press **Undo**.

### How the icons look

**Theme > Icons** shows every icon. Above them you choose how they are drawn.

1. Press a ready-made look: **Hard border** puts a black line round sharp white icons, **Soft border** a wide
   one that fades to nothing. **Plain** is how they come.
2. Change what you like: how thick the lines are, the border's width, colour and fade, a glow, a shadow. If you
   pick a border's colour and there is no border yet, one starts.
3. To change one icon alone, click it, then **Give it a look of its own**. The rows now change only that one.
   **Same look as the others** ends it.
4. Press **Save theme**.

In `theme.ron` these are the lines inside `icons: ( ... )`, and `icons_own` holds the icons with a look of
their own. Each icon's drawing is a file in `data/gui/icons/` that you can open and change.

### How the words look

**Theme > Text** changes every word in the app.

1. Press a ready-made look, such as **Roomy** (more space between letters and lines) or **Black outline**.
2. To use another font, press the button beside **Font** and pick one from your computer, or type part of its name.
   The app's own font fills in any letter the other one does not have. If the font has more than one weight, a slider
   for it appears.
3. Move the sliders for the space between letters and lines, the border and the shadow. How large each kind of words
   is comes last.
4. Press **Save theme**.

In `theme.ron` these are the lines inside `text: ( ... )`. If you give someone your file and they do not have the
font, the app says so on this page and uses its own.

### How the lines look

**Theme > Lines and borders** changes the lines around every box and button, and the ones between things: how thick
they are, their color, dashes or dots, a fade, a glow, and how round the corners are. A thickness of 0 takes the lines
around boxes away; buttons and fields always keep an edge, so you can find them. In `theme.ron` these are the lines
inside `lines: ( ... )`.

### A picture or a pattern behind every page

**Theme > Panels and backgrounds** puts something behind every page. Windows, menus and hints stay plain, so they are always
easy to read.

1. Press a tile: a pattern such as **Hexagons** or **Dots**, or the picture of our **Galaxy**. **Nothing** takes it away.
2. For a picture of your own, press **Add a picture** and choose the file. The app keeps a copy in its own folder, the website in
   your browser; it is never sent to anyone. If you share your theme, the other person gets everything but that picture.
3. Under **How it looks**, move **Strength** until you can read easily. A pattern also has a size and a color. **Tint** lays a color
   over all of it, and **How solid boxes are** sets how much shows through the boxes behind the words. They start half
   see-through (50%); at 100% nothing shows through. The words in them are always solid.
4. If a warning says words are hard to read, lower the strength.
5. In the app, press **Save theme**.

To add a pattern for good, put an SVG file (a drawing made of lines, not dots) in `data/gui/backgrounds/`. Drawn in black, it takes the
color a person picks; drawn in colors, it keeps them. Its edges should meet, because it is laid like floor tiles. In `theme.ron` these
are the lines inside `ground: ( ... )`.

### Colors for color-blind eyes

**Theme > Maps and charts** has ready-made sets: **Red and green** for eyes that see those two alike (the most common), **Blue and
yellow**, and **No color**. Press one, and graphs, maps and messages change to colors that stay apart to you. It stays on when you put on
another theme. The buttons after **Seen by** show the sample as other eyes see it, which helps when you make a theme for others.

### The game's screen

**Theme > In the game** (the desktop app only) changes the crosshair, the bars and the cards that appear beside things. The three
samples show them in the dark, on gray rock and on snow. In `theme.ron` these are the lines inside `game: ( ... )`.

### A ready-made look of your own

The ready-made looks are files in `data/gui/looks/`: `icons.json`, `text.json`, `lines.json`, `game.json`, `themes.json` (whole
themes), `charts.json` (the sets for color-blind eyes) and `accents.json` (the round accent buttons). Copy one entry, give it a new `id`, change its numbers and save: a
button with that name is on the page at once. `ranges.json` beside them says how small and how large each size may be
on its slider; widen one there if you want more.

### Keeping it, and going back

- **Without Save theme, a change lasts only until you close the app.** The page says "Not saved yet".
- **Undo** goes back to the look you last saved.
- **Back to the start** goes back to the look the app comes with. That button is always drawn in the
  app's own look, so you can find it even if you made everything one colour.
- **Put this part back to the start**, at the end of each part, does the same for that part only.

## The text file way: editing theme.ron

This is the way to set a colour by its exact number, or to change many at once.

1. If you changed something on the Theme page, press **Save theme** first, so the file holds it.
2. Copy `data\gui\theme.ron` somewhere safe first (modding-basics.md, section 6).
3. Open `data\gui\theme.ron` in your text editor. Each colour is one line:

   ```
   accent: (0.929, 0.549, 0.141, 1.0),
   ```

   The four numbers are red, green, blue and *alpha* (how solid the colour is), each from `0.0` to
   `1.0`. Alpha `1.0` is solid; a smaller alpha lets what is underneath show through.
4. Change the numbers you want and save the file.

What you should see: the app takes your colours at once, and opens in them next time.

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

The names in the file match the names under Theme > Colors (the last row: Theme > Buttons and sizes):

| In theme.ron | On the Theme page | What it colours |
|---|---|---|
| `bg_primary`, `bg_secondary`, `bg_tertiary`, `bg_card` | Background (primary), (secondary), (tertiary), (card) | the app's backgrounds, from the deepest to the boxes on top |
| `accent`, `accent_hover` | Accent, Accent (hover) | buttons and highlights, and those under the pointer |
| `text_on_accent` | Text on accent | writing on an accent-coloured button |
| `text_primary`, `text_secondary`, `text_muted` | the text colours | ordinary text, quieter text, the quietest hints |
| `border`, `border_focus` | Border, Border (focus) | box outlines, and the outline of the box you are typing in |
| `success`, `warning`, `danger`, `info` | the message colours | good news, cautions, errors, notes |
| `hover_fill`, `hover_outline`, `hover_glow_color`, `pressed_fill` | Pointed at: shade, outline color, glow color; Pressed: shade | what a button gets when you point at it or hold it down. The glow shows once `hover_glow`, its width, is more than 0 |

The file holds about 300 lines: the map's colours, the chat's, the Studio and Music pages' and more,
and after them the sizes, spacing and fonts. Every one of them can also be changed on the Theme page.

### Rules for this file

- Keep the shape of each line: the name, a colon, four numbers in round brackets separated by commas,
  and a comma at the end.
- Decimals with a dot (`0.5`), never a comma.
- **A misspelt name is ignored** without a word, so the colour you meant to change stays as it was.
- **A broken file is ignored whole.** If the app cannot read `theme.ron` (a missing bracket, a
  deleted line it needs) while it is open, it keeps the look it has, and a message on the screen names
  the line and what is wrong on it. If it cannot read it when it starts, it opens in the look it comes
  with, says the same, and lists the file on **Settings > Data** under "Not used this run".

## The website's colours are separate

- The website's base colours are made from the same `data/gui/theme.ron`, but only when a developer
  runs `node scripts/gen-theme-css.js` (part of `just theme`) and the website is published. Editing
  your copy changes the desktop app only.
- The website has a Theme page of its own (/theme) with the same parts and the same ready-made themes, and what you
  choose there is kept in your browser. To take your look from the app to the website, copy your theme in the app and
  paste it there (Theme > Themes).

## A light theme

Press **Light** or **Paper** in Theme > Themes. To make one of your own, start from either of them and change the colours
you like. On the website, Theme > Colors can also follow your device: **As this device is set**.

## Undo

- On the Theme page: **Undo**, or **Back to the start**.
- Copy your saved copy of `theme.ron` back.
- If you edited it on the Files page (the **HumanityOS folder** place), press **Put back the previous
  version**.
- After a game update, an edited `theme.ron` is kept as you left it, and Settings > Data lists it
  under "Kept as you left them" with **Use the game's copy**, which puts the shipped file back and
  keeps yours beside it as `theme.ron.yours-<version>`.
- Or take `data\gui\theme.ron` from the zip download of the same version.

## Troubleshooting

**I edited theme.ron and nothing changed.**

1. Is it the file of the folder the app uses? Settings > Data shows the folder under **Storage**.
2. Did the file read? A message says when it does not, and `game.log` (modding-basics.md, section 4)
   keeps it: search for `theme.ron`.
3. Did you press Save theme in the app afterwards? The app's save writes over your edit.
4. Is the name spelt exactly as in the file?

**The app opened in its own look instead of my colours.** The file did not read, and the app used its
own copy. **Settings > Data** says which line is wrong; fix it, or put your copy back.

**Text is hard to read after my change.** Text on a coloured button uses `text_on_accent`: if you
made the accent dark, make that colour light, and the other way round.

## For the curious

- Reading and saving the theme: `load_theme`, `edited` and `Theme::save` in `src/gui/theme/file.rs`.
  The app reads it in `src/engine/engine_boot.rs`, and an edit in `src/engine/hot_reload_gates.rs`.
- The Theme page: `src/gui/pages/theme_page/`, a file for each part.
- How the icons are drawn: `src/gui/theme/icon_look.rs` (the values), `src/gui/widgets/icons/look.rs`.
- How the words and the lines are drawn: `src/gui/theme/text_look.rs`, `line_look.rs` (the values), `drawing.rs`.
- What is pointed at, pressed or off: `src/gui/theme/pointed.rs`. What lies behind the pages: `src/gui/theme/ground.rs`; on the
  website `web/shared/ground.js`. The game's screen: `src/gui/pages/hud_look.rs`. What other eyes see: `src/gui/theme/eyes.rs`.
- A theme as a file, and how one is checked: `src/gui/theme/share.rs`; on the website `web/pages/theme-share.js` and
  `web/shared/theme-values.js`. The plan: [theme-page.md](https://github.com/Shaostoul/Humanity/blob/main/docs/design/theme-page.md).
- How the theme is used across the code (one theme source, tokens never literals):
  [ui-system.md](/library#ui-system).
- What reloads when: [hot-reload.md](https://github.com/Shaostoul/Humanity/blob/main/docs/design/hot-reload.md).

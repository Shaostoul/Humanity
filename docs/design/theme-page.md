# The Theme page: how the whole app looks, in one place

Status: **decided, not built (2026-12-22).** The operator, that day:

> "Do we have a location to view all of the icons in app? In that place can we add a bunch of custom
> properties to the icons to change how they look? Like people want to customize their theme. Maybe someone
> wants a hard black 3px border around sharp white icons. Maybe someone else wants a 9px border that
> smoothly fades in transparency to nothingness. I don't know what other customizable properties we could
> add. All icons should be seen here. Might as well unify tools for assets. We kind of have theme
> customization in settings. I don't feel like calling the page it goes to "dev." Settings is very crowded.
> Maybe we should just have a "Theme" page? That'd clean a lot out of the main settings area. However we
> want to have a link to the theme page in settings. From the Theme page we could customize vector art in
> the GUI like the border lines. We could do icons and Text. What else?"

## 1. What exists (checked against the code, 2026-12-22)

- **No page of the desktop app shows the icons.** The website's Dev page has them, with one slider for their
  thickness (`web/shared/icons.js`, `hos_icon_weight`).
- **Every interface icon is drawn twice:** by a function in the app (`src/gui/widgets/icons.rs`, 1,500
  lines) and as a line drawing on the website (`web/shared/icons.js`). The two do not always look alike.
- The desktop icons take a colour and a size, and nothing else.
- `assets/icons/` holds 134 pictures and 35 vector drawings from earlier. All of them stay (operator,
  2026-12-22).
- Settings holds three sections about looks: Appearance (about 100 colours, text sizes, corners, spacing),
  Animations and Widgets. `data/themes/presets.json` holds ready-made themes. All of it is saved as the
  values of `data/gui/theme.ron`.

## 2. The page

**Name:** Theme. **Where:** the System corner, beside Settings, and a link at the top of Settings.
Appearance, Animations and Widgets move out of Settings into it, so nothing is in two places. Reduce motion
and text size keep a row in Settings too, because a person who needs them looks there first.

| Part | What a person can change |
|---|---|
| Ready-made themes | Pick one, save your own, undo, go back to the start, share one as a file |
| Colours | The colours Appearance has today, with a warning when words become hard to read |
| **Icons** | Every icon shown, with a search. Line thickness, size, colour, sharp or round ends, filled or outlined; a border with its width, colour and hard or fading edge; glow; shadow; how it changes when pointed at or chosen. For all icons, or for one |
| Text | Font, size, weight, space between letters and lines, border, shadow |
| Lines and borders | Thickness, colour, roundness, fade, glow, dashes |
| Buttons and controls | Buttons, sliders, switches, tabs and boxes: shape, fill, and how they look when pointed at, pressed or off |
| Panels and backgrounds | See-through amount, tint, a picture or pattern |
| The four corners | Slant, height, colours, how names are spelled |
| Movement | What Animations holds today, the attack alert included |
| In the game | The crosshair, the bars and the hint cards |
| Maps and charts | Their colours, with sets that work for colour-blind people |

A strip of real controls stays in view and changes as you move a slider.

## 3. Rules

- **One drawing per icon, used by both apps.** The icons become data files (`data/gui/icons/`), one line
  drawing each, read by the app and the website. That is what makes a border or a glow possible once
  instead of 200 times, makes the two match, and lets a person add or change an icon with a text editor.
- **A border can be hard or fade to nothing at any width.** One way: keep for each icon how far every point
  is from its line (a signed distance field). Border, fade, glow and shadow are then one lookup.
- **His two examples are the test:** a hard black 3-pixel border round sharp white icons, and a 9-pixel
  border fading to nothing.
- **Every value is a line in the theme file**, so it can be edited in Notepad and reloads live. A shared
  theme file holds values only, never code, and is checked before it is used.
- **It costs nothing while nothing changes:** a styled icon is made once for each size and look, and made
  again when the theme changes.
- **A theme can never make the app unusable:** "Back to the start" always draws in the standard look, and
  the flash limit (`docs/design/visual-effects.md`, section 4) holds whatever the speed.
- Desktop first, then the website, as always.

## 4. The order

1. The page itself: the three sections moved over, the link in Settings, and every icon shown.
2. Icons as data, one drawing for both apps, matched against today's pictures.
3. Icon borders, fades, glow and shadow, with his two examples as pictures.
4. Text, lines and borders.
5. The rest of the table, and sharing a theme as a file.

<!-- planned files: data/gui/icons/ -->

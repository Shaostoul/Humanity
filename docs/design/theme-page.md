# The Theme page: how the whole app looks, in one place

Status: **decided 2026-12-22; every step of section 4 is built in both apps (2026-12-23).** The operator, on
2026-12-22:

> "Do we have a location to view all of the icons in app? In that place can we add a bunch of custom
> properties to the icons to change how they look? Like people want to customize their theme. Maybe someone
> wants a hard black 3px border around sharp white icons. Maybe someone else wants a 9px border that
> smoothly fades in transparency to nothingness. I don't know what other customizable properties we could
> add. All icons should be seen here. Might as well unify tools for assets. We kind of have theme
> customization in settings. I don't feel like calling the page it goes to "dev." Settings is very crowded.
> Maybe we should just have a "Theme" page? That'd clean a lot out of the main settings area. However we
> want to have a link to the theme page in settings. From the Theme page we could customize vector art in
> the GUI like the border lines. We could do icons and Text. What else?"

## 1. What exists (checked against the code, 2026-12-23)

**Code:** `src/gui/pages/theme_page/` (`mod.rs`: the page and its list of parts; `strip.rs`: the samples
and Save theme, Undo, Back to the start; `rows.rs`: a colour's row and a size's; a file for each part);
`src/gui/theme/parts.rs` (which part a value belongs to, so one part can be put back alone);
`src/gui/theme/file.rs` (the theme file read, saved, and read again when it is edited in a text editor).
For the icons' look: `src/gui/theme/icon_look.rs` (its values and their ranges), `src/gui/widgets/icons/look.rs`
(what they do to a picture), `theme_page/icon_rows.rs` (their rows); on the website `web/shared/icons.js`.
For the words and the lines: `src/gui/theme/text_look.rs` and `line_look.rs` (their values and ranges),
`src/gui/theme/drawing.rs` (what they do to every word and line of the app), `src/gui/fonts/` (a font of this
computer), `theme_page/text.rs` and `lines.rs` (their rows); on the website `web/shared/settings.js` and the
`--line` of `web/shared/theme.css`. `src/gui/theme/ready.rs` reads the ready-made looks of all three.
For whole themes: `src/gui/theme/share.rs` (a look as a theme's values, one put on, a theme file written and
checked), `theme_page/themes.rs` (the part), `theme_page/colors.rs` (the ready-made accents); on the website
`web/shared/theme-values.js` (which of the theme's values the website draws, and as which variables of theme.css),
`web/pages/theme-share.js` (the same as share.rs) and `settings.js`, which puts a person's values on every page.
For what is pointed at, pressed or off: `src/gui/theme/pointed.rs` (over every control of the app),
`theme_page/controls.rs` (its card and samples); on the website the hover rule of `theme.css` and the two after it.
For what lies behind the pages: `src/gui/theme/ground_look.rs` (its values), `src/gui/theme/ground.rs` (over every panel of the
app), `theme_page/panels.rs`; on the website `web/shared/ground.js` and `web/pages/theme-panels.js`. For the game's screen:
`src/gui/theme/game_look.rs`, `src/gui/pages/hud_look.rs` (what draws it, in the game and in the sample), `theme_page/game.rs`.
For the maps and charts: `src/gui/theme/eyes.rs` (what each kind of eye sees, and the sets), `theme_page/charts.rs`.
**Data:** `data/gui/theme.ron`, `data/gui/icons/`, `data/gui/looks/` (the ready-made looks: `icons.json`,
`text.json`, `lines.json`, `game.json`; `themes.json`, `accents.json`; `charts.json`, the sets for color-blind eyes; `ranges.json`, how small and how large each number may
be, and which are a person's own), `data/gui/backgrounds/` (the patterns and the picture), `data/gui/known_fonts.json` (the fonts the website looks for on a device).

- **The page is Theme**, in the System corner beside Settings, with a button to it at the top of Settings.
  Its eleven parts, A to Z in the list at the side: **Buttons and sizes** (Settings' Widgets), **Colors**
  (Settings' Appearance), **Icons**, **In the game** (the app alone), **Lines and borders**, **Maps and charts**, **Menu and
  corners** (the corners' and the top menu's rows of both), **Movement** (Settings' Animations), **Panels and backgrounds**,
  **Text** and **Themes**. The part on screen is a step of Back and Forward.
- **Settings keeps the everyday choices in one section, Basics**: text size, Reduce motion, hints, language,
  time zone, the tour and Developer mode. Text size and Reduce motion are on the Theme page as well, the same
  value in both places. That is the one thing in two places, for the reason section 2 gives.
- **Icons shows every file of `data/gui/icons/`**, 122 of them, with a search; one chosen shows at seven sizes
  with its file and a button that opens its folder. A file added or saved there shows at once, on the page and
  everywhere the icon is used. Every interface icon is one of these files, drawn by the app
  (`src/gui/widgets/icons/pictures.rs`) and written into the website's `web/shared/icons.js`
  (`scripts/gen-icons.js`); the app's own drawings stand in where a file is missing. The twenty that were
  drawn only in code (the music buttons, the moon, the flame, the bell crossed out) got files the same day.
- **Every part has its own way back** ("Put this part back to the start"), beside Undo and Back to the start
  for everything. The page says when the words are too close to the colour behind them (4.5 to 1).
- **How the icons are drawn (step 3)** stands above them, for every icon, or for one given a look of its own:
  - *Lines*: thickness (1 to 6 on the 48 grid), size (50% to 150% of what each place asks), how much closed shapes
    are filled, sharp ends and corners, and one colour everywhere in place of each page's own.
  - *Border*: 0 to 12 pixels, its colour, and how much of it fades, from a hard edge to nothing at all.
  - *Glow*: 0 to 16 pixels, and its colour. *Shadow*: 8 pixels each way, its softness (0 to 12), and its colour.
  - Six ready-made looks to start from, his two among them (Hard border, Soft border). A colour or a fade picked
    for a border, a glow or a shadow that is not there starts one, so a person sees what they picked.
  - The page says when icons of one colour are hard to see (3 to 1), unless their border stands out.
  - In the app each is a line of the theme file (`icons`, and `icons_own` for the icons with their own). The
    website keeps them in the browser by the same names (`icon_border`, `icon_looks_own`) and takes a number in
    its range, a colour as #rrggbb or a name it has, and nothing else, because they are written into the page.
- **How it is drawn.** A border, a fade, a glow and a shadow all come from one measure: how far a point is from the
  icon's lines. The app measures it once for each icon, size and look, and keeps the picture until the look changes
  (`look.rs` `distances`). The website lets the browser do it, with one filter over every icon on the page. A
  plain look adds nothing to either. Drawing the Theme page with 122 icons and more in the browser took a tenth of
  a second with his 9 pixel fade, and about 3 seconds with a 12 pixel border, a 16 pixel glow and a 12 pixel soft
  shadow all at once (2026-12-23, no graphics card used); it is drawn again only when something on it changes.
- **How the words are drawn (step 4)**, for every word of the app or the website:
  - *Font*: any font on the computer, by its name, with the shipped Noto Sans behind it for what it lacks; the
    app lists them with a search, the website lists the well-known ones it finds and takes any name typed. One
    that is not there is said and left alone. Its *weight*, where the font has more than one.
  - *Room*: between letters (0 to 20% of their size), the space between words always rising with it
    (typography.md, rule 6), and between lines (0 to 100% more). Codes keep lining up. Arabic, whose letters
    join, keeps its own spacing. The website's Reading Comfort is these same two values, so the switch in
    Settings and the sliders here never disagree.
  - *Border*: 0 to 3 pixels, under the letters; none round words of nearly its own colour, which it would only smear
    (black words on an orange button, in a black border). *Shadow*: 6 pixels each way, up to 8 soft, and the softer
    the fainter, as a browser draws it.
  - Five ready-made looks; one leaves the font as chosen. The sizes of each kind of words are in this part too.
- **How the lines are drawn (step 4)**, round every box, panel and button and between things: thickness (0 to 6
  pixels), solid, dashed or dotted, how much fades toward the inside, a glow, their colours, and how round the
  corners are; six ready-made looks. **A thickness of 0 hides boxes' lines and never a control's**: a button, a
  field or what is chosen keeps the edge a person finds it by.
  - *In the app* one place does it: a plugin looks through what a frame drew just before it is painted, puts the
    border's and the shadow's copies under each word, and draws each line in one of the theme's edge colours
    again as a band. No page knows about it, and while both looks are plain it returns at once.
  - *On the website* every such line is `var(--line)`, or `var(--line-edge) var(--line-style) <colour>` for a
    control's edge (`theme.css`); a test refuses a line written with a width of its own. A fade and a glow are
    shadows, which `settings.js` gives to the rules that use them, and only while one is chosen.
- **Pointed at, pressed and off (step 5)** is the first card of Buttons and sizes, with samples that stay in each state, so
  a person watches them while dragging, on a touch screen as well:
  - *Pointed at*: the shade laid over a control, its outline's colour and thickness (all three moved here from Colors
    and Lines and borders), and a glow round it, 0 to 16 pixels, with its colour. The app comes with no glow.
  - *Pressed*: a shade over the control while it is held down, half black as shipped. *Off*: how solid a control
    is that cannot be used now, 20% to 80%, so it can neither vanish nor pass for one that works.
  - *Plain buttons*: how much of their own fill they have, down to an outline alone.
  - *In the app* one place does it for every control (`pointed.rs`): it finds the one under the pointer and draws the glow
    before it and the shade under its words, in what the frame drew; a control that is off, held to confirm or covers an
    eighth of the window does not answer. Until then a press changed nothing: `accent_pressed` was a value that
    neither app drew, and it is gone.
  - *An icon* grows (up to 150%) or takes a colour while its button is pointed at, and takes another while it stands for what is
    chosen: the page on screen in the corners and the breadcrumbs, a chosen tab or tile. For all icons, or for one, in Icons.
- **Themes (step 5)** is a whole look at once:
  - *Ready-made*: six (HumanityOS, High contrast, Light, Midnight, Neon, Paper), each a tile drawn in its own
    colours; one press puts it on, and the one that is on is marked. They are lines of `data/gui/looks/themes.json`,
    so a seventh is a line of text. Six ready-made accents stand in Colors (`accents.json`); choosing one brings
    the shade a button takes under the pointer.
  - *Your own*: "Keep this look" puts the look of now under a name, and "Made by" if a person wants it. Each can be put
    on, copied, sent as a file, and removed by holding its button (on the website Space or Enter held does the same).
  - *From someone else*: open a file, or paste one. It says whose it is, and puts it on at once; Undo goes back.
  - **A theme says only what differs** from the look the app comes with, or from the ready-made light one when its page
    is light, so words stay readable in a light theme that names a page and an accent and nothing more.
  - **What is a person's own is never in one:** the size of the words, the room between letters and lines, the size
    things must have to be touched, and whether things move (`ranges.json`, `own`). A theme that names them anyway
    has them left out, and says so. A font is, and one that is not on this computer is said and left alone.
  - **The file is the same for both apps**: `{ "humanityos_theme": 1, "name", "by", "values": { ... } }`, colours as
    `#rrggbb` or `#rrggbbaa`, every value by the app's name for it. It is checked before anything is used: at most 256 KB, a
    colour that is one, a number held to its range, a pattern that is known; anything else is left out and named.
    Nothing in it is ever run or read as a rule. What one app does not draw it carries along untouched.
  - *Where it is kept*: in the app, a look is the theme file and a person's own themes are files in `gui/themes/`
    of their data folder; on the website both stay in the browser.
- **Panels and backgrounds (step 5)** is what lies behind every page:
  - *A pattern or a picture*: seven patterns and a picture of our galaxy (the website's own sky, made for it), each a tile
    to press, and any picture a person adds. A pattern takes a colour, a size and a strength; a picture covers the window and takes a strength.
  - *A tint* over it, and *how solid the boxes on it are*, 30% to 100%; the words in them are always solid. Half since 2026-12-24
    (the operator: "Can we do something to soften the harsh black boxes under text?"): over the website's own sky too
    (theme.css `--card-ground`), where a box with no line round it fades out past its edges (`.hos-card.soft`,
    `quiet_card` in mission.rs). What floats over a page stays solid.
  - **Windows, menus and hints stay plain**, so they are always easy to read; and the page says when the words on the
    pages are hard to read on what was chosen (4.5 to 1, at its palest and its darkest).
  - They are files (`data/gui/backgrounds/`): an SVG put there is a pattern, any other picture covers the window. The app shows
    a new one at once; the website, which cannot list a folder, goes by `index.json`.
  - *In the app* one place does it (`ground.rs`): it finds the panels in what a frame drew, by their colours, and lays the
    pattern on each as a piece of one sheet as large as the window. *On the website* `ground.js` gives the rules that
    fill with a panel's colour three layers over it, held to the window, and takes them off again; it is loaded only once
    something is chosen.
  - *A picture a person adds* is copied into their own data folder, or kept in the browser, under a number: a theme that is
    sent names its files, and a file's own name can say more than a person means to. The picture itself is never sent.
- **In the game (step 5, the app alone)**: the crosshair (a dot, a ring, a cross, or a cross with a dot: size, thickness, gap,
  colour, edge), the bars (length, height, round ends, what is behind them), the cards beside things and the edge of the
  words that stand on the world, with five ready-made looks. The sample shows it in the dark, on grey rock and on snow, since what
  reads on one is lost on another. It is drawn by the game's own code. The website carries it in a theme and shows nothing of it.
- **Maps and charts (step 5)**: every colour of the maps and the graphs, and three sets that keep apart what a colour says
  by itself (the graphs, the music parts, the maps' lines, and good, careful, wrong and note): one for eyes that see red and
  green alike, one for blue and yellow, one for none.
  - The sets were found by calculation and are checked by a test: to the eyes a set is for, its two closest colours are 17 or more apart
    (7 for no colour at all), where the app's own come as close as 2. Eyes are simulated as Machado, Oliveira and Fernandes describe
    them (2009). "Seen by" shows the sample as each kind of eye sees it, and the app names two colours that have become alike.
  - **A set is the person's**, like the size of their words: another theme leaves it on, and a theme they send has nothing of it.
  - It took the place of the website's Colorblind Mode, which showed the whole page as such eyes see it and so took colours
    away from the people it was for (BUG-722). Settings > Accessibility there has a button to this part.
- **The website has the app's own values (2026-12-23):** every colour, size and corner the website draws has a row on its
  page, under the app's name, in the app's order; the table `theme-values.js` is what `gen-theme-css.js`
  writes theme.css from, so a value and its variable cannot part. **Dark pages and light ones keep colours of their
  own** there, since a person can go between them (Dark, Light, As this device is set); sizes hold for both. In high
  contrast (an accessibility switch) a person's colours rest. Midnight and OLED, which were colour schemes of the website's
  own, are Midnight among the ready-made themes and the shipped dark one, black since 2026-12-19.
- **What was not brought to the website:** one size for each kind of words, and the numbers of things it does not
  have (the app's window edge, the 3D game's screen, the eight colours of a graph's lines): no page asks for them, so there is no
  row; the table says which.
- **The website's page is `/theme`** (`web/pages/theme.html`, `theme-app.js`, `theme-share.js`; its shape is shared
  with Settings, `web/shared/sections.css`): the same parts by the same names, each with an address of its own, and
  beside them what only the website has: its own sky (a tile of Panels and backgrounds), the page's width, the top bar. A choice shows at once and is
  kept in the browser (`web/shared/settings.js`), so there is no Save; one that is what the website comes with is not
  kept, so a later change of ours still reaches the person. Undo goes back to how the page was opened. It says when the
  words are too close to a box behind them (4.5 to 1), or an accent or a state's colour to the page (3 to 1). Settings
  there keeps text size, Reduce Motion, language and hints.
- `assets/icons/` holds 134 pictures and 35 vector drawings from earlier. All of them stay (operator,
  2026-12-22).

Tests: `src/gui/pages/theme_page/tests.rs` (every icon file is shown, searched and opened; each part opens and
is a step of the history; the ways back; a phone's width), `src/gui/theme/parts.rs`, `src/gui/theme/file.rs`,
`tests/theme_editor_coverage.rs` (every colour and size has a row), `src/gui/widgets/icons/look_tests.rs` and
`theme_page/icon_rows.rs` (his two examples pixel by pixel, the ready-made looks), `src/gui/theme/drawing_tests.rs` (the plain look
changes nothing, what lies under the letters, a thickness of 0 loses no control, what it costs), `src/gui/theme/pointed_tests.rs`
(the glow under and the shade over, what does not answer, the samples, off and plain), `src/gui/theme/ground_tests.rs` (on the
panels as one piece, under the words, never on a popup, nothing left after), `src/gui/theme/eyes_tests.rs` (each set apart to its eyes,
the sets kept over a theme), `src/gui/pages/hud_look_tests.rs` (the crosshair to the pixel, the bars and cards), `src/gui/fonts/tests.rs`
(the room, a font of this computer), `src/gui/theme/share_tests.rs` (each ready-made theme on, read and off; the way
there and back; someone else's odd file), `scripts/tests/theme-share-web.test.js` (the same on the website, its table
against theme.ron and theme.css, and that a row stands for something a page draws), `scripts/tests/theme-page-web.test.js` (the
website's: every icon, every choice there, kept and dropped, his two examples pixel by pixel, one icon's own look,
the words and the lines on every page with the app's own values, Reading Comfort, a real pointer over a button and an icon,
what lies behind every page and not behind a window, a person's own picture, the sets and the eyes against the app's numbers,
the ways back, each address, a phone's width).

## 2. The page

**Name:** Theme. **Where:** the System corner, beside Settings, and a link at the top of Settings.
Appearance, Animations and Widgets moved out of Settings into it, so nothing is in two places. Reduce motion
and text size keep a row in Settings too, because a person who needs them looks there first.

| Part | What a person can change |
|---|---|
| Ready-made themes | Pick one, save your own, undo, go back to the start, share one as a file |
| Colours | The colours Appearance has today, with a warning when words become hard to read. Since 2026-12-25 also how strong and how light the colours of people's names and pictures are (chat-layout.md, "Each person's own color"); a name is made lighter or darker by itself until it reads |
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

- **One drawing per icon, used by both apps.** The icons are data files (`data/gui/icons/`), one line
  drawing each, read by the app and the website. That is what makes a border or a glow possible once
  instead of 200 times, makes the two match, and lets a person add or change an icon with a text editor.
- **A border can be hard or fade to nothing at any width.** One way: keep for each icon how far every point
  is from its line (a signed distance field). Border, fade, glow and shadow are then one lookup.
- **His two examples are the test:** a hard black 3-pixel border round sharp white icons, and a 9-pixel
  border fading to nothing.
- **Every value is a line in the theme file**, so it can be edited in Notepad and reloads live. A shared
  theme file holds values only, never code, and is checked before it is used.
- **A theme never touches what a person needs to read or to press:** the size of the words, the room between them,
  the size of what is touched, and movement stay as that person set them, whoever's theme is on.
- **It costs nothing while nothing changes:** a styled icon is made once for each size and look, and made
  again when the theme changes.
- **A theme can never make the app unusable:** "Back to the start" always draws in the standard look, and
  the flash limit (`docs/design/visual-effects.md`, section 4) holds whatever the speed.
- Desktop first, then the website, as always.

## 4. The order

1. The page itself: the three sections moved over, the link in Settings, and every icon shown. **Built
   2026-12-23** in the desktop app and on the website.
2. Icons as data, one drawing for both apps, matched against today's pictures. **Built 2026-12-23**, ahead
   of step 1, with the six that were hard to tell at a small size drawn again (`leaf`, `tool`, `ops`,
   `crafting`, `inventory`, `person`).
3. Icon borders, fades, glow and shadow, with his two examples as pictures. **Built 2026-12-23** in both apps. How an
   icon changes when it is pointed at or chosen came with step 5's buttons, since that is the button's to say.
4. Text, lines and borders. **Built 2026-12-23** in both apps. The app's own Noto Sans is one weight; more, and a
   true bold, need its variable file (about 2 MB, SIL Open Font License), which is a download to be asked for first.
5. The rest of the table, and sharing a theme as a file:
   - Ready-made themes, your own, and one as a file to share. **Built 2026-12-23** in both apps.
   - Buttons and controls when pointed at, pressed or off, and an icon when it is pointed at or chosen. **Built
     2026-12-23** in both apps.
   - Panels and backgrounds; the game's crosshair, bars and hint cards; maps and charts, with colours that
     colour-blind people can tell apart. **Built 2026-12-23** in both apps (the game's screen in the app, where the game is).

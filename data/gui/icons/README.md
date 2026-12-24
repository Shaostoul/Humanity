# The icons

One file for each icon, `<name>.svg`. The desktop app reads these files as they are, and the website's
`web/shared/icons.js` is made from them, so both show the same drawing.

**To change one**, open its file in Notepad or a drawing program and save it. The app shows it at once.
For the website, run `node scripts/gen-icons.js` afterwards.

**To add one**, save a new file here. Its name is what `data/gui/navigation.json` and the other data
files call it by.

What a file may hold:

- A square of 48 by 48 (`viewBox="0 0 48 48"`), with the drawing inside about 4 to 44.
- Lines 3 wide with round ends. The first line of each file sets that for the whole drawing.
- `currentColor` wherever a colour goes. The page or the theme fills in the real colour.
- Only these shapes: `path`, `rect`, `circle`, `ellipse`, `line`, `polyline`, `polygon`, `g`.

A drawing should be plain at the size of a letter: few lines, clear gaps.

**How they are drawn** (thicker lines, a border, a glow, a shadow) is not in these files. It is on the Theme
page, for every icon or for one, and in `data/gui/theme.ron` under `icons`. `data/gui/looks/icons.json`
holds the ready-made looks that page offers; a look added to it shows there at once.

# Project Universe's emblems

The operator's own emblems for the game and for Life, as plain vector art: open any of them in a text editor, a browser
or a drawing program (Inkscape is free) and change them.

| File | What it is | Where it came from |
|---|---|---|
| `research-and-development-seal.svg` | The round seal, "Project Universe · Research & Development" | His vector file of July 2019, converted shape for shape on 2026-12-24. The words are outlines, set in Orbitron (SIL Open Font License), so no font is needed to draw it |
| `helmet.svg` | The helmet of the seal, alone on black | His vector file of August 2019, converted the same way |
| `life-star.svg` | Life's emblem: a four-pointed star, two chevrons between each two points, a ring in Life's red | Drawn on 2026-12-24 after a picture of his, "I like the plus shape thing in the middle with the chevrons" |

**The icon in the app and on the website** is a simpler drawing of the helmet, for a square 18 to 44 points tall, in one
colour: `data/gui/icons/helmet.svg`, Play's corner. A whole seal at that size is a grey spot. Changing a file here changes
nothing in the app: change the icon, then run `node scripts/gen-icons.js` for the website. Life's corner shows a small
picture of the sunflower ship, `data/gui/icons/sunflower-ship.webp`.

Badges in this style, printed or embroidered: `docs/design/emblems-and-badges.md`.

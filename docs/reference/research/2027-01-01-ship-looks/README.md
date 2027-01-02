# Ten looks for the mothership, drawn by script (2027-01-01)

The plan is [docs/design/ship-looks.md](../../../design/ship-looks.md). Here is what draws its pictures, without the game or a graphics card.

| File | What it is |
|---|---|
| `looks.js` | the ten looks as data: lists of layers with their sizes in metres and their colors |
| `painter.js` | the one painter, with its kinds of layers; it knows no look by name |
| `draw.js` | the ship's shapes (from `data/ship/flower.ron` and `armor_lotus.ron`), the light and the four views |
| `sky.js` | the real stars for the star map, from `data/stars.csv` (HYG catalog, CC BY-SA 4.0) |
| `sheet.js` | puts pictures side by side |
| `<look>.png` | the drawings, 1200 by 600 |

Draw one again: `node draw.js lagoon <folder> 0.75` (one to ten minutes, one core, lowest priority). `0.3` gives a quick small one.

**What the drawings leave out:** numbers, lamps, hatches and door marks; the still rings' machines; the film's see-through (a petal shows its
own color and a little light from behind, but not the stars behind it). The light comes from ahead and above, which the ship turns to only when she
flies. The little person is 1.8 m tall.

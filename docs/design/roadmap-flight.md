# The Roadmap as a path to fly along

**Code:** `src/gui/pages/roadmap.rs` (the data and which of the two views shows), `src/gui/pages/roadmap/`
(`flight.rs` the path as numbers, `fly.rs` the page, `paint.rs` the drawing, `list.rs` the plain list),
`src/gui/widgets/space.rs` (the sky, the star and the worlds), `src/gui/widgets/cut_box.rs` (the box and the
button with two corners cut), `src/gui/widgets/drawing.rs` (pictures on a page). The website:
`web/pages/roadmap.html`, `web/pages/roadmap-path.js` (the path), `web/pages/roadmap-app.js` (the list and which
of the two shows), `web/shared/roadmap-flight.js` (the path as numbers), `web/shared/space.js` and `space.css`.
**Data:** `data/roadmap.json` (written from `docs/ROADMAP.md` by `scripts/roadmap-to-json.js`), the words
`roadmap.*` in `data/i18n/en.json`, `data/gui/worlds.json`, `data/gui/pictures/`.
**Checked against the code:** 2026-12-25.

## 1. Why

The Roadmap was a wall of text: 131 items, each a paragraph written for the people who build them. The
operator, 2026-12-24, asked for pages that are "more visually pleasant and fun/ctional", without walls of
text and without scrolling where possible, and "the planets follow the path" was their own idea for this one.

A person who opens the page wants three things, in this order: how far along is it, what is being worked on
now, and what is that thing over there. The path answers the first two at a glance and the third with a press.

## 2. What a person sees

- **A road through space**, winding to and fro across the page, green where it is behind us, amber where work
  is under way, blue for what is next and violet for what comes later. It leads to a star.
- **A world for each item**, in the order they come: a living planet for what is finished, one half finished
  with ships at work for what is being built, a globe of lines for what is to come. Its name and an icon stand
  under it.
- **A card** at the foot: the chosen world's name, its status, one plain line, and Read more, which opens the
  whole text in place.
- **At the top:** Done, Now, Next and Later fly there; a ring shows how much is done; As a list.

The page opens on what is being built. What is finished is ordered by the version it came in, the oldest
first; the rest keeps the order of `docs/ROADMAP.md`.

**What the page does not say.** The roadmap records that something is being built, never how much of it is
done, so every world being built is drawn half finished alike. Planned items name no date.

## 3. Moving along it

| With | It does |
|---|---|
| The mouse wheel, over the path | One world for each notch |
| A drag, or a finger | Follows the hand, along the row or from row to row, and stops at a whole world |
| Left and right arrow keys | The world before, the next one |
| Up and down | The world straight above or below |
| Page Up, Page Down, Home, End | A page of worlds, and the two ends |
| Enter, Escape | Read more, and close it |
| The buttons on the card | The world before, the next one |

The card always speaks of a world that is on the page: flown past, it is the nearest that still is. With
Reduce motion (Settings) the path is at its new place at once. The path asks for a new frame only while it moves.

## 4. The shape it takes

`Path::new` works in the size of the words, so with Size of everything (Settings > Look and language) turned up, the page has fewer, equally clear worlds:

- a world needs 13.5 letters' heights across and 9 down: one to five a row, one to three rows;
- narrower than two worlds, the path swings from side to side down the page, one world a row, and the name
  stands beside its world: a phone;
- under 15 by 13 there is no room (a phone with Size of everything at 200%), and the page is the list.

The website works the same shape out from the same sums. `scripts/tests/fixtures/roadmap-path.json` holds the
answers both must give for nine rooms (`node scripts/tests/roadmap-path-web.test.js --write` writes it), so the
two cannot drift apart.

## 5. The plain list

"As a list" is kept (`roadmap_list` in config.json). It holds the same items by theme, each its name and its
plain line, a press opening the whole text; the Right now queue; Recently shipped; the newest three updates
and the way to every update. To a screen reader the path is one control that reads out the world it is on,
and its name says that the list holds the same.

On the website every world on the page is a button of its own, in the path's order: the Tab key stops once, at the
chosen one, and the arrow keys go on from there. The list is kept there as `hos_roadmap_list` in the browser.

The page's guide starts folded (`data/help/page_guides.json`), since the path needs the width.

## 6. Adding an item

In `docs/ROADMAP.md`, after the status: `[planned] <!-- its_id its_icon --> The whole text.` Then its two
sentences:

```
node scripts/i18n-add.js --json '{"roadmap":{"items":{"its_id":{"name":"Two or three words","line":"One plain line."}}}}'
node scripts/roadmap-to-json.js
```

The script refuses, by name, an item without an id, an icon that is a file of `data/gui/icons/`, or its words,
an id used twice, and words no item uses any more. The name, the line and
the whole text are for someone who has never heard of the project; none names a date or promises one. The
whole text says in three to six short sentences what you can do today, checked against the app, and then what is
still to do. How it is built belongs in the design docs, and what is being decided in `docs/PRIORITIES.md`.

## 7. The pictures

`scripts/gen-space-pictures.js` draws each planet of `data/gui/worlds.json` once, from its recipe (its sea, low
land, high land and air), into `data/gui/pictures/`, and the half finished ones, the globe of lines and the gas
behind them. They are 384 pixels a side and 6 to 25 KB each. Nothing is worked out while the page is open: a
frame is one picture for the gas, one mesh for the stars, one for the road and one picture a world. A new
planet is a new row in the file and one run of the script (it needs ffmpeg for WebP).

The four colours are theme colours (`map_road_done`, `_now`, `_next`, `_later`) and are in the sets for color-blind
eyes; what a stretch is never rests on its colour alone, since its worlds look different and the card names
its status.

**Cost:** cosmetic, local, never networked. At most 16 worlds and their names are drawn; 20 pictures of
384 by 384 are 11 MB of video memory once all have been seen.

## 8. Other pages in this style

The sky, the worlds, the cut box and its button are shared widgets, for the Mission, Colony and Profile pages
the operator's drawings show in the same look.

# Spec sheets: one sheet for every kind of thing, with a live picture you can change

**Status (2026-12-24):** rung 1 built: the mothership's sheet from the Colony page, in the app and on the website. Rung 2 built in the
app: change a copy of the ship on its sheet and save it as yours. Rungs 3 to 7 are a plan.

**Files:** `crates/humanity-core/src/spec_sheet.rs` (the rows as data, how a number is said), `data/sheets/<kind>.ron` (the rows),
`src/gui/widgets/spec_sheet.rs` (the window), `crates/humanity-systems/src/ship_sheet.rs` (a ship's figures),
`crates/humanity-ship/src/ship_model.rs` (a ship as one small model), `data/ship/drums.ron` (`small_model`),
`crates/humanity-ship/src/ship_gen/mine.rs` (a person's own ships),
`src/gui/model_view/` (the picture). Website: `web/shared/spec-sheet.js` and `.css`, `web/shared/sheets/` (written by the app),
`web/shared/model-view.js`.

**Asked for:** 2026-12-24, by the operator, about the mothership's spec sheet. Verbatim: "Let's make this a thing in
HOS. Structure it however we need to fit logically and cleanly. We could even allow customization of procedural things in
this sheet. The little window could even show a live preview. Pretty much for the player character too and all gear,
vehicles, planets, etc."

## 1. The idea

One layout for every kind of thing: a live picture, the controls for what can be changed, and the numbers, which follow as
you change it. The sheet reads the thing's own data file and asks the game's own functions for what is worked out. No
number is typed a second time, so a sheet can't go out of date the way a drawn one does.

## 2. Where it lives (no new page with an old page's job)

- **The sheet is a widget**, not a page. Whatever shows a thing opens its sheet with one button, "Spec sheet": the ship on Colony
  (built), you on Avatar, gear in your pack and at the benches, vehicles at the colony's laboratory, homes on Your home, planets
  on the maps.
- **To browse them all:** a third part of the Workshop, by the switch at its top, beside Your workshop and The colony's
  laboratory. The Workshop is Play pages' and was not on main when rung 1 landed, so this part waits for it (rung 4). It is also
  what the gallery and the game's market show: a card there opens the sheet.
- The showroom stays the character's editor and the Planet Tuner stays a dev page. Both become ways in to the same rows.

## 3. What there is to build on (checked against the code 2026-12-24)

| Piece | Where |
|---|---|
| A 3D view inside a page, turned with the mouse or the arrow keys | `src/gui/model_view/` (`Viewer::picture`; web: `web/shared/model-view.js`) |
| A model's nodes, size and faults in words | `docs/design/model-inspector.md`, rung 1 |
| Changing one value of a data file and keeping its comments | `src/assets/ron_edit.rs` |
| A planet changed live | `src/gui/pages/planet_tuner.rs` |
| The character's live figure and its sliders | `src/gui/pages/showroom.rs`, `crates/humanity-core/src/showroom.rs` |
| A whole ship from a short order, its figures and its refusals | `data/ship/orders/`, `crates/humanity-ship/src/ship_gen/` |
| Vehicles as measures | `data/vehicles/kits.ron` |

## 4. The data

`data/sheets/<kind>.ron`, one file a kind. The file is the KIND's and not the thing's: `ship.ron` serves the mothership and any
other ship of turning rings, and the page that opens the sheet names the thing. Each file lists its groups in order, and each
row says:

- its label and hint, by i18n key, and its unit;
- where its number comes from (`from`, and `by` for a thing measured two ways): the way to it in the thing's **facts**;
- whether it is always shown or under "More numbers" (`more`).

**The facts** are one JSON object made by whoever knows the thing. A ship's hold its order, the rules it was built with, its ring's
grid, every figure the generator worked out, and `sums`: the few a person asks for that none of those says outright (a diameter
where they hold a radius, the whole weight where they hold its parts), each one line of arithmetic. So a new row about something the
game already works out is a line in a text file and no code.

**Three answers.** A row about a part this thing doesn't have (a mast, on a ship without one) leaves itself out in silence. A row whose
`from` names nothing the game knows is a mistake in the file: the sheet names it at its foot, where whoever is editing looks. (The
plan had this on the Testing page; the sheet itself is nearer.) And a test reads the file, opens the ship people live on and every
other order, and fails on a row nothing answers.

**No number can be typed.** A row has no place for a value and the file refuses one; a test refuses a figure in the sheet's words.

**A row says how it is changed** (`change`, rung 2): a slider with its ends and its step, a few choices listed there, or a list the facts
hold (the hull metals of `gen_rules.ron`). Each names the one place in the thing's own data it sets. So a new control is a line in a text
file too. A row can also say which of its choices the thing has now (the unit `Choice`), which is how the sheet says "Glass roof".

Later rungs add to a row, when the first of them needs it: its standing where that matters (in the game, planned, an idea, real, made up).

**What the ship's sheet does not say.** How many people it feeds (about 125,000 by the master plan's 1.27) is a planner's estimate and
not a sum of the game's, so it has no row until the game works it out. The weight leaves out the mast, as the generator does, and says so.

## 5. The picture

- **The same view as the model viewer**, with the sheet's words beside it. Turned by dragging or with the arrow keys; nothing turns by
  itself, so there is nothing for reduced motion to stop. The controller is still to come.
- **A ship is one small model made from its plan** (`ship_model.rs`): the surfaces the world draws it from, a circle in 96 pieces, each in
  its material's own colour as seen from far off (a glass roof's bars are their share of the glass). What the hull hides is left out. The
  floor is one picture from above of what the ring's grid deals each cell: homes with their gardens, parks, streets, the herds'
  grass. `data/ship/drums.ron`'s `small_model` holds the numbers.
- **It is a `.glb` file in memory**, so the app's viewer and the website's read the same bytes, and the website's copy is checked against it.
- **Cost:** made on a worker, when the sheet opens and after each change. The picture is drawn again only when it is turned or the model is
  another. Budget: 2 ms of GPU a frame at most, nothing while hidden or still, one view at a time; a rebuild never blocks a frame.

- **The hull's paint** (2026-12-24) is one more map, round each ring: the dark cooling panels that shed the reactors' heat (one for
  every 500 homes, 0.44 km2, the master plan's 1.25), a stripe between the eight parts, each part's number and the ship's name.
  `small_model.paint` in `data/ship/drums.ron` says all of it. The name there is the placeholder until a vote. Only the sheet's model
  has paint: the world's own hull is bare until its paint is built, which should read the same lines.

## 6. Changing things

Built for the ship (rung 2, in the app):

- **"Change it"** puts a slider or buttons under each row that can be changed: how wide the rings are, how heavy you feel, how many pairs of
  rings, what the hull is built of, the roof and its arches, the front wall, what stands ahead and behind, the water shield.
- **Your change is a copy.** The original is never altered. "Back to the original" is always there, and Undo; a slider's whole way is one
  step back.
- **The numbers follow at once, the picture as fast as it can:** one worker answers the newest change with the numbers, then makes the
  model, and leaves out what came in between. The last picture stays until the new one is ready, seen from where you had it.
- **A limit says why,** in the generator's own words (`Refusal`), and the change goes back when you let go: "Steel S690QL cannot carry its own
  spinning weight here ... It can hold itself only in rings up to 4,612 m across."
- **Save as mine** keeps the copy under a name you give it, as an order file like the shipped ones, in your own folder (`designs` beside your
  settings, laid out as `data/` is, so a file can be copied there or sent to a friend). The same name replaces, another is another one.
  Yours are listed on the sheet, to open or delete, and stand in Compare ships among the rest. A change you did not save waits in
  the sheet until you open another or close the app.
- **Compare ships' form is gone.** Its Change buttons open the sheet. It wrote over the shipped order files; nothing does now.
- **Not yet:** a ring's length. The rules set it (`length_over_radius`), and an order has no field for it.

Still to come with the kinds they are about:

- **What it costs shows as you go:** materials and time to print, from the recipes (rung 4: a ship has no recipe). Never a price.
- **Anybody may design; using it follows who decides:** your own home and gear, you; the ship, a vote;
  a planet, whoever runs the server. The sheet says which before a person starts.
- **A build code** carries the changed rows and the kind, nothing else: no names, no home. It is read as data, with every value
  checked against the row's own ends. Game weapons: a code is for the game only, and a sheet never says how to make a real one.
- **Your character's sheet is yours alone** until you choose to show it.

## 7. Sharing (rung 3)

- **Save as picture:** the whole sheet, 2x, with name, version and date, into the pictures folder of the screenshot key.
- **A technical drawing** made by the game from the parts: front, side and top to scale with its measures, as PNG and SVG
  (the operator, 2026-12-24, about the ship's joint drawings: "I love those. Those are perfect for sharing online.").
- **Two side by side:** yours against the original, or two ships.

## 8. Rungs, in build order (every one gets built; one working before many)

1. **The mothership, read only** (built 2026-12-24): the widget, `data/sheets/ship.ron`, the live picture, opened from Colony.
2. **Change the ship** (built in the app 2026-12-24, but for a ring's length): ring size, pairs, metal, roof, weight; numbers, picture and
   limits follow; save as mine.
3. **Share:** picture, build code, technical drawing, side by side.
4. **Vehicles and gear,** and the Workshop's third part to browse them.
5. **You:** the character's sheet on Avatar.
6. **Planets,** from the maps, on the tuner's rows.
7. **Homes, machines, furniture, plants, animals,** then mechs and power armor as they come; the gallery opens sheets.

**The website mirrors each rung.** The generator does not run in a browser, so the app writes the sheet for it: the rows with their
answers and the model, in `web/shared/sheets/`. After a change to the ship, `the_websites_sheet_is_the_apps` fails until they are written
again (`HUMANITY_WRITE_SPEC_SHEETS=1 node scripts/lib-tests.js --crate humanity-systems the_websites_sheet`). For the same reason changing
a ship is the app's alone, and the website's sheet says so at its foot.

Out of scope: people's own uploaded models (custom uploads are off on our server), and prices.

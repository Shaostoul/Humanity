# Ship looks: what the mothership wears, for people to vote on

Code and data: `data/patterns/lagoon.ron` (the first of the ten), `crates/humanity-core/src/patterns.rs`, `src/engine/ship_paint.rs`,
`assets/shaders/ship_paint.wgsl`. The drawings of all ten: `docs/reference/research/2027-01-01-ship-looks/` (`painter.js`, `looks.js`,
`draw.js`). What a look is laid over: `data/ship/outside_look.ron`, `assets/shaders/big_leaves.wgsl`, `ship_outside.wgsl`.
Checked against the code 2027-01-02.

**Asked for 2027-01-01.** "should we keep the default appearance on the main mothership or change the various aspects? Like, the petals now
look like they're the base material. But what if people want the butterfly ones or whatever? ... We could start with 10 versions you create
that people vote on. ... That way you, Claude, get 10 chances to create 10 variants that are so absolutely amazing at every detail distance
that 10 humans have a hard time beating you. When painted they can look like water. Base nonpainted materials is always default."

**Look 0 is the bare ship** (master plan 1.35): film, steel, carbon and aluminum. It is the default and stands first in every list.

## The ten

Each drawing shows four distances: the whole ship, one large petal (14.3 km), a person standing on it, and 12 cm in front of one's face.
Numbers, lamps and door marks are left out of the drawings. The light in them is a stand-in.

| | Look | From afar | One petal | Standing on it | A hand's breadth | What moves |
|---|---|---|---|---|---|---|
| 1 | **Butterfly** | three crowns: sapphire, emerald, ruby | a wing with veins, a dark rim of light spots, one eye | scales 3.6 m wide, laid like roof tiles | the same scales again, 5 mm wide, with ridges | color turns as you move past |
| 2 | **Lagoon** | sand, turquoise, then deep sea toward the tips | reefs under nets of light | waves of light over coral | coral polyps, each with eight arms | the nets of light drift |
| 3 | **Mother of pearl** | white, with soft rose and green | growth lines, as in a shell | terraces a finger high | tablets of pearl, each grown in a spiral | the sheen, as you move |
| 4 | **Night meadow** | flowers round the middle, dusk at the tips | stems 4 to 10 km tall | grass and flowers | a leaf with dew | nothing: its lights glow steadily |
| 5 | **Mended with gold** | pale green porcelain; rivers of gold run on from petal to petal | one big break, mended | a web of fine cracks | gold in the crack, bubbles in the glaze | nothing |
| 6 | **Feathers** | a fan from scarlet over gold to blue | one feather with its shaft and an eye | barbs as thick as an old tree | barbs on barbs | nothing |
| 7 | **Star map** | the open flower is a map of the sky: its north pole in the middle, every star one can see without a telescope in its true place, down to 37 degrees south | a slice of sky with gold lines for its hours | a star of gold 100 m across in blue stone | lapis lazuli with specks of gold | nothing |
| 8 | **The year** | every petal stands for one of 13 months of four weeks: blossom, green, gold, red, frost | a leaf with all its veins | the net of a leaf | leaf cells and dew | the seasons go round the ship once a year |
| 9 | **Quilt** | rings of warm and cool patches | 690 m blocks of old patterns | the blocks are sewn of smaller ones | cloth, thread and stitches | nothing |
| 10 | **Flower of flowers** | one bloom, from gold over red to blue | flowers as wide as the petal | the same flower, 14 m and 1.1 m wide | the same again, 8 cm wide | nothing |

![Butterfly](../reference/research/2027-01-01-ship-looks/butterfly.png)
![Lagoon](../reference/research/2027-01-01-ship-looks/lagoon.png)
![Mother of pearl](../reference/research/2027-01-01-ship-looks/pearl.png)
![Night meadow](../reference/research/2027-01-01-ship-looks/meadow.png)
![Mended with gold](../reference/research/2027-01-01-ship-looks/mended.png)
![Feathers](../reference/research/2027-01-01-ship-looks/feathers.png)
![Star map](../reference/research/2027-01-01-ship-looks/starmap.png)
![The year](../reference/research/2027-01-01-ship-looks/seasons.png)
![Quilt](../reference/research/2027-01-01-ship-looks/quilt.png)
![Flower of flowers](../reference/research/2027-01-01-ship-looks/flowers.png)

Two seeds became one (water and coral are the lagoon) and one is new. **Flower of flowers** fits the ship by its own number: the open flower is
31.4 km wide and has 13 petals in a crown; a thirteenth of that is 2.4 km, nearly a petal's width, and five more steps of 13 end at 6.5 mm.

## How a look is made

**One painter, and a look is a list.** `data/patterns/<name>.ron` holds 2 to 12 layers. Each layer names one of the painter's kinds (wash,
veins, scales, cells, light net, bands, barbs, flowers, stems, points, stars, patches, weave, eye, rim, grain), its size in metres, its
colors and what it is: matte, clear-coated, pearl, metal or glowing. All ten drawings come out of one painter that knows no look by name, so
the form is enough for ten looks, and an eleventh needs no code. A file is 1 to 5 KB of text, read again when it is saved.

- **Every distance is one rule.** A layer fades into its own average before a dot of the screen is as large as its pieces. So nothing
  shimmers, and a dot pays only for the three to six layers one could see there.
- **Near by, whole metres are counted for themselves.** A petal is 14 km long, and the graphics card's numbers step by 1 mm there, too coarse
  for a hand's breadth. So every triangle of a petal brings its whole metres as integers, and the shader divides those by a layer's size as
  integers too; only what is left over is a fraction.
- **In the code:** the file's form and its checks are `crates/humanity-core/src/patterns.rs`, its numbers for the graphics card
  `src/engine/ship_paint.rs`, the painter `assets/shaders/ship_paint.wgsl`, which stands in front of the petals' shader and the hull's. Four
  kinds are there as of 2027-01-01, those of the lagoon: wash, cells, light net, points. Settings > Graphics > "The ship's paint" lists the bare
  metal and every file of the folder; a rig's `{"ship_paint":"lagoon"}` puts one on, and `"auto"` gives it back to the Settings.
- **Layers know each other** (2027-01-01, after the lagoon's first flight in the game, where it looked like camouflage cloth from 30 metres to one
  petal). Round pieces (`round`) end where they end and have a dark crack beside them; all of a layer's pieces together can be a ground
  (`makes: 1` to `4`), and another layer lies only on it or only beside it (`only_on: 1`, `only_on: -1`): coral in its beds, the small animals on
  the coral, crumbs of shell on the sand. And each net of light is bent by the waves of the next larger one (`bent`) and gathers where that one is
  bright (`differs`), so that no two places of the water are alike. Both cost next to nothing, for the painter has those numbers in hand.
- **On the petals** only the film is painted: the ribs, the hem and the keel stay black carbon, so a painted petal keeps its veins.
- **On the drums and the armor** the paint covers the plates only. Under it lies the bare steel as it is, so each weld and joint is seen through
  the paint, and windows, pipes, lamps and warning stripes stay bare.
- **It wears:** the 39 petals, the 39 petals of armor and the drums. Still rings, posts, the disc's back, hinges and lamps stay bare.
- **What must be read stays calm:** round each number, lamp, hatch and door mark the paint goes down to one tone, at least 4.5 to 1 against the
  sign (WCAG 2.2, 1.4.3). The warning stripes stay as they are.
- **No even bright stripes.** Thin bright lines at even distances can harm people who look at them (the streets have a test that counts them).
  Lines in a look are bent, of different widths, or soft; each look is checked for it at the four distances before it ships.
- **Nothing flashes.** What moves takes seconds near by and minutes from afar. Glow is steady, as with the glowing paint of the streets, never a pulse.
- **Levels:** the setting "The ship's outside" (Simplified, Detailed, Full) says how fine the layers go. Goal at Full: not over 1.5 ms of
  graphics time a frame on top of the bare ship, with a petal filling the screen.
- **What it costs, measured in the game on 2027-01-02** (RTX 4070, 2560 by 1440, Full, the painter as it was that night): the whole ship by day 1.5 ms
  for the petals against 1.2 bare, by night 1.5 against 0.5; a few petals with their numbers 4.3 against 2.1; one petal filling the picture, from 300
  metres down to a hand's breadth, 6 to 8.5 against about 1.7. So near by it was four to five times over the goal. The card changes its clock by up
  to three times between two places, so such numbers are compared with a pass beside them that stays the same (`gpu.ship_outside`).
- **What makes it cheap since then:** petals are painted nearest first, so one behind another costs nothing; a cell layer works out the points round
  a place once, in rows of four, and its borders only where it has a piece to draw; the nets of light are worked out three waves at a time, and one
  far larger than the picture is left out; drops look at four squares instead of nine. On GitHub's software driver, which knows only how much is
  worked out, a picture in the middle of a coral bed takes about half as long (`names="every_look"` prints the time of each picture). **Not yet
  measured on a real card.**
- **The solar cells behind the ink** count only by their share. Strip by strip they drew even bands over a painted petal near its foot.

### One form for the ship and for clothes

Agreed with People and clothes on 2027-01-01: a pattern is one kind of file, `data/patterns/<name>.ron`, whoever wears it. So a look of the ship can
be worn as a coat, and a coat's stripes can go on the ship, and a pattern that somebody makes at home fits both.

- `suits: [Ship, Cloth]` says in whose list it stands; left out, in both. Settings > Graphics lists those for a ship.
- `palette`: up to 6 colors that a wearer may change. In a layer "1" is the first of them. Whoever draws a pattern dyes it first (`Pattern::dyed`).
- `over: Cloth`: metres round the body from the middle of the front, and height, on the garment as it was made, with one joint at the middle of the
  back. The ship lays such a layer over each petal; cloth lays the ship's `Petal` and `Flower` over itself. So no file needs to know who wears it.
- A garment keeps and sends only which pattern it wears, its scale, turn, number for the dice and colors. Each computer draws the pattern itself.
- The ship's painter works on the graphics card for every dot and every frame, because one sees a petal from 20 km and from a hand's breadth. Cloth
  is painted once by the processor into a picture and stands still: no glow, no moving light. So each kind is written twice where both use it, and
  a test compares the two at some hundred points. A kind is added to the list together with what draws it.

## What it would be on a real ship

Ink a thousandth of a millimetre thick on all petals (712 km², one side) weighs about 850 tonnes, 1% of the petals. Paint of 0.06 mm on armor
and drums (157 km²) weighs about 13,000 tonnes. On the petals the color is clear, so they still shine with the star behind them. The drums send the
ship's heat into space through their skin, so gold there is gold pigment under a clear coat, not bare metal. How much power the color takes from the
solar cells on the inner part of each petal is not worked out.

## With respect

- **Star map:** the stars are facts, from the HYG catalog (CC BY-SA 4.0, already in the credits). Figures of any people's sky come only where the
  license allows it and the people say yes ([finding of 2026-12-08](../reference/findings/2026-12-08-sky-cultures.md)).
- **Quilt:** only patterns that belong to everybody (basket weave, checks, diamonds, log cabin, running stitch, stripes, twill, zigzag), drawn by
  us, as Guides and laws found on 2027-01-01. Shape, colors and layout together can still make a free shape somebody's own, so a patch never
  shows: stepped or saw-edged diamonds in black, red, grey and white; a red check with black or blue lines; narrow strips of bright blocks in
  gold, green and red; fields of dots as pictures; fern spirals; a hooked cross. If a pattern has a people's name, it waits until somebody from
  there makes the patch.
- **Waiting patches** (an idea, not decided): some patches stay plain and say "This patch is waiting for somebody who knows the craft." Such a
  patch needs terms of its own, agreed with its maker, because our CC0 license would give the pattern away for anything forever.
- **Credit lines** name the craft, where we learned of it, and that the drawing is ours: "Log cabin patch: a quilting pattern known in many
  countries. Our own drawing." Never "authentic" or "in honor of" when nobody from there was asked.
- **Mended with gold** says: "Gold-mended cracks, after kintsugi, the Japanese craft of mending pottery with lacquer and gold. Our own drawing."

## The steps, each looked at before the next

1. This page and the drawings. **Done 2027-01-01.**
2. **The lagoon, fully, in the game,** beside the bare ship: the same four distances, same place and hour, and what it costs. It comes first
   because water is what was asked for by name and because it is the hardest: it moves, has depth and goes down to the millimetre. **Looked at in the
   game on 2027-01-02:** right at every distance, by day and by night. Open: what it costs after the painter was made cheaper, and whether the even
   bands near the foot are gone.
3. The other nine, one at a time, each with its four pictures.
4. The choice in the app: one list with the bare ship first, in Settings > Graphics beside "The ship's outside". The vote and the gallery are App and website pages'.
5. People's own looks: the same file, tried out in one's own game, then handed in.
6. A film of each, once the first film of the bare ship is right.

**Pictures for the gallery:** of each look and of the bare ship, four from the game, 2560 by 1440, and the same at 640 by 360 for the list. Until then
the drawings here, 1200 by 600.

**Not decided:** whether the vote dresses the ship for everybody, while each person can still choose another look on their own screen. That is the
proposal. And whether the looks also cover the disc's back, which has its own design (master plan 1.36).

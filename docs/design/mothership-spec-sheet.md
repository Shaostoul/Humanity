# The mothership: spec sheet

Every size of the ship in one place. "In the game" is the newest build, of 28 December 2026; the download is older. "Planned" is decided or drawn up, but not built yet. "Idea" is a study, not decided yet.

The why behind each number is in [the master plan](mothership-master-plan.md) (1.14, 1.18, 1.23 to 1.29, 1.31) and in [the study of the family of motherships](../reference/research/2026-12-23-mothership-family/README.md). This page is written by that study's `spec.js` from its sums: change a sum or a row there and run it again, never this page by hand.

Its parts have sheets of their own: [a ring](ring-spec-sheet.md), [a town](town-spec-sheet.md), [the disc](disc-spec-sheet.md) and [the ship's outside](outside-spec-sheet.md).

**Checked 2026-12-26** for the ship's outside, and 2026-12-24 for the rest: against the ship generator on main (`data/ship/orders/steel_ship.ron`, `gen_rules.ron`, and the tests that pin them), against the generator's ring of 64 blocks (branch `claude/ring-centres`), and against the sums of the study.

## The mothership

A home that travels between the stars: two rings that turn, one still spine through the middle, a disc behind and a mast in front. A lotus of steel guards its open bow, and big leaves of colored film stand cupped round it.

|  | In the game | Planned, with eight towns a ring |
|---|---|---|
| Length, tip to tip | 6.8 km | 6.8 km |
| Across | 4.8 km | 5.1 km, and 31.4 km with its leaves cupped |
| Homes | 32,010, of which 3,003 can be lived in | 32,010 |
| People, if every plot grows food | about 121,000 | about 121,000 |
| Weight | 0.93 billion tonnes | 0.99 billion tonnes, its tanks full |
| Built of | S690QL, a strong structural steel | the same |
| Towns | 16 places for them, eight on each ring; the first has its square, library and town hall | 16, eight on each ring, evenly spaced |
| Travel | not yet | hops of 1 light-year, with about a week's stop between them: five hops to the nearest star |
| Controls | not yet | every system of the ship is wired and shielded, so that nobody outside can take it over; wireless only sparingly |

## What it weighs

| Million tonnes | In the game | Planned |
|---|---|---|
| The two rings | 892 | 890 |
| The spine | 14 | 18 |
| The disc | 27 | 30 |
| The lotus of armor, with its still ring | stands, not weighed yet | 28 |
| The big leaves, with their still ring | stands, not weighed yet | 12 |
| Water and liquid air in the disc's tanks | none yet | 12 |
| **All of it** | **933** | **991** |

## Its ring

Two of them, turning opposite ways, 80 m apart.

|  | In the game | Planned |
|---|---|---|
| Across, floor to floor | 4,645 m | 4,645 m |
| Across, over the hull | 4,685 m | 4,685 m |
| Along the ship | 2,670 m | 2,670 m |
| Blocks around it | 64 | 64 |
| One turn | 97 seconds | 97 seconds |
| Weight you feel on the floor | the same as on Earth | the same |
| Speed of the floor | about 151 m a second (540 km an hour) | about 151 m a second |
| Walking with the spin | makes you 1.9% heavier | the same |
| Hull | 745 mm of steel | 745 mm of steel |
| Homes | 16,005 | 16,005 |
| Plot for one person | 34 x 55 m | the same, with a 55 x 55 m hangar below that it shares with the home across the street |
| Power | every home draws on the ship's reactors | 33 helium reactors of 302 MW on each ring; 28 of them give the whole ring an ordinary day between the stars, gardens, lawns and streets |

## Ring sizes

All of them give full Earth weight at the floor. Each ring has a twin turning the other way.

| Blocks around | Across, over the hull | One turn | Walking with the spin adds | Hull | Used by |
|---|---|---|---|---|---|
| 8 | 621 m | 34 s | 5.2% | 72 mm | the factory ship |
| 16 | 1,201 m | 48 s | 3.7% | 125 mm | nothing yet |
| 24 | 1,782 m | 59 s | 3.0% | 188 mm | the growing ship, the nested ship |
| 40 | 2,943 m | 76 s | 2.3% | 349 mm | the port, the growing ship, the nested ship |
| 64 | 4,685 m | 97 s | 1.9% | 745 mm | our ship, the growing ship, the nested ship |

## The disc

It stands still behind the rings. It carries the docks, the yard, the main engines and the jump, and it can leave the rings and jump alone. In the game its docks, tanks, engines and yard stand as plain shapes, and nobody can go there yet.

|  | Planned | Idea: a stronger disc |
|---|---|---|
| Across | 4.75 km | the same |
| Deep | 60 m | 620 m in the middle, then 260, then 80 at the rim |
| Weight | 30 million tonnes, and 12 in its tanks | 113 million tonnes |
| Berths for ships 400 m long | 16, outside on 8 piers of 530 m | 16, inside |
| Cranes | 16, each reaching 75 m | not drawn |
| Repair bay | 480 x 110 m and 100 m high, with air | not drawn |
| Reactors | 3 | 8 |
| Main engines | 8 banks of electric engines, 110 m across | 8 banks |
| Water | 8 tanks, 130 m across: 8.9 million tonnes | a skin of it 7 m thick |
| Air | 8 tanks, 100 m across: enough to fill one ring again | not drawn |
| Yard | 64 folding arms at the rim, which build the next ring | not drawn |
| People | a crew, in homes without weight | up to 1,357, in two small rings with full weight |
| One jump of 1 light-year | about 350 million kWh for the whole ship | about 370 million for the whole ship, 40 million for the disc alone |

## The spine and the mast

Both stand still. Both are in the game.

|  | Size |
|---|---|
| Spine | 300 m across, through both rings; its wall is 350 mm of steel in the game and 460 mm in the plan |
| Mast | 785 m long and 40 m across, ahead of the open bow |
| Mirror | 600 x 849 m at 45 degrees, with a hole for the mast. It is there to send sunlight down the middle of the ship; in the game it sends none yet. Planned: 600 x 1,325 m, for past the open petals of the armor the light comes in from 36 degrees ahead of square |
| Observatory | a glass ball 50 m across on the tip; planned for 300 people at once, 500 at an event |

## Its outside

The look, chosen on 2026-12-26. It stands in the newest build: the petals, the armor, the still rings and the bare steel. It makes no power and shields nothing yet. All of it is on [its own sheet](outside-spec-sheet.md).

|  | What it is |
|---|---|
| The lotus of armor | 39 petals of steel round the open bow, open in peace, that shut in 45 minutes |
| The big leaves | 39 leaves of colored solar film before the disc. Every day they stand cupped round the rings, hide 73% of them from the side and give 18 GW near a star like the Sun |
| The still rings | three of the same kind: at the bow, between the two rings, and before the disc. They hold what turns with magnets, without spokes or cables |
| The dark side | glows along its edges and veins, with stripes and large numbers |

## Ideas for our ship

From the study. Not decided yet.

|  | What it is |
|---|---|
| Two spiral roads | one up and one down, from a ring's end to the still middle: 12 miles and 2.4 times round, in a car that gives you your full weight all the way |

## The other motherships (ideas)

Made from the same rings as ours.

|  | Growing ship | Port | Factory ship | Nested ship |
|---|---|---|---|---|
| For | a yard that never stops | loading, trading, repairs | turning an asteroid into ring parts | rings within rings |
| Rings | 2 of 24, 2 of 40, 2 of 64 blocks | 2 of 40, short | 2 of 8 | 2 of 64, 4 of 40, 4 of 24 |
| Long | 6.5 km | 3.3 km | 3.0 km | 6.9 km |
| Across | 5.1 km | 2.9 km | 4.3 km with its wings | 8.5 km with its cooling ring |
| Homes | 21,048 | 7,220 | 360 | 64,002 |
| People, if every plot grows food | 79,000 | 27,000 | 1,400 | 241,000 |
| Its rings weigh | 518 million t | 136 million t | 5 million t | 1,432 million t |

Nothing like this has ever been built. The steel, the reactors and the magnets are real or designed today. The jump is made up for the story.

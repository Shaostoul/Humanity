# Joined homes: people who want to live together (plan, 2026-12-25)

<!-- planned files: data/homes/joined.ron crates/humanity-ship/src/joined.rs src/relay/handlers/joined_homes.rs -->

The operator, 2026-12-24: "We also need to consider people will want to live together, so we need to consider joining
homes together. Like the living space, garage, etc. That way they're always together. Unless they want to live in
separate small homes."

Nothing of this is built. It carries on from [home-grid.md](home-grid.md) sections 9 (claiming a home claims its lift) and
13.4 (families). The drawings, to scale, are made by
[make.js](../reference/research/2026-12-25-joined-home/make.js) (`node make.js` writes them beside itself): three layouts
of a home for ten people, and what is below.

## 1. In short

1. **Joining only adds.** Every home keeps its house, its greenhouses, its garden, its lift and its lines. What is shared
   is built between them.
2. **The shared room stands where two homes back to back already face each other.** Their front doors look at each other
   across a gap of 13 m. A room as wide as that gap touches both houses.
3. **It grows with the number of people**: 13 m wide, and 6 m and one more a person deep. Two people: 13 x 8 m. Ten: 13 x 16.
4. **Further homes join by a glass street**, a warm, planted walk 2.4 m wide along the backs of the gardens.
5. **Whoever wants the shortest ways sleeps in the middle**, in a bedroom beside the kitchen, and their own house stands
   ready. How many bedrooms that is, is one number.
6. **Leaving is shutting a door.** A person who moves out has their whole home still, and takes what is theirs.

## 2. Why the gap is there

Plots stand in pairs back to back, and a home in an odd row is the same home turned half round. So along the line where
their gardens meet, seen from one end of a plot (metres round the ring):

| Round the ring | The even row's side | The odd row's side |
|---|---|---|
| 0 to 13 | garden | warm greenhouse, the lift at its corner |
| 13 to 21 | garden | **the house**, its front door at 21 |
| **21 to 34** | **garden** | **garden** |
| 34 to 42 | **the house**, its front door at 34 | garden |
| 42 to 55 | warm greenhouse, the lift at its corner | garden |

Checked against `data/homes/homestead.ron` (the front wall at 34 m, its door) and
`crates/humanity-ship/src/half_turn.rs`, 2026-12-25. The other four designs keep the lift, the trunk and the garden where
the first has them, but their house may stand elsewhere (home-grid.md 13.3): the first joined home uses the first design,
and the rule for the others is rung 5.

## 3. The rule, for two, four or ten

| People | Plots | The shared room | Beside it | Joined by |
|---|---|---|---|---|
| 2 | one pair | 13 x 8 m: a kitchen along one wall, a table for eight, a sofa | nothing | the two front doors |
| 3 and 4 | two pairs | 13 x 10 m | a kitchen of its own | the glass street to the second pair |
| 5 to 10 | up to five pairs | 13 x 11 to 13 x 16 m | kitchen, quiet room, hall, bath with a hoist, laundry, guest room | the glass street |

- **Where a room goes is a list, not code** (`data/homes/joined.ron`): each side room with its width, from how many people it
  is built, and on which side of the shared room it stands, nearest first. A side room is 6.6 m deep behind a passage of
  2.4 m. A server's owner or a modder adds a music room with one line.
- **A block has four pairs.** Past the fourth runs a cross path, which is everybody's and stays open. So a joined home of ten
  has two of its plots across that path. In layouts 2 and 3 nobody has to cross it: those two plots are garden, with
  their two houses to spare.
- **Two homes across a street**, or side by side, cannot share a room by this rule: a street lies between them, or 47 m of
  garden. Side by side they can have the glass street alone.

## 4. Three layouts for ten

The same middle in all three; what differs is who sleeps where.

| | 1: ten small houses on a glass street | 2: four bedrooms in the middle, six houses beside them | 3: one house round two courts |
|---|---|---|---|
| Sleep in the middle | 2, in the houses that touch the shared room | 6: four bedrooms and those two houses | 10: eight bedrooms and those two houses |
| From bed to table | 12 to 143 m, 79 on average | 12 to 75 m, 41 on average | 12 to 51 m, 33 on average |
| Built new | the middle, 210 m of glass street | the middle, 4 bedrooms, a court, 90 m of glass street | the middle, 8 bedrooms, 2 courts |
| Taken from the two gardens in the middle | 210 and 289 m2 of 1,156 each | 392 and 289 m2 | 392 and 471 m2 |
| Privacy | the most | each chooses | the least |
| Leaving | shut a door | shut a door, or move back into one's own house | move back into one's own house |
| Houses to spare | none | four | eight |

The ways are measured along the passages in the drawings (`walkFromHouse`, `walkFromSuite`). The courts, 18 x 9 m each, stay
garden and are not counted as taken; the glass street takes about 65 m2 of each garden it runs along, and a corner of 2.4
x 2.4 m of one greenhouse a plot. No glass is lost otherwise, and one person's food grows under glass (home-grid.md section
2: 145 to 181 m2 of the 361).

**Recommended: layout 2.** The three are one design with 0, 4 or 8 bedrooms in the middle, so a home begun as layout 2 can
become either of the others later: a bedroom more or less is a change of that number.

**Which ten plots.** The pair of rows across the street from the first town hall and its square, from Main Street on:
home number 1 is the one nearest the square. The drawings put the middle on the second plot from Main Street in layouts 2 and
3, and on the third in layout 1, where the ways are shortest.

**It has been done before.** The Green House Project builds elder homes as "small intentional communities of 10 to 12 elders",
each with a private room and bathroom round a living room, a kitchen and an open dining area
([Wikipedia](https://en.wikipedia.org/wiki/Green_House_Project), read 2026-12-25).

## 5. Easy for somebody who can't walk well

England's standard for wheelchair users' homes, [Approved Document M volume 1](https://assets.publishing.service.gov.uk/government/uploads/system/uploads/attachment_data/file/540330/BR_PDF_AD_M1_2015_with_2016_amendments_V3.pdf)
(2015 edition with 2016 amendments), category M4(3), read 2026-12-25, beside the plan:

| | The standard | The plan |
|---|---|---|
| A hall's clear width | 1,050 mm; 1,200 where a door is not met head on (3.24) | 2.1 m, and 2.4 m on the glass street, so two wheelchairs pass |
| A door's clear opening | 850 mm (3.24) | 1.0 m, sliding, opening by itself |
| A bedroom | 13.5 m2 and 3 m wide for the main double, 1 m clear on both sides of the bed (3.35) | 17.6 m2, 4.5 m wide, without its bath |
| Its ceiling | carries a hoist with 200 kg (3.35) | a rail from over the bed into the bath |
| In front of kitchen units | 1.5 m (3.32) | 2 m, and half the counters 70 to 80 cm high with room for knees |
| Kitchen, table and sofa together | 37 m2 for eight, the table's last row (3.31) | 284 m2 for ten and their guests |
| A place to charge and change wheelchairs | 1.1 x 1.7 m for two (3.25) | the hall, 3.5 x 6.6 m |

- **No step from bed to table, garden and lift.** The plots are flat plates, each turned about 1.4 degrees against the next as
  the ring goes round: a slope of 1 in 42, where the US standard counts anything up to 1 in 20 as level walking ([ADA 2010,
  section 403.3](https://www.access-board.gov/ada/)).
- **A seat every 25 m** along the glass street and the garden paths, and a rail at hand height on one side.
- **Beds in the garden 70 cm high** in the courts, to work at from a chair.
- **Two ways out of every bedroom**: the hall, and a door of its own to the garden.
- **The lift is the one every home has**: a wheelchair turns inside it (home-grid.md section 4). Every lift of the joined home
  answers to everybody in it.

## 6. The lines

A home's water, power and drains are sized for one person (home-grid.md section 5), and a kitchen for ten is not one person's.
So the trunks are joined: **a duct under the floor of the glass street, or under the garden path where there is none, ties
the ten trunks together.** Each still carries its own person's share, and when one is shut for repair the others carry it.
Wired and shielded, like every line of the ship.

## 7. Below

- **One long garage**: the strip under the backs is 19 m wide and 13 m tall, and the pods stand in it by turns, one at each side. The
  spaces between them are 12.4 m and 21 m long, by turns. Joined, they are a workshop of 21 x 19 m right under the shared room,
  parking for eight cars between each two pods, and room for something big.
- **Every pod stays its home's own**, with its machines, stores and shelter, one door from its lift.
- **The hangars stay as they are**, shared with the neighbours across the street.
- The lane along the axis under the cross path stays open: past it the garage goes on as a second room.

## 8. Joining and leaving

- **Joining is agreed by each**: everyone whose home it is signs it with their own key, and the server keeps the list of the
  homes that are one. Nobody else is told who lives there: on the map the plots are taken, no more.
- **A room in the middle belongs to whoever sleeps in it** for as long as they do. It is asked for and given up the same way.
- **What each brought stays theirs**, wherever in the home it stands; the game already knows whose a thing is. What was made or
  got together belongs to the home.
- **Leaving needs nobody's leave.** The door to the glass street is shut, and the plot is a home by itself. What is theirs in the
  shared rooms goes into their house, and what does not fit into their pod.
- **The two plots in the middle** carry the shared rooms. If the person of one of them leaves, they trade plots with another of the
  ten first; every plot has the same house, glass and lift, and moving house takes everything along
  (`crates/humanity-ship/src/house_move.rs`).
- **The last one or two**: when fewer than two are left, the shared rooms are taken down and the gardens are whole again.
- **A home of somebody who stays away** is kept or freed by the server's rule for every home. The plots of a joined home are the
  last to be given to a stranger.

## 9. The rungs

1. **A home for two**: the shared room between two homes back to back, from `data/homes/joined.ron`, walked into in the game. One
   working before many.
2. **The middle for ten and the glass street**, with the side rooms, and the drawing on the Home page.
3. **Bedrooms in the middle** and their courts: the number.
4. **Joining and leaving**, signed, on the server and in the app.
5. **The other designs**, and side by side.
6. **The garage below**, and the trunks tied together.

**What it costs to draw** is measured at rung 1. The middle for ten is one building of about 500 m2 with seven rooms, drawn as a home's
house is, and it stands where ten homes stand; far off it is part of the plots' pictures. The glass street is drawn as a
greenhouse's glass is.

## 10. Open question

**Which layout is the first?** *Recommended: 2*, four bedrooms in the middle and six houses beside them.

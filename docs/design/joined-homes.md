# Joined homes: people who want to live together (plan, 2026-12-25)

Code: `data/homes/joined.ron` (the rooms that can be shared), `crates/humanity-ship/src/joined.rs` (a home's half of one),
`src/engine/shared_room.rs` (building it and taking it down); for sharing a house, section 10, rung 1.

<!-- planned files: src/relay/handlers/joined_homes.rs -->

The operator, 2026-12-24: "We also need to consider people will want to live together, so we need to consider joining
homes together. Like the living space, garage, etc. That way they're always together. Unless they want to live in
separate small homes."

Rungs 1 and 2 of section 10 are written, and nothing past them. It carries on from [home-grid.md](home-grid.md) sections 9 (claiming a home claims its lift) and
13.4 (families). The drawings, to scale, are made by
[make.js](../reference/research/2026-12-25-joined-home/make.js) (`node make.js` writes them beside itself): three layouts
of a home for ten people, and what is below.

## 1. In short

1. **Joining only adds.** Every home keeps its house, its greenhouses, its garden, its lift and its lines. What is shared
   is built between them.
2. **The shared room stands where two homes back to back already face each other.** Their front doors look at each other
   across a gap of 13 m. A room as wide as that gap touches both houses.
3. **It grows with the number of people**: 13 m wide, and as deep as the two houses' fronts are wide together, 10 m. From the
   fifth person on it is 6 m and one more a person deep. Two people: 13 x 10 m. Ten: 13 x 16.
4. **Further homes join by a glass street**, a warm, planted walk 2.4 m wide along the backs of the gardens.
5. **Whoever wants the shortest ways sleeps in the middle**, in a bedroom beside the kitchen, and their own house stands
   ready. How many bedrooms that is, and which of them are for two, is a list.
6. **Two people can share a bedroom or a house** and each keeps their own plot, home and things (section 5).
7. **Leaving is shutting a door.** A person who moves out has their whole home still, and takes what is theirs.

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
and the rule for the others is rung 6.

## 3. The rule, for two, four or ten

| People | Plots | The shared room | Beside it | Joined by |
|---|---|---|---|---|
| 2 | one pair | 13 x 10 m: a kitchen along one wall, a table for eight, two sofas and books | nothing | the two front doors |
| 3 and 4 | two pairs | 13 x 10 m | a kitchen of its own | the glass street to the second pair |
| 5 to 10 | up to five pairs | 13 x 11 to 13 x 16 m | kitchen, quiet room, hall, bath with a hoist, laundry, guest room | the glass street |

- **Why 10 m for two, when 8 m would hold them.** Each house's front is 5 m wide, with a window at both ends of its door. A room 8 m deep
  would end in the middle of both houses' windows.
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

**With couples it holds more**: the four bedrooms of layout 2 are for one each. The same 18 m beside the court are three
bedrooms for two (section 5): eight sleep in the middle and two in houses on the glass street, and the way from bed to table
is 12 to 52 m, 33 on average, as short as in layout 3 without its second court. Each of the two houses that touch the
shared room may be shared too. So layout 2 has room for six to ten people in the middle, by who shares with whom.

**Which ten plots.** They need not be five pairs in a row. Layouts 2 and 3 need three pairs back to back in one block, with
no cross path between them; the other four plots may stand beside those or straight across the street, each whole, with its
house, its lift and its garden. Layout 1 needs all five in a row. The drawings show five in a row.

**It has been done before.** The Green House Project builds elder homes as "small intentional communities of 10 to 12 elders",
each with a private room and bathroom round a living room, a kitchen and an open dining area
([Wikipedia](https://en.wikipedia.org/wiki/Green_House_Project), read 2026-12-25).

## 5. Two people, one bedroom

In a home of ten several will want to share a bed, and two people alone may want to live in one house. Nobody is asked
what they are to each other: a couple, sisters, a parent and a child, somebody and the person who helps them.

**A bedroom comes in two sizes**, a row each in `data/homes/joined.ron` (planned):

| | For one | For two |
|---|---|---|
| Wide and deep, with its bath | 4.5 x 6.5 m | 6 x 6.5 m |
| Without the bath | 17.6 m2 | 23.4 m2; England's standard for a new home asks 11.5 m2 of a double bedroom ([space standard](https://assets.publishing.service.gov.uk/media/6123c60e8fa8f53dd1f9b04d/160519_Nationally_Described_Space_Standard.pdf)), and 13.5 m2 of a wheelchair user's |
| The bed | 1.2 m wide | the homes' own, 1.73 m wide, or two single ones of 0.9 m with 1 m between them |
| Clear beside it, from the bed to the wall | 1.5 m on both sides, so a wheelchair turns at either | 2 m on both sides; beside two single beds 1.5 m each |
| Wardrobe and lamp | one, in the corner beside the window, out of the way | one each, so that one can read while the other sleeps |
| The hoist's rail | over the bed, into the bath | over both sides of it |

A court's side is 18 m long: four bedrooms for one, or three for two, or two for two and one for one.

**A house can be shared by two as it is.** Its bed is 1.73 m wide already. But its 40 m2 are a home for one: the same
standard asks 50 m2 of a home with one bedroom for two people. So two who share a house have two answers, and may take both:

- **Their two houses are one home.** They sleep in one and the other is the study, the workshop, the guests' house or the
  quiet place when somebody snores. Back to back they are one door apart, by the shared room for two (section 3).
- **The house grows by 3 m** into its own garden, from 40 to 55 m2, a bedroom with a door. It is a choice of the house's
  own on the Home page, and going back gives the garden back.

**How two share, and what stays each one's own:**

- **Each still has a home of their own.** Sharing is a second thing beside it: "I live with", and no plot, house, lift or
  line changes hands. The home of the one who sleeps elsewhere stays theirs, tended as when they are out, and is on the map
  as taken. The month after which a server may free a home counts from when a person last came to the server, not from
  when they last slept at home.
- **Both say yes, each with their own key**: the permit that household members give each other today, with "may live here"
  beside "may build here". The server keeps no more than it does for that one, and nobody else is told. The one gives it, the
  other chooses to wake there.
- **You wake where you live**: after a rest or a death in the shared house, or at your own, as you choose it there.
- **A thing is whose it was.** What either brings stays theirs, wherever it stands; what the two make in the shared home
  belongs to whoever made it, and giving is one press.
- **Ending it takes one of them, and one press**, with nothing to explain. Whoever slept there wakes at their own home
  again, and what they built goes home with them by itself, into their own storage. Nobody can keep what is somebody
  else's, and nobody is ever without a home.

It works between any two homes of the ship, not only in a joined one, so it is the first rung.

## 6. Easy for somebody who can't walk well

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

## 7. The lines

A home's water, power and drains are sized for one person (home-grid.md section 5), and a kitchen for ten is not one person's.
So the trunks are joined: **a duct under the floor of the glass street, or under the garden path where there is none, ties
the ten trunks together.** Each still carries its own person's share, and when one is shut for repair the others carry it.
Wired and shielded, like every line of the ship.

## 8. Below

- **One long garage**: the strip under the backs is 19 m wide and 13 m tall, and the pods stand in it by turns, one at each side. The
  spaces between them are 12.4 m and 21 m long, by turns. Joined, they are a workshop of 21 x 19 m right under the shared room,
  parking for eight cars between each two pods, and room for something big.
- **Every pod stays its home's own**, with its machines, stores and shelter, one door from its lift.
- **The hangars stay as they are**, shared with the neighbours across the street.
- The lane along the axis under the cross path stays open: past it the garage goes on as a second room.

## 9. Joining and leaving

- **Joining is agreed by each**: everyone whose home it is signs it with their own key, and the server keeps the list of the
  homes that are one. Nobody else is told who lives there: on the map the plots are taken, no more.
- **A room in the middle belongs to whoever sleeps in it**, one or two, for as long as they do. It is asked for and given up the same way.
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

## 10. The rungs

1. **Two people share a house** (section 5; written 2026-12-25, not yet played): the permit's "may live here", waking there, and
   each one's things going home when it ends. Nothing to build, and it works for everybody. Proof: two players share a house, one
   ends it, and both have their own home and every thing they had. How it works:
   - **The permit** is the household permit with `live` as what it allows (`PermitMay::Live`; it allows what `build` and `come_in` do
     as well). The card's third choice, "Live here with me", asks first; "Take back" is what ends it. Ada gives it to Bo, who may use it or
     not, so both have said yes. The server keeps nothing of it.
   - **Waking there** (`src/engine/wake.rs`): Bo's row of "Homes you may walk into" has "Wake up here". From then on that home is his
     usual place: after a death, and when he comes into the world. The game's join names the plot and brings the permit; the server
     judges it as it does any, stands him there and tells him so in the welcome (`lives_in`), so the door is open from the first frame
     (`src/relay/handlers/home_shared.rs`). When it no longer works, or he was shown out, he wakes at his own home.
   - **Where they stand** is inside the front door, not at a pod: whoever is not the owner sees no machines in a home until rung 3 of
     who-may-come-in.md.
   - **Things go home** (`game_things_home`): what Bo built at Ada's comes down, and what it was made of goes into the storage of his own
     home. The game asks for it by itself once the permit ran out or was taken back and Ada gave no other that lets him build; "Take my things
     home" on the row asks at once. It works with a permit that has ended, for nobody can keep what is somebody else's. What he put
     down as a guest with a permit to build only is Ada's to keep or take down, as before.
   - **When Ada moves house** her game gives Bo the same permit for the new address, and he wakes there.
   - **Known limits.** An account that is erased, or a plot an admin frees, takes down everything on that plot, a housemate's
     things too. If the connection is lost between the server's answer and the game's "I have them", the pieces stand on Bo's own plot
     at his next arrival although he has their materials already.
2. **A home for two** (written 2026-12-25; first seen in the game that day, with its far half near black): the shared room between two homes back to back, from
   `data/homes/joined.ron`, walked into in the game. One working before many. How it works:
   - **Each home carries its half** on its own ground: two walls, half a roof up to the line between the plots, its lamps, and no fence on
     the line. One half turned half round is the other, as the two homes are. So the person's own home is saved with its half like
     any wall of theirs, and the home behind is drawn with the same half, read out of the person's home. Nothing else says that two
     homes are joined.
   - **The Home page builds it and takes it down** ("How your house looks", the last part). It is not built while something of the person's
     stands there, and not taken down while one of its cupboards holds anything; the page names what is in the way. What they put into the
     room themselves stays where it stands.
   - **The furniture is the whole room's**, on both sides of the line, in the rows of whoever built it: a table for eight, a counter
     and a stove, two sofas, a low table, a rug and books. A modder moves a chair in the file.
   - **Its light is one room's**: one box for the bounced light over both halves, with both halves' windows, and none of the home
     behind's in it (`room_boxes`, `room_openings` in `src/engine/room_gi.rs`; `src/engine/neighbour_rooms.rs`). As two rooms, one a home,
     the player's half ended in a wall at the line and nothing past it took any light from this side. The lamps over the far half have their
     panels, as every lamp of an open home you are in does (`src/engine/frame_build_gizmos.rs`). Not seen in the game since.
   - **One floor, one ceiling, one cornice.** The home behind draws its half in the same materials and with as fine a trim as your own
     home does (`crates/humanity-ship/src/neighbours.rs`). Until 2026-12-25 a neighbour's floors and ceilings were plain colour and its
     trim coarse, which showed as a line over the room's floor and ceiling. Not seen in the game since.
   - **The roof does not match yet.** The home behind wears the half gable of its plot's finish. Your own home wears its design's
     plain slab until its person picks a roof, and so does its half of the room: from outside one half is a slope and the other flat.
   - **The home behind** is its kind's first house while the room stands, whatever the ship dealt it, for that is the house the
     room fits. A garden with a tree or a bed where the room stands gives way to the kind's usual one.
   - **Both homes are open to the person**, with no permit: they walk out of their own door, over the line and in at the other.
   - **Some homes have a cell the ring shares behind them** (a park, a commons, a public stair) and no other home. The page says so; theirs is the glass street of rung 3.
   - **In a game of one's own only.** On a server the home behind is somebody's, who has to agree first: rung 5. The page says so.
   - **In the first house only**, on both plots: rung 6. The page says which house that is.
3. **The middle for ten and the glass street**, with the side rooms, and the drawing on the Home page.
4. **Bedrooms in the middle** and their courts, for one and for two: the list. And the house that grows by a room.
5. **Joining and leaving**, signed, on the server and in the app.
6. **The other designs**, and side by side.
7. **The garage below**, and the trunks tied together.

**What it costs to draw**: at rung 2, from inside the room 20.2 ms on the graphics card for the whole scene at 2560 x 1387 on an RTX 4070 with
everything at its best, and 23.9 ms from the garden in front of it (2026-12-25). The middle for ten is one building of about 500 m2 with seven rooms, drawn as a home's
house is, and it stands where ten homes stand; far off it is part of the plots' pictures. The glass street is drawn as a
greenhouse's glass is.

## 11. Open question

**Which layout is the first?** *Recommended: 2*, its four bedrooms for one in the middle, or three for two in the same place.
The orchestrator, 2026-12-25: go on with layout 2, with rooms for two; the operator has the drawings and can change it later.

# How craft land on the ship and leave it: a normal day, a war and the worst day (2026-12-26)

**Decided 2026-12-27: every home keeps its ship in its own garage, right under the house, and the floor doors stand at the town's edge.** The operator chose "Keep the garages" and
wrote: "I feel like every home resident probably wants their ship at their home..." The same day they asked for a lot of extra landing space for guests:
how much is proposed below. The rest of this page is still proposed too: the deck, the lifts, the boats and the windows.

Every figure comes out of `landing.js` beside this file (`node landing.js`), for the planned ring of 64 blocks, its hull 152 m a second
fast. J marks a judgement. The plan it belongs to: [master plan 1.12, 1.17, 1.28 and 3.22.16](../../../design/mothership-master-plan.md) and
[home-grid.md 11.8 and 12.10](../../../design/home-grid.md). The still hoop, the armor and the big leaves are as chosen on 2026-12-26.

The operator, 2026-12-26:

> "That way users in homes always have a reliable place to go a fairly predictable distances from their home? That way instead of a bunch of holes, it's mostly just what, a line per town?"

> "We could also have a separate landing area from launching area. That way two players don't accidentally collide while landing/launching."

> "We have to think about everything is going well and oh my god everything is going horribly wrong."

## The answer

**One way all the time: in at the middle of a town, out at its edge.** No pilot ever turns round.

```
 town's edge                        middle of the town                        town's edge
     |     homes with their garages     |        |     homes with their garages     |
 ====[door]==========================[lift][lift]==========================[door]====  hull
        | falls away       <- movers     ^    ^     movers ->                 | falls away
        v                        ________|____|________                       v
                                 landing deck, 20 m under the hull
```

| A town has | Where | Size |
|---|---|---|
| **A landing deck,** in vacuum | hung 20 m under the hull along the town's line, from 140 m in from the ring's end at the gap | 2.3 km long. In the middle 80 m: two landing lanes, then two taxi lanes with 260 spots beside them. On both sides, past a gap of 40 m, 1,040 spots for guests: 404 m wide in all |
| **Lifts,** each one a lock | over the deck, two for each street, one behind the other | 72 |
| **Garages** | under the homes, as decided in 1.12 | 55 x 55 m for two homes |
| **Floor doors,** each one a lock | where each street's hall meets the next town, two for each street | 72 |
| **One large opening** | beside the lifts | for a C-130 |
| **Boats** of 100 seats | under the hull along the line | 78 |

Big ships, visitors and craft without a computer dock at the still hoop between the rings, or at the disc.

**Where the homes' craft stand (decided 2026-12-27: under the homes).** A town has 2,094 homes, 58 to a street.

| | **Garages stay under the homes (decided)** | 64 spots a street in the line |
|---|---|---|
| Room | two or three F-22s a home, and a workshop. Guests: 1,040 spots a town on the deck | one F-22 a home. Guests: 6 spots a street, 210 a town |
| Width of the line | the deck only | 260 m would take the pods, lifts and refuges of 340 homes a town. Built round them it is 436 m, a quarter of the town |
| Two floors in 13 m | not needed | 2.8 m are left for a floor, two movers and the air above them. Very tight |
| The way | a mover brings the craft home and later on to the door: 912 m in all for everybody, 2 minutes | the person goes to the craft: up to 912 m, 11 minutes on foot |
| The refuge (1.16) | stays at the foot of the home's lift | stays, if the line goes round the pods |

Another storey round the whole drum isn't needed. Its floor alone would be 7.8 million t, 1.7% of a ring.

## A normal day

- **262 craft an hour each way in a town's busy hour,** if every home flies once a day. With pumps a lock takes 10 minutes, so that asks 44 lifts and 44 doors.
- **Landing:** 27 m/s lengthwise. On wheels or skids that hold with 0.4 of the weight it stops in 91 m, on a cable in 19 m at 2 g (a carrier's does 2.2, S1).
- **Leaving:** the floor opens and the craft falls, already 152 m/s fast. No catapult: along the ship it would add 3% to that speed.
- **Visitors** dock on the hoop. A carriage can bring their craft to the rim's speed in 52 s at 0.3 g, and along a rail under the hull. One every 10 s (J) is 360 an hour a ring: too few for all the homes.

## War

- **The locks are the bottleneck, not the deck.** The hangars hold air and space does not. In a hurry the air is thrown away, not pumped: then a craft goes out through each door every 117 s, and in through each lift every 136 s (doors 15 s each, J).
- **So nobody should go through a lock between two flights.** Land, take on fuel and ammunition on the deck, roll over its edge. The 260 on the deck can all be gone in one turn of the ring, 97 s.
- **The garages empty in 57 minutes,** not 11 to 16. That throws away 11,000 t of air a town; all eight towns at once, 3.5% of the ring's air. Pumped at that pace a town would need 276 MW.
- **Landing: 24 a minute a town, 384 on the ship.** One every 5 s in each of two lanes, on wheels, off the lane after 120 m. All of a town's craft are home in 87 minutes. Each may stand 11 minutes on the deck before its spot is needed.
- **The two lanes need 40 m each.** On a 40 m deck together, a craft may be only 0.02 s early or late instead of 0.09.
- **A craft on skids** closes its lane until a mover has dragged it aside, about a minute (J).
- **Repair:** small things in the home's own garage; large ones in the disc's repair bay, by carriage to the hoop and by tug down the open middle of the ring. Never by letting go: that asks 6 t of propellant of a tug.
- **Hurt pilots:** about 3 minutes to the town centre, by lift and cab.
- **Walls between the streets' groups** are there already: a fire wall on each side of every hall, and the pods' strip between two halls.

## Guests, and a safe haven

The operator, 2026-12-27:

> "However we still need the extra landing space, quite possibly a lot, just in case for guests. We have to think this thing could go to war and we want to be able to be a safe haven for a lot of people."

**Landing space is the cheap part. Food and air decide how many can stay.**

- **Spots:** four more strips beside every deck, two on each side, each a taxi lane with a row of spots on both sides. That is 1,040 guests' spots a town and 16,640 on the ship, for 0.34% of a ring's weight. There is room for 22 strips a town, so it can grow.
- **A gap of 40 m** between the deck and the strips, with bridges over it, so our own craft can still roll over the deck's edge. A craft drops through with 17 m to spare.
- **Guests' craft stay outside,** under the hull. Nobody's garage is taken, and a craft that burns or carries a bomb has the hull's 745 mm of steel between it and the homes.
- **How fast:** all 16,640 are down in 43 minutes, 67,000 people at four to a craft. Later ones let their people off, leave again and wait beside the ship.
- **Off the deck:** buses with air in them, 19 a town (J), through 24 of its 72 lifts.
- **In a war** four towns take guests and the four between them keep their lanes for our own craft. Opposite towns do the same job, so the ring stays balanced. Guests then have half the lanes and half the spots, 8,320.
- **Most people come in big ships.** 32 of 400 m fit at the still hoop and 16 in the disc: 240,000 people at 5,000 a ship (J), aboard in 3.3 hours by carriages of 100 seats.

| How many guests can stay ([the study](../2026-12-23-how-many-people/README.md) counts everybody aboard) | |
|---|---|
| Room in the hangars, with every home's own ship still there | 980,000 people |
| Food as planned | 550,000 people for 30 days, 175,000 for 120 |
| **Food for half a million guests for a year** | 110,000 t of dry food: 0.01% of the rings' weight, about 9 hangars full |
| Air for half a million guests | 12 times the planned backup scrubbers, 41 MW a ring. Without them the air is bad after about 7 weeks |
| Boats for half a million guests | 2,500 more a ring, 62,500 t. Or their big ships stay docked, with seats for 240,000 |

**Proposed: be ready for half a million guests for a year.** It costs little weight. The scrubbers, the store and the boats have to be planned in, for none of them is there today.

## The worst day

| What fails | What still works | How long |
|---|---|---|
| **Power** | the deck. The doors: air out through a valve, the door lifted by falling weights (2 kWh). Docking by hand. Not the lifts, movers or carriages | 17 to 86 s to empty a lock, by the size of its valve |
| **The ship's computers** | the craft's own needs only a clock and the lamps on the hoop, for a ring turns evenly | a deck comes by every 12 s |
| **The craft's computer or engine** | the hoop, with a net; a tug let go one turn later is there in 5 minutes, 60 km out | minutes |
| **A blocked deck** | the ring's 7 others. The wreck goes over the edge; a door in the runway would only be one more hole to fall into | 12 s to the next |
| **Fire** | a burning craft goes into a lock and its air goes out | under 90 s, except for fuel that burns without air |
| **A ring that slows** | it holds 1.4 TWh, so it cannot stop fast. At half speed, with a quarter of the weight, doors and deck still work; standing still, neither does | 9 days to half speed, 12 to a stop |
| **Everyone must leave a ring** (62,500 people) | the other ring while there is power, then the boats | about 31 minutes with the farthest slow walker. The rule for passenger ships is 30 (S2) |

All boats let go as their line passes the same still lamp, so they fly off together. Let go anywhere, they would be spread round a circle 1,100 km across after an hour. Opposite towns let go alike, or the ring's middle moves: 22 cm for one town's craft.

## The paths outside

- **A craft that comes in rises to the deck from ahead and below:** 122 m lower at 5 s before, 20 m at two, 5 m at one, and it touches with no fall at all.
- **One that is let go falls straight away** and slides back against the turning: 1 m after 1.6 s, 6 m after 3, 25 m after 5. The next town is over it after 29 s, 2.6 km off.
- **Doors at the town's edge are safe from the first street on:** never nearer than 280 m to a craft coming in or one that missed, whatever the moment.
- **Doors 130 m from the deck** would have to start at the third street, 190 m in from the ring's end. On the side ahead of the deck (the way the ring turns) they can still come within 25 m of one that missed. Behind it, 130 m.
- **The other ring is the real danger.** Its craft come the other way, at 304 m/s. Both rings' decks open at the gap, so each one's craft fly in under the other. Two that touch at the same moment can meet; 1.25 s apart they pass at 79 m. In a war 13% of the moments are wrong for letting go, so a computer holds the door for a second.
- **A docked ship** may hang 140 m down from the hoop. Craft pass 10 m below it, because the deck begins that far in.

## The deck is blocked at the last moment

**Do nothing, and you miss.** The craft flies to pass 12 m under the deck. Only in the last 4 s does it push itself up onto it, with 0.31 g. If the lamp turns red before that, hands off: it passes with 4 m between them and falls away.

- **Up to 2.4 s before the touch** pushing away at 0.5 g still takes it under. Later it lands, and the cable stops it 29 m from the edge.
- **After a miss** it brakes at 0.5 g for 31 s and docks at the hoop. That takes 4.8% of its weight in propellant, so nobody starts a landing with less than 6%. Trying the deck again takes 9.3%.

## The hull and the deck

- **Only an opening's width along the ship counts,** and it counts squared, for the hull's hoops run round it. Open 15.6 m along, one takes 4,270 t of extra steel ([town centres' study](../2026-12-23-town-centres/README.md)).

| Openings a ring | Steel | Of a ring |
|---|---|---|
| One row a town, 288 | 1.2 million t | 0.3% |
| **Two lifts and two doors a street, 1,152** | 3.8 | 0.9% |
| One lift and one door a street, 576 | 2.5 | 0.6% |
| One large one a town, for a C-130 | 0.2 | 0.04% |
| The plan until now: 4 to 10 C-130 locks a hall | 3.1 to 7.7 | 0.7 to 1.7% |

- **Two behind each other** round the ring stand on the same hoops, so the second costs an eighth of the first.
- **The deck must hang outside.** The still hoops stand 5 m from every ring's end and cover the hangars' level. A deck inside would also put homes over a crash: its ceiling breaks at a third of what 2 t of propellant do to it, and the hull
  takes 20 times that. Outside, a wreck falls into space. The eight decks weigh 0.5% of a ring, guests' strips included.
- **Fuel stays outside too.** 2,000 fueled craft under a town are the worst fire there could be. They take on fuel on the deck or in the open lock.
- **The still hoop is strong enough:** 50,000 t pull with 5 tonnes-force, and 116 are free on every metre. A ship may be 60 m wide there. The carriage runs on the hoop's outer face, because the ring's magnet plate fills the hangars' level.

## Windows

- **Over the deck, not beside it.** There are 15 m between a craft and the hull. A room 5 m high fits right under the hull, looks down on the landings and out at the craft falling away, and no wing can reach it.
- **A shutter is too slow alone.** One broken pane of 6 m2 takes the air of a room 100 m long in 3 s. So: two panes, each able to hold the air alone, as in the roof; rooms cut into short pieces with doors that shut themselves; and a shutter the air itself presses
  closed. In a war the rooms are empty.
- **Into the works** ordinary fire glass will do: there is air on both sides.

## What does not work

1. A deck inside the hull, and any deck reached from the bow or the stern: petals and big leaves stand there.
2. 64 spots a street in a line 260 m wide, without moving 340 homes' pods.
3. Emptying the garages in a quarter of an hour. The locks take an hour.
4. Two landing lanes on a deck 40 m wide.
5. Launch doors just ahead of the deck, and doors opened by gravity: the air holds them shut with 3,400 t.
6. The carriage as everybody's way.
7. **The big leaves in their everyday cup.** Whoever lets go reaches them after 102 s at the latest, and they take 1.8 hours to swing out of the way. Boats need propellant to stop first, and a war needs the leaves open.
8. **Guests on the worst day.** The boats seat the 125,000 who live here. With half a million guests aboard, most have no seat unless their own ships stay or more boats are built.
9. The boats' half hour, until the homes' backup stair is built. It is planned only.

## Not worked out

The timetable for both rings; which garages give up room for the lifts and doors, and how the doors stand beside the tram under a town's edge; how the hoop bends; the lifts' machinery; how people board a craft that stands in vacuum; what a hit does to the deck; what the boats do after the first hour; water and waste for half a million guests; who checks them for illness and weapons, and where.

## Sources

Read 2026-12-26.

- S1: [Arresting gear](https://en.wikipedia.org/wiki/Arresting_gear): 50,000 lb at 130 knots, stopped in 344 ft (105 m).
- S2: [46 CFR 199.245](https://www.law.cornell.edu/cfr/text/46/199.245): all survival craft launched with everyone aboard "within a period of 30 minutes from the time the abandon-ship signal is given".

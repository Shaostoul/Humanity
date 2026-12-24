# Two town centres a ring, with the visitors' hangar and the barracks underneath (2026-12-23)

The operator, 2026-12-23, about the floor map in the square: "Looks like we have to remove trees. Actually, we might want to have
two on opposite sides of the rings for balancing? We could also make that area a visitor hangar area underneath. Including the
barracks which could be underground with \"fake windows\" that let people see space from within the ship."

`node centres.js` holds every room of a town centre on both levels, checks that nothing overlaps, and works out the sums below.
`node sheets.js <folder>` draws the plans and sections to scale. The pictures come from `view.js` of the
[barracks research](../2026-12-23-how-many-people/README.md) (`node view.js centre 2000 out.png below`, and `bed`, `studio`,
`garden`). `node trips.js` works out how long it takes to reach a centre from every plot. The design as decided is in [home-grid.md](../../../design/home-grid.md), sections 11.5 to 11.9.

## The answers

1. **Two centres: yes, for the walk and not for the balance.** The longest trip to a town centre falls from about 38 minutes to 28 by tram. A
   square full of people weighs nothing beside a ring.
2. **They cannot stand exactly opposite.** A ring has 21 tram lines, an odd number, so the second centre stands on line 10: 6,840 m
   one way, 7,524 m the other. Nobody lives more than 3,762 m round from a centre.
3. **They share one set of halls**, so the two together take the 16 plots that one centre was planned to take.
4. **A visitor's small craft flies straight in.** It matches the hull's speed and an arm under the town centre catches it.
   Everything bigger docks at the still disc, and its people ride down.
5. **The barracks lies beside that hangar** and shares its arrivals hall, so a newcomer's first walk is indoors and short.
6. **The tram station stays where it is.**
7. **The trip gets short by how you travel, more than by more centres.** An electric bicycle or a cab from under your house makes the
   longest 16 or 15 minutes with two centres, and 8 or 9 with seven. Eight centres are no faster than seven (below).

## Two centres

| | One centre | Two |
|---|---|---|
| Farthest anyone lives from it, round the ring | 7,182 m | 3,762 m |
| The longest trip by tram, door to door | about 38 minutes, by the express | 28, by the ordinary tram |
| Plots taken | 16 | 16 |
| Steps up between its parts, from Main Street outward | 2.1, 3.4 and 4.7 m | 2.1 m |

- **What each has:** a square with the floor map, a station, half the mall with its food court, a visitors' hangar and a barracks,
  and half the clinic. **The first** has the town hall and the ring's hall. **The second** has the library, the sports hall, the
  hearing room and the faith rooms. Everyone has a reason to see both.
- **The commons, the parks and the mess halls do not change.** They are the daily needs, within five minutes of every home. A town
  centre is the weekly trip.
- **The mall's second half has two storeys.** Half the mall and its food court need 8,300 m2: 2,970 stand today on one storey, and 5,940
  come behind it on two. Ramps 25 m long climb the 2.1 m to that half, one from the square and one along the mall's walkway.
- **The express tram has to stop at both.** Every third station from Main Street would miss line 10. Stops at lines 0, 3, 7, 10, 14 and 17
  serve both centres.
- **One works before the second is built:** the first centre's front half stands today.

## Making the trip shorter

The operator, 2026-12-23, on hearing that the longest trip was 29 minutes: "We need to find out other ways we could shrink this timing. If
it's a real problem we could put 8 on one ring, 16 for a two ring ship. Spaced evenly."

**It is a real problem.** The town centre scan accepted 20 to 25 minutes for a weekly trip, and only 27% of homes are within 15.
`trips.js` times the trip from each of a ring's 18,144 plots. The longest, and the average, in minutes:

| | Two centres | Seven | Eight |
|---|---|---|---|
| The trams as planned | 28, average 18 | 19, average 12 | 19, average 12 |
| The round tram at 10 m/s, its ceiling | 25, average 16 | 19, average 12 | 19, average 11 |
| A bicycle on the streets | 21, average 11 | 10, average 6 | 10, average 5 |
| **An electric bicycle on the streets** | **16, average 8** | **8, average 5** | 8, average 4 |
| **A cab from under your house** | **15, average 9** | **9, average 6** | 9, average 6 |

**Why the trams are slow.** Of the 28 minutes only 15 are spent moving on a tram. The rest is a 6 minute walk to the stop, two lifts, a
wait and a change. A bicycle or a cab starts at your own house.

**Why seven and not eight.** A ring has 21 tram lines, and 21 is seven times three. So seven centres stand exactly evenly, 2,052 m apart, each on
a tram line. Eight cannot: some would be 1,368 m apart and others 2,052, so the longest trip stays the same. Every way of placing eight
on the lines was tried, 77,520 of them, and none does better. Nine also stand evenly, on every seventh cross path, but only three
of them would have a tram; they would save a bicycle 40 seconds.

**What more centres do not help.** Only what every centre has gets nearer. The town hall, the library or the sports hall stands once, and
so does a friend's house. Travelling faster helps those too:

| | By tram | By electric bicycle | By cab |
|---|---|---|---|
| The one town hall, from the farthest home | about 38 | 27 | 23 |
| A friend as far away as a ring allows | 51 | 31 | 25 |

**The electric bicycle** needs nothing new: the streets stand today. It keeps to 25 km/h, which the spin sets for anything going round the
ring (home-grid.md 12.1), and averages 20 with the crossings (J). Dutch commuters in towns averaged 20.1, and 17.8 without the motor (S7).

**The cab** is a small driverless car for up to four, for whoever does not or cannot ride, and for whoever carries things. Your own lift takes
you down to your pod, and it stands at the door. Heathrow Airport has run such pods since 2011: 21 of them at up to 40 km/h, and
people wait 10 to 15 seconds on average, by its maker's figures (S8). Here:

- it runs at 25 km/h round the ring on the hall roads, and up to 40 along the ship in the lanes under the cross paths without a tram. The sum
  counts 29 km/h, for slowing where craft cross. If it had to stop at every hangar hall the longest trip would be 18 minutes and not 15;
- the doors where a lane goes through a fire wall must stand open and shut on an alarm. A door that opened for each cab would take 32 to
  48 seconds, some 35 times on the longest trip;
- each home's yard needs an opening 3.66 m wide onto the hall's road. That makes a fire wall's openings 1,820 m of the 3,590 the code allows;
- the stand under the town hall has 34 bays, two gates onto the road and the station's lifts beside it;
- about 540 cabs a ring carry two rides a person a day (J). At four a day two centres would need 46 bays each, and seven would need 13.

**The trams stay, for crowds.** A full square of 1,870 people going home needs them. Trams cannot run straight through to a centre to save the change: with
two centres one would come every 18 seconds, and a platform needs about 60.

**What seven would cost.** The two full centres take the 16 plots already set aside. Five small ones of four plots each, the size that stands on
Main Street today, take 20 more: 0.1% of a ring's homes. Each has a square with the floor map, a tram stop, a market with a café, a meeting
room, a family doctor, and the cabs' stand below. The lock and the barracks stay at the two full ones. The second full centre then stands on
line 9, not 10.

**Recommended:** bicycles first, then cabs when the roads below can be walked. Set all seven places aside now and build them one at a
time, as people come to fill them, so that no square stands empty. Until then a place is a park.

**For the first people it is short already.** With one centre, 1,108 plots lie within 15 minutes on foot. So the ship should offer a newcomer the
free home nearest a centre first.

## What balance needs

A ring is about 350 million tonnes. A weight on one side moves its balance point off the axle; water pumped between tanks moves it
back, which the plan has already (master plan 3.22.2).

| On one side of the ring | Tonnes | Moves the balance point | Water moved across to answer it |
|---|---|---|---|
| A square crowded with 1,870 people | 140 | 0.9 mm | 70 t |
| The visitors' hangar full, four craft of 38 t | 152 | 1.0 mm | 76 t |
| A barracks and its people | 1,355 | 9 mm | 680 t |
| Everyone on the ring in one square | 1,243 | 8 mm | 620 t |
| The extra steel round one lock's opening (below) | about 4,100 | 27 mm | 2,100 t |
| A whole centre, 1 t a m2 heavier than homes | 15,620 | 102 mm | 7,800 t |
| The same, with the second centre across the ring | 2,335 | 15 mm | 1,170 t |
| **Every craft of the homes on one half gone, 20 t each** | 105,532 | 689 mm | 53,000 t |

Both centres stand at the middle of the ring's length, so they do not tilt it. No plan says yet how far off its axle a ring may run.

**So the homes' own craft matter, not the visitors'.** If half a ring flew out at once, its tanks would have to move 53,000 t of
water, 6 t for every home on that half. The water system's designer needs that figure. It also gives a reason to spread a mass launch
round the ring.

## How a visitor comes in

**A small craft, up to about 19 by 13.6 m, uses the lock under the town centre:**

1. It flies past the ring on a straight line that just touches the arm, at the arm's own speed, 152 m a second. It has no weight.
2. Seen from the ring it rises like a ball thrown up: 44 m below at three seconds before, 5 m at one, and then it stands still beside
   the arm. It is within a metre of the top for 0.9 seconds.
3. The arm takes hold. From then on the craft weighs what it does on Earth.
4. The arm draws it up into the lock, the floor shuts, and the air comes back in.

The United States Navy's airships *Akron* and *Macon* did the same in the 1930s: a small aeroplane flew up from below, hooked a bar
and was hoisted into the hangar (S1, S2).

**The ship flies the last seconds**, since a pilot's hands are too slow. What it has to get right, and what goes wrong otherwise:

| | |
|---|---|
| **When** | The arm moves 1.5 m in a hundredth of a second. The craft has to be in the right place to within a few thousandths. |
| **Level** | The ring turns under the craft, so the craft pitches 3.75 degrees a second to stay level with the hull. |
| **How high** | Aimed a metre too high it touches at 4.5 m a second, and the arm gives way like a spring. Eight metres too high it hits the hull at 12.6. |
| **Which ring** | The two rings turn opposite ways. A craft matched to the wrong one meets this one at 303 m a second. |
| **Speed not matched** | 20 t at 152 m a second carries 230 MJ, 55 kg of TNT. The ship refuses the approach, and the path misses the hull until the last correction. |

**A craft that is not caught falls away from the ship** into open space, 14.5 km off after one turn. Trying again costs 9% of its
weight in propellant, since it has to stop and match again. A craft without that much to spare goes to the disc.

**The first try costs little:** 4.7% of the craft's weight in storable propellant. Hovering under the lock, the other way
in, costs 9.1% more for every half minute. Leaving is free: the rim lets the craft go at 152 m a second.

**Everything else docks at the still disc**: big ships, craft that cannot match the rim, and anyone who would rather not. Nothing
moves there, and nothing has weight. Its people take the spine's rail, a spoke lift and a tram: about 29 minutes to the square,
against about 11 through the lock.

**Eight berths a ring, sixteen a ship**, four under each centre, and six craft an hour each way through a lock. A larger craft than
the berths take, up to a cargo plane's size, can use the big locks of the homes' halls.

**The lock** is 17.4 by 21.2 m inside and 12 m high.
- Its floor is a hatch in two halves. They lift inward and stand up along the sides, as the plan's rule asks: the air inside holds them shut
  with 17 MN each.
- The arm is a telescope of five stages from the ceiling, and folds into the 5.9 m over a craft.
- Pumping the air into tanks and back takes 125 kWh a time, before losses.
- **The opening cuts the hull's hoops.** 15.6 m of them carried 4 GN, which has to be led round it by about 4,100 t of extra steel. Every other
  lock in the hull needs the same, and the [ring frame's sums](../2026-12-23-ring-frame/README.md) name this and leave it out of the weights.

## The level under the town centre

18 m down, 13 m high, from the bow toward the stern:

- **The station**, as built, with its lifts and stair to the square.
- **The round tram's strip**, 14 m.
- **The visitors' hangar**: four berths of 15.5 by 19.8 m, and a lane beside them that ends at the lock. **A craft never turns.** A flat mover
  carries it sideways out of its berth, then straight along the lane. Such movers exist: Airbus moves parts of up to 90 t on them
  in its Hamburg hangar (S6). The hall's own road, 7.3 m, stays open beside the lane.
- **The arrivals hall** in the works strip under the mall, with the refuges, the stores and the mall's goods yard behind it. The
  along line's planned stop there opens straight into it.
- **The barracks** in the next hangar, and beside it the hall that takes 500 in an emergency.
- **The walk**, 7 m wide, joins the station, the arrivals hall and the barracks on one level. The hangars' own floor follows the ring's curve and
  lies up to 0.8 m lower, so ramps lead down to it, and the tram and the road rise to cross.
- **Each fire wall has a door** every 40 m or less.

**Three shafts come up:** the station's, which stands on the square today; the barracks' two lifts and stair, in the mall's
service yard, between the market's two goods doors; and a goods lift from the goods yard into the large shop to come. The square's floor stays
whole for the map. The planned escalators are dropped: the lifts carry this traffic, and the escalators would cut the map's floor.

**What it does to the hangars round it:** in the halls under Street 19 and Street 20, large craft can no longer go all the way round. Each
becomes two arcs, and each arc needs locks of its own.

## The windows

**A real window in the hull would be hard to live with.** The stars would cross it once every 96 seconds, 3.75 degrees a second.

- **Every window in an outside wall is a screen that shows space**, as if through the hull. The sky stands still. Earth is there,
  17.4 degrees across, 35 times as wide as the moon looks from Earth.
- **Every window onto the garden is real glass.** Half the bunks have one. Its shutter is a screen too, so those people can have space as well. In a test of 90 people, a real window onto greenery calmed them faster after stress than a
  blank wall did, and a screen showing the same view did no better than the wall (S3). Its authors say part of that may be daylight,
  and that a flat screen does not shift as you move your head. So the screens are for the wonder of it, and the garden
  and daylight, one lift ride up, are for health.
- **One sky serves every window.** Each window shows the part of it that lies along your line of sight, so it looks like a hole
  in the hull from anywhere in the room. Two people see two different views in the game. A real screen could do that for one
  person at a time.
- **The turn is a choice, for your own window only.** People who want to see the ship turn can switch it on. The shared windows
  never turn, and "reduce motion" keeps yours still: a turning field of dots at 2 to 64 degrees a second makes people feel that
  they are turning themselves (S4).
- **A cruise line sells the same thing**: screens from floor to ceiling in cabins with no window, showing the sea outside. They can
  be switched off (S5).

**A bed's own window** is 1.2 m wide and 1.4 m high, beside the bunk and over the small desk. From the pillow it is 27 degrees wide and
Earth fills two thirds of it. From the lower bunk the upper one hides the window's top corner, so Earth is set low. It is the first thing a newcomer sees on waking. It can also show the square above, or go dark.

**In the game it is cheap:** the sky alone, drawn once, with Earth as one small picture. No second planet, no clouds. The cost has
not been measured.

## Not settled, and not checked

- **The lock's machinery** is sized by its fit only. The arm's strength, the pumps and the hatch's hinges have no sums yet.
- **Craft in the sky below the town centre.** Two centres' visitors and the homes' own craft need lanes kept apart under a turning
  hull. No plan has them.
- **The tram tunnel under Main Street**, as built, is one closed tube. The round tram and the hangars' roads have to cross it when they come.
- **If the roof gets narrow vaults**, its columns pass through this level. The arrivals side leaves room for them. One would meet the
  station's fore wall by 0.4 m.
- **The balance tanks** are a rule in the plan with no size. The homes' craft give it one.
- **How heavy a town centre is** beside the homes it replaces is a guess, 1 t a m2.
- **What the windows cost** a frame.

## What the independent check changed

The first version's rooms did not overlap, and it still did not work. A second reader found that the lock was too low for its own arm and
hatch, that no craft could turn from a berth into the lane, that the barracks' stair stood in front of a goods door, that two fire walls had no
door for over 50 m, that goods had no way up, that the 28 minutes used an express tram that does not stop there, and that only half the bunks
had a window onto space. All of that is changed above. `centres.js` now checks each of them, and each check was made to fail once.

A second check, of `trips.js`, worked the sums out again and got the same times. It found that the cabs had no way into their stand, that trams running
straight through would come too close together, that a centre's one-of-a-kind halls stay as far away as ever, that electric bicycles had been left out,
and that a cab which stops at every hall is slower than a bicycle. Those are changed or said above.

## Sources, read 2026-12-23

- **S1** Smithsonian National Air and Space Museum, airandspace.si.edu/stories/editorial/how-airship-became-flying-aircraft-carrier
- **S2** The Curtiss F9C-2 Sparrowhawk, si.edu/object/curtiss-f9c-2-sparrowhawk:nasm_A19410007000
- **S3** Kahn and others, "A plasma display window?", *Journal of Environmental Psychology* 28(2), 2008, pages 192 to 199.
  natureandhealth.uw.edu/publications/a-plasma-display-window and the university's own report, washington.edu/news/?p=16581
- **S4** Wang and others, *Frontiers in Virtual Reality*, 2021, frontiersin.org/articles/10.3389/frvir.2021.611214. It gives no
  speed at which people begin to feel ill.
- **S5** Royal Caribbean, royalcaribbean.com/faq/questions/what-is-a-virtual-balcony
- **S6** KUKA, the maker, on its omniMove at Airbus, kuka.com/industries/solutions-database/2016/07/solution-robotics-airbus
- **S7** Twisk, Stelling, Van Gent, De Groot and Vlakveld, "Speed characteristics of speed pedelecs, pedelecs and conventional bicycles in naturalistic
  urban and rural traffic conditions", *Accident Analysis and Prevention* 150, 2021, article 105940, its abstract:
  repository.tudelft.nl/record/uuid:d9d1b156-28c2-47d1-80d9-42902c5ac9ab. Twelve commuters on bicycles and 14 on electric ones, two weeks each
- **S8** Heathrow's press release of 19 September 2011 (21 pods, 40 km/h, four passengers), mediacentre.heathrow.com/pressrelease/detail/4048; and the maker's
  managing director Fraser Brown's slides (the waiting times), zemo.org.uk/assets/presentations/Heathrow Airport PRT - Fraser Brown.pdf

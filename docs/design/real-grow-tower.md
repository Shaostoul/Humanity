# The real grow tower: a wide spiral of stacked bricks that stands in the open and works with or without gravity

<!-- planned files: data/real_towers/joint.ron data/real_towers/modules.ron data/real_towers/designs.ron data/real_towers/crops.ron data/real_towers/warnings.ron data/sensors/kinds.ron data/sensors/boards.ron data/how_to/food/still_water_salad_box.json data/how_to/food/print_the_tower_test_pieces.json data/how_to/food/change_a_tower_pad.json src/sensors/ -->

Status: a PLAN, written 2026-12-23 and reshaped with the operator the same day. Nothing here is built or
tested yet. The first test pieces (section 3.10, pieces 2 to 4) are drawn and sliced, the bricks for the
second time, so the bricks and the collar have real sizes, weights and print times. Every other size and
weight of our own parts is a target worked out on paper. The plan is about a real tower in a real home. The
game's towers are described in [self-sufficiency.md](self-sufficiency.md) and
`data/towers/aeroponic_configs.ron`.

How to read the numbers: a linked name is a source that was opened and read on 2026-12-23. **(ours)** marks
our own arithmetic or design target. **(practice)** marks something growers say that we found no published
measurement for.

## 0. In short

- **The design is the operator's: a wide spiral wall of printed bricks that stack and lock together, with a
  place for a cup every step of the way up.** The plants face out. It does not turn. The same tower works on
  a floor in a home and in a room with no gravity.
- **Two bricks make the whole wall** (section 3.1). A tall one with an open front holds one plant's box. A
  short one with a step in it ties its neighbours together. Every part fits a small printer, 180 mm (7 in)
  each way.
- **The bricks carry the weight. The boxes carry nothing**, so any box can come out, in any order, and the
  wall is as strong as before.
- **One strap up the hollow middle is what really locks it**, against a sideways push and where there is no
  weight. The clicks only keep the bricks in place.
- **The size: 610 mm (24 in) across, climbing 250 mm (10 in) a turn, 9 places a turn.** That is a gentle
  slope of about 7 degrees. Up to three turns, 27 places, all between 435 and 1,157 mm (17 and 46 in) above
  the floor (section 3.2).
- **Build one turn first.** Nine places at the easiest height, 685 to 907 mm (27 to 36 in). The second turn
  goes on top. For the third, a helper takes the stack down, lowers the stand by one turn and builds it up
  again.
- **Every place is one small closed box, with a damp pad in the bottom and air above.** The pad holds its
  water like a sponge, so it does not care which way is down. Nothing slops when the tower is bumped
  (section 3.5).
- **If the pump stops**, a lettuce has about 33 to 60 hours. A big kale has about 13, with a double pad.
- **It stands by itself, on feet 0.9 m (3 ft) across, with the water at the bottom.** Three turns is the
  most. Where somebody is unsteady on their feet, or a child might climb, it also gets a pole to the ceiling
  (section 3.7).
- **It needs a clear patch 3.1 m (10 ft 3 in) square** for a wheelchair to go all round, or 2.6 m (8 ft 6
  in) for a person walking. One turn needs as much floor as three.
- **Five slim lamps hang round it**, just outside the leaves, facing in. The gap between two of them is wide
  enough to work through (section 3.6).
- **The most anyone lifts in a normal week is 0.4 kg (0.9 lb).**
- **What the bricks cost us:** about twice the plastic and printing of boxes hung on poles. One turn is
  about 6.8 kg (15 lb). Printing day and night, that is about 9 days with an ordinary 0.4 mm nozzle, or 4
  with a fast 0.6 mm one (sections 3.9 and 6).
- **On paper, the joint between the bricks is now 3.5 times as strong as its test needs.** We wanted 3.
  Before a second turn goes on, it still needs the real 20 kg (44 lb) test, and a look from someone who
  knows structures (section 3.10).
- **Honest harvest, all lettuce:** one turn gives about 3 bowls of salad a week, three turns about 9. The
  lamps use 1.3 to 1.9 kWh a day for one turn and 2.4 to 3.1 for three.
- **It is damp.** One turn puts 0.9 L (30 fl oz) of water into the room's air every day. The limit for a
  closed bedroom is still four places (section 8.3).
- **For a small room, or someone who cannot get round it, there is a half spiral** with its flat back to a
  wall. It uses the same bricks, and every plant is in front of the person.
- **What a floor on Earth cannot prove**, and how close we can get, is in section 3.10.
- **The very first thing to grow in needs no printer or pump:** a lidded box of still water with two to four
  lettuces (section 4).

## 1. The operator's words, and who it is for

He asked for it on 2026-12-23, naming "the modular hydro/aeroponic towers with 3D printable parts and all
the other features we want to add for automation and monitoring", and set the first requirement:

> The towers need to be as easy as possible to handle.

The same day he shaped it, one step at a time:

> I was thinking each slot on the tower could be printed individually and then they stack and lock
> together somehow. Ideally we incorporate as much internal channeling as possible so we don't need
> hoses and sensors/monitors/cables have a dedicated place.

> I like it but we should have the cups spiral all the way up and be fit for different size plants. Like
> it could be like a peg board spiraling up. The helix would be a lot more squat.

> We could also just make it wide. Most towers I see are based on a 5 gallon but, but we could make
> something much wider if it'd be easier/safer.

> I feel like because we're designing for zero gravity that we shouldn't have them rotate.

Shown a C shape with the plants facing in, he turned it down, and he was right (section 3.9):

> I don't think this inside approach is right. As the plants grow they're make it hard to get light to
> all of them. If that's the angle of the ramp that also looks very steep.

Asked where his first one stands: "Out in the open".

Shown boxes hung on nine poles, he went back to his first picture:

> Instead of having them suspended on like a straw like shape, why not something we can stack together in a
> spiral shape kind of like legos? That way they're sturdy?

**Who it is for.** Someone who is weak, tired, sitting down, or in bed for part of the day. Somebody may
help sometimes, and at other times nobody is there. If it works for them it works for everyone. So every
choice below is judged in this order:

1. Can a weak person do it with one hand, sitting?
2. What happens when nobody does anything for a day or two?
3. Is it safe in a home?
4. Does the same part also work with no gravity?
5. Only then: how much it grows, how it looks, how clever it is.

## 2. What already exists

Checked against the code 2026-12-23.

- **The game has two towers**, `nutrition` and `apothecary`, in `data/towers/aeroponic_configs.ron`: 50 cups
  each, 1.9 and 2.4 m (6.2 and 7.9 ft) tall, misted, 32 varieties in one tower. Each row already has
  `slots`, `plantings` and `parts` (with `3d_print` as a source). The real tower keeps that shape and
  differs in almost every number (section 10.4).
- **The roadmap already wants this** ([ROADMAP.md](../ROADMAP.md)): the real-hardware control layer, an open
  sensor protocol, and "Parts-list-to-real". This tower is the first real use of all three.
- **Where a real thing lives in the app:** [Stuff](stuff.md) lists what a person owns; its rung 7 is
  "Looking after what lasts". [How-to](how-to.md) holds step-by-step guides with timers.
  [Notifications](notifications.md) has kinds raised by the device itself. The [base
  service](base-service.md) can run small duties while the app is closed.
- **Nothing reads a real sensor yet.** The app has no code for it. The HTTP client it needs (`ureq`) is
  already in the build.

## 3. The design

### 3.1 The wall of bricks, and the parts by name

```
 the wall from outside, unrolled. Tall bricks have a cup (o). The bricks with a step in them are the
 short ones. The climb is drawn steeper than it is.

  |    |         |         |    _____|____|         |         |
  |    |         |    _____|____|         |         |    o    |
  |    |    _____|____|         |         |    o    |         |
  |____|____|         |         |    o    |         |_________|
  |         |         |    o    |         |_________|    |    |
  |         |    o    |         |_________|    |         |    |
  |    o    |         |_________|    |         |         |    |
  |         |_________|    |         |         |    _____|____|
  |_________|    |         |         |    _____|____|         |
  |    |         |         |    _____|____|         |         |
  |    |         |    _____|____|         |         |    o    |
  |    |    _____|____|         |         |    o    |         |
  |____|____|         |         |    o    |         |_________|
  |         |         |    o    |         |_________|    |    |

 one place, cut through (the hollow middle is on the left)

  the hollow     ||======================||   short brick above
  middle         ||
                 ||   .---------------.
  cable      (o) ||   |               \\      the door, sloping 45 degrees
  feed tube  (o)=||=> v  air, roots    \\__
                 ||   |                 \_/   cup
                 ||   |______________,   |
  return     (o)<||== |# # damp pad # # #|    30 mm (1.2 in)
  tube           ||   '------------------'    the box
                 ||======================||   floor of the tall brick
```

**Two bricks make the whole wall.** Both are 174 mm (6.9 in) wide at the front and weigh 0.15 to 0.18 kg
(0.3 to 0.4 lb). **The walls that carry the load are solid and smooth. The other walls, the backs and the
floors have a few wide openings that a finger in a cloth can wipe round.** (Many small diamond holes were
tried first. In the load-carrying walls they failed the strength estimate, and everywhere they are hard to
wipe.)

- **The tall brick**, 140 mm (5.5 in) high, is level and open at the front. It holds one plant's box. It is
  109 mm (4.3 in) deep. Its back is a shallow V, 106 mm (4.2 in) wide, that stands exactly on the flat backs
  of the short bricks.
- **The short brick**, 110 mm (4.3 in) high, has a 27.78 mm (1.1 in) step in its middle. It sits half on one
  tall brick and half on the next one up. **Its step is the climb of the spiral.** A solid wall down its
  middle, 5.1 mm (0.2 in) thick, carries the bricks above. Each side of that wall is open at the front, with
  a window in the back for the air. A lip 18 mm (0.7 in) high along the front edge keeps the wall upright,
  so each side opens 92 mm (3.6 in) high.
- Together they are 250.00 mm (10 in), exactly one turn, and so are nine steps. (With a step of 27.8 mm,
  each turn would gain 0.2 mm.) So every place stands right above the one a turn below, and the same two
  bricks repeat from bottom to top (checked by script for one, two and three turns: no gaps).
- **Nine feet**, each one step taller than the last, start the spiral on a flat stand. Nine posts under the
  **cap** finish it. They can be printed, or cut from wood.
- **The box** slides into a tall brick. Its sloping front is a **door** with one round socket for a cup
  (section 3.3).
- **The pad** is a slab of felt or fine sponge in the bottom of the box. It is the only water store at the
  plant.

**Why not one brick, repeated?**

- **A brick a full turn high** makes nine separate columns that only long side keys could join. It stands
  256 mm (10 in) tall: too tall for small printers, and nothing to spare on a 256 mm one.
- **A half-height brick, repeated,** does lock like house bricks. But its opening is only about 109 mm (4.3
  in) high, so the foot of a common cup would sit down in the wet pad. A tall and a short brick lock just as
  well, and the opening is 137.6 mm (5.4 in).

**Which printers.**

- **180 mm beds**, such as the [Bambu Lab A1 mini](https://3dpros.com/printers/bambu-lab-a1-mini) and the
  [Prusa MINI+](https://www.bgr.com/2181368/budget-3d-pritners-better-than-prusa-mini/): everything fits,
  one brick at a time, with 3 mm (0.1 in) to spare each side.
- **220 to 256 mm beds:** the same files, two tall bricks at once, one tucked behind the other (213 mm, 8.4
  in). **360 mm:** six at once (section 6.1).
- **How they are printed:** the tall one standing up, the short one lying on its flat back. Neither needs
  supports.

**The opening, and what carries the load round it.** It is 137.6 mm (5.4 in) high. The box keeps 5.2 mm (0.2
in) clear of each joint, where the tongues are. That leaves it about 164 mm (6.5 in) at the front and 97 mm
(3.8 in) at the back, so it only ever gets looser as it comes out.

- **The box also keeps clear of the landing**, a small ledge at the top middle of the tall brick's back that
  holds up a corner of the brick above. It is 16 mm (0.6 in) wide, 6 mm (0.2 in) deep and up to 11 mm (0.4
  in) high. So the box is that much lower, or has a notch there.
- **The load runs straight down.** The solid middle wall of each short brick stands right above the side
  walls of the two tall bricks under it, so nothing steps sideways.
- **What one brick carries** (ours): about 8.7 kg (19 lb) at the bottom of a full three-turn tower standing
  still. Half of that is the strap's pull. Printed PETG of one make gives way at about 40 MPa, and its
  layers part at about 16 ([Prusament PETG
  V0](https://cdn.shopify.com/s/files/1/1745/6181/files/prusament-petg-v0-technical-data-sheet.pdf)). On
  paper the joint could take eight times that for six weeks. **Years of it are not tested** (section 3.10).
- **With several boxes out the wall is exactly as strong.** Only the balance changes, and the sums in
  section 3.7 already have one whole side empty.
- **Weak hands:** the box never has to come out full. The cup, the pad and the empty box come out one at a
  time (section 3.8).

**How it locks.**

- **The clicks only place the bricks.** 5 to 10 N (1 to 2 lbf) each, so one brick rocks off with one hand.
  Fifty strong latches would be fifty things to wear out, and a fight for weak fingers.
- **The step is the side key.** Each tall brick stands 27.78 mm (1.1 in) deep in the step of a short one.
- **All the tongues are on the short brick**, two on top and two below, 6 mm (0.24 in) long. They slip
  inside the side walls of the two tall bricks under it, and up through slots in the floors of the two
  above. Ridges under a tall brick could not be printed standing up.
- **One strap holds it all:** from the stand, up the hollow middle, over the cap. A helper pulls it until
  its spring reaches a mark, about 400 N (90 lbf).
- **What the strap does** (ours). Without it, a sideways push of 34 to 38 N (8 lbf) at the top starts to
  open the lowest seam. With it, that takes 134 N (30 lbf) at one turn, 89 N (20 lbf) at two and 71 N (16
  lbf) at three. The furniture standard in section 3.7 uses 50 N. **So the strap is not an extra, even at
  one turn.** With no gravity it is the only thing holding the bricks.
- **Plastic slowly gives.** Printed PETG crept noticeably within hours under a steady load ([Polymers,
  2025](https://www.mdpi.com/2073-4360/17/15/2075)). Ours should shrink by a millimetre or two, and the
  spring takes that up. Look at its mark every season. A plain strap with no spring should do if it is
  pulled tight again every month.
- **Slack.** Each joint has about 0.3 mm of play, so three turns could sway 2 mm (0.08 in) before the strap
  is on. Height errors add up where one turn meets the next, perhaps 0.75 mm (0.03 in) a turn. **So the feet
  are printed last, to fit the real bricks.**
- **Taking it down:** boxes out, strap off, cap off, then brick by brick from the top. No tools. It is a
  helper's job, because of the strap and the cap.

**The hollow middle** is 310 mm (12 in) wide.

- **Three clips on the back of each tall brick** (not on the test bricks yet) hold the feed tube, the return
  tube and, highest and driest, the cable. They climb with the spiral, so the return tube always runs
  downhill.
- **A box connects by sliding in.** A spout pokes through a slot and ends over a small funnel at the back of
  the box. Spare water drips from the box's low corner into a funnel on the return tube. Nothing is plugged
  in. With the box out, the spout drips straight into the return.
- **Without weight** two soft caps push on instead (section 3.5).
- **The fan's air** goes down from the cap and out through the short bricks (section 3.6).
- **Cleaning the bricks is the easy part, from a chair or a bed.** Normally the inside stays dry and needs
  only dusting. A spill, a leaking box or splashes at the back would wet it. With the box out, a finger in a
  cloth reaches the inside walls and the edges of the openings from the front, with one hand. So whoever can
  reach the plant can do it. (Worked out by calculation, over 99% of the inside. Not tried yet.)
- **Cleaning the hollow middle is the hard part.** A hand does not fit through the short brick's back
  windows, each 41 mm wide and 78 mm high (1.6 x 3.1 in). It takes a bottle brush held out at arm's length,
  or the cap off. We expect that to be tiring from a chair and not to work from a bed (our judgement, not
  tried). **So it is a helper's job.**
- **The narrow slots for the tongues cannot be wiped.** They need the bricks taken apart, also by a helper.
- **If nobody cleans it:** dust where it is dry. Slime where spare water splashes, and green algae if light
  gets in. A joint 0.2 mm wide pulls water about 70 mm (2.8 in) up by itself (ours), so **a joint that gets
  wet stays wet.** That is why the tubes are dark, every slot has a drip edge, and the fan blows down the
  inside.

### 3.2 Two forms, their size and their climb

Because each box is fed by itself, water no longer sets the slope. **Room for leaves and reach set it:**

- **Side to side:** 216 mm (8.5 in) apart at the boxes and 328 mm (13 in) at the leaf tips, because plants
  that face out fan apart.
- **Up and down:** 250 mm (10 in). At 200 mm (8 in) they shade each other more (section 3.4).
- That gives each plant 0.064 m2 (0.7 ft2). Hawaii's lettuce spacing, 200 x 300 mm, is 0.06 m2 ([Kratky
  2009](https://www.ctahr.hawaii.edu/Hawaii/downloads/Three_Non-circulating_Hydroponic_Methods_for_Growing_lettuce.pdf)).
- **The climb is 27.78 mm (1.1 in) a place, about 7 degrees.** Every box sits level.
- Nine or ten a turn both work. Nine leaves the half spiral's outer plants clear of the wall.
- **The wall itself is 510 mm (20 in) across.** The boxes stick out 50 mm (2 in) past it.

| | **Full spiral, in the open** | Half spiral, back to a wall |
|---|---|---|
| Who for | Someone who can get to three sides of it. And weightless rooms | Small rooms. Someone in bed, or who cannot get round |
| Across the boxes | 610 mm (24 in) | 610 mm wide, 305 mm (12 in) deep |
| With leaves | 0.94 m (3 ft 1 in) | 0.94 m wide, 0.47 m (18 in) deep |
| With lamps | 1.3 m (4 ft 3 in) | 0.94 m wide, 0.5 m (20 in) deep |
| Places | 9, 18 or 27 | 4, 8 or 12 |
| Floor it needs | See section 3.7 | About 1.25 x 1.25 m (4 x 4 ft), the person's chair included |
| Weight, tank full | 67 to 89 kg (147 to 196 lb) | about 46 kg (102 lb), 20 L tank |
| Held by | The strap and a wide stand | Two upright boards screwed to the wall |

**The half** is the same nine columns with five left out. Each band stops at the wall, and the next starts
on the other side at the height it would have reached. It uses the same bricks, with half-width ones to
finish its ends. The boards on the wall do the work of the strap.

**Reach, from three places:**

- **From a chair.** US rules put a seated person's reach between 380 and 1,220 mm (15 and 48 in), and no
  higher than 1,170 mm (46 in) when leaning over something 255 to 610 mm (10 to 24 in) deep ([ADA Standards,
  308](https://www.access-board.gov/files/ada/ADA-Standards.pdf)). Our highest place is at 1,157 mm (46 in).
  Parked beside the tower and reaching in between two lamps, a person gets to the three nearest columns. So
  three parking spots cover the whole full spiral. The whole half is within reach from one (ours).
- **From a bed.** Beside the full spiral, only those three columns: up to 9 of 27 places. **Plainly: for
  someone who stays in bed the half is the one.** All 12 places face them.
- **Floating.** The person moves round and holds on to a rail on the room, not to the tower. The shortest
  reach NASA designs for is 650 mm (26 in) ([NASA handbook, Table
  1f](https://www.nasa.gov/sites/default/files/atoms/files/human_integration_design_handbook_revision_1.pdf)),
  and no plant is deeper in than that. Height stops mattering, so the spiral may have as many turns as the
  room is long.

| | One turn | Two turns | Three turns |
|---|---|---|---|
| Places | **9** | 18 | 27 |
| Heights of the openings | **685 to 907 mm (27 to 36 in)** | 685 to 1,157 mm (27 to 46 in) | 435 to 1,157 mm (17 to 46 in) |
| Weight, 40 L (10.6 gal) tank full | 67 kg (147 lb) | 78 kg (171 lb) | 89 kg (196 lb) |
| Bricks, tall and short | 18 | 36 | 54 |

### 3.3 The peg system

**One socket everywhere: a round hole 80 mm (3.1 in) across, tilted 45 degrees outward.** It is made for the
common 76 mm (3 in) net cup, the size the game's towers already use. Any peg goes in any place.

**A printed collar carries the cup.** An 80 mm hole has no room for a 76 mm cup and side tabs too. So the
collar has two hooks that grip the outside of the ring round the hole. The cup's lip then sits 17.6 mm (0.7
in) above the door, and the two tabs are 99 mm (3.9 in) apart.

| Peg | For | Room it needs across | What to leave empty |
|---|---|---|---|
| **Small** | Herbs. Or six seedlings in one insert | 100 to 180 mm (4 to 7 in) | Nothing |
| **Medium** | Lettuce, pak choi, spinach | 200 to 250 mm (8 to 10 in) | Nothing |
| **Large**, on a double pad | Kale, chard, a dwarf tomato | about 400 mm (16 in) | **The one on each side and the one above** |
| **Plug** | An empty place. Keeps out light and algae | none | none |
| **Sensor, support, hook** | A thermometer. A stick for a climber. Snips and a cloth | none | none |

(Kale: 12 to 18 inches, 300 to 450 mm, from [Utah
State](https://extension.usu.edu/yardandgarden/research/kale-in-the-garden.php). A dwarf tomato is 15 to 50
cm, 6 to 20 in, tall by kind (practice).)

```
 the peg board unrolled: three turns, nine columns

 column     1   2   3   4   5   6   7   8   9
 turn 3     M   x   L   x   M   x   T   x   M      L  large: a kale    T  tall: a dwarf tomato
 turn 2     M   M   s   M   M   M   s   M   M      M  medium   s  small   x  plug
 turn 1     M   M   M   M   M   M   M   M   M

 19 lettuces, 2 herbs, 1 kale, 1 tomato, 4 plugs
```

- **Big plants go on the top turn.** Nothing is above them to shade. The plant below loses about 4% of its
  light. In the middle, the same kale would take more than half the light of the plant above it.
- **All of them must like the same water** (section 7.2). A tomato wants it much stronger than lettuce does,
  so it is a guest in a salad tower.

### 3.4 How much the plants shade each other

This was the operator's objection to the inside shape, so it was worked out (ours: light rays traced from
five upright lamps to round heads of leaves; light bounced off walls and through leaves is left out).

| A grown lettuce, in the middle of a full tower | Light it keeps, against standing there alone |
|---|---|
| Heads 220 mm (9 in) across, our 250 mm climb | **about 80%** |
| The same, with a 200 mm climb | about 72% |
| Very large heads, 260 mm (10 in), our 250 mm climb | about 69% |

- **Nearly all of the loss is from the two beside it.** The ones above and below take only 1 to 5 points at
  our climb.
- **One grown kale, 400 mm (16 in) across, with nobody moved out of its way:** the plant above keeps under
  half its light, those beside it 81 to 90%, the one below about 91%. That is why the rule empties the sides
  and the one above.
- **With the rule kept**, every other plant stays at 90% or better.

### 3.5 The root box: one that works with weight and without

**What has flown, and what we take from it:**

| Tried by NASA | What happened | What we take |
|---|---|---|
| **Veggie pillows**: bags of clay grains, fed by a wick from a tank | "one of the plant pillows failed to wet". After design changes they still failed to draw water, and it was added by hand. All three tests still grew mature plants ([Hatch and others, 2022](https://ntrs.nasa.gov/api/citations/20220003535/downloads/Plant%20Water%20Management%20in%20Microgravity%20Final%2002.pdf)) | Never trust a wick to pull water from far away. Push it with a pump |
| **PONDS**: a wick and a 400 mL reserve, no pump | "The first time we tested in microgravity, too much water was delivered to the seeds." "The second time, too little water." ([NASA](https://www.nasa.gov/missions/station/the-shape-of-watering-plants-in-space/)). We did not find the third result | The size of the reserve, and walls that let air in |
| **Advanced Plant Habitat**: porous tubes in clay grains | The speed of filling spoiled how the water spread in orbit "but not at 1g" ([Monje and others, 2019](https://ntrs.nasa.gov/citations/20190033200)) | Fill slowly |
| **XROOTS**: bare roots, mist or flowing water | "Tech demo successful: plants were grown" ([NASA](https://ntrs.nasa.gov/api/citations/20230016096/downloads/ASGSR%202023%20Presentation.pdf)). We found no yields | Roots need no soil |
| **Plant Water Management**: water held in V-shaped channels by its own surface | Stable. Bubbles "100% separated". But "the remaining unknown is the role that real growing plants will play" ([NASA](https://science.nasa.gov/science-research/science-enabling-technology/unearthly-plumbing-required-for-plant-watering-in-space/)) | Our second choice, once plants have been grown in it |
| **Porous tube**, on the ground only | Lettuces up to 68 g in 28 days, about 2 days behind ordinary hydroponics ([Dreschel and others, 1992](https://ntrs.nasa.gov/api/citations/19920018634/downloads/19920018634.pdf)). They grew better under less suction ([1990](https://ntrs.nasa.gov/citations/19910022483)) | Hold the water only gently |

The common failure is **too much water round the roots and too little air**. Without weight, water does not
drain. It clings.

**So: a damp pad under an air space, in a closed box.**

- **Why it works both ways.** Felt or sponge with holes finer than 0.2 mm (0.008 in) holds water up to 147
  mm (5.8 in) high against gravity (ours, from water's surface tension). Our pad lies only 30 mm (1.2 in)
  deep, and stands at most 140 mm (5.5 in) tall when tipped on its side. So weight hardly matters to it, and
  it should work upright, on its side or upside down. **That can be tested in a kitchen** (section 3.10).
- **The reserve:** the pad holds 0.35 L (12 fl oz), and a plant can get about 0.25 L of it (ours).
- **The foot of the cup** just touches the pad, which waters a seedling. After a week or two the roots reach
  it. A fine cloth over the pad keeps most roots out of it, so the plant pulls away (practice).
- **Air for the roots** comes through a patch of cloth that water does not wet, about 2 cm2 (0.3 in2), at
  the back where the fan blows. PONDS has the same idea.

**How it is fed.** Four times a day the pump sends each box 40 to 70 mL (1.5 to 2.5 fl oz) through its own
small dripper, over about five minutes. That is about half as much again as the plant will drink. Uneven
drippers do not matter, because every box gets too much and the rest goes back.

**How spare water comes back.** Through a plug of soaked felt in the lowest corner. A soaked plug lets water
through and holds air back.

- **On a floor** the spare water drips from the plug, across a small air gap, into the return tube and down
  to the tank.
- **With no weight** nothing drips. The cap with the gap is swapped for a sealed one, and a second pump
  sucks very gently, 1 kPa (0.15 psi) or less. A bubble separator of the kind NASA flew sits before the
  tank, which is a soft bag. **This cap is the only part of a place that differs.**

**Salt.** Plants drink the water and leave some of the salts. A lettuce is sent about 4.4 g (0.16 oz) of
plant food in its life. If a quarter stayed in the pad, the water there would be about three and a half
times as strong as it began (ours). Salt gathers most near the top, "because of surface evaporation and
deposition of nutrient residues"
([UMass](https://www.umass.edu/agriculture-food-environment/greenhouse-floriculture/fact-sheets/subirrigation-for-greenhouse-crops)).
Two answers: the spare water washes the pad every day, and **the pad is changed with every crop, about every
five weeks.** It is rinsed, scalded and used again until it stays flat (practice).

**When the pump stops** (ours):

| Plant | Drinks a day | Its pad lasts |
|---|---|---|
| Basil | 0.09 L (3 fl oz) | about 70 hours |
| **Lettuce** | 0.10 to 0.18 L (3 to 6 fl oz) | **33 to 60 hours** |
| **Kale, full size, on a double pad** | 0.9 L (30 fl oz) | **about 13 hours** |

(Crop data: `data/plants.csv`.) Someone who may be alone for two days plants no large ones.

### 3.6 Light from outside, and moving air

**Five slim upright lamps hang from a light ring at the top**, evenly spaced, 0.62 m (24 in) from the
middle. That is about 150 mm (6 in) outside the leaves.

- **They never stand on the floor**, and they hang inside the edge of the space the tower already needs.
- **The gap between two lamps is 0.73 m (29 in)**, wide enough to work through. The ring turns on its hub
  with a finger, so a lamp can be pushed aside. **The lamps can move. The plants never do.**
- **Not in anyone's eyes.** Every lamp faces the plants, and its back is a printed shade. The person sees
  the backs of the near ones, and the tower hides the far ones.
- **How even it is** (ours): the worst placed plant gets between two thirds and nine tenths of the average
  light, the best about 1.2 to 1.3 times. Pushing the ring round a little each week evens it out.
- **If one lamp fails**, the two columns behind it go almost dark. Push the ring round once a day until it
  is mended.
- **The half** needs two lamps, at its front corners, 0.8 m (31 in) apart. The person works between them.

**What a window adds.** In the middle of a room, about a metre from an ordinary window, the nearest plants
get roughly 14% of the light outdoors (ours). In a northern US winter, 5 to 30 mol per square metre a day
([our finding](../reference/findings/2026-09-26-crop-daily-light-integrals.md)), that is 1 to 4 of the 12 a
lettuce wants. On a bright summer day it can be 8. Only the three columns on that side get it. **So a tower
in the open lives by its lamps.**

**Air.** Warm air does not rise where there is no weight, so the damp, used-up air round a leaf just stays
there. On the space station, zinnias got wet leaves and then mould, and the crew had to "toggle the fan to
high to dry things out". Then it dried them too much ([NASA,
2016](https://www.sciencedaily.com/releases/2016/01/160119143038.htm)).

- **How fast:** lettuce in a closed chamber grew best at 0.3 to 0.5 m/s (1 to 1.6 ft/s), and above 0.6 "can
  depress the lettuce plant growth" ([Peiro and others,
  2020](https://www.frontiersin.org/journals/plant-science/articles/10.3389/fpls.2020.00537/full)).
- **How:** two quiet fans under the cap blow down the hollow middle, and the air comes out through the short
  bricks, between the plants. About 0.1 m3/s (200 cubic feet a minute) and 5 W for three turns, less for one
  (ours, to be tested with a thread).
- **On Earth it is a help. Without weight it is as vital as the pump**, so a stopped fan is an alarm there.

### 3.7 Standing in the open

**It has no wall to lean on.** So the water sits at the bottom, in a low 40 L (10.6 gal) tank, and the stand
spreads to **0.9 m (3 ft)**, hidden under the leaves. It is a low, heavy table of ordinary timber over the
tank, made once by a helper. Its top is 0.57 m (22 in) up for one or two turns and 0.32 m (13 in) for three.
This is the sideways push at the top that tips it, with every plant on one side (ours):

| | Tank full | Tank nearly empty, 5 L (1.3 gal) | The same, with a stand only as wide as the boxes |
|---|---|---|---|
| One turn | 226 N (51 lbf) | 101 N (23 lbf) | 67 N (15 lbf) |
| Two turns | 204 N (46 lbf) | 103 N (23 lbf) | 68 N (15 lbf) |
| Three turns | 226 N (51 lbf) | 124 N (28 lbf) | 81 N (18 lbf) |

- **Three turns are as steady as two**, because the stand is lowered by one turn first.
- **The bricks open before the tower tips.** With two or three turns the lowest seam starts to gape at 89 or
  71 N (20 or 16 lbf, section 3.1). When the push stops, the strap pulls it shut.
- **To compare:** a furniture standard for tall units uses 50 N (11 lbf) sideways, with 350 N (77 lbf)
  pressing down on top ([ISO 7171, described in the US Federal
  Register](https://www.govinfo.gov/content/pkg/FR-2022-11-25/html/2022-24587.htm)). Ours should pass that
  at every height, even nearly empty. The stand is wider than the boxes, so weight hung on a box does not
  tip it. Weight hung on a lamp could, so the lamps hang on clips that let go.
- **Someone walks into it.** A person of 70 kg (154 lb) at a slow walk carries about 35 J, and only part of
  that goes into the tower. Tipping it takes 110 J or more with a full tank, but only 38 J with one turn and
  5 L left (ours). So a slow bump makes it rock and come back, and the app asks for water at 15 L (4 gal),
  long before the plants need it. The cups are clicked in, and there is no open water to slop.
- **Someone falls on it or grabs it.** It will not hold them. A guard rail must take 890 N (200 lbf) ([OSHA
  1910.29](https://www.osha.gov/laws-regs/regulations/standardnumber/1910/1910.29)), and no free-standing
  tower can. It is not a handrail, and it says so on the cap.

**Wide stand, or a pole to the ceiling?**

| | Wide, low stand | Pole from the cap to the ceiling |
|---|---|---|
| Holds against a bump | Yes, best with the tank full | Yes, always |
| Holds against a grab | No | Only if a plate is screwed into a ceiling beam. A pole held by a spring just rubs: pressed with 300 N (67 lbf) it resists about 100 N (22 lbf) (ours) |
| Damage to the home | None | Two screws |
| Without weight | Useless | **A clamp at both ends does this job** |

**So: the stand always. The most turns that are safe without a pole or a wall is three, and only where
nobody is likely to hold on to it.** If someone in the home is unsteady, or a child might climb, add the
screwed pole at any height, or use the half on a wall. A fourth turn is refused. It is out of reach.

**The floor it needs:**

| | Clear patch |
|---|---|
| Walking round, 0.65 m (26 in) each side (practice) | 2.6 x 2.6 m (8 ft 6 in square) |
| **A wheelchair all the way round**, 915 mm (36 in) each side ([ADA, 403.5.1](https://www.access-board.gov/files/ada/ADA-Standards.pdf)) | **3.1 x 3.1 m (10 ft 3 in square)** |
| The same, with room on one side to turn the chair about, 1,525 mm (60 in) (ADA 304.3) | 3.1 x 3.75 m (10 ft 3 in x 12 ft 3 in) |

The lamps' circle, 1.3 m, is what is measured from. The clear way can also be the room's ordinary walking
space. **One turn needs as much floor as three**, so what you save by starting small is printing, power and
damp, not room.

**The cord and the water:**

- **Only a thin 24 V cable crosses the room.** The power supply stays at the wall.
- **From above is best:** along the ceiling on two hooks and down to the top of the tower, with a plug that
  pulls apart at a light tug, so a snagged cable never pulls the tower.
- **Where nothing may go in the ceiling:** along the floor on the side nobody uses, under a cover no higher
  than 13 mm (1/2 in) with sloped edges (ADA 303.3). Never under a rug: "they prevent heat from being
  released by the cord" ([CPSC](https://www.cpsc.gov/content/limit-extension-cords-to-reduce-risk-of-fire)).
- **No hose lives on the floor.** One turn needs filling only about every three weeks. Somebody runs a hose
  out, waits for the float valve to shut, and puts it away. For three turns, or someone alone, a thin tube
  runs with the cable from a covered bucket or a tap at the wall, and a small pump there fills the tank at
  the press of a button.

### 3.8 Taking a plant out, with weight and without

1. **Squeeze and lift.** The cup is held by one soft click. Two tabs squeezed between finger and thumb let
   it go, with 10 N (2.2 lbf) or less, half the US limit of 22.2 N (5 lbf) for a thing a hand must work
   ([ADA, 309.4](https://www.access-board.gov/files/ada/ADA-Standards.pdf)). A squeeze is chosen because a
   push would send a floating person backwards.
2. **Let it drip.** On Earth it parks half out, over its own pad.
3. **A slit sleeve closes behind it.** A soft ring wipes the roots as they come and shuts the hole. In
   orbit, when NASA's model plants were pulled out, "nearly all liquid remains attached to the channel"
   ([Weislogel and others,
   2026](https://ntrs.nasa.gov/api/citations/20260000212/downloads/CR-20260000212_rev.pdf)).
4. **Change the pad.** Unclip the sloping door. Pull the wet pad out by its tab into a bowl (0.38 kg, 0.8
   lb), wipe the box, push a clean pad in. The box stays in the wall. The pump rests while the door is off.
   The other plants do not notice.
5. **The box itself** comes out only for a deep clean: empty, 0.23 kg (0.5 lb), straight forward past one
   soft click. Full it would weigh 0.9 kg (2 lb), too much for one weak hand, so nothing ever asks for that.

**A cut plant without weight** floats off, and so do its crumbs. So a clear bag clips to the collar round
the plant before anything is cut, and the snips are used through it. The fan carries small bits to a mesh at
its inlet. On Earth the same bag is just a tidy way to harvest.

**A large plant is never lifted.** We guess 1 to 2 kg (2 to 4 lb), and will weigh one. It is picked where it
stands, then cut up into the bag. The cup and root come last, at about 0.4 kg (0.9 lb).

### 3.9 Considered and set aside

**Boxes hung on nine poles**, the version before this one. The honest price of the bricks against it (ours):

| | **Stacked bricks** | Boxes hung on poles |
|---|---|---|
| Plastic, one turn and three | 6.8 and 17.3 kg (15 and 38 lb) | **3.3 and 8.7 kg (7 and 19 lb)** |
| Printing day and night, 0.6 mm high-flow to 0.4 mm nozzle | 4 to 9 days, and 11 to 22 | **2 to 4 days, and 5 to 11** |
| Weight, three turns, tank full | 89 kg (196 lb) | 81 kg (179 lb) |
| What the plastic feels | **Squeezed, straight down** | Hooks bent all day, every day |
| Not printed | A strap with a spring, a stand | Nine matching straight poles, a stand |
| Taking one plant out | Any one, any time | The same |
| One part cracks | **A printed frame slides into the opening and takes the load.** To change the brick itself, up to 26 of 54 come off first | **Unhook that one** |
| Adding the third turn | A helper takes the stack down | **It hooks on underneath** |
| Joints that can hold slime | All round 54 bricks | **Few** |
| Tubes and cable | **Hidden inside** | In a strip behind the boxes |

- **The poles win** on plastic, time, repair and cleaning. **The bricks win** on having no hooks to bend,
  needing no matching poles, and hiding everything.
- **Are the bricks sturdier? Than wooden poles, yes. Than steel ones, hardly** (ours, three turns, slack
  left out). A 50 N (11 lbf) push at the top bends the brick wall about 1 mm (0.04 in), nine 22 mm (0.9 in)
  wooden poles 3 to 12 mm (0.1 to 0.5 in), and nine steel tubes of that size about as little as the bricks.
  The hooks are what the bricks really get rid of. Tipping is about the same, because the stand and the
  water decide it.
- **The best mix is the one chosen:** bricks take the push, one strap takes the pull. Hanging boxes on a
  brick wall would only bring the hooks back.
- **Settled 2026-12-23: bricks.**

Also set aside:

- **A spiral that turns.** Without weight it would push the person round instead, and on Earth its ring of
  balls was the least proven part. Now the person, or the lamps, go round.
- **A C that wraps round the person, plants facing in.** Plants that face in grow towards each other and
  close the gaps the light comes through. Facing out they fan apart, from 216 mm at the boxes to 328 mm at
  the tips.
- **A staircase of open pools.** For a home that never leaves the ground it is better in some ways: less
  plastic, no pads to change, and wide channels a brush can clean. But water only stays in a pool if it has
  weight, and it slops when bumped.
- **A narrow tower of drawers.** The half spiral now does its job.
- **Mist.** Fine drops have to be caught where nothing falls, and on Earth it is the least forgiving way to
  feed a plant (section 4).

### 3.10 What must be proved first, smallest first, all on Earth

| # | Piece | Print time (2 to 4 sliced, the rest ours) | It passes when |
|---|---|---|---|
| 1 | **The pad.** Nothing is printed: felts and sponges from around the house | none | It holds 0.35 L (12 fl oz). Turned on its side and upside down for a day it drips nothing. A lettuce root likes it |
| 2 | **The peg**: a socket ring, three collars, a plug | 2 to 5 h | One weak hand clicks it in and out at 10 N (2.2 lbf) or less. No light passes the plug |
| 3 | **The click**: two wall corners and the pieces that grip them. It also picks the gap this printer needs, 0.2 to 0.5 mm | 2 to 4 h | On and off 200 times, dry and wet, at 10 N or less. Then it still holds the weight of a brick hanging from it. Keep it, and try again after 6 and 12 months: PETG grows brittle (section 6) |
| 4 | **Three bricks and two packers**: two tall bricks, a short one across them, a packer under the higher tall brick and one on top to make it level. Water bottles on that, low down where nobody rests | 9 to 17 h | 20 kg (44 lb) and no more, over twice what a short brick carries in a full tower, for a week. No crack, and less than 0.5 mm (0.02 in) shorter |
| 5 | **One box with its door**, in a brick from piece 4, with the bottles still on | 3 to 7 h | It slides in and out at 10 N or less. The hole is low enough that the cup's foot touches the pad, although the collar holds the cup 17.6 mm (0.7 in) out. Fingers reach both tabs. Full, it leaves dry paper dry for 48 h, upright, sideways and upside down |
| 6 | **Three boxes growing**: one upright, one on its side, one upside down, each lit from its own front, five weeks | 7 to 15 h more | The three lettuces weigh within a fifth of each other. **If so, gravity is not doing the work.** On its side is a harder test than no weight at all |
| 7 | **One full turn of bricks**, strapped to its stand, 5 L in the tank, sandbags for plants | 3 to 5 days | A 50 N (11 lbf) pull at the top opens no seam and lifts no foot. The same with any three boxes out. Never tested by a person leaning on it |
| 8 | **Feeding**: boxes at the lowest, middle and highest places | none more | None runs dry, none floods, and the spare water comes back from each. The bricks round them stay dry |
| 9 | **Light and air**: the turn with paper balls as grown plants | none more | A phone's light meter agrees with section 3.4 within a quarter. A thread moves at every ball |

**The strength of the joint: enough on paper, not yet in plastic.** The three bricks of piece 4 were
modelled as one joined piece, with 20 kg (44 lb) on top for 1,000 hours, about six weeks. The first version
reached about 2 where we want 3, so the bricks were drawn again. This is the second version, and the middle
collar of the three by itself:

| The estimate | What it says | What we want |
|---|---|---|
| Bricks: how far they move | 0.36 mm (0.014 in) | under 0.5 mm (0.02 in) |
| **Bricks: before a wall buckles** | **3.5 times that load.** 4.5 if the top is held level | 3 times |
| Bricks: strength | 12.8 times what that load needs. 9.2 if the top is held level | 3 times |
| Bricks: a sideways push of 2 kg (4.4 lb) | 4.7 times | 3 times |
| Bricks: the 8.7 kg (19 lb) at the bottom of a full tower, before a wall buckles | 8 times | 3 times |
| Collar: a tug of 2.5 kg (5.5 lb) | 3.5 times | 2 times |
| **Collar: the same pull for six weeks** | **1.6 times** | 2 times |

- **The limit is now a wall bending out of line**, not a corner breaking. So look along the walls every day
  of the test. If a back corner sits badly, the estimate is still 3.4 to 3.5.
- **Two things are left before a second turn goes on: the real 20 kg test (piece 4), and a look from someone
  who knows structures.**
- **In a full tower a brick carries less than half of the test's load, but for years, not six weeks**, and
  somebody will bump it. The strap stays at its full pull all the same: it is what holds against that bump.
- **The collar matters most upside down**, where the plant hangs from it all day. A lettuce is only 0.3 kg
  (0.66 lb). A large plant is not cleared for that yet.
- **An estimate is not a test.** The model has no gaps in its joints. Real ones do, and a real print is
  weaker in places.

**What cannot be proved here:**

- **How water spreads in a pad over weeks with no weight at all.** Upside down is a good hint, not a proof:
  NASA's filling fault showed in orbit "but not at 1g".
- **Bubbles.** On Earth they rise out of the tubes by themselves.
- **Still air.** On Earth warm air always moves a little, so a stopped fan never looks as bad as it is.
- **Where loose drops and crumbs go** when a cup is swapped.
- **How roots find the pad** when there is no down.

### 3.11 The joints as data, so anyone can add a part

Two joints, one for cups and one for bricks, make the whole system, and both are rows in a file
([infinite-of-x.md](infinite-of-x.md)). The shape of `data/real_towers/joint.ron`:

```ron
(
    joints: [
        ( id: "peg_1", hole_mm: 80.0, ring_mm: 89.0, lip_above_door_mm: 17.6, tabs_apart_mm: 99.0, tilt_deg: 45.0,
          release: Squeeze, release_max_n: 10.0, hold_kg: 2.5 ),
        ( id: "brick_1", tall_mm: 140.0, short_mm: 110.0, step_mm: 27.7778, shift_places: 0.5, click_max_n: 10.0, strap_n: 400.0 ),
    ],
    spirals: [
        ( id: "open_610", form: Full, across_mm: 610.0, rise_per_turn_mm: 250.0, places_per_turn: 9, max_turns: 3 ),
        ( id: "wall_610", form: Half, across_mm: 610.0, rise_per_turn_mm: 250.0, places_per_turn: 4, max_turns: 3 ),
    ],
    outlets: [
        ( id: "drip_gap", needs_weight: true ),
        ( id: "sealed_suction", needs_weight: false, suction_kpa: 1.0 ),
    ],
)
```

- **A peg is a row** in `modules.ron`. Its `needs_mm` is how the app knows which neighbours to plug. A
  stranger's peg needs only that row and a print file.
- **A design is a map of the board**, turn by turn and column by column. The app draws the same map, and the
  game builds its tower from it.

## 4. How the plants are fed

| | Still water (Kratky) | **Damp pad, topped up by a pump (this tower)** | Staircase of pools (set aside) | Mist (aeroponic) |
|---|---|---|---|---|
| Works without weight | No | **It should. Section 3.10 is the test** | No | Yes, if the drops are caught |
| Moving parts | None | One small pump (two without weight), a slow fan | One pump | Pump, fine nozzles, a fast timer |
| Pump or power stops | Nothing happens | **33 to 60 hours** for a lettuce (ours) | 40 to 72 hours | Roots dry in 1 to 2 hours (practice) |
| Bumped | It can slop | Nothing spills | It slops | Nothing spills |
| Cleaning | The box, after each crop or up to every third | One pad and box per harvest. The tank every 6 to 7 weeks | One tray per harvest | Nozzles, chamber, tank |
| Main weakness | Low and flat, not a tower | Pads to change, small drippers that can block, and we found no record of lettuces grown in just this way | Only on Earth | Unforgiving. Makes breathable droplets |

What the sources say:

- **Still water works, and asks for nothing.** The University of Hawaii: "The entire crop of lettuce is
  grown with a single initial application of water and nutrients. Electricity and pumps are not needed."
  ([Kratky 2010](https://www.ctahr.hawaii.edu/oc/freepubs/pdf/vc-1.pdf)).
- **Without stored water, a power cut kills.** The University of Minnesota on pumped systems: "the plants
  cannot access water, and they can dry out quickly"
  ([UMN](https://extension.umn.edu/how/small-scale-hydroponics)). Oregon State on thin-film channels: pump
  failure "can lead to immediate plant wilting" ([EM
  9457](https://extension.oregonstate.edu/catalog/pub/em9457)). The damp pad under each plant is our answer.
  Oregon State describes the same trick in buckets: outlets raised "to create a minimum reservoir within the
  bucket" ([EM 9456](https://extension.oregonstate.edu/catalog/pub/em-9456-hydro-hints-buckets)).
- **Mist did not grow more lettuce.** In a direct comparison it grew more root, but "the greater root growth
  did not lead to greater shoot growth": shoots of 37.8 g against 88.8 g, and 50.9 g against 96.1 g, in
  still-fed hydroponics ([Li and others, 2018](https://www.mdpi.com/2311-7524/4/4/35)). One study, one mist
  timing, but it is the reverse of the usual claim.

**So the answer, plainly: the easiest and most forgiving way to start is not aeroponic, and it is not even a
tower.** It is a still-water box. The easiest *tower* that also works without weight is one turn of his
spiral, with a damp pad under every plant.

**Mist can still come later**, as a spray door on the same box. The pad stays underneath, so a blocked
nozzle is a nuisance and not a dead plant. It is never for someone with weak lungs or a weak immune system
without a doctor's word (section 8.4).

## 5. Handling

### 5.1 What is lifted, and what never is

| Thing | Weight | Who, how |
|---|---|---|
| Lettuce in its cup | 0.3 kg (0.66 lb) | One hand, sitting |
| A wet pad | 0.38 kg (0.8 lb) | One hand, sitting, straight into a bowl |
| An empty box and door | 0.23 kg (0.5 lb) | One hand, only for a deep clean |
| Large plant | 1 to 2 kg (2 to 4 lb), a guess | **Not lifted.** Picked, then cut up where it stands |
| Pump, by its handle | about 0.5 kg (1.1 lb) | One hand |
| One brick | 0.15 to 0.18 kg (0.3 to 0.4 lb) | A helper, when the tower is built or changed |
| Stand, cap and light ring | 1 to 8 kg (2 to 18 lb) | A helper, once |
| **Full tank** | 40 kg (88 lb) | **Nobody, ever.** It is filled and emptied where it stands |

Our limit is **0.5 kg (1.1 lb) for a one-hand job**. The UK's filter for seated lifting is 3 kg for women
and 5 kg for men with two hands ([HSE](https://www.hse.gov.uk/pubns/indg143.pdf)), and that filter is for
healthy workers.

- **Emptying:** the tower's own pump sends the water through a hose to a sink. No bending, no carrying.
- **Nothing is done at floor level.** The stand, bricks, strap and ceiling hooks are set once, by a helper.
- **Washing and planting:** a table 710 to 865 mm (28 to 34 in) high suits a wheelchair ([ADA,
  902.3](https://www.access-board.gov/files/ada/ADA-Standards.pdf)). A tray across the bed works for
  planting.

### 5.2 Minutes a week

Our estimates, to be timed with a real person at rungs 3 and 4:

| Job | One turn (9) | Two turns (18) | Three turns (27) |
|---|---|---|---|
| Look round it (or read the app) | 4 | 4 | 5 |
| Top up the tank | 2 | 4 | 5 |
| Check acidity with drops | 3 | 3 | 3 |
| Harvest, change the pad, plant the next: 8 minutes each | 14 | 29 | 43 |
| **Total minutes a week** | **about 25** | **about 40** | **about 55** |

Every 6 to 7 weeks the tank, pump and tubes are rinsed, about 40 minutes. **That is the one job to keep for
a helper.** It can wait a week or two if nobody comes. One turn may be the right size for good, and plugs
cost nothing: the tower can shrink for a bad month and grow back.

## 6. Printing it

**Weights and times.** The bricks and the collar are sliced in PrusaSlicer 2.9.6, with Prusa's own settings
for its XL printers and ordinary PETG. The box and door are sliced as plain stand-ins of the planned size.
The feet, cap, light ring and clips are not drawn yet, so they are counted at the bricks' pace (ours). A
slower printer takes longer. **Every part fits a 180 mm (7 in) print bed, and none needs supports.**

| What | Plastic | 0.4 mm nozzle | 0.6 mm | 0.6 mm high-flow |
|---|---|---|---|---|
| **A tall brick and a short one** | 0.34 kg (0.7 lb) | 10.4 h | 6.7 h | 5.2 h |
| Box and door | 0.23 kg (0.5 lb) | 6.2 h | 4.1 h | 2.5 h |
| Collar | 0.02 kg (0.05 lb) | 0.8 h | 0.6 h | 0.5 h |
| **One place, complete** | **0.59 kg (1.3 lb)** | **17 h** | **11 h** | **8 h** |
| Feet, cap, light ring, clips | about 1.5 kg (3.3 lb) | 51 h | 30 h | 23 h |
| **One turn, 9 places** | **6.8 kg (15 lb)** | **9 days** | **6 days** | **4 days** |
| Two turns, 18 places | 12 kg (27 lb) | 16 days | 10 days | 8 days |
| Three turns, 27 places | 17.3 kg (38 lb) | 22 days | 15 days | 11 days |

The cup itself is any common 3 inch net cup, or a printed one, 0.02 kg (0.05 lb) more. The weights are for a
0.6 mm nozzle. A 0.4 mm one uses about 7% less. "Days" means day and night. Feet and posts cut from wood
save about a day.

For comparison, a published four-plant printed module weighs 216 g and a whole single tower about 2 kg
([Shaw and others, 2026](https://journals.plos.org/plosone/article?id=10.1371/journal.pone.0346497)). With
its 12 plants it uses less than a quarter as much plastic for each plant as one turn of ours. Its plants
share water that falls through the middle, so it cannot leave Earth.

**Will a printed box hold water?** It only has to stop a damp pad weeping. Prusa found "PETG leaked really
quickly through the seams and contact points between perimeters and solid infill" ([Prusa
blog](https://blog.prusa3d.com/watertight-3d-printing-part-2_53638/)). PLA cylinders were tight at 96 to
102% flow with wall lines of 0.64 mm or more ([Irimia and others,
2025](https://reference-global.com/download/article/10.2478/bipcm-2025-0023.pdf)). So the bottom 40 mm (1.6
in) is solid and 2 mm (0.08 in) thick. If three tries fail, a small ready-made food tub sits inside.

**How it joins:** section 3.1. No glue, and no tools for the bricks, boxes, tubes and cable. The stand needs
ordinary tools once.

**Material.**

| | Good for | Against |
|---|---|---|
| **PETG** | The choice. It "does not shrink or warp" ([Prusa](https://help.prusa3d.com/article/petg_2059)), so it prints in the open. Printed PETG lost no strength in 100 h of strong UV, 100 h at 55 °C (131 °F) in full damp, or 98 days outdoors ([Materials, 2023](https://www.mdpi.com/1996-1944/16/8/3268)) | Leaks if badly printed (above). **Grows brittle**, in one study after the equivalent of a year at 25 °C ([Yost and others, 2025](https://pubs.rsc.org/en/content/articlelanding/2025/lp/d5lp00045a), read in summary only). Another study, also read only in summary, found 36% of its strength gone after a day of harsh UV-B ([2021](https://pmc.ncbi.nlm.nih.gov/articles/PMC8659210)). Grow lamps give almost none of that (practice). Clicks bend only a little, and the ones used every week are small parts that can be replaced |
| PLA | Test pieces | "Low UV and temperature resistance" ([Prusa](https://help.prusa3d.com/article/pla_2062)). It can sag by a warm window |
| ASA | Outdoors in sun. In that same test it did no better than PETG | "Potentially dangerous fumes (styrene)", "significant warping", and it wants an enclosure ([Prusa](https://help.prusa3d.com/article/asa_1809)). Never print it in the room where someone rests |
| TPU | The soft seals only (section 6.1) | Slow, and must be printed dry |
| Nylon, polycarbonate | Nothing here needs them | Nylon drinks water. Polycarbonate wants a hot, closed printer (practice) |

**Boxes and tubes: a dark or fully opaque colour**, because light on wet roots grows algae. **Bricks: white
is better.** They stay dry, and white throws light back at the leaves.

**Food contact: what is known and not known.**

- Known: the grooves between layers "are a seedbed for bacteria as they are almost impossible to clean
  properly", and Prusa does not recommend printed food containers
  ([Prusa](https://help.prusa3d.com/article/food-safe-prints_112313)). "The standard brass nozzle is not
  considered food-safe, as it wears out." Prusa names stainless steel or titanium instead. The fast
  high-flow nozzles we found are brass or hardened steel, so with those the ready-made tub below is the
  careful choice.
- In our favour: the leaves people eat never touch the plastic. Roots and water do.
- The USDA-funded team ran its parts for two years and reports "minimal wear, signs of damage, or biofilm
  accumulation". They also say long-term food safety is not proven and that shed plastic is unstudied.
- Not found: any official study of what printed PETG gives off into plant water over years.
- So we say so on the page, and offer a way out: a ready-made food tub inside the printed box.

**Never printed:** the tank, the stand, the strap and its spring, the feed tubes under pressure, anything
carrying mains power, a lamp's housing or power supply, and the wall or ceiling fixings.

### 6.1 On a 360 mm bed with five toolheads

The first tower is printed on an Original Prusa XL with five toolheads. Its newer form, the XL+, takes
prints 360 mm (14 in) each way and nozzles from 0.25 to 0.8 mm
([Prusa](https://www.prusa3d.com/product/original-prusa-xl-5-toolhead-3d-printer/)). **The bricks stay
exactly the same, so a tower started here can be finished on a small printer.**

**One turn is eleven plates** with high-flow 0.6 mm nozzles. Plates 1 to 7 and 11 are sliced, with the
stand-ins for the box and door. Plates 8 to 10 are ours:

| Plate | Plastic | What is on it | Weight | Hours |
|---|---|---|---|---|
| 1 | White | 6 tall bricks | 0.93 kg (2 lb) | 14 |
| 2 | White | 3 tall bricks, 1 short | 0.65 kg (1.4 lb) | 10 |
| 3 and 4 | White | 4 short bricks on each | 0.73 kg (1.6 lb) each | 11 each |
| 5 and 6 | Black, white, soft | 4 boxes and 2 doors on each | 0.85 kg (1.9 lb) each | 10 each |
| 7 | Black, white, soft | 1 box, 5 doors | 0.4 kg (0.9 lb) | 7 |
| 8 | Any | 6 feet, joined in pairs | 0.4 kg (0.9 lb) | 6 |
| 9 | Any | 3 feet, clips, light ring joints | 0.55 kg (1.2 lb) | 9 |
| 10 | Any | The cap with its nine posts, in one piece | 0.55 kg (1.2 lb) | 9 |
| 11 | Any | 9 collars | 0.2 kg (0.4 lb) | 3 |
| **All** | | | **6.8 kg (15 lb)** | **about 100: just over 4 days nonstop, or eleven days at a plate a day** |

- **No plate needs more than one 1 kg spool**, but the first takes nearly all of one.
- **Worth joining:** the cap and its posts, because the strap pulls on them and one piece has no joints to
  open. And the feet in pairs, because the lowest seams carry the most.
- **Kept small:** bricks, boxes, doors, cups and clips. A joined brick would be one that small printers
  cannot make. Any joined part keeps the outline of the small parts it replaces, so both kinds fit the same
  tower. The stand stays timber: its top is too wide for this bed too.

**The nozzle: 0.6 mm, in all five heads.** Prusa calls mixing sizes "an experimental workflow"
([Prusa](https://help.prusa3d.com/article/experimental-printing-with-different-nozzle-diameters_821176)).

| Nozzle, layer | One turn, nonstop | Three turns | Strength across the layers (a PLA study) |
|---|---|---|---|
| 0.4 mm standard, 0.2 mm | 8.8 days | 22 days | 50.8 MPa |
| 0.4 mm high-flow, 0.2 mm | 6.6 days | 17 days | the same |
| 0.6 mm standard, 0.3 mm | 5.7 days | 15 days | 50.5 MPa |
| **0.6 mm high-flow, 0.3 mm** | **4.2 days** | **11 days** | **the same** |
| 0.8 mm high-flow, 0.4 mm | 3.5 days | 9 days | 48.1 MPa |

- **How the times were worked out:** sliced at each size in PrusaSlicer 2.9.6, with [Prusa's own settings
  for the
  XL+](https://github.com/prusa3d/PrusaSlicer-settings-prusa-fff/blob/main/PrusaResearch/2.5.20.ini), as in
  the table above. Our own sums, made before slicing, were right at 0.4 mm but 13 to 20% too short at 0.6
  mm, so trust the slicer.
- **One turn of bricks alone takes 46.5 h** and 3 kg (6.7 lb) at high-flow 0.6 mm. The printer could melt 27
  mm3 a second and averages about 15, because the walls are thin.
- **Strength is not lost** while the layer stays at half the nozzle ([Kuznetsov and others,
  2018](https://www.mdpi.com/2073-4360/10/3/313)). We found no such figures for PETG.
- **The box gains.** Its lines are 0.68 mm wide, over the 0.64 mm that tested tight above. A 0.4 mm nozzle
  lays 0.45 mm lines unless it is told to go wider.
- **The click sets the upper limit.** With 0.8 mm the layers are about as coarse as the click itself (ours).
  No lip or rib should be thinner than 1.4 mm (0.055 in), two lines, so that 0.4 and 0.6 mm nozzles can both
  make it.

**What five heads are good for.** A change of plastic between layers costs one swap. Inside a layer it costs
two on every layer, 5 to 12 seconds each ([one review](https://filamino.com/blog/prusa-xl-review); Prusa
gives no figure).

| Idea | Does it earn its place? |
|---|---|
| **Soft TPU seal round the door, and the slit ring in its socket** | **Yes.** About 20 minutes and 5 g a door, printed last on the flat door |
| **Door white outside, black behind** | **Yes, nearly free.** It is printed face down: three white layers, then black. Its number goes in the same layers |
| Whole box black inside and white outside | No. About 830 swaps a plate, 1 to 3 hours and 40 g wasted. A plain black box keeps light out, and the white bricks and doors throw it back |
| Soft drip edge | No. A sharp hard edge sheds drops as well |
| Supports in another plastic | Not needed by any part here. For someone's odd peg, PLA under PETG: Prusa tested it "with success" ([Prusa](https://help.prusa3d.com/article/combining-materials-xl_498103)). PVA dissolves in water, so never in a box |
| Raised marks for fingers | Yes, but in the same plastic. A finger does not see colour |

So: one head white PETG, one black PETG, one TPU, two spare.

**Does TPU hold to PETG? Flat, badly. Overlapped, well.** In one test a plain joint broke at the joint, and
a 2 mm (0.08 in) overlap raised its strength by 202% ([Biomimetics,
2022](https://www.mdpi.com/2313-7673/7/4/170)). We found no figure in MPa. So the seal sits in a groove that
grips it from both sides, and goes on last, because soft layers "can be moved around by the rigid filament
printing on top of them" (Prusa). **With one head, print the ring alone and press it into the same groove.**
Use a polyether TPU: the polyester kind is poor against water and microbes ([Wikipedia's
table](https://en.wikipedia.org/wiki/Thermoplastic_polyurethane)).

## 7. Water, feeding, light and harvest

### 7.1 Water

- A lettuce uses about 3 to 4 L (0.8 to 1 gal) by the time it weighs 200 g ([Kratky
  2009](https://www.ctahr.hawaii.edu/Hawaii/downloads/Three_Non-circulating_Hydroponic_Methods_for_Growing_lettuce.pdf)).
  Spread over five weeks that is 0.1 L (3.4 fl oz) a day on average (ours). A grown one drinks more: a NASA
  chamber measured about 4 L per square metre a day at harvest (Wheeler and others, 1994, read in summary
  only), about 0.15 L for each grown plant. Our own crop data says 0.18 L.
- **Nine lettuces: 0.9 L (30 fl oz) a day, up to 1.3 to 1.6 L (44 to 55 fl oz) when all are grown.** Three
  turns: 2.7 L (0.7 gal), up to 4 to 4.9 L (1.1 to 1.3 gal).
- **One full-size kale drinks as much as five to nine lettuces**, 0.9 L (30 fl oz) a day in our crop data.
- **A 40 L (10.6 gal) tank, used down to 5 L, lasts one turn 3 to 5 weeks, two turns 11 to 19 days and three
  turns 7 to 13 days** (ours). The last 5 L stay as weight, and keep the pump wet.
- **If the pump stops, we promise a lettuce 24 hours** until the test at rung 3 shows more, and a large
  plant 8.
- The pump runs four times by day and rests at night (section 3.5).

### 7.2 Feeding

- **Strength** (EC): 1.2 to 1.8 mS/cm for lettuce ([Oklahoma State
  HLA-6722](https://extension.okstate.edu/fact-sheets/electrical-conductivity-and-ph-guide-for-hydroponics.html)).
  In practice, about 1.25 g of complete dry plant food per litre (5 g in 4 L, Kratky), so roughly 8 g (0.3
  oz) a week for one turn and 24 g (0.85 oz) for three (ours). A helper can weigh out a month of small
  packets in one go.
- **Acidity** (pH): aim for 6.0, and anywhere from 5.5 to 6.5 is fine for leafy plants (Kratky; Oklahoma
  State gives 6.0 to 7.0 for lettuce).
- **Drops, not a probe, to begin with.** Hawaii warns that a bad meter "can wrongly direct a grower to alter
  the pH of the growing solution, with disastrous results", and calls a drop kit "good enough for most
  growers and hobbyists".
- **No machine doses acid.** A stuck valve would kill the plants and leave a strong acid beside a bed. A
  person does it, or nobody does.
- **Plants that share a tank must like the same water.** Lettuce, basil and pak choi get along. Spinach and
  parsley want it stronger, and tomatoes much stronger (2.0 to 4.0 mS/cm).
- No compost tea and no manure in water that feeds raw salad.

### 7.3 Light

- Lettuce needs about 12 mol of light per square metre a day in still room air. More only helps with a fan:
  "Without the air flow, we were not able to go over 12 mol/m2/d."
  ([Cornell](https://cpb-us-e1.wpmucdn.com/blogs.cornell.edu/dist/8/8824/files/2019/06/Cornell-CEA-Lettuce-Handbook-.pdf)).
  Our findings agree:
  [2026-09-26-crop-daily-light-integrals.md](../reference/findings/2026-09-26-crop-daily-light-integrals.md).
- **Power (ours).** Light traced as in section 3.4, lamps at 2.5 µmol/J (the least the [DesignLights
  Consortium](https://designlights.org/our-work/horticultural-lighting/technical-requirements/hort-v4-0/)
  lists), 12 mol a day on every plant. "Aimed" means the printed shade narrows the beam to about 60 degrees.
  An ordinary white bulb needs about 1.7 times as much. The pump and fan add about 0.1 kWh a day.

| Under lamps only, 16 hours a day | Bare strips | **Aimed** | Aimed, a year | At 0.20 a kWh, a year |
|---|---|---|---|---|
| **One turn, 9 places** | 120 W, 1.9 kWh a day | **81 W, 1.3 kWh a day** | 475 kWh | about 95 |
| Two turns, 18 places | 153 W, 2.4 kWh | 113 W, 1.8 kWh | 660 kWh | about 130 |
| Three turns, 27 places | 194 W, 3.1 kWh | 150 W, 2.4 kWh | 875 kWh | about 175 |

- **One turn wastes the most light**, because so much passes over and under a single band. For each plant it
  uses about 60% more than three turns do.
- All of that power ends as heat in the room. Welcome in winter, not in July.
- **For the person:** the eight dark hours are set to their sleep. How the lamps hang, and what a window
  adds, is in section 3.6.

### 7.4 What it really gives

- A lettuce is ready in five weeks. At 150 g (5 oz) a head and 70% eaten (ours; a serving of raw leaves is
  "2 cups (60 grams)", [MedlinePlus](https://medlineplus.gov/ency/article/002093.htm)):

| All lettuce | Heads a week | Eaten a week | Bowls a week | Servings a day | Food energy a day |
|---|---|---|---|---|---|
| **One turn, 9 places** | **1.8** | **190 g (7 oz)** | **about 3** | **0.5** | **4 kcal** |
| Two turns, 18 places | 3.6 | 380 g (13 oz) | about 6 | 0.9 | 8 kcal |
| Three turns, 27 places | 5.4 | 570 g (20 oz) | about 9 | 1.3 | 12 kcal |

- So three turns keep **one person** in fresh salad every day. It is almost no food energy: lettuce has 15
  kcal per 100 g (`data/food/crop_nutrition.ron`).
- Herbs earn their place better: a few leaves change a meal. Picking outer leaves and letting the plant grow
  on gives more. Minnesota says leaf lettuce and herbs can be cut three to five times. Not counted above.
- It costs about 20 to 35 kWh per kg of lettuce under lamps (ours). A published estimate for hydroponic
  lettuce is 25: 90,000 kJ/kg, 82 times the field's ([Barbosa and others,
  2015](https://pmc.ncbi.nlm.nih.gov/articles/PMC4483736/)). The gain is freshness, trust and something
  green in the room, not energy.

## 8. Safety

### 8.1 Electricity near water

- **Nothing on the tower is above 24 V DC.** The US code's low-voltage limit for water contact is 30 V for
  steady DC (NEC 680.2, read in [IAEI
  Magazine](https://iaeimagazine.org/2013/septemberoctober-2013/fountains-and-reflection-pools/)).
- **The power supply is a certified ready-made one, high on the wall side, never under the tower.** Its cord
  hangs in a loop below the socket, so drips fall off.
- **The socket has shock protection**: a GFCI, which trips at "as little as 0.006 amperes"
  ([CPSC](https://www.cpsc.gov/s3fs-public/099_0.pdf)), or an RCD of "no more than 30 mA"
  ([HSE](https://www.hse.gov.uk/electricity/faq.htm)). Plug-in ones exist. Press its test button monthly.
- **Not sure about a socket, or it trips twice? Ask an electrician.** See [electricity and how it
  flows](../user/skills/electricity_and_how_it_flows.md) and [where your electrical work
  stops](../user/skills/where_your_electrical_work_stops.md).

### 8.2 Leaks and the floor

- Tipping, the clear way round, the cable and bumps are in section 3.7.
- **Hardly any water is loose above the tank.** Each box's water is held in its pad, and spare water runs
  back in a closed tube. Nine boxes together hold 3 L (0.8 gal).
- **The feed tubes are under pressure, so a split one squirts.** So they lie inside the hollow wall, over a
  tray that drains to the tank, the pump runs only minutes a day, and the leak pad stops it.
- **The worst case is a split tank**, up to 40 L (10.6 gal) on the floor. It is a low box inside a tray.
- **The filling hose is never left running alone.** The float valve is a second defence, not the first.
- **Weight:** 89 kg (196 lb) with three turns, about one adult, on a stand of 0.64 m2 (6.8 ft2). That is
  1.37 kPa (29 lb/ft2). Homes are designed for 1.44 kPa (30 lb/ft2) in bedrooms and 1.92 kPa (40 lb/ft2)
  elsewhere (IRC table R301.5, in [Washington's
  code](https://lawfilesext.leg.wa.gov/Law/WACArchive/2024/pdf/WAC%20%2051%20-%2051%20%20CHAPTER/WAC%20%2051%20-%2051%20-0301.pdf)).
  Several towers together, or an old floor, is a question for a builder.

### 8.3 Damp and mould

**Nearly all the water the plants drink goes into the room's air** (practice).

| Places planted with lettuce | Water a day | A closed bedroom, 30 m3 (1,060 ft3) | The same room, window ajar or fan on | A large room, 100 m3 (3,500 ft3) |
|---|---|---|---|---|
| **4** | 0.4 L | **about 6 points, 10 when all are grown** | 3 to 5 | 2 to 3 |
| **9, one turn** | 0.9 L | 14 to 22 | **7 to 11** | 5 to 6 |
| 12, a full half spiral | 1.2 L | 19 to 29 | 10 to 14 | 6 to 9 |
| 18, two turns | 1.8 L | 29 to 43 | 14 to 22 | **9 to 13** |
| 27, three turns | 2.7 L | 43 to 65: water runs down the walls | 22 to 32 | 14 to 19 |

(Points of relative humidity added, ours. Air changing once every two hours, or once an hour with the window
ajar, at 20 °C, 68 °F. Real rooms do better or worse.) The US EPA says to stay "below 60 percent (ideally
between 30 and 50 percent)" ([EPA](https://www.epa.gov/mold/brief-guide-mold-moisture-and-your-home)). So:

- **Closed bedroom: 4 places planted, the rest plugged.**
- **Bedroom with a window ajar or a fan: 9 places.**
- **Two or three turns belong in a kitchen or a large living room, with a fan.** Never in the room someone
  sleeps in.
- **One full-size kale counts as five to nine lettuces.** It alone can add about 14 points to a closed
  bedroom.

The room's dampness is one of the first readings we show. See [ventilation, damp and
mould](../user/skills/ventilation_damp_and_mould.md). In a sealed home in space the same water is caught by
the home's own air dryer and drunk again.

### 8.4 Breathing: mist and Legionella

- Legionella bacteria grow best at 25 to 45 °C (77 to 113 °F) in standing water and slime, and reach people
  in droplets small enough to breathe. Most at risk: people over 50, smokers, and people with lung disease,
  weak immunity, diabetes, kidney or liver failure, or cancer
  ([CDC](https://www.cdc.gov/legionella/causes/index.html)).
- It has happened with food misting: an outbreak in 1989 was traced to a grocery store's mist machine
  ([CDC](https://www.cdc.gov/mmwr/preview/mmwrhtml/00001563.htm)).
- We found no study of Legionella in home hydroponic towers. That means nobody looked where we could see,
  not that it is safe.
- **So this tower keeps its water in damp pads inside closed boxes and makes no mist.** Water is kept under
  25 °C (77 °F), which lettuce wants too.
- **The spray door is not published until a dated finding is written** in `docs/reference/findings/`.
- **Anyone with weak lungs or a weak immune system asks their doctor before having any water-growing system
  in the room they sleep in.** CDC's hospital guidance keeps plants away from such patients
  ([CDC](https://www.cdc.gov/infection-control/hcp/environmental-control/environmental-services.html)).

### 8.5 Eating the leaves

- **Indoors is not automatically clean.** A 2021 Salmonella outbreak was traced to greens from an indoor
  hydroponic greenhouse
  ([FDA](https://www.fda.gov/food/outbreaks-foodborne-illness/factors-potentially-contributing-contamination-packaged-leafy-greens-implicated-outbreak-salmonella)).
- Wash hands before touching plants. Keep root water off the leaves. Rinse the leaves. Do not grow raw
  sprouts in it.
- With weak immunity, CDC says greens that are "washed and then cooked are safest"
  ([CDC](https://www.cdc.gov/food-safety/foods/weakened-immune-systems.html)).
- **On warfarin, keep vitamin K about the same every day**
  ([NIH](https://ods.od.nih.gov/factsheets/VitaminK-Consumer/)). Ask the doctor before eating many more
  greens. Ask too with kidney disease.

### 8.6 Cleaning

- Soap, a brush, a rinse. Then 1 tablespoon of household bleach in 1 gallon of water (15 mL in 3.8 L), and
  let it dry ([UMN](https://extension.umn.edu/how/small-scale-hydroponics)). Cool water only: hot water
  bends PETG.
- **The bottle that lowers pH is an acid. Acid and bleach together make a poisonous gas.** They are kept in
  different rooms, and never used on the same day. See [soap, lye and
  cleaning](../user/skills/soap_lye_and_cleaning.md).

## 9. Automation and monitoring

**Everything here is optional.** With no electronics the tower is a pump on a plain plug-in timer, a clear
strip in the tank to see the level, and a weekly reminder in HumanityOS. That is the simplified mode, and it
is complete. No AI is used anywhere in this plan.

### 9.1 Which readings matter

| Order | Reading | Why | Simplest way |
|---|---|---|---|
| 1 | **Water came back** | Every box is sent too much on purpose. So if none returns, something is wrong: a dead pump, an empty tank, a pulled plug, a split tube | A float where the return tube meets the tank |
| 1b | **The fan turns** | A help on Earth, vital without weight | The fan's own signal wire |
| 2 | **Water left in the tank** | The most common job | One float switch at 15 L (4 gal). Later a scale under the tank, which also shows how much the plants drink |
| 3 | **Leak on the floor** | Stops the pump | A pad |
| 4 | **Dampness and warmth of the room** | Mould, and the person's comfort | One small sensor |
| Later | One box's dampness | Finds a single blocked dripper, which reading 1 cannot see | A sensor in the pad, moved from place to place |
| 5 | Water temperature | Over 25 °C is bad for roots and good for germs | On the level stick |
| Later | Strength (EC) | Useful, slow to change | On the level stick |
| Later | Light | The timer already knows | A clip |
| Last | Acidity (pH) | Probes drift and need care. Drops are better at first | Drops, typed into the app |

"Pump running" is not on the list because it can lie: a pump can run with nothing reaching the plants.
Reading 1 tells the truth.

### 9.2 Open hardware and firmware compared

| Option | Publisher | Licence, as quoted | Fit |
|---|---|---|---|
| **ESPHome** | ESPHome, listed by the [Open Home Foundation](https://www.openhomefoundation.org/projects/) | "The C++/runtime codebase ... are published under the GPLv3 license. The python codebase and all other parts of this codebase are published under the MIT license." ([LICENSE](https://raw.githubusercontent.com/esphome/esphome/dev/LICENSE)) | **Best first choice.** A tower is one text file. Its web interface gives plain readings with no cloud |
| Tasmota | arendst | GPL-3.0 | Good for smart plugs. Less natural for our own rules |
| ESPEasy | letscontrolit | "either version 3 of the License, or (at your option) any later version" (GPL) | Works. Set up by hand in a web page |
| Mycodo | kizniche | GPL-3.0 | A whole growing system on a small Linux computer. More than one tower needs |
| Home Assistant | home-assistant | Apache-2.0 | A bridge for people who already run it. Never required |
| Our own, on esp-hal | esp-rs | MIT or Apache-2.0 | Smallest, all ours. Later, only if ESPHome gets in the way |

Boards: any small Wi-Fi board of the ESP32 kind. Some are open hardware. One example is Olimex's ESP32-POE:
"Hardware is released under Apache 2.0 License" ([README](https://github.com/OLIMEX/ESP32-POE)). The plan
never depends on one maker: boards are rows in `data/sensors/boards.ron`.

**A trap already found.** ESPHome restarts the board after 15 minutes when nothing is connected to it:
`reboot_timeout` is 15 minutes for both the network link and Wi-Fi
([ESPHome](https://esphome.io/components/wifi/)). A tower must not care whether HumanityOS is open. Our file
sets both to zero, and **the pump's timetable lives on the board and never waits for a network.**

### 9.3 How a reading reaches HumanityOS

- **HumanityOS asks; the board answers.** On the person's own network, by a plain local web request. Nothing
  leaves the home. Because the app never listens, Windows Firewall has nothing to ask.
- The board needs a password for anything beyond reading. ESPHome's `digest` sign-in "Sends only hashes,
  keeping the password off the network" ([ESPHome](https://esphome.io/components/web_server/)).
- **The open format:** the roadmap's sensor protocol should not be invented. [SenML, RFC
  8428](https://www.rfc-editor.org/rfc/rfc8428.txt) is an existing internet standard for exactly this: small
  JSON readings with names and units. We read SenML and ESPHome's own format, and any other maker's as a
  data row.
- **Setting it up is one button.** The board plugs into the computer by USB, HumanityOS writes the program
  and the Wi-Fi name onto it, and nobody types a command.
- **The phone and the website.** Two platform rules apply, and the screen says so: Android 17 makes an app
  ask permission before it may reach devices at home
  ([Android](https://developer.android.com/privacy-and-security/local-network-permission)), and Chrome asks
  before a website may ([Chrome](https://developer.chrome.com/blog/local-network-access)). So the computer
  at home reads the tower and passes readings to the person's other devices as sealed notes to themselves
  ([device-mesh.md](device-mesh.md)). The website shows those.

### 9.4 Warnings that come in time

Each is a row in `data/real_towers/warnings.ron`: a condition, plain words, and **one** thing to do. The app
works out the hours left from the pads and how fast the plants have been drinking.

| What happened | What the person reads | Time left |
|---|---|---|
| No water came back when expected | "The tower's pads were not topped up at 14:00. The lettuces are fine until about tomorrow evening. Check that the plug is in." | about a day |
| The same, with a large plant on the board | "The tower's pads were not topped up at 14:00. The kale needs water by about 22:00. Check that the plug is in." | about 8 hours |
| The fan stopped | On a floor: "The tower's fan has stopped. The plants are fine. Look at it this week." Without weight: "The tower's fan has stopped. The plants need moving air today." | days on a floor, hours without weight |
| Tank at 15 L | "The tower needs water in the next two days. Open the filling hose until it stops." | 2 to 4 days with three turns, a week with one |
| Tank at 5 L | "Fill the tower today." | 1 day, then the pump rests |
| Leak pad wet | "There is water on the floor by the tower. The pump has stopped. The plants are fine until tomorrow. Mind your step." | about a day |
| Room above 60% damp for 6 hours | "The room is getting damp. Open a window for a while." | days |
| A place's crop is ready, or its pad is old | "The lettuce at turn 1, column 4 is ready. Put in a clean pad when you pick it." | days |
| Water above 25 °C | "The tower's water is warm. Move the lamp back or shade the tank." | days |
| Nothing heard for an hour | "HumanityOS cannot see the tower. It keeps running by itself. Check it when you can." | not urgent |

Rules: no warning without something to do. Quiet hours are kept, because most of these can wait until
morning. Two cannot, and are told at once: water on the floor, and a stopped pump with a large plant on the
board. Without weight, a stopped fan makes three. With consent, the same line goes to one chosen helper as a
sealed message, so a person who cannot get up does not have to explain it.

## 10. In HumanityOS

### 10.1 Where it lives

**A tower is a thing in [Stuff](stuff.md), not a new page.** Its card **is the peg board**: the app's tile
grid, nine columns wide, one row for each turn, with a tile for every place showing what is growing and the
days to harvest. Putting a kale down dims the places it closes. Columns are numbered on the tower's cap, so
the app and the person mean the same place. One line at the top says "All well" or the one thing to do.
Below: water left in days, last run, room dampness. It is a real thing and sits with a person's real life;
the game's towers stay under Play ([two-realities.md](two-realities.md)).

### 10.2 What must work from bed

Everything in the app can be done one-handed from a phone: read the state, pause the pump, mark a place
harvested, ask a helper. Large targets and few words. Nothing that needs two fingers.

### 10.3 Data, not code

| File (planned) | Holds |
|---|---|
| `data/real_towers/joint.ron` | The joints, the sizes of spiral, and the outlets (section 3.11) |
| `data/real_towers/modules.ron` | Every part and peg: size, weight, print files, the room it needs, what it carries |
| `data/real_towers/designs.ron` | Towers as maps of the board, and their parts, each marked printed, scavenged, ready-made or homemade, with what works without it |
| `data/real_towers/crops.ron` | Which plants suit it, by id from `data/plants.csv`: spacing, light, strength, acidity, days |
| `data/real_towers/warnings.ron` | Section 9.4 |
| `data/sensors/kinds.ron` | Kinds of reading: name, unit, sensible range |
| `data/sensors/boards.ron` | Boards and how to read each |

Words go in `data/i18n/en.json`. The print files travel as a downloadable pack
([downloadable-packs.md](downloadable-packs.md)) and open in the app's model viewer
([model-viewer.md](model-viewer.md)). Native first; the website mirrors it.

### 10.4 One tower for the ship's rings and its still homes

On the ship the rings spin, so their homes have full weight. The discs, the still homes and the main hub
have none ([mothership-master-plan.md](mothership-master-plan.md), section 3.22). **One design file serves
both.** What changes:

| | With weight: a home on Earth, a ring | Without: a still home, the hub, a disc |
|---|---|---|
| Held by | Its weight, the strap, a wide stand | The strap, and a clamp at both ends |
| Spare water | Drips across a gap and runs down | A sealed cap, gentle suction, a bubble separator |
| Tank | A box | A soft bag |
| Fan | A help | Vital. Its alarm is as loud as the pump's |
| Turns | Up to three | As many as the room is long |
| Harvest | Bag if you like | Always in the bag |
| Bricks, box, pad, cup, lamps, spacing | **the same** | **the same** |

Once the real place works, the game gets this as a third tower. How it differs from the two there now:

| | Game towers now | The real one |
|---|---|---|
| Height | 1.9 and 2.4 m (6.2 and 7.9 ft) | about 1.3 m (4 ft 3 in) |
| Shape | A smooth spiral (`helix_turns`): 6 turns at 0.6 m (24 in) across, and 2.5 turns at 0.32 m (13 in) | A spiral of 1 to 3 turns, 0.61 m (24 in) across |
| Places | 50 | 9 to 27 |
| Cups | 76 mm (3 in) | The same 76 mm (3 in) |
| Feeding | Mist | Damp pads |
| Crops together | 32 varieties | Those that share one strength and acidity |
| Medicinal plants | Yes | No. Several interact with medicines |

The game's two may stay as the ship's own kind. Whether they should become honest about sharing one tank
among 32 crops is for [self-sufficiency.md](self-sufficiency.md).

## 11. The rungs

Each is useful alone and is checked before the next.

| Rung | What a person has | What HumanityOS needs | How we know it works |
|---|---|---|---|
| **0. The still-water box** | Two to four lettuces in the lid of a dark box. No printer, pump or power beyond a window or lamp. Filled once | A how-to with its timers. A "salad box" in Stuff with a harvest date and a reminder | Someone who never grew anything eats a salad from it in 6 to 7 weeks |
| **1. One place** | **The smallest true piece of the final tower:** a pad, a box with its door and a cup, standing in one tall brick. Watered by hand with a measured squeeze bottle | A how-to for each test piece, a place to record results, `joint.ron`, the print files as a pack | Section 3.10, pieces 1 to 5: the bricks carry twice their load, and dry paper stays dry whichever way up it is |
| **2. Three places, three ways up** | Three lettuces, one of them upside down | The test's page: weigh, photograph, compare | Piece 6: five weeks, within a fifth of each other |
| **3. One turn, in the open** | **Nine places on the full stand**, with pump, tank, five lamps and a fan | The tower's card in Stuff: the peg map, dates, weekly jobs. No electronics | Pieces 7 to 9. **Pump off for 24 h on purpose, no wilting, then 48.** Lifts and minutes measured against section 5 |
| **4. Two turns, then three** | 18, then 27 places, and big plants on top. For the third turn a helper rebuilds the stack on a lower stand | Planning the board: which neighbours a big plant closes, what drinks alike | **First, piece 4 has held 20 kg (44 lb) for a week, and someone who knows structures has looked** (section 3.10). Then the 50 N (11 lbf) pull at the new height. A kale's pad timed |
| **5. Watching** | Warnings on the phone before anything wilts. The screen box and its big pause button | Reading a board, sensor kinds, warnings, the watch duty in the base service, USB setup | Each warning is caused on purpose and must arrive with the right words and time |
| **6. Helping** | Pause and run from the app. A chosen helper gets the same line | Commands with a password; the sealed helper message; the scale under the tank | With HumanityOS shut for a week the tower runs unchanged |
| **7. More kinds** | The half spiral. Other people's pegs and sizes. The game's tower from the same file | Sharing of designs; the game mirror | A stranger's peg fits a tower it was never tried on |
| **8. Ready for no weight** | The sealed cap, the second pump, the bag tank and the bubble separator, on the same nine places | The `needs_weight` choice in the design file | The whole turn runs for five weeks lying on its side. The rest waits for someone in orbit |

- **Why one turn first:** it needs the same floor as three, but under half of the printing, about half of
  the power and a third of the damp, and every part of it stays in the bigger tower.
- **Anyone short of room, or who stays in bed, builds the half at rung 3 instead.** Rungs 0 to 2 are the
  same.
- If a person has no printer: rung 0 is complete without one. A library, school or neighbour with one can
  print a place in a day.

## 12. Other people's work, licences and patents

- **The closest design is Shaw and others, 2026**: printed, stackable, four plants a module. The paper is
  CC0, free for any use. **Its print files are not**: they carry the [CC BY-NC-SA
  4.0](https://creativecommons.org/licenses/by-nc-sa/4.0/) licence on [NIH
  3D](https://3d.nih.gov/entries/3DPX-021941), and "NC" (no commercial use) does not fit this project's
  licences. We learn from the paper and draw every part ourselves.
- **Printed towers with bayonet joints already exist** on model sites. We could not read their pages or
  licences, so nothing is taken from them.
- **Patents found so far** (Google Patents; its status line is an assumption, not a legal conclusion, and
  neither is this):

| Patent | About | Status shown |
|---|---|---|
| US 12,096,728 B1 (NASA) | A plant wrapped on a porous tube, both tube ends joined to a tank in a loop with no pump, for low gravity | **Active, to 2041-04-21.** Ours is a flat pad in a box, fed by a pump. **Read first** |
| US 10,945,389 B1 (NASA, PONDS) | A growing cylinder joined by a wick to a tank with windows that let oxygen in | **Active.** Ours has no wick from the tank and no tank at the plant. **Read second** |
| US 4,926,585 A | The older porous tube | Expired, lifetime |
| US 10,136,594 B2 and US 10,842,084 B2 | Columns that turn | Active, but ours no longer turns |
| US 10,117,389 B2 and US 10,721,882 B2 | Helical troughs with floating trays | Expired, fee related |
| US 9,968,039 B2, US 10,791,688 B2, US 9,468,154 B2 | Clip-in cups, cup holders, a planter on a support pipe | Expired, fee related |
| US 8,919,040 B2, US 8,689,485 B2 | A spiral garden of modules; planter blocks that lock as they stack | Expired, fee related |
| US 6,840,008 B1 | Self-aligning stacked growing containers | Expired, lifetime |

**Gate: before any print file is published, a dated finding in `docs/reference/findings/`** covers patents
and the health question, read from the primary sources.

## 13. Question for the operator

**Should the print files be free for anyone to use, change and sell, with no conditions?** That is CC0, the
rule for everything in `data/` ([LICENSING.md](../../LICENSING.md)). Recommended: yes. A village or a small
shop could then make towers for others.

## 14. What we do not know yet

- Every force of our own parts, and the weight and time of the ones not drawn yet: the box, door, feet, cap
  and light ring. Section 3.10 is how we find out.
- **Whether a real joint is as strong as the estimate says**, and for how many years (section 3.10).
- **How sturdy the real wall is.** The sums leave out friction and slack. The strength figures are for one
  fire-resisting PETG and new parts, and we found no figure for printed PETG after years of steady load.
- **Whether lettuce really thrives on a thin damp pad.** The nearest measured case is NASA's porous tube,
  about two days slower in 28.
- How far the real shading is from our ray sums, which leave out light bounced off walls and through leaves.
- What a grown kale or dwarf tomato weighs and drinks in a tower. Our crop data is for plants in a garden.
- How soon small drippers block with salts, and whether roots grow into the pad in spite of the cloth.
- How PONDS did on its third flight. We did not find it.
- What printed PETG, or a wearing nozzle, gives off into plant water over years.
- Whether home towers of any kind carry a Legionella risk.

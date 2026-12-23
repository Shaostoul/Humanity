# The real grow tower: a squat spiral of pools with a place for any cup, like a peg board

<!-- planned files: data/real_towers/joint.ron data/real_towers/modules.ron data/real_towers/designs.ron data/real_towers/crops.ron data/real_towers/warnings.ron data/sensors/kinds.ron data/sensors/boards.ron data/how_to/food/still_water_salad_box.json data/how_to/food/print_the_tower_test_pieces.json data/how_to/food/wash_a_tower_tray.json src/sensors/ -->

Status: a PLAN, written 2026-12-23 and given its spiral shape the same day. Nothing here is printed, built
or tested yet. Every size and weight of our own parts is a target worked out on paper until section 3.11's
test pieces say otherwise. The plan is about a real tower in a real home. The game's towers are described in
[self-sufficiency.md](self-sufficiency.md) and `data/towers/aeroponic_configs.ron`.

How to read the numbers: a linked name is a source that was opened and read on 2026-12-23. **(ours)** marks
our own arithmetic or design target. **(practice)** marks something growers say that we found no published
measurement for.

## 0. In short

- **The design is the operator's: a squat spiral with a place for a cup every step of the way up, like a peg
  board.** Any cup goes in any place. Cups come small, medium and large, and a big plant simply leaves its
  neighbours empty (sections 3.2 and 3.4).
- **The size: 360 mm (14 in) across, 200 mm (8 in) up for each turn, 8 places a turn.** One turn is a whole
  small tower with 8 places. Three turns make 24, all between 0.44 and 1.02 m (17 and 40 in) above the
  floor, within reach of someone sitting.
- **The water comes down a staircase of small pools**, one under every place, each 25 mm (1 in) lower than
  the last. Every plant is passed by the stream and keeps a pool of its own. If the pump stops, a lettuce
  has about two days of water. A big kale has only about 8 hours (section 3.3).
- **Every place is the same small print**, hung on a middle column. Any one of them lifts off without
  touching what is above it (section 3.5).
- **It turns by hand, a click at a time**, with about 10 N (2.2 lbf) at the rim, but only on a ring of
  balls. On bare plastic a full tower is too stiff for a weak hand (section 3.6).
- **No wire crosses to the turning part.** The pump, sensors, screen and lamp all stay on the part that
  stands still.
- **In a normal week the most anyone lifts is 0.5 kg (1 lb).** Water comes by hose, and nobody ever lifts a
  full tank.
- **The first tower trickles. It does not mist** (section 4). The very first thing to grow in needs no
  printer or pump at all: a lidded box of still water with two to four lettuces.
- **Honest harvest: 24 lettuces give about eight bowls of salad a week**, and about 11 kcal a day. They need
  about 2.6 kWh of lamp light a day, and they put 2.4 L (0.6 gal) of water into the room's air every day.
  **That is far too damp for a closed bedroom, where four places is the limit** (section 8.3).
- **A second shape is kept for someone who cannot turn a tower**: a narrow one with six drawers that all
  face the person (section 3.9).
- **HumanityOS warns before the plants suffer**, in plain words with one thing to do, over the person's own
  network, with no cloud. The tower also works with no electronics at all.

## 1. The operator's words, and who it is for

He asked for it on 2026-12-23, naming "the modular hydro/aeroponic towers with 3D printable parts and all
the other features we want to add for automation and monitoring", and set the first requirement:

> The towers need to be as easy as possible to handle.

The same day he described how he pictures it:

> I was thinking each slot on the tower could be printed individually and then they stack and lock
> together somehow. Ideally we incorporate as much internal channeling as possible so we don't need
> hoses and sensors/monitors/cables have a dedicated place.

He then asked "What about a spiral like a DNA strand?", and, having seen the first version of this plan (the
narrow tower now in section 3.9), gave it its shape:

> I like it but we should have the cups spiral all the way up and be fit for different size plants. Like
> it could be like a peg board spiraling up. The helix would be a lot more squat.

**Who it is for.** Someone who is weak, tired, sitting down, or in bed for part of the day. Somebody may
help sometimes, and at other times nobody is there. If it works for them it works for everyone. So every
choice below is judged in this order:

1. Can a weak person do it with one hand, sitting?
2. What happens when nobody does anything for two days?
3. Is it safe beside a bed?
4. Only then: how much it grows, how it looks, how clever it is.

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

## 3. The design: a peg board that spirals up

### 3.1 The parts, by name

```
  the tower from the side                      one place, cut through
                                               (the middle of the tower is on the left)
          _|_  mast, stands still
        '-. .-'  spout                          core    |\
        [=====]  cap bowl, turns                ring    |  \  lid     cup
       /o  o  o\                                 ||     |    \      \  \ \
      | o  o  o |   turn 3                       ||     |      \_____\  \ \
      |o  o  o  |                               hook====|     roots   |  \_\
      | o  o  o |   turn 2                       ||     |       |     | <-- the wall stands
      |o  o  o  |                                ||     |~~~~~~~~~~~~~|     outside the lid,
      | o  o  o |   turn 1                       ||     |    pool     |     so drips run in
     (___________)  basin, stands still          ||     |_____________|
      ===========   stand
       [  tank  ]   on the floor                pool: 40 mm (1.6 in) deep, 0.3 L (10 fl oz)
```

- **A place** is two small prints: a **tray** that holds the pool, and a sloping **lid** with one round
  socket in it. It covers an eighth of a turn. All trays are the same print, and so are all lids.
- **The core** is a middle column of printed rings, 160 mm (6.3 in) across, with rows of holes. Trays hook
  onto it. It is the peg board's board.
- **The mast** is a ready-made pipe or pole up the middle. It stands still and the core turns round it.
  Water and wires go up inside it.
- **The basin** under the lowest turn stands still, catches everything that comes down, and drains to the
  tank.
- **Cups** go in the sockets. So do plugs, sensors, hooks and supports (section 3.4).

### 3.2 Size and pitch

Compared on paper (ours), each filled up to the top of a seated reach: places with their opening between 440
and 1,220 mm (17 and 48 in), above a stand that has the tank under it. "Medium" counts only as many lettuces
as have about 0.04 m2 (0.4 ft2) each. "Large" is a kale with 400 mm (16 in) of room. The lamp is for all
lettuce with no window (section 7.3).

| Across | Rise per turn | Places per turn | Small | Medium | Large | Slope of the turn | Leaves reach across | Part that turns, full | Lamp |
|---|---|---|---|---|---|---|---|---|---|
| 300 mm (12 in) | 150 mm (6 in) | 6 | 32 | 28 | 6 | 12 degrees | 660 mm (26 in) | 24 kg (53 lb) | 187 W |
| 300 mm (12 in) | 200 mm (8 in) | 6 | 24 | 24 | 6 | 16 degrees | 660 mm (26 in) | 19 kg (42 lb) | 160 W |
| 360 mm (14 in) | 160 mm (6.3 in) | 8 | 40 | 32 | 8 | 11 degrees | 720 mm (28 in) | 33 kg (73 lb) | 213 W |
| **360 mm (14 in)** | **200 mm (8 in)** | **8** | **32** | **32** | **8** | **14 degrees** | **720 mm (28 in)** | **27 kg (60 lb)** | **213 W** |
| 400 mm (16 in) | 200 mm (8 in) | 8 | 32 | 32 | 8 | 13 degrees | 760 mm (30 in) | 33 kg (73 lb) | 213 W |
| 450 mm (18 in) | 200 mm (8 in) | 10 | 40 | 38 | 10 | 12 degrees | 810 mm (32 in) | 42 kg (93 lb) | 253 W |
| 450 mm (18 in) | 250 mm (10 in) | 12 | 38 | 37 | 8 | 15 degrees | 810 mm (32 in) | 36 kg (79 lb) | 247 W |

Every one of them can be cut into trays that fit a 180 mm (7 in) print bed.

**Recommended: 360 mm across, 200 mm a turn, 8 places a turn, three turns.** Why:

- **A lettuce fits everywhere.** Side by side the plants stand 204 mm (8 in) apart, measured out where the
  leaves are, and 200 mm (8 in) apart up and down. At 150 or 160 mm a turn they press on each other.
- **Wider is heavier for few more plants**, because it holds more water up high. A narrower one saves only
  60 mm (2 in) of floor, because the leaves decide the width, and its pools are smaller.
- **Eight a turn lines the places up in straight columns**, 45 degrees apart. That gives the simplest rule
  for big plants: leave the one above empty. Shifting each turn by half a place, as a real peg board does,
  would give 12% more room between plants and lose that rule.
- **Three turns, not four.** The fourth turn's top place is at 1,215 mm (48 in), the very edge of a seated
  reach ([ADA Standards, 308](https://www.access-board.gov/files/ada/ADA-Standards.pdf)), and it adds a
  third to the weight. With three, the highest place is at 1,015 mm (40 in), and there is open air above it
  for a tall plant.

| | One turn | Two turns | **Three turns** | Four turns |
|---|---|---|---|---|
| Places | 8 | 16 | **24** | 32 |
| Highest place | 615 mm (24 in) | 815 mm (32 in) | **1,015 mm (40 in)** | 1,215 mm (48 in) |
| Part that turns, full of water and lettuce | 7 kg (15 lb) | 14 kg (31 lb) | **21 kg (46 lb)** | 27 kg (60 lb) |
| Everything, with a full 40 L (10.6 gal) tank | 55 kg (121 lb) | 62 kg (137 lb) | **69 kg (152 lb)** | 75 kg (165 lb) |

**It is a big thing to live with.** The trays are 360 mm (14 in) across, but the leaves reach about 720 mm
(28 in). With the stand, a lamp and room to sit, it wants about a square metre (11 ft2) of floor.

### 3.3 The water: a staircase of pools

**Can the squat spiral be a real stream?** Nearly. A channel that roots live in needs only a gentle fall:
Oregon State asks for at least 2% ([EM 9457](https://extension.oregonstate.edu/catalog/pub/em9457)). A turn
that climbed 200 mm (8 in) falls 25%, about 14 degrees. To be as flat as 2% it could climb only 16 mm (0.6
in) a turn. So a smooth sloping stream would still run dry in seconds when the pump stops.

**So the spiral goes down in steps, like rice terraces.** Each tray is dead level and holds a pool. At its
lower end is a low wall, the dam. Water fills the pool, spills over the dam, and drops 25 mm (1 in) into the
next tray. Three things follow, and all three are better than the first plan:

- **Every plant has its own pool, 0.3 L (10 fl oz)**, and the stream still passes every one.
- **Level trays print flat on the bed with no supports.** A sloping spiral floor would not.
- **The step is the joint.** Each dam's lip hangs over the next tray like a roof tile. Nothing seals and
  nothing presses.

**How long the pool lasts when the pump stops** (ours):

| Plant | Drinks a day | Its pool lasts |
|---|---|---|
| Basil | 0.09 L (3 fl oz), our crop data | 3 days |
| **Lettuce** | 0.10 to 0.18 L (3 to 6 fl oz) | **40 to 72 hours** |
| **Kale, full size** | 0.9 L (30 fl oz), our crop data | **about 8 hours** |

(Crop data: `data/plants.csv`.) So a large plant is the weak point. It lasts a night, not a weekend. Three
answers: the large cup comes with a taller dam that holds half as much water again; its roots find the next
tray, which is empty anyway; and the app warns earlier for a tower with a large plant in it. **Someone who
may be left alone for two days plants no large ones.**

**The flow.** The pump sends 1 L (0.26 gal) a minute for ten minutes, four times a day, and rests at night.
All 24 pools hold 7.2 L (1.9 gal), so each run changes the water once and a bit, and a day changes it five
times. Each 25 mm (1 in) fall stirs in some air.

**What can go wrong:**

| | What happens | Why it is not a flood |
|---|---|---|
| Roots or slime block a dam | The pool rises | The dam is 60 mm (2.4 in) wide. If it still blocks, the next lowest edge is a notch on the **inside**, so the extra runs down the core into the basin |
| A tray is missing | The stream falls on the lids below and splashes out | The pump must not run. A clean spare tray goes in as the dirty one comes out. With electronics, the tower notices that water went up and did not come back, and stops (section 9.1) |
| Anything upstream stops the water | Every plant below it gets none | Their pools last as in the table. This is the price of one stream for all |
| One plant's roots are sick | The water carries it to the rest | True of every shared tank (practice). A sick plant comes out the same day |

**Slime and brushing.** With its lid off, a tray is an open box about 95 x 85 x 55 mm (3.7 x 3.3 x 2.2 in),
the size of a soap dish. There is no bend to brush round. The lid keeps light out, which stops algae. Each
tray also has a small plug in its dam: pull it and the pool drains to the next one down, so a tray is
**empty before it is lifted**.

### 3.4 The peg system

**One socket everywhere: a round hole 80 mm (3.1 in) across, tilted 45 degrees outward.** It takes the
common 76 mm (3 in) net cup, the size the game's towers already use. Every peg has the same collar, so any
peg goes in any place.

| Peg | For | Room it needs across | Room above | What to leave empty |
|---|---|---|---|---|
| **Small** | Herbs. Or six seedlings in one insert | 100 to 180 mm (4 to 7 in) | 200 mm (8 in) | Nothing |
| **Medium** | Lettuce, pak choi, spinach | 200 mm (8 in) | 200 mm (8 in) | Nothing |
| **Large** | Kale, chard, a dwarf tomato | about 400 mm (16 in) | 400 mm (16 in) | **The one on each side and the one above.** A small plant may go below |
| **Plug** | An empty place. Keeps out light, algae and splash | none | none | none |
| **Sensor peg** | A thermometer or water tester read by eye, or one with its own battery | none | none | none |
| **Support peg** | A stick or a loop of string for a climbing plant | none | up the plant | none |
| **Hook peg** | Snips, a cloth, the harvest bag | none | none | none |

(Lettuce: 200 x 300 mm in [Kratky
2009](https://www.ctahr.hawaii.edu/Hawaii/downloads/Three_Non-circulating_Hydroponic_Methods_for_Growing_lettuce.pdf),
and closer in Cornell's handbook. Kale: 12 to 18 inches, 300 to 450 mm, from [Utah
State](https://extension.usu.edu/yardandgarden/research/kale-in-the-garden.php). A dwarf tomato is 15 to 50
cm (6 to 20 in) tall by kind (practice).)

**So a large plant uses up about four places.** A full tower holds 24 lettuces, or at most 8 large plants
(four round the lowest turn, four round the top), or a mix:

```
 the peg board unrolled: three turns, eight columns

 column     1   2   3   4   5   6   7   8
 turn 3     M   x   T   x   M   M   M   M      T  tall: a dwarf tomato on a stick
 turn 2     M   M   s   M   M   x   M   M      L  large: a kale
 turn 1     s   s   M   M   x   L   x   s      M  medium   s  small   x  plug

 13 lettuces, 4 herbs, 1 tomato, 1 kale, 5 plugs
```

**Where the big ones go:**

- **Tall and light: the top turn.** Nothing is above it.
- **Wide and heavy: the lowest turn**, with the place above plugged. Its weight stays low, and its leaves
  are at lap height.
- **All of them must like the same water** (section 7.2). Kale is often grown beside lettuce (practice),
  though its cousin the cabbage is listed as wanting stronger water. A tomato wants it much stronger, so it
  is a guest in a salad tower, not a good crop. A tower of tomatoes and peppers is its own tower.

### 3.5 The printed parts

| Part | Print | Plastic | Time (ours) |
|---|---|---|---|
| Tray | Flat on its floor, no supports | 81 cm3, 0.10 kg (0.23 lb) | 1.9 to 3.7 h |
| Lid | On its face, no supports | 40 cm3, 0.05 kg (0.11 lb) | 1 to 1.8 h |
| Core ring, 100 mm (4 in) tall, carries 4 places | Upright, as it stands | 160 cm3, 0.20 kg (0.45 lb) | 4 to 7 h |
| Cup or plug | Upright | about 16 cm3, 0.02 kg (0.04 lb) | under 1 h |

**How it climbs.** The holes in the core are set 45 degrees and 25 mm (1 in) apart, so the core does the
spiralling and every tray is the same. One core ring carries half a turn. The next is the same print, set on
with a half turn. One pin lets it go on only the right way. The rings rest on each other by their weight,
the mast keeps them in line, and the cap clicks onto the top one.

**Hang on the middle, or stand on each other?**

| | Trays stand on the turn below | **Trays hang on the core** |
|---|---|---|
| Plastic | Less: no core | More: about 0.05 kg (0.1 lb) a place |
| Taking one tray out | **Everything above it comes down first** | **Only that tray** |
| When it is knocked | Many small joints work loose | One stiff column round a mast |
| How a break shows | The whole wall sags | One tray droops |

**Recommended: hang on the core.** For this person the second row decides it.

**The lock, and taking one out.** Each tray has two hooks. It goes in, drops 6 mm (0.25 in), and a small
latch clicks. To take it out: press the latch, lift by 6 mm, pull straight toward you. The force is 10 N
(2.2 lbf) or less, half the US limit of 22.2 N (5 lbf) for a thing a hand must work, and there is no "tight
grasping, pinching, or twisting of the wrist" ([ADA,
309.4](https://www.access-board.gov/files/ada/ADA-Standards.pdf)). The lip of the tray before it hangs 8 mm
(0.3 in) above it, so there is room for the lift, and nothing else moves.

- **What a hook must hold:** a 2.5 kg (5.5 lb) plant whose weight hangs 170 mm (6.7 in) out pulls the hooks
  with about 70 N (16 lbf) (ours). They are tested to twice that.
- **Why not a quarter turn to lock?** It asks for grip and a turning wrist. A study of jar lids proposes at
  most 1 N·m so that 97 to 98 of 100 people can manage ([Janson
  2007](https://etheses.whiterose.ac.uk/id/eprint/14919/)). And a round part cannot turn between two
  neighbours.

**The joints are overlaps, not seals.** A rubber ring only works when it is squeezed hard: roughly 5 to 18
pounds of force for each inch of a common 1.8 mm (0.070 in) ring (Parker's figure, read in a search summary
because their page would not open for us). No weak hand does that round a whole tray. An overlap needs no
force. Its one trap is that **thin gaps climb**: between two wet faces 0.3 mm (0.012 in) apart, water can
creep up 49 mm (1.9 in); at 3 mm (0.12 in), only 5 mm (0.2 in) (ours, from water's surface tension). So
wherever water runs the gap is 3 mm, and the snug 0.3 mm fits
([Prusa's](https://help.prusa3d.com/article/modeling-with-3d-printing-in-mind_164135) figure for parts that
move) are all on dry faces.

**Will a printed tray hold water?** It has only 40 mm (1.6 in) of water in it, 0.4 kPa (0.06 psi). What is
known:

- Badly printed ones leak. Prusa found "PETG leaked really quickly through the seams and contact points
  between perimeters and solid infill" ([Prusa
  blog](https://blog.prusa3d.com/watertight-3d-printing-part-2_53638/)). Of 27 PETG vessels in one study
  only one lost nothing in seven hours; wall count and flow mattered most (abstract only, [Springer
  2020](https://link.springer.com/chapter/10.1007/978-3-030-68024-4_19)).
- Well printed ones hold. PLA cylinders were tight at 96 to 102% flow with wall lines of 0.64 mm or more,
  and failed along the seam and where wall meets floor ([Irimia and others,
  2025](https://reference-global.com/download/article/10.2478/bipcm-2025-0023.pdf)).
- Hollow walls are worse. Water "may leak into the void between the inner and outer walls, creating a place
  where all kinds of nasty stuff can grow"
  ([Prusa](https://help.prusa3d.com/article/watertight-prints_112324)).

So the walls are solid, about 2 mm (0.08 in), seam turned inward. **And every tray may weep without harm:**
a drop from one lands on the lid below, runs into that tray, and in the end reaches the basin, which is
wider than the trays.

### 3.6 It must turn

Plants all the way round mean the far ones have to come to the person.

**How hard is the push?** Full tower, three turns, 21 kg (46 lb), pushed at the edge of the trays (ours):

| What it turns on | Push at the rim | Against the 22.2 N (5 lbf) limit |
|---|---|---|
| Plastic sliding on plastic (friction 0.25, assumed) | 21 N (4.7 lbf). With four turns, 28 N (6.3 lbf) | **Fails.** At the limit with three turns and over it with four, before dirt and wear |
| **A ring of loose balls** in a printed track, or a ready-made turntable bearing (0.02 to 0.05, assumed) | 2 to 4 N (0.4 to 0.9 lbf) | **Passes easily** |

**So, plainly: a full tower does not turn safely on bare plastic, and the ball ring is not optional.** We
found no measured friction for printed ball rings, so test piece 5 measures it, with weight on, before
anyone relies on it.

- **It stays put.** Eight soft clicks a turn, one for each column. A click takes about 5 N (1.1 lbf) to
  leave, so the whole push is about **10 N (2.2 lbf)**. On a floor that leans one degree, with every plant
  on one side, the tower pulls round with less than 1 N (0.2 lbf).
- **It has no motor.** A person turns it. That is simpler, and nothing moves by itself beside a bed.
- **It is turned a click or two every day** when the light comes from one or two sides, so all plants get
  their share. Forgetting for a week gives lopsided plants, not dead ones.
- **From bed**, the near rim is pushed sideways with a flat hand. Nothing is gripped.

**Water crosses in the air, twice.** It goes up the still mast and pours into the cap bowl, which turns. The
bowl feeds the top tray. At the bottom the last tray pours into the still basin, wherever it happens to be.
No turning seal exists, so none can leak.

**Wires never cross.** Everything with a wire stays on the still parts. **The mast is the dry side:** the
water pipe runs up inside it in its own closed tube, and the cables run in a second channel with a full wall
between.

| Thing | Where | How it comes out |
|---|---|---|
| Pump and its root screen | In the tank, on a tall handle | Lift, about 0.5 kg (1.1 lb) |
| Water level, water temperature, later strength | One stick in the tank | Lift the stick |
| "Water reached the top" | On the spout | Unclip. Its switch is outside the wet part |
| "Water came back" | At the basin's drain | Unclip |
| Leak | A pad on the floor | By its cord |
| Air temperature, dampness, light | On the lamp post | Unclip |
| Small screen and one big button | On the lamp post, about 0.9 m (35 in) up, or by the bed | Unclip |

**The water pipe up the mast is ready-made and smooth, not printed.** It is under a little pressure, 11 kPa
(0.11 bar, 1.6 psi), and untreated printed fittings "do not meet hydraulic leak tightness requirements at
pressures exceeding 0.5 bar" ([Backiel and others, 2026](https://www.mdpi.com/1996-1944/19/4/799)), so a
printed one might do. But it would have a pressed joint every few inches and layer lines for slime. If the
smooth pipe leaks, it leaks inside the mast, into the basin. It is flushed at each cleaning, and pulled out
by a helper only if it must be: it comes straight up, above a seated reach. **This is the one thing the
drawer tower does better.**

### 3.7 Taking out a cup

1. **Lift the loop.** A medium cup with a grown lettuce weighs about 0.3 kg (0.66 lb). The collar only rests
   in the socket, so there is no click and no twist.
2. **Park it.** The cup has a second notch. Set there, it sits half out with its roots hanging over the
   pool. Leave it a minute. **It drips into its own tray, not on the floor.** Any drop on the lid runs down
   to its lower edge, which sits inside the tray's wall, and goes in.
3. **Take it away**, or swap in a new one.

**A large plant is never lifted.** We guess 1 to 2 kg (2 to 4 lb) for a big kale or a tomato in fruit, and
will weigh one. It is picked where it stands: Utah State says "Older leaves are generally stripped off the
plants first allowing the young leaves to continue to grow". At the end of its life it is cut up on the
tower with snips, piece by piece, and then the cup with its roots comes out at about 0.4 kg (0.9 lb). If its
roots have grown over the dam, the snips cut them at the lip first.

**A tray full of water weighs about 0.45 kg (1 lb)** with its lid. Drained by its plug, 0.15 kg (0.3 lb).

### 3.8 The joints as data, so anyone can add a part

Two joints make the whole system, and both are rows in a file, not lines hidden in a drawing
([infinite-of-x.md](infinite-of-x.md)). The shape of `data/real_towers/joint.ron`:

```ron
(
    joints: [
        ( id: "peg_1",             // any peg into any place
          hole_mm: 80.0, tilt_deg: 45.0, park_notch: true,
          lift_max_n: 10.0, hold_kg: 2.5 ),
        ( id: "hook_1",            // any tray onto any core
          hooks: 2, drop_mm: 6.0, latch_max_n: 10.0, hold_n: 140.0,
          dry_fit_mm: 0.3, wet_gap_mm: 3.0 ),
    ],
    spirals: [
        ( id: "squat_360", across_mm: 360.0, core_mm: 160.0,
          rise_per_turn_mm: 200.0, places_per_turn: 8,     // one step: 45 degrees, 25 mm
          dam_mm: 40.0, pool_l: 0.3, max_turns: (strapped: 4, seated: 3, free_standing: 2) ),
    ],
)
```

- **A peg is a row** in `modules.ron`: its joint, print files, weight, and what it does. `needs_mm: (across:
  400, above: 400)` is how the app knows which neighbours to plug. A stranger's peg needs only that row and
  a print file.
- **A design is a map of the board**, turn by turn and column by column, like the picture in section 3.4.
  The app draws the same map, and the game builds its tower from it.
- **Another size of spiral is another row.** The peg stays the same, so cups move between towers.

### 3.9 The other shape: drawers that face the person

Kept for someone who cannot turn a tower, or has only a narrow corner. It is the first version of this plan,
and it uses the same cups.

- **What it is:** six square frames, 140 mm (5.5 in) wide, stacked one on another. Each holds **one drawer
  with one plant and its 0.3 L (10 fl oz) pool**. The drawers face the person, left and right in turn, from
  0.52 to 1.12 m (20 to 44 in) up. **Nothing turns.** It is about 0.5 m (20 in) wide with its leaves.
- **Why drawers:** in a plain stack, reaching the lowest plant means lifting 4.8 kg (10.6 lb) of wet tower
  first. A drawer weighs 0.4 kg (0.9 lb) and the stack stays standing.
- **The frames drop on and click.** Unlocked, a push of only 5 N (1.2 lbf) at the top would open the lowest
  joint. It also needs a wall strap, or it stops at three drawers.
- **Water comes down a short open slide in each frame, a quarter turn at a time.** Between two plants it
  falls 70 mm (2.8 in) along 71 mm (2.8 in) of slide, 45 degrees, so it only carries water from pool to
  pool.
- **The pipe and the cables run up two open corners**, one wet and one dry. Both come out sideways, which
  the mast's pipe does not.
- **Its price:** 0.30 kg (0.66 lb) of plastic and 6 to 11 hours of printing for each plant, six plants, and
  one size of plant.

**There is also a middle way.** The spiral works without turning. Its three nearest columns are nine places
within easy reach, and whoever helps turns the rest round once a week.

### 3.10 Side by side: what the spiral gains and costs

| | **Squat spiral, three turns** | Drawer tower, six | Ring of four cups, four rings |
|---|---|---|---|
| Plants within a seated reach | **24** | 6 | 16 |
| Sizes of plant | **Any** | Small and medium | Small and medium |
| Plastic for each plant | 0.23 kg (0.5 lb) | 0.30 kg (0.66 lb) | **0.12 kg (0.26 lb)** |
| Printing time for each plant | 4 to 8 h | 6 to 11 h | **2 to 4 h** |
| Whole tower, printed without stopping | 5 to 9 days | **2 to 3 days** | 2 to 3 days |
| Heaviest lift in a normal week | 0.45 kg (1 lb) | 0.4 kg (0.9 lb) | 0.3 kg (0.7 lb) |
| To clean the lowest part | Lift off one tray | Slide out one drawer | **Take the tower down** |
| Must it turn? | **Yes, on a ball ring** | No | Yes |
| Wires on the moving part | None | It does not move | Hard to avoid |
| If one part is out | The pump must wait | Water still finds its way | The tower is in pieces |
| Weight of everything, tank full | 69 kg (152 lb) | **28 kg (61 lb)** | 33 kg (73 lb) |
| Push that tips it, no strap (section 8.2) | **91 to 168 N (20 to 38 lbf)** | 35 to 67 N (8 to 15 lbf) | about the same as the drawers |
| Water into the room each day | 2.4 L (0.6 gal) | **0.6 L (0.16 gal)** | 1.6 L (0.4 gal) |

**The gains are real:** four times the plants, any size of plant, his spiral, no wires to twist, and a
steadier stand. **The saving in plastic is real but smaller than it sounds:** about a quarter less for each
plant than the drawers. **The costs are real too:** a square metre of floor, a ball ring that must work, a
mast and a stand that cannot be printed, days of printing, and far more damp and power, because there are
more plants.

**So start with one turn.** Eight places, 7 kg (15 lb) turning, one core of two rings, two to four days of
printing. It is a whole tower. The second and third turns go on top of it later.

### 3.11 What must be proved first, smallest print first

| # | Piece | Print time (ours) | It passes when |
|---|---|---|---|
| 1 | **The peg**: one socket ring, a small, medium and large collar, a plug | 2 to 4 h | Every peg fits with no filing. Each lifts out at 10 N (2.2 lbf) or less with one finger. No light passes the plug in a dark room |
| 2 | **The hook**: a slice of core and a stub arm | 1 to 2 h | It carries 5 kg (11 lb), hung where a plant would hang, for a day. It still unlatches at 10 N (2.2 lbf), and does after 200 times |
| 3 | **One tray and lid** | 3 to 6 h | No supports. Full, it stands 48 h on dry paper with no mark. With the dam blocked by a thumb it spills to the inside. A dripping cup parked in it leaves the floor dry |
| 4 | **Two trays side by side** on one core ring | 7 to 13 h | At 2 L (0.5 gal) a minute for 10 minutes nothing leaves the stairs. Either tray comes off while the other stays, sitting down, in under a minute |
| 5 | **The ball ring and the clicks** | 5 to 9 h | With 25 kg (55 lb) of bagged sand on it: 10 N (2.2 lbf) or less at 180 mm (7 in) from the middle, clicks included. The same after a week under load |
| 6 | **One place, growing**: a tray, a cup and one lettuce, five weeks | none | The plant is ready. The roots have not blocked the dam. The person it is for did every step sitting, and says which one was annoying |

If piece 3 cannot be made dry in three tries, a small ready-made food tub sits inside a printed tray, and
the plan goes on. If piece 5 fails, a ready-made turntable bearing takes its place, or the drawer tower is
built instead.

## 4. How the plants are fed

| | Still water (Kratky) | **Trickle with a pool (this tower)** | Deep water with bubbles | Wick | Mist (aeroponic) |
|---|---|---|---|---|---|
| Moving parts | None | One pump | One air pump | None | Pump, fine nozzles, a fast timer |
| Pump or power stops | Nothing happens | **About two days** for a lettuce, 8 hours for a big kale (ours) | Water stays, oxygen falls | Nothing happens | Roots dry in 1 to 2 hours (practice) |
| Attention | Fill once, look now and then | A look every few days, top up about weekly | Weekly | Keep the reservoir topped up | Daily eyes on it. Nozzles block |
| Cleaning | The box, after each crop or up to every third | One tray per harvest; the tank every 6 to 7 weeks | The tank and air stone | Tray and wick | Nozzles, chamber, tank |
| Handling | Plants in a lid over a box that stays put | Small cups and trays at sitting height | Like still water | Good, small | Good, until something blocks |
| Main weakness | Low and flat, not a tower | A pump to watch | Noise, another machine | Weak for big thirsty plants (practice) | Unforgiving. Makes breathable droplets |

What the sources say:

- **Still water works, and asks for nothing.** The University of Hawaii: "The entire crop of lettuce is
  grown with a single initial application of water and nutrients. Electricity and pumps are not needed."
  ([Kratky 2010](https://www.ctahr.hawaii.edu/oc/freepubs/pdf/vc-1.pdf)).
- **Without stored water, a power cut kills.** The University of Minnesota on pumped systems: "the plants
  cannot access water, and they can dry out quickly"
  ([UMN](https://extension.umn.edu/how/small-scale-hydroponics)). Oregon State on thin-film channels: pump
  failure "can lead to immediate plant wilting" ([EM
  9457](https://extension.oregonstate.edu/catalog/pub/em9457)). The pool under each plant is our answer.
  Oregon State describes the same trick in buckets: outlets raised "to create a minimum reservoir within the
  bucket" ([EM 9456](https://extension.oregonstate.edu/catalog/pub/em-9456-hydro-hints-buckets)).
- **Mist did not grow more lettuce.** In a direct comparison it grew more root, but "the greater root growth
  did not lead to greater shoot growth": shoots of 37.8 g against 88.8 g, and 50.9 g against 96.1 g, in
  still-fed hydroponics ([Li and others, 2018](https://www.mdpi.com/2311-7524/4/4/35)). One study, one mist
  timing, but it is the reverse of the usual claim.

**So the answer, plainly: the easiest and most forgiving way to start is not aeroponic, and it is not even a
tower.** It is a still-water box. The easiest *tower* is one turn of his spiral, trickle-fed, with a pool
under every plant.

**How the same parts become aeroponic later.** Only two things change: the lid (a spray lid with a
low-pressure nozzle over the roots) and the timer. The tray, core, mast, tank and ball ring stay. The pool
stays under the spray, so a blocked nozzle is a nuisance and not a dead plant. It comes last, and never for
someone with weak lungs or a weak immune system without a doctor's word (section 8.4).

## 5. Handling

### 5.1 Reach

- US accessibility rules put what a seated person must reach between 380 and 1,220 mm (15 and 48 in) above
  the floor ([ADA Standards, 308](https://www.access-board.gov/files/ada/ADA-Standards.pdf)). Three turns
  put every place between **440 and 1,015 mm (17 and 40 in)** and the cap at about 1,120 mm (44 in) (ours).
- **Lying down:** no published reach limits for a person in bed were found. Our working rule: the second and
  third turns, from the mattress up to about 0.9 m (35 in), with the tower beside the shoulder, turned by
  pushing its rim. This must be tried with real people, and the plan changes if it is wrong.
- A table for washing and planting: 710 to 865 mm (28 to 34 in) high suits a wheelchair ([ADA,
  902.3](https://www.access-board.gov/files/ada/ADA-Standards.pdf)). A tray across the bed works for
  planting.

### 5.2 What is lifted, and what never is

| Thing | Weight | Who, how |
|---|---|---|
| Lettuce in its cup | 0.3 kg (0.66 lb) | One hand, sitting |
| Large plant | 1 to 2 kg (2 to 4 lb), a guess | **Not lifted.** Picked, then cut up where it stands |
| One tray and lid, drained | 0.15 kg (0.3 lb) | One hand, sitting |
| One tray and lid, full | 0.45 kg (1 lb) | One hand, sitting |
| Pump, by its handle | about 0.5 kg (1.1 lb) | One hand |
| 1 L jug, if there is no hose | 1 kg (2.2 lb) | One or two hands |
| Core rings and mast | 0.2 kg (0.45 lb) a ring, over a tall mast | A helper, once |
| **Full tank** | 40 kg (88 lb) | **Nobody, ever.** It is filled and emptied where it stands |

Our limits: **0.5 kg (1.1 lb) for a one-hand job, 1.5 kg (3.3 lb) for a rare two-hand job.** Both are far
below the UK's filter for seated lifting, 3 kg for women and 5 kg for men with two hands
([HSE](https://www.hse.gov.uk/pubns/indg143.pdf)), because that filter is for healthy workers.

### 5.3 Filling and emptying

- **Fill:** a hose from the nearest tap to a funnel on the stand, at 0.45 m (18 in), with a float valve so
  it cannot overfill. With no tap near: a helper leaves a covered bucket of water, and a small low-voltage
  pump moves it over. A jug is only sensible for one turn: three turns drink 17 to 30 L (4.5 to 8 gal) a
  week.
- **Empty:** the tower's own pump sends the water out through the same hose to a sink. No bending, no
  carrying.
- **Nothing is done at floor level.** The stand, mast and strap are set once, by a helper.

### 5.4 Minutes a week

Our estimates, to be timed with a real person at rungs 3 and 4:

| Job | How often | One turn (8) | Three turns (24) |
|---|---|---|---|
| Look, and turn it a click (or read the app) | Most days | 4 | 5 |
| Top up by hose | One turn: every 3 weeks. Three turns: weekly | 2 | 5 |
| Check acidity with drops | Weekly | 3 | 3 |
| Harvest a plant, wash its tray, plant the next | One turn: 1 or 2 a week. Three turns: about 5 | 11 | 34 |
| **Total minutes a week** | | **about 20** | **about 45** |

**There is no big cleaning day for the trays.** Each is washed when its plant is eaten. Every 6 to 7 weeks
the tank, basin, pump and pipe are rinsed, about 40 minutes. **That is the one job to keep for a helper.**
It can wait a week or two if nobody comes.

**45 minutes is a lot for someone who is tired.** One turn may be the right size for good, and plugs cost
nothing: the tower can shrink for a bad month and grow back.

## 6. Printing it

**Sizes and time (ours).** Plastic at 1.27 g/cm3. Prusa lists 8 to 15 mm3 a second for PETG
([Prusa](https://help.prusa3d.com/article/max-volumetric-speed_127176)); 30% is added for travel and slow
layers.

| What | Plastic | Time |
|---|---|---|
| **One place** (tray, lid, cup, and its share of the core) | **0.23 kg (0.5 lb)** | **4 to 8 h, one night** |
| Base and cap: ball ring, cap bowl, basin pieces | about 0.8 kg (1.7 lb) | 14 to 27 h |
| **One turn, 8 places, complete** | **2.6 kg (5.7 lb)** | **2 to 4 days** |
| Three turns, 24 places, complete | 6.2 kg (13.6 lb) | 5 to 9 days |

For comparison, a published four-plant printed module weighs 216 g and a whole single tower about 2 kg
([Shaw and others, 2026](https://journals.plos.org/plosone/article?id=10.1371/journal.pone.0346497)). It is
about half as heavy for each plant, because each module holds four and the seams are filled with silicone.

**Material.**

| | Good for | Against |
|---|---|---|
| **PETG** | The choice. Takes warmth and damp ([Prusa](https://help.prusa3d.com/article/petg_2059)) | Leaks if badly printed (section 3.5) |
| PLA | Test pieces | "Low UV and temperature resistance" ([Prusa](https://help.prusa3d.com/article/pla_2062)). It can sag by a warm window |
| ASA | Outdoors in sun | "Potentially dangerous fumes (styrene)" while printing ([Prusa](https://help.prusa3d.com/article/asa_1809)). Never print it in the room where someone rests |

Use a dark or fully opaque colour: light on wet roots grows algae.

**Food contact: what is known and not known.**

- Known: the grooves between layers "are a seedbed for bacteria as they are almost impossible to clean
  properly", and Prusa does not recommend printed food containers
  ([Prusa](https://help.prusa3d.com/article/food-safe-prints_112313)). Brass nozzles can contain lead; use a
  stainless one.
- In our favour: the leaves people eat never touch the plastic. Roots and water do.
- The USDA-funded team ran its parts for two years and reports "minimal wear, signs of damage, or biofilm
  accumulation". They also say long-term food safety is not proven and that shed plastic is unstudied.
- Not found: any official study of what printed PETG gives off into plant water over years.
- So we say so on the page, and offer a way out: a ready-made food tub inside the printed tray.

**Never printed:** the tank, the stand and mast that carry the weight, the water pipe and its ends, anything
carrying mains power, a lamp's housing or power supply, and the wall strap.

**Fit without tools or glue.** Every joint is an overlap, a hook or a click. The stand and mast need a
helper and ordinary tools, once. If there is no turntable bearing, the ball ring is printed and any
even-sized hard balls do.

## 7. Water, feeding, light and harvest

### 7.1 Water

- A lettuce uses about 3 to 4 L (0.8 to 1 gal) by the time it weighs 200 g ([Kratky
  2009](https://www.ctahr.hawaii.edu/Hawaii/downloads/Three_Non-circulating_Hydroponic_Methods_for_Growing_lettuce.pdf)).
  Spread over five weeks that is 0.1 L (3.4 fl oz) a day on average (ours). A grown one drinks more: a NASA
  chamber measured about 4 L per square metre a day at harvest (Wheeler and others, 1994, read in summary
  only), about 0.15 L for each plant at our spacing. Our own crop data says 0.18 L.
- **24 lettuces: 2.4 L (0.6 gal) a day, up to 3.6 to 4.3 L (1 to 1.1 gal) when all are grown.** That is 17
  to 30 L (4.5 to 8 gal) a week. **One turn of 8: 0.8 L (27 fl oz) a day**, 6 to 10 L (1.5 to 2.6 gal) a
  week.
- **One full-size kale drinks as much as five to nine lettuces**, 0.9 L (30 fl oz) a day in our crop data.
- **A 40 L (10.6 gal) tank, used down to 5 L, lasts three turns 8 to 14 days, and one turn 3 to 6 weeks**
  (ours). A week away is safe if somebody tops it up the day before. The last 5 L stay as weight and to keep
  the pump wet.
- **If the pump stops, 0.3 L under a lettuce lasts 40 hours for the thirstiest and 72 for an average one**
  (ours). We promise 24 until the test at rung 3 shows more. For a large plant we promise 6.
- The pump runs four times a day for ten minutes and rests at night (section 3.3).

### 7.2 Feeding

- **Strength** (EC): 1.2 to 1.8 mS/cm for lettuce ([Oklahoma State
  HLA-6722](https://extension.okstate.edu/fact-sheets/electrical-conductivity-and-ph-guide-for-hydroponics.html)).
  In practice, about 1.25 g of complete dry plant food per litre (5 g in 4 L, Kratky), so roughly 7 g (0.25
  oz) a week for one turn and 21 g (0.75 oz) for three (ours). A helper can weigh out a month of small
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
- **Energy (ours):** each lettuce place x 0.04 m2 (0.4 ft2) x 12 mol, from a grow lamp at 2.5 µmol/J (the
  least the [DesignLights
  Consortium](https://designlights.org/our-work/horticultural-lighting/technical-requirements/hort-v4-0/)
  lists), with half the light landing on leaves. An ordinary white bulb needs about 1.7 times as much. The
  pump adds less than 0.01 kWh a day.

| Under lamps only | Lamp, 16 hours a day | A day | A year | At 0.20 a kWh, a year |
|---|---|---|---|---|
| One turn, 8 lettuces | 53 W | 0.85 kWh | 310 kWh | about 62 |
| **Three turns, 24 lettuces** | **160 W** | **2.6 kWh** | **930 kWh** | **about 187** |

- **160 W is also a small heater**, on for 16 hours. Welcome in winter, not in a hot bedroom in July.
- **A bright window** does part of the work for free in summer and little of it in winter. The app asks
  which one is used and never pretends.
- **Lamps stand upright beside the tower**, not above it, one on each side, leaving the front open for the
  person. A click or two of turning a day shares the light out. In the USDA-funded tower, plants at the
  bottom got 15.3 mol against 19.7 at the top, and were smaller.
- **For the person:** lamps are shaded on the side facing the bed, and the eight dark hours are set to their
  sleep.

### 7.4 What it really gives

- A lettuce is ready in five weeks. At 150 g (5 oz) a head and 70% eaten (ours; a serving of raw leaves is
  "2 cups (60 grams)", [MedlinePlus](https://medlineplus.gov/ency/article/002093.htm)):

| All lettuce | Heads a week | Eaten a week | Bowls a week | Servings a day | Food energy a day |
|---|---|---|---|---|---|
| One turn, 8 places | 1.6 | 170 g (6 oz) | about 3 | 0.4 | 4 kcal |
| **Three turns, 24 places** | **4.8** | **500 g (18 oz)** | **about 8** | **1.2** | **11 kcal** |

- So three turns keep **one person** in fresh salad every day. It is still almost no food energy: lettuce
  has 15 kcal per 100 g (`data/food/crop_nutrition.ron`).
- A mixed board gives less salad and more meals. The one drawn in section 3.4 has 13 lettuces, about 4 or 5
  bowls a week, beside its herbs, kale and tomatoes.
- Herbs earn their place better: a few leaves change a meal.
- Picking outer leaves and letting the plant grow on gives more. Minnesota says leaf lettuce and herbs can
  be cut three to five times. Not counted above.
- It costs about 25 kWh per kg of lettuce under lamps (ours). A published estimate for hydroponic lettuce is
  the same: 90,000 kJ/kg, 82 times the field's ([Barbosa and others,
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

### 8.2 Tipping, leaks and the floor

- **It is steadier than a narrow tower, because its water is on the floor.** The sideways push at the top
  that tips it, with feet 0.6 m (24 in) across and every plant on one side (ours):

| | Tank full, 40 L | Tank at 10 L | Tank empty |
|---|---|---|---|
| One turn | 213 N (48 lbf) | 96 N (22 lbf) | 56 N (13 lbf) |
| Two turns | 186 N (42 lbf) | 93 N (21 lbf) | 62 N (14 lbf) |
| **Three turns** | **168 N (38 lbf)** | **91 N (20 lbf)** | **65 N (15 lbf)** |
| Drawer tower, for comparison | 67 N (15 lbf), 20 L tank | 35 N (8 lbf), at 5 L | not allowed |

- **That is enough for a bump. It is not enough for a person falling against it.** A falling adult pushes
  with far more. So three turns get **a strap from the top of the mast to the wall**. The strap holds the
  still mast, so the tower turns freely round it. With the strap on, it tips only if the strap, its screw or
  the wall gives way, so a helper fixes it into solid wood or masonry, not into bare plasterboard
  (practice).
- **With no wall to strap to: two turns at most**, and the app asks for water at 10 L (2.6 gal), because the
  water is the ballast.
- **It turns, so it is never a handrail.** A hand that grabs the rim goes round with it. This matters more
  here than on a tower that stands still, and it is printed on the cap.
- **Everything together weighs 69 kg (152 lb), about one adult**, on feet covering 0.36 m2 (4 ft2). That is
  1.9 kPa (39 lb/ft2) under the tower. Homes are designed for 1.44 kPa (30 lb/ft2) in bedrooms and 1.92 kPa
  (40 lb/ft2) elsewhere, spread over the whole room (IRC table R301.5, in [Washington's
  code](https://lawfilesext.leg.wa.gov/Law/WACArchive/2024/pdf/WAC%20%2051%20-%2051%20%20CHAPTER/WAC%20%2051%20-%2051%20-0301.pdf)).
  One tower is like one person standing there. Several together, or an old floor, is a question for a
  builder.
- **Every leak we can design falls into the tank.** The worst case left is a split tank: up to 40 L (10.6
  gal) on the floor. So: a tray under it, and a leak pad that stops the pump. The other bad case is a
  missing tray with the pump running (section 3.3).
- **The filling hose is never left running alone.** The float valve is a second defence, not the first.

### 8.3 Damp and mould

This was the surprise. **Nearly all the water the plants drink goes into the room's air** (practice).

| Places planted with lettuce | Water a day | A closed bedroom, 30 m3 (1,060 ft3) | The same room, window ajar or fan on | A large room, 100 m3 (3,500 ft3) |
|---|---|---|---|---|
| **4** | 0.4 L | **about 6 points, 10 when all are grown** | 3 to 5 | 2 to 3 |
| **8, one turn** | 0.8 L | 13 to 19 | **6 to 10** | 4 to 6 |
| 24, three turns | 2.4 L | 39 to 58: water runs down the walls | 19 to 29 | **12 to 17** |

(Points of relative humidity added, ours. Air changing once every two hours, or once an hour with the window
ajar, at 20 °C, 68 °F. Real rooms do better or worse.) The US EPA says to stay "below 60 percent (ideally
between 30 and 50 percent)" ([EPA](https://www.epa.gov/mold/brief-guide-mold-moisture-and-your-home)). So
the bedroom's limits, in places:

- **Closed bedroom: 4 places planted, the rest plugged.**
- **Bedroom with a window ajar or a fan: 8 places, one turn.**
- **Three turns belong in a kitchen or a large living room, with a fan.** Never in the room someone sleeps
  in.
- **One full-size kale counts as five to nine lettuces.** It alone can add about 14 points to a closed
  bedroom.

The room's dampness is one of the first readings we show. See [ventilation, damp and
mould](../user/skills/ventilation_damp_and_mould.md).

### 8.4 Breathing: mist and Legionella

- Legionella bacteria grow best at 25 to 45 °C (77 to 113 °F) in standing water and slime, and reach people
  in droplets small enough to breathe. Most at risk: people over 50, smokers, and people with lung disease,
  weak immunity, diabetes, kidney or liver failure, or cancer
  ([CDC](https://www.cdc.gov/legionella/causes/index.html)).
- It has happened with food misting: an outbreak in 1989 was traced to a grocery store's mist machine
  ([CDC](https://www.cdc.gov/mmwr/preview/mmwrhtml/00001563.htm)).
- We found no study of Legionella in home hydroponic towers. That means nobody looked where we could see,
  not that it is safe.
- **So this tower trickles inside closed walls and makes no mist.** Water is kept under 25 °C (77 °F), which
  lettuce wants too.
- **The spray lid is not published until a dated finding is written** in `docs/reference/findings/`.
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
| 1 | **Water reached the top** | Catches a dead pump, a blocked pipe, an empty tank and a pulled plug, all in one | A float on the spout, on the still mast |
| 1b | **Water came back down** | Catches a missing tray, a blocked dam, a leak in the stairs | A float at the basin's drain |
| 2 | **Water left in the tank** | The most common job | One float switch at 15 L (4 gal). Later a scale under the tank, which also shows how much the plants drink |
| 3 | **Leak on the floor** | Stops the pump | A pad |
| 4 | **Dampness and warmth of the room** | Mould, and the person's comfort | One small sensor |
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
works out the hours left from the pool and how fast the plants have been drinking.

| What happened | What the person reads | Time left |
|---|---|---|
| No water at the top when expected | "The tower's pump did not run at 14:00. The plants are fine until about tomorrow evening. Check that the plug is in." | about a day, or more |
| The same, with a large plant on the board | "The tower's pump did not run at 14:00. The kale needs water by about 20:00. Check that the plug is in." | about 6 hours |
| Water went up and did not come back | "The tower stopped its pump. A tray may be missing or not clicked in. The plants are fine until tomorrow." | about a day |
| Tank at 15 L | "The tower needs water in the next two days. Open the filling hose until it stops." | 2 to 4 days |
| Tank at 5 L | "Fill the tower today." | 1 day, then the pump rests |
| Leak pad wet | "There is water on the floor by the tower. The pump has stopped. The plants are fine until tomorrow. Mind your step." | about a day |
| Room above 60% damp for 6 hours | "The room is getting damp. Open a window for a while." | days |
| Not turned for three days, lamps on one side | "Turn the tower two clicks, so the far side gets some light." | not urgent |
| Water above 25 °C | "The tower's water is warm. Move the lamp back or shade the tank." | days |
| Nothing heard for an hour | "HumanityOS cannot see the tower. It keeps running by itself. Check it when you can." | not urgent |

Rules: no warning without something to do. Quiet hours are kept, because most of these can wait until
morning. Two cannot, and are told at once: water on the floor, and a stopped pump with a large plant on the
board. With consent, the same line goes to one chosen helper as a sealed message, so a person who cannot get
up does not have to explain it.

## 10. In HumanityOS

### 10.1 Where it lives

**A tower is a thing in [Stuff](stuff.md), not a new page.** Its card **is the peg board**: the app's tile
grid, eight columns wide, one row for each turn, with a tile for every place showing what is growing and the
days to harvest. Putting a kale down dims the places it closes. The column facing the person is marked, and
one line at the top says "All well" or the one thing to do. Below: water left in days, last run, room
dampness. It is a real thing and sits with a person's real life; the game's towers stay under Play
([two-realities.md](two-realities.md)).

### 10.2 What must work from bed

Everything in the app can be done one-handed from a phone: read the state, pause the pump, mark a place
harvested, ask a helper. Large targets and few words. Nothing that needs two fingers.

### 10.3 Data, not code

| File (planned) | Holds |
|---|---|
| `data/real_towers/joint.ron` | The joints and the sizes of spiral (section 3.8) |
| `data/real_towers/modules.ron` | Every part and peg: size, weight, print files, the room it needs, what it carries |
| `data/real_towers/designs.ron` | Towers as maps of the board, and their parts, each marked printed, scavenged, ready-made or homemade, with what works without it |
| `data/real_towers/crops.ron` | Which plants suit it, by id from `data/plants.csv`: spacing, light, strength, acidity, days |
| `data/real_towers/warnings.ron` | Section 9.4 |
| `data/sensors/kinds.ron` | Kinds of reading: name, unit, sensible range |
| `data/sensors/boards.ron` | Boards and how to read each |

Words go in `data/i18n/en.json`. The print files travel as a downloadable pack
([downloadable-packs.md](downloadable-packs.md)) and open in the app's model viewer
([model-viewer.md](model-viewer.md)). Native first; the website mirrors it.

### 10.4 The game uses the same parts

Once the real place works, the game gets a third tower made from the same design file. How it differs from
the two there now:

| | Game towers now | The real one |
|---|---|---|
| Height | 1.9 and 2.4 m (6.2 and 7.9 ft) | about 1.2 m (4 ft) with its stand |
| Shape | A smooth spiral (`helix_turns`): 6 turns at 0.6 m (24 in) across, and 2.5 turns at 0.32 m (13 in) | **A spiral too**: 1 to 3 turns, 0.36 m (14 in) across, in steps |
| Places | 50 | 8 to 24 |
| Cups | 76 mm (3 in) | The same 76 mm (3 in) |
| Feeding | Mist | Trickle with pools |
| Crops together | 32 varieties | Those that share one strength and acidity |
| Medicinal plants | Yes | No. Several interact with medicines |

The game's two may stay as the ship's own kind. Whether they should become honest about sharing one tank
among 32 crops is for [self-sufficiency.md](self-sufficiency.md).

## 11. The rungs

Each is useful alone and is checked before the next.

| Rung | What a person has | What HumanityOS needs | How we know it works |
|---|---|---|---|
| **0. The still-water box** | Two to four lettuces in the lid of a dark box. No printer, pump or power beyond a window or lamp. Filled once | A how-to with its timers. A "salad box" added as a thing in Stuff with a harvest date and a reminder | Someone who never grew anything eats a salad from it in 6 to 7 weeks |
| **1. The test pieces** | Proof of the peg, hook, tray, stairs and ball ring | A how-to for each piece, a place to record results | Section 3.11, pieces 1 to 5 |
| **2. One place** | One plant in a real tray on a short core, over any tub, fed by a pump on a plug-in timer | `joint.ron`, `modules.ron`, the print files as a pack | Piece 6: five weeks, one lettuce, one honest person sitting down |
| **3. One turn** | **Eight places. A whole small tower** with its stand, mast, ball ring and lamp. All three cup sizes | The tower's card in Stuff: the peg map, dates, weekly jobs. No electronics | **Pump off for 24 h on purpose, no wilting, then 48**, lettuces and herbs only. The push, the lifts and the minutes measured against section 5 |
| **4. Three turns** | 24 places, a wall strap, big plants | Planning the board: which neighbours a big plant closes, what drinks alike | Turned at 10 N (2.2 lbf) or less, full. A kale's pool timed. The tip test with sandbags, never a person |
| **5. Watching** | Warnings on the phone before anything wilts. The screen box and its big pause button | Reading a board, sensor kinds, warnings, notices, the watch duty in the base service, USB setup | Each warning is caused on purpose (plug pulled, tank low, pad wet, tray missing) and must arrive with the right words and time |
| **6. Helping** | Pause and run from the app. A chosen helper gets the same line. How much the plants drink, week by week | Commands with a password; the sealed helper message; the scale under the tank | With HumanityOS shut for a week the tower runs unchanged |
| **7. More kinds** | The drawer tower for those who cannot turn one. Other people's pegs and sizes. The game's tower from the same file | Sharing of designs; the game mirror | A stranger's peg fits a tower it was never tried on |
| **8. Mist, if wanted** | A spray lid in place of the plain one | One more row | Only after the dated health finding. Nozzle blocked on purpose: the pool carries the plant |

**Anyone who already knows they cannot turn a tower** builds the drawer tower at rung 2 instead. It has its
own version of pieces 2 to 4, and shares the cups, the pump, the app and everything after.

If a person has no printer: rung 0 is complete without one. A library, school or neighbour with one can
print a place in a night.

## 12. Other people's work, licences and patents

- **The closest design is Shaw and others, 2026**: printed, stackable, four plants a module. The paper is
  CC0, free for any use. **Its print files are not**: they carry the [CC BY-NC-SA
  4.0](https://creativecommons.org/licenses/by-nc-sa/4.0/) licence on [NIH
  3D](https://3d.nih.gov/entries/3DPX-021941), and "NC" (no commercial use) does not fit this project's
  licences. We learn from the paper and draw every part ourselves.
- **Printed towers with bayonet joints already exist** on model sites. We could not read their pages or
  licences, so nothing is taken from them.
- **The OpenAT Design Guide** (Neil Squire / Makers Making Change) is "licensed under the CC BY SA 4.0
  License". We learned from its advice on twist-locks and copy nothing from it.
- **Patents found so far** (Google Patents; its status line is an assumption, not a legal conclusion, and
  neither is this):

| Patent | About | Status shown |
|---|---|---|
| US 10,136,594 B2 | Aeroponic column hung from above on a turning shaft | **Active, to 2036-05-03.** Its first claim needs "an overhead support to suspend the vertical column". Ours stands on the floor. **Ours does turn by hand, so this one is read first** |
| US 10,842,084 B2 | Column on a still middle post, turned by a motor, with a separate supply line to each trough | **Active.** Ours has no motor and no line to any tray: the water goes from tray to tray. Our overflow does run down inside the core, so this one is read again before files are shared |
| US 10,117,389 B2 and US 10,721,882 B2 | Helical troughs with floating trays carried down by the water | Expired, fee related |
| US 9,968,039 B2 | Tower tube with clip-in cups | Expired, fee related |
| US 10,791,688 B2 | Net cup holder for vertical towers | Expired, fee related |
| US 9,468,154 B2 | Tower planter on a support pipe | Expired, fee related |
| US 6,840,008 B1 | Self-aligning stacked growing containers | Expired, lifetime |
| US 8,505,238 and US 8,250,809 | Aeroponic growing systems | Expired, fee related |

**Gate: before any print file is published, a dated finding in `docs/reference/findings/`** covers patents
and the health question, read from the primary sources.

## 13. Questions for the operator

1. **Is this the right size: 360 mm (14 in) across, 200 mm (8 in) up for each turn, 8 places a turn?** One
   turn is a whole small tower with 8 places. Three turns make 24 and need about a square metre (11 ft2) of
   floor. Recommended: yes, and build one turn first.
2. **Trickle with a small pool first, mist last and only as an extra?** Recommended: yes. A stopped pump
   then costs a lettuce nothing for two days.
3. **Should the print files be free for anyone to use, change and sell, with no conditions?** That is CC0,
   the rule for everything in `data/` ([LICENSING.md](../../LICENSING.md)). Recommended: yes. A village or a
   small shop could then make towers for others.

## 14. What we do not know yet

- Every weight, force and time of our own parts. Section 3.11 is how we find out.
- How easily a printed ball ring turns under 21 kg (46 lb), and whether it stays that easy. Our friction
  figures are assumed.
- What a grown kale or dwarf tomato weighs and drinks in a tower. Our crop data is for plants in a garden.
- Whether 24 small falls of water make a pleasant sound or an annoying one.
- How far a person lying down can comfortably reach. No published figure was found.
- How long roots last without mist. Growers say an hour or two; nobody we found measured it.
- Whether roots stay in their own tray. If they creep over the dams they tie the trays together.
- What printed PETG gives off into plant water over years.
- Whether home towers of any kind carry a Legionella risk.
- Whether refilling a pool after a long stop harms the air roots. Hawaii warns that raising the water in
  still systems "will cause the plant to 'drown'". The 48-hour test at rung 3 looks for exactly this.
